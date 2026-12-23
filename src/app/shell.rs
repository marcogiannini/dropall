// SPDX-License-Identifier: GPL-3.0-or-later
//! Barra laterale e pagine dell'app: Scarica, Code, Torrent e Impostazioni.
use super::home::Page;
use super::{card, selfupdate, App, ACCENT, LINE};
use crate::dm;
use crate::torrent::TState;
use crate::tr;
use eframe::egui::{self, Align, Color32, RichText};

/// Voce della barra laterale: la pagina scelta ha il filo arancione a sinistra.
fn nav_item(
    ui: &mut egui::Ui,
    selected: bool,
    label: &str,
    count: Option<usize>,
    key: usize,
) -> bool {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, selected, label));
    let resp = resp.on_hover_text(format!("Ctrl+{key}"));
    let weak = ui.visuals().weak_text_color();
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 9, Color32::from_rgb(40, 28, 20));
        p.rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())),
            egui::CornerRadius {
                nw: 9,
                sw: 9,
                ne: 0,
                se: 0,
            },
            ACCENT,
        );
    } else if resp.hovered() {
        p.rect_filled(rect, 9, Color32::from_rgb(30, 30, 30));
    }
    if resp.has_focus() {
        p.rect_stroke(
            rect,
            9,
            egui::Stroke::new(2.0, ACCENT),
            egui::StrokeKind::Inside,
        );
    }
    let color = if selected {
        Color32::from_rgb(242, 242, 242)
    } else {
        Color32::from_rgb(200, 200, 200)
    };
    let font = egui::FontId::proportional(15.5);
    p.text(
        rect.left_center() + egui::vec2(14.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        font.clone(),
        color,
    );
    if let Some(n) = count.filter(|n| *n > 0) {
        p.text(
            rect.right_center() - egui::vec2(12.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            n.to_string(),
            egui::FontId::proportional(13.0),
            weak,
        );
    }
    resp.clicked()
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

impl App {
    /// Cambia pagina e porta il focus all'inizio della nuova pagina.
    pub(super) fn go_to(&mut self, ctx: &egui::Context, page: Page) {
        if self.home.page != page {
            self.home.page = page;
            ask_focus(ctx);
        }
    }

    /// Ctrl+1…4 per le pagine.
    pub(super) fn page_shortcuts(&mut self, ctx: &egui::Context) {
        for (key, page) in [
            (egui::Key::Num1, Page::Download),
            (egui::Key::Num2, Page::Queues),
            (egui::Key::Num3, Page::Torrent),
            (egui::Key::Num4, Page::Settings),
        ] {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key)) {
                self.go_to(ctx, page);
            }
        }
    }

    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) {
        let snap = self.dm.snapshot();
        let tors = self.hub.snapshot();
        let down = snap.items.iter().map(|i| i.speed).sum::<f64>()
            + tors.iter().map(|t| t.down_rate as f64).sum::<f64>();
        let up = tors.iter().map(|t| t.up_rate as f64).sum::<f64>();
        // numeri accanto alle voci: quanti download ci sono ancora da fare (non le code, che esistono sempre)
        let files_todo = snap
            .items
            .iter()
            .filter(|i| {
                matches!(
                    i.state,
                    dm::State::Queued | dm::State::Downloading | dm::State::Paused
                )
            })
            .count();
        let torrents_todo = tors
            .iter()
            .filter(|t| !matches!(t.state, TState::Finished | TState::Error))
            .count();

        ui.horizontal(|ui| {
            ui.add(egui::Image::new((self.logo.id(), egui::vec2(34.0, 34.0))).alt_text("Dropall"));
            ui.label(RichText::new("Dropall").size(21.0).strong());
        });
        ui.add_space(18.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        for (n, (page, label, count)) in [
            (Page::Download, tr!("Scarica", "Download"), None),
            (Page::Queues, tr!("Code", "Queues"), Some(files_todo)),
            (Page::Torrent, "Torrent", Some(torrents_todo)),
            (Page::Settings, tr!("Impostazioni", "Settings"), None),
        ]
        .into_iter()
        .enumerate()
        {
            if nav_item(ui, self.home.page == page, label, count, n + 1) {
                self.go_to(ui.ctx(), page);
            }
        }

        ui.with_layout(egui::Layout::bottom_up(Align::Min), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Dropall {} · yt-dlp {}",
                    selfupdate::CURRENT,
                    self.tools.ytdlp.as_deref().unwrap_or("…")
                ))
                .small()
                .color(weak),
            );
            ui.add_space(6.0);
            for (label, v) in [
                (tr!("Upload", "Upload"), up),
                (tr!("Download", "Download"), down),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).small().color(weak));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(dm::fmt_speed(v)).small().strong());
                    });
                });
            }
            ui.add_space(8.0);
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().hline(
                rect.x_range(),
                rect.center().y,
                egui::Stroke::new(1.0, LINE),
            );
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
            tr!("Code dei file", "File queues"),
            tr!(
                "I nuovi file vanno nella coda selezionata. Ogni coda scarica un file dopo l'altro e si può pianificare.",
                "New files go to the selected queue. Each queue downloads one file after another and can be scheduled."
            ),
        );
        self.dm_queues(ui, &snap.queues, &snap.items);
    }

    pub(super) fn page_torrent(&mut self, ui: &mut egui::Ui) {
        page_title(
            ui,
            "Torrent",
            tr!(
                "Condivisione, limite di upload e lista di blocco degli indirizzi.",
                "Sharing, upload limit and the address block list."
            ),
        );
        self.torrent_options_card(ui);
    }

    pub(super) fn page_settings(&mut self, ui: &mut egui::Ui) {
        page_title(ui, tr!("Impostazioni", "Settings"), "");
        let ctx = ui.ctx().clone();
        self.folders_card(ui, &ctx);
        ui.add_space(8.0);
        self.media_defaults_card(ui);
        ui.add_space(8.0);
        self.dm_speed_card(ui);
        ui.add_space(8.0);
        self.general_card(ui, &ctx);
        ui.add_space(8.0);
        self.downloads_card(ui);
        ui.add_space(8.0);
        self.subscriptions_card(ui, &ctx.clone());
        ui.add_space(8.0);
        self.network_card(ui);
        ui.add_space(8.0);
        self.access_card(ui);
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
                egui::ComboBox::from_label(tr!(
                    "Annunci per lo screen reader",
                    "Screen reader announcements"
                ))
                .selected_text(names[self.cfg.sr_announce.min(2) as usize])
                .show_ui(ui, |ui| {
                    for (i, n) in names.iter().enumerate() {
                        ui.selectable_value(&mut self.cfg.sr_announce, i as u8, *n);
                    }
                });
            });
            ui.checkbox(
                &mut self.cfg.tray,
                tr!(
                    "Minimizza nell'area di notifica (i download continuano)",
                    "Minimize to the system tray (downloads keep going)"
                ),
            );
        });
        ui.add_space(8.0);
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
    }

    /// Promemoria sempre visibile in fondo a ogni pagina.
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
