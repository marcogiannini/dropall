// SPDX-License-Identifier: GPL-3.0-or-later
//! Interfaccia delle funzioni di contorno: barra dei comandi (Ctrl+K), scorciatoie (F1),
//! ricerca nell'elenco (Ctrl+F), importa/esporta, file di una pagina web, azione a fine download
//! e le opzioni di rete e sistema.
use super::home::{Page, Section};
use super::list::Act;
use super::{card, App};
use crate::dm::{self, State};
use crate::downloader::{temp_dir, Input, Job};
use crate::extras::{self, AfterAll, SiteFile};
use crate::tr;
use eframe::egui::{self, RichText};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Secondi di attesa prima di sospendere, spegnere o chiudere, per poter cambiare idea.
const GRACE_SECS: u64 = 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd {
    GoDownload,
    GoQueues,
    GoTorrent,
    GoSettings,
    PauseAll,
    ResumeAll,
    ClearFinished,
    ClearHistory,
    Find,
    Paste,
    Import,
    Export,
    SiteFiles,
    OpenFolder,
    Shortcuts,
    Report,
    AfterNothing,
    AfterQuit,
    AfterSleep,
    AfterShutdown,
    Preview,
    ExportSettings,
    ImportSettings,
}

const COMMANDS: [Cmd; 23] = [
    Cmd::GoDownload,
    Cmd::GoQueues,
    Cmd::GoTorrent,
    Cmd::GoSettings,
    Cmd::PauseAll,
    Cmd::ResumeAll,
    Cmd::ClearFinished,
    Cmd::ClearHistory,
    Cmd::Find,
    Cmd::Paste,
    Cmd::Import,
    Cmd::Export,
    Cmd::SiteFiles,
    Cmd::OpenFolder,
    Cmd::Shortcuts,
    Cmd::Report,
    Cmd::AfterNothing,
    Cmd::AfterQuit,
    Cmd::AfterSleep,
    Cmd::AfterShutdown,
    Cmd::Preview,
    Cmd::ExportSettings,
    Cmd::ImportSettings,
];

fn cmd_label(c: Cmd) -> &'static str {
    match c {
        Cmd::GoDownload => tr!("Vai ai download", "Go to Downloads"),
        Cmd::GoQueues => tr!("Vai a Code e orari", "Go to Queues & schedule"),
        Cmd::GoTorrent => tr!("Impostazioni dei torrent", "Torrent settings"),
        Cmd::GoSettings => tr!("Vai a Impostazioni", "Go to Settings"),
        Cmd::PauseAll => tr!("Metti in pausa tutti i download", "Pause all downloads"),
        Cmd::ResumeAll => tr!("Riprendi tutti i download", "Resume all downloads"),
        Cmd::ClearFinished => tr!(
            "Togli dall'elenco i download finiti",
            "Remove finished downloads from the list"
        ),
        Cmd::ClearHistory => tr!(
            "Cancella la cronologia dei download…",
            "Clear the download history…"
        ),
        Cmd::Find => tr!("Cerca nell'elenco", "Search the list"),
        Cmd::Paste => tr!(
            "Incolla un link dagli appunti",
            "Paste a link from the clipboard"
        ),
        Cmd::Import => tr!(
            "Importa un elenco di link da un file…",
            "Import a list of links from a file…"
        ),
        Cmd::Export => tr!(
            "Esporta l'elenco dei download in un file…",
            "Export the download list to a file…"
        ),
        Cmd::SiteFiles => tr!(
            "Cerca i file di una pagina web…",
            "Find the files on a web page…"
        ),
        Cmd::OpenFolder => tr!("Apri la cartella dei download", "Open the downloads folder"),
        Cmd::Shortcuts => tr!(
            "Mostra le scorciatoie da tastiera",
            "Show keyboard shortcuts"
        ),
        Cmd::Report => tr!("Segnala un problema", "Report a problem"),
        Cmd::Preview => tr!(
            "Anteprima di un video prima di scaricarlo…",
            "Preview a video before downloading…"
        ),
        Cmd::ExportSettings => tr!(
            "Esporta le impostazioni in un file…",
            "Export settings to a file…"
        ),
        Cmd::ImportSettings => tr!(
            "Importa le impostazioni da un file…",
            "Import settings from a file…"
        ),
        Cmd::AfterNothing => tr!(
            "Alla fine dei download: non fare niente",
            "When downloads finish: do nothing"
        ),
        Cmd::AfterQuit => tr!(
            "Alla fine dei download: chiudi Dropall",
            "When downloads finish: close Dropall"
        ),
        Cmd::AfterSleep => tr!(
            "Alla fine dei download: sospendi il computer",
            "When downloads finish: put the computer to sleep"
        ),
        Cmd::AfterShutdown => tr!(
            "Alla fine dei download: spegni il computer",
            "When downloads finish: shut the computer down"
        ),
    }
}

#[derive(Default)]
enum SiteState {
    #[default]
    Idle,
    Loading(Receiver<Result<Vec<SiteFile>, String>>),
    Ready(Vec<(SiteFile, bool)>),
    Failed(String),
}

pub struct SiteUi {
    url: String,
    state: SiteState,
}

#[derive(Default)]
pub struct ExtraUi {
    palette: bool,
    palette_query: String,
    palette_sel: usize,
    palette_fresh: bool,
    shortcuts: bool,
    site: Option<SiteUi>,
    /// testo cercato nell'elenco dei download
    pub find: String,
    pub find_focus: bool,
    /// chiede alla casella del link di incollare dagli appunti
    pub paste_pending: bool,
    /// finestra «Cancellare la cronologia?» aperta
    pub confirm_clear: bool,
    pub after_all: AfterAll,
    /// è stato visto almeno un download in corso da quando si è scelta l'azione
    armed: bool,
    countdown: Option<Instant>,
    verify: Option<VerifyUi>,
    multi: Option<MultiAsk>,
    tfiles: Option<TFilesUi>,
    /// velocità totale, un campione al secondo (per il widget)
    speeds: std::collections::VecDeque<f32>,
    speed_at: Option<Instant>,
    sub_new: String,
    sub_tick_at: Option<Instant>,
    sub_started: bool,
    /// avviso visibile per qualche secondo
    notice: Option<(String, Instant)>,
    tprompted: std::collections::HashSet<String>,
    preview: Option<PreviewUi>,
    /// link trovato negli appunti, in attesa di una risposta
    clip_offer: Option<String>,
    last_clip: String,
    was_focused: bool,
    /// riprove automatiche dei file: id → (tentativi, quando è fallito)
    retries: std::collections::HashMap<u64, (u8, Option<Instant>)>,
    pub(super) applied_limit: Option<u32>,
    pub(super) access_applied: Option<(bool, bool)>,
}

/// Scelta dei file di un torrent.
pub struct TFilesUi {
    hash: String,
    name: String,
    files: Vec<crate::torrent::TFile>,
    sel: Vec<bool>,
}

/// Più file da avviare adesso: si chiede se partono tutti o solo il primo.
pub struct MultiAsk {
    lines: Vec<String>,
    queue: u64,
    own: u32,
    /// le opzioni valide al momento dell'aggiunta (cartella, connessioni…)
    dl: crate::config::Config,
    remember: bool,
}

enum VerifyState {
    Idle,
    Working(Receiver<Result<String, String>>),
    Done(Result<String, String>),
}

pub struct VerifyUi {
    path: std::path::PathBuf,
    expected: String,
    state: VerifyState,
}

enum PreviewState {
    Idle,
    Loading(Receiver<Result<extras::Preview, String>>),
    Ready(extras::Preview),
    Failed(String),
}

pub struct PreviewUi {
    sel: Vec<bool>,
    url: String,
    state: PreviewState,
}

impl ExtraUi {
    /// Una finestra è aperta sopra l'elenco: i tasti dell'elenco non devono agire.
    pub(super) fn blocking(&self) -> bool {
        self.palette || self.shortcuts || self.confirm_clear || self.multi.is_some()
    }
}

impl App {
    /// Scorciatoie globali: Ctrl+K, F1, Ctrl+F.
    pub(super) fn extra_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            self.ex.palette = !self.ex.palette;
            self.ex.palette_query.clear();
            self.ex.palette_sel = 0;
            self.ex.palette_fresh = true;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.ex.shortcuts = !self.ex.shortcuts;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            self.run_cmd(ctx, Cmd::Find);
        }
    }

    pub(super) fn run_cmd(&mut self, ctx: &egui::Context, c: Cmd) {
        match c {
            Cmd::GoDownload => self.go_to(ctx, Page::Download),
            Cmd::GoQueues => self.go_to(ctx, Page::Queues),
            Cmd::GoTorrent => self.go_to_section(ctx, Section::Torrent),
            Cmd::GoSettings => self.go_to(ctx, Page::Settings),
            Cmd::PauseAll => self.act_all(ctx, Act::Pause),
            Cmd::ResumeAll => self.act_all(ctx, Act::Resume),
            Cmd::ClearFinished => self.dm.clear_finished(),
            Cmd::ClearHistory => {
                self.go_to(ctx, Page::Download);
                self.ex.confirm_clear = true;
            }
            Cmd::Find => {
                self.go_to(ctx, Page::Download);
                self.ex.find_focus = true;
            }
            Cmd::Paste => {
                self.open_add(ctx);
                self.ex.paste_pending = true;
            }
            Cmd::Import => self.import_list(ctx),
            Cmd::Export => self.export_list(),
            Cmd::SiteFiles => {
                self.ex.site = Some(SiteUi {
                    url: String::new(),
                    state: SiteState::Idle,
                });
            }
            Cmd::OpenFolder => super::open_folder(&self.cfg.dm_dir),
            Cmd::Shortcuts => self.ex.shortcuts = true,
            Cmd::Report => extras::open_url(&extras::issue_url(
                crate::selfupdate::CURRENT,
                self.tools.ytdlp.as_deref().unwrap_or("?"),
            )),
            Cmd::Preview => {
                let first = self
                    .home
                    .input
                    .lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .unwrap_or("")
                    .to_string();
                self.open_preview(first);
            }
            Cmd::ExportSettings => self.export_settings(),
            Cmd::ImportSettings => self.import_settings(),
            Cmd::AfterNothing => self.set_after_all(AfterAll::Nothing),
            Cmd::AfterQuit => self.set_after_all(AfterAll::Quit),
            Cmd::AfterSleep => self.set_after_all(AfterAll::Sleep),
            Cmd::AfterShutdown => self.set_after_all(AfterAll::Shutdown),
        }
        ctx.request_repaint();
    }

    /// Avviso breve in basso, letto anche dallo screen reader.
    pub(super) fn notice(&mut self, msg: &str) {
        self.ex.notice = Some((msg.to_string(), Instant::now()));
        self.sr_say(msg);
    }

    fn notice_window(&mut self, ctx: &egui::Context) {
        let Some((text, at)) = self.ex.notice.clone() else {
            return;
        };
        if at.elapsed().as_secs() >= 7 {
            self.ex.notice = None;
            return;
        }
        egui::Window::new(tr!("Avviso", "Notice"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -40.0])
            .show(ctx, |ui| {
                ui.label(text);
            });
        ctx.request_repaint_after(Duration::from_secs(1));
    }

    fn sr_say(&mut self, msg: &str) {
        self.sr_text = msg.to_string();
        self.sr_flip = !self.sr_flip;
    }

    pub(super) fn set_after_all(&mut self, a: AfterAll) {
        self.ex.after_all = a;
        self.ex.armed = false;
        self.ex.countdown = None;
    }

    /// Aggiunge al campo del link le righe di un file di elenco.
    fn import_list(&mut self, ctx: &egui::Context) {
        let Some(p) = rfd::FileDialog::new()
            .add_filter(
                tr!("Elenco di link", "List of links"),
                &["txt", "list", "csv"],
            )
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&p) {
            Ok(t) => {
                let lines = extras::parse_list(&t);
                if !lines.is_empty() {
                    self.offer_links(ctx, &lines.join("\n"));
                }
            }
            Err(e) => self.sr_say(&format!(
                "{}: {e}",
                tr!("Non riesco a leggere il file", "Could not read the file")
            )),
        }
    }

    fn export_list(&mut self) {
        let Some(p) = rfd::FileDialog::new()
            .set_file_name("dropall-elenco.txt")
            .save_file()
        else {
            return;
        };
        let mut text = String::from("# Dropall: elenco dei download\n");
        for it in self.dm.snapshot().items {
            text.push_str(&it.url);
            text.push('\n');
        }
        let _ = std::fs::write(p, text);
    }

    // ------------------------------------------------------------ widget velocità

    fn total_speed(&self) -> (f64, usize) {
        let g = self.active_glance();
        (g.iter().map(|g| g.speed).sum(), g.len())
    }

    /// Piccola finestra sempre in primo piano con la velocità e il grafico.
    fn speed_widget(&mut self, ctx: &egui::Context) {
        if !self.cfg.speed_widget {
            self.ex.speeds.clear();
            return;
        }
        let (total, n) = self.total_speed();
        let tick = self
            .ex
            .speed_at
            .map(|t| t.elapsed().as_secs_f32() >= 1.0)
            .unwrap_or(true);
        if tick {
            self.ex.speed_at = Some(Instant::now());
            self.ex.speeds.push_back(total as f32);
            while self.ex.speeds.len() > 60 {
                self.ex.speeds.pop_front();
            }
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        let limit = self.effective_limit();
        let speeds: Vec<f32> = self.ex.speeds.iter().copied().collect();
        let mut close = false;
        let builder = egui::ViewportBuilder::default()
            .with_title(tr!("Velocità", "Speed"))
            .with_inner_size([300.0, 170.0])
            .with_resizable(false)
            .with_always_on_top();
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("speed_widget"),
            builder,
            |ui, class| {
                let body = |ui: &mut egui::Ui| {
                    ui.label(
                        RichText::new(dm::fmt_speed(total))
                            .size(26.0)
                            .strong()
                            .color(super::ACCENT_TEXT),
                    );
                    ui.label(tr!(format!("{n} in corso"), format!("{n} active")));
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 56.0),
                        egui::Sense::hover(),
                    );
                    resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Image,
                            true,
                            tr!("Grafico della velocità", "Speed graph"),
                        )
                    });
                    let max = speeds.iter().copied().fold(1.0_f32, f32::max);
                    let step = rect.width() / 59.0;
                    let pts: Vec<egui::Pos2> = speeds
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            egui::pos2(
                                rect.right() - step * (speeds.len() - 1 - i) as f32,
                                rect.bottom() - rect.height() * (v / max),
                            )
                        })
                        .collect();
                    if pts.len() > 1 {
                        ui.painter().add(egui::Shape::line(
                            pts,
                            egui::Stroke::new(2.0, super::ACCENT_TEXT),
                        ));
                    }
                    ui.label(if limit > 0 {
                        tr!(
                            format!("Limite: {limit} KB/s"),
                            format!("Limit: {limit} KB/s")
                        )
                    } else {
                        tr!("Limite: nessuno", "Limit: none").to_string()
                    });
                };
                if class == egui::ViewportClass::EmbeddedWindow {
                    body(ui);
                } else {
                    egui::Frame::central_panel(ui.style()).show(ui, body);
                }
                if ui.ctx().input(|i| i.viewport().close_requested()) {
                    close = true;
                }
            },
        );
        if close {
            self.cfg.speed_widget = false;
        }
    }

    // ------------------------------------------------------------ iscrizioni

    fn archive_path(id: u32) -> String {
        crate::tools::config_dir()
            .map(|d| d.join(format!("archive-{id}.txt")))
            .unwrap_or_else(|| std::path::PathBuf::from(format!("archive-{id}.txt")))
            .to_string_lossy()
            .into_owned()
    }

    /// Controlla le iscrizioni scadute (ogni minuto) e, all'avvio, quelle da controllare.
    fn subscriptions_tick(&mut self, ctx: &egui::Context) {
        if self.cfg.subscriptions.is_empty() {
            return;
        }
        let due_check = self
            .ex
            .sub_tick_at
            .map(|t| t.elapsed().as_secs() >= 60)
            .unwrap_or(true);
        if !due_check {
            return;
        }
        self.ex.sub_tick_at = Some(Instant::now());
        if !self.ex.sub_started {
            self.ex.sub_started = true;
            if !self.cfg.sub_check_on_start {
                return;
            }
        }
        self.check_subscriptions(ctx, false);
    }

    /// Avvia il controllo di una iscrizione alla volta (finché non c'è un'altra
    /// scarica in corso). `force`: ignora l'intervallo.
    pub(super) fn check_subscriptions(&mut self, ctx: &egui::Context, force: bool) {
        if self.running {
            return;
        }
        let now = chrono::Utc::now().timestamp();
        let every = self.cfg.sub_check_hours.max(1) as i64 * 3600;
        let Some(i) = self
            .cfg
            .subscriptions
            .iter()
            .position(|s| force || now - s.last_check >= every)
        else {
            return;
        };
        let s = self.cfg.subscriptions[i].clone();
        let mut cfg = self.cfg.clone();
        cfg.archive_file = Self::archive_path(s.id);
        cfg.playlist = true;
        // la prima volta si prendono solo gli ultimi video, poi tutti i nuovi
        cfg.playlist_items = if s.last_check == 0 { "1:3" } else { "1:30" }.to_string();
        self.cfg.subscriptions[i].last_check = now;
        self.cfg.save();
        self.notice(&tr!(
            format!("Controllo i video nuovi di «{}»", s.name),
            format!("Checking new videos of “{}”", s.name)
        ));
        self.begin_batch(ctx, vec![Input::Link(s.url)], cfg);
    }

    pub(super) fn subscriptions_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.label(RichText::new(tr!("Iscrizioni", "Subscriptions")).strong());
            ui.label(
                RichText::new(tr!(
                    "Un canale o una playlist: Dropall scarica solo i video nuovi. La prima volta prende gli ultimi 3.",
                    "A channel or playlist: Dropall downloads only new videos. The first time it takes the latest 3."
                ))
                .small()
                .color(weak),
            );
            let mut remove: Option<usize> = None;
            for (i, s) in self.cfg.subscriptions.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(&s.name).truncate());
                    let r = ui.small_button(tr!("Rimuovi", "Remove"));
                    r.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            true,
                            format!("{} {}", tr!("Rimuovi", "Remove"), s.name),
                        )
                    });
                    if r.clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                let s = self.cfg.subscriptions.remove(i);
                let _ = std::fs::remove_file(Self::archive_path(s.id));
            }
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.ex.sub_new)
                        .hint_text("https://www.youtube.com/@canale")
                        .desired_width(300.0),
                );
                let ok = self.ex.sub_new.trim().starts_with("http");
                ui.add_enabled_ui(ok, |ui| {
                    if ui.button(tr!("Aggiungi", "Add")).clicked() {
                        let url = self.ex.sub_new.trim().to_string();
                        let id = self
                            .cfg
                            .subscriptions
                            .iter()
                            .map(|s| s.id)
                            .max()
                            .unwrap_or(0)
                            + 1;
                        let name = url
                            .trim_end_matches('/')
                            .rsplit('/')
                            .next()
                            .filter(|n| !n.is_empty())
                            .unwrap_or(&url)
                            .to_string();
                        self.cfg.subscriptions.push(crate::config::Subscription {
                            id,
                            url,
                            name,
                            last_check: 0,
                        });
                        self.ex.sub_new.clear();
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(tr!("Controlla ogni", "Check every"));
                ui.add(egui::DragValue::new(&mut self.cfg.sub_check_hours).range(1..=168))
                    .widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::SpinButton,
                            true,
                            tr!("Ore tra i controlli", "Hours between checks"),
                        )
                    });
                ui.label(tr!("ore", "hours"));
                ui.checkbox(
                    &mut self.cfg.sub_check_on_start,
                    tr!("anche all'avvio", "also at startup"),
                );
            });
            ui.add_enabled_ui(!self.cfg.subscriptions.is_empty() && !self.running, |ui| {
                if ui.button(tr!("Controlla adesso", "Check now")).clicked() {
                    self.check_subscriptions(ctx, true);
                }
            });
        });
    }

    /// Opzioni dei video: sottotitoli, capitoli, cartelle automatiche.
    pub(super) fn media_options_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("Sottotitoli (lingue)", "Subtitles (languages)"));
            ui.add(
                egui::TextEdit::singleline(&mut self.cfg.subs_langs)
                    .hint_text("it,en")
                    .desired_width(110.0),
            )
            .widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::TextInput,
                    true,
                    tr!("Lingue dei sottotitoli", "Subtitle languages"),
                )
            });
            ui.checkbox(
                &mut self.cfg.subs_embed,
                tr!("dentro il video", "inside the video"),
            );
        });
        ui.checkbox(
            &mut self.cfg.embed_chapters,
            tr!("Inserisci i capitoli nei video", "Embed chapters in videos"),
        );
        super::labeled(
            ui,
            tr!("Sottocartella automatica", "Automatic subfolder"),
            |ui, id| {
                egui::ComboBox::from_id_salt(id)
                    .selected_text(folder_by_label(&self.cfg.folder_by))
                    .show_ui(ui, |ui| {
                        for s in ["none", "channel", "site"] {
                            if ui
                                .selectable_label(self.cfg.folder_by == s, folder_by_label(s))
                                .clicked()
                            {
                                self.cfg.folder_by = s.to_string();
                            }
                        }
                    })
                    .response
            },
        );
    }

    // ------------------------------------------------------------ file di un torrent

    pub(super) fn open_torrent_files(&mut self, hash: &str, name: &str) {
        if let Some(files) = self.hub.files(hash) {
            let sel = files.iter().map(|f| !f.pad).collect();
            self.ex.tfiles = Some(TFilesUi {
                hash: hash.to_string(),
                name: name.to_string(),
                files,
                sel,
            });
        }
    }

    /// Quando un torrent ha il metadata e aspetta la scelta, apre la finestra (una volta sola).
    fn torrent_files_tick(&mut self) {
        if self.ex.tfiles.is_some() {
            return;
        }
        let tors = self.hub.snapshot();
        for t in tors.iter().filter(|t| t.needs_choice) {
            if self.ex.tprompted.insert(t.hash.clone()) {
                let name = if t.name.is_empty() { &t.hash } else { &t.name };
                self.open_torrent_files(&t.hash.clone(), &name.clone());
                if self.ex.tfiles.is_some() {
                    break;
                }
            }
        }
    }

    fn torrent_files_window(&mut self, ctx: &egui::Context) {
        let Some(w) = self.ex.tfiles.as_mut() else {
            return;
        };
        let separate = self.cfg.separate_windows;
        let mut open = true;
        let mut go = false;
        let mut all = false;
        let mut cancel = false;
        let shown: Vec<usize> = (0..w.files.len()).filter(|&i| !w.files[i].pad).collect();
        let total: u64 = shown
            .iter()
            .filter(|&&i| w.sel[i])
            .map(|&i| w.files[i].size)
            .sum();
        let count = shown.iter().filter(|&&i| w.sel[i]).count();
        tool_window(
            ctx,
            separate,
            "tfiles",
            tr!("Scegli i file da scaricare", "Choose the files to download"),
            [600.0, 520.0],
            &mut open,
            &mut |ui| {
                ui.add(egui::Label::new(RichText::new(&w.name).strong()).truncate());
                ui.horizontal(|ui| {
                    if ui.button(tr!("Seleziona tutto", "Select all")).clicked() {
                        for &i in &shown {
                            w.sel[i] = true;
                        }
                    }
                    if ui.button(tr!("Deseleziona tutto", "Select none")).clicked() {
                        for &i in &shown {
                            w.sel[i] = false;
                        }
                    }
                });
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for &i in &shown {
                            let f = &w.files[i];
                            let text = format!("{}   ({})", f.path, dm::fmt_size(f.size));
                            ui.checkbox(&mut w.sel[i], text);
                        }
                    });
                ui.separator();
                ui.label(tr!(
                    format!("{count} file scelti, {}", dm::fmt_size(total)),
                    format!("{count} files chosen, {}", dm::fmt_size(total))
                ));
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(count > 0, |ui| {
                        if ui
                            .button(tr!("Scarica la selezione", "Download the selection"))
                            .clicked()
                        {
                            go = true;
                        }
                    });
                    if ui
                        .button(tr!("Scarica tutto", "Download everything"))
                        .clicked()
                    {
                        all = true;
                    }
                    if ui.button(tr!("Più tardi", "Later")).clicked() {
                        cancel = true;
                    }
                });
            },
        );
        if all {
            for &i in &shown {
                w.sel[i] = true;
            }
            go = true;
        }
        if go {
            let hash = w.hash.clone();
            let sel = w.sel.clone();
            self.hub.set_files(&hash, &sel);
            self.ex.tfiles = None;
        } else if cancel || !open {
            self.ex.tfiles = None;
        }
    }

    // ------------------------------------------------------------ più file insieme

    /// Aggiunge i file e, se `now`, li avvia. Con più di un file chiede se partono tutti
    /// insieme o solo il primo (a meno che nelle impostazioni non sia già deciso).
    /// Restituisce quanti link validi ci sono.
    pub(super) fn queue_files(
        &mut self,
        lines: Vec<String>,
        queue: u64,
        own: u32,
        now: bool,
    ) -> usize {
        let valid = lines
            .iter()
            .filter(|l| l.starts_with("http://") || l.starts_with("https://"))
            .count();
        if valid == 0 {
            return 0;
        }
        // link già in elenco (e non falliti): si saltano, con un avviso
        let known: std::collections::HashSet<String> = self
            .dm
            .snapshot()
            .items
            .into_iter()
            .filter(|i| i.state != State::Failed)
            .map(|i| i.url)
            .collect();
        let (lines, dups): (Vec<String>, Vec<String>) = lines.into_iter().partition(|l| {
            !(l.starts_with("http://") || l.starts_with("https://")) || !known.contains(l.trim())
        });
        if !dups.is_empty() {
            let n = dups.len();
            self.notice(&tr!(
                format!("{n} link già presenti nell'elenco: saltati"),
                format!("{n} links already in the list: skipped")
            ));
            if lines
                .iter()
                .all(|l| !(l.starts_with("http://") || l.starts_with("https://")))
            {
                return valid;
            }
        }
        let valid = lines
            .iter()
            .filter(|l| l.starts_with("http://") || l.starts_with("https://"))
            .count();
        if !now {
            return self.add_file_downloads(&lines, queue, own);
        }
        if valid >= 2 && self.cfg.multi_choice == "ask" {
            self.ex.multi = Some(MultiAsk {
                lines,
                queue,
                own,
                dl: self.dl.clone(),
                remember: false,
            });
            return valid;
        }
        let choice = self.cfg.multi_choice.clone();
        self.run_files(lines, queue, own, &choice)
    }

    /// `choice`: "all" tutti insieme, "first" solo il primo, altro = il numero delle impostazioni.
    fn run_files(&mut self, lines: Vec<String>, queue: u64, own: u32, choice: &str) -> usize {
        let n = self.add_file_downloads(&lines, queue, own);
        if n > 0 {
            let at_once = match choice {
                "all" => n.min(dm::MAX_PARALLEL as usize) as u8,
                "first" => 1,
                _ => self.cfg.dm_parallel,
            };
            self.dm.start_queue_n(queue, at_once);
        }
        n
    }

    fn multi_window(&mut self, ctx: &egui::Context) {
        let Some(m) = self.ex.multi.as_mut() else {
            return;
        };
        let count = m.lines.len();
        let mut pick: Option<&'static str> = None;
        let mut cancel = false;
        egui::Window::new(tr!("Più file da scaricare", "Several files to download"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([460.0, 0.0])
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(tr!(
                        format!("Hai aggiunto {count} file. Come vuoi iniziare?"),
                        format!("You added {count} files. How do you want to start?")
                    ))
                    .strong(),
                );
                ui.add_space(6.0);
                if ui
                    .button(tr!(
                        "Inizia subito tutti insieme",
                        "Start all of them now, together"
                    ))
                    .clicked()
                {
                    pick = Some("all");
                }
                if ui
                    .button(tr!(
                        "Inizia solo il primo e metti gli altri in coda",
                        "Start only the first and queue the rest"
                    ))
                    .clicked()
                {
                    pick = Some("first");
                }
                ui.add_space(4.0);
                ui.checkbox(
                    &mut m.remember,
                    tr!(
                        "Ricorda la scelta (si cambia nelle impostazioni)",
                        "Remember my choice (change it in the settings)"
                    ),
                );
                if ui.button(tr!("Annulla", "Cancel")).clicked() {
                    cancel = true;
                }
            });
        if cancel {
            self.ex.multi = None;
            return;
        }
        if let Some(choice) = pick {
            if let Some(m) = self.ex.multi.take() {
                if m.remember {
                    self.cfg.multi_choice = choice.to_string();
                }
                let saved = std::mem::replace(&mut self.dl, m.dl);
                self.run_files(m.lines, m.queue, m.own, choice);
                self.dl = saved;
            }
        }
    }

    // ------------------------------------------------------------ cronologia

    /// Salva l'elenco dei video, perché resti alla prossima apertura.
    pub(super) fn save_history(&self) {
        use super::home::Class;
        // ciò che non è finito si ritrova in pausa alla prossima apertura
        let mut items: Vec<extras::HistJob> = self
            .jobs
            .iter()
            .map(|j| {
                let c = super::job_class(j.state);
                extras::HistJob {
                    label: j.label.clone(),
                    ok: c == Class::Done,
                    detail: j.detail.clone(),
                    paused: !matches!(c, Class::Done | Class::Failed),
                    job: j.job.clone(),
                    files: j.files.clone(),
                    temp: j.temp.clone(),
                }
            })
            .collect();
        for (inputs, cfg) in &self.media_queue {
            for i in inputs {
                let job = match i {
                    Input::Link(l) => Job::link(0, l.clone()),
                    Input::Again(j) => (**j).clone(),
                };
                items.push(extras::HistJob {
                    label: job.label.clone(),
                    ok: false,
                    detail: String::new(),
                    paused: true,
                    temp: temp_dir(&cfg.out_dir, &job.target),
                    job: Some(job),
                    files: Vec::new(),
                });
            }
        }
        extras::save_history(&items);
    }

    // ------------------------------------------------------------ velocità a orari

    /// Limite in vigore adesso (KB/s, 0 = nessuno).
    pub(super) fn effective_limit(&self) -> u32 {
        extras::effective_limit(
            self.cfg.speed_sched,
            self.cfg.speed_limit_kbps,
            self.cfg.speed_night_kbps,
            extras::now_minutes(),
            self.cfg.night_from,
            self.cfg.night_to,
        )
    }

    /// Ricontrolla le nuove versioni ogni 6 ore (se i controlli sono attivi).
    fn update_tick(&mut self, ctx: &egui::Context) {
        if self.cfg.update_mode == "off" || self.update_checking {
            return;
        }
        let due = self
            .last_update_check
            .map(|t| t.elapsed().as_secs() >= 6 * 3600)
            .unwrap_or(false);
        if due && !matches!(self.update, super::UpdateUi::Working(_)) {
            self.update_manual = false;
            self.start_update_check(ctx);
        }
        ctx.request_repaint_after(Duration::from_secs(600));
    }

    fn speed_tick(&mut self) {
        self.dm.set_parallel(self.cfg.dm_parallel);
        self.hub.set_ask_files(self.cfg.torrent_choose_files);
        let eff = self.effective_limit();
        if self.ex.applied_limit != Some(eff) {
            self.ex.applied_limit = Some(eff);
            self.dm.set_speed_limit_kbps(eff);
            self.hub.set_limits(eff, self.cfg.torrent_up_kbps);
        }
    }

    // ------------------------------------------------------------ riprova automatica

    fn retry_tick(&mut self) {
        if !self.cfg.retry_auto {
            self.ex.retries.clear();
            return;
        }
        let items = self.dm.snapshot().items;
        for it in items {
            match it.state {
                State::Done => {
                    self.ex.retries.remove(&it.id);
                }
                State::Failed => {
                    let e = self.ex.retries.entry(it.id).or_insert((0, None));
                    if e.0 >= 3 || !extras::is_retryable(&it.error) {
                        continue;
                    }
                    let since = *e.1.get_or_insert_with(Instant::now);
                    if since.elapsed().as_secs() >= extras::retry_delay_secs(e.0 + 1) {
                        e.0 += 1;
                        e.1 = None;
                        self.dm.resume(it.id);
                    }
                }
                _ => {}
            }
        }
    }

    // ------------------------------------------------------------ accessibilità

    fn access_tick(&mut self, ctx: &egui::Context) {
        let now = (self.cfg.high_contrast, self.cfg.reduce_motion);
        if self.ex.access_applied == Some(now) {
            return;
        }
        self.ex.access_applied = Some(now);
        super::apply_access(ctx, now.0, now.1);
    }

    // ------------------------------------------------------------ appunti

    fn clip_tick(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.focused);
        let gained = focused && !self.ex.was_focused;
        self.ex.was_focused = focused;
        if gained && self.cfg.watch_clipboard {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                if let Ok(t) = cb.get_text() {
                    let t = t.trim().to_string();
                    if extras::looks_like_link(&t)
                        && t != self.ex.last_clip
                        && !self.home.input.contains(&t)
                    {
                        self.ex.last_clip = t.clone();
                        self.ex.clip_offer = Some(t);
                    }
                }
            }
        }
        let Some(link) = self.ex.clip_offer.clone() else {
            return;
        };
        let mut take = false;
        let mut drop = false;
        egui::Window::new(tr!("Hai copiato un link", "You copied a link"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 16.0])
            .collapsible(false)
            .resizable(false)
            .fixed_size([460.0, 0.0])
            .show(ctx, |ui| {
                ui.add(egui::Label::new(&link).truncate());
                ui.horizontal(|ui| {
                    if ui.button(tr!("Aggiungi", "Add")).clicked() {
                        take = true;
                    }
                    if ui.button(tr!("Ignora", "Ignore")).clicked() {
                        drop = true;
                    }
                });
            });
        if take {
            self.offer_links(ctx, &link);
        }
        if take || drop {
            self.ex.clip_offer = None;
        }
    }

    // ------------------------------------------------------------ impronta SHA-256

    pub(super) fn open_verify(&mut self, path: std::path::PathBuf) {
        self.ex.verify = Some(VerifyUi {
            path,
            expected: String::new(),
            state: VerifyState::Idle,
        });
    }

    fn verify_window(&mut self, ctx: &egui::Context) {
        let Some(v) = self.ex.verify.as_mut() else {
            return;
        };
        if let VerifyState::Working(rx) = &v.state {
            match rx.try_recv() {
                Ok(r) => v.state = VerifyState::Done(r),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(200))
                }
                Err(_) => v.state = VerifyState::Done(Err(String::new())),
            }
        }
        let separate = self.cfg.separate_windows;
        let mut open = true;
        let mut start = false;
        tool_window(
            ctx,
            separate,
            "verify",
            tr!("Controlla il file (SHA-256)", "Check the file (SHA-256)"),
            [560.0, 380.0],
            &mut open,
            &mut |ui| {
                ui.add(egui::Label::new(v.path.to_string_lossy()).truncate());
                ui.label(tr!(
                    "Incolla l'impronta SHA-256 pubblicata dal sito da cui hai scaricato il file.",
                    "Paste the SHA-256 checksum published by the site you downloaded the file from."
                ));
                ui.add(
                    egui::TextEdit::singleline(&mut v.expected)
                        .hint_text("sha256…")
                        .desired_width(f32::INFINITY),
                );
                let ok = extras::normalize_hash(&v.expected).is_some();
                ui.add_enabled_ui(ok && !matches!(v.state, VerifyState::Working(_)), |ui| {
                    if ui.button(tr!("Controlla", "Check")).clicked() {
                        start = true;
                    }
                });
                if !ok && !v.expected.trim().is_empty() {
                    ui.colored_label(
                        super::WARN,
                        tr!(
                            "Non sembra un'impronta SHA-256 (servono 64 cifre esadecimali).",
                            "This does not look like a SHA-256 checksum (64 hex digits needed)."
                        ),
                    );
                }
                match &v.state {
                    VerifyState::Idle => {}
                    VerifyState::Working(_) => {
                        ui.label(tr!("Calcolo l'impronta…", "Computing the checksum…"));
                    }
                    VerifyState::Done(Ok(h)) => {
                        let want = extras::normalize_hash(&v.expected);
                        if want.as_deref() == Some(h.as_str()) {
                            ui.colored_label(
                                super::OK,
                                tr!(
                                    "Il file è identico a quello pubblicato.",
                                    "The file is identical to the published one."
                                ),
                            );
                        } else {
                            ui.colored_label(
                                super::ERR,
                                tr!(
                                    "Il file è DIVERSO: potrebbe essere corrotto o modificato. Scaricalo di nuovo.",
                                    "The file is DIFFERENT: it may be corrupted or altered. Download it again."
                                ),
                            );
                            ui.label(format!(
                                "{}: {h}",
                                tr!("Impronta del tuo file", "Your file's checksum")
                            ));
                        }
                    }
                    VerifyState::Done(Err(e)) => {
                        ui.colored_label(super::ERR, e.clone());
                    }
                }
            },
        );
        if start {
            let path = v.path.clone();
            let (tx, rx) = channel();
            let repaint = ctx.clone();
            std::thread::spawn(move || {
                let r = extras::sha256_file(&path).map_err(|e| e.to_string());
                let _ = tx.send(r);
                repaint.request_repaint();
            });
            v.state = VerifyState::Working(rx);
        }
        if !open {
            self.ex.verify = None;
        }
    }

    // ------------------------------------------------------------ anteprima

    pub(super) fn open_preview(&mut self, url: String) {
        self.ex.preview = Some(PreviewUi {
            sel: Vec::new(),
            url,
            state: PreviewState::Idle,
        });
    }

    fn preview_window(&mut self, ctx: &egui::Context) {
        let Some(p) = self.ex.preview.as_mut() else {
            return;
        };
        if let PreviewState::Loading(rx) = &p.state {
            match rx.try_recv() {
                Ok(Ok(v)) => {
                    p.sel = vec![true; v.items.len()];
                    p.state = PreviewState::Ready(v);
                }
                Ok(Err(e)) => p.state = PreviewState::Failed(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(200))
                }
                Err(_) => p.state = PreviewState::Failed(String::new()),
            }
        }
        let separate = self.cfg.separate_windows;
        let mut open = true;
        let mut go = false;
        let mut add = false;
        let mut add_sel = false;
        tool_window(
            ctx,
            separate,
            "preview",
            tr!("Anteprima", "Preview"),
            [580.0, 620.0],
            &mut open,
            &mut |ui| {
                ui.label(tr!(
                    "Vedi titolo, durata e qualità di un video o di una playlist prima di scaricarlo.",
                    "See the title, length and quality of a video or playlist before downloading it."
                ));
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut p.url)
                            .hint_text("https://…")
                            .desired_width(360.0),
                    );
                    go = ui.button(tr!("Mostra", "Show")).clicked()
                        || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    go &= !p.url.trim().is_empty();
                });
                match &p.state {
                    PreviewState::Idle => {}
                    PreviewState::Loading(_) => {
                        ui.label(tr!("Chiedo i dati…", "Fetching the details…"));
                    }
                    PreviewState::Failed(e) => {
                        ui.colored_label(
                            super::WARN,
                            if e.is_empty() {
                                tr!(
                                    "Non sono riuscito a leggere questo link.",
                                    "Could not read this link."
                                )
                                .to_string()
                            } else {
                                e.clone()
                            },
                        );
                    }
                    PreviewState::Ready(v) => {
                        ui.add_space(6.0);
                        ui.label(RichText::new(&v.title).strong().size(17.0));
                        if !v.channel.is_empty() {
                            ui.label(&v.channel);
                        }
                        if let Some(n) = v.entries {
                            ui.label(tr!(
                                format!("Playlist con {n} video (guardo i primi 50)"),
                                format!("Playlist with {n} videos (looking at the first 50)")
                            ));
                        }
                        if let Some(d) = v.duration_secs {
                            ui.label(format!("{} {}", tr!("Durata", "Length"), dm::fmt_hms(d)));
                        }
                        if let Some(h) = v.best_height {
                            ui.label(format!("{} {h}p", tr!("Qualità migliore", "Best quality")));
                        }
                        if let Some(s) = v.size_bytes {
                            ui.label(format!(
                                "{} {}",
                                tr!(
                                    "Dimensione stimata (al massimo)",
                                    "Estimated size (at most)"
                                ),
                                dm::fmt_size(s)
                            ));
                        }
                        if v.items.len() > 1 {
                            ui.horizontal(|ui| {
                                if ui.button(tr!("Tutti", "All")).clicked() {
                                    p.sel.iter_mut().for_each(|s| *s = true);
                                }
                                if ui.button(tr!("Nessuno", "None")).clicked() {
                                    p.sel.iter_mut().for_each(|s| *s = false);
                                }
                            });
                            egui::ScrollArea::vertical()
                                .max_height(220.0)
                                .show(ui, |ui| {
                                    for (i, (t, d)) in v.items.iter().enumerate() {
                                        let dur = d.map(dm::fmt_hms).unwrap_or_default();
                                        if let Some(s) = p.sel.get_mut(i) {
                                            ui.checkbox(s, format!("{}. {t}  {dur}", i + 1));
                                        }
                                    }
                                });
                            let n = p.sel.iter().filter(|s| **s).count();
                            ui.add_enabled_ui(n > 0, |ui| {
                                if ui
                                    .button(tr!(
                                        format!("Aggiungi i {n} video scelti"),
                                        format!("Add the {n} chosen videos")
                                    ))
                                    .clicked()
                                {
                                    add_sel = true;
                                }
                            });
                        }
                        ui.add_space(6.0);
                        if ui
                            .button(tr!(
                                "Aggiungi tutto ai link da scaricare",
                                "Add everything to the links to download"
                            ))
                            .clicked()
                        {
                            add = true;
                        }
                    }
                }
            },
        );
        if go {
            let url = p.url.trim().to_string();
            let url = if url.contains("://") {
                url
            } else {
                format!("https://{url}")
            };
            let cfg = self.dl.clone();
            let (tx, rx) = channel();
            let repaint = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(extras::run_preview(&url, &cfg));
                repaint.request_repaint();
            });
            p.state = PreviewState::Loading(rx);
        }
        let url = p.url.trim().to_string();
        let chosen: Vec<String> = p
            .sel
            .iter()
            .enumerate()
            .filter(|(_, s)| **s)
            .map(|(i, _)| (i + 1).to_string())
            .collect();
        if !open {
            self.ex.preview = None;
        }
        if add_sel {
            self.dl.playlist_items = chosen.join(",");
            self.dl.playlist = true;
            add = true;
        }
        if add {
            self.ex.preview = None;
            self.offer_links(ctx, &url);
        }
    }

    // ------------------------------------------------------------ impostazioni

    fn export_settings(&mut self) {
        let Some(p) = rfd::FileDialog::new()
            .set_file_name("dropall-impostazioni.json")
            .save_file()
        else {
            return;
        };
        match serde_json::to_string_pretty(&self.cfg) {
            Ok(t) => {
                let _ = std::fs::write(p, t);
                self.sr_say(tr!("Impostazioni esportate", "Settings exported"));
            }
            Err(e) => self.sr_say(&e.to_string()),
        }
    }

    fn import_settings(&mut self) {
        let Some(p) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        let parsed = std::fs::read_to_string(&p)
            .map_err(|e| e.to_string())
            .and_then(|t| {
                serde_json::from_str::<crate::config::Config>(&t).map_err(|e| e.to_string())
            });
        match parsed {
            Ok(mut c) => {
                // ciò che riguarda questo computer o l'accettazione delle avvertenze non si importa
                c.terms_accepted = self.cfg.terms_accepted;
                c.last_seen_version = self.cfg.last_seen_version.clone();
                self.cfg = c;
                self.ex.applied_limit = None;
                self.ex.access_applied = None;
                self.sr_say(tr!("Impostazioni importate", "Settings imported"));
            }
            Err(e) => self.sr_say(&format!("{}: {e}", tr!("File non valido", "Invalid file"))),
        }
    }

    /// Scheda delle impostazioni: nomi dei file, riprova, orari di velocità, appunti.
    pub(super) fn downloads_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.label(RichText::new(tr!("Comodità", "Conveniences")).strong());
            super::labeled(
                ui,
                tr!(
                    "Nome dei file di video e musica",
                    "Name of video and music files"
                ),
                |ui, id| {
                    egui::ComboBox::from_id_salt(id)
                        .selected_text(extras::name_style_label(&self.cfg.name_style))
                        .show_ui(ui, |ui| {
                            for s in extras::NAME_STYLES {
                                if ui
                                    .selectable_label(
                                        self.cfg.name_style == s,
                                        extras::name_style_label(s),
                                    )
                                    .clicked()
                                {
                                    self.cfg.name_style = s.to_string();
                                }
                            }
                        })
                        .response
                },
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(tr!("File scaricati insieme", "Files downloaded together"));
                ui.add(egui::DragValue::new(&mut self.cfg.dm_parallel).range(1..=dm::MAX_PARALLEL))
                    .widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::SpinButton,
                            true,
                            tr!("File scaricati insieme", "Files downloaded together"),
                        )
                    });
            });
            super::labeled(
                ui,
                tr!("Quando aggiungi più file", "When you add several files"),
                |ui, id| {
                    egui::ComboBox::from_id_salt(id)
                        .selected_text(multi_label(&self.cfg.multi_choice))
                        .show_ui(ui, |ui| {
                            for s in ["ask", "all", "first", "limit"] {
                                if ui
                                    .selectable_label(self.cfg.multi_choice == s, multi_label(s))
                                    .clicked()
                                {
                                    self.cfg.multi_choice = s.to_string();
                                }
                            }
                        })
                        .response
                },
            );
            self.media_options_ui(ui);
            ui.checkbox(
                &mut self.cfg.separate_windows,
                tr!(
                    "Apri gli strumenti in finestre separate",
                    "Open tools in separate windows"
                ),
            );
            ui.checkbox(
                &mut self.cfg.speed_widget,
                tr!(
                    "Mostra la velocità in una finestrella sempre in primo piano",
                    "Show speed in a small always-on-top window"
                ),
            );
            ui.checkbox(
                &mut self.cfg.torrent_choose_files,
                tr!(
                    "Nei torrent, chiedimi quali file scaricare",
                    "For torrents, ask me which files to download"
                ),
            );
            ui.checkbox(
                &mut self.cfg.retry_auto,
                tr!(
                    "Riprova da solo i download interrotti per la rete",
                    "Retry downloads interrupted by the network automatically"
                ),
            );
            ui.checkbox(
                &mut self.cfg.watch_clipboard,
                tr!(
                    "Avvisami se negli appunti c'è un link (quando torno su Dropall)",
                    "Tell me if the clipboard has a link (when I come back to Dropall)"
                ),
            );
            ui.separator();
            ui.checkbox(
                &mut self.cfg.speed_sched,
                tr!(
                    "Usa un limite di velocità diverso in una fascia oraria",
                    "Use a different speed limit during a time of day"
                ),
            );
            if self.cfg.speed_sched {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr!("Dalle", "From"));
                    super::dm_tab::time_edit(ui, "night_from", &mut self.cfg.night_from);
                    ui.label(tr!("alle", "to"));
                    super::dm_tab::time_edit(ui, "night_to", &mut self.cfg.night_to);
                    ui.label(tr!("limite (KB/s, 0 = nessuno)", "limit (KB/s, 0 = none)"));
                    ui.add(
                        egui::DragValue::new(&mut self.cfg.speed_night_kbps)
                            .range(0..=1_000_000)
                            .speed(10.0),
                    )
                    .widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::SpinButton,
                            true,
                            tr!(
                                "Limite nella fascia oraria, KB/s",
                                "Limit in the time window, KB/s"
                            ),
                        )
                    });
                });
                ui.label(
                    RichText::new(tr!(
                        "Fuori dalla fascia vale il limite generale qui sopra.",
                        "Outside the window the general limit above applies."
                    ))
                    .small()
                    .color(weak),
                );
            }
        });
    }

    /// Scheda delle impostazioni: aspetto e accessibilità.
    pub(super) fn access_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            ui.label(
                RichText::new(tr!("Aspetto e accessibilità", "Look and accessibility")).strong(),
            );
            ui.checkbox(
                &mut self.cfg.high_contrast,
                tr!("Alto contrasto", "High contrast"),
            );
            ui.checkbox(
                &mut self.cfg.reduce_motion,
                tr!("Riduci le animazioni", "Reduce animations"),
            );
            super::titlebar::settings(ui, &mut self.cfg);
        });
    }

    /// La coda dove mettere i file: quella scelta in Code, o una dedicata a «Stasera» / «Dopo gli altri».
    pub(super) fn queue_for(&mut self, when: super::home::When) -> u64 {
        let Some(name) = when.queue_name() else {
            let queues = self.dm.snapshot().queues;
            if !queues.iter().any(|q| q.id == self.dm_ui.queue) {
                self.dm_ui.queue = queues.first().map(|q| q.id).unwrap_or(1);
            }
            return self.dm_ui.queue;
        };
        let found = self
            .dm
            .snapshot()
            .queues
            .iter()
            .find(|q| q.name == name)
            .map(|q| q.id);
        if let Some(id) = found {
            return id;
        }
        let id = self.dm.add_queue(name);
        if when == super::home::When::Tonight {
            self.dm.set_schedule(
                id,
                dm::Schedule {
                    enabled: true,
                    start_min: 22 * 60,
                    stop_enabled: false,
                    ..dm::Schedule::default()
                },
            );
        }
        id
    }

    /// «Dopo gli altri»: quando non c'è altro in corso, parte quella coda.
    fn after_others_tick(&mut self) {
        let Some(name) = super::home::When::AfterOthers.queue_name() else {
            return;
        };
        let snap = self.dm.snapshot();
        let Some(q) = snap.queues.iter().find(|q| q.name == name) else {
            return;
        };
        if q.running
            || !snap
                .items
                .iter()
                .any(|i| i.queue == q.id && i.state == State::Queued)
        {
            return;
        }
        let others_busy = self.running
            || !self.media_queue.is_empty()
            || self.hub.any_active()
            || snap
                .items
                .iter()
                .any(|i| i.queue != q.id && i.state == State::Downloading);
        if !others_busy {
            self.dm.start_queue(q.id);
        }
    }

    /// Divide i file per tipo se l'utente l'ha chiesto, e li aggiunge al gestore.
    /// Restituisce quanti ne ha accettati.
    pub(super) fn add_file_downloads(&mut self, lines: &[String], queue: u64, own: u32) -> usize {
        let base = self.dl.dm_dir.clone();
        let conns = self.dl.dm_connections;
        let by_site = self.dl.folder_by == "site";
        if !self.dl.auto_categories && !by_site {
            return self
                .dm
                .add_limited(&lines.join("\n"), &base, queue, conns, own);
        }
        let mut groups: Vec<(std::path::PathBuf, Vec<String>)> = Vec::new();
        for l in lines {
            let mut dir = match self
                .dl
                .auto_categories
                .then(|| extras::category_of(&dm::name_from_url(l)).folder())
                .flatten()
            {
                Some(f) => base.join(f),
                None => base.clone(),
            };
            if by_site {
                let h = extras::host_of(l);
                if !h.is_empty() {
                    dir = dir.join(h);
                }
            }
            match groups.iter_mut().find(|(d, _)| *d == dir) {
                Some((_, v)) => v.push(l.clone()),
                None => groups.push((dir, vec![l.clone()])),
            }
        }
        groups
            .iter()
            .map(|(d, v)| self.dm.add_limited(&v.join("\n"), d, queue, conns, own))
            .sum()
    }

    /// Finestre aperte: barra dei comandi, scorciatoie, file di una pagina, conto alla rovescia.
    pub(super) fn extra_windows(&mut self, ctx: &egui::Context) {
        self.palette_window(ctx);
        self.shortcuts_window(ctx);
        self.site_window(ctx);
        self.clear_window(ctx);
        self.verify_window(ctx);
        self.multi_window(ctx);
        self.notice_window(ctx);
        self.subscriptions_tick(ctx);
        self.torrent_files_tick();
        self.torrent_files_window(ctx);
        self.preview_window(ctx);
        self.clip_tick(ctx);
        self.speed_tick();
        self.speed_widget(ctx);
        self.update_tick(ctx);
        self.retry_tick();
        self.access_tick(ctx);
        self.after_all_tick(ctx);
        self.after_others_tick();
    }

    /// Toglie dall'elenco tutto ciò che è finito o non è riuscito. I file restano dove sono.
    fn clear_history(&mut self) {
        use super::home::Class;
        for it in self.dm.snapshot().items {
            if matches!(it.state, State::Done | State::Failed) {
                self.dm.remove(it.id, false);
            }
        }
        self.jobs.retain(|j| {
            super::job_class(j.state) != Class::Done && super::job_class(j.state) != Class::Failed
        });
        for t in self.hub.snapshot() {
            if matches!(super::home::tor_class(&t), Class::Done | Class::Failed) {
                self.hub.remove(&t.hash, false);
            }
        }
        self.sr_say(tr!("Cronologia cancellata", "History cleared"));
    }

    fn history_count(&self) -> usize {
        use super::home::Class;
        let dm = self
            .dm
            .snapshot()
            .items
            .iter()
            .filter(|i| matches!(i.state, State::Done | State::Failed))
            .count();
        let jobs = self
            .jobs
            .iter()
            .filter(|j| matches!(super::job_class(j.state), Class::Done | Class::Failed))
            .count();
        let tors = self
            .hub
            .snapshot()
            .iter()
            .filter(|t| matches!(super::home::tor_class(t), Class::Done | Class::Failed))
            .count();
        dm + jobs + tors
    }

    fn clear_window(&mut self, ctx: &egui::Context) {
        if !self.ex.confirm_clear {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.ex.confirm_clear = false;
            return;
        }
        let n = self.history_count();
        let mut done = false;
        egui::Window::new(tr!("Cancellare la cronologia?", "Clear the history?"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .fixed_size([440.0, 0.0])
            .show(ctx, |ui| {
                ui.label(if n == 0 {
                    tr!(
                        "Non c'è niente da cancellare.",
                        "There is nothing to clear."
                    )
                    .to_string()
                } else {
                    tr!(
                        format!("Toglie dall'elenco tutti i {n} download finiti o non riusciti. I file scaricati restano nella loro cartella; i download in corso non vengono toccati. I torrent completati smettono di condividere."),
                        format!("Removes all {n} finished or failed downloads from the list. Downloaded files stay in their folder; downloads in progress are not touched. Completed torrents stop seeding.")
                    )
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if n > 0
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new(tr!("Cancella cronologia", "Clear history"))
                                        .strong()
                                        .color(super::ON_ACCENT),
                                )
                                .fill(super::ACCENT),
                            )
                            .clicked()
                    {
                        self.clear_history();
                        done = true;
                    }
                    if ui.button(tr!("Annulla", "Cancel")).clicked() {
                        done = true;
                    }
                });
            });
        if done {
            self.ex.confirm_clear = false;
        }
    }

    fn palette_window(&mut self, ctx: &egui::Context) {
        if !self.ex.palette {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.ex.palette = false;
            return;
        }
        let labels: Vec<String> = COMMANDS.iter().map(|c| cmd_label(*c).to_string()).collect();
        let found = extras::filter_indices(&labels, &self.ex.palette_query);
        let (up, down) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
            )
        });
        if down && !found.is_empty() {
            self.ex.palette_sel = (self.ex.palette_sel + 1).min(found.len() - 1);
        }
        if up {
            self.ex.palette_sel = self.ex.palette_sel.saturating_sub(1);
        }
        let mut run = None;
        egui::Window::new(tr!("Barra dei comandi", "Command bar"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 70.0])
            .collapsible(false)
            .resizable(false)
            .fixed_size([540.0, 0.0])
            .show(ctx, |ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.ex.palette_query)
                        .hint_text(tr!("Scrivi cosa vuoi fare…", "Type what you want to do…"))
                        .desired_width(f32::INFINITY),
                );
                if self.ex.palette_fresh {
                    r.request_focus();
                    self.ex.palette_fresh = false;
                }
                if r.changed() {
                    self.ex.palette_sel = 0;
                }
                let sel = self.ex.palette_sel.min(found.len().saturating_sub(1));
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    run = found.get(sel).map(|i| COMMANDS[*i]);
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .max_height(340.0)
                    .show(ui, |ui| {
                        for (pos, i) in found.iter().enumerate() {
                            let c = COMMANDS[*i];
                            let r = ui.add_sized(
                                [ui.available_width(), 30.0],
                                egui::Button::selectable(pos == sel, cmd_label(c))
                                    .frame_when_inactive(false),
                            );
                            if r.clicked() {
                                run = Some(c);
                            }
                        }
                        if found.is_empty() {
                            ui.label(tr!("Nessun comando corrisponde.", "No command matches."));
                        }
                    });
                ui.label(
                    RichText::new(tr!(
                        "Frecce per scegliere, Invio per eseguire, Esc per chiudere.",
                        "Arrows to choose, Enter to run, Esc to close."
                    ))
                    .small()
                    .color(ui.visuals().weak_text_color()),
                );
            });
        if let Some(c) = run {
            self.ex.palette = false;
            self.run_cmd(ctx, c);
        }
    }

    fn shortcuts_window(&mut self, ctx: &egui::Context) {
        if !self.ex.shortcuts {
            return;
        }
        let rows: [(&str, &str); 15] = [
            (
                "Ctrl+N, Ctrl+V",
                tr!(
                    "Aggiungi un download, incolla un link",
                    "Add a download, paste a link"
                ),
            ),
            (
                tr!("Ctrl+Invio", "Ctrl+Enter"),
                tr!(
                    "Scarica (in «Aggiungi download»)",
                    "Download (in “Add download”)"
                ),
            ),
            (
                tr!("Spazio", "Space"),
                tr!(
                    "Pausa o ripresa dei download scelti",
                    "Pause or resume the chosen downloads"
                ),
            ),
            (
                tr!("Invio", "Enter"),
                tr!("Apri il file scelto", "Open the chosen file"),
            ),
            (
                tr!("Canc", "Del"),
                tr!("Elimina i download scelti", "Remove the chosen downloads"),
            ),
            (
                tr!(
                    "Ctrl+A, Ctrl+clic, Maiusc+clic",
                    "Ctrl+A, Ctrl+click, Shift+click"
                ),
                tr!("Scegli più download", "Choose several downloads"),
            ),
            (
                "Ctrl+1, 2, 3",
                tr!(
                    "Download, Code e orari, Impostazioni",
                    "Downloads, Queues & schedule, Settings"
                ),
            ),
            ("Ctrl+K", tr!("Barra dei comandi", "Command bar")),
            ("Ctrl+F", tr!("Cerca nell'elenco", "Search the list")),
            (
                tr!(
                    "Frecce, Pag su/giù, Inizio, Fine",
                    "Arrows, Page Up/Down, Home, End"
                ),
                tr!(
                    "Scegli un download nell'elenco",
                    "Choose a download in the list"
                ),
            ),
            ("F1", tr!("Questa finestra", "This window")),
            (
                "Ctrl + / Ctrl −",
                tr!(
                    "Ingrandisci o riduci il testo",
                    "Make the text larger or smaller"
                ),
            ),
            (
                "Tab / Maiusc+Tab",
                tr!("Passa da un comando all'altro", "Move between controls"),
            ),
            (
                tr!("Frecce nei menu", "Arrows in menus"),
                tr!(
                    "Muoviti nei menu e nella barra dei comandi",
                    "Move in menus and the command bar"
                ),
            ),
            (
                "Esc",
                tr!("Chiudi la finestra aperta", "Close the open window"),
            ),
        ];
        let mut open = true;
        egui::Window::new(tr!("Scorciatoie da tastiera", "Keyboard shortcuts"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("shortcuts")
                    .num_columns(2)
                    .spacing([24.0, 6.0])
                    .show(ui, |ui| {
                        for (k, d) in rows {
                            ui.label(RichText::new(k).strong());
                            ui.label(d);
                            ui.end_row();
                        }
                    });
            });
        if !open || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.ex.shortcuts = false;
        }
    }

    fn site_window(&mut self, ctx: &egui::Context) {
        let Some(site) = self.ex.site.as_mut() else {
            return;
        };
        // risposta della ricerca
        if let SiteState::Loading(rx) = &site.state {
            match rx.try_recv() {
                Ok(Ok(v)) => {
                    site.state = SiteState::Ready(v.into_iter().map(|f| (f, true)).collect())
                }
                Ok(Err(e)) => site.state = SiteState::Failed(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(200))
                }
                Err(_) => site.state = SiteState::Failed(String::new()),
            }
        }
        let separate = self.cfg.separate_windows;
        let mut open = true;
        let mut add: Option<Vec<String>> = None;
        let mut search = false;
        tool_window(
            ctx,
            separate,
            "site",
            tr!("File di una pagina web", "Files on a web page"),
            [620.0, 560.0],
            &mut open,
            &mut |ui| {
                ui.label(tr!(
                    "Incolla l'indirizzo di una pagina: Dropall cerca i file che contiene (documenti, musica, video, archivi, programmi, immagini).",
                    "Paste the address of a page: Dropall looks for the files it links to (documents, music, video, archives, programs, images)."
                ));
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut site.url)
                            .hint_text("https://…")
                            .desired_width(380.0),
                    );
                    let go = ui.button(tr!("Cerca i file", "Find files")).clicked()
                        || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    search = go && !site.url.trim().is_empty();
                });
                match &mut site.state {
                    SiteState::Idle => {}
                    SiteState::Loading(_) => {
                        ui.label(tr!("Cerco…", "Searching…"));
                    }
                    SiteState::Failed(e) => {
                        ui.colored_label(
                            super::WARN,
                            if e.is_empty() {
                                tr!(
                                    "Non sono riuscito a leggere la pagina.",
                                    "Could not read the page."
                                )
                                .to_string()
                            } else {
                                e.clone()
                            },
                        );
                    }
                    SiteState::Ready(list) => {
                        if list.is_empty() {
                            ui.label(tr!(
                                "Nessun file trovato in questa pagina.",
                                "No files found on this page."
                            ));
                        } else {
                            ui.horizontal(|ui| {
                                if ui
                                    .small_button(tr!("Seleziona tutti", "Select all"))
                                    .clicked()
                                {
                                    list.iter_mut().for_each(|(_, b)| *b = true);
                                }
                                if ui.small_button(tr!("Nessuno", "None")).clicked() {
                                    list.iter_mut().for_each(|(_, b)| *b = false);
                                }
                            });
                            egui::ScrollArea::vertical()
                                .max_height(280.0)
                                .show(ui, |ui| {
                                    for (f, on) in list.iter_mut() {
                                        ui.checkbox(on, &f.name);
                                    }
                                });
                            let n = list.iter().filter(|(_, b)| *b).count();
                            ui.add_enabled_ui(n > 0, |ui| {
                                if ui
                                    .button(match n {
                                        1 => tr!("Aggiungi 1 file", "Add 1 file").to_string(),
                                        n => tr!(
                                            format!("Aggiungi {n} file"),
                                            format!("Add {n} files")
                                        ),
                                    })
                                    .clicked()
                                {
                                    add = Some(
                                        list.iter()
                                            .filter(|(_, b)| *b)
                                            .map(|(f, _)| f.url.clone())
                                            .collect(),
                                    );
                                }
                            });
                        }
                    }
                }
            },
        );
        if search {
            let url = site.url.trim().to_string();
            let url = if url.contains("://") {
                url
            } else {
                format!("https://{url}")
            };
            let (tx, rx) = channel();
            let repaint = ctx.clone();
            std::thread::spawn(move || {
                let r = crate::net::get_text(&url)
                    .map(|html| extras::extract_links(&html, &url))
                    .map_err(|e| e.to_string());
                let _ = tx.send(r);
                repaint.request_repaint();
            });
            site.state = SiteState::Loading(rx);
        }
        if !open {
            self.ex.site = None;
        }
        if let Some(urls) = add {
            let queues = self.dm.snapshot().queues;
            if !queues.iter().any(|q| q.id == self.dm_ui.queue) {
                self.dm_ui.queue = queues.first().map(|q| q.id).unwrap_or(1);
            }
            let q = self.dm_ui.queue;
            if self.queue_files(urls, q, 0, true) > 0 {
                self.ex.site = None;
                self.go_to(ctx, Page::Download);
            }
        }
    }

    /// Quando tutto è finito esegue l'azione scelta, dopo un conto alla rovescia annullabile.
    fn after_all_tick(&mut self, ctx: &egui::Context) {
        if self.ex.after_all == AfterAll::Nothing {
            return;
        }
        let busy = self.running
            || !self.media_queue.is_empty()
            || self.dm.any_active()
            || self.hub.any_active();
        if busy {
            self.ex.armed = true;
            self.ex.countdown = None;
            return;
        }
        if self.ex.countdown.is_none() && self.ex.armed {
            self.ex.countdown = Some(Instant::now());
            self.ex.armed = false;
        }
        let Some(t0) = self.ex.countdown else {
            return;
        };
        let left = GRACE_SECS.saturating_sub(t0.elapsed().as_secs());
        let action = self.ex.after_all;
        let mut cancel = false;
        egui::Window::new(tr!("Download finiti", "Downloads finished"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!(
                    "{}: {} ({} s)",
                    tr!("Tra poco", "Soon"),
                    action.label().to_lowercase(),
                    left
                ));
                if ui.button(tr!("Annulla", "Cancel")).clicked() {
                    cancel = true;
                }
            });
        if cancel {
            self.set_after_all(AfterAll::Nothing);
            return;
        }
        if left == 0 {
            self.set_after_all(AfterAll::Nothing);
            match action {
                AfterAll::Quit => {
                    self.quit_requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                a => {
                    if let Some((prog, args)) = extras::power_command(a, std::env::consts::OS) {
                        let _ = crate::tools::command(prog).args(args).spawn();
                    }
                }
            }
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    /// Scheda delle impostazioni con rete, categorie, avvio e azione a fine download.
    pub(super) fn network_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.label(RichText::new(tr!("Rete e sistema", "Network and system")).strong());
            ui.horizontal(|ui| {
                let modes = [
                    ("system", tr!("Quello del sistema", "System proxy")),
                    ("none", tr!("Nessuno", "None")),
                    ("custom", tr!("Personalizzato", "Custom")),
                ];
                let cur = modes
                    .iter()
                    .find(|(v, _)| *v == self.cfg.proxy_mode)
                    .map(|(_, l)| *l)
                    .unwrap_or(modes[0].1);
                super::labeled(ui, tr!("Proxy", "Proxy"), |ui, id| {
                    egui::ComboBox::from_id_salt(id)
                        .selected_text(cur)
                        .show_ui(ui, |ui| {
                            for (v, l) in modes {
                                ui.selectable_value(&mut self.cfg.proxy_mode, v.to_string(), l);
                            }
                        })
                        .response
                });
                if self.cfg.proxy_mode == "custom" {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.cfg.proxy_url)
                            .hint_text("http://host:8080  /  socks5://host:1080")
                            .desired_width(280.0),
                    );
                }
            });
            ui.checkbox(
                &mut self.cfg.auto_categories,
                tr!(
                    "Smista i file scaricati in sottocartelle per tipo (Video, Musica, Documenti…)",
                    "Sort downloaded files into folders by type (Video, Music, Documents…)"
                ),
            );
            let before = self.cfg.autostart;
            ui.checkbox(
                &mut self.cfg.autostart,
                tr!(
                    "Avvia Dropall con il computer",
                    "Start Dropall with the computer"
                ),
            );
            if before != self.cfg.autostart {
                if let Err(e) = extras::set_autostart(self.cfg.autostart) {
                    self.cfg.autostart = before;
                    self.sr_say(&format!("{e}"));
                }
            }
            ui.horizontal(|ui| {
                super::labeled(
                    ui,
                    tr!(
                        "Quando finiscono tutti i download",
                        "When all downloads finish"
                    ),
                    |ui, id| {
                        egui::ComboBox::from_id_salt(id)
                            .selected_text(self.ex.after_all.label())
                            .show_ui(ui, |ui| {
                                for a in AfterAll::ALL {
                                    if ui
                                        .selectable_label(self.ex.after_all == a, a.label())
                                        .clicked()
                                    {
                                        self.set_after_all(a);
                                    }
                                }
                            })
                            .response
                    },
                );
            });
            ui.label(
                RichText::new(tr!(
                    "Vale solo per questa volta: prima di agire ti avviso e puoi annullare.",
                    "Only for this time: I warn you first and you can cancel."
                ))
                .small()
                .color(weak),
            );
            if let Some(h) = crate::tools::custom_home() {
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        tr!(
                            "Modalità portatile: i dati sono in",
                            "Portable mode: data is in"
                        ),
                        h.display()
                    ))
                    .small()
                    .color(weak),
                );
            }
            ui.horizontal_wrapped(|ui| {
                let ctx = ui.ctx().clone();
                for c in [Cmd::ExportSettings, Cmd::ImportSettings] {
                    if ui.button(cmd_label(c)).clicked() {
                        self.run_cmd(&ctx, c);
                    }
                }
            });
        });
    }
}

fn multi_label(s: &str) -> &'static str {
    match s {
        "all" => tr!("Avvia tutti subito", "Start all at once"),
        "first" => tr!(
            "Avvia solo il primo, gli altri in coda",
            "Start only the first, queue the rest"
        ),
        "limit" => tr!(
            "Avvia secondo «File insieme»",
            "Start as many as “Files together”"
        ),
        _ => tr!("Chiedimelo ogni volta", "Ask me every time"),
    }
}

fn folder_by_label(s: &str) -> &'static str {
    match s {
        "channel" => tr!("Una cartella per canale", "One folder per channel"),
        "site" => tr!("Una cartella per sito", "One folder per site"),
        _ => tr!("Nessuna", "None"),
    }
}

/// Finestra di uno strumento: una finestra di sistema a parte (come in FDM) oppure,
/// se disattivata o non supportata, una finestra dentro quella principale.
fn tool_window(
    ctx: &egui::Context,
    separate: bool,
    id: &str,
    title: &str,
    size: [f32; 2],
    open: &mut bool,
    body: &mut dyn FnMut(&mut egui::Ui),
) {
    if !separate {
        egui::Window::new(title)
            .open(open)
            .collapsible(false)
            .default_width(size[0].min(560.0))
            .show(ctx, |ui| body(ui));
        return;
    }
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(size)
        .with_min_inner_size([360.0, 240.0]);
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(id), builder, |ui, class| {
        if class == egui::ViewportClass::EmbeddedWindow {
            egui::ScrollArea::vertical().show(ui, |ui| body(ui));
        } else {
            egui::Frame::central_panel(ui.style()).show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| body(ui));
            });
        }
        if ui.ctx().input(|i| i.viewport().close_requested()) {
            *open = false;
        }
    });
}
