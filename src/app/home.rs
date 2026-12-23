// SPDX-License-Identifier: GPL-3.0-or-later
//! Schermata principale: un solo campo per video, file e torrent (il tipo si riconosce da solo)
//! e un'unica lista di download con filtri. Le impostazioni stanno in un pannello a parte.
use super::dm_tab::CONNECTIONS;
use super::{
    accent_toggle, card, edit_menu, empty_state, paste_fallback, App, Msg, ACCENT, DISABLED_FILL,
    DISABLED_TEXT, ERR, ON_ACCENT, WARN,
};
use crate::dm::State;
use crate::torrent::TState;
use crate::tr;
use eframe::egui::{self, Color32, RichText};
use std::thread;

/// Tipo di un link, deciso da Dropall (o scelto a mano).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Media,
    File,
    Torrent,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Media => tr!("Video e musica", "Video & music"),
            Kind::File => tr!("File", "File"),
            Kind::Torrent => "Torrent",
        }
    }

    /// Nome breve per la colonna «Tipo» della tabella.
    pub fn short(self) -> &'static str {
        match self {
            Kind::Media => tr!("Video/audio", "Video/audio"),
            Kind::File => tr!("File", "File"),
            Kind::Torrent => "Torrent",
        }
    }

    /// (sfondo, testo): tinte scure con testo chiaro, contrasto oltre 7:1.
    fn colors(self) -> (Color32, Color32) {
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

/// Filtro dello storico (i download in corso stanno nel loro pannello).
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Active,
    Queued,
    Done,
    Failed,
}

impl Filter {
    /// Nello storico finiscono solo i download conclusi, con successo o con un errore.
    pub fn accepts(self, c: Class) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => c == Class::Active,
            Filter::Queued => c == Class::Queued,
            Filter::Done => c == Class::Done,
            Filter::Failed => c == Class::Failed,
        }
    }
}

#[derive(Default)]
pub struct HomeUi {
    pub input: String,
    /// tipo scelto a mano al posto di quello riconosciuto
    pub forced: Option<Kind>,
    pub filter: Filter,
    pub when: When,
    /// la sezione «Tipo» della barra laterale è aperta
    pub types_open: bool,
    /// tipo scelto nella barra laterale (None = tutti)
    pub kind_sel: Option<super::table::TypeSel>,
    pub page: Page,
    /// mostra le opzioni di questo download anche senza un link incollato
    pub show_options: bool,
    /// gruppi chiusi nell'elenco: in corso, in coda, finiti, con errori
    pub collapsed: [bool; 4],
}

/// Pagine della barra laterale.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    #[default]
    Download,
    Queues,
    Torrent,
    Settings,
}

fn lines_of(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

impl App {
    pub(super) fn home(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        for n in self.hub.take_notes() {
            self.tor_ui.notes.push(n);
        }
        if self.tor_ui.up_val == 0 {
            self.tor_ui.up_val = if self.cfg.torrent_up_kbps > 0 {
                self.cfg.torrent_up_kbps
            } else {
                512
            };
        }
        if !self.tor_ui.notes.is_empty() {
            card(ui, |ui| {
                for n in &self.tor_ui.notes {
                    ui.label(RichText::new(n).color(ERR));
                }
                if ui.small_button(tr!("Nascondi", "Dismiss")).clicked() {
                    self.tor_ui.notes.clear();
                }
            });
            ui.add_space(8.0);
        }
        let active = self.active_glance();
        let avail = ui.available_width();
        if avail >= 900.0 && !active.is_empty() {
            let side_w = 290.0;
            let gap = 18.0;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(avail - side_w - gap, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(avail - side_w - gap);
                        self.smart_card(ui, ctx);
                    },
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    egui::vec2(side_w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(side_w);
                        glance_panel(ui, &active);
                    },
                );
            });
        } else {
            self.smart_card(ui, ctx);
        }
        ui.add_space(10.0);
        self.list_section(ui);
    }

    /// I download in corso (massimo tutti): nome, avanzamento da 0 a 1 e stato a parole.
    /// Ciò che sta scaricando adesso, con velocità e tempo che manca.
    pub(super) fn active_glance(&self) -> Vec<Glance> {
        let mut v: Vec<Glance> = Vec::new();
        for j in &self.jobs {
            if j.state == super::JobState::Running {
                v.push(Glance {
                    name: j.label.clone(),
                    fraction: j.pct.clamp(0.0, 1.0),
                    speed: 0.0,
                    eta: None,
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

    /// Le tre scelte del passo 2: musica, video, o «Altro» (apre le opzioni complete).
    fn format_tiles(&mut self, ui: &mut egui::Ui) {
        use crate::config::Mode;
        let d = &self.dl;
        let audio_sub = if matches!(d.audio_format.as_str(), "flac" | "wav") {
            super::label_of(&super::AUDIO_FORMATS, &d.audio_format).to_string()
        } else {
            format!(
                "{}, {} kbps",
                super::label_of(&super::AUDIO_FORMATS, &d.audio_format),
                d.audio_bitrate
            )
        };
        let video_sub = d.video_container.to_uppercase();
        let mode = d.mode;
        let more = self.home.show_options;
        let gap = 10.0;
        let w = ((ui.available_width() - 2.0 * gap) / 3.0).max(120.0);
        let mut pick = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if tile(
                ui,
                w,
                mode == Mode::Audio && !more,
                tr!("Solo la musica", "Just the music"),
                &audio_sub,
            ) {
                pick = Some(0);
            }
            if tile(
                ui,
                w,
                mode == Mode::Video && !more,
                tr!("Il video", "The video"),
                &video_sub,
            ) {
                pick = Some(1);
            }
            if tile(
                ui,
                w,
                more,
                tr!("Altro", "Something else"),
                tr!("Scelgo io formato e qualità", "I choose format and quality"),
            ) {
                pick = Some(2);
            }
        });
        match pick {
            Some(0) => {
                self.dl.mode = Mode::Audio;
                self.home.show_options = false;
            }
            Some(1) => {
                self.dl.mode = Mode::Video;
                self.home.show_options = false;
            }
            Some(2) => self.home.show_options = !self.home.show_options,
            _ => {}
        }
    }

    fn kind_of(&self, line: &str) -> Kind {
        self.home.forced.unwrap_or_else(|| detect(line))
    }

    fn smart_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let field_id = ui.scope_id().with("smart_field");
        let lines = lines_of(&self.home.input);
        let kinds: Vec<Kind> = lines.iter().map(|l| self.kind_of(l)).collect();
        let has = |k: Kind| kinds.contains(&k);
        let (has_media, has_file, has_tor) =
            (has(Kind::Media), has(Kind::File), has(Kind::Torrent));
        let has_input = !lines.is_empty();
        // Ctrl+Invio scarica: va letto prima del campo di testo, che altrimenti lo userebbe
        let want_submit =
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));

        let mut paste = false;
        card(ui, |ui| {
            let mut label_id = None;
            ui.horizontal(|ui| {
                label_id = Some(step_title(
                    ui,
                    1,
                    tr!(
                        "Incolla un link o trascinalo qui",
                        "Paste a link or drop it here"
                    ),
                ));
                paste = ui.small_button(tr!("Incolla", "Paste")).clicked();
                if ui.small_button(tr!("Svuota", "Clear")).clicked() {
                    self.home.input.clear();
                }
                if ui
                    .small_button(tr!("Anteprima…", "Preview…"))
                    .on_hover_text(tr!(
                        "Titolo, durata e qualità di un video prima di scaricarlo",
                        "Title, length and quality of a video before downloading it"
                    ))
                    .clicked()
                {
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
                if ui
                    .small_button(tr!("Apri file .torrent…", "Open .torrent file…"))
                    .on_hover_text(tr!(
                        "Scegli uno o più file .torrent dal computer",
                        "Choose one or more .torrent files from your computer"
                    ))
                    .clicked()
                {
                    self.pick_torrent_files(ctx);
                }
            });
            let resp = ui.add(
                egui::TextEdit::multiline(&mut self.home.input)
                    .id(field_id)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text(tr!(
                        "Un link di YouTube o Spotify, l'indirizzo di un file o un link magnet. Uno per riga.",
                        "A YouTube or Spotify link, a file address or a magnet link. One per line."
                    )),
            );
            if super::shell::take_focus_request(ui.ctx()) {
                resp.request_focus();
            }
            paste_fallback(ui.ctx(), &resp);
            edit_menu(&resp, &mut self.home.input);
            if let Some(id) = label_id {
                resp.labelled_by(id);
            }

            // tipo riconosciuto + scelta manuale
            ui.horizontal_wrapped(|ui| {
                if has_input {
                    ui.label(
                        RichText::new(tr!("Riconosciuto:", "Detected:"))
                            .color(ui.visuals().weak_text_color()),
                    );
                    let mut shown = Vec::new();
                    for k in [Kind::Media, Kind::File, Kind::Torrent] {
                        let n = kinds.iter().filter(|x| **x == k).count();
                        if n > 0 {
                            shown.push((k, n));
                        }
                    }
                    for (k, n) in shown {
                        let (bg, fg) = k.colors();
                        egui::Frame::new()
                            .fill(bg)
                            .corner_radius(8)
                            .inner_margin(egui::Margin::symmetric(10, 3))
                            .show(ui, |ui| {
                                let text = if n > 1 {
                                    format!("{} ({n})", k.name())
                                } else {
                                    k.name().to_string()
                                };
                                ui.label(RichText::new(text).strong().color(fg));
                            });
                    }
                } else {
                    ui.label(
                        RichText::new(tr!(
                            "Dropall capisce da solo se è un video, un file o un torrent.",
                            "Dropall works out by itself whether it is a video, a file or a torrent."
                        ))
                        .color(ui.visuals().weak_text_color()),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let current = match self.home.forced {
                        None => tr!("Automatico", "Automatic"),
                        Some(k) => k.name(),
                    };
                    egui::ComboBox::from_id_salt("home_forced")
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.home.forced,
                                None,
                                tr!("Automatico", "Automatic"),
                            );
                            for k in [Kind::Media, Kind::File, Kind::Torrent] {
                                ui.selectable_value(&mut self.home.forced, Some(k), k.name());
                            }
                        });
                    ui.label(tr!("Tratta come", "Treat as"));
                });
            });

            // passo 2: cosa vuoi ottenere (solo per video e musica)
            if has_media {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    step_title(
                        ui,
                        2,
                        tr!("Cosa vuoi ottenere?", "What do you want to get?"),
                    );
                });
                self.format_tiles(ui);

                // passo 3: dove si salva
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    step_title(ui, 3, tr!("Dove lo salvo?", "Where do I save it?"));
                });
                ui.horizontal(|ui| {
                    if ui
                        .button(tr!("Cambia cartella…", "Change folder…"))
                        .clicked()
                    {
                        self.pick_folder(ctx);
                    }
                    ui.add(egui::Label::new(self.dl.out_dir.to_string_lossy()).truncate());
                });
                if lines.iter().any(|l| detect(l) == Kind::File) {
                    // quando iniziare (vale per i file)
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(tr!("Quando inizia?", "When does it start?")).strong(),
                        );
                        for w in When::ALL {
                            let sel = self.home.when == w;
                            let r = accent_toggle(
                                ui,
                                sel,
                                RichText::new(format!(" {} ", w.label())).size(15.0),
                            );
                            r.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::Role::RadioButton,
                                    true,
                                    sel,
                                    w.label(),
                                )
                            });
                            if r.clicked() {
                                self.home.when = w;
                            }
                        }
                    });
                }
            }

            // pulsante principale
            ui.add_space(10.0);
            let ready = self.tools.ytdlp.is_some() && !self.tools.busy;
            let media_blocked = has_media && !ready;
            let enabled = has_input && !media_blocked && self.cfg.terms_accepted;
            let label = if lines.len() > 1 {
                tr!(
                    format!("Scarica {} elementi", lines.len()),
                    format!("Download {} items", lines.len())
                )
            } else {
                tr!("Scarica", "Download").to_string()
            };
            ui.horizontal(|ui| {
                let (fill, text) = if enabled {
                    (ACCENT, ON_ACCENT)
                } else {
                    (DISABLED_FILL, DISABLED_TEXT)
                };
                let btn = egui::Button::new(RichText::new(&label).size(20.0).strong().color(text))
                    .fill(fill)
                    .min_size(egui::vec2(220.0, 48.0))
                    .sense(if enabled {
                        egui::Sense::click()
                    } else {
                        egui::Sense::hover()
                    });
                let r = ui.add(btn);
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, enabled, label.clone())
                });
                if r.clicked() || (want_submit && enabled) {
                    self.submit(ctx);
                }
                let weak_hint = ui.visuals().weak_text_color();
                if has_media && self.running {
                    ui.label(
                        RichText::new(tr!(
                            "Un elenco è già in corso: questo si aggiunge alla coda e parte dopo.",
                            "A list is already running: this one joins the queue and starts after it."
                        ))
                        .small()
                        .color(weak_hint),
                    );
                } else if has_input {
                    ui.label(
                        RichText::new(tr!(
                            "Fatto così? Premi il pulsante: il resto lo faccio io.",
                            "Happy with this? Press the button: I'll do the rest."
                        ))
                        .small()
                        .color(weak_hint),
                    );
                }
                if has_media || has_file || has_tor {
                    let more = if self.home.show_options {
                        tr!("Nascondi le altre opzioni", "Hide more options")
                    } else {
                        tr!("Altre opzioni", "More options")
                    };
                    if ui.small_button(more).clicked() {
                        self.home.show_options = !self.home.show_options;
                    }
                }
            });
            if has_file
                && lines.iter().zip(&kinds).any(|(l, k)| {
                    *k == Kind::File && !l.starts_with("http://") && !l.starts_with("https://")
                })
            {
                ui.label(
                    RichText::new(tr!(
                        "Gli indirizzi dei file devono iniziare con http:// o https://",
                        "File addresses must start with http:// or https://"
                    ))
                    .small()
                    .color(WARN),
                );
            }
        });
        if paste || std::mem::take(&mut self.ex.paste_pending) {
            ui.memory_mut(|m| m.request_focus(field_id));
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }

        // opzioni: solo quelle che servono ai tipi riconosciuti
        let all = self.home.show_options;
        if (has_media && all) || (all && !has_input) {
            ui.add_space(8.0);
            self.options_card(ui, ctx);
        }
        if has_file || (all && !has_input) {
            ui.add_space(8.0);
            self.file_options_card(ui, ctx);
        }
        if has_tor || (all && !has_input) {
            ui.add_space(8.0);
            self.torrent_folder_card(ui, ctx);
        }
    }

    /// Manda ogni riga al motore giusto.
    fn submit(&mut self, ctx: &egui::Context) {
        if !self.cfg.terms_accepted {
            return;
        }
        let lines = lines_of(&self.home.input);
        let (mut media, mut files, mut tor) = (Vec::new(), Vec::new(), Vec::new());
        for l in lines {
            match self.kind_of(&l) {
                Kind::Media => media.push(l),
                Kind::File => files.push(l),
                Kind::Torrent => tor.push(l),
            }
        }
        let mut leftover = String::new();
        if !tor.is_empty() {
            let dir = self.dl.torrent_dir.clone();
            self.add_torrent_inputs_in(tor, dir);
        }
        if !files.is_empty() {
            let queues = self.dm.snapshot().queues;
            if !queues.iter().any(|q| q.id == self.dm_ui.queue) {
                self.dm_ui.queue = queues.first().map(|q| q.id).unwrap_or(1);
            }
            // il limite del download conta solo se è diverso da quello generale
            let own = if self.dl.speed_limit_kbps == self.cfg.speed_limit_kbps {
                0
            } else {
                self.dl.speed_limit_kbps
            };
            let when = std::mem::take(&mut self.home.when);
            let queue = self.queue_for(when);
            // «Stasera» parte dall'orario; «Dopo gli altri» parte quando il resto è finito
            let n = self.queue_files(files.clone(), queue, own, when == When::Now);
            if n == 0 {
                // niente di valido: le righe restano nel campo per correggerle
                leftover = files.join("\n");
            }
        }
        if !media.is_empty() {
            self.input = media.join("\n");
            self.start_download(ctx);
        }
        self.home.input = leftover;
        // le opzioni cambiate valevano per questo download: si torna ai predefiniti
        self.dl = self.cfg.clone();
        self.home.show_options = false;
    }

    fn file_options_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.label(RichText::new(tr!("Opzioni per i file", "Options for files")).strong());
            egui::Grid::new("home_file_opts")
                .num_columns(2)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    ui.label(tr!("Salva in", "Save to"));
                    ui.horizontal(|ui| {
                        if ui
                            .button(tr!("Cambia cartella…", "Change folder…"))
                            .clicked()
                        {
                            let send = self.sender(ctx);
                            let start = self.dl.dm_dir.clone();
                            thread::spawn(move || {
                                if let Some(p) = rfd::FileDialog::new()
                                    .set_title(tr!(
                                        "Scegli la cartella di destinazione",
                                        "Choose the destination folder"
                                    ))
                                    .set_directory(start)
                                    .pick_folder()
                                {
                                    send(Msg::DmFolder(p));
                                }
                            });
                        }
                        ui.add(egui::Label::new(self.dl.dm_dir.to_string_lossy()).truncate());
                    });
                    ui.end_row();
                    ui.label(tr!("Connessioni", "Connections"));
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("home_conns")
                            .selected_text(self.dl.dm_connections.to_string())
                            .show_ui(ui, |ui| {
                                for c in CONNECTIONS {
                                    ui.selectable_value(
                                        &mut self.dl.dm_connections,
                                        c,
                                        c.to_string(),
                                    );
                                }
                            });
                        ui.label(
                            RichText::new(tr!(
                                "Più connessioni scaricano più in fretta se il server lo permette.",
                                "More connections download faster if the server allows it."
                            ))
                            .small()
                            .color(ui.visuals().weak_text_color()),
                        );
                    });
                    ui.end_row();
                });
            super::speed_row(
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

    fn torrent_folder_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.label(RichText::new(tr!("Opzioni per i torrent", "Options for torrents")).strong());
            ui.horizontal(|ui| {
                ui.label(tr!("Salva in", "Save to"));
                if ui
                    .button(tr!("Cambia cartella…", "Change folder…"))
                    .clicked()
                {
                    let send = self.sender(ctx);
                    let start = self.dl.torrent_dir.clone();
                    thread::spawn(move || {
                        if let Some(p) = rfd::FileDialog::new()
                            .set_title(tr!(
                                "Scegli la cartella di destinazione",
                                "Choose the destination folder"
                            ))
                            .set_directory(start)
                            .pick_folder()
                        {
                            send(Msg::TorFolder(p));
                        }
                    });
                }
                ui.add(egui::Label::new(self.dl.torrent_dir.to_string_lossy()).truncate());
            });
            self.defaults_hint(ui);
        });
    }

    /// Filtri e lista unica di tutti i download.
    fn list_section(&mut self, ui: &mut egui::Ui) {
        let snap = self.dm.snapshot();
        let tors = self.hub.snapshot();
        let dm_class = |s: State| match s {
            State::Done => Class::Done,
            State::Failed => Class::Failed,
            State::Queued => Class::Queued,
            _ => Class::Active,
        };
        let mut all: Vec<Class> = self
            .jobs
            .iter()
            .map(|j| super::job_class(j.state))
            .collect();
        all.extend(snap.items.iter().map(|i| dm_class(i.state)));
        all.extend(tors.iter().map(|t| tor_class(t.state)));
        all.extend(
            self.media_queue
                .iter()
                .flat_map(|(i, _)| i.iter().map(|_| Class::Queued)),
        );
        let count = |c: Class| all.iter().filter(|x| **x == c).count();
        let queued = count(Class::Queued);
        let (active, done, failed) = (
            count(Class::Active),
            count(Class::Done),
            count(Class::Failed),
        );

        if all.is_empty() {
            empty_state(
                ui,
                tr!("Ancora nessun download", "No downloads yet"),
                tr!(
                    "Incolla un link qui sopra: Dropall capisce da solo se è un video, un file o un torrent.",
                    "Paste a link above: Dropall works out by itself whether it is a video, a file or a torrent."
                ),
            );
            return;
        }

        let counts = [
            active + queued + done + failed,
            active,
            queued,
            done,
            failed,
        ];
        let mut avail = ui.available_width();
        let side = avail >= 860.0;
        let gap = 16.0;
        if side {
            // barra delle viste a sinistra
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(180.0, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(180.0);
                        self.views_panel(ui, counts, false);
                    },
                );
                ui.add_space(gap);
                let w = avail - 180.0 - gap;
                ui.allocate_ui_with_layout(
                    egui::vec2(w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(w);
                        self.list_columns(ui, &snap, &tors, (active, queued, done, failed), w);
                    },
                );
            });
            return;
        }
        self.views_panel(ui, counts, true);
        ui.add_space(8.0);
        avail = ui.available_width();
        self.list_columns(ui, &snap, &tors, (active, queued, done, failed), avail);
    }

    /// Elenco e dettaglio, affiancati se c'è posto.
    fn list_columns(
        &mut self,
        ui: &mut egui::Ui,
        snap: &crate::dm::Snapshot,
        tors: &[crate::torrent::TorrentItem],
        (active, queued, done, failed): (usize, usize, usize, usize),
        avail: f32,
    ) {
        let (snap, tors) = (snap.clone(), tors.to_vec());
        let wide = avail >= 700.0;
        let gap = 16.0;
        let left_w = if wide {
            (avail * 0.5).min(380.0)
        } else {
            avail
        };
        let right_w = if wide { avail - left_w - gap } else { avail };
        super::table::begin_list();
        super::table::set_mode(super::table::Mode::List);
        let detail = |this: &mut Self, ui: &mut egui::Ui| {
            super::table::set_mode(super::table::Mode::Detail);
            this.rows(ui, &snap, &tors, |_| true);
            super::table::set_mode(super::table::Mode::List);
        };
        if wide {
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(left_w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(left_w);
                        self.master_list(ui, &snap, &tors, (active, queued, done, failed));
                    },
                );
                ui.add_space(gap);
                if super::table::settle_selection() || list_keys(ui.ctx()) {
                    ui.ctx().request_repaint();
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(right_w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(right_w);
                        detail(self, ui);
                    },
                );
            });
        } else {
            self.master_list(ui, &snap, &tors, (active, queued, done, failed));
            if super::table::settle_selection() || list_keys(ui.ctx()) {
                ui.ctx().request_repaint();
            }
            ui.add_space(12.0);
            detail(self, ui);
        }
    }

    /// Viste: per stato e per tipo di file. In una finestra stretta diventano righe di pulsanti.
    fn views_panel(&mut self, ui: &mut egui::Ui, counts: [usize; 5], horizontal: bool) {
        let views = [
            (Filter::All, tr!("Tutti", "All"), counts[0]),
            (Filter::Active, tr!("In corso", "In progress"), counts[1]),
            (Filter::Queued, tr!("In coda", "Queued"), counts[2]),
            (Filter::Done, tr!("Completati", "Completed"), counts[3]),
            (Filter::Failed, tr!("Con errori", "With errors"), counts[4]),
        ];
        let body = |ui: &mut egui::Ui, this: &mut Self| {
            for (f, label, n) in views {
                let sel = this.home.filter == f;
                let r = accent_toggle(
                    ui,
                    sel,
                    RichText::new(format!(" {label} ({n}) ")).size(15.0),
                );
                r.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::RadioButton,
                        true,
                        sel,
                        format!("{label}, {n}"),
                    )
                });
                if r.clicked() {
                    this.home.filter = f;
                }
            }
            if !horizontal {
                // sezione chiusa: mostra solo il tipo scelto
                ui.add_space(10.0);
                let cur = this
                    .home
                    .kind_sel
                    .map(|t| t.label())
                    .unwrap_or(tr!("ogni tipo", "any type"));
                let open = this.home.types_open;
                let text = format!(
                    "{}: {} {}",
                    tr!("Tipo", "Type"),
                    cur,
                    if open { "−" } else { "+" }
                );
                let r = ui.add_sized(
                    [ui.available_width(), 34.0],
                    egui::Button::new(RichText::new(text).size(15.0)).truncate(),
                );
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        format!(
                            "{}: {}, {}",
                            tr!("Tipo di file", "File type"),
                            cur,
                            if open {
                                tr!("aperto", "expanded")
                            } else {
                                tr!("chiuso", "collapsed")
                            }
                        ),
                    )
                });
                if r.clicked() {
                    this.home.types_open = !open;
                }
                if !this.home.types_open {
                    return;
                }
            }
            let all_sel = this.home.kind_sel.is_none();
            if accent_toggle(
                ui,
                all_sel,
                RichText::new(tr!(" Ogni tipo ", " Any type ")).size(15.0),
            )
            .clicked()
            {
                this.home.kind_sel = None;
            }
            for t in super::table::TypeSel::ALL {
                let sel = this.home.kind_sel == Some(t);
                let r = accent_toggle(
                    ui,
                    sel,
                    RichText::new(format!(" {} ", t.label())).size(15.0),
                );
                r.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::RadioButton, true, sel, t.label())
                });
                if r.clicked() {
                    this.home.kind_sel = if sel { None } else { Some(t) };
                }
            }
        };
        if horizontal {
            ui.horizontal_wrapped(|ui| body(ui, self));
        } else {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                body(ui, self)
            });
        }
    }

    /// Colonna dell'elenco: un solo elenco, filtrato dalla vista scelta.
    fn master_list(
        &mut self,
        ui: &mut egui::Ui,
        snap: &crate::dm::Snapshot,
        tors: &[crate::torrent::TorrentItem],
        (active, queued, done, failed): (usize, usize, usize, usize),
    ) {
        // ricerca nell'elenco (Ctrl+F)
        ui.horizontal(|ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.ex.find)
                    .hint_text(tr!(
                        "Cerca nell'elenco (Ctrl+F)",
                        "Search the list (Ctrl+F)"
                    ))
                    .desired_width(260.0),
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
            if !self.ex.find.is_empty() && ui.button(tr!("Cancella", "Clear")).clicked() {
                self.ex.find.clear();
            }
        });
        super::table::set_filter(&self.ex.find);
        ui.add_space(6.0);
        let filter = self.home.filter;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(match filter {
                    Filter::All => tr!("Tutti i download", "All downloads"),
                    Filter::Active => tr!("In corso", "In progress"),
                    Filter::Queued => tr!("In coda", "Queued"),
                    Filter::Done => tr!("Completati", "Completed"),
                    Filter::Failed => tr!("Con errori", "With errors"),
                })
                .size(17.0)
                .strong(),
            );
            if active > 0 {
                ui.label(
                    RichText::new(tr!(
                        format!("{active} in corso"),
                        format!("{active} running")
                    ))
                    .size(14.0)
                    .color(super::ACCENT_TEXT),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if done + failed > 0
                    && ui
                        .button(tr!("Cancella cronologia…", "Clear history…"))
                        .clicked()
                {
                    self.ex.confirm_clear = true;
                }
            });
        });
        ui.label(
            RichText::new(tr!(
                "Puoi trascinare qui anche i file .torrent.",
                "You can also drag .torrent files here."
            ))
            .small()
            .color(ui.visuals().weak_text_color()),
        );
        ui.add_space(6.0);
        let in_view = match filter {
            Filter::All => active + done + failed,
            Filter::Active => active,
            Filter::Queued => queued,
            Filter::Done => done,
            Filter::Failed => failed,
        };
        super::table::set_type(self.home.kind_sel);
        if in_view == 0 {
            empty_state(
                ui,
                tr!("Niente qui", "Nothing here"),
                tr!(
                    "Cambia vista a sinistra per vedere gli altri download.",
                    "Change the view on the left to see the other downloads."
                ),
            );
        } else {
            super::table::table(ui, |ui| {
                if filter == Filter::All {
                    // un gruppo per stato, ognuno si apre e si chiude
                    let groups = [
                        (Class::Active, tr!("Sta scaricando", "Downloading"), active),
                        (Class::Queued, tr!("In coda", "Queued"), queued),
                        (Class::Done, tr!("Finiti", "Finished"), done),
                        (Class::Failed, tr!("Con errori", "With errors"), failed),
                    ];
                    for (i, (cls, title, n)) in groups.into_iter().enumerate() {
                        if n == 0 {
                            continue;
                        }
                        let open = !self.home.collapsed[i];
                        let label = format!("{} {title} · {n}", if open { "−" } else { "+" });
                        let r = ui.add_sized(
                            [ui.available_width(), 34.0],
                            egui::Button::new(RichText::new(label).strong().size(15.0))
                                .frame(false)
                                .fill(egui::Color32::TRANSPARENT),
                        );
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
                        if r.clicked() {
                            self.home.collapsed[i] = open;
                        }
                        if open {
                            self.rows(ui, snap, tors, |c| c == cls);
                        }
                    }
                } else {
                    self.rows(ui, snap, tors, |c| filter.accepts(c));
                }
            });
        }
    }

    /// Disegna i download che passano il filtro: prima video e musica, poi torrent, poi file.
    /// Restituisce quanti ne ha mostrati.
    fn rows(
        &mut self,
        ui: &mut egui::Ui,
        snap: &crate::dm::Snapshot,
        tors: &[crate::torrent::TorrentItem],
        wanted: impl Fn(Class) -> bool,
    ) -> usize {
        let mut shown = self
            .jobs
            .iter()
            .filter(|j| wanted(super::job_class(j.state)))
            .count();
        self.queue(ui, &wanted);
        if wanted(Class::Queued) {
            self.queued_rows(ui);
            shown += self.media_queue.iter().map(|(i, _)| i.len()).sum::<usize>();
        }
        for it in tors.iter().filter(|t| {
            wanted(match t.state {
                TState::Finished | TState::Seeding => Class::Done,
                TState::Error => Class::Failed,
                _ => Class::Active,
            })
        }) {
            shown += 1;
            self.torrent_row(ui, it);
        }
        // file, coda per coda (le frecce su/giù spostano dentro la propria coda)
        for q in &snap.queues {
            let mine: Vec<&crate::dm::Item> =
                snap.items.iter().filter(|i| i.queue == q.id).collect();
            let last = mine.len().saturating_sub(1);
            for (n, it) in mine.iter().enumerate() {
                let c = match it.state {
                    State::Done => Class::Done,
                    State::Failed => Class::Failed,
                    State::Queued => Class::Queued,
                    _ => Class::Active,
                };
                if wanted(c) {
                    shown += 1;
                    self.dm_row(ui, it, n == 0, n == last);
                }
            }
        }
        shown
    }
}

/// Colonna «Sta scaricando»: i primi tre download in corso, per dare un'occhiata senza scorrere.
pub(super) fn tor_class(s: TState) -> Class {
    match s {
        TState::Finished | TState::Seeding => Class::Done,
        TState::Error => Class::Failed,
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

fn glance_panel(ui: &mut egui::Ui, active: &[Glance]) {
    let total: f64 = active.iter().map(|g| g.speed).sum();
    ui.add(
        egui::Label::new(
            RichText::new(tr!(
                format!("Sta scaricando, {}", active.len()),
                format!("Downloading, {}", active.len())
            ))
            .size(17.0)
            .strong(),
        )
        .wrap(),
    );
    if total > 0.0 {
        ui.label(
            RichText::new(tr!(
                format!("{} in tutto", crate::dm::fmt_speed(total)),
                format!("{} in total", crate::dm::fmt_speed(total))
            ))
            .color(super::ACCENT_TEXT),
        );
    }
    ui.add_space(6.0);
    for g in active.iter().take(3) {
        egui::Frame::new()
            .stroke(egui::Stroke::new(1.0, super::LINE))
            .corner_radius(10)
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.add(egui::Label::new(RichText::new(&g.name).strong()).truncate());
                ui.label(RichText::new(g.line()).small().color(super::ACCENT_TEXT));
                ui.add(
                    egui::ProgressBar::new(g.fraction)
                        .desired_height(6.0)
                        .fill(ACCENT)
                        .corner_radius(3),
                );
            });
        ui.add_space(6.0);
    }
    if active.len() > 3 {
        ui.label(
            RichText::new(tr!(
                format!("E altri {} nella lista qui sotto.", active.len() - 3),
                format!("And {} more in the list below.", active.len() - 3)
            ))
            .small()
            .color(ui.visuals().weak_text_color()),
        );
    }
}

/// Titolo di un passo: cerchio arancione col numero e il testo. Restituisce l'id del testo.
fn step_title(ui: &mut egui::Ui, n: u8, text: &str) -> egui::Id {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 14.0, ACCENT);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        n.to_string(),
        egui::FontId::proportional(16.0),
        ON_ACCENT,
    );
    let r = ui.label(RichText::new(text).size(18.0).strong());
    r.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Heading,
            true,
            format!("{} {n}: {text}", tr!("Passo", "Step")),
        )
    });
    r.id
}

/// Una scelta a riquadro (titolo + riga di dettaglio). Restituisce true se è stata scelta ora.
fn tile(ui: &mut egui::Ui, width: f32, selected: bool, title: &str, sub: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 60.0), egui::Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::RadioButton,
            true,
            selected,
            format!("{title}, {sub}"),
        )
    });
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 12, Color32::from_rgb(28, 18, 9));
        p.rect_stroke(
            rect,
            12,
            egui::Stroke::new(2.0, ACCENT),
            egui::StrokeKind::Inside,
        );
    } else {
        let stroke = if resp.hovered() {
            egui::Stroke::new(1.0, ACCENT)
        } else {
            egui::Stroke::new(1.0, super::LINE)
        };
        p.rect_stroke(rect, 12, stroke, egui::StrokeKind::Inside);
    }
    if resp.has_focus() {
        p.rect_stroke(
            rect.expand(2.0),
            14,
            egui::Stroke::new(2.0, super::ACCENT_TEXT),
            egui::StrokeKind::Outside,
        );
    }
    {
        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(14.0, 9.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let ui = &mut ui;
        {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add(
                egui::Label::new(RichText::new(title).size(16.0).strong())
                    .truncate()
                    .selectable(false),
            );
            ui.add(
                egui::Label::new(RichText::new(sub).small().color(if selected {
                    super::ACCENT_TEXT
                } else {
                    ui.visuals().weak_text_color()
                }))
                .truncate()
                .selectable(false),
            );
        }
    }
    resp.clicked()
}

/// Frecce, Pagina su/giù, Inizio e Fine spostano la scelta nell'elenco
/// (solo se non si sta scrivendo in un campo).
fn list_keys(ctx: &egui::Context) -> bool {
    if ctx.egui_wants_keyboard_input() {
        return false;
    }
    use egui::{Key, Modifiers};
    let none = Modifiers::NONE;
    let step = ctx.input_mut(|i| {
        if i.consume_key(none, Key::ArrowDown) {
            Some(1)
        } else if i.consume_key(none, Key::ArrowUp) {
            Some(-1)
        } else if i.consume_key(none, Key::PageDown) {
            Some(8)
        } else if i.consume_key(none, Key::PageUp) {
            Some(-8)
        } else if i.consume_key(none, Key::Home) {
            Some(i32::MIN)
        } else if i.consume_key(none, Key::End) {
            Some(i32::MAX)
        } else {
            None
        }
    });
    step.is_some_and(super::table::step_selection)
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
