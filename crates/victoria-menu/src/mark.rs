//! Victoria's script wordmark, as the menus, the F3 panel and the trainer show it.
use crate::style::Canvas;

/// Victoria's wordmark from the Victoria v0.2.0 release: the very picture the release HUD embeds
/// (`larp-overlay/assets/victoria-wordmark.png`), cropped to its visible pixels. An RGBA PNG, 640 x 347.
const LOGO: &[u8] = include_bytes!("victoria-wordmark.png");

struct Picture {
    w: usize,
    h: usize,
    /// RGBA with the colour multiplied by the cover, so that averaging it leaves no dark or white edge.
    px: Vec<[f32; 4]>,
}

fn logo() -> &'static Picture {
    static READ: std::sync::OnceLock<Picture> = std::sync::OnceLock::new();
    READ.get_or_init(|| read(LOGO).expect("our own picture, read by the test below"))
}

/// The pixels of an 8-bit RGBA PNG whose rows are not interlaced, each row as its filter leaves it; `None` for any
/// other picture.
fn read(png: &[u8]) -> Option<Picture> {
    let word = |at: usize| Some(u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?) as usize);
    let (w, h) = (word(16)?, word(20)?);
    if png.get(24..29)? != [8, 6, 0, 0, 0] || w == 0 || h == 0 || w > 4096 || h > 4096 {
        return None;
    }
    let (mut at, mut packed) = (8, Vec::new());
    while at < png.len() {
        let len = word(at)?;
        if png.get(at + 4..at + 8)? == b"IDAT" {
            packed.extend_from_slice(png.get(at + 8..at + 8 + len)?);
        }
        at += len.checked_add(12)?;
    }
    let stride = w * 4;
    let row = stride + 1;
    let total = row.checked_mul(h)?;
    let mut raw = vec![0; total];
    let (got, _) = zlib_rs::decompress_slice(&mut raw, &packed, zlib_rs::InflateConfig::default());
    if got.len() != total {
        return None;
    }
    let mut px = Vec::with_capacity(w * h);
    let mut prev = vec![0u8; stride];
    let mut line = vec![0u8; stride];
    for y in 0..h {
        let filter = raw[y * row];
        if filter > 4 {
            return None;
        }
        let src = &raw[y * row + 1..(y + 1) * row];
        for i in 0..stride {
            let left = if i >= 4 { i32::from(line[i - 4]) } else { 0 };
            let up = i32::from(prev[i]);
            let corner = if i >= 4 { i32::from(prev[i - 4]) } else { 0 };
            let add = match filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => (left + up) / 2,
                _ => {
                    let p = left + up - corner;
                    let (pa, pb, pc) = ((p - left).abs(), (p - up).abs(), (p - corner).abs());
                    if pa <= pb && pa <= pc {
                        left
                    } else if pb <= pc {
                        up
                    } else {
                        corner
                    }
                }
            };
            line[i] = src[i].wrapping_add(add as u8);
        }
        for p in line.chunks_exact(4) {
            let a = f32::from(p[3]) / 255.0;
            px.push([f32::from(p[0]) * a, f32::from(p[1]) * a, f32::from(p[2]) * a, a]);
        }
        std::mem::swap(&mut prev, &mut line);
    }
    Some(Picture { w, h, px })
}

/// How many pixels wide the logo is `high` pixels tall.
fn wide_for(high: usize) -> usize {
    (high * logo().w + logo().h / 2) / logo().h
}

/// How wide [`paint_logo`] paints the logo `height` pixels tall.
pub(crate) fn logo_width(height: f32) -> f32 {
    wide_for(height.round().max(1.0) as usize) as f32
}

/// The logo `height` pixels tall, its top left corner at (`x`, `top`); its right edge. Each pixel is the mean of what it
/// covers of the picture, which is larger than any menu shows it.
pub(crate) fn paint_logo(c: &mut Canvas, x: f32, top: f32, height: f32) -> f32 {
    let logo = logo();
    let high = height.round().max(1.0) as usize;
    let wide = wide_for(high);
    let (left, top) = (x.round() as i32, top.round() as i32);
    // How much of pixel `i` of `from` pixels lies in place `at` of `to` places.
    let share = |i: usize, at: usize, from: usize, to: usize| {
        let scale = from as f32 / to as f32;
        let (a, b) = (at as f32 * scale, (at + 1) as f32 * scale);
        ((i + 1) as f32).min(b) - (i as f32).max(a)
    };
    let span = |at: usize, from: usize, to: usize| at * from / to..((at + 1) * from).div_ceil(to).min(from);
    for y in 0..high {
        for x in 0..wide {
            let (mut sum, mut weight) = ([0.0f32; 4], 0.0);
            for sy in span(y, logo.h, high) {
                let down = share(sy, y, logo.h, high).max(0.0);
                for sx in span(x, logo.w, wide) {
                    let part = down * share(sx, x, logo.w, wide).max(0.0);
                    weight += part;
                    for (s, p) in sum.iter_mut().zip(logo.px[sy * logo.w + sx]) {
                        *s += p * part;
                    }
                }
            }
            let cover = sum[3] / weight.max(f32::EPSILON);
            if cover > 0.0 {
                let ink = [0, 1, 2].map(|i| (sum[i] / sum[3]).round().clamp(0.0, 255.0) as u8);
                c.blend(left + x as i32, top + y as i32, [ink[0], ink[1], ink[2], 255], (cover * 255.0).round() as u8);
            }
        }
    }
    (left + wide as i32) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_is_read_and_paints_its_colours_inside_its_box() {
        let logo = read(LOGO).expect("an RGBA picture");
        assert_eq!((logo.w, logo.h), (640, 347), "the release wordmark");
        assert_eq!(logo.px.len(), logo.w * logo.h);
        for height in [14.0, 30.0, 84.0] {
            let mut canvas = Canvas::new(240, 110);
            let edge = paint_logo(&mut canvas, 8.0, 11.0, height) as i32;
            assert!(edge > 8 && edge < canvas.w);
            let mut seen = [false; 2];
            for y in 0..canvas.h {
                for x in 0..canvas.w {
                    let [r, _, b, a] = canvas.at(x, y);
                    if x < 8 || x >= edge || !(11..11 + height as i32).contains(&y) {
                        assert_eq!(canvas.at(x, y), [0; 4]);
                    } else if a > 200 {
                        let straight = |v: u8| u32::from(v) * 255 / u32::from(a);
                        seen[0] |= straight(b) > straight(r) + 60;
                        seen[1] |= straight(r) > straight(b) + 60;
                    }
                }
            }
            assert_eq!(seen, [true; 2], "blue at its head and warm at its foot, {height} px tall");
        }
        assert!(read(&LOGO[..40]).is_none() && read(b"").is_none());
    }
}
