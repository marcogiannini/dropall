// SPDX-License-Identifier: GPL-3.0-or-later
//! Torrent: righe dell'elenco, opzioni e funzioni per aprire file .torrent.
use super::{card, open_folder, App, Msg, ERR, OK, WARN};
use crate::dm::{fmt_hms, fmt_size, fmt_speed};
use crate::torrent::{TState, TorrentItem};
use crate::tr;
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;
use std::thread;

#[derive(Default)]
pub struct TorUi {
    /// info-hash del torrent per cui si sta confermando "elimina con i file"
    pub confirm_delete: Option<String>,
    pub notes: Vec<String>,
    pub up_val: u32,
}

fn state_text(s: TState) -> &'static str {
    match s {
        TState::Checking => tr!("Controllo file", "Checking files"),
        TState::Metadata => tr!("Ricerca informazioni", "Fetching info"),
        TState::Downloading => tr!("In corso", "Downloading"),
        TState::Finished => tr!("Completato", "Completed"),
        TState::Seeding => tr!("Completato · in condivisione", "Completed · seeding"),
        TState::Paused => tr!("In pausa", "Paused"),
        TState::Error => tr!("Errore", "Error"),
    }
}

fn state_color(s: TState, weak: Color32) -> Color32 {
    match s {
        TState::Checking | TState::Metadata => weak,
        TState::Downloading => super::ACCENT_TEXT,
        TState::Finished | TState::Seeding => OK,
        TState::Paused => WARN,
        TState::Error => ERR,
    }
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

    pub(super) fn torrent_row(&mut self, ui: &mut egui::Ui, it: &TorrentItem) {
        let weak = ui.visuals().weak_text_color();
        let name = if it.name.is_empty() {
            it.hash.clone()
        } else {
            it.name.clone()
        };
        let known = it.has_metadata && it.total > 0;
        let pct = (it.fraction() * 100.0).floor() as u32;
        let status = match it.state {
            TState::Downloading if known => match it.eta_secs() {
                Some(e) => tr!(
                    format!("{pct}%, ancora {}", fmt_hms(e)),
                    format!("{pct}%, {} left", fmt_hms(e))
                ),
                None => format!("{pct}%"),
            },
            TState::Paused if known => format!("{}, {pct}%", state_text(it.state)),
            _ if it.needs_choice => tr!("Scegli i file", "Choose the files").to_string(),
            s => state_text(s).to_string(),
        };
        let mut parts: Vec<String> = Vec::new();
        if it.state == TState::Error && !it.error.is_empty() {
            parts.push(it.error.clone());
        } else {
            if it.up_rate > 0 {
                parts.push(format!("upload {}", fmt_speed(it.up_rate as f64)));
            }
            if it.state != TState::Paused && it.state != TState::Error {
                parts.push(tr!(
                    format!("{} connessioni, {} seed", it.peers, it.seeds),
                    format!("{} peers, {} seeds", it.peers, it.seeds)
                ));
            }
            parts.push(it.save_path.clone());
        }
        let row = super::table::Row {
            name,
            kind: super::home::Kind::Torrent,
            size: if known {
                fmt_size(it.total)
            } else {
                String::new()
            },
            speed: if it.state == TState::Downloading {
                fmt_speed(it.down_rate as f64)
            } else {
                String::new()
            },
            status,
            status_color: state_color(it.state, weak),
            fraction: known.then(|| it.fraction()),
            detail: parts.join(" · "),
            detail_color: (it.state == TState::Error).then_some(ERR),
            parts: Vec::new(),
        };
        super::table::row(ui, &row, |ui| {
            super::table::more_menu(ui, |ui| {
                if ui.button(tr!("Apri cartella", "Open folder")).clicked() {
                    open_folder(&PathBuf::from(&it.save_path));
                }
                if ui
                    .button(tr!("Rimuovi dall'elenco", "Remove from list"))
                    .clicked()
                {
                    self.hub.remove(&it.hash, false);
                }
                if self.tor_ui.confirm_delete.as_deref() == Some(&it.hash) {
                    if ui
                        .button(
                            RichText::new(tr!(
                                "Conferma: elimina anche i file",
                                "Confirm: delete files too"
                            ))
                            .color(ERR),
                        )
                        .clicked()
                    {
                        self.hub.remove(&it.hash, true);
                        self.tor_ui.confirm_delete = None;
                    }
                } else if ui
                    .button(tr!("Elimina con i file…", "Delete with files…"))
                    .clicked()
                {
                    // il menu si chiude: riaprendolo compare la conferma
                    self.tor_ui.confirm_delete = Some(it.hash.clone());
                }
            });
            if it.needs_choice {
                if super::table::primary(ui, tr!("Scegli i file…", "Choose files…"), true) {
                    self.open_torrent_files(&it.hash, &it.name);
                }
                return;
            }
            match it.state {
                TState::Paused | TState::Error => {
                    let (l, strong) = if it.state == TState::Error {
                        (tr!("Riprova", "Retry"), true)
                    } else {
                        (tr!("Riprendi", "Resume"), false)
                    };
                    if super::table::primary(ui, l, strong) {
                        self.hub.resume(&it.hash);
                    }
                }
                TState::Finished => {
                    if super::table::primary(ui, tr!("Condividi", "Seed"), false) {
                        self.hub.resume(&it.hash);
                    }
                }
                _ => {
                    let l = if it.state == TState::Seeding {
                        tr!("Smetti", "Stop")
                    } else {
                        tr!("Pausa", "Pause")
                    };
                    if super::table::primary(ui, l, false) {
                        self.hub.pause(&it.hash);
                    }
                }
            }
        });
    }
}
