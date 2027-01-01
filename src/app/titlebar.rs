//! Barra del titolo disegnata da Dropall, nello stile del sistema in uso:
//! Windows, macOS e, su Linux, KDE, GNOME, Cinnamon, XFCE e COSMIC.
//! Segue il tema chiaro/scuro del sistema. Dalle impostazioni si può tornare
//! alla barra nativa (`title_bar = "system"`).

use super::App;
use crate::config::Config;
use crate::tr;
use eframe::egui::{
    self, viewport::ResizeDirection, Color32, CornerRadius, CursorIcon, Pos2, Rect, Role, Sense,
    Stroke, Vec2, ViewportCommand, WidgetInfo,
};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Windows,
    Mac,
    Gnome,
    Kde,
    Cinnamon,
    Xfce,
    Cosmic,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Btn {
    Min,
    Max,
    Close,
}

const STYLES: [(&str, &str); 7] = [
    ("windows", "Windows"),
    ("macos", "macOS"),
    ("gnome", "GNOME"),
    ("kde", "KDE Plasma"),
    ("cinnamon", "Cinnamon"),
    ("xfce", "XFCE"),
    ("cosmic", "COSMIC"),
];

/// Riconosce il desktop da `XDG_CURRENT_DESKTOP` (es. "ubuntu:GNOME", "X-Cinnamon").
pub fn style_from_desktop(desktop: &str) -> Style {
    let d = desktop.to_lowercase();
    if d.contains("kde") || d.contains("plasma") {
        Style::Kde
    } else if d.contains("cinnamon") {
        Style::Cinnamon
    } else if d.contains("xfce") {
        Style::Xfce
    } else if d.contains("cosmic") || d.contains("pop") {
        Style::Cosmic
    } else {
        Style::Gnome
    }
}

pub fn detect() -> Style {
    if cfg!(windows) {
        Style::Windows
    } else if cfg!(target_os = "macos") {
        Style::Mac
    } else {
        style_from_desktop(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default())
    }
}

fn resolve(choice: &str) -> Style {
    match choice {
        "windows" => Style::Windows,
        "macos" => Style::Mac,
        "gnome" => Style::Gnome,
        "kde" => Style::Kde,
        "cinnamon" => Style::Cinnamon,
        "xfce" => Style::Xfce,
        "cosmic" => Style::Cosmic,
        _ => detect(),
    }
}

fn height(s: Style) -> f32 {
    match s {
        Style::Windows => 32.0,
        Style::Mac => 30.0,
        Style::Gnome => 40.0,
        Style::Kde => 30.0,
        Style::Cinnamon => 30.0,
        Style::Xfce => 28.0,
        Style::Cosmic => 38.0,
    }
}

/// (sfondo, testo, passaggio del mouse, bordo)
fn palette(s: Style, dark: bool) -> (Color32, Color32, Color32, Color32) {
    let c = Color32::from_rgb;
    let (bg, fg) = match (s, dark) {
        (Style::Windows, true) => (c(32, 32, 32), c(255, 255, 255)),
        (Style::Windows, false) => (c(243, 243, 243), c(26, 26, 26)),
        (Style::Mac, true) => (c(48, 48, 50), c(235, 235, 245)),
        (Style::Mac, false) => (c(236, 236, 236), c(40, 40, 40)),
        (Style::Gnome, true) => (c(48, 48, 48), c(255, 255, 255)),
        (Style::Gnome, false) => (c(235, 235, 235), c(46, 52, 54)),
        (Style::Kde, true) => (c(49, 54, 59), c(239, 240, 241)),
        (Style::Kde, false) => (c(227, 229, 231), c(35, 38, 41)),
        (Style::Cinnamon, true) => (c(47, 47, 47), c(220, 220, 220)),
        (Style::Cinnamon, false) => (c(222, 222, 222), c(60, 60, 60)),
        (Style::Xfce, true) => (c(43, 43, 43), c(230, 230, 230)),
        (Style::Xfce, false) => (c(225, 225, 225), c(40, 40, 40)),
        (Style::Cosmic, true) => (c(27, 27, 27), c(236, 236, 236)),
        (Style::Cosmic, false) => (c(240, 240, 240), c(30, 30, 30)),
    };
    let hover = if dark {
        Color32::from_white_alpha(28)
    } else {
        Color32::from_black_alpha(26)
    };
    let border = if dark {
        Color32::from_white_alpha(40)
    } else {
        Color32::from_black_alpha(60)
    };
    (bg, fg, hover, border)
}

/// 0 = barra nativa, 1 = barra di Dropall: serve a mandare il comando solo quando cambia.
static DECO: AtomicU8 = AtomicU8::new(2);

impl App {
    /// Disegna la barra del titolo (se attiva) e gestisce il ridimensionamento dai bordi.
    pub(super) fn title_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let custom = self.cfg.title_bar != "system";
        let want = custom as u8;
        let prev = DECO.swap(want, Ordering::Relaxed);
        // al primo giro la finestra è già stata creata come serve (main.rs)
        if prev != want && (prev != 2 || !custom) {
            ctx.send_viewport_cmd(ViewportCommand::Decorations(!custom));
        }
        if !custom {
            return;
        }
        let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        if fullscreen {
            return;
        }
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let style = resolve(&self.cfg.title_style);
        let dark = ctx
            .system_theme()
            .map(|t| t == egui::Theme::Dark)
            .unwrap_or(true);
        let (bg, fg, hover, border) = palette(style, dark);
        let h = height(style);

        egui::Panel::top("titlebar")
            .exact_size(h)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(bg))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                let drag = ui.interact(rect, ui.scope_id().with("drag"), Sense::click_and_drag());
                if drag.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                }
                let painter = ui.painter().clone();
                // pulsanti
                let order: [Btn; 3] = if style == Style::Mac {
                    [Btn::Close, Btn::Min, Btn::Max]
                } else {
                    [Btn::Min, Btn::Max, Btn::Close]
                };
                let (bw, bh, gap) = match style {
                    Style::Windows => (46.0, h, 0.0),
                    Style::Mac => (12.0, 12.0, 8.0),
                    Style::Gnome => (26.0, 26.0, 8.0),
                    Style::Kde => (20.0, 20.0, 6.0),
                    Style::Cinnamon => (24.0, 20.0, 4.0),
                    Style::Xfce => (22.0, 20.0, 3.0),
                    Style::Cosmic => (26.0, 26.0, 8.0),
                };
                let total = 3.0 * bw + 2.0 * gap;
                let margin = match style {
                    Style::Windows => 0.0,
                    Style::Mac => 12.0,
                    _ => 10.0,
                };
                let x0 = if style == Style::Mac {
                    rect.left() + margin
                } else {
                    rect.right() - margin - total
                };
                let mut used_left = rect.left();
                let mut used_right = rect.right();
                for (n, b) in order.iter().enumerate() {
                    let x = x0 + n as f32 * (bw + gap);
                    let br = Rect::from_min_size(
                        Pos2::new(x, rect.center().y - bh / 2.0),
                        Vec2::new(bw, bh),
                    );
                    let label = match b {
                        Btn::Min => tr!("Riduci a icona", "Minimize"),
                        Btn::Max if maximized => tr!("Ripristina", "Restore"),
                        Btn::Max => tr!("Ingrandisci", "Maximize"),
                        Btn::Close => tr!("Chiudi", "Close"),
                    };
                    let r = ui.interact(br, ui.scope_id().with(label), Sense::click());
                    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
                    let hov = r.hovered();
                    draw_button(&painter, style, *b, br, hov, maximized, fg, hover);
                    if r.clicked() {
                        match b {
                            Btn::Min => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                            Btn::Max => {
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized))
                            }
                            Btn::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
                        }
                    }
                    if style == Style::Mac {
                        used_left = br.right() + 12.0;
                    } else {
                        used_right = x0 - 8.0;
                    }
                }
                // titolo
                let font = egui::FontId::proportional(13.0);
                let (pos, align) = match style {
                    Style::Windows | Style::Cinnamon => (
                        Pos2::new(rect.left() + 12.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                    ),
                    _ => (
                        Pos2::new(
                            ((used_left + used_right) / 2.0).clamp(rect.left(), rect.right()),
                            rect.center().y,
                        ),
                        egui::Align2::CENTER_CENTER,
                    ),
                };
                let weight_bold = matches!(style, Style::Gnome | Style::Cosmic);
                let font = if weight_bold {
                    egui::FontId::new(13.5, egui::FontFamily::Proportional)
                } else {
                    font
                };
                painter.text(pos, align, "Dropall", font, fg);
            });

        // contorno sottile della finestra (senza barra nativa non c'è un bordo)
        if !maximized {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::NULL));
            p.rect_stroke(
                ctx.content_rect(),
                CornerRadius::ZERO,
                Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
            resize_edges(&ctx);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_button(
    p: &egui::Painter,
    style: Style,
    b: Btn,
    r: Rect,
    hov: bool,
    maximized: bool,
    fg: Color32,
    hover: Color32,
) {
    let c = r.center();
    if style == Style::Mac {
        let col = match b {
            Btn::Close => Color32::from_rgb(255, 95, 87),
            Btn::Min => Color32::from_rgb(254, 188, 46),
            Btn::Max => Color32::from_rgb(40, 200, 64),
        };
        p.circle_filled(c, 6.0, col);
        if hov {
            glyph(p, b, c, 3.0, Color32::from_black_alpha(160), maximized);
        }
        return;
    }
    let red = Color32::from_rgb(232, 17, 35);
    let close = b == Btn::Close;
    let mut glyph_col = fg;
    if hov {
        match style {
            Style::Windows => {
                p.rect_filled(r, CornerRadius::ZERO, if close { red } else { hover });
                if close {
                    glyph_col = Color32::WHITE;
                }
            }
            Style::Gnome | Style::Cosmic | Style::Kde => {
                let col = if close && style == Style::Kde {
                    Color32::from_rgb(218, 68, 83)
                } else {
                    hover
                };
                p.circle_filled(c, r.height() / 2.0, col);
                if close && style == Style::Kde {
                    glyph_col = Color32::WHITE;
                }
            }
            _ => {
                let col = if close {
                    Color32::from_rgb(214, 70, 60)
                } else {
                    hover
                };
                p.rect_filled(r, CornerRadius::same(4), col);
                if close {
                    glyph_col = Color32::WHITE;
                }
            }
        }
    } else if matches!(style, Style::Gnome | Style::Cosmic) {
        // pulsanti tondi sempre visibili, come in Adwaita e COSMIC
        p.circle_filled(
            c,
            r.height() / 2.0,
            Color32::from_rgba_unmultiplied(128, 128, 128, 36),
        );
    }
    let size = if style == Style::Windows { 5.0 } else { 4.0 };
    glyph(p, b, c, size, glyph_col, maximized);
}

/// Icona del pulsante: trattino, quadrato (o due quadrati se ingrandita) e croce.
fn glyph(p: &egui::Painter, b: Btn, c: Pos2, s: f32, col: Color32, maximized: bool) {
    let st = Stroke::new(1.2, col);
    match b {
        Btn::Min => {
            p.line_segment([Pos2::new(c.x - s, c.y), Pos2::new(c.x + s, c.y)], st);
        }
        Btn::Max => {
            if maximized {
                let a =
                    Rect::from_center_size(Pos2::new(c.x - 0.8, c.y + 0.8), Vec2::splat(s * 1.6));
                let b2 = a.translate(Vec2::new(1.8, -1.8));
                p.rect_stroke(a, CornerRadius::ZERO, st, egui::StrokeKind::Middle);
                p.line_segment([b2.left_top(), b2.right_top()], st);
                p.line_segment([b2.right_top(), b2.right_bottom()], st);
            } else {
                p.rect_stroke(
                    Rect::from_center_size(c, Vec2::splat(s * 2.0)),
                    CornerRadius::ZERO,
                    st,
                    egui::StrokeKind::Middle,
                );
            }
        }
        Btn::Close => {
            p.line_segment(
                [Pos2::new(c.x - s, c.y - s), Pos2::new(c.x + s, c.y + s)],
                st,
            );
            p.line_segment(
                [Pos2::new(c.x - s, c.y + s), Pos2::new(c.x + s, c.y - s)],
                st,
            );
        }
    }
}

/// Senza barra nativa i bordi della finestra non si possono trascinare da soli.
fn resize_edges(ctx: &egui::Context) {
    let rect = ctx.content_rect();
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    if !rect.contains(pos) {
        return;
    }
    let m = 5.0;
    let west = pos.x < rect.left() + m;
    let east = pos.x > rect.right() - m;
    let north = pos.y < rect.top() + m;
    let south = pos.y > rect.bottom() - m;
    let (dir, icon) = match (west, east, north, south) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
        (true, ..) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (_, true, ..) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeVertical),
        (_, _, _, true) => (ResizeDirection::South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ctx.set_cursor_icon(icon);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

/// Opzioni nella scheda «Aspetto e accessibilità».
pub fn settings(ui: &mut egui::Ui, cfg: &mut Config) {
    let mut custom = cfg.title_bar != "system";
    if ui
        .checkbox(
            &mut custom,
            tr!(
                "Barra del titolo di Dropall nello stile del sistema",
                "Dropall title bar in the system style"
            ),
        )
        .changed()
    {
        cfg.title_bar = if custom { "custom" } else { "system" }.into();
    }
    if custom {
        let shown = STYLES
            .iter()
            .find(|(k, _)| *k == cfg.title_style)
            .map(|(_, n)| n.to_string())
            .unwrap_or_else(|| format!("{} ({:?})", tr!("Automatico", "Automatic"), detect()));
        super::labeled(ui, tr!("Stile della barra", "Title bar style"), |ui, id| {
            egui::ComboBox::from_id_salt(id)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut cfg.title_style,
                        "auto".to_string(),
                        tr!("Automatico", "Automatic"),
                    );
                    for (k, n) in STYLES {
                        ui.selectable_value(&mut cfg.title_style, k.to_string(), n);
                    }
                })
                .response
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktops_are_recognised() {
        assert_eq!(style_from_desktop("KDE"), Style::Kde);
        assert_eq!(style_from_desktop("ubuntu:GNOME"), Style::Gnome);
        assert_eq!(style_from_desktop("X-Cinnamon"), Style::Cinnamon);
        assert_eq!(style_from_desktop("XFCE"), Style::Xfce);
        assert_eq!(style_from_desktop("COSMIC"), Style::Cosmic);
        assert_eq!(style_from_desktop(""), Style::Gnome);
    }
}
