// SPDX-License-Identifier: GPL-3.0-or-later
//! Voce nel menu delle applicazioni e icona su Linux.
//!
//! Un'AppImage è un file solo e non si registra da sola: al primo avvio Dropall crea la propria
//! voce e la propria icona nella cartella personale, e le corregge se il file viene spostato.
//! Le voci create da altri programmi, o modificate a mano, non vengono toccate.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const ICON: &[u8] = include_bytes!("../assets/icon.png");
const TEMPLATE: &str = include_str!("../packaging/linux/dropall.desktop");
/// Riga che distingue le voci create da Dropall da tutte le altre.
const MARKER: &str = "X-Dropall-Managed=true";

/// Da chiamare all'avvio, fuori dal thread dell'interfaccia. Senza AppImage non fa nulla:
/// un pacchetto della distribuzione o Flatpak installa già la sua voce.
pub fn integrate() {
    let Some(appimage) = std::env::var_os("APPIMAGE").map(PathBuf::from) else {
        return;
    };
    let Some(dirs) = directories::BaseDirs::new() else {
        return;
    };
    if !appimage.is_absolute() || !appimage.is_file() {
        return;
    }
    // riscrive la voce di avvio automatico: le versioni fino alla 0.29.0 ci mettevano un percorso
    // temporaneo, e il file può essere stato spostato
    if crate::config::Config::load().autostart {
        let _ = crate::extras::set_autostart(true);
    }
    let state = crate::tools::data_dir().join("menu-entry");
    if let Ok(true) = integrate_in(dirs.data_dir(), &state, &appimage) {
        // aggiorna l'elenco dei programmi che aprono link magnet e file .torrent
        let _ = std::process::Command::new("update-desktop-database")
            .arg(dirs.data_dir().join("applications"))
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// Crea o corregge voce e icona. Restituisce `true` se la voce è stata scritta.
fn integrate_in(data_home: &Path, state: &Path, appimage: &Path) -> io::Result<bool> {
    let Some(path) = appimage.to_str().filter(|p| !p.contains(['\n', '\r'])) else {
        return Ok(false);
    };
    let apps = data_home.join("applications");
    let file = apps.join("dropall.desktop");
    let wanted = entry(path);
    let write = match fs::read_to_string(&file) {
        Ok(text) if text.lines().any(|l| l == MARKER) => text != wanted,
        Ok(_) => false, // di qualcun altro: resta com'è
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if listed_elsewhere(&apps, path) {
                return Ok(false);
            }
            // già creata per questo stesso file e poi sparita: l'ha tolta l'utente
            if fs::read_to_string(state).is_ok_and(|s| s == path) {
                return Ok(false);
            }
            true
        }
        Err(e) => return Err(e),
    };
    // prima l'icona: quando il menu vede la voce nuova, la trova già
    install_icon(&data_home.join("icons/hicolor"))?;
    if write {
        fs::create_dir_all(&apps)?;
        let tmp = apps.join(".dropall.desktop.tmp");
        fs::write(&tmp, wanted)?;
        fs::rename(&tmp, &file)?;
        if let Some(dir) = state.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(state, path)?;
    }
    Ok(write)
}

/// C'è già una voce (per esempio di AppImageLauncher) che avvia proprio questo file?
fn listed_elsewhere(apps: &Path, path: &str) -> bool {
    let Ok(dir) = fs::read_dir(apps) else {
        return false;
    };
    dir.flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "desktop"))
        .filter_map(|p| fs::read_to_string(p).ok())
        .any(|t| {
            t.lines()
                .any(|l| l.starts_with("Exec=") && l.contains(path))
        })
}

fn entry(path: &str) -> String {
    let mut out = String::new();
    for line in TEMPLATE.lines() {
        if line.starts_with("Exec=") {
            out.push_str(&format!("Exec={} %U", quote_exec(path)));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out.push_str(MARKER);
    out.push('\n');
    out
}

/// Percorso tra virgolette secondo la Desktop Entry Specification: prima le regole di `Exec`,
/// poi quelle delle stringhe, che raddoppiano ogni barra rovesciata.
pub fn quote_exec(path: &str) -> String {
    let mut quoted = String::from("\"");
    for c in path.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(c);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted.replace('\\', "\\\\")
}

fn install_icon(theme: &Path) -> io::Result<()> {
    let dir = theme.join("256x256/apps");
    let icon = dir.join("dropall.png");
    if !icon.is_file() {
        fs::create_dir_all(&dir)?;
        // ridotta alla misura della cartella; se non riesce va bene anche l'originale
        let small = image::load_from_memory_with_format(ICON, image::ImageFormat::Png)
            .ok()
            .and_then(|img| {
                let mut out = io::Cursor::new(Vec::new());
                img.resize(256, 256, image::imageops::FilterType::Lanczos3)
                    .write_to(&mut out, image::ImageFormat::Png)
                    .ok()?;
                Some(out.into_inner())
            });
        fs::write(&icon, small.as_deref().unwrap_or(ICON))?;
    }
    // I menu rileggono le icone solo se cambia la data della cartella del tema, e finché è
    // più vecchia si fidano di `icon-theme.cache`: senza questo passo l'icona può non comparire.
    if fs::metadata(theme)?.modified()? < fs::metadata(&icon)?.modified()? {
        let probe = theme.join(".dropall-refresh");
        fs::write(&probe, b"")?;
        fs::remove_file(&probe)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Home(PathBuf);
    impl Home {
        fn new(name: &str) -> Self {
            let d =
                std::env::temp_dir().join(format!("dropall-menu-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Home(d)
        }
        fn run(&self, path: &str) -> bool {
            integrate_in(&self.0, &self.0.join("stato/menu-entry"), Path::new(path)).unwrap()
        }
        fn entry(&self) -> PathBuf {
            self.0.join("applications/dropall.desktop")
        }
        fn icon(&self) -> PathBuf {
            self.0.join("icons/hicolor/256x256/apps/dropall.png")
        }
    }
    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn creates_once_and_follows_the_file() {
        let h = Home::new("crea");
        assert!(h.run("/home/a/Dropall.AppImage"));
        let t = fs::read_to_string(h.entry()).unwrap();
        assert!(t.contains("\nExec=\"/home/a/Dropall.AppImage\" %U\n"));
        assert!(t.contains("\nIcon=dropall\n"));
        let img = image::open(h.icon()).unwrap();
        assert_eq!((img.width(), img.height()), (256, 256));
        assert!(!h.run("/home/a/Dropall.AppImage"), "niente da rifare");
        assert!(h.run("/home/a/App/Dropall.AppImage"), "file spostato");
        let t = fs::read_to_string(h.entry()).unwrap();
        assert!(t.contains("Exec=\"/home/a/App/Dropall.AppImage\" %U"));
    }

    #[test]
    fn respects_a_removed_entry() {
        let h = Home::new("tolta");
        assert!(h.run("/home/a/d.AppImage"));
        fs::remove_file(h.entry()).unwrap();
        assert!(!h.run("/home/a/d.AppImage"));
        assert!(!h.entry().exists());
    }

    #[test]
    fn leaves_foreign_entries_alone_but_adds_the_icon() {
        let h = Home::new("altrui");
        fs::create_dir_all(h.0.join("applications")).unwrap();
        let text = "[Desktop Entry]\nName=Dropall\nExec=/x/dropall.AppImage %U\nIcon=dropall\n";
        fs::write(h.entry(), text).unwrap();
        assert!(!h.run("/x/dropall.AppImage"));
        assert_eq!(fs::read_to_string(h.entry()).unwrap(), text);
        assert!(h.icon().is_file());
    }

    #[test]
    fn does_not_duplicate_other_launchers() {
        let h = Home::new("doppia");
        fs::create_dir_all(h.0.join("applications")).unwrap();
        let other = h.0.join("applications/appimagekit_1-dropall.desktop");
        fs::write(other, "[Desktop Entry]\nExec=/x/dropall.AppImage %U\n").unwrap();
        assert!(!h.run("/x/dropall.AppImage"));
        assert!(!h.entry().exists());
    }

    #[test]
    fn refreshes_the_theme_when_the_icon_is_newer() {
        let h = Home::new("cache");
        let theme = h.0.join("icons/hicolor");
        fs::create_dir_all(h.icon().parent().unwrap()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));
        fs::write(h.icon(), ICON).unwrap();
        let m = |p: &Path| fs::metadata(p).unwrap().modified().unwrap();
        assert!(m(&theme) < m(&h.icon()));
        install_icon(&theme).unwrap();
        assert!(m(&theme) >= m(&h.icon()));
        let after = m(&theme);
        install_icon(&theme).unwrap();
        assert_eq!(m(&theme), after, "non va toccata a ogni avvio");
    }

    #[test]
    fn quotes_special_characters() {
        assert_eq!(quote_exec("/a b/100%.AppImage"), "\"/a b/100%%.AppImage\"");
        assert_eq!(quote_exec("/a$b"), "\"/a\\\\$b\"");
    }
}
