// SPDX-License-Identifier: GPL-3.0-or-later
//! Impostazioni salvate su disco (JSON nella cartella di configurazione).
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Video,
    Audio,
}

/// Un canale o una playlist da controllare: si scaricano solo i video nuovi.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Subscription {
    pub id: u32,
    pub url: String,
    pub name: String,
    /// ultimo controllo (secondi Unix), 0 = mai
    pub last_check: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    pub out_dir: PathBuf,
    /// "mp4" | "mkv" | "webm"
    pub video_container: String,
    /// 0 = migliore disponibile
    pub max_height: u32,
    /// "mp3" | "m4a" | "opus" | "vorbis" | "flac" | "wav"
    pub audio_format: String,
    /// kbit/s (ignorato per flac/wav)
    pub audio_bitrate: u32,
    pub playlist: bool,
    pub embed_meta: bool,
    /// "" = nessuno, altrimenti "chrome", "firefox", ...
    pub cookies_browser: String,
    /// aggiornamenti di Dropall: "ask" avvisa e decide l'utente, "auto" installa da solo, "off" non controlla
    pub update_mode: String,
    /// versione che l'utente ha scelto di non installare
    pub skipped_version: String,
    /// ingrandimento dell'interfaccia (1.0 = normale)
    pub ui_scale: f32,
    /// download manager: cartella di destinazione
    pub dm_dir: PathBuf,
    /// download manager: connessioni per file (1-16)
    pub dm_connections: u8,
    /// quanti file scaricare insieme (per coda)
    pub dm_parallel: u8,
    /// lingue dei sottotitoli, separate da virgole (vuoto = nessun sottotitolo)
    pub subs_langs: String,
    pub subs_embed: bool,
    pub embed_chapters: bool,
    /// sottocartella automatica: "none", "channel" o "site"
    pub folder_by: String,
    /// solo per il prossimo invio: i video scelti di una playlist (es. "1,3,5")
    #[serde(skip)]
    pub playlist_items: String,
    /// solo per i controlli delle iscrizioni: file con i video già scaricati
    #[serde(skip)]
    pub archive_file: String,
    pub subscriptions: Vec<Subscription>,
    pub sub_check_hours: u32,
    pub sub_check_on_start: bool,
    /// strumenti (ricerca, anteprima, controllo file…) in finestre di sistema separate
    pub separate_windows: bool,
    /// piccolo widget con la velocità, sempre in primo piano
    pub speed_widget: bool,
    /// "custom": barra del titolo disegnata da Dropall nello stile del sistema; "system": quella nativa
    pub title_bar: String,
    /// stile della barra: "auto" (rileva il sistema/desktop) o windows, macos, gnome, kde, cinnamon, xfce, cosmic
    pub title_style: String,
    /// per i torrent nuovi chiede quali file scaricare
    pub torrent_choose_files: bool,
    /// con più file: "ask" chiede, "all" li avvia tutti, "first" avvia solo il primo, "limit" usa il numero delle impostazioni
    pub multi_choice: String,
    /// limite di velocità in KB/s per tutti i download (0 = nessun limite)
    pub speed_limit_kbps: u32,
    /// torrent: cartella di destinazione
    pub torrent_dir: PathBuf,
    /// torrent: continua a condividere (seed) dopo il download
    pub torrent_seed: bool,
    /// torrent: limite di upload in KB/s (0 = nessun limite)
    pub torrent_up_kbps: u32,
    /// area di notifica: minimizzando la finestra si nasconde lì e i download continuano
    pub tray: bool,
    /// l'utente ha letto e accettato le avvertenze legali (si chiede al primo avvio)
    pub terms_accepted: bool,
    /// quante volte è stato avviato (serve a ripetere l'avviso legale ogni tanto)
    pub launch_count: u32,
    /// avviso di sistema quando un download finisce
    pub notify_done: bool,
    /// torrent: blocca gli indirizzi di una lista (PeerGuardian) aggiornata a ogni avvio
    pub blocklist_enabled: bool,
    /// indirizzo (o percorso) della lista di blocco; vuoto = quella predefinita
    pub blocklist_url: String,
    /// audio MP3 e M4A: porta tutti i brani allo stesso volume senza ricodificarli (mp3rgain)
    pub normalize_audio: bool,
    /// mp3rgain: livella l'intero download come un album (stesso guadagno per tutti i brani)
    pub norm_album: bool,
    /// mp3rgain: abbassa il guadagno se servirebbe a evitare la distorsione (clipping)
    pub norm_clip: bool,
    /// annunci per lo screen reader: 0 spenti, 1 solo fine ed errori, 2 anche l'avanzamento
    pub sr_announce: u8,
    /// ultima versione di cui l'utente ha visto le novità
    pub last_seen_version: String,
    /// smista i file scaricati in sottocartelle per tipo (Video, Musica, Documenti…)
    pub auto_categories: bool,
    /// proxy: «system» (usa quello del sistema), «none» (nessuno) o «custom» (indirizzo in `proxy_url`)
    pub proxy_mode: String,
    pub proxy_url: String,
    /// avvia Dropall con il sistema
    pub autostart: bool,
    /// come si chiamano i file di video e musica: default | title | channel | id
    pub name_style: String,
    /// riprova da solo i download interrotti per un problema di rete
    pub retry_auto: bool,
    /// limite di velocità diverso in una fascia oraria (di notte, di solito)
    pub speed_sched: bool,
    pub speed_night_kbps: u32,
    /// minuti dalla mezzanotte
    pub night_from: u16,
    pub night_to: u16,
    /// avvisa quando negli appunti c'è un link (solo quando la finestra torna attiva)
    pub watch_clipboard: bool,
    pub high_contrast: bool,
    pub reduce_motion: bool,
}

impl Default for Config {
    fn default() -> Self {
        let out_dir = directories::UserDirs::new()
            .map(|u| {
                u.download_dir()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| u.home_dir().join("Downloads"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            mode: Mode::Video,
            dm_dir: out_dir.clone(),
            torrent_dir: out_dir.clone(),
            torrent_seed: false,
            torrent_up_kbps: 0,
            tray: true,
            terms_accepted: false,
            launch_count: 0,
            notify_done: true,
            blocklist_enabled: true,
            blocklist_url: String::new(),
            normalize_audio: true,
            norm_album: false,
            norm_clip: true,
            sr_announce: 1,
            last_seen_version: String::new(),
            auto_categories: false,
            proxy_mode: "system".into(),
            proxy_url: String::new(),
            autostart: false,
            name_style: "default".into(),
            retry_auto: true,
            speed_sched: false,
            speed_night_kbps: 0,
            night_from: 22 * 60,
            night_to: 7 * 60,
            watch_clipboard: false,
            high_contrast: false,
            reduce_motion: false,
            dm_connections: 8,
            dm_parallel: 3,
            subs_langs: String::new(),
            subs_embed: true,
            embed_chapters: true,
            folder_by: "none".into(),
            playlist_items: String::new(),
            archive_file: String::new(),
            subscriptions: Vec::new(),
            sub_check_hours: 12,
            sub_check_on_start: true,
            separate_windows: true,
            speed_widget: false,
            title_bar: "custom".into(),
            title_style: "auto".into(),
            torrent_choose_files: true,
            multi_choice: "ask".into(),
            speed_limit_kbps: 0,
            out_dir,
            video_container: "mp4".into(),
            max_height: 1080,
            audio_format: "mp3".into(),
            audio_bitrate: 192,
            playlist: false,
            embed_meta: true,
            cookies_browser: String::new(),
            update_mode: "ask".into(),
            skipped_version: String::new(),
            ui_scale: 1.0,
        }
    }
}

fn path() -> Option<PathBuf> {
    crate::tools::config_dir().map(|d| d.join("config.json"))
}

impl Config {
    pub fn load() -> Self {
        path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(p) = path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(s) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(p, s);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_a_good_middle_ground() {
        let c = Config::default();
        assert_eq!(c.audio_bitrate, 192);
        assert!(c.normalize_audio && c.norm_clip && !c.norm_album);
    }

    #[test]
    fn old_files_keep_their_choices_and_get_the_new_defaults() {
        let c: Config = serde_json::from_str(r#"{"audio_bitrate":320}"#).unwrap();
        assert_eq!(c.audio_bitrate, 320);
        assert!(c.norm_clip);
    }
}
