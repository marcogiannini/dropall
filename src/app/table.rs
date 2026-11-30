// SPDX-License-Identifier: GPL-3.0-or-later
//! Elenco dei download a tabella: una riga per download, con colonne allineate
//! (nome, tipo, dimensione, velocità, stato) e, a destra, l'azione principale e il menu «Altro».
//! Una sottile linea arancione in fondo alla riga mostra l'avanzamento.
use super::home::Kind;
use super::{ACCENT, LINE, SIDE_BG};
use crate::tr;
use eframe::egui::{self, Align, Color32, Layout, RichText};

thread_local! {
    /// Nome del download di cui si stanno disegnando i comandi: i pulsanti ripetuti in ogni riga
    /// («Pausa», «Altro»…) lo aggiungono all'etichetta per chi usa uno screen reader.
    static ROW_NAME: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn row_label(action: &str) -> String {
    ROW_NAME.with(|n| {
        let n = n.borrow();
        if n.is_empty() {
            action.to_string()
        } else {
            format!("{action}: {n}")
        }
    })
}

const GAP: f32 = 10.0;
const PAD: i8 = 14;
const CELL_H: f32 = 40.0;

/// Cosa mostra una riga. I colori da soli non bastano: lo stato è sempre scritto a parole.
pub(super) struct Row {
    pub name: String,
    pub kind: Kind,
    pub size: String,
    pub speed: String,
    pub status: String,
    pub status_color: Color32,
    /// avanzamento da 0 a 1, se noto
    pub fraction: Option<f32>,
    /// seconda riga sotto il nome (errore, percorso, connessioni…)
    pub detail: String,
    pub detail_color: Option<Color32>,
}

/// Larghezze delle colonne fisse (0 = colonna nascosta perché la finestra è stretta).
struct Cols {
    kind: f32,
    size: f32,
    speed: f32,
    status: f32,
    actions: f32,
}

impl Cols {
    fn for_width(avail: f32) -> Self {
        Self {
            kind: if avail >= 640.0 { 84.0 } else { 0.0 },
            size: if avail >= 740.0 { 76.0 } else { 0.0 },
            speed: if avail >= 740.0 { 80.0 } else { 0.0 },
            status: 132.0,
            actions: 128.0,
        }
    }

    fn visible(&self) -> usize {
        [self.kind, self.size, self.speed, self.status, self.actions]
            .iter()
            .filter(|w| **w > 0.0)
            .count()
    }

    fn fixed(&self) -> f32 {
        self.kind + self.size + self.speed + self.status + self.actions
    }

    fn name_width(&self, avail: f32) -> f32 {
        (avail - self.fixed() - GAP * self.visible() as f32).max(90.0)
    }
}

fn cell<R>(
    ui: &mut egui::Ui,
    width: f32,
    layout: Layout,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    if width <= 0.0 {
        return None;
    }
    Some(
        ui.allocate_ui_with_layout(egui::vec2(width, CELL_H), layout, |ui| {
            ui.set_width(width);
            add(ui)
        })
        .inner,
    )
}

/// Contenitore della tabella: sfondo scuro, bordo sottile, angoli arrotondati.
pub(super) fn table(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(SIDE_BG)
        .stroke(egui::Stroke::new(1.0, LINE))
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add(ui);
        });
}

/// Titoli delle colonne.
pub(super) fn header(ui: &mut egui::Ui) {
    let weak = ui.visuals().weak_text_color();
    let r = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(PAD, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let avail = ui.available_width();
            let c = Cols::for_width(avail);
            let name_w = c.name_width(avail);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                let title = |t: &str| RichText::new(t).small().color(weak);
                let left = Layout::left_to_right(Align::Center);
                let right = Layout::right_to_left(Align::Center);
                let h = |ui: &mut egui::Ui, w: f32, l: Layout, t: &str| {
                    if w > 0.0 {
                        ui.allocate_ui_with_layout(egui::vec2(w, 16.0), l, |ui| {
                            ui.set_width(w);
                            ui.label(title(t));
                        });
                    }
                };
                h(ui, name_w, left, tr!("Nome", "Name"));
                h(ui, c.kind, left, tr!("Tipo", "Type"));
                h(ui, c.size, right, tr!("Dimensione", "Size"));
                h(ui, c.speed, right, tr!("Velocità", "Speed"));
                h(ui, c.status, left, tr!("Stato", "Status"));
            });
        });
    let rect = r.response.rect;
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, LINE),
    );
}

/// Una riga. `actions` disegna i comandi a destra, dall'ultimo al primo
/// (il layout va da destra a sinistra): di solito prima il menu «Altro», poi l'azione principale.
pub(super) fn row(ui: &mut egui::Ui, r: &Row, actions: impl FnOnce(&mut egui::Ui)) {
    let weak = ui.visuals().weak_text_color();
    let framed = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(PAD, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let avail = ui.available_width();
            let c = Cols::for_width(avail);
            let name_w = c.name_width(avail);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                cell(ui, name_w, Layout::top_down(Align::Min), |ui| {
                    // centra il blocco nella cella: una riga di testo alta circa 20, con il dettaglio 36
                    ui.add_space(if r.detail.is_empty() { 10.0 } else { 2.0 });
                    let l = ui.add(egui::Label::new(RichText::new(&r.name).strong()).truncate());
                    l.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Label,
                            true,
                            format!("{}: {}", r.name, r.status),
                        )
                    });
                    if !r.detail.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&r.detail)
                                    .small()
                                    .color(r.detail_color.unwrap_or(weak)),
                            )
                            .truncate(),
                        );
                    }
                });
                cell(ui, c.kind, Layout::left_to_right(Align::Center), |ui| {
                    ui.label(RichText::new(r.kind.short()).color(weak));
                });
                cell(ui, c.size, Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(&r.size).color(weak));
                });
                cell(ui, c.speed, Layout::right_to_left(Align::Center), |ui| {
                    ui.label(&r.speed);
                });
                cell(ui, c.status, Layout::left_to_right(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(&r.status).strong().color(r.status_color))
                            .truncate(),
                    );
                });
                ROW_NAME.with(|n| *n.borrow_mut() = r.name.clone());
                cell(ui, c.actions, Layout::right_to_left(Align::Center), actions);
                ROW_NAME.with(|n| n.borrow_mut().clear());
            });
        });
    let rect = framed.response.rect;
    let p = ui.painter();
    p.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, LINE),
    );
    if let Some(f) = r.fraction {
        let w = rect.width() * f.clamp(0.0, 1.0);
        if w > 0.5 {
            p.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(rect.left(), rect.bottom() - 3.0),
                    egui::vec2(w, 3.0),
                ),
                0,
                ACCENT,
            );
        }
    }
}

/// Pulsante principale di una riga: pieno e arancione quando è l'azione consigliata.
pub(super) fn primary(ui: &mut egui::Ui, label: &str, strong: bool) -> bool {
    let b = if strong {
        egui::Button::new(RichText::new(label).strong().color(super::ON_ACCENT)).fill(ACCENT)
    } else {
        egui::Button::new(label)
    };
    let r = ui.add(b.min_size(egui::vec2(0.0, 28.0)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, row_label(label)));
    r.clicked()
}

/// Menu «Altro» di una riga: letto come «Altro: nome del download».
pub(super) fn more_menu<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) {
    let label = row_label(tr!("Altro", "More"));
    let r = ui.menu_button(tr!("Altro", "More"), add);
    r.response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
}
