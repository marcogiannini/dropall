// SPDX-License-Identifier: GPL-3.0-or-later
//! Finestra «Aggiungi download»: il link, solo le scelte che servono per quel tipo di link e il
//! pulsante Scarica.
use super::dm_tab::CONNECTIONS;
use super::home::{detect, lines_of, Kind, Page, When};
use super::{
    edit_menu, paste_fallback, App, Msg, ACCENT, DISABLED_FILL, DISABLED_TEXT, ON_ACCENT, WARN,
};
use crate::config::Mode;
use crate::extras;
use crate::tr;
use eframe::egui::{self, RichText};
use std::path::PathBuf;
use std::thread;

/// Larghezza delle etichette a sinistra, per allineare i comandi.
const LABEL_W: f32 = 104.0;

fn field<R>(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(LABEL_W, 30.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(LABEL_W);
                ui.label(RichText::new(label).color(ui.visuals().weak_text_color()));
            },
        );
        add(ui)
    })
    .inner
}

impl App {
    /// Apre la finestra; se negli appunti c'è un link lo trova già scritto.
    pub(super) fn open_add(&mut self, ctx: &egui::Context) {
        if self.home.input.trim().is_empty() {
            if let Ok(t) = arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                // un link già in elenco non si ripropone
                let known: Vec<String> = self.entries().into_iter().map(|e| e.url).collect();
                let mut lines = lines_of(&t);
                lines.retain(|l| !known.contains(l));
                if !lines.is_empty() && lines.iter().all(|l| extras::looks_like_link(l)) {
                    self.home.input = lines.join("\n");
                }
            }
        }
        self.show_add(ctx);
    }

    fn show_add(&mut self, ctx: &egui::Context) {
        self.home.page = Page::Download;
        self.home.adding = true;
        self.home.fresh = true;
        ctx.request_repaint();
    }

    /// Apre la finestra con questi link aggiunti a quelli già scritti.
    pub(super) fn offer_links(&mut self, ctx: &egui::Context, text: &str) {
        let mut lines = lines_of(&self.home.input);
        for l in lines_of(text) {
            if !lines.contains(&l) {
                lines.push(l);
            }
        }
        self.home.input = lines.join("\n");
        self.show_add(ctx);
    }

    fn kind_of(&self, line: &str) -> Kind {
        self.home.forced.unwrap_or_else(|| detect(line))
    }

    fn close_add(&mut self) {
        self.home.adding = false;
        self.home.input.clear();
        self.home.forced = None;
        self.home.show_options = false;
        self.home.when = When::Now;
        self.dl = self.cfg.clone();
    }

    /// Cartella di destinazione con il pulsante per cambiarla.
    fn folder_field(&self, ui: &mut egui::Ui, label: &str, kind: Kind) {
        let dir: PathBuf = match kind {
            Kind::Media => self.dl.out_dir.clone(),
            Kind::File => self.dl.dm_dir.clone(),
            Kind::Torrent => self.dl.torrent_dir.clone(),
        };
        field(ui, label, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let b = ui.button(tr!("Sfoglia…", "Browse…"));
                b.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        format!("{label}: {}", tr!("sfoglia", "browse")),
                    )
                });
                if b.clicked() {
                    let send = self.sender(ui.ctx());
                    let start = dir.clone();
                    thread::spawn(move || {
                        if let Some(p) = rfd::FileDialog::new()
                            .set_title(tr!(
                                "Scegli la cartella di destinazione",
                                "Choose the destination folder"
                            ))
                            .set_directory(start)
                            .pick_folder()
                        {
                            send(match kind {
                                Kind::Media => Msg::Folder(p),
                                Kind::File => Msg::DmFolder(p),
                                Kind::Torrent => Msg::TorFolder(p),
                            });
                        }
                    });
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(dir.to_string_lossy()).truncate());
                });
            });
        });
    }

    pub(super) fn add_window(&mut self, ctx: &egui::Context) {
        if !self.home.adding {
            return;
        }
        let lines = lines_of(&self.home.input);
        let kinds: Vec<Kind> = lines.iter().map(|l| self.kind_of(l)).collect();
        let has = |k: Kind| kinds.contains(&k);
        let (media, file, torrent) = (has(Kind::Media), has(Kind::File), has(Kind::Torrent));
        let mixed = [media, file, torrent].iter().filter(|x| **x).count() > 1;
        // Ctrl+Invio scarica: va letto prima del campo di testo, che altrimenti lo userebbe
        let want_submit =
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
        let mut close = false;
        let mut submit = false;
        let mut preview = false;
        let max_h = (ctx.content_rect().height() - 60.0).max(300.0);

        let resp = super::modal(ctx, "add_download").show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 60.0).min(640.0));
            ui.spacing_mut().item_spacing.y = 9.0;
            let title = ui.label(
                RichText::new(tr!("Aggiungi download", "Add download"))
                    .size(20.0)
                    .strong(),
            );
            title.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Heading,
                    true,
                    tr!("Aggiungi download", "Add download"),
                )
            });
            egui::ScrollArea::vertical()
                .max_height(max_h - 130.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let label = ui
                        .horizontal(|ui| {
                            let l = ui.label(tr!("Link, uno per riga", "Links, one per line"));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .button(tr!(
                                            "Apri file .torrent…",
                                            "Open .torrent file…"
                                        ))
                                        .clicked()
                                    {
                                        self.pick_torrent_files(ctx);
                                        close = true;
                                    }
                                    if ui.button(tr!("Incolla", "Paste")).clicked() {
                                        self.ex.paste_pending = true;
                                    }
                                },
                            );
                            l.id
                        })
                        .inner;
                    let id = egui::Id::unique("add_links");
                    let r = ui.add(
                        egui::TextEdit::multiline(&mut self.home.input)
                            .id(id)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY)
                            .hint_text(tr!(
                                "https://…  oppure  magnet:?…",
                                "https://…  or  magnet:?…"
                            )),
                    );
                    if std::mem::take(&mut self.home.fresh) {
                        r.request_focus();
                    }
                    paste_fallback(ui.ctx(), &r);
                    edit_menu(&r, &mut self.home.input);
                    r.labelled_by(label);
                    if std::mem::take(&mut self.ex.paste_pending) {
                        ui.memory_mut(|m| m.request_focus(id));
                        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                    }
                    if lines.is_empty() {
                        ui.label(
                            RichText::new(tr!(
                                "Va bene un video o una playlist di YouTube, un link di Spotify, l'indirizzo di un file o un link magnet: il tipo si riconosce da solo.",
                                "A YouTube video or playlist, a Spotify link, a file address or a magnet link: the type is detected automatically."
                            ))
                            .small()
                            .color(ui.visuals().weak_text_color()),
                        );
                        return;
                    }

                    field(ui, tr!("Tipo", "Type"), |ui| {
                        for k in [Kind::Media, Kind::File, Kind::Torrent] {
                            let n = kinds.iter().filter(|x| **x == k).count();
                            if n == 0 {
                                continue;
                            }
                            let (bg, fg) = k.colors();
                            egui::Frame::new()
                                .fill(bg)
                                .corner_radius(8)
                                .inner_margin(egui::Margin::symmetric(10, 3))
                                .show(ui, |ui| {
                                    let t = if n > 1 {
                                        format!("{} ({n})", k.name())
                                    } else {
                                        k.name().to_string()
                                    };
                                    ui.label(RichText::new(t).strong().color(fg));
                                });
                        }
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                let r = egui::ComboBox::from_id_salt("add_forced")
                                    .selected_text(match self.home.forced {
                                        None => tr!("Riconosciuto da solo", "Detected"),
                                        Some(k) => k.name(),
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.home.forced,
                                            None,
                                            tr!("Riconosciuto da solo", "Detected"),
                                        );
                                        for k in [Kind::Media, Kind::File, Kind::Torrent] {
                                            ui.selectable_value(
                                                &mut self.home.forced,
                                                Some(k),
                                                k.name(),
                                            );
                                        }
                                    });
                                r.response.on_hover_text(tr!(
                                    "Se il tipo riconosciuto è sbagliato, sceglilo qui",
                                    "If the detected type is wrong, choose it here"
                                ));
                            },
                        );
                    });

                    if media {
                        self.media_fields(ui);
                    }
                    for (k, on) in [
                        (Kind::Media, media),
                        (Kind::File, file),
                        (Kind::Torrent, torrent),
                    ] {
                        if on {
                            let l = if mixed { k.name() } else { tr!("Salva in", "Save to") };
                            self.folder_field(ui, l, k);
                        }
                    }
                    if file {
                        self.file_fields(ui);
                        if lines
                            .iter()
                            .zip(&kinds)
                            .any(|(l, k)| *k == Kind::File && !is_web(l))
                        {
                            ui.label(
                                RichText::new(tr!(
                                    "Gli indirizzi dei file devono iniziare con http:// o https://",
                                    "File addresses must start with http:// or https://"
                                ))
                                .color(WARN),
                            );
                        }
                    }
                    if media || file {
                        let more = if self.home.show_options {
                            tr!("Meno opzioni", "Fewer options")
                        } else {
                            tr!("Altre opzioni…", "More options…")
                        };
                        ui.horizontal(|ui| {
                            if ui.button(more).clicked() {
                                self.home.show_options = !self.home.show_options;
                            }
                            if media && ui.button(tr!("Anteprima…", "Preview…")).clicked()
                            {
                                preview = true;
                            }
                        });
                        if self.home.show_options {
                            self.more_fields(ui, media, file);
                        }
                    }
                });

            ui.add_space(4.0);
            let ready = self.tools.ytdlp.is_some() && !self.tools.busy;
            let blocked = if media && !ready {
                Some(tr!(
                    "Sto preparando gli strumenti per i video: un attimo ancora.",
                    "Getting the video tools ready: one moment."
                ))
            } else if !self.cfg.terms_accepted {
                Some(tr!(
                    "Prima leggi e accetta le avvertenze legali.",
                    "Read and accept the legal notice first."
                ))
            } else {
                None
            };
            if let Some(b) = blocked {
                ui.label(RichText::new(b).color(WARN));
            }
            ui.label(
                RichText::new(tr!(
                    "Scarica solo contenuti che hai il diritto di scaricare: ne sei tu il responsabile.",
                    "Only download content you have the right to download: you are responsible for it."
                ))
                .small()
                .color(ui.visuals().weak_text_color()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let on = !lines.is_empty() && blocked.is_none();
                let label = if lines.len() > 1 {
                    tr!(
                        format!("Scarica {} link", lines.len()),
                        format!("Download {} links", lines.len())
                    )
                } else {
                    tr!("Scarica", "Download").to_string()
                };
                let (fill, text) = if on {
                    (ACCENT, ON_ACCENT)
                } else {
                    (DISABLED_FILL, DISABLED_TEXT)
                };
                let r = ui.add(
                    egui::Button::new(RichText::new(&label).size(16.5).strong().color(text))
                        .fill(fill)
                        .min_size(egui::vec2(130.0, 38.0))
                        .sense(if on {
                            egui::Sense::click()
                        } else {
                            egui::Sense::hover()
                        }),
                );
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, on, label.clone())
                });
                submit = on && (r.clicked() || want_submit);
                if ui
                    .add(
                        egui::Button::new(tr!("Annulla", "Cancel"))
                            .min_size(egui::vec2(90.0, 38.0)),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
        });
        // Esc chiude; un clic fuori no, per non perdere i link per sbaglio
        let esc = resp.is_top_modal
            && !resp.any_popup_open
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if submit {
            self.submit(ctx);
        } else if preview {
            let url = lines
                .iter()
                .zip(&kinds)
                .find(|(_, k)| **k == Kind::Media)
                .map(|(l, _)| l.clone())
                .unwrap_or_default();
            self.home.adding = false;
            self.open_preview(url);
        } else if close || esc {
            self.close_add();
        }
    }

    /// Video o solo audio, formato e qualità: le tre cose che si cambiano più spesso.
    fn media_fields(&mut self, ui: &mut egui::Ui) {
        field(ui, tr!("Scarica", "Get"), |ui| {
            for (m, l) in [
                (Mode::Video, "Video"),
                (Mode::Audio, tr!("Solo audio", "Audio only")),
            ] {
                let sel = self.dl.mode == m;
                if super::choice(ui, sel, l) {
                    self.dl.mode = m;
                }
            }
        });
        field(ui, tr!("Formato", "Format"), |ui| {
            super::format_combos(ui, &mut self.dl, "add");
        });
    }

    fn file_fields(&mut self, ui: &mut egui::Ui) {
        field(ui, tr!("Inizia", "Start"), |ui| {
            for w in When::ALL {
                let sel = self.home.when == w;
                if super::choice(ui, sel, w.label()) {
                    self.home.when = w;
                }
            }
        });
    }

    fn more_fields(&mut self, ui: &mut egui::Ui, media: bool, file: bool) {
        ui.separator();
        if media {
            super::media_extras(ui, &mut self.dl);
        }
        if file {
            field(ui, tr!("Connessioni", "Connections"), |ui| {
                egui::ComboBox::from_id_salt("add_conns")
                    .selected_text(self.dl.dm_connections.to_string())
                    .show_ui(ui, |ui| {
                        for c in CONNECTIONS {
                            ui.selectable_value(&mut self.dl.dm_connections, c, c.to_string());
                        }
                    });
            });
        }
        super::speed_row(
            ui,
            &mut self.dl.speed_limit_kbps,
            tr!(
                "Limita la velocità di questo download a",
                "Limit this download's speed to"
            ),
        );
        ui.label(
            RichText::new(tr!(
                "Queste scelte valgono solo per questo download. I valori di partenza si cambiano nelle Impostazioni.",
                "These choices apply to this download only. Change the defaults in the Settings."
            ))
            .small()
            .color(ui.visuals().weak_text_color()),
        );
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
        self.home.adding = !leftover.is_empty();
        self.home.input = leftover;
        // le opzioni cambiate valevano per questo download: si torna ai predefiniti
        self.dl = self.cfg.clone();
        self.home.show_options = false;
        self.home.forced = None;
    }
}

fn is_web(l: &str) -> bool {
    l.starts_with("http://") || l.starts_with("https://")
}
