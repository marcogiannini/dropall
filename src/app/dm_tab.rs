// SPDX-License-Identifier: GPL-3.0-or-later
//! Download manager: righe dei file, code, pianificazione e limite di velocità.
use super::{accent_toggle, card, open_folder, App, ACCENT, ERR, OK, ON_ACCENT, WARN};
use crate::dm::{self, Item, Queue, Schedule, State};
use crate::tr;
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;

pub(super) const CONNECTIONS: [u8; 5] = [1, 2, 4, 8, 16];
const SPEED_PRESETS: [u32; 4] = [256, 1024, 5 * 1024, 20 * 1024];

/// Stato dell'interfaccia che non va salvato.
pub struct DmUi {
    pub queue: u64,
    pub new_queue: String,
    pub rename: Option<(u64, String)>,
    /// ultimo valore del limite impostato (si ricorda quando lo si disattiva)
    pub limit_val: u32,
    pub confirm_delete_queue: bool,
}

impl DmUi {
    pub fn new(limit_kbps: u32) -> Self {
        Self {
            queue: 0,
            new_queue: String::new(),
            rename: None,
            limit_val: if limit_kbps > 0 { limit_kbps } else { 1024 },
            confirm_delete_queue: false,
        }
    }
}

fn state_text(s: State) -> &'static str {
    match s {
        State::Queued => tr!("In coda", "Queued"),
        State::Downloading => tr!("In corso", "Downloading"),
        State::Paused => tr!("In pausa", "Paused"),
        State::Done => tr!("Completato", "Completed"),
        State::Failed => tr!("Non riuscito", "Failed"),
    }
}

fn state_color(s: State, weak: Color32) -> Color32 {
    match s {
        State::Queued => weak,
        State::Downloading => super::ACCENT_TEXT,
        State::Paused => WARN,
        State::Done => OK,
        State::Failed => ERR,
    }
}

fn two_digits(v: f64, _: std::ops::RangeInclusive<usize>) -> String {
    format!("{:02}", v as u32)
}

impl App {
    pub(super) fn dm_speed_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            ui.label(RichText::new(tr!("Limite di velocità", "Speed limit")).strong());
            let mut on = self.cfg.speed_limit_kbps > 0;
            let before = self.cfg.speed_limit_kbps;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .checkbox(&mut on, tr!("Limita la velocità a", "Limit the speed to"))
                    .changed()
                {
                    self.cfg.speed_limit_kbps = if on { self.dm_ui.limit_val.max(1) } else { 0 };
                }
                ui.add_enabled_ui(on, |ui| {
                    let mut v = if on {
                        self.cfg.speed_limit_kbps
                    } else {
                        self.dm_ui.limit_val
                    };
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
                    if on && v != self.cfg.speed_limit_kbps {
                        self.cfg.speed_limit_kbps = v;
                    }
                    for p in SPEED_PRESETS {
                        let t = if p >= 1024 {
                            format!("{} MB/s", p / 1024)
                        } else {
                            format!("{p} KB/s")
                        };
                        if ui.small_button(t).clicked() {
                            self.cfg.speed_limit_kbps = p;
                        }
                    }
                });
            });
            if self.cfg.speed_limit_kbps > 0 {
                self.dm_ui.limit_val = self.cfg.speed_limit_kbps;
            }
            if self.cfg.speed_limit_kbps != before {
                self.dm.set_speed_limit_kbps(self.cfg.speed_limit_kbps);
            }
            ui.label(
                RichText::new(tr!(
                    "Vale per tutti i download di Dropall, video e musica compresi, così gli altri possono usare la rete. Per ogni download puoi scegliere un limite diverso quando lo avvii.",
                    "Applies to all Dropall downloads, including video and music, so others can use the network. You can pick a different limit for each download when you start it."
                ))
                .small()
                .color(ui.visuals().weak_text_color()),
            );
        });
    }

    pub(super) fn dm_queues(&mut self, ui: &mut egui::Ui, queues: &[Queue], items: &[Item]) {
        // schede delle code
        ui.horizontal_wrapped(|ui| {
            for q in queues {
                let selected = q.id == self.dm_ui.queue;
                let n = items
                    .iter()
                    .filter(|i| i.queue == q.id && i.state != State::Done)
                    .count();
                let mut text = format!("{} ({n})", q.name);
                if q.running {
                    text.push_str(&format!(" · {}", tr!("attiva", "running")));
                }
                let rt = RichText::new(text).size(15.0).color(if selected {
                    ON_ACCENT
                } else {
                    ui.visuals().text_color()
                });
                if accent_toggle(ui, selected, rt).clicked() {
                    self.dm_ui.queue = q.id;
                    self.dm_ui.rename = None;
                    self.dm_ui.confirm_delete_queue = false;
                }
            }
            // nuova coda
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.dm_ui.new_queue)
                    .hint_text(tr!("Nome della nuova coda", "New queue name"))
                    .desired_width(150.0),
            );
            super::paste_fallback(ui.ctx(), &r);
            super::edit_menu(&r, &mut self.dm_ui.new_queue);
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button(tr!("Crea coda", "Create queue")).clicked() || enter {
                let name = std::mem::take(&mut self.dm_ui.new_queue);
                self.dm_ui.queue = self.dm.add_queue(&name);
                self.dm_ui.rename = None;
            }
        });
        ui.add_space(4.0);
        let Some(q) = queues.iter().find(|q| q.id == self.dm_ui.queue).cloned() else {
            return;
        };

        card(ui, |ui| {
            // comandi della coda
            ui.horizontal_wrapped(|ui| {
                if q.running {
                    let b = egui::Button::new(
                        RichText::new(tr!("Ferma la coda", "Stop the queue")).strong(),
                    )
                    .min_size(egui::vec2(0.0, 30.0));
                    if ui.add(b).clicked() {
                        self.dm.stop_queue(q.id);
                    }
                    ui.spinner();
                } else {
                    let b = egui::Button::new(
                        RichText::new(tr!("Avvia la coda", "Start the queue"))
                            .strong()
                            .color(ON_ACCENT),
                    )
                    .fill(ACCENT)
                    .min_size(egui::vec2(0.0, 30.0));
                    if ui.add(b).clicked() {
                        self.dm.start_queue(q.id);
                    }
                }
                if ui
                    .button(tr!("Pulisci i completati", "Clear completed"))
                    .clicked()
                {
                    self.dm.clear_finished();
                }
                if ui.button(tr!("Rinomina", "Rename")).clicked() {
                    self.dm_ui.rename = Some((q.id, q.name.clone()));
                }
                if queues.len() > 1 {
                    if self.dm_ui.confirm_delete_queue {
                        if ui
                            .button(
                                RichText::new(tr!(
                                    "Conferma: elimina la coda",
                                    "Confirm: delete the queue"
                                ))
                                .color(ERR),
                            )
                            .clicked()
                        {
                            self.dm.remove_queue(q.id);
                            self.dm_ui.confirm_delete_queue = false;
                        }
                    } else if ui
                        .button(tr!("Elimina la coda", "Delete the queue"))
                        .clicked()
                    {
                        self.dm_ui.confirm_delete_queue = true;
                    }
                }
            });
            if let Some((id, buf)) = &mut self.dm_ui.rename {
                if *id == q.id {
                    let mut done = false;
                    ui.horizontal(|ui| {
                        let r = ui.add(egui::TextEdit::singleline(buf).desired_width(220.0));
                        r.request_focus();
                        if ui.button("OK").clicked()
                            || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        {
                            done = true;
                        }
                    });
                    if done {
                        let name = buf.clone();
                        self.dm.rename_queue(q.id, &name);
                        self.dm_ui.rename = None;
                    }
                }
            }
            if q.running {
                ui.label(
                    RichText::new(tr!(
                        "I file vengono scaricati uno dopo l'altro, nell'ordine dell'elenco.",
                        "Files are downloaded one after the other, in list order."
                    ))
                    .small()
                    .color(ui.visuals().weak_text_color()),
                );
            }
            ui.add_space(4.0);
            self.dm_schedule(ui, &q);
        });
    }

    fn dm_schedule(&mut self, ui: &mut egui::Ui, q: &Queue) {
        let mut s: Schedule = q.schedule.clone();
        ui.collapsing(
            tr!("Pianificazione della coda", "Queue scheduler"),
            |ui| {
                ui.checkbox(
                    &mut s.enabled,
                    tr!(
                        "Avvia e ferma questa coda da sola",
                        "Start and stop this queue automatically"
                    ),
                );
                ui.add_enabled_ui(s.enabled, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(tr!("Avvia alle", "Start at"));
                        time_edit(ui, "start", &mut s.start_min);
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut s.stop_enabled, tr!("Ferma alle", "Stop at"));
                        ui.add_enabled_ui(s.stop_enabled, |ui| {
                            time_edit(ui, "stop", &mut s.stop_min);
                        });
                    });
                    ui.label(tr!("Nei giorni", "On days"));
                    ui.horizontal_wrapped(|ui| {
                        let names = [
                            tr!("Lun", "Mon"),
                            tr!("Mar", "Tue"),
                            tr!("Mer", "Wed"),
                            tr!("Gio", "Thu"),
                            tr!("Ven", "Fri"),
                            tr!("Sab", "Sat"),
                            tr!("Dom", "Sun"),
                        ];
                        for (i, name) in names.iter().enumerate() {
                            let on = s.days[i];
                            let rt = RichText::new(*name).color(if on {
                                ON_ACCENT
                            } else {
                                ui.visuals().text_color()
                            });
                            if accent_toggle(ui, on, rt).clicked() {
                                s.days[i] = !on;
                            }
                        }
                    });
                    if s.enabled && s.stop_enabled && s.stop_min <= s.start_min {
                        let msg = if s.stop_min == s.start_min {
                            tr!(
                                "Inizio e fine coincidono: la coda non partirà.",
                                "Start and stop are the same: the queue will not start."
                            )
                        } else {
                            tr!(
                                "L'orario di fine è prima di quello di inizio: la coda resta attiva oltre la mezzanotte, fino all'ora di fine del giorno dopo.",
                                "The stop time is before the start time: the queue stays active past midnight, until the stop time of the next day."
                            )
                        };
                        ui.label(RichText::new(msg).small().color(WARN));
                    }
                });
                ui.label(
                    RichText::new(tr!(
                        "Dropall deve essere aperto all'orario previsto. Se all'apertura l'orario è già dentro l'intervallo, la coda parte subito.",
                        "Dropall must be open at the scheduled time. If the time is already inside the window when the app opens, the queue starts right away."
                    ))
                    .small()
                    .color(ui.visuals().weak_text_color()),
                );
            },
        );
        if s != q.schedule {
            self.dm.set_schedule(q.id, s);
        }
    }

    pub(super) fn dm_row(&mut self, ui: &mut egui::Ui, it: &Item, first: bool, last: bool) {
        let weak = ui.visuals().weak_text_color();
        let pct = (it.fraction() * 100.0).floor() as u32;
        let has_progress = matches!(it.state, State::Downloading | State::Paused | State::Queued)
            && it.total.is_some()
            && it.downloaded > 0;
        let status = match it.state {
            State::Downloading if has_progress => match it.eta_secs() {
                Some(e) if it.speed > 0.0 => tr!(
                    format!("{pct}%, ancora {}", dm::fmt_hms(e)),
                    format!("{pct}%, {} left", dm::fmt_hms(e))
                ),
                _ => format!("{pct}%"),
            },
            State::Paused if has_progress => {
                format!("{}, {pct}%", state_text(it.state))
            }
            s => state_text(s).to_string(),
        };
        let mut detail = String::new();
        let mut detail_color = None;
        if it.state == State::Failed && !it.error.is_empty() {
            detail = it.error.clone();
            detail_color = Some(ERR);
        } else if it.state == State::Done {
            if let Some(p) = &it.final_path {
                detail = p.to_string_lossy().into_owned();
            }
        } else if it.state == State::Downloading && it.total.is_some() && !it.resumable {
            detail = tr!(
                "Una sola connessione: il server non supporta le ripartenze",
                "Single connection: the server does not support resuming"
            )
            .into();
        }
        let row = super::table::Row {
            name: it.file_name.clone(),
            kind: super::home::Kind::File,
            size: match it.total {
                Some(t) => dm::fmt_size(t),
                None if it.downloaded > 0 => dm::fmt_size(it.downloaded),
                None => String::new(),
            },
            speed: if it.state == State::Downloading && it.speed > 0.0 {
                dm::fmt_speed(it.speed)
            } else {
                String::new()
            },
            status,
            status_color: state_color(it.state, weak),
            fraction: has_progress.then(|| it.fraction()),
            detail,
            detail_color,
            parts: if it.state == State::Downloading && it.segs.len() > 1 {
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
        };
        let id = it.id;
        super::table::row(ui, &row, |ui| {
            super::table::more_menu(ui, |ui| {
                if it.state != State::Done {
                    if ui
                        .add_enabled(!first, egui::Button::new(tr!("Sposta su", "Move up")))
                        .clicked()
                    {
                        self.dm.move_item(id, true);
                    }
                    if ui
                        .add_enabled(!last, egui::Button::new(tr!("Sposta giù", "Move down")))
                        .clicked()
                    {
                        self.dm.move_item(id, false);
                    }
                }
                if it.state == State::Done {
                    if let Some(p) = it.final_path.clone() {
                        if ui
                            .button(tr!(
                                "Controlla il file (SHA-256)…",
                                "Check the file (SHA-256)…"
                            ))
                            .clicked()
                        {
                            self.open_verify(p);
                            ui.close();
                        }
                    }
                }
                if ui.button(tr!("Apri cartella", "Open folder")).clicked() {
                    let dir: PathBuf = it
                        .final_path
                        .as_ref()
                        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                        .unwrap_or_else(|| it.dir.clone());
                    open_folder(&dir);
                }
                let label = if it.state == State::Done {
                    tr!("Rimuovi dall'elenco", "Remove from list")
                } else {
                    tr!("Annulla e rimuovi", "Cancel and remove")
                };
                if ui.button(label).clicked() {
                    self.dm.remove(id, false);
                }
            });
            match it.state {
                State::Downloading | State::Queued => {
                    if super::table::primary(ui, tr!("Pausa", "Pause"), false) {
                        self.dm.pause(id);
                    }
                }
                State::Paused => {
                    if super::table::primary(ui, tr!("Riprendi", "Resume"), false) {
                        self.dm.resume(id);
                    }
                }
                State::Failed => {
                    if super::table::primary(ui, tr!("Riprova", "Retry"), true) {
                        self.dm.resume(id);
                    }
                }
                State::Done => {}
            }
        });
    }
}

pub(super) fn time_edit(ui: &mut egui::Ui, id: &str, minutes: &mut u16) {
    let mut h = (*minutes / 60) as u32;
    let mut m = (*minutes % 60) as u32;
    ui.push_id(id, |ui| {
        let rh = ui.add(
            egui::DragValue::new(&mut h)
                .range(0..=23)
                .custom_formatter(two_digits),
        );
        rh.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::SpinButton, true, tr!("ore", "hours"))
        });
        ui.label(":");
        let rm = ui.add(
            egui::DragValue::new(&mut m)
                .range(0..=59)
                .custom_formatter(two_digits),
        );
        rm.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::SpinButton, true, tr!("minuti", "minutes"))
        });
    });
    *minutes = (h * 60 + m) as u16;
}
