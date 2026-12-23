// SPDX-License-Identifier: GPL-3.0-or-later
//! Interfaccia grafica (egui).
use crate::config::{Config, Mode};
use crate::dm;
use crate::downloader::{self, Emit, Event, Toolset};
use crate::extras;
use crate::selfupdate::{self, Release};
use crate::tools;
use crate::tr;
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

mod dm_tab;
mod extras_ui;
mod home;
mod legal;
mod shell;
mod table;
mod titlebar;
mod torrent_tab;
mod whatsnew;

// Tema scuro con accento arancione.
const ACCENT: Color32 = Color32::from_rgb(249, 115, 22);
/// Arancione chiaro per i testi e i contorni su sfondo scuro (contrasto oltre 7:1).
const ACCENT_TEXT: Color32 = Color32::from_rgb(251, 146, 60);
/// Testo sopra uno sfondo arancione (il bianco avrebbe poco contrasto).
const ON_ACCENT: Color32 = Color32::from_rgb(26, 15, 5);
/// Sfondo e testo del testo selezionato: arancione scuro con testo quasi bianco
/// (contrasto circa 5:1; con l'arancione pieno il testo chiaro non si leggeva).
const SELECTION_BG: Color32 = Color32::from_rgb(170, 74, 12);
const SELECTION_TEXT: Color32 = Color32::from_rgb(255, 244, 230);
const OK: Color32 = Color32::from_rgb(64, 185, 120);
const ERR: Color32 = Color32::from_rgb(235, 87, 87);
const WARN: Color32 = Color32::from_rgb(240, 205, 70);
/// Sfondo delle schede (riquadri) sopra il fondo scuro.
const CARD_BG: Color32 = Color32::from_rgb(26, 26, 26);
/// sfondo della barra laterale e delle tabelle
const SIDE_BG: Color32 = Color32::from_rgb(18, 18, 18);
/// linee sottili tra righe e riquadri
const LINE: Color32 = Color32::from_rgb(46, 46, 46);
/// Pulsante principale non attivo: grigio scuro con testo leggibile (oltre 4,5:1).
const DISABLED_FILL: Color32 = Color32::from_rgb(38, 38, 38);
const DISABLED_TEXT: Color32 = Color32::from_rgb(158, 158, 158);

const VIDEO_FORMATS: [(&str, &str); 3] = [("mp4", "MP4"), ("mkv", "MKV"), ("webm", "WebM")];
const HEIGHTS: [(u32, &str); 7] = [
    (0, "Migliore disponibile"),
    (2160, "4K (2160p)"),
    (1440, "1440p"),
    (1080, "Full HD (1080p)"),
    (720, "HD (720p)"),
    (480, "480p"),
    (360, "360p"),
];
const AUDIO_FORMATS: [(&str, &str); 6] = [
    ("mp3", "MP3"),
    ("m4a", "M4A (AAC)"),
    ("opus", "Opus"),
    ("vorbis", "OGG Vorbis"),
    ("flac", "FLAC (senza perdita)"),
    ("wav", "WAV (senza perdita)"),
];
const BITRATES: [u32; 7] = [320, 256, 192, 160, 128, 96, 64];
const BROWSERS: [(&str, &str); 7] = [
    ("", "Nessuno"),
    ("chrome", "Chrome"),
    ("firefox", "Firefox"),
    ("edge", "Edge"),
    ("brave", "Brave"),
    ("opera", "Opera"),
    ("safari", "Safari"),
];

enum Msg {
    ToolsStatus(String),
    ToolsReady {
        ytdlp: String,
        ffmpeg: Option<PathBuf>,
        deno: Option<PathBuf>,
        mp3rgain: Option<(PathBuf, String)>,
        warnings: Vec<String>,
    },
    /// stato della lista di blocco; `busy` finché sta scaricando
    Blocklist {
        text: String,
        busy: bool,
    },
    ToolsFailed(String),
    UpdateCheck(Result<selfupdate::Check, String>),
    UpdateStatus(String),
    UpdateDone(Result<(), String>),
    Folder(PathBuf),
    DmFolder(PathBuf),
    TorFolder(PathBuf),
    /// cartella predefinita: 0 video e musica, 1 file, 2 torrent
    DefFolder(u8, PathBuf),
    TorFiles(Vec<PathBuf>),
    Dl(Event),
}

#[derive(Clone, Copy, PartialEq)]
enum JobState {
    Waiting,
    Running,
    Done,
    Failed,
}

/// In quale gruppo della schermata cade un video o una canzone.
fn job_class(s: JobState) -> home::Class {
    match s {
        JobState::Waiting => home::Class::Queued,
        JobState::Running => home::Class::Active,
        JobState::Done => home::Class::Done,
        JobState::Failed => home::Class::Failed,
    }
}

struct JobUi {
    id: usize,
    label: String,
    pct: f32,
    detail: String,
    state: JobState,
}

enum UpdateUi {
    None,
    Available(Release),
    Working(String),
    Ready(String),
    Failed(String),
}

#[derive(Default)]
struct ToolsUi {
    ytdlp: Option<String>,
    ffmpeg: Option<PathBuf>,
    deno: Option<PathBuf>,
    mp3rgain: Option<PathBuf>,
    mp3rgain_version: Option<String>,
    status: String,
    error: Option<String>,
    warnings: Vec<String>,
    busy: bool,
}

/// Ctrl+V di riserva: se il campo ha il focus e la scorciatoia è stata premuta ma
/// nessun testo è arrivato, chiede l'incolla alla finestra.
pub(crate) fn paste_fallback(ctx: &egui::Context, resp: &egui::Response) {
    if !resp.has_focus() {
        return;
    }
    let (pressed, got) = ctx.input(|i| {
        (
            i.modifiers.command && i.key_pressed(egui::Key::V),
            i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))),
        )
    });
    if pressed && !got {
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
    }
}

/// Menu del tasto destro per un campo di testo: Taglia, Copia, Incolla, Seleziona tutto, Svuota.
/// Funziona anche dove la scorciatoia da tastiera non arriva (alcune tastiere, touchpad).
pub(crate) fn edit_menu(resp: &egui::Response, text: &mut String) {
    let id = resp.id;
    resp.context_menu(|ui| {
        let ctx = ui.ctx().clone();
        let refocus = |ctx: &egui::Context| ctx.memory_mut(|m| m.request_focus(id));
        if ui.button(tr!("Taglia", "Cut")).clicked() {
            refocus(&ctx);
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestCut);
            ui.close();
        }
        if ui.button(tr!("Copia", "Copy")).clicked() {
            refocus(&ctx);
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestCopy);
            ui.close();
        }
        if ui.button(tr!("Incolla", "Paste")).clicked() {
            refocus(&ctx);
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            ui.close();
        }
        if ui.button(tr!("Seleziona tutto", "Select all")).clicked() {
            refocus(&ctx);
            if let Some(mut st) = egui::TextEdit::load_state(&ctx, id) {
                let end = text.chars().count();
                st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(end),
                )));
                st.store(&ctx, id);
            }
            ui.close();
        }
        ui.separator();
        if ui.button(tr!("Svuota", "Clear")).clicked() {
            text.clear();
            ui.close();
        }
    });
}

pub struct App {
    cfg: Config,
    /// opzioni del prossimo download: partono da `cfg` e valgono una volta sola
    dl: Config,
    /// impostazioni come testo, per accorgersi di una modifica e salvarla
    cfg_sig: String,
    home: home::HomeUi,
    dm: dm::Manager,
    dm_ui: dm_tab::DmUi,
    /// ultime impostazioni del download manager salvate su disco
    dm_saved: (PathBuf, u8, u32, PathBuf, bool, u32, bool, bool),
    hub: Arc<crate::torrent::Hub>,
    tor_ui: torrent_tab::TorUi,
    /// link magnet e file .torrent arrivati dalla riga di comando o da un'altra istanza
    incoming: Option<Receiver<Vec<String>>>,
    /// area di notifica attiva (icona creata)
    tray: Option<crate::tray::Tray>,
    quit_requested: bool,
    show_licenses: bool,
    show_legal: bool,
    /// finestra delle novità, e dalla versione da cui elencarle (vuoto = le ultime)
    show_news: bool,
    /// barra dei comandi, scorciatoie, ricerca, file di una pagina, azione a fine download
    ex: extras_ui::ExtraUi,
    news_since: String,
    /// la finestra è il promemoria periodico, non una consultazione volontaria
    legal_reminder: bool,
    blocklist_status: String,
    blocklist_busy: bool,
    /// ricorda gli stati dei download per sapere quando ne finisce uno
    watcher: crate::notify::Watcher,
    steps: crate::notify::Steps,
    /// testo letto dallo screen reader (regione live invisibile)
    sr_text: String,
    sr_flip: bool,
    /// casella di conferma nella finestra delle avvertenze legali
    terms_check: bool,
    /// link magnet/.torrent arrivati prima dell'accettazione delle avvertenze
    held_torrents: Vec<String>,
    tray_failed: bool,
    input: String,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    tools: ToolsUi,
    jobs: Vec<JobUi>,
    next_id: usize,
    running: bool,
    /// elenchi di video e musica in attesa che finisca quello in corso, con le opzioni di ciascuno
    media_queue: std::collections::VecDeque<(Vec<String>, Config)>,
    /// riga della coda da togliere (la lista si disegna con &self)
    unqueue: std::cell::Cell<Option<usize>>,
    cancel: Arc<AtomicBool>,
    log: Vec<String>,
    update: UpdateUi,
    /// ultimo esito del controllo aggiornamenti, sempre visibile in fondo alla finestra
    update_status: String,
    update_checking: bool,
    /// il controllo l'ha chiesto l'utente (mostra anche una versione saltata)
    update_manual: bool,
    /// «Più tardi»: l'avviso diventa un piccolo pulsante
    update_dismissed: bool,
    last_update_check: Option<std::time::Instant>,
    /// false dopo un riavvio per aggiornamento: niente nuovo aggiornamento automatico
    auto_install: bool,
    /// l'aggiornamento in corso è partito da solo (non da un clic): a fine lavoro si riavvia
    update_auto: bool,
    logo: egui::TextureHandle,
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial: Vec<String>,
        incoming: Option<Receiver<Vec<String>>>,
    ) -> Self {
        configure_style(&cc.egui_ctx);
        let logo = load_logo(&cc.egui_ctx);
        let (tx, rx) = channel();
        let mut cfg = Config::load();
        cfg.launch_count = cfg.launch_count.saturating_add(1);
        // dopo un aggiornamento si mostrano le novità; chi installa per la prima volta non le vede
        let news_since = cfg.last_seen_version.clone();
        let show_news = whatsnew::due(&news_since, selfupdate::CURRENT, cfg.terms_accepted);
        cfg.last_seen_version = selfupdate::CURRENT.to_string();
        cfg.save();
        let legal_due = legal::reminder_due(cfg.terms_accepted, cfg.launch_count);
        let dm = {
            let ctx = cc.egui_ctx.clone();
            let path = tools::config_dir().map(|d| d.join("downloads.json"));
            dm::Manager::new(path, move || ctx.request_repaint())
        };
        dm.set_speed_limit_kbps(cfg.speed_limit_kbps);
        let hub = {
            let ctx = cc.egui_ctx.clone();
            crate::torrent::Hub::new(tools::data_dir().join("torrents"), move || {
                ctx.request_repaint()
            })
        };
        hub.set_seed_after(cfg.torrent_seed);
        hub.set_limits(cfg.speed_limit_kbps, cfg.torrent_up_kbps);
        let mut app = Self {
            home: home::HomeUi::default(),
            dm,
            dm_ui: dm_tab::DmUi::new(cfg.speed_limit_kbps),
            dm_saved: (
                cfg.dm_dir.clone(),
                cfg.dm_connections,
                cfg.speed_limit_kbps,
                cfg.torrent_dir.clone(),
                cfg.torrent_seed,
                cfg.torrent_up_kbps,
                cfg.tray,
                cfg.notify_done,
            ),
            hub,
            tor_ui: torrent_tab::TorUi::default(),
            incoming,
            tray: None,
            quit_requested: false,
            show_licenses: false,
            show_legal: legal_due,
            show_news,
            ex: extras_ui::ExtraUi::default(),
            news_since,
            legal_reminder: legal_due,
            blocklist_status: String::new(),
            blocklist_busy: false,
            watcher: crate::notify::Watcher::default(),
            steps: crate::notify::Steps::default(),
            sr_text: String::new(),
            sr_flip: false,
            terms_check: false,
            held_torrents: Vec::new(),
            tray_failed: false,
            dl: cfg.clone(),
            cfg_sig: serde_json::to_string(&cfg).unwrap_or_default(),
            cfg,
            input: String::new(),
            tx,
            rx,
            tools: ToolsUi::default(),
            jobs: Vec::new(),
            next_id: 0,
            running: false,
            media_queue: std::collections::VecDeque::new(),
            unqueue: std::cell::Cell::new(None),
            cancel: Arc::new(AtomicBool::new(false)),
            log: Vec::new(),
            update: UpdateUi::None,
            update_status: String::new(),
            update_checking: false,
            update_manual: false,
            update_dismissed: false,
            last_update_check: None,
            auto_install: !std::env::args().any(|a| a == selfupdate::AFTER_UPDATE_ARG),
            update_auto: false,
            logo,
        };
        for h in extras::load_history() {
            app.jobs.push(JobUi {
                id: app.next_id,
                label: h.label,
                pct: if h.ok { 1.0 } else { 0.0 },
                detail: h.detail,
                state: if h.ok {
                    JobState::Done
                } else {
                    JobState::Failed
                },
            });
            app.next_id += 1;
        }
        cc.egui_ctx
            .set_zoom_factor(app.cfg.ui_scale.clamp(0.8, 2.0));
        if !initial.is_empty() {
            app.add_torrent_inputs(initial);
        }
        app.start_setup(&cc.egui_ctx);
        // la lista di blocco dei torrent si aggiorna a ogni avvio, come gli strumenti
        app.start_blocklist(&cc.egui_ctx);
        // il controllo degli aggiornamenti parte subito, senza aspettare yt-dlp e ffmpeg
        if app.cfg.update_mode != "off" {
            app.start_update_check(&cc.egui_ctx);
        }
        app
    }

    fn sender(&self, ctx: &egui::Context) -> impl Fn(Msg) + Send + Clone + 'static {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        move |m| {
            let _ = tx.send(m);
            ctx.request_repaint();
        }
    }

    /// Scarica/aggiorna yt-dlp, Deno e ffmpeg.
    fn start_setup(&mut self, ctx: &egui::Context) {
        self.tools.busy = true;
        self.tools.error = None;
        self.tools.status = tr!("Preparazione…", "Preparing…").into();
        let send = self.sender(ctx);
        thread::spawn(move || {
            let mut status = |s: String| send(Msg::ToolsStatus(s));
            let ytdlp = match tools::ensure_ytdlp(&mut status) {
                Ok(v) => v,
                Err(e) => {
                    send(Msg::ToolsFailed(format!("{e:#}")));
                    return;
                }
            };
            let mut warnings = Vec::new();
            let deno = tools::ensure_deno(&mut status)
                .map_err(|e| warnings.push(tr!(format!("Deno non disponibile ({e:#}): alcuni video YouTube potrebbero non funzionare."), format!("Deno is not available ({e:#}): some YouTube videos may not work."))))
                .ok();
            let ffmpeg = tools::ensure_ffmpeg(&mut status)
                .map_err(|e| warnings.push(tr!(format!("ffmpeg non disponibile ({e:#}): serve per la conversione audio e l'unione video/audio. Installalo e riavvia."), format!("ffmpeg is not available ({e:#}): it is needed for audio conversion and merging video/audio. Install it and restart."))))
                .ok();
            let mp3rgain = tools::ensure_mp3rgain(&mut status)
                .map(|v| (tools::mp3rgain_path(), v))
                .map_err(|e| warnings.push(tr!(format!("mp3rgain non disponibile ({e:#}): il volume dei brani non verrà normalizzato."), format!("mp3rgain is not available ({e:#}): track volume will not be levelled."))))
                .ok();
            send(Msg::ToolsReady {
                ytdlp,
                ffmpeg,
                deno,
                mp3rgain,
                warnings,
            });
        });
    }

    /// Carica la lista di blocco salvata (subito) e la aggiorna da Internet (in un thread a parte).
    pub(super) fn start_blocklist(&mut self, ctx: &egui::Context) {
        if !self.cfg.blocklist_enabled {
            self.hub.set_blocklist(None);
            self.blocklist_status =
                tr!("Lista di blocco disattivata.", "Block list is off.").into();
            return;
        }
        if self.blocklist_busy {
            return;
        }
        self.blocklist_busy = true;
        self.blocklist_status =
            tr!("Lista di blocco: preparazione…", "Block list: preparing…").into();
        let send = self.sender(ctx);
        let hub = self.hub.clone();
        let url = self.cfg.blocklist_url.clone();
        thread::spawn(move || {
            // prima la copia salvata, così il blocco vale da subito anche senza rete
            let mut cached = 0usize;
            if let Some(r) = crate::blocklist::load_cache() {
                cached = r.len();
                hub.set_blocklist(Some(Arc::new(r)));
                send(Msg::Blocklist {
                    text: tr!(
                        format!("Lista di blocco: {cached} intervalli (copia salvata). Controllo gli aggiornamenti…"),
                        format!("Block list: {cached} ranges (saved copy). Checking for updates…")
                    ),
                    busy: true,
                });
            }
            let mut st = |s: String| {
                send(Msg::Blocklist {
                    text: s,
                    busy: true,
                })
            };
            let text = match crate::blocklist::refresh(&url, &mut st) {
                Ok(r) => {
                    let n = r.len();
                    hub.set_blocklist(Some(Arc::new(r)));
                    tr!(
                        format!("Lista di blocco aggiornata: {n} intervalli."),
                        format!("Block list updated: {n} ranges.")
                    )
                }
                Err(e) if cached > 0 => tr!(
                    format!("Lista di blocco: aggiornamento non riuscito ({e:#}); uso la copia salvata ({cached} intervalli)."),
                    format!("Block list: update failed ({e:#}); using the saved copy ({cached} ranges).")
                ),
                Err(e) => tr!(
                    format!("Lista di blocco non attiva: {e:#}"),
                    format!("Block list is not active: {e:#}")
                ),
            };
            send(Msg::Blocklist { text, busy: false });
        });
    }

    /// Cerca una nuova versione di Dropall su GitHub (in un thread a parte).
    fn start_update_check(&mut self, ctx: &egui::Context) {
        self.last_update_check = Some(std::time::Instant::now());
        self.update_checking = true;
        self.update_status = tr!("Controllo aggiornamenti…", "Checking for updates…").into();
        let send = self.sender(ctx);
        thread::spawn(move || {
            let r = selfupdate::check().map_err(|e| selfupdate::describe_error(&e));
            send(Msg::UpdateCheck(r));
        });
    }

    fn start_update(&mut self, ctx: &egui::Context, rel: Release, auto: bool) {
        self.update_auto = auto;
        self.update = UpdateUi::Working(tr!("Avvio aggiornamento…", "Starting update…").into());
        let send = self.sender(ctx);
        thread::spawn(move || {
            let mut st = |s: String| send(Msg::UpdateStatus(s));
            let r = selfupdate::apply(&rel, &mut st).map_err(|e| format!("{e:#}"));
            send(Msg::UpdateDone(r));
        });
    }

    fn start_download(&mut self, ctx: &egui::Context) {
        let inputs: Vec<String> = self
            .input
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        if inputs.is_empty() {
            return;
        }
        if let Err(e) = std::fs::create_dir_all(&self.dl.out_dir) {
            self.log.push(tr!(
                format!("Impossibile creare la cartella: {e}"),
                format!("Could not create the folder: {e}")
            ));
            return;
        }
        let cfg = self.dl.clone();
        if self.running {
            // un altro elenco è in corso: questo parte appena finisce
            self.media_queue.push_back((inputs, cfg));
            return;
        }
        self.begin_batch(ctx, inputs, cfg);
    }

    /// Avvia un elenco di video e musica con le sue opzioni.
    fn begin_batch(&mut self, ctx: &egui::Context, inputs: Vec<String>, cfg: Config) {
        // i video già finiti restano nella cronologia
        self.jobs
            .retain(|j| matches!(j.state, JobState::Done | JobState::Failed));
        let mut cfg = cfg;
        cfg.speed_limit_kbps = self.effective_limit();
        self.running = true;
        self.cancel.store(false, Ordering::Relaxed);

        let toolset = Toolset {
            ytdlp: tools::ytdlp_path(),
            ffmpeg_dir: self.tools.ffmpeg.clone(),
            deno: self.tools.deno.clone(),
            mp3rgain: self.tools.mp3rgain.clone(),
        };
        let send = self.sender(ctx);
        let emit: Emit = Arc::new(move |e| send(Msg::Dl(e)));
        let (cancel, base) = (self.cancel.clone(), self.next_id);
        thread::spawn(move || downloader::run(inputs, cfg, toolset, base, emit, cancel));
    }

    fn pick_folder(&self, ctx: &egui::Context) {
        let send = self.sender(ctx);
        let start = self.dl.out_dir.clone();
        thread::spawn(move || {
            if let Some(p) = rfd::FileDialog::new()
                .set_title(tr!(
                    "Scegli la cartella di download",
                    "Choose the download folder"
                ))
                .set_directory(start)
                .pick_folder()
            {
                send(Msg::Folder(p));
            }
        });
    }

    fn handle(&mut self, msg: Msg, ctx: &egui::Context) {
        match msg {
            Msg::ToolsStatus(s) => self.tools.status = s,
            Msg::ToolsReady {
                ytdlp,
                ffmpeg,
                deno,
                mp3rgain,
                warnings,
            } => {
                self.tools.busy = false;
                (self.tools.mp3rgain, self.tools.mp3rgain_version) = match mp3rgain {
                    Some((p, v)) => (Some(p), Some(v)),
                    None => (None, None),
                };
                self.tools.ytdlp = Some(ytdlp);
                self.tools.ffmpeg = ffmpeg;
                self.tools.deno = deno;
                self.tools.warnings = warnings;
            }
            Msg::Blocklist { text, busy } => {
                self.blocklist_status = text;
                self.blocklist_busy = busy;
            }
            Msg::ToolsFailed(e) => {
                self.tools.busy = false;
                self.tools.error = Some(e);
            }
            Msg::UpdateCheck(result) => {
                self.update_checking = false;
                use selfupdate::Check;
                self.update_status = match result {
                    Err(e) => tr!(format!("Controllo aggiornamenti non riuscito: {e}"), format!("Update check failed: {e}")),
                    Ok(Check::NotConfigured) => tr!("Aggiornamenti non attivi: repository GitHub non impostato (campo repository di Cargo.toml)", "Updates are off: GitHub repository not set (repository field in Cargo.toml)").into(),
                    Ok(Check::NoRelease) => {
                        let repo = selfupdate::repository().unwrap_or_default();
                        tr!(
                            format!("Nessuna release trovata su GitHub ({repo}). Se il repository è privato, l'app non può leggerlo."),
                            format!("No release found on GitHub ({repo}). If the repository is private, the app cannot read it.")
                        )
                    }
                    Ok(Check::UpToDate) => tr!(format!("Dropall {} è aggiornato", selfupdate::CURRENT), format!("Dropall {} is up to date", selfupdate::CURRENT)),
                    Ok(Check::Newer(rel)) => {
                        let msg = tr!(format!("Disponibile la versione {}", rel.version), format!("Version {} is available", rel.version));
                        let skipped = self.cfg.skipped_version == rel.version && !self.update_manual;
                        self.update_dismissed = false;
                        if skipped {
                            // l'utente ha già detto di non volerla
                        } else if self.cfg.update_mode == "auto"
                            && self.auto_install
                            && selfupdate::supported()
                            && rel.asset_url.is_some()
                            && !matches!(self.update, UpdateUi::Working(_))
                        {
                            self.start_update(ctx, rel, true);
                        } else {
                            self.update = UpdateUi::Available(rel);
                        }
                        msg
                    }
                };
            }
            Msg::UpdateStatus(s) => self.update = UpdateUi::Working(s),
            Msg::UpdateDone(Ok(())) => {
                // aggiornamento partito da solo all'avvio: si riavvia da sé, a meno che
                // nel frattempo non sia iniziato un download
                if self.update_auto && !self.running && self.media_queue.is_empty() {
                    self.cfg.save();
                    selfupdate::restart();
                }
                self.update = UpdateUi::Ready(
                    tr!(
                        "Aggiornamento installato. Riavvia per usarlo.",
                        "Update installed. Restart to use it."
                    )
                    .into(),
                )
            }
            Msg::UpdateDone(Err(e)) => self.update = UpdateUi::Failed(e),
            Msg::Folder(p) => self.dl.out_dir = p,
            Msg::DmFolder(p) => self.dl.dm_dir = p,
            Msg::TorFolder(p) => self.dl.torrent_dir = p,
            Msg::DefFolder(which, p) => match which {
                0 => self.cfg.out_dir = p,
                1 => self.cfg.dm_dir = p,
                _ => self.cfg.torrent_dir = p,
            },
            Msg::TorFiles(files) => self.add_torrent_inputs(
                files
                    .iter()
                    .map(|f| f.to_string_lossy().into_owned())
                    .collect(),
            ),
            Msg::Dl(ev) => match ev {
                Event::Log(l) => {
                    self.log.push(l);
                    if self.log.len() > 2000 {
                        self.log.drain(..500);
                    }
                }
                Event::JobAdded { id, label } => {
                    self.next_id = self.next_id.max(id + 1);
                    self.jobs.push(JobUi {
                        id,
                        label,
                        pct: 0.0,
                        detail: String::new(),
                        state: JobState::Waiting,
                    });
                }
                Event::JobLabel { id, label } => {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.label = label;
                    }
                }
                Event::JobProgress { id, pct, detail } => {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.state = JobState::Running;
                        j.pct = pct;
                        j.detail = detail;
                    }
                }
                Event::JobFinished { id, ok, detail } => {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.state = if ok { JobState::Done } else { JobState::Failed };
                        j.pct = if ok { 1.0 } else { j.pct };
                        j.detail = detail;
                    }
                    self.save_history();
                }
                Event::Finished => {
                    self.running = false;
                    if let Some((inputs, cfg)) = self.media_queue.pop_front() {
                        self.begin_batch(ctx, inputs, cfg);
                    }
                }
            },
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // ferma i download del manager e salva lo stato: alla prossima apertura si riprende da lì
        self.cfg.save();
        self.dm.shutdown();
        self.hub.shutdown();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(m) = self.rx.try_recv() {
            self.handle(m, ctx);
        }
        if let Some(n) = self.unqueue.take() {
            if n < self.media_queue.len() {
                self.media_queue.remove(n);
            }
        }
        self.poll_incoming(ctx);
        self.poll_tray(ctx);
        self.poll_finished();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        // le impostazioni del download manager si salvano appena cambiano
        let now = (
            self.cfg.dm_dir.clone(),
            self.cfg.dm_connections,
            self.cfg.speed_limit_kbps,
            self.cfg.torrent_dir.clone(),
            self.cfg.torrent_seed,
            self.cfg.torrent_up_kbps,
            self.cfg.tray,
            self.cfg.notify_done,
        );
        // ogni modifica alle impostazioni si salva subito e diventa il punto di partenza dei prossimi download
        let sig = serde_json::to_string(&self.cfg).unwrap_or_default();
        if sig != self.cfg_sig {
            self.cfg_sig = sig;
            self.cfg.save();
            self.dl = self.cfg.clone();
        }
        if now != self.dm_saved {
            if now.2 != self.dm_saved.2 {
                self.ex.applied_limit = None;
            }
            self.dm_saved = now;
            self.cfg.save();
        }
        self.handle_dropped_files(ctx);
        self.licenses_window(ctx);
        self.legal_window(ctx);
        self.whatsnew_window(ctx);
        crate::net::set_proxy(&self.cfg.proxy_mode, &self.cfg.proxy_url);
        self.page_shortcuts(ctx);
        self.extra_shortcuts(ctx);
        self.extra_windows(ctx);
        // le velocità e le percentuali dei torrent si aggiornano anche senza input
        if self.hub.is_running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
        self.title_bar(ui);
        egui::Panel::left("nav")
            .exact_size(208.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(SIDE_BG)
                    .stroke(egui::Stroke::new(1.0, LINE))
                    .inner_margin(egui::Margin::symmetric(12, 18)),
            )
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui.visuals().panel_fill)
                    .inner_margin(egui::Margin::symmetric(26, 20)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width());
                        self.update_banner(ui, ctx);
                        self.tools_banner(ui, ctx);
                        match self.home.page {
                            home::Page::Download => {
                                self.home(ui, ctx);
                                self.log_view(ui);
                            }
                            home::Page::Queues => self.page_queues(ui),
                            home::Page::Torrent => self.page_torrent(ui),
                            home::Page::Settings => self.page_settings(ui),
                        }
                        ui.add_space(10.0);
                        self.legal_line(ui);
                        self.sr_live(ui);
                    });
            });
    }
}

// ───────────────────────────── sezioni UI ─────────────────────────────

/// Formato, qualità e volume di video e musica: gli stessi controlli servono alle Impostazioni
/// (valori predefiniti) e alla schermata Scarica (solo per quel download).
fn media_options(ui: &mut egui::Ui, cfg: &mut Config, salt: &str) {
    ui.horizontal(|ui| {
        for (mode, label) in [
            (Mode::Video, "  Video  "),
            (Mode::Audio, tr!("  Audio (musica)  ", "  Audio (music)  ")),
        ] {
            let selected = cfg.mode == mode;
            let text = RichText::new(label).size(16.0).color(if selected {
                ON_ACCENT
            } else {
                ui.visuals().text_color()
            });
            if accent_toggle(ui, selected, text).clicked() {
                cfg.mode = mode;
            }
        }
    });
    ui.add_space(6.0);

    egui::Grid::new((salt, "opts"))
        .num_columns(2)
        .spacing([14.0, 8.0])
        .show(ui, |ui| {
            match cfg.mode {
                Mode::Video => {
                    ui.label(tr!("Formato", "Format"));
                    egui::ComboBox::from_id_salt((salt, "vf"))
                        .selected_text(label_of(&VIDEO_FORMATS, &cfg.video_container))
                        .show_ui(ui, |ui| {
                            for (v, l) in VIDEO_FORMATS {
                                ui.selectable_value(
                                    &mut cfg.video_container,
                                    v.to_string(),
                                    loc(l),
                                );
                            }
                        });
                    ui.end_row();
                    ui.label(tr!("Qualità massima", "Maximum quality"));
                    egui::ComboBox::from_id_salt((salt, "vh"))
                        .selected_text(
                            HEIGHTS
                                .iter()
                                .find(|h| h.0 == cfg.max_height)
                                .map(|h| loc(h.1))
                                .unwrap_or(tr!("Migliore disponibile", "Best available")),
                        )
                        .show_ui(ui, |ui| {
                            for (v, l) in HEIGHTS {
                                ui.selectable_value(&mut cfg.max_height, v, loc(l));
                            }
                        });
                    ui.end_row();
                }
                Mode::Audio => {
                    ui.label(tr!("Formato", "Format"));
                    egui::ComboBox::from_id_salt((salt, "af"))
                        .selected_text(label_of(&AUDIO_FORMATS, &cfg.audio_format))
                        .show_ui(ui, |ui| {
                            for (v, l) in AUDIO_FORMATS {
                                ui.selectable_value(
                                    &mut cfg.audio_format,
                                    v.to_string(),
                                    loc(l),
                                );
                            }
                        });
                    ui.end_row();
                    ui.label("Bitrate");
                    let lossless = matches!(cfg.audio_format.as_str(), "flac" | "wav");
                    ui.add_enabled_ui(!lossless, |ui| {
                        egui::ComboBox::from_id_salt((salt, "ab"))
                            .selected_text(if lossless {
                                "—".to_string()
                            } else {
                                format!("{} kbps", cfg.audio_bitrate)
                            })
                            .show_ui(ui, |ui| {
                                for b in BITRATES {
                                    ui.selectable_value(
                                        &mut cfg.audio_bitrate,
                                        b,
                                        format!("{b} kbps"),
                                    );
                                }
                            });
                    });
                    ui.end_row();
                    ui.label(tr!("Volume", "Volume"));
                    let can = matches!(cfg.audio_format.as_str(), "mp3" | "m4a");
                    ui.add_enabled_ui(can, |ui| {
                        ui.checkbox(
                            &mut cfg.normalize_audio,
                            tr!(
                                "Porta tutti i brani allo stesso volume",
                                "Level all tracks to the same volume"
                            ),
                        )
                        .on_hover_text(tr!(
                            "Con mp3rgain, senza ricodificare: funziona con MP3 e M4A.",
                            "With mp3rgain, without re-encoding: works with MP3 and M4A."
                        ));
                    });
                    ui.end_row();
                    ui.label("mp3rgain");
                    ui.add_enabled_ui(can && cfg.normalize_audio, |ui| {
                        ui.vertical(|ui| {
                            ui.checkbox(
                                &mut cfg.norm_album,
                                tr!(
                                    "Livella l'intero download come un album (stesso guadagno per tutti i brani)",
                                    "Level the whole download as an album (same gain for every track)"
                                ),
                            );
                            ui.checkbox(
                                &mut cfg.norm_clip,
                                tr!(
                                    "Evita la distorsione (riduce il guadagno se serve)",
                                    "Avoid clipping (lowers the gain if needed)"
                                ),
                            );
                        });
                    });
                    ui.end_row();
                }
            }
        });

    ui.add_space(4.0);
    ui.checkbox(
        &mut cfg.playlist,
        tr!(
            "Scarica l'intera playlist (se il link è una playlist)",
            "Download the whole playlist (if the link is a playlist)"
        ),
    );
    ui.checkbox(
        &mut cfg.embed_meta,
        tr!(
            "Incorpora copertina e metadati",
            "Embed cover art and metadata"
        ),
    );
    if cfg.mode == Mode::Video {
        ui.label(
            RichText::new(tr!(
                "I link Spotify vengono sempre scaricati come audio.",
                "Spotify links are always downloaded as audio."
            ))
            .small()
            .color(ui.visuals().weak_text_color()),
        );
    }
}

/// Limite di velocità: casella e valore in KB/s (0 = nessun limite).
fn speed_row(ui: &mut egui::Ui, kbps: &mut u32, label: &str) {
    let mut on = *kbps > 0;
    ui.horizontal_wrapped(|ui| {
        if ui.checkbox(&mut on, label).changed() {
            *kbps = if on { 1024 } else { 0 };
        }
        ui.add_enabled_ui(on, |ui| {
            let mut v = if *kbps > 0 { *kbps } else { 1024 };
            let r = ui.add(
                egui::DragValue::new(&mut v)
                    .range(1..=10_000_000)
                    .speed(16)
                    .suffix(" KB/s"),
            );
            r.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::SpinButton,
                    true,
                    tr!(
                        "Limite di velocità in KB al secondo",
                        "Speed limit in KB per second"
                    ),
                )
            });
            if on {
                *kbps = v;
            }
        });
    });
}

fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::group(ui.style())
        .fill(CARD_BG)
        .corner_radius(12)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Riquadro per gli elenchi vuoti: dice a parole cosa fare, senza essere solo grigio.
fn empty_state(ui: &mut egui::Ui, title: &str, body: &str) {
    card(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            ui.label(RichText::new(title).size(18.0).strong());
            ui.label(RichText::new(body).color(ui.visuals().weak_text_color()));
            ui.add_space(6.0);
        });
    });
}

impl App {
    fn update_banner(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut start: Option<Release> = None;
        let mut restart = false;
        let mut later = false;
        let mut skip = false;
        let mut reopen = false;
        match &self.update {
            UpdateUi::None => return,
            UpdateUi::Available(rel) if self.update_dismissed => {
                if ui
                    .button(
                        RichText::new(tr!(
                            format!("Nuova versione {}", rel.version),
                            format!("New version {}", rel.version)
                        ))
                        .color(ACCENT_TEXT),
                    )
                    .clicked()
                {
                    reopen = true;
                }
            }
            UpdateUi::Available(rel) => {
                card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(tr!(
                                format!("Nuova versione {} disponibile", rel.version),
                                format!("New version {} available", rel.version)
                            ))
                            .strong()
                            .color(ACCENT_TEXT),
                        );
                        if selfupdate::supported() && rel.asset_url.is_some() {
                            if ui.button(tr!("Aggiorna ora", "Update now")).clicked() {
                                start = Some(rel.clone());
                            }
                        } else if !rel.page_url.is_empty() {
                            ui.hyperlink_to(
                                tr!("Scarica dal sito", "Download from the website"),
                                &rel.page_url,
                            );
                        }
                        if ui.button(tr!("Più tardi", "Later")).clicked() {
                            later = true;
                        }
                        if ui
                            .button(tr!("Salta questa versione", "Skip this version"))
                            .clicked()
                        {
                            skip = true;
                        }
                    });
                    if rel.asset_url.is_none() {
                        ui.label(
                            RichText::new({
                                let f = selfupdate::asset_name().unwrap_or_default();
                                tr!(
                                    format!("La release non contiene il file «{f}» per questo sistema."),
                                    format!("The release does not contain the file “{f}” for this system.")
                                )
                            })
                            .small()
                            .color(WARN),
                        );
                    } else if !selfupdate::supported() {
                        ui.label(
                            RichText::new(tr!(
                                "Per aggiornarsi da sola, l'app va avviata dal file AppImage.",
                                "To update itself, the app must be run from the AppImage file."
                            ))
                            .small()
                            .color(ui.visuals().weak_text_color()),
                        );
                    }
                    let notes = rel.notes.trim();
                    if !notes.is_empty() {
                        ui.collapsing(tr!("Novità", "What's new"), |ui| {
                            ui.label(RichText::new(notes).small());
                        });
                    }
                });
            }
            UpdateUi::Working(s) => {
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(s);
                    });
                });
            }
            UpdateUi::Ready(s) => {
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(s).color(OK));
                        if ui.button(tr!("Riavvia ora", "Restart now")).clicked() {
                            restart = true;
                        }
                    });
                });
            }
            UpdateUi::Failed(e) => {
                card(ui, |ui| {
                    ui.label(
                        RichText::new(tr!(
                            format!("Aggiornamento non riuscito: {e}"),
                            format!("Update failed: {e}")
                        ))
                        .color(ERR),
                    );
                });
            }
        }
        if later {
            self.update_dismissed = true;
        }
        if reopen {
            self.update_dismissed = false;
        }
        if skip {
            if let UpdateUi::Available(rel) = &self.update {
                self.cfg.skipped_version = rel.version.clone();
                self.cfg.save();
            }
            self.update = UpdateUi::None;
        }
        if let Some(r) = start {
            self.start_update(ctx, r, false);
        }
        if restart {
            selfupdate::restart();
        }
        ui.add_space(6.0);
    }

    fn tools_banner(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.tools.busy {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(&self.tools.status);
                });
            });
            ui.add_space(6.0);
        }
        if let Some(e) = self.tools.error.clone() {
            card(ui, |ui| {
                ui.label(
                    RichText::new(tr!(
                        "Impossibile preparare yt-dlp",
                        "Could not set up yt-dlp"
                    ))
                    .strong()
                    .color(ERR),
                );
                ui.label(e);
                if ui.button(tr!("Riprova", "Retry")).clicked() {
                    self.start_setup(ctx);
                }
            });
            ui.add_space(6.0);
        }
        for w in &self.tools.warnings {
            ui.label(
                RichText::new(tr!(format!("Attenzione: {w}"), format!("Warning: {w}"))).color(WARN),
            );
        }
    }

    /// Opzioni di questo download: partono dai predefiniti (Impostazioni) e valgono una volta sola.
    fn options_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.label(
                RichText::new(tr!(
                    "Opzioni per video e musica",
                    "Options for video and music"
                ))
                .strong(),
            );
            media_options(ui, &mut self.dl, "dl");
            ui.horizontal(|ui| {
                ui.label(tr!("Salva in", "Save to"));
                if ui.button(tr!("Sfoglia…", "Browse…")).clicked() {
                    self.pick_folder(ctx);
                }
                ui.add(egui::Label::new(self.dl.out_dir.to_string_lossy()).truncate());
            });
            speed_row(
                ui,
                &mut self.dl.speed_limit_kbps,
                tr!(
                    "Limita la velocità di questo download a",
                    "Limit this download's speed to"
                ),
            );
            self.defaults_hint(ui);
        });
    }

    /// Promemoria sotto le opzioni di ogni download.
    pub(super) fn defaults_hint(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(tr!(
                    "Valgono solo per questo download. I valori predefiniti sono nelle",
                    "These apply to this download only. The defaults are in"
                ))
                .small()
                .color(ui.visuals().weak_text_color()),
            );
            if ui.small_button(tr!("Impostazioni", "Settings")).clicked() {
                self.go_to(ui.ctx(), home::Page::Settings);
            }
        });
    }

    /// Impostazioni: valori predefiniti per video e musica.
    pub(super) fn media_defaults_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            ui.label(
                RichText::new(tr!(
                    "Video e musica: valori predefiniti",
                    "Video and music: defaults"
                ))
                .strong(),
            );
            media_options(ui, &mut self.cfg, "def");
            ui.label(
                RichText::new(tr!(
                    "Ogni download parte da questi valori; nella schermata Scarica puoi cambiarli solo per quel download.",
                    "Every download starts from these values; on the Download screen you can change them for that download only."
                ))
                .small()
                .color(ui.visuals().weak_text_color()),
            );
        });
    }

    /// Impostazioni: cartelle predefinite.
    pub(super) fn folders_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.label(RichText::new(tr!("Cartelle predefinite", "Default folders")).strong());
            let rows: [(&str, std::path::PathBuf, u8); 3] = [
                (
                    tr!("Video e musica", "Video and music"),
                    self.cfg.out_dir.clone(),
                    0,
                ),
                (tr!("File", "Files"), self.cfg.dm_dir.clone(), 1),
                (tr!("Torrent", "Torrents"), self.cfg.torrent_dir.clone(), 2),
            ];
            egui::Grid::new("def_folders")
                .num_columns(2)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    for (label, dir, which) in rows {
                        ui.label(label);
                        ui.horizontal(|ui| {
                            if ui
                                .button(tr!("Cambia cartella…", "Change folder…"))
                                .clicked()
                            {
                                let send = self.sender(ctx);
                                let start = dir.clone();
                                thread::spawn(move || {
                                    if let Some(p) = rfd::FileDialog::new()
                                        .set_title(tr!(
                                            "Scegli la cartella predefinita",
                                            "Choose the default folder"
                                        ))
                                        .set_directory(start)
                                        .pick_folder()
                                    {
                                        send(Msg::DefFolder(which, p));
                                    }
                                });
                            }
                            ui.add(egui::Label::new(dir.to_string_lossy()).truncate());
                        });
                        ui.end_row();
                    }
                });
        });
    }

    /// Impostazioni: cookie, dimensione del testo e aggiornamenti.
    pub(super) fn general_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.label(RichText::new(tr!("Generali", "General")).strong());
            ui.horizontal(|ui| {
                ui.label(tr!("Usa i cookie del browser", "Use browser cookies"));
                egui::ComboBox::from_id_salt("ck")
                    .selected_text(label_of(&BROWSERS, &self.cfg.cookies_browser))
                    .show_ui(ui, |ui| {
                        for (v, l) in BROWSERS {
                            ui.selectable_value(
                                &mut self.cfg.cookies_browser,
                                v.to_string(),
                                loc(l),
                            );
                        }
                    });
            });
            ui.label(RichText::new(tr!("Utile per video con restrizioni d'età o quando YouTube chiede di dimostrare che non sei un robot.", "Useful for age-restricted videos or when YouTube asks you to prove you are not a robot.")).small().color(ui.visuals().weak_text_color()));
            ui.horizontal(|ui| {
                ui.label(tr!("Dimensione del testo", "Text size"));
                let sizes = [
                    (1.0_f32, tr!("Normale", "Normal")),
                    (1.15, tr!("Grande", "Large")),
                    (1.3, tr!("Molto grande", "Very large")),
                    (1.5, tr!("Enorme", "Huge")),
                ];
                let current = sizes
                    .iter()
                    .find(|(v, _)| (self.cfg.ui_scale - v).abs() < 0.01)
                    .map(|(_, l)| *l)
                    .unwrap_or(tr!("Personalizzata", "Custom"));
                egui::ComboBox::from_id_salt("scale")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for (v, l) in sizes {
                            if ui.selectable_value(&mut self.cfg.ui_scale, v, l).clicked() {
                                ctx.set_zoom_factor(v);
                                self.cfg.save();
                            }
                        }
                    });
                ui.label(
                    RichText::new(tr!("(oppure Ctrl + e Ctrl −)", "(or Ctrl + and Ctrl −)"))
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
            });
            egui::ComboBox::from_label(tr!("Aggiornamenti di Dropall", "Dropall updates"))
                .selected_text(update_mode_label(&self.cfg.update_mode))
                .show_ui(ui, |ui| {
                    for m in ["ask", "auto", "off"] {
                        if ui
                            .selectable_label(self.cfg.update_mode == m, update_mode_label(m))
                            .clicked()
                        {
                            self.cfg.update_mode = m.to_string();
                        }
                    }
                });
            ui.horizontal(|ui| {
                let can_check =
                    !self.update_checking && !matches!(self.update, UpdateUi::Working(_));
                if ui
                    .add_enabled(
                        can_check,
                        egui::Button::new(tr!(
                            "Controlla aggiornamenti di Dropall",
                            "Check for Dropall updates"
                        )),
                    )
                    .clicked()
                {
                    self.auto_install = true;
                    self.update_manual = true;
                    self.cfg.skipped_version.clear();
                    self.start_update_check(ctx);
                }
                if ui
                    .add_enabled(
                        !self.tools.busy && !self.running,
                        egui::Button::new(tr!("Aggiorna yt-dlp ora", "Update yt-dlp now")),
                    )
                    .clicked()
                {
                    self.start_setup(ctx);
                }
                if ui
                    .button(tr!("Apri cartella dei download", "Open downloads folder"))
                    .clicked()
                {
                    open_folder(&self.cfg.out_dir);
                }
            });
        });
    }

    fn queue(&self, ui: &mut egui::Ui, wanted: impl Fn(home::Class) -> bool) {
        let weak = ui.visuals().weak_text_color();
        for j in self.jobs.iter().filter(|j| wanted(job_class(j.state))) {
            let (state, col) = match j.state {
                JobState::Waiting => (tr!("In attesa", "Waiting"), weak),
                JobState::Running => (tr!("In corso", "Downloading"), ACCENT_TEXT),
                JobState::Done => (tr!("Completato", "Completed"), OK),
                JobState::Failed => (tr!("Non riuscito", "Failed"), ERR),
            };
            let running = j.state == JobState::Running;
            let row = table::Row {
                name: j.label.clone(),
                kind: home::Kind::Media,
                size: String::new(),
                speed: String::new(),
                status: if running {
                    format!("{}%", (j.pct.clamp(0.0, 1.0) * 100.0).floor() as u32)
                } else {
                    state.to_string()
                },
                status_color: col,
                fraction: running.then_some(j.pct),
                detail: j.detail.clone(),
                detail_color: (j.state == JobState::Failed).then_some(ERR),
                parts: Vec::new(),
            };
            table::row(ui, &row, |ui| {
                if self.running
                    && matches!(j.state, JobState::Waiting | JobState::Running)
                    && table::primary(ui, tr!("Annulla", "Cancel"), false)
                {
                    self.cancel.store(true, Ordering::Relaxed);
                }
            });
        }
    }

    /// Elenchi in attesa: una riga per link, con il pulsante per toglierli dalla coda.
    fn queued_rows(&self, ui: &mut egui::Ui) {
        let weak = ui.visuals().weak_text_color();
        for (n, (inputs, _)) in self.media_queue.iter().enumerate() {
            for (k, link) in inputs.iter().enumerate() {
                let row = table::Row {
                    name: link.clone(),
                    kind: home::Kind::Media,
                    size: String::new(),
                    speed: String::new(),
                    status: tr!("In coda", "Queued").to_string(),
                    status_color: weak,
                    fraction: None,
                    detail: String::new(),
                    detail_color: None,
                    parts: Vec::new(),
                };
                table::row(ui, &row, |ui| {
                    if k == 0 && table::primary(ui, tr!("Togli", "Remove"), false) {
                        self.unqueue.set(Some(n));
                    }
                });
            }
        }
    }

    /// Controlla se qualche download è appena finito e, se l'utente vuole, lo dice con un avviso di sistema.
    fn poll_finished(&mut self) {
        use crate::notify::Phase;
        use crate::torrent::TState;
        let mut now: Vec<(String, Phase, String)> = Vec::new();
        // chi sta scaricando davvero: (chiave, nome, frazione) per gli annunci a soglie
        let mut progress: Vec<(String, String, f32)> = Vec::new();
        for j in &self.jobs {
            if j.state == JobState::Running {
                progress.push((format!("m{}", j.id), j.label.clone(), j.pct));
            }
            let phase = match j.state {
                JobState::Waiting | JobState::Running => Phase::Active,
                JobState::Done => Phase::Done,
                // un annullamento chiesto dall'utente non è un errore da segnalare
                JobState::Failed if j.detail == tr!("Annullato", "Cancelled") => Phase::Quiet,
                JobState::Failed => Phase::Failed,
            };
            now.push((format!("m{}", j.id), phase, j.label.clone()));
        }
        for i in &self.dm.snapshot().items {
            let phase = match i.state {
                dm::State::Done => Phase::Done,
                dm::State::Failed => Phase::Failed,
                _ => Phase::Active,
            };
            if i.state == dm::State::Downloading && i.total.is_some() {
                progress.push((format!("f{}", i.id), i.file_name.clone(), i.fraction()));
            }
            now.push((format!("f{}", i.id), phase, i.file_name.clone()));
        }
        for t in self.hub.snapshot() {
            let phase = match t.state {
                TState::Finished | TState::Seeding => Phase::Done,
                TState::Error => Phase::Failed,
                // la verifica dei file dopo un riavvio non è un nuovo download
                TState::Checking => Phase::Quiet,
                _ => Phase::Active,
            };
            if t.state == TState::Downloading && t.total > 0 {
                progress.push((format!("t{}", t.hash), t.name.clone(), t.fraction()));
            }
            now.push((format!("t{}", t.hash), phase, t.name.clone()));
        }
        let finished = self.watcher.update(now);
        self.announce(&finished, &progress);
        if !self.cfg.notify_done || !self.cfg.terms_accepted {
            return;
        }
        for (names, failed) in [(&finished.done, false), (&finished.failed, true)] {
            if let Some((title, body)) = crate::notify::message(names, failed) {
                crate::notify::show(title, body);
            }
        }
    }

    /// Prepara la frase per lo screen reader: fine o errore dei download e, se richiesto,
    /// l'avanzamento a quarti. Con gli annunci spenti non scrive nulla.
    fn announce(&mut self, finished: &crate::notify::Finished, progress: &[(String, String, f32)]) {
        let alive: Vec<String> = progress.iter().map(|p| p.0.clone()).collect();
        self.steps.keep_only(&alive);
        if self.cfg.sr_announce == 0 {
            return;
        }
        let mut lines = crate::notify::spoken(&finished.done, &finished.failed);
        if self.cfg.sr_announce >= 2 {
            for (key, name, f) in progress {
                if let Some(p) = self.steps.due(key, *f) {
                    lines.push(format!("{name}: {p}%"));
                }
            }
        }
        if !lines.is_empty() {
            self.sr_flip = !self.sr_flip;
            // lo spazio finale fa cambiare il testo anche se la frase è identica alla precedente
            self.sr_text = format!(
                "{}.{}",
                lines.join(". "),
                if self.sr_flip { " " } else { "" }
            );
        }
    }

    /// Regione «live» invisibile: lo screen reader legge ogni nuovo testo senza che l'utente
    /// debba spostarsi sulla riga.
    fn sr_live(&self, ui: &mut egui::Ui) {
        let text = self.sr_text.clone();
        let r = ui.add(egui::Label::new(
            RichText::new(&text)
                .size(1.0)
                .color(egui::Color32::TRANSPARENT),
        ));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text.clone()));
        ui.ctx().accesskit_node_builder(r.id, |node| {
            node.set_live(egui::accesskit::Live::Polite);
        });
    }

    fn log_view(&self, ui: &mut egui::Ui) {
        if self.log.is_empty() {
            return;
        }
        ui.add_space(6.0);
        ui.collapsing(tr!("Registro dettagliato", "Detailed log"), |ui| {
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for l in &self.log {
                        ui.label(RichText::new(l).monospace().small());
                    }
                });
        });
    }
}

// ───────────────────────────── utilità ─────────────────────────────

fn label_of(list: &[(&str, &'static str)], key: &str) -> &'static str {
    list.iter()
        .find(|(k, _)| *k == key)
        .map(|(_, l)| loc(l))
        .unwrap_or("—")
}

/// Traduce le etichette fisse delle liste (scritte in italiano) nella lingua attiva.
fn loc(label: &'static str) -> &'static str {
    match label {
        "Migliore disponibile" => tr!("Migliore disponibile", "Best available"),
        "FLAC (senza perdita)" => tr!("FLAC (senza perdita)", "FLAC (lossless)"),
        "WAV (senza perdita)" => tr!("WAV (senza perdita)", "WAV (lossless)"),
        "Nessuno" => tr!("Nessuno", "None"),
        other => other,
    }
}

fn open_folder(p: &std::path::Path) {
    let cmd = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(cmd).arg(p).spawn();
}

/// Pulsante a scheda: arancione pieno con testo scuro quando è selezionato.
fn accent_toggle(
    ui: &mut egui::Ui,
    selected: bool,
    text: impl Into<egui::WidgetText>,
) -> egui::Response {
    let old = (
        ui.visuals().selection.bg_fill,
        ui.visuals().selection.stroke,
    );
    ui.visuals_mut().selection.bg_fill = ACCENT;
    ui.visuals_mut().selection.stroke = egui::Stroke::new(1.0, ON_ACCENT);
    let r = ui.selectable_label(selected, text);
    ui.visuals_mut().selection.bg_fill = old.0;
    ui.visuals_mut().selection.stroke = old.1;
    r
}

fn load_logo(ctx: &egui::Context) -> egui::TextureHandle {
    let img = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .expect("icona incorporata non valida")
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    ctx.load_texture("logo", color, egui::TextureOptions::LINEAR)
}

/// Alto contrasto e animazioni ridotte: si rifà lo stile di base e poi si applicano le scelte.
pub(crate) fn apply_access(ctx: &egui::Context, high_contrast: bool, reduce_motion: bool) {
    configure_style(ctx);
    ctx.all_styles_mut(|style| {
        style.animation_time = if reduce_motion { 0.0 } else { 1.0 / 12.0 };
        if high_contrast {
            let v = &mut style.visuals;
            let white = Color32::WHITE;
            v.weak_text_color = Some(Color32::from_rgb(225, 225, 225));
            v.panel_fill = Color32::BLACK;
            v.window_fill = Color32::BLACK;
            v.extreme_bg_color = Color32::BLACK;
            v.faint_bg_color = Color32::from_rgb(20, 20, 20);
            v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, white);
            v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, white);
            v.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.5, Color32::from_rgb(170, 170, 170));
            v.widgets.inactive.bg_stroke = egui::Stroke::new(1.5, Color32::from_rgb(210, 210, 210));
            v.widgets.hovered.bg_stroke = egui::Stroke::new(2.0, ACCENT_TEXT);
        }
    });
}

fn configure_style(ctx: &egui::Context) {
    // Interfaccia sempre scura, anche se il sistema è in modalità chiara.
    // La barra del titolo, invece, la lascia gestire al sistema: forzarne il
    // tema da qui la rendeva chiara senza pulsanti su Windows al primo avvio
    // e non seguiva il tema di sistema su Linux.
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.options_mut(|o| o.sync_window_theme = false);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);

        // corpi del testo più grandi (di serie sono 12.5 / 9 / 12.5)
        use egui::{FontFamily, FontId, TextStyle};
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(15.5, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(15.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(14.0, FontFamily::Monospace),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(24.0, FontFamily::Proportional),
        );
        style.spacing.interact_size.y = 28.0; // bersagli più comodi da cliccare

        let v = &mut style.visuals;
        v.dark_mode = true;
        // testo chiaro (14:1 sullo sfondo), secondario ben leggibile (8:1)
        v.widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0, Color32::from_rgb(238, 238, 238));
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(242, 242, 242));
        v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, Color32::WHITE);
        v.widgets.active.fg_stroke = egui::Stroke::new(1.5, Color32::WHITE);
        v.weak_text_color = Some(Color32::from_rgb(170, 170, 170));
        v.panel_fill = Color32::from_rgb(10, 10, 10);
        v.window_fill = Color32::from_rgb(18, 18, 18);
        v.extreme_bg_color = Color32::from_rgb(4, 4, 4); // sfondo dei campi e delle barre
        v.faint_bg_color = Color32::from_rgb(26, 26, 26);
        v.override_text_color = None;

        // accento arancione: selezione, barra di avanzamento, link, bordo del campo con focus
        // bg_fill/stroke della selezione sono anche colore e testo del testo selezionato:
        // devono contrastare tra loro (i pulsanti "attivi" usano l'arancione pieno: accent_toggle)
        v.selection.bg_fill = SELECTION_BG;
        v.selection.stroke = egui::Stroke::new(1.0, SELECTION_TEXT);
        v.hyperlink_color = ACCENT_TEXT;

        v.widgets.noninteractive.bg_fill = CARD_BG;
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LINE);
        v.widgets.inactive.bg_fill = Color32::from_rgb(38, 38, 38);
        // contorno ben visibile su caselle, menu e pulsanti (prima si confondevano con lo sfondo)
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(92, 92, 92));
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(38, 38, 38);
        v.widgets.hovered.bg_fill = Color32::from_rgb(52, 52, 52);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(52, 52, 52);
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);
        v.widgets.active.bg_fill = ACCENT;
        v.widgets.active.weak_bg_fill = ACCENT;
        v.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT_TEXT);
        v.widgets.open.bg_fill = Color32::from_rgb(52, 52, 52);
        v.widgets.open.weak_bg_fill = Color32::from_rgb(52, 52, 52);

        let r = egui::CornerRadius::same(8);
        v.widgets.noninteractive.corner_radius = r;
        v.widgets.inactive.corner_radius = r;
        v.widgets.hovered.corner_radius = r;
        v.widgets.active.corner_radius = r;
        v.widgets.open.corner_radius = r;
    });
}

impl App {
    /// Aggiunge link magnet, indirizzi e file .torrent ai torrent.
    fn add_torrent_inputs(&mut self, lines: Vec<String>) {
        let dir = self.cfg.torrent_dir.clone();
        self.add_torrent_inputs_in(lines, dir);
    }

    fn add_torrent_inputs_in(&mut self, lines: Vec<String>, dir: PathBuf) {
        if !self.cfg.terms_accepted {
            // si parte solo dopo aver letto e accettato le avvertenze legali
            self.held_torrents.extend(lines);
            return;
        }
        self.hub.add_lines(lines, dir);
    }

    /// Elementi arrivati da riga di comando o da un'altra istanza (magnet, .torrent).
    fn poll_incoming(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.incoming else {
            return;
        };
        let mut got: Vec<String> = Vec::new();
        let mut any = false;
        while let Ok(v) = rx.try_recv() {
            any = true;
            got.extend(v);
        }
        if !any {
            return;
        }
        // un messaggio anche vuoto significa "porta la finestra in primo piano"
        self.show_window(ctx);
        if !got.is_empty() {
            self.add_torrent_inputs(got);
        }
    }

    fn licenses_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_licenses;
        if open {
            egui::Window::new(tr!("Licenze e crediti", "Licenses & credits"))
                .open(&mut open)
                .default_size([620.0, 460.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(egui::Label::new(
                            RichText::new(include_str!("../THIRD_PARTY_LICENSES.txt"))
                                .monospace()
                                .size(12.0),
                        ));
                    });
                });
        }
        self.show_licenses = open;
    }

    fn show_window(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    /// File .torrent trascinati sulla finestra.
    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<String> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_string_lossy().into_owned())
                .filter(|p| crate::torrent::is_torrent_source(p))
                .collect()
        });
        if !dropped.is_empty() {
            self.add_torrent_inputs(dropped);
        }
    }

    /// Area di notifica: nasconde la finestra quando si minimizza (o si chiude con
    /// download in corso) e gestisce le voci del menu dell'icona.
    fn poll_tray(&mut self, ctx: &egui::Context) {
        if self.cfg.tray && self.tray.is_none() && !self.tray_failed {
            self.tray = crate::tray::Tray::new(ctx);
            self.tray_failed = self.tray.is_none();
        }
        if !self.cfg.tray {
            self.tray = None;
            self.tray_failed = false;
        }
        if self.tray.is_none() {
            return;
        }
        let glance = self.active_glance();
        let busy = self.running
            || !self.media_queue.is_empty()
            || self.dm.any_active()
            || self.hub.any_active();
        let detail = if busy {
            let queued = self.media_queue.iter().map(|(i, _)| i.len()).sum::<usize>();
            home::tray_text(&glance, queued)
        } else {
            String::new()
        };
        let Some(tray) = self.tray.as_mut() else {
            return;
        };
        tray.set_status(busy, &detail);
        for ev in tray.events() {
            match ev {
                crate::tray::TrayEvent::Show => self.show_window(ctx),
                crate::tray::TrayEvent::Quit => {
                    self.quit_requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        let (minimized, closing) = ctx.input(|i| {
            (
                i.viewport().minimized == Some(true),
                i.viewport().close_requested(),
            )
        });
        if minimized && self.cfg.tray {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if closing && self.cfg.tray && busy && !self.quit_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }
}

fn update_mode_label(m: &str) -> &'static str {
    match m {
        "auto" => tr!("Installa da solo", "Install automatically"),
        "off" => tr!("Non controllare", "Do not check"),
        _ => tr!(
            "Avvisami e decido io (consigliato)",
            "Notify me and I decide (recommended)"
        ),
    }
}
