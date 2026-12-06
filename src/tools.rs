// SPDX-License-Identifier: GPL-3.0-or-later
//! Gestione degli strumenti esterni: yt-dlp, Deno (runtime JS richiesto da
//! yt-dlp per YouTube) e ffmpeg. Vengono scaricati nella cartella dati
//! dell'app e tenuti aggiornati automaticamente.
use crate::net;
use crate::tr;
use anyhow::{anyhow, bail, Context, Result};
use directories::ProjectDirs;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const EXE: &str = if cfg!(windows) { ".exe" } else { "" };

pub fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("org", "Dropall", "Dropall")
}

/// Cartella con tutti i dati, se l'utente l'ha scelta: la variabile `DROPALL_HOME`, oppure
/// un file `portable.txt` accanto al programma (modalità portatile, per una chiavetta USB).
pub fn custom_home() -> Option<PathBuf> {
    if let Some(h) = std::env::var_os("DROPALL_HOME").filter(|h| !h.is_empty()) {
        return Some(PathBuf::from(h));
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join("portable.txt")
        .exists()
        .then(|| dir.join("DropallData"))
}

pub fn config_dir() -> Option<PathBuf> {
    match custom_home() {
        Some(h) => Some(h.join("config")),
        None => project_dirs().map(|d| d.config_dir().to_path_buf()),
    }
}

pub fn data_dir() -> PathBuf {
    match custom_home() {
        Some(h) => h.join("data"),
        None => project_dirs()
            .map(|d| d.data_dir().to_path_buf())
            .unwrap_or_else(|| std::env::temp_dir().join("dropall")),
    }
}

pub fn bin_dir() -> PathBuf {
    data_dir().join("bin")
}

pub fn ytdlp_path() -> PathBuf {
    bin_dir().join(format!("yt-dlp{EXE}"))
}

pub fn deno_path() -> PathBuf {
    bin_dir().join(format!("deno{EXE}"))
}

/// `Command` che su Windows non apre una finestra console.
pub fn command<S: AsRef<OsStr>>(program: S) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

#[cfg(unix)]
fn make_executable(p: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perm = fs::metadata(p)?.permissions();
    perm.set_mode(0o755);
    fs::set_permissions(p, perm)?;
    Ok(())
}
#[cfg(not(unix))]
fn make_executable(_: &Path) -> Result<()> {
    Ok(())
}

pub(crate) fn pct(done: u64, total: Option<u64>) -> String {
    match total {
        Some(t) if t > 0 => format!("{}%", done * 100 / t),
        _ => format!("{} MB", done / 1_048_576),
    }
}

// ───────────────────────────── yt-dlp ─────────────────────────────

fn ytdlp_asset() -> &'static str {
    if cfg!(windows) {
        "yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "yt-dlp_macos"
    } else if cfg!(target_arch = "aarch64") {
        "yt-dlp_linux_aarch64"
    } else {
        "yt-dlp_linux"
    }
}

pub fn local_ytdlp_version() -> Option<String> {
    let p = ytdlp_path();
    if !p.exists() {
        return None;
    }
    let out = command(&p).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!v.is_empty()).then_some(v)
}

fn latest_ytdlp_version() -> Result<String> {
    let v = net::get_json("https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest")?;
    v["tag_name"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| {
            anyhow!(tr!(
                "risposta GitHub senza tag_name",
                "GitHub reply without tag_name"
            ))
        })
}

fn install_ytdlp(status: &mut dyn FnMut(String)) -> Result<()> {
    let url = format!(
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/{}",
        ytdlp_asset()
    );
    let dest = ytdlp_path();
    net::download(&url, &dest, &mut |d, t| {
        status(tr!(
            format!("Scarico yt-dlp… {}", pct(d, t)),
            format!("Downloading yt-dlp… {}", pct(d, t))
        ))
    })?;
    make_executable(&dest)?;
    Ok(())
}

/// Scarica yt-dlp se manca, lo aggiorna se esiste una release più recente.
/// Ritorna la versione installata.
pub fn ensure_ytdlp(status: &mut dyn FnMut(String)) -> Result<String> {
    match local_ytdlp_version() {
        None => {
            install_ytdlp(status).context(tr!("installazione di yt-dlp", "installing yt-dlp"))?;
        }
        Some(local) => {
            status(
                tr!(
                    "Controllo aggiornamenti di yt-dlp…",
                    "Checking for yt-dlp updates…"
                )
                .into(),
            );
            // se il controllo fallisce (offline, rate limit) si usa la versione locale
            if let Ok(latest) = latest_ytdlp_version() {
                if latest != local {
                    status(tr!(
                        format!("Aggiorno yt-dlp {local} → {latest}…"),
                        format!("Updating yt-dlp {local} → {latest}…")
                    ));
                    install_ytdlp(status)
                        .context(tr!("aggiornamento di yt-dlp", "updating yt-dlp"))?;
                }
            }
        }
    }
    local_ytdlp_version().ok_or_else(|| {
        anyhow!(tr!(
            "yt-dlp non si avvia dopo l'installazione",
            "yt-dlp does not start after installation"
        ))
    })
}

// ───────────────────────────── Deno ─────────────────────────────

fn deno_target() -> Option<&'static str> {
    Some(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        _ => return None,
    })
}

/// Deno è il runtime JavaScript che yt-dlp usa per risolvere le "sfide" di
/// YouTube. Se manca lo scarichiamo accanto a yt-dlp.
pub fn ensure_deno(status: &mut dyn FnMut(String)) -> Result<PathBuf> {
    let dest = deno_path();
    if dest.exists() {
        return Ok(dest);
    }
    let target = deno_target().ok_or_else(|| {
        anyhow!(tr!(
            "piattaforma non supportata per Deno",
            "platform not supported for Deno"
        ))
    })?;
    let url =
        format!("https://github.com/denoland/deno/releases/latest/download/deno-{target}.zip");
    let tmp = data_dir().join("deno.zip");
    net::download(&url, &tmp, &mut |d, t| {
        status(tr!(
            format!("Scarico il runtime JavaScript (Deno)… {}", pct(d, t)),
            format!("Downloading the JavaScript runtime (Deno)… {}", pct(d, t))
        ))
    })?;
    extract_zip(&tmp, &[&format!("deno{EXE}")], &bin_dir())?;
    let _ = fs::remove_file(&tmp);
    if !dest.exists() {
        bail!(tr!(
            "Deno non trovato nell'archivio",
            "Deno not found in the archive"
        ));
    }
    Ok(dest)
}

// ───────────────────────────── ffmpeg ─────────────────────────────

/// Cartella che contiene ffmpeg: prima la nostra, poi il PATH di sistema.
pub fn find_ffmpeg_dir() -> Option<PathBuf> {
    let ours = bin_dir();
    if ours.join(format!("ffmpeg{EXE}")).is_file() {
        return Some(ours);
    }
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    // le app grafiche su macOS non ereditano il PATH della shell
    for extra in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        dirs.push(PathBuf::from(extra));
    }
    dirs.into_iter()
        .find(|d| d.join(format!("ffmpeg{EXE}")).is_file())
}

pub fn ensure_ffmpeg(status: &mut dyn FnMut(String)) -> Result<PathBuf> {
    if let Some(d) = find_ffmpeg_dir() {
        return Ok(d);
    }
    let dest = bin_dir();
    fs::create_dir_all(&dest)?;
    let tmp = data_dir().join("ffmpeg-download");
    let mut progress = |d: u64, t: Option<u64>| {
        status(tr!(
            format!("Scarico ffmpeg… {}", pct(d, t)),
            format!("Downloading ffmpeg… {}", pct(d, t))
        ))
    };

    #[cfg(windows)]
    {
        let url = "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-win64-gpl.zip";
        net::download(url, &tmp, &mut progress)?;
        extract_zip(&tmp, &["ffmpeg.exe", "ffprobe.exe"], &dest)?;
    }
    #[cfg(target_os = "macos")]
    {
        // build statiche di evermeet.cx (x86_64; su Apple Silicon usa Rosetta)
        net::download(
            "https://evermeet.cx/ffmpeg/getrelease/zip",
            &tmp,
            &mut progress,
        )?;
        extract_zip(&tmp, &["ffmpeg"], &dest)?;
    }
    #[cfg(target_os = "linux")]
    {
        let arch = if cfg!(target_arch = "aarch64") {
            "linuxarm64"
        } else {
            "linux64"
        };
        let url = format!(
            "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-{arch}-gpl.tar.xz"
        );
        net::download(&url, &tmp, &mut progress)?;
        status(tr!("Estraggo ffmpeg…", "Extracting ffmpeg…").into());
        extract_tar_xz(&tmp, &dest)?;
    }
    let _ = fs::remove_file(&tmp);
    find_ffmpeg_dir().ok_or_else(|| {
        anyhow!(tr!(
            "ffmpeg non trovato dopo l'estrazione",
            "ffmpeg not found after extraction"
        ))
    })
}

// ───────────────────────────── mp3rgain ─────────────────────────────

pub fn mp3rgain_path() -> PathBuf {
    bin_dir().join(format!("mp3rgain{EXE}"))
}

/// Nome dell'archivio di mp3rgain per un sistema (`tag` come "v3.17.2").
fn mp3rgain_asset_for(os: &str, arch: &str, tag: &str) -> Option<String> {
    let (plat, ext) = match (os, arch) {
        ("linux", "x86_64") => ("linux-x86_64", "tar.gz"),
        ("linux", "aarch64") => ("linux-arm64", "tar.gz"),
        ("macos", _) => ("macos-universal", "tar.gz"),
        ("windows", "x86_64") => ("windows-x86_64", "zip"),
        ("windows", "aarch64") => ("windows-arm64", "zip"),
        _ => return None,
    };
    Some(format!("mp3rgain-{tag}-{plat}.{ext}"))
}

/// La versione installata, ad esempio "3.17.2" (`mp3rgain -v` stampa "mp3rgain version 3.17.2").
pub fn local_mp3rgain_version() -> Option<String> {
    let p = mp3rgain_path();
    if !p.is_file() {
        return None;
    }
    let out = command(&p).arg("-v").output().ok()?;
    if !out.status.success() {
        return None;
    }
    parse_mp3rgain_version(&String::from_utf8_lossy(&out.stdout))
}

/// `mp3rgain -v` stampa più righe; la prima è "mp3rgain version 3.17.2".
fn parse_mp3rgain_version(text: &str) -> Option<String> {
    text.lines()
        .next()?
        .split_whitespace()
        .last()
        .map(|v| v.trim_start_matches('v').to_string())
        .filter(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))
}

fn latest_mp3rgain_tag() -> Result<String> {
    let v = net::get_json("https://api.github.com/repos/M-Igashi/mp3rgain/releases/latest")?;
    v["tag_name"].as_str().map(str::to_string).ok_or_else(|| {
        anyhow!(tr!(
            "risposta GitHub senza tag_name",
            "GitHub reply without tag_name"
        ))
    })
}

/// Primo campo di un file `.sha256` ("hash  nome").
fn parse_sha256(text: &str) -> Option<String> {
    let h = text.split_whitespace().next()?.to_ascii_lowercase();
    (h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit())).then_some(h)
}

fn sha256_of(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut f = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = std::io::Read::read(&mut f, &mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn extract_tar_gz_binary(path: &Path, name: &str, dest: &Path) -> Result<()> {
    let file = std::io::BufReader::new(File::open(path)?);
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(file));
    for entry in archive.entries()? {
        let mut entry = entry?;
        let base = entry
            .path()?
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        if base == name {
            let out = dest.join(name);
            // si scrive accanto e si sostituisce: un vecchio file in uso non resta a metà
            let tmp = dest.join(format!("{name}.new"));
            entry.unpack(&tmp)?;
            make_executable(&tmp)?;
            fs::rename(&tmp, &out)?;
            return Ok(());
        }
    }
    bail!(tr!(
        "mp3rgain non trovato nell'archivio",
        "mp3rgain not found in the archive"
    ))
}

fn install_mp3rgain(tag: &str, status: &mut dyn FnMut(String)) -> Result<()> {
    let asset =
        mp3rgain_asset_for(std::env::consts::OS, std::env::consts::ARCH, tag).ok_or_else(|| {
            anyhow!(tr!(
                "piattaforma non supportata per mp3rgain",
                "platform not supported for mp3rgain"
            ))
        })?;
    let base = format!("https://github.com/M-Igashi/mp3rgain/releases/download/{tag}/{asset}");
    let tmp = data_dir().join(&asset);
    net::download(&base, &tmp, &mut |d, t| {
        status(tr!(
            format!("Scarico mp3rgain… {}", pct(d, t)),
            format!("Downloading mp3rgain… {}", pct(d, t))
        ))
    })?;
    // il checksum pubblicato accanto all'archivio: se non torna, non si installa nulla
    let expected = net::get_text(&format!("{base}.sha256"))
        .ok()
        .and_then(|t| parse_sha256(&t))
        .ok_or_else(|| {
            anyhow!(tr!(
                "checksum di mp3rgain non disponibile",
                "mp3rgain checksum not available"
            ))
        })?;
    if sha256_of(&tmp)? != expected {
        let _ = fs::remove_file(&tmp);
        bail!(tr!(
            "il checksum di mp3rgain non corrisponde: file scartato",
            "the mp3rgain checksum does not match: file discarded"
        ));
    }
    let dest = bin_dir();
    fs::create_dir_all(&dest)?;
    let name = format!("mp3rgain{EXE}");
    if asset.ends_with(".zip") {
        extract_zip(&tmp, &[&name], &dest)?;
    } else {
        extract_tar_gz_binary(&tmp, &name, &dest)?;
    }
    let _ = fs::remove_file(&tmp);
    Ok(())
}

/// Scarica mp3rgain se manca e lo aggiorna se esiste una versione più recente.
/// Ritorna la versione installata.
pub fn ensure_mp3rgain(status: &mut dyn FnMut(String)) -> Result<String> {
    match local_mp3rgain_version() {
        None => {
            let tag = latest_mp3rgain_tag()?;
            install_mp3rgain(&tag, status)
                .context(tr!("installazione di mp3rgain", "installing mp3rgain"))?;
        }
        Some(local) => {
            status(
                tr!(
                    "Controllo aggiornamenti di mp3rgain…",
                    "Checking for mp3rgain updates…"
                )
                .into(),
            );
            // se il controllo fallisce (offline, limite di richieste) si usa la versione locale
            if let Ok(tag) = latest_mp3rgain_tag() {
                if tag.trim_start_matches('v') != local {
                    status(tr!(
                        format!("Aggiorno mp3rgain {local} → {tag}…"),
                        format!("Updating mp3rgain {local} → {tag}…")
                    ));
                    install_mp3rgain(&tag, status)
                        .context(tr!("aggiornamento di mp3rgain", "updating mp3rgain"))?;
                }
            }
        }
    }
    local_mp3rgain_version().ok_or_else(|| {
        anyhow!(tr!(
            "mp3rgain non si avvia dopo l'installazione",
            "mp3rgain does not start after installation"
        ))
    })
}

// ─────────────────────────── estrazione archivi ───────────────────────────

fn extract_zip(zip_path: &Path, wanted: &[&str], dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    let mut archive = zip::ZipArchive::new(File::open(zip_path)?)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let entry_name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
        let base = Path::new(&entry_name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        if wanted.contains(&base.as_str()) {
            let out_path = dest.join(&base);
            let mut out = File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out)?;
            drop(out);
            make_executable(&out_path)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn extract_tar_xz(path: &Path, dest: &Path) -> Result<()> {
    let file = std::io::BufReader::new(File::open(path)?);
    let mut archive = tar::Archive::new(xz2::read::XzDecoder::new(file));
    for entry in archive.entries()? {
        let mut entry = entry?;
        let (name, in_bin) = {
            let p = entry.path()?;
            let name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let in_bin = p
                .parent()
                .and_then(|d| d.file_name())
                .map(|n| n == "bin")
                .unwrap_or(false);
            (name, in_bin)
        };
        if in_bin && (name == "ffmpeg" || name == "ffprobe") {
            let out = dest.join(&name);
            entry.unpack(&out)?;
            make_executable(&out)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tmpdir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dropall-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn extracts_wanted_files_from_zip_in_nested_dirs() {
        let dir = tmpdir("zip");
        let zip_path = dir.join("a.zip");
        {
            let mut w = zip::ZipWriter::new(File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default();
            w.start_file("ffmpeg-master/bin/ffmpeg.exe", opts).unwrap();
            w.write_all(b"FF").unwrap();
            w.start_file("ffmpeg-master/bin/ffprobe.exe", opts).unwrap();
            w.write_all(b"FP").unwrap();
            w.start_file("ffmpeg-master/doc/readme.txt", opts).unwrap();
            w.write_all(b"x").unwrap();
            w.finish().unwrap();
        }
        let out = dir.join("out");
        extract_zip(&zip_path, &["ffmpeg.exe", "ffprobe.exe"], &out).unwrap();
        assert_eq!(fs::read(out.join("ffmpeg.exe")).unwrap(), b"FF");
        assert_eq!(fs::read(out.join("ffprobe.exe")).unwrap(), b"FP");
        assert!(!out.join("readme.txt").exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn extracts_ffmpeg_from_tar_xz() {
        let dir = tmpdir("tarxz");
        let archive = dir.join("a.tar.xz");
        {
            let enc = xz2::write::XzEncoder::new(File::create(&archive).unwrap(), 1);
            let mut tb = tar::Builder::new(enc);
            for (name, data) in [
                ("ff-master/bin/ffmpeg", &b"FF"[..]),
                ("ff-master/bin/ffprobe", b"FP"),
                ("ff-master/LICENSE", b"L"),
            ] {
                let mut h = tar::Header::new_gnu();
                h.set_size(data.len() as u64);
                h.set_mode(0o644);
                h.set_cksum();
                tb.append_data(&mut h, name, data).unwrap();
            }
            tb.into_inner().unwrap().finish().unwrap();
        }
        let out = dir.join("out");
        fs::create_dir_all(&out).unwrap();
        extract_tar_xz(&archive, &out).unwrap();
        assert_eq!(fs::read(out.join("ffmpeg")).unwrap(), b"FF");
        assert!(out.join("ffprobe").exists());
        assert!(!out.join("LICENSE").exists());
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(out.join("ffmpeg"))
                .unwrap()
                .permissions()
                .mode()
                & 0o111,
            0o111
        );
    }

    #[test]
    fn mp3rgain_asset_names_follow_the_release_page() {
        let n = |os, arch| mp3rgain_asset_for(os, arch, "v3.17.2");
        assert_eq!(
            n("linux", "x86_64").unwrap(),
            "mp3rgain-v3.17.2-linux-x86_64.tar.gz"
        );
        assert_eq!(
            n("linux", "aarch64").unwrap(),
            "mp3rgain-v3.17.2-linux-arm64.tar.gz"
        );
        assert_eq!(
            n("macos", "aarch64").unwrap(),
            "mp3rgain-v3.17.2-macos-universal.tar.gz"
        );
        assert_eq!(
            n("macos", "x86_64").unwrap(),
            "mp3rgain-v3.17.2-macos-universal.tar.gz"
        );
        assert_eq!(
            n("windows", "x86_64").unwrap(),
            "mp3rgain-v3.17.2-windows-x86_64.zip"
        );
        assert!(n("freebsd", "x86_64").is_none());
    }

    #[test]
    fn sha256_file_is_read_and_checked() {
        let h = "a".repeat(64);
        assert_eq!(parse_sha256(&format!("{h}  mp3rgain.zip\n")).unwrap(), h);
        assert!(parse_sha256("non è un hash").is_none());
        let d = tmpdir("sha");
        let f = d.join("x");
        fs::write(&f, b"abc").unwrap();
        assert_eq!(
            sha256_of(&f).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn mp3rgain_is_extracted_from_a_tar_gz() {
        let d = tmpdir("m3r");
        let archive = d.join("a.tar.gz");
        {
            let enc = flate2::write::GzEncoder::new(
                File::create(&archive).unwrap(),
                flate2::Compression::fast(),
            );
            let mut tb = tar::Builder::new(enc);
            let data = b"BIN";
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            h.set_cksum();
            tb.append_data(&mut h, "mp3rgain", &data[..]).unwrap();
            tb.into_inner().unwrap().finish().unwrap();
        }
        let out = d.join("out");
        fs::create_dir_all(&out).unwrap();
        extract_tar_gz_binary(&archive, "mp3rgain", &out).unwrap();
        assert_eq!(fs::read(out.join("mp3rgain")).unwrap(), b"BIN");
        assert!(extract_tar_gz_binary(&archive, "altro", &out).is_err());
    }

    #[test]
    fn mp3rgain_version_is_read_from_the_first_line() {
        let out = "mp3rgain version 3.17.2\nA modern mp3gain replacement written in Rust\n\nEach gain step = 1.5051 dB\n";
        assert_eq!(parse_mp3rgain_version(out).unwrap(), "3.17.2");
        assert!(parse_mp3rgain_version("").is_none());
        assert!(parse_mp3rgain_version("errore\n").is_none());
    }
}
