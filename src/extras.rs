// SPDX-License-Identifier: GPL-3.0-or-later
//! Funzioni di contorno prese dai gestori di download più completi: categorie di file,
//! importazione di elenchi, azione a fine download, avvio con il sistema, ricerca dei file
//! collegati da una pagina web. Qui c'è solo logica pura, facile da provare.
use crate::tr;

// ---------------------------------------------------------------- categorie

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Video,
    Music,
    Documents,
    Archives,
    Programs,
    Images,
    Other,
}

const VIDEO: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "mpg", "mpeg",
];
const MUSIC: &[&str] = &["mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "wma"];
const DOCS: &[&str] = &[
    "pdf", "doc", "docx", "odt", "xls", "xlsx", "ods", "ppt", "pptx", "odp", "txt", "epub", "csv",
];
const ARCHIVES: &[&str] = &["zip", "rar", "7z", "tar", "gz", "xz", "bz2", "zst", "tgz"];
const PROGRAMS: &[&str] = &[
    "exe", "msi", "dmg", "pkg", "deb", "rpm", "appimage", "apk", "iso", "img",
];
const IMAGES: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "svg",
];

pub fn extension(file_name: &str) -> String {
    let name = file_name.split(['?', '#']).next().unwrap_or(file_name);
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.contains(['/', '\\']) => ext.to_lowercase(),
        _ => String::new(),
    }
}

pub fn category_of(file_name: &str) -> Category {
    let e = extension(file_name);
    let e = e.as_str();
    if VIDEO.contains(&e) {
        Category::Video
    } else if MUSIC.contains(&e) {
        Category::Music
    } else if DOCS.contains(&e) {
        Category::Documents
    } else if ARCHIVES.contains(&e) {
        Category::Archives
    } else if PROGRAMS.contains(&e) {
        Category::Programs
    } else if IMAGES.contains(&e) {
        Category::Images
    } else {
        Category::Other
    }
}

impl Category {
    /// Nome della sottocartella; `None` per i file che non rientrano in nessuna categoria.
    pub fn folder(self) -> Option<&'static str> {
        Some(match self {
            Category::Video => "Video",
            Category::Music => tr!("Musica", "Music"),
            Category::Documents => tr!("Documenti", "Documents"),
            Category::Archives => tr!("Compressi", "Compressed"),
            Category::Programs => tr!("Programmi", "Programs"),
            Category::Images => tr!("Immagini", "Images"),
            Category::Other => return None,
        })
    }
}

// ---------------------------------------------------------------- elenchi

/// Righe utili di un file di elenco: una per riga, senza righe vuote né commenti (`#`).
pub fn parse_list(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

// ---------------------------------------------------------------- a fine download

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AfterAll {
    #[default]
    Nothing,
    Quit,
    Sleep,
    Shutdown,
}

impl AfterAll {
    pub const ALL: [AfterAll; 4] = [
        AfterAll::Nothing,
        AfterAll::Quit,
        AfterAll::Sleep,
        AfterAll::Shutdown,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AfterAll::Nothing => tr!("Non fare niente", "Do nothing"),
            AfterAll::Quit => tr!("Chiudi Dropall", "Close Dropall"),
            AfterAll::Sleep => tr!(
                "Metti il computer in sospensione",
                "Put the computer to sleep"
            ),
            AfterAll::Shutdown => tr!("Spegni il computer", "Shut the computer down"),
        }
    }
}

/// Comando da eseguire per sospendere o spegnere (`os` come in `std::env::consts::OS`).
/// `None` per le azioni che non servono comandi.
pub fn power_command(a: AfterAll, os: &str) -> Option<(&'static str, Vec<&'static str>)> {
    match (a, os) {
        (AfterAll::Shutdown, "windows") => Some(("shutdown", vec!["/s", "/t", "0"])),
        (AfterAll::Sleep, "windows") => Some((
            "rundll32.exe",
            vec!["powrprof.dll,SetSuspendState", "0,1,0"],
        )),
        (AfterAll::Shutdown, "macos") => Some((
            "osascript",
            vec!["-e", "tell application \"System Events\" to shut down"],
        )),
        (AfterAll::Sleep, "macos") => Some(("pmset", vec!["sleepnow"])),
        (AfterAll::Shutdown, _) => Some(("systemctl", vec!["poweroff"])),
        (AfterAll::Sleep, _) => Some(("systemctl", vec!["suspend"])),
        _ => None,
    }
}

// ---------------------------------------------------------------- avvio con il sistema

/// Voce `.desktop` per l'avvio automatico su Linux.
pub fn autostart_desktop_entry(exe: &str) -> String {
    #[cfg(target_os = "linux")]
    let exe = crate::menu::quote_exec(exe);
    #[cfg(not(target_os = "linux"))]
    let exe = format!("\"{exe}\"");
    format!(
        "[Desktop Entry]\nType=Application\nName=Dropall\nExec={exe}\nX-GNOME-Autostart-enabled=true\nTerminal=false\n"
    )
}

/// File `.plist` per l'avvio automatico su macOS.
pub fn autostart_plist(exe: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>org.dropall.Dropall</string><key>ProgramArguments</key><array><string>{exe}</string></array><key>RunAtLoad</key><true/></dict></plist>\n"
    )
}

/// File da avviare con il sistema. Un'AppImage in esecuzione vive in una cartella temporanea
/// che sparisce alla chiusura: va registrato il file `.AppImage`, non il programma al suo interno.
fn autostart_exe(
    appimage: Option<std::path::PathBuf>,
    current: std::path::PathBuf,
) -> std::path::PathBuf {
    appimage
        .filter(|_| cfg!(target_os = "linux"))
        .filter(|p| p.is_absolute())
        .unwrap_or(current)
}

/// Attiva o disattiva l'avvio di Dropall con il sistema.
pub fn set_autostart(on: bool) -> anyhow::Result<()> {
    use anyhow::Context;
    let exe = autostart_exe(
        std::env::var_os("APPIMAGE").map(Into::into),
        std::env::current_exe().context("percorso del programma")?,
    );
    let exe = exe.to_string_lossy().to_string();
    match std::env::consts::OS {
        "windows" => {
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            let mut c = crate::tools::command("reg");
            if on {
                c.args(["add", key, "/v", "Dropall", "/t", "REG_SZ", "/d"])
                    .arg(format!("\"{exe}\""))
                    .arg("/f");
            } else {
                c.args(["delete", key, "/v", "Dropall", "/f"]);
            }
            let _ = c.output().context("reg")?;
        }
        "macos" => {
            let home = std::env::var("HOME").unwrap_or_default();
            let path =
                std::path::Path::new(&home).join("Library/LaunchAgents/org.dropall.Dropall.plist");
            if on {
                if let Some(p) = path.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::write(&path, autostart_plist(&exe))?;
            } else {
                let _ = std::fs::remove_file(&path);
            }
        }
        _ => {
            let base = std::env::var("XDG_CONFIG_HOME")
                .ok()
                .filter(|s| !s.is_empty())
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::var("HOME")
                        .ok()
                        .map(|h| std::path::Path::new(&h).join(".config"))
                })
                .context("cartella di configurazione")?;
            let path = base.join("autostart/dropall.desktop");
            if on {
                std::fs::create_dir_all(path.parent().unwrap())?;
                std::fs::write(&path, autostart_desktop_entry(&exe))?;
            } else {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- file di una pagina web

#[derive(Clone, Debug, PartialEq)]
pub struct SiteFile {
    pub url: String,
    pub name: String,
}

const SITE_EXT: &[&[&str]] = &[VIDEO, MUSIC, DOCS, ARCHIVES, PROGRAMS, IMAGES];

fn is_site_file(ext: &str) -> bool {
    SITE_EXT.iter().any(|l| l.contains(&ext))
}

/// Trasforma un indirizzo trovato in una pagina in un indirizzo completo.
pub fn resolve_link(base: &str, href: &str) -> Option<String> {
    let href = href.trim().split('#').next().unwrap_or("").trim();
    if href.is_empty() || href.starts_with(['#', '?']) {
        return None;
    }
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Some(href.to_string());
    }
    if lower.contains(':') && !lower.starts_with("//") && !href.starts_with('/') {
        // mailto:, javascript:, data: ...
        let scheme_end = lower.find(':').unwrap_or(0);
        if !lower[..scheme_end].contains(['/', '.']) {
            return None;
        }
    }
    let (scheme, rest) = base.split_once("://")?;
    let host_end = rest.find('/').unwrap_or(rest.len());
    let origin = format!("{scheme}://{}", &rest[..host_end]);
    if let Some(r) = href.strip_prefix("//") {
        return Some(format!("{scheme}://{r}"));
    }
    if href.starts_with('/') {
        return Some(format!("{origin}{href}"));
    }
    let path = rest[host_end..].split(['?', '#']).next().unwrap_or("");
    let dir = match path.rfind('/') {
        Some(i) => &path[..=i],
        None => "/",
    };
    // risolve ./ e ../
    let mut parts: Vec<&str> = dir.split('/').filter(|s| !s.is_empty()).collect();
    let mut tail: Vec<&str> = Vec::new();
    for seg in href.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            s => tail.push(s),
        }
    }
    parts.extend(tail);
    let mut out = format!("{origin}/{}", parts.join("/"));
    if href.ends_with('/') {
        out.push('/');
    }
    Some(out)
}

/// I file scaricabili collegati da una pagina HTML, senza doppioni e nell'ordine in cui compaiono.
pub fn extract_links(html: &str, base: &str) -> Vec<SiteFile> {
    let lower = html.to_ascii_lowercase();
    let mut out: Vec<SiteFile> = Vec::new();
    let mut from = 0;
    while let Some(i) = lower[from..].find("href") {
        let at = from + i + 4;
        from = at;
        let rest = html[at..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            continue;
        };
        let Some(end) = rest[1..].find(q) else {
            continue;
        };
        let href = &rest[1..1 + end];
        let Some(url) = resolve_link(base, href) else {
            continue;
        };
        let path = url.split(['?', '#']).next().unwrap_or(&url);
        if !is_site_file(&extension(path)) {
            continue;
        }
        if out.iter().any(|f| f.url == url) {
            continue;
        }
        let name = crate::dm::name_from_url(&url);
        out.push(SiteFile { url, name });
    }
    out
}

// ---------------------------------------------------------------- varie

/// Codifica un testo per metterlo in un indirizzo web.
pub fn pct_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Indirizzo per aprire una segnalazione già compilata con versione e sistema.
pub fn issue_url(version: &str, ytdlp: &str) -> String {
    let body = format!(
        "Versione di Dropall: {version}\nSistema: {} {}\nyt-dlp: {ytdlp}\n\nCosa è successo:\n\nCosa ti aspettavi:\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    format!(
        "https://github.com/marcogiannini/dropall/issues/new?title={}&body={}",
        pct_encode("Segnalazione"),
        pct_encode(&body)
    )
}

/// Apre un indirizzo nel browser predefinito.
pub fn open_url(url: &str) {
    let _ = if cfg!(windows) {
        crate::tools::command("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
}

/// Posizioni dei testi che contengono tutte le parole cercate (senza badare alle maiuscole).
pub fn filter_indices(labels: &[String], query: &str) -> Vec<usize> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    labels
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            let l = l.to_lowercase();
            words.iter().all(|w| l.contains(w))
        })
        .map(|(i, _)| i)
        .collect()
}

// ---------------------------------------------------------------- nomi dei file

/// Modello yt-dlp per il nome dei file di video e musica.
/// Nome del sito di un indirizzo (senza porta né «www.»), per le cartelle per sito.
pub fn host_of(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host);
    let host = host.strip_prefix("www.").unwrap_or(host);
    crate::downloader::sanitize(host)
}

/// Prefisso di cartella del modello di nome: per canale o per sito (vuoto se non richiesto).
pub fn folder_prefix(by: &str) -> &'static str {
    match by {
        "channel" => "%(channel,uploader|Altro)s/",
        "site" => "%(extractor_key)s/",
        _ => "",
    }
}

pub fn name_template(style: &str) -> &'static str {
    match style {
        "title" => "%(title).150B.%(ext)s",
        "channel" => "%(playlist_index&{} - |)s%(uploader&{} - |)s%(title).130B.%(ext)s",
        "id" => "%(title).120B [%(id)s].%(ext)s",
        _ => "%(playlist_index&{} - |)s%(title).150B.%(ext)s",
    }
}

pub const NAME_STYLES: [&str; 4] = ["default", "title", "channel", "id"];

pub fn name_style_label(style: &str) -> &'static str {
    match style {
        "title" => tr!("Solo il titolo", "Title only"),
        "channel" => tr!("Canale – titolo", "Channel – title"),
        "id" => tr!("Titolo [codice del video]", "Title [video id]"),
        _ => tr!(
            "Numero – titolo (consigliato)",
            "Number – title (recommended)"
        ),
    }
}

// ---------------------------------------------------------------- riprova

/// Ha senso riprovare? No se l'errore dipende dall'indirizzo o dal disco e non dalla rete.
pub fn is_retryable(err: &str) -> bool {
    let e = err.to_lowercase();
    const STOP: [&str; 12] = [
        "401",
        "403",
        "404",
        "410",
        "spazio",
        "space",
        "permission",
        "permess",
        "denied",
        "not found",
        "non trovato",
        "disco",
    ];
    !STOP.iter().any(|s| e.contains(s))
}

/// Secondi da aspettare prima del tentativo `n` (1, 2, 3…).
pub fn retry_delay_secs(n: u8) -> u64 {
    match n {
        0 | 1 => 5,
        2 => 20,
        _ => 60,
    }
}

// ---------------------------------------------------------------- impronta SHA-256

/// Impronta SHA-256 di un file, in esadecimale minuscolo.
pub fn sha256_file(path: &std::path::Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Porta l'impronta incollata dall'utente alla forma «64 cifre esadecimali minuscole».
/// Accetta anche «sha256:…» e righe come «hash  nomefile».
pub fn normalize_hash(s: &str) -> Option<String> {
    let first = s.split_whitespace().next()?;
    let first = first
        .trim_start_matches("sha256:")
        .trim_start_matches("SHA256:")
        .trim_start_matches("SHA256=");
    let h = first.to_lowercase();
    (h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit())).then_some(h)
}

// ---------------------------------------------------------------- appunti

/// Gli appunti contengono (solo) un link da scaricare?
pub fn looks_like_link(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() || s.len() > 2000 || s.contains(char::is_whitespace) {
        return false;
    }
    let l = s.to_lowercase();
    l.starts_with("http://") || l.starts_with("https://") || l.starts_with("magnet:?")
}

// ---------------------------------------------------------------- velocità a orari

/// `now` cade nella fascia da `from` a `to` (minuti dalla mezzanotte)? Vale anche a cavallo della mezzanotte.
pub fn in_window(now: u16, from: u16, to: u16) -> bool {
    if from == to {
        false
    } else if from < to {
        now >= from && now < to
    } else {
        now >= from || now < to
    }
}

/// Limite in vigore adesso: quello notturno nella fascia, altrimenti quello normale.
pub fn effective_limit(sched: bool, day: u32, night: u32, now: u16, from: u16, to: u16) -> u32 {
    if sched && in_window(now, from, to) {
        night
    } else {
        day
    }
}

pub fn now_minutes() -> u16 {
    use chrono::Timelike;
    let t = chrono::Local::now();
    (t.hour() * 60 + t.minute()) as u16
}

// ---------------------------------------------------------------- cronologia dei video

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct HistJob {
    pub label: String,
    pub ok: bool,
    pub detail: String,
    /// fermato dall'utente: si può riprendere
    #[serde(default)]
    pub paused: bool,
    /// quello che serve per riprovarlo
    #[serde(default)]
    pub job: Option<crate::downloader::Job>,
    /// file salvati, per aprirli dall'elenco
    #[serde(default)]
    pub files: Vec<std::path::PathBuf>,
    /// cartella dei pezzi rimasti a metà
    #[serde(default)]
    pub temp: std::path::PathBuf,
}

fn history_path() -> Option<std::path::PathBuf> {
    crate::tools::config_dir().map(|d| d.join("history.json"))
}

pub fn load_history() -> Vec<HistJob> {
    history_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_history(items: &[HistJob]) {
    if let Some(p) = history_path() {
        let keep = &items[items.len().saturating_sub(300)..];
        if let Ok(t) = serde_json::to_string(keep) {
            let _ = std::fs::create_dir_all(p.parent().unwrap_or(std::path::Path::new(".")));
            let _ = std::fs::write(p, t);
        }
    }
}

// ---------------------------------------------------------------- anteprima

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    pub title: String,
    pub channel: String,
    pub duration_secs: Option<u64>,
    /// numero di video, se è una playlist
    pub entries: Option<usize>,
    pub best_height: Option<u64>,
    pub size_bytes: Option<u64>,
    /// i primi video di una playlist: titolo e durata
    pub items: Vec<(String, Option<u64>)>,
}

/// Legge il JSON di `yt-dlp --dump-single-json`.
pub fn parse_preview(json: &str) -> Option<Preview> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let title = s("title");
    if title.is_empty() {
        return None;
    }
    let channel = {
        let c = s("channel");
        if c.is_empty() {
            s("uploader")
        } else {
            c
        }
    };
    let entries = v.get("entries").and_then(|e| e.as_array()).map(|a| a.len());
    let formats = v.get("formats").and_then(|f| f.as_array());
    let best_height = formats.and_then(|f| {
        f.iter()
            .filter_map(|x| x.get("height").and_then(|h| h.as_u64()))
            .max()
    });
    let size_bytes = formats.and_then(|f| {
        f.iter()
            .filter_map(|x| {
                x.get("filesize")
                    .and_then(|s| s.as_u64())
                    .or_else(|| x.get("filesize_approx").and_then(|s| s.as_u64()))
            })
            .max()
    });
    let items = v
        .get("entries")
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .map(|x| {
                    (
                        x.get("title")
                            .and_then(|t| t.as_str())
                            .unwrap_or("?")
                            .to_string(),
                        x.get("duration").and_then(|d| d.as_f64()).map(|d| d as u64),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Preview {
        items,
        title,
        channel,
        duration_secs: v.get("duration").and_then(|d| d.as_f64()).map(|d| d as u64),
        entries,
        best_height,
        size_bytes,
    })
}

/// Chiede a yt-dlp i dati del video (o della playlist) senza scaricarlo.
pub fn run_preview(url: &str, cfg: &crate::config::Config) -> Result<Preview, String> {
    use std::process::Stdio;
    let mut a: Vec<String> = vec![
        "--dump-single-json".into(),
        "--flat-playlist".into(),
        "--skip-download".into(),
        "--no-warnings".into(),
        "--playlist-items".into(),
        "1:50".into(),
    ];
    if !cfg.cookies_browser.is_empty() {
        a.push("--cookies-from-browser".into());
        a.push(cfg.cookies_browser.clone());
    }
    a.extend(crate::net::ytdlp_proxy_args(
        &cfg.proxy_mode,
        &cfg.proxy_url,
    ));
    a.push("--".into());
    a.push(url.to_string());
    let out = crate::tools::command(crate::tools::ytdlp_path())
        .args(&a)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    parse_preview(&text).ok_or_else(|| {
        let err = String::from_utf8_lossy(&out.stderr);
        err.lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("nessun dato")
            .to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_by_extension() {
        assert_eq!(category_of("film.MKV"), Category::Video);
        assert_eq!(category_of("canzone.mp3"), Category::Music);
        assert_eq!(category_of("relazione.pdf"), Category::Documents);
        assert_eq!(category_of("backup.tar.gz"), Category::Archives);
        assert_eq!(category_of("setup.exe"), Category::Programs);
        assert_eq!(category_of("foto.jpeg?x=1"), Category::Images);
        assert_eq!(category_of("senza_estensione"), Category::Other);
        assert_eq!(category_of(".nascosto"), Category::Other);
        assert!(Category::Other.folder().is_none());
        assert!(Category::Video.folder().is_some());
    }

    #[test]
    fn list_skips_blank_and_comments() {
        let t = "# i miei link\n\n https://a.example/x.zip \n   \n#altro\nmagnet:?xt=urn:btih:1\n";
        assert_eq!(
            parse_list(t),
            vec!["https://a.example/x.zip", "magnet:?xt=urn:btih:1"]
        );
    }

    #[test]
    fn power_commands_per_os() {
        assert_eq!(power_command(AfterAll::Nothing, "linux"), None);
        assert_eq!(power_command(AfterAll::Quit, "windows"), None);
        assert_eq!(
            power_command(AfterAll::Shutdown, "windows"),
            Some(("shutdown", vec!["/s", "/t", "0"]))
        );
        assert_eq!(
            power_command(AfterAll::Sleep, "macos"),
            Some(("pmset", vec!["sleepnow"]))
        );
        assert_eq!(
            power_command(AfterAll::Shutdown, "linux"),
            Some(("systemctl", vec!["poweroff"]))
        );
    }

    #[test]
    fn autostart_files_name_the_program() {
        assert!(autostart_desktop_entry("/opt/dropall").contains("Exec=\"/opt/dropall\""));
        assert!(autostart_plist("/Applications/Dropall")
            .contains("<string>/Applications/Dropall</string>"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn autostart_uses_the_appimage_file() {
        let inside = || std::path::PathBuf::from("/tmp/.mount_dropalX/usr/bin/dropall");
        let file = std::path::PathBuf::from("/home/a/dropall.AppImage");
        assert_eq!(autostart_exe(Some(file.clone()), inside()), file);
        assert_eq!(autostart_exe(None, inside()), inside());
    }

    #[test]
    fn links_are_resolved() {
        let b = "https://example.org/a/b/pagina.html?x=1";
        assert_eq!(
            resolve_link(b, "file.zip").unwrap(),
            "https://example.org/a/b/file.zip"
        );
        assert_eq!(
            resolve_link(b, "../c/file.zip").unwrap(),
            "https://example.org/a/c/file.zip"
        );
        assert_eq!(
            resolve_link(b, "/root.pdf").unwrap(),
            "https://example.org/root.pdf"
        );
        assert_eq!(
            resolve_link(b, "//cdn.example.net/x.mp3").unwrap(),
            "https://cdn.example.net/x.mp3"
        );
        assert_eq!(
            resolve_link(b, "https://altro.it/y.iso#top").unwrap(),
            "https://altro.it/y.iso"
        );
        assert!(resolve_link(b, "mailto:qualcuno@example.org").is_none());
        assert!(resolve_link(b, "javascript:void(0)").is_none());
        assert!(resolve_link(b, "#in-pagina").is_none());
    }

    #[test]
    fn encoding_and_issue_url() {
        assert_eq!(pct_encode("a b&c/è"), "a%20b%26c%2F%C3%A8");
        let u = issue_url("0.20.0", "2026.11.20");
        assert!(u.starts_with("https://github.com/marcogiannini/dropall/issues/new?title="));
        assert!(u.contains("0.20.0") && !u.contains(' '));
    }

    #[test]
    fn command_filter_matches_all_words() {
        let l: Vec<String> = ["Vai a Scarica", "Metti in pausa tutto", "Cerca nell'elenco"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(filter_indices(&l, ""), vec![0, 1, 2]);
        assert_eq!(filter_indices(&l, "PAUSA tutto"), vec![1]);
        assert_eq!(filter_indices(&l, "cerca vai"), Vec::<usize>::new());
    }

    #[test]
    fn name_styles_and_retry_rules() {
        assert_eq!(name_template("title"), "%(title).150B.%(ext)s");
        assert_eq!(name_template("boh"), name_template("default"));
        assert!(NAME_STYLES
            .iter()
            .all(|s| name_template(s).ends_with("%(ext)s")));
        assert!(is_retryable("connection reset by peer"));
        assert!(!is_retryable("HTTP 404 Not Found"));
        assert!(!is_retryable("No space left on device"));
        assert!(retry_delay_secs(1) < retry_delay_secs(3));
    }

    #[test]
    fn host_names_for_folders() {
        assert_eq!(host_of("https://www.esempio.it:8080/a/b.mp4"), "esempio.it");
        assert_eq!(host_of("http://user@cdn.sito.org/x?y=1"), "cdn.sito.org");
        assert_eq!(folder_prefix("none"), "");
        assert!(folder_prefix("channel").ends_with('/'));
    }

    #[test]
    fn sha256_known_vector_and_normalizing() {
        let dir = std::env::temp_dir().join(format!("dropall-sha-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("abc.txt");
        std::fs::write(&f, b"abc").unwrap();
        let h = sha256_file(&f).unwrap();
        assert_eq!(
            h,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            normalize_hash(&format!("SHA256:{}  abc.txt", h.to_uppercase())),
            Some(h)
        );
        assert_eq!(normalize_hash("troppo corto"), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn clipboard_links_and_night_window() {
        assert!(looks_like_link("https://example.com/a.zip"));
        assert!(looks_like_link(" magnet:?xt=urn:btih:abc "));
        assert!(!looks_like_link("ciao https://example.com"));
        assert!(!looks_like_link(""));
        // 22:00–07:00 attraversa la mezzanotte
        assert!(in_window(23 * 60, 22 * 60, 7 * 60));
        assert!(in_window(3 * 60, 22 * 60, 7 * 60));
        assert!(!in_window(12 * 60, 22 * 60, 7 * 60));
        assert!(!in_window(100, 600, 600));
        assert_eq!(effective_limit(true, 500, 0, 60, 22 * 60, 7 * 60), 0);
        assert_eq!(effective_limit(false, 500, 0, 60, 22 * 60, 7 * 60), 500);
    }

    #[test]
    fn preview_json_is_read() {
        let j = r#"{"title":"Lezione 1","channel":"Impasti","duration":125.4,
            "formats":[{"height":720,"filesize":1000},{"height":1080,"filesize_approx":5000}]}"#;
        let p = parse_preview(j).unwrap();
        assert_eq!(p.title, "Lezione 1");
        assert_eq!(p.channel, "Impasti");
        assert_eq!(p.duration_secs, Some(125));
        assert_eq!(p.best_height, Some(1080));
        assert_eq!(p.size_bytes, Some(5000));
        assert!(parse_preview("{}").is_none());
        let pl = parse_preview(r#"{"title":"Lista","entries":[{},{}]}"#).unwrap();
        assert_eq!(pl.entries, Some(2));
    }

    #[test]
    fn site_files_are_found_once() {
        let html = r#"<a href="docs/guida.pdf">g</a> <A HREF='/musica/brano.mp3'>b</A>
            <a href="pagina2.html">p</a> <a href="docs/guida.pdf">di nuovo</a>
            <a href="mailto:x@y.z">m</a> <a class="x" href = "setup.exe?v=2">s</a>"#;
        let v = extract_links(html, "https://example.org/sito/index.html");
        let urls: Vec<&str> = v.iter().map(|f| f.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://example.org/sito/docs/guida.pdf",
                "https://example.org/musica/brano.mp3",
                "https://example.org/sito/setup.exe?v=2",
            ]
        );
        assert_eq!(v[0].name, "guida.pdf");
    }
}
