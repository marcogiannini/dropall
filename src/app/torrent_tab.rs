// SPDX-License-Identifier: GPL-3.0-or-later
//! Torrent: opzioni e funzioni per aprire file .torrent.
use super::{card, App, Msg};
use crate::tr;
use eframe::egui::{self, RichText};
use std::thread;

#[derive(Default)]
pub struct TorUi {
    pub notes: Vec<String>,
    pub up_val: u32,
}

impl App {
    /// Finestra "apri file": mostra i .torrent (e, come ripiego, tutti i file).
    pub(super) fn pick_torrent_files(&self, ctx: &egui::Context) {
        let send = self.sender(ctx);
        thread::spawn(move || {
            if let Some(files) = rfd::FileDialog::new()
                .set_title(tr!("Scegli i file .torrent", "Choose .torrent files"))
                .add_filter("Torrent", &["torrent", "TORRENT"])
                .add_filter(tr!("Tutti i file", "All files"), &["*"])
                .pick_files()
            {
                send(Msg::TorFiles(files));
            }
        });
    }

    pub(super) fn torrent_options_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            ui.label(RichText::new(tr!("Opzioni torrent", "Torrent options")).strong());
            if ui
                .checkbox(
                    &mut self.cfg.torrent_seed,
                    tr!(
                        "Continua a condividere (seed) dopo il download",
                        "Keep sharing (seeding) after the download"
                    ),
                )
                .changed()
            {
                self.hub.set_seed_after(self.cfg.torrent_seed);
            }
            if self.tor_ui.up_val == 0 {
                self.tor_ui.up_val = 512;
            }
            let before = self.cfg.torrent_up_kbps;
            let mut on = before > 0;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .checkbox(&mut on, tr!("Limita l'upload a", "Limit upload to"))
                    .changed()
                {
                    self.cfg.torrent_up_kbps = if on { self.tor_ui.up_val.max(1) } else { 0 };
                }
                ui.add_enabled_ui(on, |ui| {
                    let mut v = if on {
                        self.cfg.torrent_up_kbps
                    } else {
                        self.tor_ui.up_val
                    };
                    let r = ui.add(
                        egui::DragValue::new(&mut v)
                            .range(1..=10_000_000)
                            .speed(8)
                            .suffix(" KB/s"),
                    );
                    r.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::SpinButton,
                            true,
                            tr!(
                                "Limite di upload in KB al secondo",
                                "Upload limit in KB per second"
                            ),
                        )
                    });
                    if on && v != self.cfg.torrent_up_kbps {
                        self.cfg.torrent_up_kbps = v;
                    }
                });
            });
            if self.cfg.torrent_up_kbps > 0 {
                self.tor_ui.up_val = self.cfg.torrent_up_kbps;
            }
            if self.cfg.torrent_up_kbps != before {
                self.hub
                    .set_limits(self.cfg.speed_limit_kbps, self.cfg.torrent_up_kbps);
            }
            ui.label(
                RichText::new(tr!(
                    "Il limite di download è quello generale (nelle Impostazioni, «Limite di velocità») e vale anche per i torrent.",
                    "The download limit is the general one (Settings, “Speed limit”) and also applies to torrents."
                ))
                .small()
                .color(ui.visuals().weak_text_color()),
            );
            ui.separator();
            if ui
                .checkbox(
                    &mut self.cfg.blocklist_enabled,
                    tr!(
                        "Blocca gli indirizzi di una lista (PeerGuardian), aggiornata a ogni avvio",
                        "Block the addresses of a list (PeerGuardian), updated at every start"
                    ),
                )
                .changed()
            {
                let ctx = ui.ctx().clone();
                self.start_blocklist(&ctx);
            }
            ui.add_enabled_ui(self.cfg.blocklist_enabled, |ui| {
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.cfg.blocklist_url)
                            .hint_text(crate::blocklist::DEFAULT_URL)
                            .desired_width(ui.available_width() - 120.0),
                    );
                    r.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::TextInput,
                            true,
                            tr!(
                                "Indirizzo o percorso della lista di blocco, vuoto per quella predefinita",
                                "Address or path of the block list, empty for the default one"
                            ),
                        )
                    });
                    super::paste_fallback(ui.ctx(), &r);
                    super::edit_menu(&r, &mut self.cfg.blocklist_url);
                    let can = !self.blocklist_busy;
                    if ui
                        .add_enabled(can, egui::Button::new(tr!("Aggiorna ora", "Update now")))
                        .clicked()
                    {
                        let ctx = ui.ctx().clone();
                        self.start_blocklist(&ctx);
                    }
                });
            });
            if !self.blocklist_status.is_empty() {
                ui.label(
                    RichText::new(&self.blocklist_status)
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
            }
        });
    }
}
