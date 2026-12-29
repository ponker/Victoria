//! Bitmap artwork for the performance HUD: Victoria's script wordmark and
//! app icon, embedded as PNGs and decoded once on first use.

use std::io::Cursor;
use std::sync::LazyLock;

/// Straight-alpha RGBA pixels, rows top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 4]>,
}

impl Image {
    /// Decodes an eight-bit PNG into straight RGBA. Palette and tRNS chunks
    /// are expanded, and 16-bit samples are reduced to eight bits.
    pub fn decode_png(bytes: &[u8]) -> Option<Self> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().ok()?;
        if reader.info().width == 0 || reader.info().height == 0 {
            return None;
        }
        let mut buffer = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut buffer).ok()?;
        let width = info.width;
        let height = info.height;
        let count = (width as usize).checked_mul(height as usize)?;
        if width > 4096 || height > 4096 || count == 0 {
            return None;
        }
        let bytes = &buffer[..info.buffer_size()];
        let pixels: Vec<[u8; 4]> = match info.color_type {
            png::ColorType::Rgba => bytes.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect(),
            png::ColorType::Rgb => bytes.chunks_exact(3).map(|p| [p[0], p[1], p[2], 255]).collect(),
            png::ColorType::GrayscaleAlpha => {
                bytes.chunks_exact(2).map(|p| [p[0], p[0], p[0], p[1]]).collect()
            }
            png::ColorType::Grayscale => bytes.iter().map(|&v| [v, v, v, 255]).collect(),
            png::ColorType::Indexed => return None,
        };
        if pixels.len() != count {
            return None;
        }
        Some(Self { width, height, pixels })
    }
}

static VICTORIA_WORDMARK: LazyLock<Option<Image>> =
    LazyLock::new(|| Image::decode_png(include_bytes!("../assets/victoria-wordmark.png")));
static VICTORIA_ICON: LazyLock<Option<Image>> =
    LazyLock::new(|| Image::decode_png(include_bytes!("../assets/victoria-icon.png")));

/// Victoria's script wordmark, cropped to its visible pixels.
pub fn victoria_wordmark() -> Option<&'static Image> {
    VICTORIA_WORDMARK.as_ref()
}

/// Victoria's rounded-square app icon, cropped to its visible pixels.
pub fn victoria_icon() -> Option<&'static Image> {
    VICTORIA_ICON.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touches_every_edge(image: &Image) -> bool {
        let at = |x: u32, y: u32| image.pixels[(y * image.width + x) as usize][3] > 0;
        (0..image.width).any(|x| at(x, 0))
            && (0..image.width).any(|x| at(x, image.height - 1))
            && (0..image.height).any(|y| at(0, y))
            && (0..image.height).any(|y| at(image.width - 1, y))
    }

    #[test]
    fn embedded_victoria_artwork_decodes_cropped_to_its_visible_pixels() {
        let wordmark = victoria_wordmark().expect("wordmark decodes");
        assert_eq!((wordmark.width, wordmark.height), (640, 347));
        assert!(touches_every_edge(wordmark));
        let icon = victoria_icon().expect("icon decodes");
        assert_eq!((icon.width, icon.height), (188, 192));
        assert!(touches_every_edge(icon));
    }
}
