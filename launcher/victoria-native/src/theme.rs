// SPDX-License-Identifier: GPL-3.0-or-later

//! Victoria's palette and type. The layout follows Georgy S.'s "MISTY" launcher (Behance, 2025); the colours
//! are Victoria's own, from its logo (assets/logo.png): a deep purple night, the sunset gradient of the mark
//! (purple, hot pink, orange) for what matters, white headings in a heavy geometric face, lilac text.

use eframe::egui::{self, Color32, Stroke};
use std::path::Path;
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(0x16, 0x15, 0x1c);
pub const PANEL: Color32 = Color32::from_rgb(0x28, 0x25, 0x2f);
pub const PANEL2: Color32 = Color32::from_rgb(0x32, 0x2c, 0x39);
pub const RAISED: Color32 = Color32::from_rgb(0x30, 0x1b, 0x52);
pub const LINE: Color32 = Color32::from_rgb(0x2f, 0x1b, 0x4f);
pub const EDGE: Color32 = Color32::from_rgb(0x4a, 0x31, 0x70);
pub const TEXT: Color32 = Color32::from_rgb(0xfb, 0xf4, 0xff);
pub const MUTED: Color32 = Color32::from_rgb(0xc7, 0xbb, 0xc8);
pub const FAINT: Color32 = Color32::from_rgb(0x80, 0x6c, 0xa0);
/// The mark's sunset: purple, hot pink (the accent), orange.
pub const VIOLET_DEEP: Color32 = Color32::from_rgb(0x7c, 0x3a, 0xed);
pub const PINK: Color32 = Color32::from_rgb(0xff, 0x4f, 0xa8);
pub const ORANGE: Color32 = Color32::from_rgb(0xff, 0x8a, 0x4c);
pub const OK: Color32 = Color32::from_rgb(0x4c, 0xc3, 0x8a);
pub const WARN: Color32 = Color32::from_rgb(0xe0, 0xa9, 0x48);
pub const DANGER: Color32 = Color32::from_rgb(0xec, 0x5a, 0x5f);
pub const FIELD: Color32 = Color32::from_rgb(0x0d, 0x0c, 0x11);

/// The heavy face of headings (Inter Tight ExtraBold) and the semibold one of pills and labels
/// (Inter Tight SemiBold); both fall back to the proportional faces when their files are missing.
pub fn heavy() -> egui::FontFamily {
    egui::FontFamily::Name("heavy".into())
}

pub fn semi() -> egui::FontFamily {
    egui::FontFamily::Name("semi".into())
}

pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    let mut v = egui::Visuals::dark();
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = PANEL;
    v.extreme_bg_color = FIELD;
    v.faint_bg_color = PANEL2;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = PINK;
    v.window_stroke = Stroke::new(1.0, EDGE);
    v.window_corner_radius = 16.into();
    v.menu_corner_radius = 12.into();
    v.selection.bg_fill = VIOLET_DEEP;
    v.selection.stroke = Stroke::new(1.0, PINK);

    // Controls: dark fields with a faint rim, violet when pressed or checked, round like the pills.
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);
    v.widgets.noninteractive.corner_radius = 10.into();

    v.widgets.inactive.bg_fill = PANEL2;
    v.widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 10);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.corner_radius = 12.into();

    v.widgets.hovered.bg_fill = RAISED;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 22);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 46));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.corner_radius = 12.into();

    v.widgets.active.bg_fill = VIOLET_DEEP;
    v.widgets.active.weak_bg_fill = VIOLET_DEEP;
    v.widgets.active.bg_stroke = Stroke::new(1.0, PINK);
    v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    v.widgets.active.corner_radius = 12.into();

    v.widgets.open.bg_fill = RAISED;
    v.widgets.open.weak_bg_fill = RAISED;
    v.widgets.open.bg_stroke = Stroke::new(1.0, EDGE);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.interact_size.y = 28.0;
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
    ctx.set_theme(egui::Theme::Dark);
}

/// Inter Tight (and its ExtraBold and SemiBold cuts), Inter and JetBrains Mono from `launcher/fonts`, when
/// the repository is beside us. The `heavy` and `semi` families always exist: without their files they are
/// the proportional faces.
pub fn install_fonts(ctx: &egui::Context, repo: &Path) {
    let mut fonts = egui::FontDefinitions::default();
    let wanted = [
        ("inter_tight", "InterTight.ttf", egui::FontFamily::Proportional),
        ("inter", "Inter.ttf", egui::FontFamily::Proportional),
        ("jetbrains", "JetBrainsMono.ttf", egui::FontFamily::Monospace),
        ("inter_tight_heavy", "InterTight-ExtraBold.ttf", heavy()),
        ("inter_tight_semi", "InterTight-SemiBold.ttf", semi()),
    ];
    for (name, file, family) in wanted {
        let path = repo.join("launcher").join("fonts").join(file);
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
        let list = fonts.families.entry(family).or_default();
        if !list.iter().any(|f| f == name) {
            list.insert(0, name.to_owned());
        }
    }
    // The named faces fall back to the proportional ones (and their symbols and emoji).
    let proportional = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    for family in [heavy(), semi()] {
        let list = fonts.families.entry(family).or_default();
        for name in &proportional {
            if !list.contains(name) {
                list.push(name.clone());
            }
        }
    }
    ctx.set_fonts(fonts);
}

/// An image file as egui pixels (the background, and its frosted copy for the glass).
pub fn load_image(path: &Path) -> Option<egui::ColorImage> {
    let image = image::open(path).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

pub fn load_texture(ctx: &egui::Context, path: &Path, name: &str) -> Option<egui::TextureHandle> {
    let pixels = load_image(path)?;
    Some(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR))
}

/// A texture with its transparent border cut off (the Victoria wordmark is mostly padding).
pub fn load_trimmed_texture(
    ctx: &egui::Context,
    path: &Path,
    name: &str,
) -> Option<egui::TextureHandle> {
    let mut image = image::open(path).ok()?.to_rgba8();
    let (w, h) = image.dimensions();
    let (mut left, mut top, mut right, mut bottom) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if image.get_pixel(x, y)[3] > 8 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
            }
        }
    }
    if right <= left || bottom <= top {
        return load_texture(ctx, path, name);
    }
    let cropped = image::imageops::crop(&mut image, left, top, right - left, bottom - top).to_image();
    let size = [cropped.width() as usize, cropped.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, cropped.as_raw());
    Some(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR))
}

pub fn window_icon() -> Option<egui::IconData> {
    let logo = include_bytes!("../../../assets/victoria-logo.png");
    let image = image::load_from_memory_with_format(logo, image::ImageFormat::Png).ok()?.to_rgba8();
    let image = image::imageops::resize(&image, 256, 256, image::imageops::FilterType::Lanczos3);
    Some(egui::IconData {
        rgba: image.into_raw(),
        width: 256,
        height: 256,
    })
}

#[cfg(test)]
mod image_tests {
    use super::*;

    #[test]
    fn dashboard_accepts_png_and_jpeg_and_rejects_invalid_files() {
        let dir = std::env::temp_dir().join(format!("victoria-art-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let picture = image::RgbImage::from_pixel(3, 2, image::Rgb([200, 100, 50]));
        for name in ["picture.png", "picture.jpg"] {
            let path = dir.join(name);
            picture.save(&path).unwrap();
            assert_eq!(load_image(&path).unwrap().resolution(), [3, 2]);
        }
        let bad = dir.join("bad.jpg");
        std::fs::write(&bad, b"not an image").unwrap();
        assert!(load_image(&bad).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
