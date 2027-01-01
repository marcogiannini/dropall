// SPDX-License-Identifier: GPL-3.0-or-later
//! Elenco dei download: una tabella con colonne, un gruppo per stato, i comandi nella barra in
//! alto che valgono per le righe scelte e i dettagli in basso.
use super::home::{Class, Filter, Kind, Page};
use super::icons::{self, Ico};
use super::{open_folder, App, JobState, ACCENT, ACCENT_TEXT, ERR, LINE, OK, ON_ACCENT, WARN};
use crate::dm::{self, State};
use crate::torrent::TState;
use crate::tr;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, RichText, Sense, Stroke};
use std::collections::HashSet;
use std::path::PathBuf;

const ROW_H: f32 = 40.0;
const SEL_BG: Color32 = Color32::from_rgb(74, 44, 22);
const HOVER_BG: Color32 = Color32::from_rgb(40, 40, 43);

/// Quale download è, qualunque sia il motore che lo scarica.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(super) enum Key {
    Job(usize),
    /// video e musica in un elenco che non è ancora partito: (elenco, posizione)
    Waiting(usize, usize),
    File(u64),
    Torrent(String),
}

/// Cosa si può fare con un download.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Act {
    Pause,
    Resume,
    Open,
    Folder,
    Remove,
    CopyLink,
    Up,
    Down,
    Verify,
    ChooseFiles,
}

/// Una riga: gli stessi campi per video, file e torrent.
#[derive(Clone, Debug)]
pub(super) struct Entry {
    pub key: Key,
    pub name: String,
    pub kind: Kind,
    pub class: Class,
    pub size: Option<u64>,
    pub fraction: Option<f32>,
    pub speed: f64,
    pub eta: Option<u64>,
    /// lo stato sempre scritto a parole: il colore da solo non basta
    pub status: String,
    pub color: Color32,
    /// errore o nota, per i dettagli
    pub note: String,
    /// avanzamento di ogni connessione
    pub parts: Vec<f32>,
    /// il file finito
    pub file: Option<PathBuf>,
    pub folder: PathBuf,
    pub url: String,
    /// torrent che aspetta la scelta dei file
    pub choose: bool,
    pub seeding: bool,
    /// file spostati o cancellati: si riscarica solo se lo chiede l'utente
    pub missing: bool,
}

impl Entry {
    pub fn can(&self, a: Act) -> bool {
        let torrent = self.kind == Kind::Torrent;
        match a {
            Act::Pause => {
                !self.choose
                    && (matches!(self.class, Class::Active | Class::Queued) || self.seeding)
            }
            Act::Resume => {
                !self.choose
                    && (matches!(self.class, Class::Paused | Class::Failed) || self.missing)
            }
            Act::Open => self.class == Class::Done && self.file.is_some(),
            Act::Folder | Act::Remove => true,
            Act::CopyLink => !self.url.is_empty(),
            Act::Up | Act::Down => {
                matches!(self.key, Key::File(_))
                    && matches!(self.class, Class::Queued | Class::Paused)
            }
            Act::Verify => {
                matches!(self.key, Key::File(_)) && self.class == Class::Done && self.file.is_some()
            }
            Act::ChooseFiles => torrent && self.choose,
        }
    }

    fn percent(&self) -> Option<u32> {
        self.fraction
            .map(|f| (f.clamp(0.0, 1.0) * 100.0).floor() as u32)
    }

    fn icon(&self) -> (Ico, Color32) {
        match TypeSel::ALL
            .iter()
            .find(|t| t.matches(self.kind, &self.name))
        {
            Some(t) => (t.icon(), t.color()),
            None => (Ico::File, Color32::from_rgb(178, 178, 184)),
        }
    }

    /// Cosa legge lo screen reader sulla riga.
    fn spoken(&self) -> String {
        let mut s = format!("{}: {}", self.name, self.status);
        if self.class == Class::Active || self.class == Class::Paused {
            if let Some(p) = self.percent() {
                s.push_str(&format!(", {p}%"));
            }
        }
        if let Some(e) = self.eta {
            s.push_str(&tr!(
                format!(", mancano {}", dm::fmt_hms(e)),
                format!(", {} left", dm::fmt_hms(e))
            ));
        }
        s
    }
}

/// Tipo di file, nella barra a sinistra.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum TypeSel {
    Media,
    Documents,
    Archives,
    Programs,
    Images,
    Torrent,
}

impl TypeSel {
    pub const ALL: [TypeSel; 6] = [
        TypeSel::Media,
        TypeSel::Documents,
        TypeSel::Archives,
        TypeSel::Programs,
        TypeSel::Images,
        TypeSel::Torrent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TypeSel::Media => tr!("Video e musica", "Video & music"),
            TypeSel::Documents => tr!("Documenti", "Documents"),
            TypeSel::Archives => tr!("Compressi", "Compressed"),
            TypeSel::Programs => tr!("Programmi", "Programs"),
            TypeSel::Images => tr!("Immagini", "Images"),
            TypeSel::Torrent => "Torrent",
        }
    }

    pub fn icon(self) -> Ico {
        match self {
            TypeSel::Media => Ico::Film,
            TypeSel::Documents => Ico::Doc,
            TypeSel::Archives => Ico::Archive,
            TypeSel::Programs => Ico::Program,
            TypeSel::Images => Ico::Image,
            TypeSel::Torrent => Ico::Torrent,
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            TypeSel::Media => Color32::from_rgb(251, 146, 60),
            TypeSel::Documents => Color32::from_rgb(125, 185, 255),
            TypeSel::Archives => Color32::from_rgb(240, 205, 90),
            TypeSel::Programs => Color32::from_rgb(190, 165, 255),
            TypeSel::Images => Color32::from_rgb(110, 220, 170),
            TypeSel::Torrent => Color32::from_rgb(120, 210, 230),
        }
    }

    pub fn matches(self, kind: Kind, name: &str) -> bool {
        use crate::extras::{category_of, Category};
        let c = category_of(name);
        match self {
            TypeSel::Media => {
                kind == Kind::Media
                    || (kind == Kind::File && matches!(c, Category::Video | Category::Music))
            }
            TypeSel::Torrent => kind == Kind::Torrent,
            TypeSel::Documents => kind == Kind::File && c == Category::Documents,
            TypeSel::Archives => kind == Kind::File && c == Category::Archives,
            TypeSel::Programs => kind == Kind::File && c == Category::Programs,
            TypeSel::Images => kind == Kind::File && c == Category::Images,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Col {
    Name,
    Size,
    Progress,
    Speed,
    Eta,
    Status,
}

impl Col {
    fn label(self) -> &'static str {
        match self {
            Col::Name => tr!("Nome", "Name"),
            Col::Size => tr!("Dimensione", "Size"),
            Col::Progress => tr!("Avanzamento", "Progress"),
            Col::Speed => tr!("Velocità", "Speed"),
            Col::Eta => tr!("Mancano", "Time left"),
            Col::Status => tr!("Stato", "Status"),
        }
    }
}

/// Le colonne che entrano in `w`, con la loro larghezza: nelle finestre strette spariscono prima
/// quelle meno utili. Il nome prende lo spazio che resta.
fn columns(w: f32) -> Vec<(Col, f32)> {
    let mut v = vec![(Col::Name, 0.0)];
    if w >= 700.0 {
        v.push((Col::Size, 92.0));
    }
    v.push((Col::Progress, if w >= 860.0 { 190.0 } else { 150.0 }));
    v.push((Col::Speed, 92.0));
    if w >= 800.0 {
        v.push((Col::Eta, 84.0));
    }
    v.push((Col::Status, 128.0));
    let used: f32 = v.iter().map(|c| c.1).sum();
    v[0].1 = (w - used).max(120.0);
    v
}

fn sort_entries(v: &mut [&Entry], by: Option<(Col, bool)>) {
    use std::cmp::Ordering::Equal;
    let Some((col, desc)) = by else { return };
    v.sort_by(|a, b| {
        let o = match col {
            Col::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Col::Size => a.size.unwrap_or(0).cmp(&b.size.unwrap_or(0)),
            Col::Progress => a.fraction.partial_cmp(&b.fraction).unwrap_or(Equal),
            Col::Speed => a.speed.total_cmp(&b.speed),
            Col::Eta => a.eta.unwrap_or(u64::MAX).cmp(&b.eta.unwrap_or(u64::MAX)),
            Col::Status => a.status.cmp(&b.status),
        };
        if desc {
            o.reverse()
        } else {
            o
        }
    });
}

/// Download da togliere, in attesa della conferma.
pub(super) struct Removal {
    keys: Vec<Key>,
    names: Vec<String>,
    /// ce n'è almeno uno finito, di cui si possono cancellare i file
    done: bool,
    /// ce n'è almeno uno non finito: i suoi pezzi si cancellano sempre
    partial: bool,
    /// torrent non finito: può contenere file già completi o che c'erano prima, quindi si
    /// cancella qualcosa solo se l'utente lo chiede
    torrent: bool,
    files: bool,
}

#[derive(Default)]
pub(super) struct ListUi {
    sel: HashSet<Key>,
    /// riga da cui partono frecce e Maiusc+clic
    cursor: Option<Key>,
    /// righe visibili, nell'ordine dello schermo
    order: Vec<Key>,
    sort: Option<(Col, bool)>,
    /// porta in vista la riga del cursore
    scroll: bool,
    /// gruppi chiusi
    collapsed: HashSet<u8>,
    pub hide_details: bool,
    removal: Option<Removal>,
}

fn row_id(k: &Key) -> egui::Id {
    egui::Id::unique(("dropall_row", k))
}

fn group_title(c: Class) -> &'static str {
    match c {
        Class::Active => tr!("In corso", "Downloading"),
        Class::Queued => tr!("In coda", "Queued"),
        Class::Paused => tr!("In pausa", "Paused"),
        Class::Done => tr!("Completati", "Completed"),
        Class::Failed => tr!("Con errori", "With errors"),
    }
}

const GROUPS: [Class; 5] = [
    Class::Active,
    Class::Queued,
    Class::Paused,
    Class::Failed,
    Class::Done,
];

impl App {
    /// Tutti i download, in un solo elenco.
    pub(super) fn entries(&self) -> Vec<Entry> {
        let weak = Color32::from_rgb(185, 185, 190);
        let mut v = Vec::new();
        for j in &self.jobs {
            let (class, status, color) = match j.state {
                JobState::Waiting => (Class::Queued, tr!("In coda", "Queued"), weak),
                JobState::Running => (Class::Active, tr!("In corso", "Downloading"), ACCENT_TEXT),
                JobState::Paused => (Class::Paused, tr!("In pausa", "Paused"), WARN),
                JobState::Done => (Class::Done, tr!("Completato", "Completed"), OK),
                JobState::Failed => (Class::Failed, tr!("Non riuscito", "Failed"), ERR),
            };
            let running = class == Class::Active;
            v.push(Entry {
                key: Key::Job(j.id),
                name: j.label.clone(),
                kind: Kind::Media,
                class,
                size: j.now.total,
                fraction: (running || (class == Class::Paused && j.pct > 0.0)).then_some(j.pct),
                speed: if running { j.now.speed } else { 0.0 },
                eta: j.now.eta.filter(|_| running),
                status: if running && !j.now.detail.is_empty() {
                    j.now.detail.clone()
                } else {
                    status.to_string()
                },
                color,
                note: j.detail.clone(),
                parts: Vec::new(),
                file: match j.files.as_slice() {
                    [one] => Some(one.clone()),
                    _ => None,
                },
                folder: j
                    .files
                    .first()
                    .and_then(|f| f.parent())
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| j.out_dir()),
                url: j
                    .job
                    .as_ref()
                    .map(|j| j.target.clone())
                    .filter(|t| t.contains("://"))
                    .unwrap_or_default(),
                choose: false,
                seeding: false,
                missing: false,
            });
        }
        for (n, (inputs, cfg)) in self.media_queue.iter().enumerate() {
            for (k, i) in inputs.iter().enumerate() {
                let (name, url) = match i {
                    crate::downloader::Input::Link(l) => (l.clone(), l.clone()),
                    crate::downloader::Input::Again(j) => (j.label.clone(), j.target.clone()),
                };
                v.push(Entry {
                    key: Key::Waiting(n, k),
                    name,
                    kind: Kind::Media,
                    class: Class::Queued,
                    size: None,
                    fraction: None,
                    speed: 0.0,
                    eta: None,
                    status: tr!("In coda", "Queued").into(),
                    color: weak,
                    note: String::new(),
                    parts: Vec::new(),
                    file: None,
                    folder: cfg.out_dir.clone(),
                    url,
                    choose: false,
                    seeding: false,
                    missing: false,
                });
            }
        }
        for t in self.hub.snapshot() {
            let class = super::home::tor_class(&t);
            let known = t.has_metadata && t.total > 0;
            let (status, color) = if t.needs_choice {
                (tr!("Scegli i file", "Choose the files"), WARN)
            } else {
                match t.state {
                    TState::Checking => (tr!("Controllo file", "Checking files"), weak),
                    TState::Metadata => (tr!("Ricerca informazioni", "Fetching info"), weak),
                    TState::Downloading => (tr!("In corso", "Downloading"), ACCENT_TEXT),
                    TState::Finished => (tr!("Completato", "Completed"), OK),
                    TState::Seeding => (tr!("In condivisione", "Seeding"), OK),
                    TState::Paused => (tr!("In pausa", "Paused"), WARN),
                    TState::Error => (tr!("Errore", "Error"), ERR),
                    TState::Missing => (tr!("Spostato o cancellato", "Moved or deleted"), weak),
                }
            };
            let missing = t.state == TState::Missing;
            let mut note = t.error.clone();
            if missing {
                note = tr!(
                    "Il file non è più nella sua cartella. Dropall non lo riscarica da solo: se lo rivuoi, usa «Scarica di nuovo».",
                    "The file is no longer in its folder. Dropall will not download it again by itself: if you want it back, use “Download again”."
                )
                .into();
            }
            if note.is_empty() && !matches!(t.state, TState::Paused | TState::Finished) {
                note = tr!(
                    format!(
                        "{} connessioni, {} seed · upload {}",
                        t.peers,
                        t.seeds,
                        dm::fmt_speed(t.up_rate as f64)
                    ),
                    format!(
                        "{} peers, {} seeds · upload {}",
                        t.peers,
                        t.seeds,
                        dm::fmt_speed(t.up_rate as f64)
                    )
                );
            }
            let name = if t.name.is_empty() { &t.hash } else { &t.name };
            let folder = PathBuf::from(&t.save_path);
            v.push(Entry {
                key: Key::Torrent(t.hash.clone()),
                name: name.clone(),
                kind: Kind::Torrent,
                class,
                size: known.then_some(t.total),
                fraction: (known && class != Class::Done).then(|| t.fraction()),
                speed: if t.state == TState::Downloading {
                    t.down_rate as f64
                } else {
                    0.0
                },
                eta: t.eta_secs().filter(|_| t.state == TState::Downloading),
                status: status.into(),
                color,
                note,
                parts: Vec::new(),
                file: (class == Class::Done).then(|| folder.join(name)),
                folder,
                url: String::new(),
                choose: t.needs_choice,
                seeding: t.state == TState::Seeding,
                missing,
            });
        }
        let snap = self.dm.snapshot();
        for q in &snap.queues {
            for it in snap.items.iter().filter(|i| i.queue == q.id) {
                let (class, status, color) = match it.state {
                    State::Queued => (Class::Queued, tr!("In coda", "Queued"), weak),
                    State::Downloading => {
                        (Class::Active, tr!("In corso", "Downloading"), ACCENT_TEXT)
                    }
                    State::Paused => (Class::Paused, tr!("In pausa", "Paused"), WARN),
                    State::Done => (Class::Done, tr!("Completato", "Completed"), OK),
                    State::Failed => (Class::Failed, tr!("Non riuscito", "Failed"), ERR),
                };
                let active = class == Class::Active;
                let note = if !it.error.is_empty() {
                    it.error.clone()
                } else if active && it.total.is_some() && !it.resumable {
                    tr!(
                        "Una sola connessione: il server non supporta le ripartenze",
                        "Single connection: the server does not support resuming"
                    )
                    .into()
                } else if class == Class::Queued && snap.queues.len() > 1 {
                    tr!(format!("Coda «{}»", q.name), format!("Queue “{}”", q.name))
                } else {
                    String::new()
                };
                v.push(Entry {
                    key: Key::File(it.id),
                    name: it
                        .final_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| it.file_name.clone()),
                    kind: Kind::File,
                    class,
                    size: it.total.or((it.downloaded > 0).then_some(it.downloaded)),
                    fraction: (class != Class::Done
                        && it.total.is_some()
                        && (active || it.downloaded > 0))
                        .then(|| it.fraction()),
                    speed: if active { it.speed } else { 0.0 },
                    eta: it.eta_secs(),
                    status: status.into(),
                    color,
                    note,
                    parts: if active && it.segs.len() > 1 {
                        it.segs
                            .iter()
                            .map(|s| {
                                let len = (s.end + 1).saturating_sub(s.start).max(1);
                                (s.pos.saturating_sub(s.start) as f32 / len as f32).clamp(0.0, 1.0)
                            })
                            .collect()
                    } else {
                        Vec::new()
                    },
                    file: it.final_path.clone(),
                    folder: it
                        .final_path
                        .as_ref()
                        .and_then(|p| p.parent())
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| it.dir.clone()),
                    url: it.url.clone(),
                    choose: false,
                    seeding: false,
                    missing: false,
                });
            }
        }
        v
    }

    fn selected<'a>(&self, all: &'a [Entry]) -> Vec<&'a Entry> {
        all.iter()
            .filter(|e| self.list.sel.contains(&e.key))
            .collect()
    }

    /// Esegue un comando sui download indicati (solo su quelli per cui ha senso).
    pub(super) fn act(&mut self, ctx: &egui::Context, a: Act, on: &[&Entry]) {
        let mut on: Vec<&&Entry> = on.iter().filter(|e| e.can(a)).collect();
        // riprendendo più download insieme non si riscarica ciò che è stato spostato o cancellato
        if a == Act::Resume && on.iter().any(|e| !e.missing) {
            on.retain(|e| !e.missing);
        }
        if on.is_empty() {
            return;
        }
        match a {
            Act::Pause => {
                for e in &on {
                    match &e.key {
                        Key::Job(id) => self.pause_job(*id),
                        Key::File(id) => self.dm.pause(*id),
                        Key::Torrent(h) => self.hub.pause(h),
                        Key::Waiting(..) => {}
                    }
                }
                self.take_waiting(on.iter().map(|e| &e.key), true);
            }
            Act::Resume => {
                for e in &on {
                    match &e.key {
                        Key::Job(id) => self.resume_job(ctx, *id),
                        Key::File(id) => self.dm.resume(*id),
                        Key::Torrent(h) => self.hub.resume(h),
                        Key::Waiting(..) => {}
                    }
                }
            }
            Act::Open => {
                for e in on.iter().take(5) {
                    if let Some(f) = &e.file {
                        if f.exists() {
                            open_folder(f);
                        } else {
                            self.notice(tr!(
                                "Il file non è più nella sua cartella: è stato spostato o cancellato.",
                                "The file is no longer in its folder: it was moved or deleted."
                            ));
                        }
                    }
                }
            }
            Act::Folder => {
                let mut seen = HashSet::new();
                for e in on.iter().filter(|e| seen.insert(e.folder.clone())).take(3) {
                    open_folder(&e.folder);
                }
            }
            Act::Remove => {
                self.list.removal = Some(Removal {
                    keys: on.iter().map(|e| e.key.clone()).collect(),
                    names: on.iter().map(|e| e.name.clone()).collect(),
                    done: on.iter().any(|e| e.class == Class::Done),
                    partial: on
                        .iter()
                        .any(|e| e.class != Class::Done && e.kind != Kind::Torrent),
                    torrent: on
                        .iter()
                        .any(|e| e.class != Class::Done && e.kind == Kind::Torrent),
                    files: false,
                });
            }
            Act::CopyLink => {
                let t: Vec<&str> = on.iter().map(|e| e.url.as_str()).collect();
                ctx.copy_text(t.join("\n"));
                self.notice(tr!("Link copiato", "Link copied"));
            }
            Act::Up | Act::Down => {
                for e in &on {
                    if let Key::File(id) = e.key {
                        self.dm.move_item(id, a == Act::Up);
                    }
                }
            }
            Act::Verify => {
                if let Some(f) = on[0].file.clone() {
                    self.open_verify(f);
                }
            }
            Act::ChooseFiles => {
                if let Key::Torrent(h) = &on[0].key {
                    self.open_torrent_files(h, &on[0].name);
                }
            }
        }
        ctx.request_repaint();
    }

    /// Ferma (o riprende) tutto quello che si può.
    pub(super) fn act_all(&mut self, ctx: &egui::Context, a: Act) {
        let all = self.entries();
        let on: Vec<&Entry> = all
            .iter()
            .filter(|e| {
                // «Riprendi tutti» non rilancia gli errori, «Pausa tutti» non tocca la condivisione
                !(a == Act::Resume && (e.class == Class::Failed || e.missing))
                    && !(a == Act::Pause && e.class == Class::Done)
            })
            .collect();
        self.act(ctx, a, &on);
    }

    /// Toglie dagli elenchi in attesa le voci indicate; con `keep` restano in elenco, in pausa.
    fn take_waiting<'a>(&mut self, keys: impl Iterator<Item = &'a Key>, keep: bool) {
        let mut at: Vec<(usize, usize)> = keys
            .filter_map(|k| match k {
                Key::Waiting(n, i) => Some((*n, *i)),
                _ => None,
            })
            .collect();
        at.sort_unstable();
        for (n, i) in at.into_iter().rev() {
            let Some((inputs, cfg)) = self.media_queue.get_mut(n) else {
                continue;
            };
            if i >= inputs.len() {
                continue;
            }
            let input = inputs.remove(i);
            let cfg = cfg.clone();
            if inputs.is_empty() {
                self.media_queue.remove(n);
            }
            if keep {
                self.add_paused(input, cfg);
            }
        }
        self.save_history();
    }

    fn remove_now(&mut self, r: Removal) {
        for k in &r.keys {
            match k {
                Key::Job(id) => self.remove_job(*id, r.files),
                Key::File(id) => self.dm.remove(*id, r.files),
                Key::Torrent(h) => self.hub.remove(h, r.files),
                Key::Waiting(..) => {}
            }
            self.list.sel.remove(k);
        }
        self.take_waiting(r.keys.iter(), false);
        self.list.cursor = None;
    }

    /// «Togliere dall'elenco?»: una sola finestra per tutti i tipi di download.
    pub(super) fn removal_window(&mut self, ctx: &egui::Context) {
        let Some(mut r) = self.list.removal.take() else {
            return;
        };
        let (mut go, mut cancel) = (false, false);
        let resp = super::modal(ctx, "removal").show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(
                RichText::new(match r.names.as_slice() {
                    [one] => tr!(format!("Eliminare «{one}»?"), format!("Remove “{one}”?")),
                    many => tr!(
                        format!("Eliminare {} download?", many.len()),
                        format!("Remove {} downloads?", many.len())
                    ),
                })
                .size(18.0)
                .strong(),
            );
            ui.add_space(4.0);
            if r.partial {
                ui.label(tr!(
                    "Il download si ferma e la parte già scaricata viene cancellata.",
                    "The download stops and the part already downloaded is deleted."
                ));
            }
            if r.done {
                ui.label(tr!(
                    "Il download completato viene tolto dall'elenco. Il file resta nella sua cartella, a meno che tu non scelga di cancellarlo.",
                    "The completed download is removed from the list. The file stays in its folder unless you choose to delete it."
                ));
            }
            if r.torrent {
                ui.label(tr!(
                    "Il torrent si ferma. Quello che ha già scaricato resta nella cartella, a meno che tu non scelga di cancellarlo.",
                    "The torrent stops. What it has already downloaded stays in the folder unless you choose to delete it."
                ));
            }
            if r.done || r.torrent {
                ui.checkbox(
                    &mut r.files,
                    tr!(
                        "Cancella anche i file dal disco (non si può annullare)",
                        "Also delete the files from disk (cannot be undone)"
                    ),
                );
            }
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if r.files {
                    tr!("Elimina anche i file", "Remove and delete files")
                } else {
                    tr!("Elimina", "Remove")
                };
                let b = ui.add(
                    egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
                        .fill(Color32::from_rgb(178, 44, 44))
                        .min_size(vec2(100.0, 32.0)),
                );
                go = b.clicked();
                let c = ui.add(
                    egui::Button::new(tr!("Annulla", "Cancel")).min_size(vec2(90.0, 32.0)),
                );
                // il focus parte da «Annulla»: un Invio dato per sbaglio non cancella niente
                if ui.memory(|m| m.focused().is_none()) {
                    c.request_focus();
                }
                cancel = c.clicked();
            });
        });
        if go {
            self.remove_now(r);
        } else if !cancel && !resp.should_close() {
            self.list.removal = Some(r);
        }
    }

    // ------------------------------------------------------------ barra dei comandi in alto

    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui, all: &[Entry]) {
        let ctx = ui.ctx().clone();
        let picked: Vec<Entry> = self.selected(all).into_iter().cloned().collect();
        let none = picked.is_empty();
        let on: Vec<&Entry> = picked.iter().collect();
        // senza una scelta i comandi valgono per tutti, e il pulsante lo dice
        let can = |a: Act| {
            // «Scarica di nuovo» sta nei dettagli e nel menu della riga, non sotto «Riprendi»
            if a == Act::Resume
                && all
                    .iter()
                    .filter(|e| none || on.iter().any(|o| o.key == e.key))
                    .all(|e| e.missing || !e.can(a))
            {
                return false;
            }
            if none {
                all.iter().any(|e| {
                    e.can(a)
                        && e.class
                            != if a == Act::Pause {
                                Class::Done
                            } else {
                                Class::Failed
                            }
                })
            } else {
                on.iter().any(|e| e.can(a))
            }
        };
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            // il marchio occupa la larghezza della barra laterale: «Aggiungi» parte con l'elenco
            let wide = ui.available_width() >= 960.0;
            let left = ui.cursor().left();
            self.brand(ui, wide);
            ui.add_space(if wide {
                (left + 200.0 - ui.cursor().left()).max(8.0)
            } else {
                8.0
            });
            if tool(
                ui,
                Ico::Plus,
                tr!("Aggiungi", "Add"),
                tr!(
                    "Aggiungi un download: video, file o torrent (Ctrl+N)",
                    "Add a download: video, file or torrent (Ctrl+N)"
                ),
                true,
                true,
            )
            .clicked()
            {
                self.open_add(&ctx);
            }
            ui.add_space(8.0);
            let (l, h) = if none {
                (
                    tr!("Riprendi tutti", "Resume all"),
                    tr!("Riprendi i download in pausa", "Resume paused downloads"),
                )
            } else {
                (
                    tr!("Riprendi", "Resume"),
                    tr!(
                        "Riprendi o riprova i download scelti",
                        "Resume or retry the chosen downloads"
                    ),
                )
            };
            if tool(ui, Ico::Play, l, h, can(Act::Resume), false).clicked() {
                if none {
                    self.act_all(&ctx, Act::Resume);
                } else {
                    self.act(&ctx, Act::Resume, &on);
                }
            }
            let (l, h) = if none {
                (
                    tr!("Pausa tutti", "Pause all"),
                    tr!("Metti in pausa tutto", "Pause everything"),
                )
            } else {
                (
                    tr!("Pausa", "Pause"),
                    tr!(
                        "Metti in pausa i download scelti",
                        "Pause the chosen downloads"
                    ),
                )
            };
            if tool(ui, Ico::Pause, l, h, can(Act::Pause), false).clicked() {
                if none {
                    self.act_all(&ctx, Act::Pause);
                } else {
                    self.act(&ctx, Act::Pause, &on);
                }
            }
            if tool(
                ui,
                Ico::Trash,
                tr!("Elimina", "Remove"),
                tr!(
                    "Togli dall'elenco i download scelti (Canc)",
                    "Remove the chosen downloads (Del)"
                ),
                !none,
                false,
            )
            .clicked()
            {
                self.act(&ctx, Act::Remove, &on);
            }
            if tool(
                ui,
                Ico::Folder,
                tr!("Apri cartella", "Open folder"),
                tr!(
                    "Apri la cartella dove sono salvati i file",
                    "Open the folder where the files are saved"
                ),
                true,
                false,
            )
            .clicked()
            {
                if none {
                    open_folder(&self.cfg.dm_dir);
                } else {
                    self.act(&ctx, Act::Folder, &on);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = tool(
                    ui,
                    Ico::Menu,
                    tr!("Menu", "Menu"),
                    tr!("Tutti gli altri comandi", "All the other commands"),
                    true,
                    false,
                );
                egui::Popup::menu(&r).show(|ui| self.main_menu(ui));
                ui.add_space(8.0);
                let w = ui.available_width().min(250.0);
                if w > 110.0 {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.ex.find)
                            .hint_text(tr!("Cerca nell'elenco", "Search the list"))
                            .margin(egui::Margin::symmetric(10, 7))
                            .desired_width(w - 20.0),
                    );
                    r.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::TextInput,
                            true,
                            tr!("Cerca nell'elenco", "Search the list"),
                        )
                    });
                    if std::mem::take(&mut self.ex.find_focus) {
                        r.request_focus();
                    }
                    if !self.ex.find.is_empty() {
                        // crocetta per svuotare, dentro il campo
                        let c = Rect::from_center_size(
                            pos2(r.rect.right() - 16.0, r.rect.center().y),
                            vec2(24.0, 24.0),
                        );
                        let x = ui.interact(c, r.id.with("x"), Sense::click());
                        x.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                tr!("Svuota la ricerca", "Clear the search"),
                            )
                        });
                        icons::draw(
                            ui.painter(),
                            Ico::Close,
                            c.shrink(6.0),
                            ui.visuals().text_color(),
                        );
                        if x.clicked() {
                            self.ex.find.clear();
                        }
                    }
                }
            });
        });
    }

    // ------------------------------------------------------------ tabella

    pub(super) fn list_page(&mut self, ui: &mut egui::Ui, all: &[Entry]) {
        let ctx = ui.ctx().clone();
        // chi non c'è più non può restare scelto
        let alive: HashSet<&Key> = all.iter().map(|e| &e.key).collect();
        self.list.sel.retain(|k| alive.contains(k));
        if all.is_empty() {
            self.list.order.clear();
            self.welcome(ui);
            return;
        }
        let find = self.ex.find.trim().to_lowercase();
        let (filter, kind) = (self.home.filter, self.home.kind_sel);
        let shown: Vec<&Entry> = all
            .iter()
            .filter(|e| {
                filter.accepts(e.class)
                    && kind.is_none_or(|t| t.matches(e.kind, &e.name))
                    && (find.is_empty() || e.name.to_lowercase().contains(&find))
            })
            .collect();

        let full = ui.available_width();
        let cols = columns(full - 14.0);
        self.table_header(ui, &cols);

        if shown.is_empty() {
            self.list.order.clear();
            ui.add_space(50.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(if find.is_empty() {
                        tr!("Nessun download qui", "No downloads here").to_string()
                    } else {
                        tr!(
                            format!("Nessun download contiene «{}»", self.ex.find.trim()),
                            format!("No download contains “{}”", self.ex.find.trim())
                        )
                    })
                    .size(17.0),
                );
                if ui
                    .button(tr!("Mostra tutti i download", "Show all downloads"))
                    .clicked()
                {
                    self.home.filter = Filter::All;
                    self.home.kind_sel = None;
                    self.ex.find.clear();
                }
            });
            return;
        }

        // l'ordine dello schermo serve alle frecce e a Maiusc+clic
        let mut groups: Vec<(Class, Vec<&Entry>)> = GROUPS
            .iter()
            .map(|c| {
                (
                    *c,
                    shown.iter().copied().filter(|e| e.class == *c).collect(),
                )
            })
            .filter(|(_, v): &(Class, Vec<&Entry>)| !v.is_empty())
            .collect();
        for (c, v) in &mut groups {
            if *c == Class::Done && self.list.sort.is_none() {
                v.reverse(); // gli ultimi finiti in cima
            }
            sort_entries(v, self.list.sort);
        }
        let grouped = filter == Filter::All;
        self.list.order = groups
            .iter()
            .filter(|(c, _)| !grouped || !self.list.collapsed.contains(&(*c as u8)))
            .flat_map(|(_, v)| v.iter().map(|e| e.key.clone()))
            .collect();
        self.list_keys(&ctx, &shown);

        let mut todo: Option<(Act, Key)> = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (c, v) in &groups {
                    if grouped && !self.group_header(ui, *c, v.len()) {
                        continue;
                    }
                    for e in v {
                        if let Some(a) = self.table_row(ui, e, &cols, &shown) {
                            todo = Some((a, e.key.clone()));
                        }
                    }
                }
                // un clic nel vuoto toglie la scelta
                let rest = ui.available_size().max(vec2(0.0, 30.0));
                let (_, r) = ui.allocate_exact_size(rest, Sense::click());
                if r.clicked() {
                    self.list.sel.clear();
                }
                r.context_menu(|ui| self.main_menu(ui));
            });
        if let Some((a, k)) = todo {
            if matches!(a, Act::Up | Act::Down | Act::Verify | Act::ChooseFiles) {
                let one: Vec<&Entry> = all.iter().filter(|e| e.key == k).collect();
                self.act(&ctx, a, &one);
            } else {
                let on = self.selected(all);
                self.act(&ctx, a, &on);
            }
        }
    }

    fn table_header(&mut self, ui: &mut egui::Ui, cols: &[(Col, f32)]) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        let mut x = rect.left();
        for (c, w) in cols {
            let cell = Rect::from_min_size(pos2(x, rect.top()), vec2(*w, rect.height()));
            x += w;
            let r = ui.interact(cell, ui.scope_id().with(("col", *c as u8)), Sense::click());
            let now = self.list.sort.filter(|s| s.0 == *c);
            r.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::ColumnHeader,
                    true,
                    format!(
                        "{}{}",
                        c.label(),
                        match now {
                            Some((_, false)) => tr!(", ordine crescente", ", ascending"),
                            Some((_, true)) => tr!(", ordine decrescente", ", descending"),
                            None => "",
                        }
                    ),
                )
            });
            let r = r.on_hover_text(tr!("Clic per ordinare", "Click to sort"));
            let p = ui.painter().with_clip_rect(cell);
            if r.hovered() {
                p.rect_filled(cell, 0.0, HOVER_BG);
            }
            if r.has_focus() {
                p.rect_stroke(
                    cell,
                    0.0,
                    Stroke::new(2.0, ACCENT_TEXT),
                    egui::StrokeKind::Inside,
                );
            }
            let t = p.text(
                cell.left_center() + vec2(12.0, 0.0),
                Align2::LEFT_CENTER,
                c.label(),
                FontId::proportional(13.0),
                ui.visuals().weak_text_color(),
            );
            if let Some((_, desc)) = now {
                let m = pos2(t.right() + 9.0, cell.center().y);
                let d = if desc { 3.5 } else { -3.5 };
                p.add(egui::Shape::convex_polygon(
                    vec![
                        m + vec2(-4.0, -d / 2.0),
                        m + vec2(4.0, -d / 2.0),
                        m + vec2(0.0, d),
                    ],
                    ACCENT_TEXT,
                    Stroke::NONE,
                ));
            }
            if r.clicked() {
                // crescente, decrescente, ordine di arrivo
                self.list.sort = match now {
                    None => Some((*c, false)),
                    Some((_, false)) => Some((*c, true)),
                    Some((_, true)) => None,
                };
            }
        }
        ui.painter()
            .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, LINE));
    }

    /// Titolo di un gruppo: si apre e si chiude con un clic. Restituisce true se è aperto.
    fn group_header(&mut self, ui: &mut egui::Ui, c: Class, n: usize) -> bool {
        let open = !self.list.collapsed.contains(&(c as u8));
        let title = group_title(c);
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
        r.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                format!(
                    "{title}, {n}, {}",
                    if open {
                        tr!("aperto", "expanded")
                    } else {
                        tr!("chiuso", "collapsed")
                    }
                ),
            )
        });
        let p = ui.painter();
        if r.hovered() {
            p.rect_filled(rect, 0.0, HOVER_BG);
        }
        if r.has_focus() {
            p.rect_stroke(
                rect.shrink(1.0),
                0.0,
                Stroke::new(2.0, ACCENT_TEXT),
                egui::StrokeKind::Inside,
            );
        }
        let col = ui.visuals().weak_text_color();
        icons::draw(
            p,
            if open { Ico::Down } else { Ico::Right },
            Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), vec2(13.0, 13.0)),
            col,
        );
        p.text(
            pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            format!("{title} ({n})"),
            FontId::proportional(13.5),
            col,
        );
        if r.clicked() {
            if open {
                self.list.collapsed.insert(c as u8);
            } else {
                self.list.collapsed.remove(&(c as u8));
            }
        }
        open
    }

    fn click_row(&mut self, k: &Key, toggle: bool, range: bool) {
        let l = &mut self.list;
        if range {
            let pos = |x: &Key| l.order.iter().position(|o| o == x);
            if let (Some(a), Some(b)) = (l.cursor.as_ref().and_then(pos), pos(k)) {
                l.sel = l.order[a.min(b)..=a.max(b)].iter().cloned().collect();
                return; // il punto di partenza resta quello
            }
        }
        if toggle {
            if !l.sel.remove(k) {
                l.sel.insert(k.clone());
            }
        } else {
            l.sel.clear();
            l.sel.insert(k.clone());
        }
        l.cursor = Some(k.clone());
    }

    fn table_row(
        &mut self,
        ui: &mut egui::Ui,
        e: &Entry,
        cols: &[(Col, f32)],
        shown: &[&Entry],
    ) -> Option<Act> {
        let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ROW_H));
        let r = ui.interact(rect, row_id(&e.key), Sense::click());
        let cursor = self.list.cursor.as_ref() == Some(&e.key);
        if cursor && std::mem::take(&mut self.list.scroll) {
            r.scroll_to_me(None);
            r.request_focus();
        }
        let selected = self.list.sel.contains(&e.key);
        r.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, true, selected, e.spoken())
        });
        if r.has_focus() {
            // le frecce spostano la scelta nell'elenco, non il focus tra i pulsanti
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    r.id,
                    egui::EventFilter {
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
        }
        let mut act = None;
        if r.clicked() {
            let m = ui.input(|i| i.modifiers);
            self.click_row(&e.key, m.command, m.shift);
        }
        if r.secondary_clicked() && !selected {
            self.click_row(&e.key, false, false);
        }
        if r.double_clicked() {
            act = main_action(e);
        }
        r.context_menu(|ui| {
            let on: Vec<&Entry> = shown
                .iter()
                .copied()
                .filter(|e| self.list.sel.contains(&e.key))
                .collect();
            if let Some(a) = row_menu(ui, e, &on) {
                act = Some(a);
            }
        });
        if !ui.is_rect_visible(rect) {
            return act;
        }

        let selected = self.list.sel.contains(&e.key);
        let text = ui.visuals().text_color();
        let weak = ui.visuals().weak_text_color();
        let p = ui.painter();
        if selected {
            p.rect_filled(rect, 0.0, SEL_BG);
            p.rect_filled(
                Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
                0.0,
                ACCENT,
            );
        } else if r.hovered() {
            p.rect_filled(rect, 0.0, HOVER_BG);
        }
        if r.has_focus() {
            p.rect_stroke(
                rect.shrink(1.0),
                2.0,
                Stroke::new(1.5, ACCENT_TEXT),
                egui::StrokeKind::Inside,
            );
        }
        p.hline(
            rect.x_range(),
            rect.bottom(),
            Stroke::new(1.0, LINE.gamma_multiply(0.5)),
        );
        let weak = if selected { text } else { weak };
        let mut x = rect.left();
        for (c, w) in cols {
            let cell = Rect::from_min_size(pos2(x, rect.top()), vec2(*w, rect.height()));
            x += w;
            let left = cell.left() + 12.0;
            let room = w - 18.0;
            let write = |s: &str, size: f32, col: Color32, left: f32, room: f32| {
                let mut job = egui::text::LayoutJob::simple_singleline(
                    s.to_string(),
                    FontId::proportional(size),
                    col,
                );
                job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(10.0));
                let g = ui.painter().layout_job(job);
                let y = cell.center().y - g.size().y / 2.0;
                ui.painter().galley(pos2(left, y), g, col);
            };
            match c {
                Col::Name => {
                    let (ico, col) = e.icon();
                    icons::draw(
                        ui.painter(),
                        ico,
                        Rect::from_center_size(
                            pos2(left + 10.0, cell.center().y),
                            vec2(20.0, 20.0),
                        ),
                        col,
                    );
                    write(&e.name, 15.0, text, left + 30.0, room - 30.0);
                }
                Col::Size => {
                    if let Some(s) = e.size {
                        write(&dm::fmt_size(s), 13.5, weak, left, room);
                    }
                }
                Col::Progress => {
                    if let (Some(f), Some(pct)) = (e.fraction, e.percent()) {
                        let bar = Rect::from_min_size(
                            pos2(left, cell.center().y - 4.0),
                            vec2(room - 44.0, 8.0),
                        );
                        let p = ui.painter();
                        p.rect_filled(bar, 4.0, Color32::from_rgb(62, 62, 67));
                        let mut done = bar;
                        done.set_width(bar.width() * f.clamp(0.0, 1.0));
                        p.rect_filled(
                            done,
                            4.0,
                            match e.class {
                                Class::Active => ACCENT,
                                Class::Failed => ERR,
                                _ => Color32::from_rgb(150, 150, 156),
                            },
                        );
                        write(&format!("{pct}%"), 13.5, text, bar.right() + 8.0, 40.0);
                    }
                }
                Col::Speed => {
                    if e.speed > 0.0 {
                        write(&dm::fmt_speed(e.speed), 13.5, text, left, room);
                    }
                }
                Col::Eta => {
                    if let Some(s) = e.eta {
                        write(&dm::fmt_hms(s), 13.5, weak, left, room);
                    }
                }
                Col::Status => write(&e.status, 13.5, e.color, left, room),
            }
        }
        act
    }

    /// Tastiera nell'elenco: frecce, Invio, Spazio, Canc, Ctrl+A.
    fn list_keys(&mut self, ctx: &egui::Context, shown: &[&Entry]) {
        // solo se il focus è sull'elenco o da nessuna parte (non in un campo o su un pulsante)
        let focus = ctx.memory(|m| m.focused());
        let ours = focus.is_none_or(|f| self.list.order.iter().any(|k| row_id(k) == f));
        if !ours || self.home.adding || self.list.removal.is_some() || self.ex.blocking() {
            return;
        }
        use egui::{Key as K, Modifiers as M};
        let on: Vec<&Entry> = shown
            .iter()
            .copied()
            .filter(|e| self.list.sel.contains(&e.key))
            .collect();
        let hit = |m: M, k: K| ctx.input_mut(|i| i.consume_key(m, k));
        if hit(M::COMMAND, K::A) {
            self.list.sel = self.list.order.iter().cloned().collect();
        }
        if !on.is_empty() {
            if hit(M::NONE, K::Delete) {
                self.act(ctx, Act::Remove, &on);
            }
            if hit(M::NONE, K::Space) {
                let a = if on.iter().any(|e| e.can(Act::Pause)) {
                    Act::Pause
                } else {
                    Act::Resume
                };
                // per riscaricare un file spostato serve il comando esplicito, non un tasto
                let on: Vec<&Entry> = on.iter().copied().filter(|e| !e.missing).collect();
                self.act(ctx, a, &on);
            }
            if hit(M::NONE, K::Enter) {
                if let Some(a) = on.first().and_then(|e| main_action(e)) {
                    self.act(ctx, a, &on);
                }
            }
        }
        let n = self.list.order.len() as i64;
        let cur = self
            .list
            .cursor
            .as_ref()
            .and_then(|c| self.list.order.iter().position(|k| k == c))
            .map(|p| p as i64);
        for (k, to) in [
            (K::ArrowDown, cur.map_or(0, |c| c + 1)),
            (K::ArrowUp, cur.map_or(0, |c| c - 1)),
            (K::PageDown, cur.unwrap_or(0) + 8),
            (K::PageUp, cur.unwrap_or(0) - 8),
            (K::Home, 0),
            (K::End, n - 1),
        ] {
            if n > 0 && hit(M::NONE, k) {
                let key = self.list.order[to.clamp(0, n - 1) as usize].clone();
                self.click_row(&key, false, false);
                self.list.scroll = true;
                ctx.request_repaint();
            }
        }
    }

    // ------------------------------------------------------------ dettagli in basso

    /// Il download di cui mostrare i dettagli: solo se ne è scelto uno.
    pub(super) fn detailed<'a>(&self, all: &'a [Entry]) -> Option<&'a Entry> {
        if self.list.hide_details || self.list.sel.len() != 1 {
            return None;
        }
        all.iter().find(|e| self.list.sel.contains(&e.key))
    }

    pub(super) fn details(&mut self, ui: &mut egui::Ui, e: &Entry) {
        let ctx = ui.ctx().clone();
        let weak = ui.visuals().weak_text_color();
        let mut act = None;
        ui.horizontal(|ui| {
            let (ico, col) = e.icon();
            let (r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
            icons::draw(ui.painter(), ico, r, col);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (r, x) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                x.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        tr!("Chiudi i dettagli", "Close the details"),
                    )
                });
                let x = x.on_hover_text(tr!(
                    "Chiudi i dettagli (si riaprono dal Menu)",
                    "Close the details (reopen them from the Menu)"
                ));
                icons::draw(
                    ui.painter(),
                    Ico::Close,
                    r.shrink(7.0),
                    if x.hovered() { Color32::WHITE } else { weak },
                );
                if x.clicked() {
                    self.list.hide_details = true;
                }
                // il comando che serve adesso, a portata di mano
                for a in [
                    Act::Folder,
                    Act::Open,
                    Act::Pause,
                    Act::Resume,
                    Act::ChooseFiles,
                ] {
                    if !e.can(a) {
                        continue;
                    }
                    let label = act_label(a, e);
                    let strong = matches!(a, Act::Open | Act::Resume | Act::ChooseFiles);
                    let b = if strong {
                        egui::Button::new(RichText::new(label).strong().color(ON_ACCENT))
                            .fill(ACCENT)
                    } else {
                        egui::Button::new(label)
                    };
                    let r = ui.add(b);
                    r.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            true,
                            format!("{label}: {}", e.name),
                        )
                    });
                    if r.clicked() {
                        act = Some(a);
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(&e.name).size(16.5).strong()).truncate());
                });
            });
        });
        ui.add_space(2.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let mut facts: Vec<(&str, String, Color32)> =
                    vec![(tr!("Stato", "Status"), e.status.clone(), e.color)];
                let text = ui.visuals().text_color();
                if let (Some(s), Some(p)) = (e.size, e.percent()) {
                    let got = (s as f64 * e.fraction.unwrap_or(0.0) as f64) as u64;
                    facts.push((
                        tr!("Scaricati", "Downloaded"),
                        tr!(
                            format!("{} di {} ({p}%)", dm::fmt_size(got), dm::fmt_size(s)),
                            format!("{} of {} ({p}%)", dm::fmt_size(got), dm::fmt_size(s))
                        ),
                        text,
                    ));
                } else if let Some(s) = e.size {
                    facts.push((tr!("Dimensione", "Size"), dm::fmt_size(s), text));
                }
                if e.speed > 0.0 {
                    facts.push((tr!("Velocità", "Speed"), dm::fmt_speed(e.speed), text));
                }
                if let Some(t) = e.eta {
                    facts.push((tr!("Mancano", "Time left"), dm::fmt_hms(t), text));
                }
                ui.horizontal_wrapped(|ui| {
                    for (k, v, c) in facts {
                        // etichetta e valore in un solo testo: andando a capo restano insieme
                        let mut job = egui::text::LayoutJob::default();
                        for (t, size, col) in [(k, 13.0, weak), ("  ", 13.0, weak), (&v, 15.5, c)] {
                            job.append(
                                t,
                                0.0,
                                egui::TextFormat::simple(FontId::proportional(size), col),
                            );
                        }
                        ui.add(egui::Label::new(job).extend());
                        ui.add_space(14.0);
                    }
                });
                if e.parts.len() > 1 {
                    parts_bar(ui, &e.parts);
                }
                if !e.note.is_empty() && e.note != e.status {
                    let c = if e.class == Class::Failed { ERR } else { weak };
                    ui.add(egui::Label::new(RichText::new(&e.note).color(c)).wrap());
                }
                for (k, v) in [
                    (
                        tr!("Cartella", "Folder"),
                        e.folder.to_string_lossy().into_owned(),
                    ),
                    (tr!("Indirizzo", "Address"), e.url.clone()),
                ] {
                    if !v.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(k).small().color(weak));
                            ui.add(egui::Label::new(v).truncate());
                        });
                    }
                }
            });
        if let Some(a) = act {
            self.act(&ctx, a, &[e]);
        }
    }

    /// Elenco vuoto: dice subito cosa fare.
    fn welcome(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.22).max(10.0));
            ui.add(
                egui::Image::new((self.logo.id(), vec2(84.0, 84.0))).alt_text("Dropall"),
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new(tr!("Cosa vuoi scaricare?", "What do you want to download?"))
                    .size(23.0)
                    .strong(),
            );
            ui.label(
                RichText::new(tr!(
                    "Copia il link di un video, di un file o di un torrent e incollalo qui con Ctrl+V.",
                    "Copy the link of a video, a file or a torrent and paste it here with Ctrl+V."
                ))
                .color(ui.visuals().weak_text_color()),
            );
            ui.add_space(12.0);
            let b = egui::Button::new(
                RichText::new(tr!("Aggiungi un download", "Add a download"))
                    .size(17.0)
                    .strong()
                    .color(ON_ACCENT),
            )
            .fill(ACCENT)
            .min_size(vec2(230.0, 44.0));
            if ui.add(b).clicked() {
                let ctx = ui.ctx().clone();
                self.open_add(&ctx);
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(tr!(
                    "Puoi anche trascinare qui un file .torrent.",
                    "You can also drag a .torrent file here."
                ))
                .small()
                .color(ui.visuals().weak_text_color()),
            );
        });
    }

    /// Ctrl+V fuori da un campo di testo: apre «Aggiungi download» con quello che si è copiato.
    pub(super) fn paste_anywhere(&mut self, ctx: &egui::Context) {
        if self.home.adding || ctx.egui_wants_keyboard_input() || self.home.page != Page::Download {
            return;
        }
        let text = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Paste(t) => Some(t.clone()),
                _ => None,
            })
        });
        if let Some(t) = text.filter(|t| !t.trim().is_empty()) {
            self.offer_links(ctx, &t);
        }
    }
}

/// Cosa fanno doppio clic e Invio.
fn main_action(e: &Entry) -> Option<Act> {
    [Act::ChooseFiles, Act::Open, Act::Resume]
        .into_iter()
        .find(|a| e.can(*a) && !(*a == Act::Resume && e.missing))
        .or((e.class == Class::Done).then_some(Act::Folder))
}

fn act_label(a: Act, e: &Entry) -> &'static str {
    match a {
        Act::Pause if e.seeding => tr!("Smetti di condividere", "Stop seeding"),
        Act::Pause => tr!("Pausa", "Pause"),
        Act::Resume if e.missing => tr!("Scarica di nuovo", "Download again"),
        Act::Resume if e.class == Class::Failed => tr!("Riprova", "Retry"),
        Act::Resume => tr!("Riprendi", "Resume"),
        Act::Open => tr!("Apri file", "Open file"),
        Act::Folder => tr!("Apri cartella", "Open folder"),
        Act::Remove => tr!("Elimina…", "Remove…"),
        Act::CopyLink => tr!("Copia il link", "Copy the link"),
        Act::Up => tr!("Sposta su nella coda", "Move up in the queue"),
        Act::Down => tr!("Sposta giù nella coda", "Move down in the queue"),
        Act::Verify => tr!("Controlla il file (SHA-256)…", "Check the file (SHA-256)…"),
        Act::ChooseFiles => tr!("Scegli i file…", "Choose files…"),
    }
}

/// Menu del clic destro: solo i comandi che hanno senso per le righe scelte.
fn row_menu(ui: &mut egui::Ui, e: &Entry, on: &[&Entry]) -> Option<Act> {
    let single = on.len() <= 1;
    let mut act = None;
    for group in [
        &[Act::ChooseFiles, Act::Open, Act::Folder][..],
        &[Act::Resume, Act::Pause, Act::Up, Act::Down][..],
        &[Act::CopyLink, Act::Verify][..],
        &[Act::Remove][..],
    ] {
        let mut any = false;
        for a in group {
            let only_one = matches!(a, Act::Up | Act::Down | Act::Verify | Act::ChooseFiles);
            let able = if only_one {
                single && e.can(*a)
            } else {
                e.can(*a) || on.iter().any(|x| x.can(*a))
            };
            if !able {
                continue;
            }
            any = true;
            if ui.button(act_label(*a, e)).clicked() {
                act = Some(*a);
                ui.close();
            }
        }
        if any && group[0] != Act::Remove {
            ui.separator();
        }
    }
    act
}

/// Riduce l'avanzamento delle connessioni a un massimo di `max` barre, facendo la media dei gruppi.
fn group_parts(parts: &[f32], max: usize) -> Vec<f32> {
    if parts.len() <= max || max == 0 {
        return parts.to_vec();
    }
    (0..max)
        .map(|i| {
            let a = i * parts.len() / max;
            let b = ((i + 1) * parts.len() / max).max(a + 1);
            parts[a..b].iter().sum::<f32>() / (b - a) as f32
        })
        .collect()
}

/// Mappa del file: ogni tassello è un pezzo, e si riempie man mano che arriva.
fn parts_bar(ui: &mut egui::Ui, parts: &[f32]) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 12.0), Sense::hover());
    r.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Image,
            true,
            tr!("Pezzi del file scaricati", "Downloaded pieces of the file"),
        )
    });
    let bars = group_parts(parts, (rect.width() / 12.0) as usize);
    let w = rect.width() / bars.len().max(1) as f32;
    for (i, f) in bars.iter().enumerate() {
        let c = Rect::from_min_size(
            pos2(rect.left() + i as f32 * w, rect.top()),
            vec2(w - 2.0, rect.height()),
        );
        ui.painter()
            .rect_filled(c, 2.0, Color32::from_rgb(62, 62, 67));
        let mut d = c;
        d.set_width(c.width() * f.clamp(0.0, 1.0));
        ui.painter().rect_filled(d, 2.0, ACCENT);
    }
}

/// Pulsante della barra in alto: icona e, sotto, cosa fa.
fn tool(
    ui: &mut egui::Ui,
    ico: Ico,
    label: &str,
    hint: &str,
    enabled: bool,
    primary: bool,
) -> egui::Response {
    let font = FontId::proportional(13.0);
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, r) = ui.allocate_exact_size(vec2((tw + 20.0).max(78.0), 54.0), sense);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let p = ui.painter();
    let col = if primary {
        ON_ACCENT
    } else if enabled {
        ui.visuals().text_color()
    } else {
        Color32::from_rgb(118, 118, 124)
    };
    if primary {
        p.rect_filled(rect, 8.0, if r.hovered() { ACCENT_TEXT } else { ACCENT });
    } else if r.hovered() && enabled {
        p.rect_filled(rect, 8.0, Color32::from_rgb(58, 58, 63));
    }
    if r.has_focus() {
        p.rect_stroke(
            rect,
            8.0,
            Stroke::new(2.0, if primary { Color32::WHITE } else { ACCENT_TEXT }),
            egui::StrokeKind::Inside,
        );
    }
    icons::draw(
        p,
        ico,
        Rect::from_center_size(pos2(rect.center().x, rect.top() + 19.0), vec2(20.0, 20.0)),
        col,
    );
    p.text(
        pos2(rect.center().x, rect.bottom() - 11.0),
        Align2::CENTER_CENTER,
        label,
        font,
        col,
    );
    r.on_hover_text(hint)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, class: Class, size: u64) -> Entry {
        Entry {
            key: Key::File(size),
            name: name.into(),
            kind: Kind::File,
            class,
            size: Some(size),
            fraction: None,
            speed: 0.0,
            eta: None,
            status: String::new(),
            color: OK,
            note: String::new(),
            parts: Vec::new(),
            file: (class == Class::Done).then(|| PathBuf::from(name)),
            folder: PathBuf::new(),
            url: "https://x.org/a".into(),
            choose: false,
            seeding: false,
            missing: false,
        }
    }

    #[test]
    fn many_connections_are_grouped_to_fit() {
        let p: Vec<f32> = (0..48).map(|i| i as f32 / 47.0).collect();
        let g = group_parts(&p, 20);
        assert_eq!(g.len(), 20);
        assert!(g.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(group_parts(&[0.5, 1.0], 20), vec![0.5, 1.0]);
    }

    #[test]
    fn commands_match_the_state() {
        let d = entry("a.zip", Class::Done, 1);
        assert!(d.can(Act::Open) && !d.can(Act::Pause) && !d.can(Act::Resume));
        let a = entry("a.zip", Class::Active, 1);
        assert!(a.can(Act::Pause) && !a.can(Act::Resume) && !a.can(Act::Open));
        for c in [Class::Paused, Class::Failed] {
            let e = entry("a.zip", c, 1);
            assert!(e.can(Act::Resume) && !e.can(Act::Pause) && !e.can(Act::Open));
        }
        // spostato o cancellato: si può riscaricare, ma non con doppio clic o Invio
        let mut m = entry("a.iso", Class::Done, 1);
        m.missing = true;
        assert!(m.can(Act::Resume));
        assert!(main_action(&m) == Some(Act::Open));
        m.class = Class::Paused;
        m.file = None;
        assert!(main_action(&m).is_none());
        let mut t = entry("t", Class::Active, 1);
        t.kind = Kind::Torrent;
        t.choose = true;
        assert!(t.can(Act::ChooseFiles) && !t.can(Act::Pause));
        assert_eq!(main_action(&t), Some(Act::ChooseFiles));
    }

    #[test]
    fn columns_fit_and_sorting_works() {
        for w in [600.0, 720.0, 900.0, 1400.0] {
            let c = columns(w);
            assert!(c.iter().map(|c| c.1).sum::<f32>() <= w + 0.5, "{w}");
            assert!(c.iter().any(|c| c.0 == Col::Progress) && c.iter().any(|c| c.0 == Col::Status));
        }
        let (a, b) = (entry("b", Class::Done, 1), entry("A", Class::Done, 2));
        let mut v = vec![&a, &b];
        sort_entries(&mut v, Some((Col::Name, false)));
        assert_eq!(v[0].name, "A");
        sort_entries(&mut v, Some((Col::Size, true)));
        assert_eq!(v[0].size, Some(2));
    }
}
