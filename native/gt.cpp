// Thin C API over libtorrent used by Dropall (see src/torrent.rs).
#include "gt.h"

#include <libtorrent/add_torrent_params.hpp>
#include <libtorrent/aux_/path.hpp>
#include <libtorrent/alert_types.hpp>
#include <libtorrent/bencode.hpp>
#include <libtorrent/create_torrent.hpp>
#include <libtorrent/error_code.hpp>
#include <libtorrent/hex.hpp>
#include <libtorrent/ip_filter.hpp>
#include <libtorrent/magnet_uri.hpp>
#include <libtorrent/read_resume_data.hpp>
#include <libtorrent/session.hpp>
#include <libtorrent/settings_pack.hpp>
#include <libtorrent/torrent_flags.hpp>
#include <libtorrent/torrent_handle.hpp>
#include <libtorrent/torrent_info.hpp>
#include <libtorrent/torrent_status.hpp>
#include <libtorrent/write_resume_data.hpp>

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iterator>
#include <map>
#include <mutex>
#include <string>
#include <thread>
#include <vector>

#include <filesystem>

namespace lt = libtorrent;
namespace fs = std::filesystem;

// What a torrent had when its files went missing.
struct gt_missing {
    std::int64_t total = 0;
    std::int64_t done = 0;
};

struct gt_session {
    lt::session ses;
    std::string state_dir;
    std::mutex m;
    bool seed_after = false;
    bool ask_files = false;
    int port = 6881;
    // Torrents whose downloaded files are no longer on disk, by hash. They stay stopped, and their
    // saved state is left as it was: if the files come back, the next start finds them complete.
    std::map<std::string, gt_missing> missing;
    explicit gt_session(lt::settings_pack p) : ses(std::move(p)) {}
};

static void copy_str(char *dst, size_t cap, const std::string &s) {
    if (cap == 0) return;
    size_t n = s.size() < cap - 1 ? s.size() : cap - 1;
    std::memcpy(dst, s.data(), n);
    dst[n] = 0;
}

static std::string hash_of(lt::torrent_handle const &h) {
    auto ih = h.info_hashes();
    lt::sha1_hash v1 = ih.has_v1() ? ih.v1 : lt::sha1_hash(ih.v2.data());
    return lt::aux::to_hex(v1);
}

static lt::torrent_handle find(gt_session *s, const char *hash) {
    for (auto const &h : s->ses.get_torrents())
        if (h.is_valid() && hash_of(h) == hash) return h;
    return lt::torrent_handle();
}

static std::string resume_path(gt_session *s, std::string const &hash) {
    return (fs::path(s->state_dir) / (hash + ".resume")).string();
}

static void write_resume(gt_session *s, lt::add_torrent_params const &p, std::string const &hash) {
    if (s->missing.count(hash)) return;
    auto buf = lt::write_resume_data_buf(p);
    std::string tmp = resume_path(s, hash) + ".tmp";
    {
        std::ofstream f(tmp, std::ios::binary | std::ios::trunc);
        f.write(buf.data(), (std::streamsize)buf.size());
    }
    std::error_code ec;
    fs::rename(tmp, resume_path(s, hash), ec);
}

// Files that are not complete yet carry this suffix on disk, so nobody takes them for finished.
static const std::string PARTIAL = ".dropall";

// Looks for the files a saved torrent had already written. Returns true (and fills `m`) when one
// was moved, deleted or replaced: libtorrent would then start from scratch and download it again,
// which only the user may ask for.
static bool files_missing(lt::add_torrent_params const &p, gt_missing &m) {
    if (!p.ti || !p.ti->is_valid()) return false;
    lt::file_storage const &fs = p.ti->files();
    std::int64_t const plen = fs.piece_length();
    bool gone = false;
    for (lt::file_index_t i : fs.file_range()) {
        std::int64_t const size = fs.file_size(i);
        if (fs.pad_file_at(i) || size == 0) continue;
        size_t const n = (size_t) static_cast<int>(i);
        if (n < p.file_priorities.size() && p.file_priorities[n] == lt::dont_download) continue;
        std::int64_t const begin = fs.file_offset(i), end = begin + size;
        m.total += size;
        std::int64_t have = 0;
        bool touched = false;
        for (std::int64_t k = begin / plen; k * plen < end; k++) {
            lt::piece_index_t const pi{(int)k};
            if (static_cast<int>(pi) < p.have_pieces.size() && p.have_pieces[pi]) {
                have += std::min(end, (k + 1) * plen) - std::max(begin, k * plen);
            } else if (p.unfinished_pieces.count(pi) && k * plen >= begin &&
                       (k + 1) * plen <= end) {
                touched = true;
            }
        }
        m.done += have;
        if (have == 0 && !touched) continue;
        // a rename may have been cut short by the last exit: both names are fine
        std::string const path = fs.file_path(i, p.save_path);
        bool found = false;
        for (std::string const &name : {path, path + PARTIAL}) {
            lt::error_code ec;
            lt::file_status st;
            lt::stat_file(name, &st, ec);
            if (!ec && (have < size || st.file_size == size)) found = true;
        }
        if (!found) gone = true;
    }
    return gone;
}

// Gives every file the name it should have right now: "x.iso.dropall" while it is incomplete,
// "x.iso" once all of its pieces are verified. Files already on disk are renamed along.
static void settle_names(lt::torrent_handle const &h) {
    if (!h.is_valid()) return;
    auto ti = h.torrent_file();
    if (!ti) return;
    lt::file_storage const &orig = ti->orig_files();
    lt::file_storage const &now = ti->files();
    std::vector<std::int64_t> prog;
    h.file_progress(prog, lt::torrent_handle::piece_granularity);
    for (int i = 0; i < orig.num_files() && (size_t)i < prog.size(); i++) {
        lt::file_index_t fi{i};
        if (orig.pad_file_at(fi)) continue;
        std::string want = orig.file_path(fi);
        if (prog[(size_t)i] < orig.file_size(fi)) want += PARTIAL;
        if (now.file_path(fi) != want) h.rename_file(fi, want);
    }
}

// Renames are asynchronous: file_renamed_alert runs settle_names again, so a file that completes
// while it is being renamed still ends up with its final name.
static void follow_names(lt::alert *a) {
    if (auto *c = lt::alert_cast<lt::torrent_checked_alert>(a)) {
        settle_names(c->handle);
    } else if (auto *c = lt::alert_cast<lt::file_completed_alert>(a)) {
        settle_names(c->handle);
    } else if (auto *r = lt::alert_cast<lt::file_renamed_alert>(a)) {
        settle_names(r->handle);
        r->handle.save_resume_data(lt::torrent_handle::save_info_dict);
    }
}

// Drains the alert queue: stores resume data, pauses finished torrents when
// seeding is off.
static void pump(gt_session *s) {
    std::vector<lt::alert *> alerts;
    s->ses.pop_alerts(&alerts);
    for (lt::alert *a : alerts) {
        follow_names(a);
        if (auto *r = lt::alert_cast<lt::save_resume_data_alert>(a)) {
            write_resume(s, r->params, hash_of(r->handle));
        } else if (auto *m = lt::alert_cast<lt::metadata_received_alert>(a)) {
            m->handle.save_resume_data(lt::torrent_handle::save_info_dict);
        } else if (auto *f = lt::alert_cast<lt::torrent_finished_alert>(a)) {
            settle_names(f->handle);
            f->handle.save_resume_data(lt::torrent_handle::save_info_dict);
            if (!s->seed_after) {
                // while auto-managed, libtorrent would start it again by itself
                f->handle.unset_flags(lt::torrent_flags::auto_managed);
                f->handle.pause();
            }
        }
    }
}

static int add_params(gt_session *s, lt::add_torrent_params p, const char *save_dir,
                      char *hash_out, char *err, int err_len) {
    p.save_path = save_dir;
    if (s->ask_files) p.flags |= lt::torrent_flags::default_dont_download;
    lt::error_code ec;
    lt::torrent_handle h = s->ses.add_torrent(std::move(p), ec);
    if (ec) {
        copy_str(err, (size_t)err_len, ec.message());
        return -1;
    }
    std::string hash = hash_of(h);
    copy_str(hash_out, 41, hash);
    h.save_resume_data(lt::torrent_handle::save_info_dict);
    return 0;
}

extern "C" {

gt_session *gt_create(const char *state_dir, int listen_port, int test_mode) {
    lt::settings_pack p;
    p.set_str(lt::settings_pack::user_agent, "Dropall");
    p.set_str(lt::settings_pack::peer_fingerprint, lt::generate_fingerprint("GB", 0, 1, 0, 0));
    if (listen_port <= 0) listen_port = 6881;
    {
        std::string port = std::to_string(listen_port);
        p.set_str(lt::settings_pack::listen_interfaces, "0.0.0.0:" + port + ",[::]:" + port);
    }
    bool net = test_mode == 0;
    p.set_bool(lt::settings_pack::enable_dht, net);
    p.set_bool(lt::settings_pack::enable_lsd, net);
    p.set_bool(lt::settings_pack::enable_upnp, net);
    p.set_bool(lt::settings_pack::enable_natpmp, net);
    p.set_str(lt::settings_pack::dht_bootstrap_nodes,
              "router.bittorrent.com:6881,router.utorrent.com:6881,dht.transmissionbt.com:6881,dht.libtorrent.org:25401");
    p.set_int(lt::settings_pack::alert_mask,
              lt::alert_category::error | lt::alert_category::status | lt::alert_category::storage |
                  lt::alert_category::file_progress);
    auto *s = new gt_session(std::move(p));
    s->state_dir = state_dir;
    s->port = listen_port;
    std::error_code ec;
    fs::create_directories(s->state_dir, ec);
    // Restore torrents saved by a previous run.
    for (auto const &e : fs::directory_iterator(s->state_dir, ec)) {
        if (e.path().extension() != ".resume") continue;
        std::ifstream f(e.path(), std::ios::binary);
        std::vector<char> buf((std::istreambuf_iterator<char>(f)), std::istreambuf_iterator<char>());
        lt::error_code rec;
        lt::add_torrent_params params = lt::read_resume_data(buf, rec);
        if (rec) continue;
        gt_missing m;
        bool const gone = files_missing(params, m);
        if (gone) {
            params.flags |= lt::torrent_flags::paused;
            params.flags &= ~lt::torrent_flags::auto_managed;
        }
        lt::error_code aec;
        lt::torrent_handle h = s->ses.add_torrent(std::move(params), aec);
        if (gone && !aec) s->missing[hash_of(h)] = m;
    }
    return s;
}

void gt_destroy(gt_session *s) {
    if (!s) return;
    gt_save_all(s);
    delete s;
}

int gt_add_magnet(gt_session *s, const char *uri, const char *save_dir, char *hash_out, char *err,
                  int err_len) {
    std::lock_guard<std::mutex> g(s->m);
    lt::error_code ec;
    lt::add_torrent_params p = lt::parse_magnet_uri(uri, ec);
    if (ec) {
        copy_str(err, (size_t)err_len, ec.message());
        return -1;
    }
    return add_params(s, std::move(p), save_dir, hash_out, err, err_len);
}

int gt_add_file(gt_session *s, const char *path, const char *save_dir, char *hash_out, char *err,
                int err_len) {
    std::lock_guard<std::mutex> g(s->m);
    lt::error_code ec;
    auto ti = std::make_shared<lt::torrent_info>(std::string(path), ec);
    if (ec) {
        copy_str(err, (size_t)err_len, ec.message());
        return -1;
    }
    lt::add_torrent_params p;
    p.ti = ti;
    return add_params(s, std::move(p), save_dir, hash_out, err, err_len);
}

void gt_set_ask_files(gt_session *s, int ask) {
    std::lock_guard<std::mutex> g(s->m);
    s->ask_files = ask != 0;
}

int gt_files(gt_session *s, const char *hash, gt_file *out, int max) {
    std::lock_guard<std::mutex> g(s->m);
    auto h = find(s, hash);
    if (!h.is_valid()) return -1;
    auto ti = h.torrent_file();
    if (!ti) return -1;
    lt::file_storage const &fs = ti->orig_files(); // without the ".dropall" suffix
    int n = fs.num_files();
    std::vector<std::int64_t> prog;
    h.file_progress(prog);
    auto pr = h.get_file_priorities();
    for (int i = 0; i < n && i < max; i++) {
        lt::file_index_t fi{i};
        gt_file &o = out[i];
        std::memset(&o, 0, sizeof(o));
        copy_str(o.path, sizeof(o.path), fs.file_path(fi));
        o.pad = fs.pad_file_at(fi) ? 1 : 0;
        o.size = fs.file_size(fi);
        o.done = (size_t)i < prog.size() ? prog[(size_t)i] : 0;
        o.wanted = (size_t)i < pr.size() ? (pr[(size_t)i] != lt::dont_download ? 1 : 0) : 1;
    }
    return n;
}

int gt_set_files(gt_session *s, const char *hash, const uint8_t *wanted, int n) {
    std::lock_guard<std::mutex> g(s->m);
    auto h = find(s, hash);
    if (!h.is_valid()) return -1;
    auto ti = h.torrent_file();
    if (!ti || ti->num_files() != n) return -1;
    std::vector<lt::download_priority_t> v((size_t)n, lt::dont_download);
    for (int i = 0; i < n; i++)
        if (wanted[i]) v[(size_t)i] = lt::default_priority;
    s->missing.erase(hash);
    h.prioritize_files(v);
    /* a torrent with nothing wanted counts as finished and may have been paused */
    h.set_flags(lt::torrent_flags::auto_managed);
    h.resume();
    h.save_resume_data(lt::torrent_handle::save_info_dict);
    return 0;
}

void gt_remove(gt_session *s, const char *hash, int delete_files) {
    std::lock_guard<std::mutex> g(s->m);
    auto h = find(s, hash);
    s->missing.erase(hash);
    if (h.is_valid())
        s->ses.remove_torrent(h, delete_files ? lt::session::delete_files : lt::remove_flags_t{});
    std::error_code ec;
    fs::remove(resume_path(s, hash), ec);
}

void gt_pause(gt_session *s, const char *hash) {
    std::lock_guard<std::mutex> g(s->m);
    auto h = find(s, hash);
    if (h.is_valid()) {
        h.unset_flags(lt::torrent_flags::auto_managed);
        h.pause();
        h.save_resume_data(lt::torrent_handle::save_info_dict);
    }
}

void gt_resume(gt_session *s, const char *hash) {
    std::lock_guard<std::mutex> g(s->m);
    auto h = find(s, hash);
    if (h.is_valid()) {
        s->missing.erase(hash);
        h.set_flags(lt::torrent_flags::auto_managed);
        h.clear_error();
        h.resume();
    }
}

void gt_set_limits(gt_session *s, int down_kbps, int up_kbps) {
    std::lock_guard<std::mutex> g(s->m);
    lt::settings_pack p;
    p.set_int(lt::settings_pack::download_rate_limit, down_kbps > 0 ? down_kbps * 1024 : 0);
    p.set_int(lt::settings_pack::upload_rate_limit, up_kbps > 0 ? up_kbps * 1024 : 0);
    s->ses.apply_settings(p);
}

int gt_set_ip_filter(gt_session *s, const uint32_t *from4, const uint32_t *to4, int n4,
                     const uint8_t *from6, const uint8_t *to6, int n6) {
    std::lock_guard<std::mutex> g(s->m);
    try {
        lt::ip_filter f;
        for (int i = 0; i < n4; ++i) {
            f.add_rule(lt::address_v4(from4[i]), lt::address_v4(to4[i]),
                       lt::ip_filter::blocked);
        }
        for (int i = 0; i < n6; ++i) {
            lt::address_v6::bytes_type a, b;
            std::memcpy(a.data(), from6 + 16 * i, 16);
            std::memcpy(b.data(), to6 + 16 * i, 16);
            f.add_rule(lt::address_v6(a), lt::address_v6(b), lt::ip_filter::blocked);
        }
        s->ses.set_ip_filter(f);
        return 0;
    } catch (...) {
        return -1;
    }
}

void gt_set_seed_after(gt_session *s, int seed_after) {
    std::lock_guard<std::mutex> g(s->m);
    s->seed_after = seed_after != 0;
}

int gt_snapshot(gt_session *s, gt_info *out, int max) {
    std::lock_guard<std::mutex> g(s->m);
    pump(s);
    int n = 0;
    for (auto const &h : s->ses.get_torrents()) {
        if (!h.is_valid()) continue;
        if (n >= max) break;
        lt::torrent_status st = h.status();
        gt_info &o = out[n++];
        std::memset(&o, 0, sizeof(o));
        copy_str(o.hash, sizeof(o.hash), hash_of(h));
        copy_str(o.name, sizeof(o.name), st.name);
        copy_str(o.save_path, sizeof(o.save_path), st.save_path);
        o.has_metadata = st.has_metadata ? 1 : 0;
        o.total_wanted = st.total_wanted;
        o.total_done = st.total_wanted_done;
        o.down_rate = st.download_payload_rate;
        o.up_rate = st.upload_payload_rate;
        o.uploaded = st.all_time_upload;
        o.peers = st.num_peers;
        o.seeds = st.num_seeds;
        bool paused = static_cast<bool>(st.flags & lt::torrent_flags::paused);
        auto gone = s->missing.find(o.hash);
        if (gone != s->missing.end()) {
            o.state = GT_MISSING;
            o.total_wanted = gone->second.total;
            o.total_done = gone->second.done;
        } else if (st.errc) {
            o.state = GT_ERROR;
            copy_str(o.error, sizeof(o.error), st.errc.message());
        } else if (paused) {
            o.state = st.is_finished ? GT_FINISHED : GT_PAUSED;
        } else {
            switch (st.state) {
            case lt::torrent_status::checking_files:
            case lt::torrent_status::checking_resume_data:
                o.state = GT_CHECKING;
                break;
            case lt::torrent_status::downloading_metadata:
                o.state = GT_METADATA;
                break;
            case lt::torrent_status::finished:
                o.state = GT_FINISHED;
                break;
            case lt::torrent_status::seeding:
                o.state = GT_SEEDING;
                break;
            default:
                o.state = GT_DOWNLOADING;
            }
        }
    }
    return n;
}

void gt_save_all(gt_session *s) {
    int pending = 0;
    {
        std::lock_guard<std::mutex> g(s->m);
        pump(s); // store anything already queued
        for (auto const &h : s->ses.get_torrents()) {
            if (h.is_valid()) {
                h.save_resume_data(lt::torrent_handle::save_info_dict);
                ++pending;
            }
        }
    }
    auto end = std::chrono::steady_clock::now() + std::chrono::seconds(5);
    while (pending > 0 && std::chrono::steady_clock::now() < end) {
        s->ses.wait_for_alert(std::chrono::milliseconds(200));
        std::vector<lt::alert *> alerts;
        std::lock_guard<std::mutex> g(s->m);
        s->ses.pop_alerts(&alerts);
        for (lt::alert *a : alerts) {
            if (auto *r = lt::alert_cast<lt::save_resume_data_alert>(a)) {
                write_resume(s, r->params, hash_of(r->handle));
                --pending;
            } else if (lt::alert_cast<lt::save_resume_data_failed_alert>(a)) {
                --pending;
            }
        }
    }
}

int gt_make_torrent(const char *content_path, const char *out_torrent, char *err, int err_len) {
    try {
        lt::file_storage fsto;
        fs::path content = fs::absolute(content_path);
        lt::add_files(fsto, content.string());
        lt::create_torrent ct(fsto);
        lt::error_code ec;
        lt::set_piece_hashes(ct, content.parent_path().string(), ec);
        if (ec) {
            copy_str(err, (size_t)err_len, ec.message());
            return -1;
        }
        std::vector<char> buf;
        lt::bencode(std::back_inserter(buf), ct.generate());
        std::ofstream f(out_torrent, std::ios::binary | std::ios::trunc);
        f.write(buf.data(), (std::streamsize)buf.size());
        return 0;
    } catch (std::exception const &e) {
        copy_str(err, (size_t)err_len, e.what());
        return -1;
    }
}

void gt_add_peer(gt_session *s, const char *hash, const char *ip, int port) {
    std::lock_guard<std::mutex> g(s->m);
    auto h = find(s, hash);
    lt::error_code ec;
    auto addr = lt::make_address(ip, ec);
    if (h.is_valid() && !ec) h.connect_peer(lt::tcp::endpoint(addr, (unsigned short)port));
}

int gt_listen_port(gt_session *s) { return s->port; }

const char *gt_version(void) { return lt::version(); }

} // extern "C"
