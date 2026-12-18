// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's own artwork, turned into textures rust-glass can draw.

use std::path::Path;

use rust_glass::prelude::*;

/// Uploads a PNG, handing back the id it was given. `None` when the file is missing or not a PNG.
pub fn upload_png(ctx: &mut Context, path: &Path) -> Option<ImageId> {
    let png = image::open(path).ok()?.to_rgba8();
    let (w, h) = png.dimensions();
    Some(ctx.add_image(w, h, png.into_raw()))
}

/// Uploads a PNG with its transparent border cut off. The wordmark is mostly padding, so drawn
/// whole it would sit too small and too far from the edge.
pub fn upload_trimmed(ctx: &mut Context, path: &Path) -> Option<ImageId> {
    let image = image::open(path).ok()?.to_rgba8();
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
        return None;
    }
    let cropped = image::imageops::crop_imm(&image, left, top, right - left, bottom - top).to_image();
    let (cw, ch) = cropped.dimensions();
    Some(ctx.add_image(cw, ch, cropped.into_raw()))
}
