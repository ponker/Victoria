//! The pieces the performance panels use, each drawn into a rectangle it is
//! given. Only what the F3/F9 panels draw is kept from the launcher overlay's
//! widgets.

use crate::canvas::Canvas;
use crate::geometry::{Point, Rect};
use crate::image;
use crate::theme::{Rgb, Theme};
use crate::Vram;

/// The Victoria mark: the app icon artwork in a `size`-wide square box,
/// centred if its aspect is not square. Falls back to the accent badge with
/// a slanted "V" if the artwork cannot be decoded.
pub fn logo(canvas: &mut Canvas, theme: &Theme, at: Point, size: f32) {
    if !size.is_finite() || size <= 0.0 {
        return;
    }
    if let Some(icon) = image::victoria_icon() {
        let aspect = icon.width as f32 / icon.height as f32;
        let (width, height) = if aspect >= 1.0 {
            (size, size / aspect)
        } else {
            (size * aspect, size)
        };
        canvas.image(icon, Rect::new(at.x + (size - width) * 0.5, at.y + (size - height) * 0.5, width, height));
        return;
    }
    let rect = Rect::new(at.x, at.y, size, size);
    canvas.rounded(rect, size * 0.32, theme.accent);
    // The V: two leaning strokes meeting at a low middle point, slightly
    // slanted like the large figures beside the mark.
    let slant = 0.10 * size;
    let top = at.y + size * 0.24;
    let bottom = at.y + size * 0.80;
    let middle = at.x + size * 0.5;
    let left = at.x + size * 0.28;
    let right = at.x + size * 0.72;
    let points = [
        Point::new(left + slant, top),
        Point::new(middle, bottom),
        Point::new(right, top),
    ];
    canvas.line(&points, size * 0.15, theme.on_accent);
}

fn unit(fraction: f32) -> f32 {
    if fraction.is_finite() { fraction.clamp(0.0, 1.0) } else { 0.0 }
}

const METER_RADIUS: f32 = 2.5;

/// A thin bar filled to `fraction`.
pub fn meter(canvas: &mut Canvas, theme: &Theme, rect: Rect, fraction: f32, accent: bool) {
    canvas.rounded(rect, METER_RADIUS, theme.line_strong);
    let filled = Rect { width: rect.width * unit(fraction), ..rect };
    canvas.rounded(filled, METER_RADIUS, if accent { theme.accent } else { theme.fg });
}

const SEGMENT_RADIUS: f32 = 3.0;
const SEGMENT_GAP: f32 = 1.0;
const MARK_WIDTH: f32 = 3.0;
const MARK_EXTRA: f32 = 3.0;
const MARK_GAP: f32 = 2.0;
const MARK_RADIUS: f32 = 2.0;

/// The card's memory: its pools as segments from bright to dim, and a mark
/// at the target.
pub fn vram_bar(canvas: &mut Canvas, theme: &Theme, rect: Rect, vram: &Vram) {
    if !(rect.width >= MARK_WIDTH && rect.height > 0.0) {
        return;
    }
    // The pools and the driver's figure can come from different samples.
    let total: u128 = vram.pools.iter().map(|pool| u128::from(pool.bytes)).sum();
    let scale = total.max(u128::from(vram.budget.max(vram.used))).max(1);
    let position = |bytes: u128| rect.x + rect.width * (bytes.min(scale) as f32 / scale as f32);
    let limit = vram.target.filter(|&n| n > 0).unwrap_or(vram.budget);
    let warning = limit > 0 && vram.used > limit;
    let mark = position(u128::from(limit)).min(rect.right() - MARK_WIDTH);

    // Leave the marker's ring unpainted so it matches the panel under the bar.
    let paint = |canvas: &mut Canvas, left: f32, right: f32, colour| {
        if right <= left {
            return;
        }
        let span = Rect::new(left, rect.y, right - left, rect.height);
        canvas.clipped(span, |canvas| canvas.rounded(rect, SEGMENT_RADIUS, colour));
    };
    let span = |canvas: &mut Canvas, left: f32, right: f32, colour| {
        if limit > 0 {
            paint(canvas, left, right.min(mark - MARK_GAP), colour);
            paint(canvas, left.max(mark + MARK_WIDTH + MARK_GAP), right, colour);
        } else {
            paint(canvas, left, right, colour);
        }
    };

    let mut bytes = 0;
    let mut x = rect.x;
    for (i, pool) in vram.pools.iter().enumerate() {
        bytes += u128::from(pool.bytes);
        let end = position(bytes);
        let colour = if warning { theme.warn } else { segment_colour(theme, i, vram.pools.len()) };
        span(canvas, x, end - SEGMENT_GAP, colour);
        span(canvas, x.max(end - SEGMENT_GAP), end, theme.bg);
        x = end;
    }
    // The driver may report usage even when no pool breakdown is available.
    let used = position(u128::from(vram.used));
    span(canvas, x, used, if warning { theme.warn } else { theme.fg });
    span(canvas, x.max(used), rect.right(), theme.line_strong);
    if limit > 0 {
        let marker = Rect::new(mark, rect.y - MARK_EXTRA, MARK_WIDTH, rect.height + 2.0 * MARK_EXTRA);
        canvas.rounded(marker, MARK_RADIUS, theme.accent);
    }
}

/// The colour of segment `index` of `count`, for a legend beside the bar.
pub fn segment_colour(theme: &Theme, index: usize, count: usize) -> Rgb {
    const SHADES: [f32; 6] = [1.0, 0.78, 0.60, 0.46, 0.35, 0.26];
    let i = index.min(count.saturating_sub(1)).min(SHADES.len() - 1);
    theme.bg.mix(theme.fg, SHADES[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pool, Size};

    #[test]
    fn vram_fits_all_pools_even_when_the_sum_exceeds_the_counter_range() {
        let theme = Theme::VICTORIA;
        let mut canvas = Canvas::new(Size::new(120.0, 20.0), 1.0, theme.panel);
        let bar = Rect::new(10.0, 6.0, 100.0, 8.0);
        let pool = Pool { name: String::new(), bytes: u64::MAX };
        let vram = Vram { budget: u64::MAX, pools: vec![pool; 2], ..Vram::default() };
        vram_bar(&mut canvas, &theme, bar, &vram);
        let picture = canvas.finish(0.0);
        for row in picture.pixels.chunks_exact(120) {
            assert!(row[..10].iter().chain(&row[110..]).all(|&pixel| pixel == theme.panel.0));
        }
        let middle = &picture.pixels[10 * 120..];
        assert_eq!(middle[20], theme.fg.0);
        assert_eq!(middle[58], theme.panel.0);
        assert_eq!(middle[60], theme.accent.0);
        assert_eq!(middle[90], segment_colour(&theme, 1, 2).0);
    }

    #[test]
    fn over_target_usage_without_pools_keeps_the_marker_and_gap() {
        let theme = Theme::VICTORIA;
        let mut canvas = Canvas::new(Size::new(100.0, 16.0), 1.0, theme.bg);
        let vram = Vram { budget: 100, target: Some(50), used: 80, pools: vec![] };
        vram_bar(&mut canvas, &theme, Rect::new(0.0, 4.0, 100.0, 8.0), &vram);
        let picture = canvas.finish(0.0);
        let row = &picture.pixels[8 * 100..];
        assert_eq!(row[30], theme.warn.0);
        assert_eq!(row[49], theme.bg.0);
        assert_eq!(row[51], theme.accent.0);
        assert_eq!(row[54], theme.bg.0);
        assert_eq!(row[79], theme.warn.0);
        assert_eq!(row[80], theme.line_strong.0);
    }
}
