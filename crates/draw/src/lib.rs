//! paseo-companion's renderer: tiny-skia shapes and ab_glyph text into a premultiplied RGBA pixmap. The app only
//! copies the pixels to its window (a per-pixel-alpha layered window on Windows).

mod companion;
mod dashboard;
mod shapes;
mod text;

pub use companion::{Bubble, CompanionView, Hits, Look, Sprites, body_origin, companion_size, draw_companion, pose};
pub use dashboard::{DashHits, DashView, ago, dashboard_size, draw_dashboard};
pub use text::{FontSpec, Fonts, Weight};
pub use tiny_skia::{Color, IntSize, Pixmap};

/// A colour as straight (not premultiplied) RGBA.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

impl Rgba {
    #[must_use]
    pub fn with_alpha(self, a: f32) -> Self {
        Self(self.0, self.1, self.2, (f32::from(self.3) * a.clamp(0.0, 1.0)).round() as u8)
    }

    fn skia(self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.0, self.1, self.2, self.3)
    }
}

/// The Windows fonts to try, regular and bold chains: Segoe UI, then Malgun Gothic for Korean, then symbols.
#[must_use]
pub fn default_fonts() -> (Vec<FontSpec>, Vec<FontSpec>) {
    let dir = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts");
    let f = |n: &str| FontSpec { path: dir.join(n), index: 0 };
    (vec![f("segoeui.ttf"), f("malgun.ttf"), f("seguisym.ttf")], vec![f("segoeuib.ttf"), f("malgunbd.ttf"), f("seguisym.ttf")])
}
