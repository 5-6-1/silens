//! The one busy signal: a turning arc in the middle of the text.
//!
//! A wait that has no shape is the thing readers call "stuck": a big file being read whole, or a
//! wrap index being measured for a width the window just settled on. Both know how far they have
//! got, so both get a fraction; a resize that is merely slow has nothing to report yet and shows
//! the arc alone.

use egui::{Rect, Stroke, pos2, vec2};

use super::wrap_hold::Phase;
use crate::i18n::{self, Val};

/// What the view is waiting for, if anything.
pub(crate) enum Busy {
    /// A whole file is being read, decoded, hashed, and turned into a rope.
    Whole { fraction: f32, megabytes: f64 },
    /// The wrap index is being measured; no fraction while the width is still moving.
    Laying { fraction: Option<f32>, text: String },
}

impl crate::App {
    /// Whether the reader is waiting, and for what.
    pub(crate) fn busy(&self) -> Option<Busy> {
        // A file that loads itself while being opened is not a wait the reader chose: the words
        // are already on screen, and a card over them would be noise. Only a read the reader asked
        // for (the switch to an editing configuration) gets one.
        let asked = self.loads.iter().any(|load| load.manual && load.tab == self.active);
        if asked && let Some((fraction, megabytes)) = self.active_load() {
            return Some(Busy::Whole { fraction, megabytes });
        }
        let phase = self.state.get(self.active)?.view.wrap_phase;
        match phase {
            Phase::Building { measured, rows } => Some(Busy::Laying {
                fraction: phase.fraction(),
                text: i18n::tf(
                    "busy-reflow",
                    &[("done", Val::Num(measured as f64)), ("rows", Val::Num(rows as f64))],
                ),
            }),
            // Only a resize that cannot keep up is worth a spinner: a view that stays smooth
            // must not flicker one at every pixel of the drag.
            Phase::Moving if self.frame_ms > 16.0 => {
                Some(Busy::Laying { fraction: None, text: i18n::t("busy-layout") })
            }
            _ => None,
        }
    }

    /// Draw the busy card in the middle of `body`, if there is anything to wait for.
    ///
    /// Called after the text is painted, and only paints: it neither takes input nor changes the
    /// frame's layout, so a reader can keep scrolling while a file is being read.
    pub(crate) fn busy_overlay(&self, ui: &egui::Ui, body: Rect) {
        let Some(busy) = self.busy() else { return };
        let (fraction, text) = match &busy {
            Busy::Whole { fraction, megabytes } => {
                let text = i18n::tf(
                    "busy-loading",
                    &[("mb", Val::Num(*megabytes)), ("pct", Val::Num((fraction * 100.0) as f64))],
                );
                (Some(*fraction), text)
            }
            Busy::Laying { fraction, text } => (*fraction, text.clone()),
        };
        let font = egui::FontId::proportional(13.0);
        let galley = ui.painter().layout_no_wrap(text, font, crate::theme::text());
        let card =
            Rect::from_center_size(body.center(), vec2(galley.size().x.max(120.0) + 96.0, 34.0));
        let painter = ui.painter().with_clip_rect(body);
        // A card on the page is not a signal by itself: the shadow is what makes the reader see
        // that something is happening without dimming the text they are reading.
        crate::theme::paint_surface(&painter, card, crate::theme::Surface::Highest);
        let centre = pos2(card.left() + 28.0, card.center().y);
        self.busy_arc(&painter, centre, 10.0);
        let text_at = pos2(centre.x + 18.0, card.center().y - galley.size().y * 0.5);
        painter.galley(text_at, galley.clone(), crate::theme::text());
        if let Some(fraction) = fraction {
            // The arc says "working"; the bar says how much of it is left.
            let bar = Rect::from_min_size(
                pos2(card.left() + 44.0, card.bottom() - 8.0),
                vec2(card.width() - 60.0, 2.0),
            );
            painter.rect_filled(bar, 1.0, crate::theme::border());
            let mut filled = bar;
            filled.set_width(bar.width() * fraction.clamp(0.0, 1.0));
            painter.rect_filled(filled, 1.0, crate::theme::accent());
        }
    }

    /// The arc itself: most of a circle turning with the clock.
    ///
    /// Painted, not written: a spinner glyph would need the reader's font to carry it.
    fn busy_arc(&self, painter: &egui::Painter, centre: egui::Pos2, radius: f32) {
        let start = ui_seconds() * 4.0;
        let points: Vec<egui::Pos2> = (0..=24)
            .map(|step| {
                let angle = start + step as f32 * (std::f32::consts::TAU * 0.8 / 24.0);
                pos2(centre.x + radius * angle.cos(), centre.y + radius * angle.sin())
            })
            .collect();
        painter.add(egui::Shape::line(points, Stroke::new(2.0, crate::theme::accent())));
        painter.circle_stroke(centre, radius, Stroke::new(1.0, crate::theme::border()));
    }
}

/// Seconds since the first frame, so the arc turns only while frames are being drawn.
fn ui_seconds() -> f32 {
    use std::time::Instant;
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f32()
}
