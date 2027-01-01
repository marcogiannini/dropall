// SPDX-License-Identifier: GPL-3.0-or-later
//! Icone disegnate a linee: nitide a ogni dimensione e uguali su tutti i sistemi.
use eframe::egui::{self, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ico {
    Plus,
    Play,
    Pause,
    Trash,
    Folder,
    Menu,
    Clock,
    Gear,
    Close,
    Back,
    Down,
    Right,
    Film,
    Doc,
    Archive,
    Program,
    Image,
    Torrent,
    File,
}

/// Disegna l'icona dentro `r` (di solito un quadrato di 16-24 punti).
pub(super) fn draw(p: &Painter, i: Ico, r: Rect, col: Color32) {
    let s = r.width().min(r.height()) / 20.0;
    let o = r.center() - vec2(10.0, 10.0) * s;
    let at = |x: f32, y: f32| -> Pos2 { o + vec2(x, y) * s };
    let st = Stroke::new((1.7 * s).max(1.2), col);
    let line = |a: Pos2, b: Pos2| {
        p.line_segment([a, b], st);
    };
    let path = |pts: Vec<Pos2>, closed: bool| {
        p.add(if closed {
            Shape::closed_line(pts, st)
        } else {
            Shape::line(pts, st)
        });
    };
    let frame = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(
            Rect::from_min_max(at(x0, y0), at(x1, y1)),
            1.5 * s,
            st,
            egui::StrokeKind::Middle,
        );
    };
    let solid = |pts: Vec<Pos2>| {
        p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
    };
    let page = || {
        path(
            vec![
                at(4.5, 2.5),
                at(11.5, 2.5),
                at(15.5, 6.5),
                at(15.5, 17.5),
                at(4.5, 17.5),
            ],
            true,
        );
        path(vec![at(11.5, 2.5), at(11.5, 6.5), at(15.5, 6.5)], false);
    };
    match i {
        Ico::Plus => {
            line(at(10.0, 3.5), at(10.0, 16.5));
            line(at(3.5, 10.0), at(16.5, 10.0));
        }
        Ico::Play => solid(vec![at(5.5, 3.5), at(16.5, 10.0), at(5.5, 16.5)]),
        Ico::Pause => {
            for x in [5.0, 11.5] {
                p.rect_filled(
                    Rect::from_min_max(at(x, 3.5), at(x + 3.5, 16.5)),
                    1.0 * s,
                    col,
                );
            }
        }
        Ico::Trash => {
            line(at(3.0, 5.0), at(17.0, 5.0));
            path(
                vec![at(7.5, 5.0), at(7.5, 2.8), at(12.5, 2.8), at(12.5, 5.0)],
                false,
            );
            path(
                vec![at(4.8, 5.0), at(5.6, 17.3), at(14.4, 17.3), at(15.2, 5.0)],
                false,
            );
            line(at(8.3, 8.3), at(8.5, 14.0));
            line(at(11.7, 8.3), at(11.5, 14.0));
        }
        Ico::Folder => path(
            vec![
                at(2.5, 16.0),
                at(2.5, 4.0),
                at(8.0, 4.0),
                at(9.8, 6.3),
                at(17.5, 6.3),
                at(17.5, 16.0),
            ],
            true,
        ),
        Ico::Menu => {
            for y in [5.0, 10.0, 15.0] {
                line(at(3.5, y), at(16.5, y));
            }
        }
        Ico::Clock => {
            p.circle_stroke(at(10.0, 10.0), 7.3 * s, st);
            path(vec![at(10.0, 5.8), at(10.0, 10.2), at(13.2, 12.0)], false);
        }
        Ico::Gear => {
            p.circle_stroke(at(10.0, 10.0), 5.0 * s, st);
            p.circle_stroke(at(10.0, 10.0), 1.6 * s, st);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                p.line_segment(
                    [at(10.0, 10.0) + d * 5.2 * s, at(10.0, 10.0) + d * 7.9 * s],
                    Stroke::new(st.width * 1.5, col),
                );
            }
        }
        Ico::Close => {
            line(at(5.0, 5.0), at(15.0, 15.0));
            line(at(15.0, 5.0), at(5.0, 15.0));
        }
        Ico::Back => {
            line(at(3.5, 10.0), at(16.5, 10.0));
            path(vec![at(9.0, 4.5), at(3.5, 10.0), at(9.0, 15.5)], false);
        }
        Ico::Down => path(vec![at(5.0, 7.5), at(10.0, 12.5), at(15.0, 7.5)], false),
        Ico::Right => path(vec![at(7.5, 5.0), at(12.5, 10.0), at(7.5, 15.0)], false),
        Ico::Film => {
            frame(2.5, 4.0, 17.5, 16.0);
            solid(vec![at(8.2, 7.0), at(13.2, 10.0), at(8.2, 13.0)]);
        }
        Ico::Doc => {
            page();
            for y in [9.5, 12.0, 14.5] {
                line(at(7.2, y), at(12.8, y));
            }
        }
        Ico::File => page(),
        Ico::Archive => {
            frame(3.0, 3.0, 17.0, 17.0);
            line(at(3.0, 7.5), at(17.0, 7.5));
            line(at(8.0, 10.8), at(12.0, 10.8));
        }
        Ico::Program => {
            frame(2.5, 3.5, 17.5, 16.5);
            line(at(2.5, 7.2), at(17.5, 7.2));
            path(vec![at(6.0, 9.6), at(8.4, 11.8), at(6.0, 14.0)], false);
            line(at(10.2, 14.0), at(13.6, 14.0));
        }
        Ico::Image => {
            frame(2.5, 3.5, 17.5, 16.5);
            p.circle_filled(at(7.0, 7.8), 1.5 * s, col);
            path(
                vec![
                    at(3.5, 15.0),
                    at(8.5, 10.8),
                    at(11.0, 13.0),
                    at(13.6, 9.6),
                    at(16.8, 13.4),
                ],
                false,
            );
        }
        Ico::Torrent => {
            for (x, y) in [(10.0, 4.2), (4.2, 15.0), (15.8, 15.0)] {
                p.circle_filled(at(x, y), 2.3 * s, col);
            }
            path(vec![at(10.0, 4.2), at(4.2, 15.0), at(15.8, 15.0)], true);
        }
    }
}
