// SPDX-License-Identifier: GPL-3.0-or-later
//! Interfaccia grafica (egui).
use crate::config::{Config, Mode};
use crate::dm;
use crate::downloader::{self, Emit, Event, Input, Progress, Stop, Toolset};
use crate::extras;
use crate::selfupdate::{self, Release};
use crate::tools;
use crate::tr;
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

mod add;
mod dm_tab;
mod extras_ui;
mod home;
mod icons;
mod legal;
mod list;
mod shell;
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
const CARD_BG: Color32 = Color32::from_rgb(38, 38, 41);
/// sfondo della barra laterale e delle tabelle
const SIDE_BG: Color32 = Color32::from_rgb(24, 24, 26);
/// sfondo della barra dei comandi in alto
const BAR_BG: Color32 = Color32::from_rgb(40, 40, 44);
/// linee sottili tra righe e riquadri
const LINE: Color32 = Color32::from_rgb(62, 62, 67);
/// Pulsante principale non attivo: grigio scuro con testo leggibile (oltre 4,5:1).
const DISABLED_FILL: Color32 = Color32::from_rgb(54, 54, 58);
const DISABLED_TEXT: Color32 = Color32::from_rgb(176, 176, 180);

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
    /// fermato dall'utente: si riprende da dove era rimasto
    Paused,
    Done,
    Failed,
}

/// In quale gruppo della schermata cade un video o una canzone.
fn job_class(s: JobState) -> home::Class {
    match s {
        JobState::Waiting => home::Class::Queued,
        JobState::Running => home::Class::Active,
        JobState::Paused => home::Class::Paused,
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
    now: Progress,
    files: Vec<PathBuf>,
    /// quello che serve per riprenderlo, con le opzioni scelte allora
    job: Option<downloader::Job>,
    opts: Option<Config>,
    /// cartella dei pezzi non ancora completi
    temp: PathBuf,
}

impl JobUi {
    /// Cartella di destinazione: i pezzi stanno in «<cartella>/Incompleti.dropall/<codice>».
    fn out_dir(&self) -> PathBuf {
        self.temp
            .ancestors()
            .nth(2)
            .map(|p| p.to_path_buf())
            .unwrap_or_default()
    }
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
    list: list::ListUi,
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
    media_queue: std::collections::VecDeque<(Vec<Input>, Config)>,
    /// opzioni dell'elenco in corso
    batch_cfg: Option<Config>,
    cancel: Arc<Stop>,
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
            list: list::ListUi::default(),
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
            batch_cfg: None,
            cancel: Arc::new(Stop::default()),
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
                } else if h.paused {
                    JobState::Paused
                } else {
                    JobState::Failed
                },
                now: Progress {
                    total: size_of(&h.files),
                    ..Progress::default()
                },
                files: h.files,
                job: h.job,
                opts: None,
                temp: h.temp,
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
        let inputs: Vec<Input> = home::lines_of(&self.input)
            .into_iter()
            .map(Input::Link)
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
        self.enqueue_batch(ctx, inputs, cfg);
    }

    fn enqueue_batch(&mut self, ctx: &egui::Context, inputs: Vec<Input>, cfg: Config) {
        if self.running {
            // un altro elenco è in corso: questo parte appena finisce
            self.media_queue.push_back((inputs, cfg));
            return;
        }
        self.begin_batch(ctx, inputs, cfg);
    }

    /// Ferma un video o un brano: resta in elenco, in pausa.
    fn pause_job(&mut self, id: usize) {
        if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
            if matches!(j.state, JobState::Waiting | JobState::Running) {
                self.cancel.stop(id);
                j.state = JobState::Paused;
                j.detail.clear();
            }
        }
        self.save_history();
    }

    /// Riprende (o riprova) un video o un brano: yt-dlp continua dai pezzi già scaricati.
    fn resume_job(&mut self, ctx: &egui::Context, id: usize) {
        let Some(n) = self.jobs.iter().position(|j| j.id == id) else {
            return;
        };
        if self.jobs[n].job.is_none() {
            // cronologia di una versione precedente: il link non era salvato
            self.notice(tr!(
                "Di questo download non è rimasto il link: aggiungilo di nuovo.",
                "The link of this download was not kept: add it again."
            ));
            return;
        }
        let j = self.jobs.remove(n);
        let mut cfg = j.opts.clone().unwrap_or_else(|| self.cfg.clone());
        if j.temp != PathBuf::new() {
            cfg.out_dir = j.out_dir();
        }
        if let Some(job) = j.job {
            self.enqueue_batch(ctx, vec![Input::Again(Box::new(job))], cfg);
        }
    }

    fn remove_job(&mut self, id: usize, delete_files: bool) {
        let Some(n) = self.jobs.iter().position(|j| j.id == id) else {
            return;
        };
        self.cancel.stop(id);
        let j = self.jobs.remove(n);
        if delete_files {
            for f in &j.files {
                let _ = std::fs::remove_file(f);
            }
        }
        let same = self.jobs.iter().any(|o| o.temp == j.temp);
        if j.state != JobState::Done && !same {
            // yt-dlp ci mette un attimo a fermarsi: la pulizia aspetta
            thread::spawn(move || {
                if j.state != JobState::Failed {
                    thread::sleep(std::time::Duration::from_millis(900));
                }
                downloader::clean_temp(&j.temp);
            });
        }
        self.save_history();
    }

    /// Mette in elenco, in pausa, qualcosa che non era ancora partito.
    fn add_paused(&mut self, input: Input, cfg: Config) {
        let id = self.next_id;
        self.next_id += 1;
        let job = match input {
            Input::Link(l) => downloader::Job::link(id, l),
            Input::Again(j) => *j,
        };
        self.jobs.push(JobUi {
            id,
            label: job.label.clone(),
            pct: 0.0,
            detail: String::new(),
            state: JobState::Paused,
            now: Progress::default(),
            files: Vec::new(),
            temp: downloader::temp_dir(&cfg.out_dir, &job.target),
            job: Some(job),
            opts: Some(cfg),
        });
    }

    /// Avvia un elenco di video e musica con le sue opzioni.
    fn begin_batch(&mut self, ctx: &egui::Context, inputs: Vec<Input>, cfg: Config) {
        // i video già finiti restano nella cronologia
        self.jobs
            .retain(|j| !matches!(j.state, JobState::Waiting | JobState::Running));
        let mut cfg = cfg;
        cfg.speed_limit_kbps = self.effective_limit();
        self.running = true;
        self.cancel = Arc::new(Stop::default());
        self.batch_cfg = Some(cfg.clone());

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
                Event::JobAdded { job, temp } => {
                    self.next_id = self.next_id.max(job.id + 1);
                    self.jobs.push(JobUi {
                        id: job.id,
                        label: job.label.clone(),
                        pct: 0.0,
                        detail: String::new(),
                        state: JobState::Waiting,
                        now: Progress::default(),
                        files: Vec::new(),
                        job: Some(job),
                        opts: self.batch_cfg.clone(),
                        temp,
                    });
                    self.save_history();
                }
                Event::JobLabel { id, label } => {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        if let Some(job) = &mut j.job {
                            job.label = label.clone();
                        }
                        j.label = label;
                    }
                }
                Event::JobProgress { id, pct, mut now } => {
                    if let Some(j) = self
                        .jobs
                        .iter_mut()
                        .find(|j| j.id == id && j.state != JobState::Paused)
                    {
                        j.state = JobState::Running;
                        j.pct = pct;
                        now.total = now.total.or(j.now.total);
                        j.now = now;
                    }
                }
                Event::JobFinished {
                    id,
                    ok,
                    detail,
                    files,
                } => {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        if ok {
                            j.state = JobState::Done;
                            j.pct = 1.0;
                            j.now.total = size_of(&files);
                        } else if j.state != JobState::Paused {
                            j.state = JobState::Failed;
                        }
                        j.files = files;
                        if j.state != JobState::Paused {
                            j.detail = detail;
                        }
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
        self.save_history();
        if self.running {
            // yt-dlp si ferma da solo appena lo vede: gli si lascia il tempo
            self.cancel.all.store(true, Ordering::Relaxed);
            thread::sleep(std::time::Duration::from_millis(500));
        }
        self.dm.shutdown();
        self.hub.shutdown();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(m) = self.rx.try_recv() {
            self.handle(m, ctx);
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
        self.paste_anywhere(ctx);
        let all = self.entries();
        let page = self.home.page;
        let bar = |fill: Color32, x: i8, y: i8| {
            egui::Frame::new()
                .fill(fill)
                .inner_margin(egui::Margin::symmetric(x, y))
        };
        if page == home::Page::Download {
            egui::Panel::top("toolbar")
                .exact_size(68.0)
                .resizable(false)
                .frame(bar(BAR_BG, 10, 6))
                .show(ui, |ui| self.toolbar(ui, &all));
        }
        egui::Panel::bottom("status")
            .exact_size(34.0)
            .resizable(false)
            .frame(bar(BAR_BG, 14, 2))
            .show(ui, |ui| self.status_bar(ui, &all));
        egui::Panel::left("nav")
            .exact_size(206.0)
            .resizable(false)
            .frame(bar(SIDE_BG, 8, 12))
            .show(ui, |ui| self.sidebar(ui, &all));
        if page == home::Page::Download {
            if let Some(e) = self.detailed(&all).cloned() {
                egui::Panel::bottom("details")
                    .default_size(186.0)
                    .size_range(120.0..=320.0)
                    .resizable(true)
                    .frame(bar(Color32::from_rgb(36, 36, 39), 16, 10))
                    .show(ui, |ui| self.details(ui, &e));
            }
        }
        let fill = ui.visuals().panel_fill;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(fill))
            .show(ui, |ui| {
                self.sr_live(ui);
                if page == home::Page::Download {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(10, 0))
                        .show(ui, |ui| {
                            self.update_banner(ui, ctx);
                            self.tools_banner(ui, ctx);
                            self.torrent_notes(ui);
                        });
                    self.list_page(ui, &all);
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt(page as u8)
                        .auto_shrink([false; 2])
                        .show(ui, |ui| {
                            egui::Frame::new()
                                .inner_margin(egui::Margin::symmetric(26, 20))
                                .show(ui, |ui| {
                                    // righe non troppo lunghe anche a tutto schermo
                                    ui.set_width(ui.available_width().min(860.0));
                                    self.update_banner(ui, ctx);
                                    match page {
                                        home::Page::Queues => self.page_queues(ui),
                                        _ => self.page_settings(ui),
                                    }
                                });
                        });
                }
            });
        self.add_window(ctx);
        self.removal_window(ctx);
    }
}

// ───────────────────────────── sezioni UI ─────────────────────────────

/// Formato, qualità e volume di video e musica: i valori predefiniti, nelle Impostazioni.
fn media_options(ui: &mut egui::Ui, cfg: &mut Config, salt: &str) {
    ui.horizontal(|ui| {
        for (mode, label) in [
            (Mode::Video, "Video"),
            (Mode::Audio, tr!("Solo audio", "Audio only")),
        ] {
            if choice(ui, cfg.mode == mode, label) {
                cfg.mode = mode;
            }
        }
    });
    ui.horizontal(|ui| format_combos(ui, cfg, salt));
    media_extras(ui, cfg);
}

/// Formato e qualità, sulla stessa riga.
fn format_combos(ui: &mut egui::Ui, cfg: &mut Config, salt: &str) {
    let named = |r: egui::Response, label: &'static str, value: &str| {
        let t = format!("{label}: {value}");
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, t.clone()));
    };
    match cfg.mode {
        Mode::Video => {
            let now = label_of(&VIDEO_FORMATS, &cfg.video_container);
            let r = egui::ComboBox::from_id_salt((salt, "vf"))
                .selected_text(now)
                .show_ui(ui, |ui| {
                    for (v, l) in VIDEO_FORMATS {
                        ui.selectable_value(&mut cfg.video_container, v.to_string(), loc(l));
                    }
                });
            named(r.response, tr!("Formato", "Format"), now);
            ui.label(tr!("qualità", "quality"));
            let now = HEIGHTS
                .iter()
                .find(|h| h.0 == cfg.max_height)
                .map(|h| loc(h.1))
                .unwrap_or(tr!("Migliore disponibile", "Best available"));
            let r = egui::ComboBox::from_id_salt((salt, "vh"))
                .width(190.0)
                .selected_text(now)
                .show_ui(ui, |ui| {
                    for (v, l) in HEIGHTS {
                        ui.selectable_value(&mut cfg.max_height, v, loc(l));
                    }
                });
            named(r.response, tr!("Qualità massima", "Maximum quality"), now);
        }
        Mode::Audio => {
            let now = label_of(&AUDIO_FORMATS, &cfg.audio_format);
            let r = egui::ComboBox::from_id_salt((salt, "af"))
                .width(190.0)
                .selected_text(now)
                .show_ui(ui, |ui| {
                    for (v, l) in AUDIO_FORMATS {
                        ui.selectable_value(&mut cfg.audio_format, v.to_string(), loc(l));
                    }
                });
            named(r.response, tr!("Formato", "Format"), now);
            // FLAC e WAV non perdono qualità: il bitrate non si sceglie
            if !matches!(cfg.audio_format.as_str(), "flac" | "wav") {
                ui.label(tr!("qualità", "quality"));
                let now = format!("{} kbps", cfg.audio_bitrate);
                let r = egui::ComboBox::from_id_salt((salt, "ab"))
                    .selected_text(now.as_str())
                    .show_ui(ui, |ui| {
                        for b in BITRATES {
                            ui.selectable_value(&mut cfg.audio_bitrate, b, format!("{b} kbps"));
                        }
                    });
                named(r.response, "Bitrate", &now);
            }
        }
    }
}

/// Le opzioni che si toccano di rado: volume uniforme, playlist, copertina.
fn media_extras(ui: &mut egui::Ui, cfg: &mut Config) {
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
        return;
    }
    if !matches!(cfg.audio_format.as_str(), "mp3" | "m4a") {
        return;
    }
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
    if cfg.normalize_audio {
        ui.indent("mp3rgain", |ui| {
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
            ui.add_space(8.0);
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(&self.tools.status);
                });
            });
            ui.add_space(6.0);
        }
        if let Some(e) = self.tools.error.clone() {
            ui.add_space(8.0);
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
        if self.tools.warnings.is_empty() {
            return;
        }
        let (mut retry, mut hide) = (false, false);
        ui.add_space(8.0);
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr!(
                        "Qualche componente per video e musica non si è scaricato.",
                        "Some video and music components could not be downloaded."
                    ))
                    .color(WARN),
                );
                retry = ui.button(tr!("Riprova", "Retry")).clicked();
                hide = ui.button(tr!("Nascondi", "Dismiss")).clicked();
            });
            ui.collapsing(tr!("Dettagli", "Details"), |ui| {
                for w in &self.tools.warnings {
                    ui.label(RichText::new(w).small());
                }
            });
        });
        ui.add_space(6.0);
        if hide || retry {
            self.tools.warnings.clear();
        }
        if retry {
            self.start_setup(ctx);
        }
    }

    /// Problemi con i torrent aggiunti (link non validi, file illeggibili).
    fn torrent_notes(&mut self, ui: &mut egui::Ui) {
        self.tor_ui.notes.extend(self.hub.take_notes());
        if self.tor_ui.notes.is_empty() {
            return;
        }
        ui.add_space(8.0);
        card(ui, |ui| {
            for n in &self.tor_ui.notes {
                ui.label(RichText::new(n).color(ERR));
            }
            if ui.small_button(tr!("Nascondi", "Dismiss")).clicked() {
                self.tor_ui.notes.clear();
            }
        });
        ui.add_space(6.0);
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
                    "Ogni download parte da questi valori; quando aggiungi un download puoi cambiarli solo per quello.",
                    "Every download starts from these values; when you add a download you can change them for that one only."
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
            labeled(
                ui,
                tr!("Aggiornamenti di Dropall", "Dropall updates"),
                |ui, id| {
                    egui::ComboBox::from_id_salt(id)
                        .selected_text(update_mode_label(&self.cfg.update_mode))
                        .show_ui(ui, |ui| {
                            for m in ["ask", "auto", "off"] {
                                if ui
                                    .selectable_label(
                                        self.cfg.update_mode == m,
                                        update_mode_label(m),
                                    )
                                    .clicked()
                                {
                                    self.cfg.update_mode = m.to_string();
                                }
                            }
                        })
                        .response
                },
            );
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
                JobState::Paused => Phase::Quiet,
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
                // e nemmeno un torrent fermo perché i suoi file sono stati spostati
                TState::Checking | TState::Missing => Phase::Quiet,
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

/// Quanto pesano i file salvati (None se non ce ne sono più).
fn size_of(files: &[PathBuf]) -> Option<u64> {
    let n: u64 = files
        .iter()
        .filter_map(|f| std::fs::metadata(f).ok())
        .map(|m| m.len())
        .sum();
    (n > 0).then_some(n)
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

/// Etichetta a sinistra e menu a tendina a destra, sulla stessa riga.
fn labeled(
    ui: &mut egui::Ui,
    label: &str,
    add: impl FnOnce(&mut egui::Ui, egui::IdSalt) -> egui::Response,
) {
    ui.horizontal(|ui| {
        let l = ui.label(label);
        add(ui, egui::IdSalt::new(label)).labelled_by(l.id);
    });
}

/// Finestra in primo piano che oscura il resto, con margini comodi.
fn modal(ctx: &egui::Context, id: &'static str) -> egui::Modal {
    egui::Modal::new(egui::Id::unique(id)).frame(
        egui::Frame::popup(&ctx.global_style())
            .corner_radius(12)
            .inner_margin(egui::Margin::symmetric(22, 18)),
    )
}

/// Una scelta tra poche alternative affiancate. Restituisce true quando viene premuta.
fn choice(ui: &mut egui::Ui, selected: bool, label: &str) -> bool {
    let b = if selected {
        egui::Button::new(RichText::new(label).strong().color(ON_ACCENT)).fill(ACCENT)
    } else {
        egui::Button::new(label)
    };
    let r = ui.add(b);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, label));
    r.clicked()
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
        v.weak_text_color = Some(Color32::from_rgb(182, 182, 188));
        v.panel_fill = Color32::from_rgb(30, 30, 32);
        v.window_fill = Color32::from_rgb(36, 36, 39);
        v.window_stroke = egui::Stroke::new(1.0, Color32::from_rgb(78, 78, 84));
        v.extreme_bg_color = Color32::from_rgb(20, 20, 22); // sfondo dei campi e delle barre
        v.faint_bg_color = Color32::from_rgb(38, 38, 41);
        v.override_text_color = None;

        // accento arancione: selezione, barra di avanzamento, link, bordo del campo con focus
        // bg_fill/stroke della selezione sono anche colore e testo del testo selezionato:
        // devono contrastare tra loro (i pulsanti "attivi" usano l'arancione pieno: accent_toggle)
        v.selection.bg_fill = SELECTION_BG;
        v.selection.stroke = egui::Stroke::new(1.0, SELECTION_TEXT);
        v.hyperlink_color = ACCENT_TEXT;

        v.widgets.noninteractive.bg_fill = CARD_BG;
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, LINE);
        v.widgets.inactive.bg_fill = Color32::from_rgb(56, 56, 61);
        // contorno ben visibile su caselle, menu e pulsanti (prima si confondevano con lo sfondo)
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(106, 106, 113));
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(56, 56, 61);
        v.widgets.hovered.bg_fill = Color32::from_rgb(70, 70, 76);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(70, 70, 76);
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);
        v.widgets.active.bg_fill = ACCENT;
        v.widgets.active.weak_bg_fill = ACCENT;
        v.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT_TEXT);
        v.widgets.open.bg_fill = Color32::from_rgb(70, 70, 76);
        v.widgets.open.weak_bg_fill = Color32::from_rgb(70, 70, 76);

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
            self.home.page = home::Page::Download;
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
