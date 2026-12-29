//! The pipelines' progress card at the top of the output: the same Victoria
//! theme, type and meter as the F9 performance HUD.

use crate::canvas::{Canvas, Picture};
use crate::geometry::{Point, Rect, Size};
use crate::text::{self, Face, TextStyle, baseline, fit};
use crate::theme::Theme;
use crate::{Rgb, image, widgets};

const PAD: f32 = 16.0;
const ROW: f32 = 19.0;
const BRAND_HEIGHT: f32 = 28.0;
const GAP: f32 = 8.0;
const METER_HEIGHT: f32 = 6.0;
const CORNER: f32 = 10.0;
const LABEL: TextStyle = TextStyle::new(Face::Regular, 13.5);
const VALUE: TextStyle = TextStyle::new(Face::SemiBold, 13.5);
const TITLE: TextStyle = TextStyle::new(Face::Bold, 15.0);

/// The progress card: Victoria's wordmark and version, what is being
/// prepared, the count and cache figures, and the meter filled to `filled`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProgressView {
    /// The Victoria runtime version, beside the wordmark.
    pub version: String,
    pub title: String,
    pub count: String,
    pub detail: String,
    /// Progress from 0 to `u16::MAX` (done).
    pub filled: u16,
}

impl ProgressView {
    pub fn size(&self) -> Size {
        let row = text::measure(&self.title, TITLE) + 12.0 + text::measure(&self.count, VALUE);
        let width = (text::measure(&self.detail, LABEL).max(row) + 2.0 * PAD).clamp(300.0, 560.0);
        let height = 12.0 + BRAND_HEIGHT + GAP + ROW + 2.0 + ROW + GAP + METER_HEIGHT + 14.0;
        Size::new(width, height)
    }

    /// Draws the card with the HUD's `theme`, corner radius and meter.
    pub fn draw(&self, theme: &Theme, scale: f32, opacity: u32) -> Picture {
        let size = self.size();
        let mut canvas = Canvas::panel(size, scale, theme.bg, opacity);
        let inner = size.width - 2.0 * PAD;
        let end = if let Some(wordmark) = image::victoria_wordmark() {
            let height = 24.0;
            let width = height * (wordmark.width as f32 / wordmark.height as f32);
            let top = 12.0 + (BRAND_HEIGHT - height) * 0.5;
            canvas.image(wordmark, Rect::new(PAD, top, width, height));
            PAD + width
        } else {
            let style = TextStyle::new(Face::ItalicBlack, 15.0);
            left(&mut canvas, PAD, 12.0 + BRAND_HEIGHT * 0.5, "VICTORIA", style, theme.fg)
        };
        if !self.version.is_empty() {
            let version = fit(&self.version, VALUE, size.width - PAD - end - 10.0);
            right(&mut canvas, size.width - PAD, 12.0 + BRAND_HEIGHT * 0.5, &version, VALUE, theme.muted);
        }
        let mut y = 12.0 + BRAND_HEIGHT + GAP + ROW * 0.5;
        let count = fit(&self.count, VALUE, inner * 0.5);
        let count_width = text::measure(&count, VALUE);
        let title = fit(&self.title, TITLE, inner - count_width - 12.0);
        left(&mut canvas, PAD, y, &title, TITLE, theme.fg);
        right(&mut canvas, size.width - PAD, y, &count, VALUE, theme.fg);
        y += ROW * 0.5 + 2.0 + ROW * 0.5;
        let detail = fit(&self.detail, LABEL, inner);
        left(&mut canvas, PAD, y, &detail, LABEL, theme.muted);
        let bar = Rect::new(PAD, size.height - 14.0 - METER_HEIGHT, inner, METER_HEIGHT);
        widgets::meter(&mut canvas, theme, bar, f32::from(self.filled) / f32::from(u16::MAX), true);
        canvas.outline(Rect::new(0.0, 0.0, size.width, size.height), CORNER, 1.0, theme.line);
        canvas.finish(CORNER)
    }
}

fn left(c: &mut Canvas, x: f32, y: f32, text: &str, style: TextStyle, colour: Rgb) -> f32 {
    x + c.text(Point::new(x, baseline(y, style)), text, style, colour)
}

fn right(c: &mut Canvas, x: f32, y: f32, text: &str, style: TextStyle, colour: Rgb) {
    let start = x - text::measure(text, style);
    left(c, start, y, text, style, colour);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_card_wears_the_hud_theme_and_fills_its_meter() {
        let view = ProgressView {
            version: "1.0".into(),
            title: "Preparing pipelines".into(),
            count: "1 / 2".into(),
            detail: "Loaded 1  Skipped 0  New 1".into(),
            filled: u16::MAX,
        };
        let theme = Theme::VICTORIA;
        let size = view.size();
        let full = view.draw(&theme, 1.0, 100);
        assert_eq!((full.width, full.height), (size.width.round() as u32, size.height.round() as u32));
        assert!(full.pixels.contains(&theme.bg.0));
        assert!(full.pixels.contains(&theme.fg.0));
        let meter = |picture: &Picture| {
            let x = picture.width / 2;
            let y = picture.height - 14 - 3;
            picture.pixels[(y * picture.width + x) as usize]
        };
        assert_eq!(meter(&full), theme.accent.0);
        let empty = ProgressView { filled: 0, ..view }.draw(&theme, 1.0, 100);
        assert_eq!(meter(&empty), theme.line_strong.0);
    }
}
