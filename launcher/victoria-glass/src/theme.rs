// SPDX-License-Identifier: GPL-3.0-or-later

//! Victoria's colours, and the bridge from our own glass settings to rust-glass's materials.

use rust_glass::prelude::*;

use crate::settings::GlassSettings;

/// Body text.
pub const TEXT: Color = Color::rgb(0.984, 0.957, 1.0);
/// Supporting text, one step quieter.
pub const MUTED: Color = Color::rgb(0.780, 0.733, 0.784);
/// Hints and rules.
pub const FAINT: Color = Color::rgba(0.502, 0.424, 0.627, 0.65);
/// Victoria's pink, for the things that are ours.
pub const PINK: Color = Color::hex(0xFF4FA8);
/// Something to look at before carrying on.
pub const WARN: Color = Color::hex(0xE0A948);

/// The launcher is dark glass over its own sunset, and the small elements do not second-guess it.
pub fn install(ctx: &mut Context, glass: &GlassSettings) {
    let theme = &mut ctx.theme;
    theme.dark = true;
    theme.accent = PINK;
    // Off, or a panel measures the bright sky behind it and turns milky white.
    theme.adaptive = false;
    theme.increase_contrast = true;
    // Our frost is how milky the glass is; theirs is the tint.
    theme.glass_tint = glass.frost;
    theme.control_height = 36.0;
    theme.spacing = 10.0;
    theme.body_size = 13.5;
    theme.caption_size = 11.5;

    let panels = panel_material(glass);
    theme.thick = panels;
    // Controls and the bar draw as the same glass, thinner, so they sit in front of the panels.
    theme.regular = Material {
        refraction: panels.refraction * 0.5,
        depth: panels.depth * 0.8,
        blur: panels.blur * 0.45,
        dispersion: panels.dispersion,
        rim: panels.rim,
        dark_range: (panels.dark_range.0, (panels.dark_range.1 * 1.25).min(1.0)),
        ..Material::REGULAR
    };
}

/// Our sliders are fractions; theirs are bends in points, so each is mapped onto the range its own
/// material uses rather than passed through.
pub fn panel_material(glass: &GlassSettings) -> Material {
    Material {
        refraction: 6.0 + 70.0 * glass.refraction,
        depth: Material::THICK.depth,
        outer_refraction: Material::THICK.outer_refraction,
        outer_depth: Material::THICK.outer_depth,
        blur: 2.0 + 20.0 * glass.frost,
        dispersion: 0.04 + 1.1 * glass.fringe,
        rim: 0.20 + 1.20 * glass.rim,
        // Dark glass, as ours is: how far the backdrop's brightness is squeezed down.
        dark_range: (0.02 + 0.10 * glass.tint, 0.16 + 0.46 * (1.0 - glass.tint)),
        ..Material::THICK
    }
}

