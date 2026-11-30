// SPDX-License-Identifier: GPL-3.0-or-later
//! Avvisi di sistema quando un download finisce (toast di Windows, Centro notifiche di
//! macOS, notifiche del desktop su Linux).
use crate::tr;
use std::collections::HashMap;

/// A che punto è un download, dal punto di vista degli avvisi.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// ancora da fare o in corso
    Active,
    Done,
    Failed,
    /// concluso o in verifica senza nulla da dire (annullato dall'utente, controllo dei file)
    Quiet,
}

/// Cosa è appena finito.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Finished {
    pub done: Vec<String>,
    pub failed: Vec<String>,
}

/// Ricorda lo stato di ogni download e individua quelli appena conclusi.
#[derive(Default)]
pub struct Watcher {
    seen: HashMap<String, Phase>,
}

impl Watcher {
    /// `now`: (chiave stabile, stato, nome). Avvisa solo per chi era *visto in corso* e ora ha
    /// finito: i download già conclusi all'avvio, o quelli che si riaprono dopo un riavvio
    /// e vengono solo ricontrollati, non fanno rumore.
    pub fn update(&mut self, now: Vec<(String, Phase, String)>) -> Finished {
        let mut out = Finished::default();
        let mut next = HashMap::with_capacity(now.len());
        for (key, phase, name) in now {
            if self.seen.get(&key) == Some(&Phase::Active) {
                match phase {
                    Phase::Done => out.done.push(name),
                    Phase::Failed => out.failed.push(name),
                    _ => {}
                }
            }
            next.insert(key, phase);
        }
        self.seen = next;
        out
    }
}

/// Titolo e testo dell'avviso per un gruppo di download conclusi.
pub fn message(names: &[String], failed: bool) -> Option<(String, String)> {
    match (names.len(), failed) {
        (0, _) => None,
        (1, false) => Some((
            tr!("Download completato", "Download complete").into(),
            names[0].clone(),
        )),
        (1, true) => Some((
            tr!("Download non riuscito", "Download failed").into(),
            names[0].clone(),
        )),
        (n, false) => Some((
            format!("{n} {}", tr!("download completati", "downloads complete")),
            names.join(", "),
        )),
        (n, true) => Some((
            format!("{n} {}", tr!("download non riusciti", "downloads failed")),
            names.join(", "),
        )),
    }
}

/// Ricorda l'ultimo quarto di avanzamento annunciato per ogni download, così lo screen reader
/// sente «50%» una volta sola e non a ogni aggiornamento.
#[derive(Default)]
pub struct Steps {
    last: HashMap<String, u32>,
}

impl Steps {
    /// `Some(25|50|75)` quando il download ha appena superato quella soglia.
    pub fn due(&mut self, key: &str, fraction: f32) -> Option<u32> {
        let bucket = ((fraction.clamp(0.0, 1.0) * 4.0) as u32).min(3);
        let seen = self.last.entry(key.to_string()).or_insert(0);
        if bucket > *seen {
            *seen = bucket;
            Some(bucket * 25)
        } else {
            None
        }
    }

    /// Dimentica i download che non ci sono più (o che sono ripartiti da zero).
    pub fn keep_only(&mut self, alive: &[String]) {
        self.last.retain(|k, _| alive.iter().any(|a| a == k));
    }
}

/// Frase per lo screen reader: cosa è appena finito o fallito.
pub fn spoken(done: &[String], failed: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for n in done {
        out.push(format!("{n}: {}", tr!("completato", "finished")));
    }
    for n in failed {
        out.push(format!("{n}: {}", tr!("non riuscito", "failed")));
    }
    out
}

/// Mostra l'avviso senza bloccare l'interfaccia. Se il sistema non lo permette si ignora.
pub fn show(title: String, body: String) {
    std::thread::spawn(move || {
        let mut n = notify_rust::Notification::new();
        n.appname("Dropall").summary(&title).body(&body);
        // senza un'identità propria Windows attribuisce l'avviso a «Windows PowerShell»
        #[cfg(windows)]
        n.app_id(APP_ID);
        let _ = n.show();
    });
}

/// Identità di Dropall per gli avvisi di Windows.
#[cfg(windows)]
const APP_ID: &str = "Dropall.Dropall";

/// Windows mostra nome e icona di un avviso guardando l'identità (AppUserModelID) dell'app:
/// la si registra per l'utente corrente, senza permessi di amministratore.
#[cfg(windows)]
pub fn register_identity() {
    use std::os::windows::process::CommandExt;
    let icon = crate::tools::data_dir().join("icon.png");
    let _ = std::fs::create_dir_all(crate::tools::data_dir());
    let _ = std::fs::write(&icon, include_bytes!("../assets/icon.png"));
    let key = format!("HKCU\\Software\\Classes\\AppUserModelId\\{APP_ID}");
    for (name, value) in [
        ("DisplayName", "Dropall".to_string()),
        ("IconUri", icon.to_string_lossy().into_owned()),
        ("IconBackgroundColor", "FF1B1B1B".to_string()),
    ] {
        let _ = std::process::Command::new("reg")
            .args(["add", &key, "/v", name, "/t", "REG_SZ", "/d", &value, "/f"])
            .creation_flags(0x0800_0000) // nessuna finestra
            .status();
    }
}

#[cfg(not(windows))]
pub fn register_identity() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(k: &str, p: Phase) -> (String, Phase, String) {
        (k.into(), p, format!("file-{k}"))
    }

    #[test]
    fn only_downloads_seen_running_trigger_a_notice() {
        let mut w = Watcher::default();
        // all'avvio c'è già un download concluso e uno in corso
        assert_eq!(
            w.update(vec![item("a", Phase::Done), item("b", Phase::Active)]),
            Finished::default()
        );
        // b finisce: un avviso; a resta zitto
        let f = w.update(vec![item("a", Phase::Done), item("b", Phase::Done)]);
        assert_eq!(f.done, vec!["file-b".to_string()]);
        assert!(f.failed.is_empty());
        // nessun avviso ripetuto
        assert_eq!(
            w.update(vec![item("a", Phase::Done), item("b", Phase::Done)]),
            Finished::default()
        );
    }

    #[test]
    fn failures_are_reported_but_cancel_and_recheck_are_quiet() {
        let mut w = Watcher::default();
        w.update(vec![
            item("a", Phase::Active),
            item("b", Phase::Active),
            item("c", Phase::Quiet),
        ]);
        let f = w.update(vec![
            item("a", Phase::Failed),
            item("b", Phase::Quiet),
            item("c", Phase::Done),
        ]);
        assert_eq!(f.failed, vec!["file-a".to_string()]);
        assert!(f.done.is_empty());
    }

    #[test]
    fn progress_is_announced_once_per_quarter() {
        let mut s = Steps::default();
        assert_eq!(s.due("a", 0.10), None);
        assert_eq!(s.due("a", 0.26), Some(25));
        assert_eq!(s.due("a", 0.30), None);
        assert_eq!(s.due("a", 0.80), Some(75));
        assert_eq!(s.due("a", 0.99), None);
        assert_eq!(s.due("b", 0.55), Some(50));
        s.keep_only(&["b".to_string()]);
        assert_eq!(s.due("a", 0.30), Some(25));
    }

    #[test]
    fn several_at_once_make_one_notice() {
        let names = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let (t, b) = message(&names, false).unwrap();
        assert!(t.starts_with("3 "));
        assert_eq!(b, "a, b, c");
        assert!(message(&[], false).is_none());
        let (t1, b1) = message(&names[..1], true).unwrap();
        assert!(t1.contains("non riuscito") || t1.contains("failed"));
        assert_eq!(b1, "a");
    }
}
