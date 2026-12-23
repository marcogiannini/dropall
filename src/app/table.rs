// SPDX-License-Identifier: GPL-3.0-or-later
//! Elenco dei download «a bussola»: a sinistra una voce compatta per download (nome, stato,
//! sottile barra di avanzamento), a destra la scheda di dettaglio di quello scelto con velocità,
//! dimensione e comandi (azione principale e menu «Altro»).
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
    /// avanzamento di ogni connessione (solo file con più connessioni)
    pub parts: Vec<f32>,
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

/// Come si disegna una riga: voce compatta dell'elenco, oppure scheda di dettaglio.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    List,
    Detail,
}

thread_local! {
    /// testo cercato nell'elenco: le voci che non lo contengono non si disegnano
    static TYPE: std::cell::Cell<Option<TypeSel>> = const { std::cell::Cell::new(None) };
    static FILTER: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    static MODE: std::cell::Cell<Mode> = const { std::cell::Cell::new(Mode::List) };
    /// la voce scelta nell'elenco (tipo + nome)
    static SEL: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// le voci viste nell'ultimo disegno dell'elenco, per scegliere la prima se la scelta sparisce
    static KEYS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// dopo un tasto freccia la riga scelta va portata in vista
    static SCROLL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Tipo di download scelto nella barra laterale.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum TypeSel {
    Media,
    Documents,
    Archives,
    Programs,
    Images,
    Torrent,
}

impl TypeSel {
    pub(super) const ALL: [TypeSel; 6] = [
        TypeSel::Media,
        TypeSel::Documents,
        TypeSel::Archives,
        TypeSel::Programs,
        TypeSel::Images,
        TypeSel::Torrent,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            TypeSel::Media => crate::tr!("Video e musica", "Video & music"),
            TypeSel::Documents => crate::tr!("Documenti", "Documents"),
            TypeSel::Archives => crate::tr!("Compressi", "Compressed"),
            TypeSel::Programs => crate::tr!("Programmi", "Programs"),
            TypeSel::Images => crate::tr!("Immagini", "Images"),
            TypeSel::Torrent => "Torrent",
        }
    }

    pub(super) fn matches(self, kind: Kind, name: &str) -> bool {
        use crate::extras::{category_of, Category};
        let c = category_of(name);
        match self {
            TypeSel::Media => {
                kind == Kind::Media
                    || (kind == Kind::File && matches!(c, Category::Video | Category::Music))
            }
            TypeSel::Torrent => kind == Kind::Torrent,
            TypeSel::Documents => kind == Kind::File && c == Category::Documents,
            TypeSel::Archives => kind == Kind::File && c == Category::Archives,
            TypeSel::Programs => kind == Kind::File && c == Category::Programs,
            TypeSel::Images => kind == Kind::File && c == Category::Images,
        }
    }
}

pub(super) fn set_type(t: Option<TypeSel>) {
    TYPE.with(|c| c.set(t));
}

/// Riduce l'avanzamento delle connessioni a un massimo di `max` barre, facendo la media dei gruppi.
fn group_parts(parts: &[f32], max: usize) -> Vec<f32> {
    if parts.len() <= max || max == 0 {
        return parts.to_vec();
    }
    (0..max)
        .map(|i| {
            let a = i * parts.len() / max;
            let b = ((i + 1) * parts.len() / max).max(a + 1);
            parts[a..b].iter().sum::<f32>() / (b - a) as f32
        })
        .collect()
}

pub(super) fn set_filter(f: &str) {
    FILTER.with(|c| *c.borrow_mut() = f.trim().to_lowercase());
}

fn hidden_by_filter(name: &str) -> bool {
    FILTER.with(|c| {
        let f = c.borrow();
        !f.is_empty() && !name.to_lowercase().contains(f.as_str())
    })
}

pub(super) fn set_mode(m: Mode) {
    MODE.with(|c| c.set(m));
}

/// Da chiamare prima di disegnare l'elenco.
pub(super) fn begin_list() {
    KEYS.with(|k| k.borrow_mut().clear());
}

/// Da chiamare dopo l'elenco: se la voce scelta non c'è più, si sceglie la prima.
/// Restituisce true se la scelta è cambiata (serve ridisegnare).
pub(super) fn settle_selection() -> bool {
    KEYS.with(|k| {
        let k = k.borrow();
        SEL.with(|s| {
            let mut s = s.borrow_mut();
            if k.contains(&s) {
                return false;
            }
            let first = k.first().cloned().unwrap_or_default();
            let changed = *s != first;
            *s = first;
            changed
        })
    })
}

/// Sposta la scelta nell'elenco con la tastiera: `step` righe (negativo = su),
/// oppure all'inizio/alla fine con `i32::MIN` / `i32::MAX`. Restituisce true se è cambiata.
pub(super) fn step_selection(step: i32) -> bool {
    KEYS.with(|k| {
        let k = k.borrow();
        if k.is_empty() {
            return false;
        }
        SEL.with(|s| {
            let mut s = s.borrow_mut();
            let cur = k.iter().position(|x| *x == *s).unwrap_or(0) as i64;
            let next = match step {
                i32::MIN => 0,
                i32::MAX => k.len() as i64 - 1,
                d => (cur + d as i64).clamp(0, k.len() as i64 - 1),
            } as usize;
            let changed = k[next] != *s;
            if changed {
                *s = k[next].clone();
                SCROLL.with(|c| c.set(true));
            }
            changed
        })
    })
}

fn key_of(r: &Row) -> String {
    format!("{}\u{1}{}", r.kind.short(), r.name)
}

/// Una riga. `actions` disegna i comandi nella scheda di dettaglio, dall'ultimo al primo
/// (il layout va da destra a sinistra): di solito prima il menu «Altro», poi l'azione principale.
pub(super) fn row(ui: &mut egui::Ui, r: &Row, actions: impl FnOnce(&mut egui::Ui)) {
    let key = key_of(r);
    match MODE.with(|c| c.get()) {
        Mode::List => list_item(ui, r, key, actions),
        Mode::Detail => {
            if SEL.with(|s| *s.borrow() == key) {
                detail(ui, r, actions);
            }
        }
    }
}

/// Voce compatta: nome, stato e una sottile barra di avanzamento.
fn list_item(ui: &mut egui::Ui, r: &Row, key: String, actions: impl FnOnce(&mut egui::Ui)) {
    if hidden_by_filter(&r.name)
        || TYPE
            .with(|c| c.get())
            .is_some_and(|t| !t.matches(r.kind, &r.name))
    {
        return;
    }
    KEYS.with(|k| k.borrow_mut().push(key.clone()));
    let selected = SEL.with(|s| *s.borrow() == key);
    let weak = ui.visuals().weak_text_color();
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 54.0), egui::Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            true,
            selected,
            format!("{}: {}", r.name, r.status),
        )
    });
    if resp.clicked() || resp.secondary_clicked() {
        SEL.with(|s| *s.borrow_mut() = key);
    }
    if selected && SCROLL.with(|c| c.replace(false)) {
        resp.scroll_to_me(None);
    }
    // clic destro: gli stessi comandi della scheda di dettaglio
    resp.context_menu(|ui| actions(ui));
    let p = ui.painter();
    if selected {
        p.rect_filled(
            rect.shrink2(egui::vec2(2.0, 1.0)),
            8,
            Color32::from_rgb(28, 18, 9),
        );
        p.rect_stroke(
            rect.shrink2(egui::vec2(2.0, 1.0)),
            8,
            egui::Stroke::new(1.0, ACCENT),
            egui::StrokeKind::Inside,
        );
    } else if resp.hovered() {
        p.rect_filled(
            rect.shrink2(egui::vec2(2.0, 1.0)),
            8,
            Color32::from_rgb(24, 24, 24),
        );
    }
    if resp.has_focus() {
        p.rect_stroke(
            rect.shrink(1.0),
            8,
            egui::Stroke::new(2.0, super::ACCENT_TEXT),
            egui::StrokeKind::Inside,
        );
    }
    let inner = rect.shrink2(egui::vec2(12.0, 7.0));
    {
        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let ui = &mut ui;
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add(
            egui::Label::new(RichText::new(&r.name).strong())
                .truncate()
                .selectable(false),
        );
        let line = if r.kind.short().is_empty() {
            r.status.clone()
        } else {
            format!("{} · {}", r.kind.short(), r.status)
        };
        ui.add(
            egui::Label::new(
                RichText::new(line)
                    .small()
                    .color(if r.status_color == weak {
                        weak
                    } else {
                        r.status_color
                    }),
            )
            .truncate()
            .selectable(false),
        );
    }
    if let Some(f) = r.fraction {
        let w = (rect.width() - 24.0) * f.clamp(0.0, 1.0);
        if w > 0.5 {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 12.0, rect.bottom() - 6.0),
                    egui::vec2(w, 3.0),
                ),
                2,
                ACCENT,
            );
        }
    }
}

/// Scheda di dettaglio del download scelto, con i suoi comandi.
fn detail(ui: &mut egui::Ui, r: &Row, actions: impl FnOnce(&mut egui::Ui)) {
    let weak = ui.visuals().weak_text_color();
    egui::Frame::new()
        .fill(SIDE_BG)
        .stroke(egui::Stroke::new(1.0, LINE))
        .corner_radius(12)
        .inner_margin(egui::Margin::symmetric(22, 20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.label(RichText::new(r.kind.short()).color(super::ACCENT_TEXT));
            ui.add(egui::Label::new(RichText::new(&r.name).size(24.0).strong()).wrap());
            ui.label(
                RichText::new(&r.status)
                    .size(16.0)
                    .strong()
                    .color(r.status_color),
            );
            if let Some(f) = r.fraction {
                ui.add(
                    egui::ProgressBar::new(f.clamp(0.0, 1.0))
                        .desired_height(12.0)
                        .fill(ACCENT)
                        .corner_radius(6),
                );
            }
            if r.parts.len() > 1 {
                ui.label(
                    RichText::new(tr!("Connessioni", "Connections"))
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
                ui.horizontal(|ui| {
                    // al massimo tante barre quante ne entrano: le connessioni in più si raggruppano
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let room = ((ui.available_width() + 4.0) / 14.0).floor().max(1.0) as usize;
                    let bars = group_parts(&r.parts, room.min(24));
                    let n = bars.len() as f32;
                    let w = ((ui.available_width() - 4.0 * (n - 1.0)) / n).max(4.0);
                    for f in &bars {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(w, 30.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 3.0, LINE);
                        let mut fill = rect;
                        fill.min.y = rect.max.y - rect.height() * f.clamp(0.0, 1.0);
                        ui.painter().rect_filled(fill, 3.0, ACCENT);
                    }
                });
            }
            let tiles: Vec<(&str, &str)> = [
                (tr!("Velocità", "Speed"), r.speed.as_str()),
                (tr!("Dimensione", "Size"), r.size.as_str()),
            ]
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .collect();
            if !tiles.is_empty() {
                ui.horizontal(|ui| {
                    for (label, value) in tiles {
                        egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0, LINE))
                            .corner_radius(8)
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.set_min_width(110.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(RichText::new(label).small().color(weak));
                                    ui.label(RichText::new(value).size(18.0).strong());
                                });
                            });
                    }
                });
            }
            if !r.detail.is_empty() && r.detail != r.status {
                ui.add(
                    egui::Label::new(
                        RichText::new(&r.detail).color(r.detail_color.unwrap_or(weak)),
                    )
                    .wrap(),
                );
            }
            ui.add_space(4.0);
            ROW_NAME.with(|n| *n.borrow_mut() = r.name.clone());
            ui.with_layout(Layout::right_to_left(Align::Center), actions);
            ROW_NAME.with(|n| n.borrow_mut().clear());
        });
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

#[cfg(test)]
mod tests {
    use super::group_parts;

    #[test]
    fn many_connections_are_grouped_to_fit() {
        let p: Vec<f32> = (0..48).map(|i| i as f32 / 47.0).collect();
        let g = group_parts(&p, 20);
        assert_eq!(g.len(), 20);
        assert!(g.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(group_parts(&[0.5, 1.0], 20), vec![0.5, 1.0]);
    }
}
