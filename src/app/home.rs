// SPDX-License-Identifier: GPL-3.0-or-later
//! Tipi di link e di download: il riconoscimento di video, file e torrent, le viste dell'elenco
//! e il riassunto di ciò che è in corso.
use super::App;
use crate::dm::State;
use crate::torrent::TState;
use crate::tr;
use eframe::egui::Color32;

/// Tipo di un link, deciso da Dropall (o scelto a mano).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Media,
    File,
    Torrent,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Media => tr!("Video e musica", "Video & music"),
            Kind::File => tr!("File", "File"),
            Kind::Torrent => "Torrent",
        }
    }

    /// (sfondo, testo): tinte scure con testo chiaro, contrasto oltre 7:1.
    pub fn colors(self) -> (Color32, Color32) {
        match self {
            Kind::Media => (
                Color32::from_rgb(54, 36, 22),
                Color32::from_rgb(253, 186, 116),
            ),
            Kind::File => (
                Color32::from_rgb(25, 48, 34),
                Color32::from_rgb(134, 239, 172),
            ),
            Kind::Torrent => (
                Color32::from_rgb(27, 38, 58),
                Color32::from_rgb(147, 197, 253),
            ),
        }
    }
}

/// Riconosce il tipo di una riga: magnet e .torrent, YouTube e Spotify, altrimenti un file.
pub fn detect(line: &str) -> Kind {
    let l = line.trim();
    if crate::torrent::is_torrent_source(l) {
        return Kind::Torrent;
    }
    let lower = l.to_lowercase();
    let rest = lower.split("://").nth(1).unwrap_or(&lower);
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host);
    let is = |d: &str| host == d || host.ends_with(&format!(".{d}"));
    if is("youtube.com")
        || is("youtube-nocookie.com")
        || host == "youtu.be"
        || is("spotify.com")
        || host == "spotify.link"
    {
        Kind::Media
    } else {
        Kind::File
    }
}

/// A che punto è un download: ancora da fare, finito bene o finito male.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Active,
    /// ancora in attesa del proprio turno
    Queued,
    /// fermato dall'utente
    Paused,
    Done,
    Failed,
}

/// Quando partono i file aggiunti.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum When {
    #[default]
    Now,
    Tonight,
    AfterOthers,
}

impl When {
    pub const ALL: [When; 3] = [When::Now, When::Tonight, When::AfterOthers];

    pub fn label(self) -> &'static str {
        match self {
            When::Now => tr!("Subito", "Now"),
            When::Tonight => tr!("Stasera alle 22", "Tonight at 10 pm"),
            When::AfterOthers => tr!("Dopo gli altri", "After the others"),
        }
    }

    /// Nome della coda che raccoglie i file di questa scelta (None = quella scelta in Code).
    pub fn queue_name(self) -> Option<&'static str> {
        match self {
            When::Now => None,
            When::Tonight => Some(tr!("Stasera", "Tonight")),
            When::AfterOthers => Some(tr!("Dopo gli altri", "After the others")),
        }
    }
}

/// Viste dell'elenco, per stato.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Active,
    Queued,
    Paused,
    Done,
    Failed,
}

impl Filter {
    pub fn accepts(self, c: Class) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => c == Class::Active,
            Filter::Queued => c == Class::Queued,
            Filter::Paused => c == Class::Paused,
            Filter::Done => c == Class::Done,
            Filter::Failed => c == Class::Failed,
        }
    }
}

#[derive(Default)]
pub struct HomeUi {
    /// link scritti nella finestra «Aggiungi download»
    pub input: String,
    /// la finestra «Aggiungi download» è aperta
    pub adding: bool,
    /// è appena stata aperta: il campo del link prende il focus
    pub fresh: bool,
    /// tipo scelto a mano al posto di quello riconosciuto
    pub forced: Option<Kind>,
    pub filter: Filter,
    pub when: When,
    /// tipo scelto nella barra laterale (None = tutti)
    pub kind_sel: Option<super::list::TypeSel>,
    pub page: Page,
    pub section: Section,
    /// mostra anche le opzioni meno usate
    pub show_options: bool,
}

/// Sezioni delle impostazioni.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    #[default]
    General,
    Folders,
    Media,
    Speed,
    Torrent,
    Subscriptions,
    Network,
    Look,
    About,
}

/// Pagine della barra laterale.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    #[default]
    Download,
    Queues,
    Settings,
}

pub(super) fn lines_of(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

impl App {
    /// Ciò che sta scaricando adesso, con velocità e tempo che manca.
    pub(super) fn active_glance(&self) -> Vec<Glance> {
        let mut v: Vec<Glance> = Vec::new();
        for j in &self.jobs {
            if j.state == super::JobState::Running {
                v.push(Glance {
                    name: j.label.clone(),
                    fraction: j.pct.clamp(0.0, 1.0),
                    speed: j.now.speed,
                    eta: j.now.eta,
                });
            }
        }
        for it in self.dm.snapshot().items.iter() {
            if it.state == State::Downloading {
                v.push(Glance {
                    name: it.file_name.clone(),
                    fraction: it.fraction(),
                    speed: it.speed,
                    eta: it.eta_secs(),
                });
            }
        }
        for t in self.hub.snapshot().iter() {
            if t.state == TState::Downloading {
                let name = if t.name.is_empty() {
                    t.hash.clone()
                } else {
                    t.name.clone()
                };
                let rate = t.down_rate as f64;
                let eta = (rate > 1.0 && t.total > t.done)
                    .then(|| ((t.total - t.done) as f64 / rate) as u64);
                v.push(Glance {
                    name,
                    fraction: t.fraction(),
                    speed: rate,
                    eta,
                });
            }
        }
        v
    }
}

/// In quale gruppo dell'elenco cade un torrent.
pub(super) fn tor_class(t: &crate::torrent::TorrentItem) -> Class {
    match t.state {
        TState::Error => Class::Failed,
        // senza file scelti libtorrent lo dà per finito, ma deve ancora cominciare
        _ if t.needs_choice => Class::Active,
        TState::Finished | TState::Seeding => Class::Done,
        // era finito: per chi lo ha spostato o cancellato resta un download concluso
        TState::Missing if t.done >= t.total => Class::Done,
        TState::Missing | TState::Paused => Class::Paused,
        _ => Class::Active,
    }
}

/// Un download in corso, in sintesi.
pub(super) struct Glance {
    pub name: String,
    pub fraction: f32,
    /// byte al secondo (0 = non noto)
    pub speed: f64,
    pub eta: Option<u64>,
}

impl Glance {
    /// «40% · 6,2 MB/s · mancano 0:21»
    pub fn line(&self) -> String {
        let mut parts = vec![format!("{}%", (self.fraction * 100.0).floor() as u32)];
        if self.speed > 0.0 {
            parts.push(crate::dm::fmt_speed(self.speed));
        }
        if let Some(e) = self.eta {
            parts.push(format!(
                "{} {}",
                tr!("mancano", "left:"),
                crate::dm::fmt_hms(e)
            ));
        }
        parts.join(" · ")
    }
}

/// Testo del popup sull'icona della tray.
pub(super) fn tray_text(active: &[Glance], waiting: usize) -> String {
    if active.is_empty() {
        return String::new();
    }
    let total: f64 = active.iter().map(|g| g.speed).sum();
    let mut out = if total > 0.0 {
        format!("Dropall · {}", crate::dm::fmt_speed(total))
    } else {
        "Dropall".to_string()
    };
    for g in active.iter().take(3) {
        out.push_str(&format!("\n{}\n{}", g.name, g.line()));
    }
    let more = active.len().saturating_sub(3) + waiting;
    if more > 0 {
        out.push_str(&format!(
            "\n{}",
            tr!(format!("e altri {more}"), format!("and {more} more"))
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_told_apart() {
        for l in [
            "https://www.youtube.com/watch?v=abc",
            "https://youtu.be/abc",
            "https://music.youtube.com/playlist?list=x",
            "https://open.spotify.com/track/1",
            "  HTTPS://WWW.YOUTUBE.COM/watch?v=abc  ",
        ] {
            assert_eq!(detect(l), Kind::Media, "{l}");
        }
        for l in [
            "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567",
            "https://example.org/archivio.torrent",
            "/home/utente/film.torrent",
        ] {
            assert_eq!(detect(l), Kind::Torrent, "{l}");
        }
        for l in [
            "https://example.org/documenti.zip",
            "http://127.0.0.1:8800/video.mp4",
            // il nome del sito dentro il percorso non lo rende un video
            "https://example.org/youtube.com/file.zip",
            "https://notyoutube.com/x",
        ] {
            assert_eq!(detect(l), Kind::File, "{l}");
        }
    }

    #[test]
    fn glance_line_and_tray_text() {
        let g = Glance {
            name: "a.mp4".into(),
            fraction: 0.4,
            speed: 2_000_000.0,
            eta: Some(21),
        };
        let l = g.line();
        assert!(l.starts_with("40% · ") && l.ends_with("0:21"), "{l}");
        assert!(tray_text(&[], 3).is_empty());
        let t = tray_text(&[g], 2);
        assert!(
            t.starts_with("Dropall · ") && t.contains("a.mp4") && t.lines().count() == 4,
            "{t}"
        );
    }

    #[test]
    fn when_choices_use_their_own_queues() {
        assert!(When::Now.queue_name().is_none());
        assert_ne!(When::Tonight.queue_name(), When::AfterOthers.queue_name());
    }

    #[test]
    fn filters_split_done_from_the_rest() {
        assert!(Filter::All.accepts(Class::Active) && Filter::All.accepts(Class::Done));
        assert!(Filter::Active.accepts(Class::Active) && !Filter::Active.accepts(Class::Done));
        assert!(Filter::Done.accepts(Class::Done) && !Filter::Done.accepts(Class::Failed));
        assert!(Filter::Failed.accepts(Class::Failed) && !Filter::Failed.accepts(Class::Done));
    }
}
