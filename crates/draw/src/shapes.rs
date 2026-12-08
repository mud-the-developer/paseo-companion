//! The few shapes the character, its bubble and the dashboard are drawn with.

use crate::Rgba;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

/// The baseline that centres a line of size `px` on `cy` (cap height about 0.7 em).
pub(crate) fn baseline(cy: f32, px: f32) -> f32 {
    cy + px * 0.32
}

pub(crate) fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = r * 0.447_715; // 1 - kappa: control points of a circular quarter
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - k, y, x + w, y + k, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + k, y + h, x, y + h - k, x, y + h - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + k, x + k, y, x + r, y);
    b.close();
    b.finish()
}

pub(crate) fn fill(pm: &mut Pixmap, p: &Path, c: Rgba) {
    let mut paint = Paint::default();
    paint.set_color(c.skia());
    paint.anti_alias = true;
    pm.fill_path(p, &paint, FillRule::Winding, Transform::identity(), None);
}

pub(crate) fn stroke(pm: &mut Pixmap, p: &Path, c: Rgba, width: f32) {
    let mut paint = Paint::default();
    paint.set_color(c.skia());
    paint.anti_alias = true;
    pm.stroke_path(p, &paint, &Stroke { width, ..Stroke::default() }, Transform::identity(), None);
}
