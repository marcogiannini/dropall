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
    format!(
        "[Desktop Entry]\nType=Application\nName=Dropall\nExec=\"{exe}\"\nX-GNOME-Autostart-enabled=true\nTerminal=false\n"
    )
}

/// File `.plist` per l'avvio automatico su macOS.
pub fn autostart_plist(exe: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>org.dropall.Dropall</string><key>ProgramArguments</key><array><string>{exe}</string></array><key>RunAtLoad</key><true/></dict></plist>\n"
    )
}

/// Attiva o disattiva l'avvio di Dropall con il sistema.
pub fn set_autostart(on: bool) -> anyhow::Result<()> {
    use anyhow::Context;
    let exe = std::env::current_exe().context("percorso del programma")?;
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
