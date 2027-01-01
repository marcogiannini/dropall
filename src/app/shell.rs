// SPDX-License-Identifier: GPL-3.0-or-later
//! Struttura della finestra: barra a sinistra, menu, barra di stato, code e impostazioni.
use super::extras_ui::Cmd;
use super::home::{Filter, Page, Section};
use super::icons::{self, Ico};
use super::list::{Act, Entry, TypeSel};
use super::{card, selfupdate, App, ACCENT, ACCENT_TEXT};
use crate::dm;
use crate::extras::AfterAll;
use crate::tr;
use eframe::egui::{self, Align, Color32, RichText};

/// Voce della barra laterale: quella scelta ha lo sfondo e il filo arancione a sinistra.
fn nav_item(
    ui: &mut egui::Ui,
    selected: bool,
    ico: Option<(Ico, Color32)>,
    label: &str,
    count: Option<usize>,
) -> bool {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Tab,
            true,
            selected,
            match count {
                Some(n) => format!("{label}, {n}"),
                None => label.to_string(),
            },
        )
    });
    let weak = ui.visuals().weak_text_color();
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 6, Color32::from_rgb(58, 40, 26));
        p.rect_filled(
            egui::Rect::from_min_size(
                rect.min + egui::vec2(0.0, 7.0),
                egui::vec2(3.0, rect.height() - 14.0),
            ),
            2,
            ACCENT,
        );
    } else if resp.hovered() {
        p.rect_filled(rect, 6, Color32::from_rgb(44, 44, 48));
    }
    if resp.has_focus() {
        p.rect_stroke(
            rect,
            6,
            egui::Stroke::new(2.0, ACCENT_TEXT),
            egui::StrokeKind::Inside,
        );
    }
    let mut x = rect.left() + 12.0;
    if let Some((i, col)) = ico {
        icons::draw(
            p,
            i,
            egui::Rect::from_center_size(
                egui::pos2(x + 8.0, rect.center().y),
                egui::vec2(17.0, 17.0),
            ),
            col,
        );
        x += 27.0;
    }
    p.text(
        egui::pos2(x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(15.0),
        if selected {
            Color32::WHITE
        } else {
            Color32::from_rgb(222, 222, 226)
        },
    );
    if let Some(n) = count.filter(|n| *n > 0) {
        p.text(
            rect.right_center() - egui::vec2(10.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            n.to_string(),
            egui::FontId::proportional(13.0),
            weak,
        );
    }
    resp.clicked()
}

fn nav_heading(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new(text)
                .size(12.5)
                .color(ui.visuals().weak_text_color()),
        );
    });
}

const FOCUS_KEY: &str = "focus_page_start";

/// Chiede che alla prossima disegnata il focus vada all'inizio della pagina.
pub(super) fn ask_focus(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::NULL.with(FOCUS_KEY), true));
}

/// `true` una sola volta dopo `ask_focus`.
pub(super) fn take_focus_request(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.remove_temp::<bool>(egui::Id::NULL.with(FOCUS_KEY)))
        .unwrap_or(false)
}

fn page_title(ui: &mut egui::Ui, title: &str, hint: &str) {
    // titolo di pagina vero e proprio: lo screen reader lo annuncia come intestazione
    let h = ui.add(
        egui::Label::new(RichText::new(title).size(22.0).strong())
            .sense(egui::Sense::focusable_noninteractive()),
    );
    // dopo un cambio di pagina il focus passa al titolo: chi usa la tastiera o uno screen reader
    // parte da lì e sente subito dove si trova
    if take_focus_request(ui.ctx()) {
        h.request_focus();
    }
    h.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, title));
    if !hint.is_empty() {
        ui.label(RichText::new(hint).color(ui.visuals().weak_text_color()));
    }
    ui.add_space(10.0);
}

const SECTIONS: [Section; 9] = [
    Section::General,
    Section::Folders,
    Section::Media,
    Section::Speed,
    Section::Torrent,
    Section::Subscriptions,
    Section::Network,
    Section::Look,
    Section::About,
];

fn section_label(s: Section) -> &'static str {
    match s {
        Section::General => tr!("Generali", "General"),
        Section::Folders => tr!("Cartelle", "Folders"),
        Section::Media => tr!("Video e musica", "Video & music"),
        Section::Speed => tr!("Download e velocità", "Downloads & speed"),
        Section::Torrent => "Torrent",
        Section::Subscriptions => tr!("Iscrizioni", "Subscriptions"),
        Section::Network => tr!("Rete e sistema", "Network & system"),
        Section::Look => tr!("Aspetto", "Look"),
        Section::About => tr!("Informazioni", "About"),
    }
}

impl App {
    /// Cambia pagina e porta il focus all'inizio della nuova pagina.
    pub(super) fn go_to(&mut self, ctx: &egui::Context, page: Page) {
        if self.home.page != page {
            self.home.page = page;
            ask_focus(ctx);
        }
    }

    pub(super) fn go_to_section(&mut self, ctx: &egui::Context, s: Section) {
        self.home.page = Page::Settings;
        self.home.section = s;
        ask_focus(ctx);
    }

    /// Ctrl+1, 2, 3 per le pagine e Ctrl+N per un nuovo download.
    pub(super) fn page_shortcuts(&mut self, ctx: &egui::Context) {
        for (key, page) in [
            (egui::Key::Num1, Page::Download),
            (egui::Key::Num2, Page::Queues),
            (egui::Key::Num3, Page::Settings),
        ] {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key)) {
                self.go_to(ctx, page);
            }
        }
        if !self.home.adding
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N))
        {
            self.open_add(ctx);
        }
    }

    /// Logo e, se c'è posto, nome del programma.
    pub(super) fn brand(&self, ui: &mut egui::Ui, name: bool) {
        ui.add(egui::Image::new((self.logo.id(), egui::vec2(40.0, 40.0))).alt_text("Dropall"));
        if name {
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(RichText::new("Dropall").size(21.0).strong()).selectable(false),
            );
        }
    }

    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui, all: &[Entry]) {
        ui.spacing_mut().item_spacing.y = 2.0;
        let ctx = ui.ctx().clone();
        if self.home.page != Page::Download {
            // nelle altre pagine non c'è la barra in alto: il marchio sta qui
            ui.horizontal(|ui| {
                ui.add_space(2.0);
                self.brand(ui, true);
            });
            ui.add_space(12.0);
        }
        if self.home.page == Page::Settings {
            if nav_item(
                ui,
                false,
                Some((Ico::Back, ACCENT_TEXT)),
                tr!("Torna ai download", "Back to downloads"),
                None,
            ) {
                self.go_to(&ctx, Page::Download);
            }
            ui.add_space(12.0);
            nav_heading(ui, tr!("Impostazioni", "Settings"));
            for s in SECTIONS {
                if nav_item(ui, self.home.section == s, None, section_label(s), None) {
                    self.go_to_section(&ctx, s);
                }
            }
            return;
        }
        egui::Panel::bottom("nav_bottom")
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let col = Color32::from_rgb(200, 200, 205);
                if nav_item(
                    ui,
                    self.home.page == Page::Queues,
                    Some((Ico::Clock, col)),
                    tr!("Code e orari", "Queues & schedule"),
                    None,
                ) {
                    self.go_to(&ctx, Page::Queues);
                }
                if nav_item(
                    ui,
                    false,
                    Some((Ico::Gear, col)),
                    tr!("Impostazioni", "Settings"),
                    None,
                ) {
                    self.go_to(&ctx, Page::Settings);
                }
            });
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let here = self.home.page == Page::Download;
                nav_heading(ui, tr!("Stato", "Status"));
                for (f, label) in [
                    (Filter::All, tr!("Tutti", "All")),
                    (Filter::Active, tr!("In corso", "Downloading")),
                    (Filter::Queued, tr!("In coda", "Queued")),
                    (Filter::Paused, tr!("In pausa", "Paused")),
                    (Filter::Done, tr!("Completati", "Completed")),
                    (Filter::Failed, tr!("Con errori", "With errors")),
                ] {
                    let n = all.iter().filter(|e| f.accepts(e.class)).count();
                    if nav_item(ui, here && self.home.filter == f, None, label, Some(n)) {
                        self.home.filter = f;
                        self.home.page = Page::Download;
                    }
                }
                ui.add_space(14.0);
                nav_heading(ui, tr!("Tipo di file", "File type"));
                for t in TypeSel::ALL {
                    let n = all.iter().filter(|e| t.matches(e.kind, &e.name)).count();
                    let sel = here && self.home.kind_sel == Some(t);
                    if nav_item(ui, sel, Some((t.icon(), t.color())), t.label(), Some(n)) {
                        // un secondo clic torna a tutti i tipi
                        self.home.kind_sel = (!sel).then_some(t);
                        self.home.page = Page::Download;
                    }
                }
            });
    }

    /// Tutti i comandi che non stanno nella barra in alto.
    pub(super) fn main_menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.set_min_width(250.0);
        let mut cmd = None;
        let item = |ui: &mut egui::Ui, label: &str| {
            let c = ui.button(label).clicked();
            if c {
                ui.close();
            }
            c
        };
        if item(ui, tr!("Aggiungi download…", "Add download…")) {
            self.open_add(&ctx);
        }
        if item(ui, tr!("Apri file .torrent…", "Open .torrent file…")) {
            self.pick_torrent_files(&ctx);
        }
        for (c, l) in [
            (
                Cmd::SiteFiles,
                tr!(
                    "Scarica i file di una pagina web…",
                    "Download the files on a web page…"
                ),
            ),
            (
                Cmd::Import,
                tr!("Importa un elenco di link…", "Import a list of links…"),
            ),
            (Cmd::Export, tr!("Esporta l'elenco…", "Export the list…")),
        ] {
            if item(ui, l) {
                cmd = Some(c);
            }
        }
        ui.separator();
        if item(ui, tr!("Riprendi tutti", "Resume all")) {
            self.act_all(&ctx, Act::Resume);
        }
        if item(ui, tr!("Pausa tutti", "Pause all")) {
            self.act_all(&ctx, Act::Pause);
        }
        if item(ui, tr!("Cancella cronologia…", "Clear history…")) {
            cmd = Some(Cmd::ClearHistory);
        }
        ui.menu_button(
            tr!("Quando finiscono tutti", "When all downloads finish"),
            |ui| {
                for a in AfterAll::ALL {
                    if ui.radio(self.ex.after_all == a, a.label()).clicked() {
                        self.set_after_all(a);
                        ui.close();
                    }
                }
            },
        );
        ui.separator();
        let mut show = !self.list.hide_details;
        if ui
            .checkbox(
                &mut show,
                tr!("Mostra i dettagli in basso", "Show the details below"),
            )
            .changed()
        {
            self.list.hide_details = !show;
        }
        ui.checkbox(
            &mut self.cfg.speed_widget,
            tr!("Finestrella della velocità", "Small speed window"),
        );
        ui.separator();
        if item(ui, tr!("Code e orari", "Queues & schedule")) {
            self.go_to(&ctx, Page::Queues);
        }
        if item(ui, tr!("Impostazioni", "Settings")) {
            self.go_to(&ctx, Page::Settings);
        }
        if item(ui, tr!("Scorciatoie da tastiera", "Keyboard shortcuts")) {
            cmd = Some(Cmd::Shortcuts);
        }
        if item(ui, tr!("Segnala un problema", "Report a problem")) {
            cmd = Some(Cmd::Report);
        }
        if item(ui, tr!("Informazioni su Dropall", "About Dropall")) {
            self.go_to_section(&ctx, Section::About);
        }
        if let Some(c) = cmd {
            self.run_cmd(&ctx, c);
        }
    }

    /// Riga in basso: velocità, limite e cosa succede alla fine.
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui, all: &[Entry]) {
        let ctx = ui.ctx().clone();
        let down: f64 = all.iter().map(|e| e.speed).sum();
        let up: f64 = self.hub.snapshot().iter().map(|t| t.up_rate as f64).sum();
        let active = all
            .iter()
            .filter(|e| e.class == super::home::Class::Active)
            .count();
        let weak = ui.visuals().weak_text_color();
        ui.horizontal_centered(|ui| {
            ui.label(
                RichText::new(format!("Download {}", dm::fmt_speed(down)))
                    .size(13.5)
                    .color(if down > 0.0 { ACCENT_TEXT } else { weak }),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("Upload {}", dm::fmt_speed(up)))
                    .size(13.5)
                    .color(weak),
            );
            ui.add_space(8.0);
            let eff = self.effective_limit();
            let text = if eff > 0 {
                tr!(
                    format!("Limite {}", dm::fmt_speed(eff as f64 * 1024.0)),
                    format!("Limit {}", dm::fmt_speed(eff as f64 * 1024.0))
                )
            } else {
                tr!("Nessun limite di velocità", "No speed limit").to_string()
            };
            let r = ui.menu_button(RichText::new(text).size(13.5), |ui| {
                ui.label(
                    RichText::new(tr!("Velocità massima", "Maximum speed"))
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
                let cur = self.cfg.speed_limit_kbps;
                for k in [0u32, 256, 512, 1024, 2048, 5120, 10240, 20480] {
                    let l = if k == 0 {
                        tr!("Nessun limite", "No limit").to_string()
                    } else {
                        dm::fmt_speed(k as f64 * 1024.0)
                    };
                    if ui.radio(cur == k, l).clicked() {
                        self.cfg.speed_limit_kbps = k;
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .button(tr!("Altro valore o a orari…", "Other value or schedule…"))
                    .clicked()
                {
                    self.go_to_section(&ctx, Section::Speed);
                    ui.close();
                }
            });
            r.response.on_hover_text(tr!(
                "Cambia il limite di velocità",
                "Change the speed limit"
            ));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Dropall {}", selfupdate::CURRENT))
                        .size(12.5)
                        .color(weak),
                );
                if self.ex.after_all != AfterAll::Nothing {
                    ui.label(
                        RichText::new(format!(
                            "{}: {}",
                            tr!("Alla fine", "At the end"),
                            self.ex.after_all.label()
                        ))
                        .size(13.5)
                        .color(ACCENT_TEXT),
                    );
                }
                if active > 0 {
                    ui.label(
                        RichText::new(tr!(
                            format!("{active} in corso"),
                            format!("{active} downloading")
                        ))
                        .size(13.5),
                    );
                }
            });
        });
    }

    /// Code dei file: ognuna scarica un file dopo l'altro e si può pianificare.
    pub(super) fn page_queues(&mut self, ui: &mut egui::Ui) {
        let snap = self.dm.snapshot();
        if !snap.queues.iter().any(|q| q.id == self.dm_ui.queue) {
            self.dm_ui.queue = snap.queues.first().map(|q| q.id).unwrap_or(1);
        }
        page_title(
            ui,
            tr!("Code e orari", "Queues & schedule"),
            tr!(
                "I nuovi file vanno nella coda scelta qui. Una coda può partire e fermarsi da sola agli orari che decidi.",
                "New files go to the queue chosen here. A queue can start and stop by itself at the times you set."
            ),
        );
        self.dm_queues(ui, &snap.queues, &snap.items);
    }

    /// Una sezione alla volta, scelta nella barra a sinistra.
    pub(super) fn page_settings(&mut self, ui: &mut egui::Ui) {
        let s = self.home.section;
        page_title(ui, section_label(s), "");
        let ctx = ui.ctx().clone();
        match s {
            Section::General => {
                self.general_card(ui, &ctx);
                ui.add_space(8.0);
                card(ui, |ui| {
                    ui.label(RichText::new(tr!("Avvisi e finestra", "Alerts and window")).strong());
                    ui.checkbox(
                        &mut self.cfg.notify_done,
                        tr!(
                            "Avvisami quando un download è finito",
                            "Notify me when a download is finished"
                        ),
                    );
                    ui.horizontal(|ui| {
                        let names = [
                            tr!("Spenti", "Off"),
                            tr!("Fine ed errori", "Finished and errors"),
                            tr!(
                                "Anche l'avanzamento (25%, 50%, 75%)",
                                "Also progress (25%, 50%, 75%)"
                            ),
                        ];
                        super::labeled(
                            ui,
                            tr!(
                                "Annunci per lo screen reader",
                                "Screen reader announcements"
                            ),
                            |ui, id| {
                                egui::ComboBox::from_id_salt(id)
                                    .selected_text(names[self.cfg.sr_announce.min(2) as usize])
                                    .show_ui(ui, |ui| {
                                        for (i, n) in names.iter().enumerate() {
                                            ui.selectable_value(
                                                &mut self.cfg.sr_announce,
                                                i as u8,
                                                *n,
                                            );
                                        }
                                    })
                                    .response
                            },
                        );
                    });
                    ui.checkbox(
                        &mut self.cfg.tray,
                        tr!(
                            "Minimizza nell'area di notifica (i download continuano)",
                            "Minimize to the system tray (downloads keep going)"
                        ),
                    );
                });
            }
            Section::Folders => self.folders_card(ui, &ctx),
            Section::Media => self.media_defaults_card(ui),
            Section::Speed => {
                self.dm_speed_card(ui);
                ui.add_space(8.0);
                self.downloads_card(ui);
            }
            Section::Torrent => self.torrent_options_card(ui),
            Section::Subscriptions => self.subscriptions_card(ui, &ctx),
            Section::Network => self.network_card(ui),
            Section::Look => self.access_card(ui),
            Section::About => self.about_section(ui),
        }
    }

    fn about_section(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.label(RichText::new(tr!("Strumenti", "Tools")).strong());
            let ok = |b: bool| if b { "ok" } else { tr!("manca", "missing") };
            ui.label(
                RichText::new(format!(
                    "Dropall {} · yt-dlp {} · ffmpeg {} · Deno {} · mp3rgain {} · libtorrent {}",
                    selfupdate::CURRENT,
                    self.tools.ytdlp.as_deref().unwrap_or("…"),
                    ok(self.tools.ffmpeg.is_some()),
                    ok(self.tools.deno.is_some()),
                    self.tools
                        .mp3rgain_version
                        .as_deref()
                        .unwrap_or(tr!("manca", "missing")),
                    crate::torrent::version(),
                ))
                .small()
                .color(weak),
            );
            if !self.blocklist_status.is_empty() {
                ui.label(RichText::new(&self.blocklist_status).small().color(weak));
            }
            if !self.update_status.is_empty() {
                ui.label(RichText::new(&self.update_status).small().color(weak));
            }
        });
        ui.add_space(8.0);
        card(ui, |ui| {
            ui.label(RichText::new(tr!("Informazioni", "About")).strong());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(tr!("Licenze e crediti", "Licenses & credits"))
                    .clicked()
                {
                    self.show_licenses = !self.show_licenses;
                }
                if ui.button(tr!("Novità", "What's new")).clicked() {
                    self.news_since.clear();
                    self.show_news = true;
                }
                if ui
                    .button(tr!("Avvertenze legali", "Legal notice"))
                    .clicked()
                {
                    self.show_legal = !self.show_legal;
                    self.legal_reminder = false;
                }
            });
        });
        ui.add_space(8.0);
        self.legal_line(ui);
        self.log_view(ui);
    }

    /// Promemoria sull'uso responsabile.
    pub(super) fn legal_line(&self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new(tr!(
                "Usa Dropall solo per contenuti che hai il diritto di scaricare e condividere. Sei tu il responsabile di ciò che scarichi: rispetta il diritto d'autore e i termini dei servizi.",
                "Use Dropall only for content you have the right to download and share. You are responsible for what you download: respect copyright and the services' terms."
            ))
            .small()
            .color(ui.visuals().weak_text_color()),
        );
    }
}
