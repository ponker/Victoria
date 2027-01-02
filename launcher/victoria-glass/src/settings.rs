// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's settings: the same `launcher.json` the Tk launcher keeps in `%APPDATA%\Victoria`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const EXPECTED_EXE: &str = "game_scarlett_master.exe";

pub const RESOLUTIONS: [&str; 7] = ["", "2160", "1440", "1080", "720", "540", "480"];
pub const DLSS_MODES: [&str; 5] = ["", "quality", "balanced", "performance", "ultra"];
pub const PRESENT_SCALES: [&str; 3] = ["", "fit", "stretch"];
pub const FG_LIMITS: [&str; 5] = ["", "30", "40", "60", "0"];
pub const LANGUAGES: [&str; 6] = ["", "en", "fr", "es", "pt", "de"];
pub const ASPECTS: [&str; 5] = ["", "auto", "21:9", "32:9", "16:10"];
/// The engine PLAY uses: Victoria's Classic engine, or the experimental native engine (`native/`).
pub const ENGINES: [&str; 2] = ["classic", "native"];

/// Settings that come straight from the runtime's F10 menu. An empty value means "leave what the
/// runtime already has" on disk, exactly what the menu calls Default.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RuntimeSettings {
    pub frame_rate: String,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub upscaler_sharpening: String,
    pub ray_reconstruction: String,
    pub hud_placement: String,
    pub hud_scale: String,
    pub exposure: String,
    pub hdr: String,
    pub hdr_paper_white: String,
    pub hdr_peak_nits: String,
    pub frame_generation: String,
    pub frame_generator: String,
    pub reflex: String,
    pub antilag2: String,
    pub texture_detail: String,
    pub draw_scale: String,
    pub nvapi_cvv: String,
    pub first_person_on_foot: String,
    pub first_person_vehicle: String,
    pub fov_third_on_foot: String,
    pub fov_third_vehicle: String,
    pub fov_first_on_foot: String,
    pub fov_first_vehicle: String,
    pub vignette: String,
    pub film_grain: String,
    pub lens_flares: String,
    pub weather_fix: String,
    pub scaling_mode: String,
    pub taa: String,
    pub motion_blur: String,
    pub motion_blur_limit: String,
    pub motion_blur_scale: String,
    pub gamma: String,
    pub sync_interval: String,
    pub mfg_unlocker: String,
    pub fg_backend: String,
    pub perf_overlay: String,
    pub advisor: String,
    pub panel_scale: String,
    pub panel_corner: String,
    pub panel_opacity: String,
    pub panel_color: String,
    pub panel_small_detail: String,
    pub display_mode: String,
    pub stretch: String,
    pub stream_budget: String,
    pub card_budget: String,
    pub controls: String,
    pub prompts: String,
    pub ds_triggers: String,
    pub ds_trigger_strength: String,
    pub ds_lightbar: String,
    pub ds_haptics: String,
    pub haptics_gain: String,
    pub sensitivity: String,
    pub invert_y: String,
    pub wheel_invert: String,
    pub vehicle_auto_center: String,
    pub runtime_language: String,
    pub runtime_resolution: String,
    // Remaining F10 menu options, stored with the same names the runtime's settings.ini uses.
    pub desired_fps: String,
    pub directional_shadow_quality: String,
    pub global_illumination_quality: String,
    pub graphics_quality_preset: String,
    pub lighting_quality: String,
    pub local_shadow_quality: String,
    pub mirror_quality: String,
    pub particle_quality: String,
    pub reflection_quality: String,
    pub subsurface_scatter_quality: String,
    pub tessellation: String,
    pub texture_quality: String,
    pub volumetrics_quality: String,
    pub water_quality: String,
    pub async_compute_enabled: String,
    pub alpha_transmission: String,
    pub bvh_quality: String,
    pub damage_models_enabled: String,
    pub decal_quality: String,
    pub decoration_texture_shift: String,
    pub deepsurface_quality: String,
    pub directional_screen_space_shadow_quality: String,
    pub fur_display_quality: String,
    pub hair_gpu_memory_budget: String,
    pub hair_simulation_quality: String,
    pub grass_lod: String,
    pub object_detail_distance: String,
    pub texture_distance_all: String,
    pub texture_distance_high_mat: String,
    pub texture_distance_medium_mat: String,
    pub texture_distance_low_mat: String,
    pub texture_distance_buildings: String,
    pub texture_distance_objects: String,
    pub texture_distance_hd_models: String,
    pub texture_distance_lone_hd: String,
    pub texture_distance_distant: String,
    pub texture_distance_far_1: String,
    pub texture_distance_far_2: String,
    pub texture_distance_far_3: String,
    pub texture_distance_far_4: String,
    pub small_cull_threshold: String,
    pub texture_upgrades_a_frame: String,
    pub texture_streaming_quality: String,
    pub lens_flares_screen_res_div_exponent: String,
    pub people_texture_limit: String,
    pub people_props_texture_limit: String,
    pub pom_quality: String,
    pub rt_directional_shadows: String,
    pub rt_local_shadows: String,
    pub rt_lod_light_shadows: String,
    pub rt_dynamic_shadows: String,
    pub shadow_alpha_shadow_quality: String,
    pub shadow_alpha_tinted_shadows: String,
    pub shadow_grass_shadows: String,
    pub shadow_long_shadows: String,
    pub shadow_particle_shadows: String,
    pub shadow_soft_shadows: String,
    pub sharpen_intensity: String,
    pub ssro_sample_count: String,
    pub transfer_queues_enabled: String,
    pub tree_quality: String,
    pub tree_tessellation_enabled: String,
    pub imposter_quality: String,
    pub vehicle_lod_bias: String,
    pub vehicle_texture_limit: String,
    pub vehicle_hd_count: String,
    pub volumetrics_lighting_quality: String,
    pub volumetrics_raymarch_resolution_unclamped: String,
    pub water_lighting_quality: String,
    pub water_reflection_res_x: String,
    pub water_reflection_res_y: String,
    pub water_reflection_ssr: String,
    pub water_simulation_quality: String,
    pub water_surface_wave_sim_quality: String,
    pub water_tessellation_quality: String,
    pub weapon_texture_limit: String,
    pub world_height_shadow_quality: String,
    pub map_msaa: String,
    pub vrs_enabled: String,
    pub timecycle_quality: String,
    pub texture_level_bias: String,
}

impl RuntimeSettings {
    /// Gets a runtime key by its name (same spelling as settings.ini/menu_style.ini).
    pub fn value(&self, key: &str) -> Option<&str> {
        macro_rules! pick {
            ($($field:ident),+ $(,)?) => {
                match key {
                    "language" | "runtime_language" => Some(&self.runtime_language),
                    "resolution" | "runtime_resolution" => Some(&self.runtime_resolution),
                    $(stringify!($field) => Some(&self.$field),)+
                    _ => None,
                }
            };
        }
        pick!(
            frame_rate, upscaler, upscaler_mode, upscaler_sharpening, ray_reconstruction,
            hud_placement, hud_scale, exposure, hdr, hdr_paper_white, hdr_peak_nits,
            frame_generation, frame_generator, reflex, antilag2, texture_detail, draw_scale,
            nvapi_cvv, first_person_on_foot, first_person_vehicle, fov_third_on_foot,
            fov_third_vehicle, fov_first_on_foot, fov_first_vehicle, vignette, film_grain,
            lens_flares, weather_fix, scaling_mode, taa, motion_blur, motion_blur_limit,
            motion_blur_scale, gamma, sync_interval, mfg_unlocker, fg_backend, perf_overlay,
            advisor, panel_scale, panel_corner, panel_opacity, panel_color, panel_small_detail,
            display_mode, stretch, stream_budget, card_budget, controls, prompts, ds_triggers,
            ds_trigger_strength, ds_lightbar, ds_haptics, haptics_gain, sensitivity, invert_y,
            wheel_invert, vehicle_auto_center, desired_fps, directional_shadow_quality,
            global_illumination_quality, graphics_quality_preset, lighting_quality,
            local_shadow_quality, mirror_quality, particle_quality, reflection_quality,
            subsurface_scatter_quality, tessellation, texture_quality, volumetrics_quality,
            water_quality, async_compute_enabled, alpha_transmission, bvh_quality,
            damage_models_enabled, decal_quality, decoration_texture_shift, deepsurface_quality,
            directional_screen_space_shadow_quality, fur_display_quality, hair_gpu_memory_budget,
            hair_simulation_quality, grass_lod, object_detail_distance, texture_distance_all,
            texture_distance_high_mat, texture_distance_medium_mat, texture_distance_low_mat,
            texture_distance_buildings, texture_distance_objects, texture_distance_hd_models,
            texture_distance_lone_hd, texture_distance_distant, texture_distance_far_1,
            texture_distance_far_2, texture_distance_far_3, texture_distance_far_4,
            small_cull_threshold, texture_upgrades_a_frame, texture_streaming_quality,
            lens_flares_screen_res_div_exponent, people_texture_limit, people_props_texture_limit,
            pom_quality, rt_directional_shadows, rt_local_shadows, rt_lod_light_shadows,
            rt_dynamic_shadows, shadow_alpha_shadow_quality, shadow_alpha_tinted_shadows,
            shadow_grass_shadows, shadow_long_shadows, shadow_particle_shadows, shadow_soft_shadows,
            sharpen_intensity, ssro_sample_count, transfer_queues_enabled, tree_quality,
            tree_tessellation_enabled, imposter_quality, vehicle_lod_bias, vehicle_texture_limit,
            vehicle_hd_count, volumetrics_lighting_quality, volumetrics_raymarch_resolution_unclamped,
            water_lighting_quality, water_reflection_res_x, water_reflection_res_y,
            water_reflection_ssr, water_simulation_quality, water_surface_wave_sim_quality,
            water_tessellation_quality, weapon_texture_limit, world_height_shadow_quality,
            map_msaa, vrs_enabled, timecycle_quality, texture_level_bias,
        )?
        .as_str()
        .into()
    }

    pub fn value_mut(&mut self, key: &str) -> Option<&mut String> {
        macro_rules! pick {
            ($($field:ident),+ $(,)?) => {
                match key {
                    "language" | "runtime_language" => Some(&mut self.runtime_language),
                    "resolution" | "runtime_resolution" => Some(&mut self.runtime_resolution),
                    $(stringify!($field) => Some(&mut self.$field),)+
                    _ => None,
                }
            };
        }
        pick!(
            frame_rate, upscaler, upscaler_mode, upscaler_sharpening, ray_reconstruction,
            hud_placement, hud_scale, exposure, hdr, hdr_paper_white, hdr_peak_nits,
            frame_generation, frame_generator, reflex, antilag2, texture_detail, draw_scale,
            nvapi_cvv, first_person_on_foot, first_person_vehicle, fov_third_on_foot,
            fov_third_vehicle, fov_first_on_foot, fov_first_vehicle, vignette, film_grain,
            lens_flares, weather_fix, scaling_mode, taa, motion_blur, motion_blur_limit,
            motion_blur_scale, gamma, sync_interval, mfg_unlocker, fg_backend, perf_overlay,
            advisor, panel_scale, panel_corner, panel_opacity, panel_color, panel_small_detail,
            display_mode, stretch, stream_budget, card_budget, controls, prompts, ds_triggers,
            ds_trigger_strength, ds_lightbar, ds_haptics, haptics_gain, sensitivity, invert_y,
            wheel_invert, vehicle_auto_center, desired_fps, directional_shadow_quality,
            global_illumination_quality, graphics_quality_preset, lighting_quality,
            local_shadow_quality, mirror_quality, particle_quality, reflection_quality,
            subsurface_scatter_quality, tessellation, texture_quality, volumetrics_quality,
            water_quality, async_compute_enabled, alpha_transmission, bvh_quality,
            damage_models_enabled, decal_quality, decoration_texture_shift, deepsurface_quality,
            directional_screen_space_shadow_quality, fur_display_quality, hair_gpu_memory_budget,
            hair_simulation_quality, grass_lod, object_detail_distance, texture_distance_all,
            texture_distance_high_mat, texture_distance_medium_mat, texture_distance_low_mat,
            texture_distance_buildings, texture_distance_objects, texture_distance_hd_models,
            texture_distance_lone_hd, texture_distance_distant, texture_distance_far_1,
            texture_distance_far_2, texture_distance_far_3, texture_distance_far_4,
            small_cull_threshold, texture_upgrades_a_frame, texture_streaming_quality,
            lens_flares_screen_res_div_exponent, people_texture_limit, people_props_texture_limit,
            pom_quality, rt_directional_shadows, rt_local_shadows, rt_lod_light_shadows,
            rt_dynamic_shadows, shadow_alpha_shadow_quality, shadow_alpha_tinted_shadows,
            shadow_grass_shadows, shadow_long_shadows, shadow_particle_shadows, shadow_soft_shadows,
            sharpen_intensity, ssro_sample_count, transfer_queues_enabled, tree_quality,
            tree_tessellation_enabled, imposter_quality, vehicle_lod_bias, vehicle_texture_limit,
            vehicle_hd_count, volumetrics_lighting_quality, volumetrics_raymarch_resolution_unclamped,
            water_lighting_quality, water_reflection_res_x, water_reflection_res_y,
            water_reflection_ssr, water_simulation_quality, water_surface_wave_sim_quality,
            water_tessellation_quality, weapon_texture_limit, world_height_shadow_quality,
            map_msaa, vrs_enabled, timecycle_quality, texture_level_bias,
        )
    }
}

/// Keys stored in `menu_style.ini` by the runtime. Everything else goes to `settings.ini`.
pub const RUNTIME_MENU_KEYS: [&str; 24] = [
    "mfg_unlocker", "fg_backend", "perf_overlay", "advisor", "panel_scale", "panel_corner",
    "panel_opacity", "panel_color", "panel_small_detail", "display_mode", "stretch", "stream_budget",
    "card_budget", "controls", "prompts", "ds_triggers", "ds_trigger_strength", "ds_lightbar",
    "ds_haptics", "haptics_gain", "sensitivity", "invert_y", "wheel_invert", "vehicle_auto_center",
];

fn runtime_data_root(data_dir: &str) -> PathBuf {
    let dir = data_dir.trim();
    if !dir.is_empty() {
        return PathBuf::from(dir);
    }
    victoria_data_root()
}

fn runtime_profile_dir(data_root: &std::path::Path) -> PathBuf {
    // The data folder is Mandy's `VICKI_DATA_DIR`; the title's files sit under <data>/<TITLE_DIR>.
    data_root.join(crate::saves::TITLE_DIR)
}

fn runtime_settings_path(profile: &std::path::Path) -> PathBuf {
    profile.join("settings.ini")
}

fn runtime_menu_path(profile: &std::path::Path) -> PathBuf {
    profile.join("menu_style.ini")
}

fn read_runtime_file(path: &std::path::Path) -> Result<String, String> {
    match fs::read(path) {
        Ok(bytes) => {
            if bytes.starts_with(&[0xFF, 0xFE]) {
                let words: Vec<u16> = bytes[2..].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
                Ok(String::from_utf16_lossy(&words).trim_start_matches('\u{feff}').to_string())
            } else {
                Ok(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string())
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn write_runtime_file(path: &std::path::Path, text: &str) -> Result<(), String> {
    let temp = path.with_extension("ini.launcher.tmp");
    fs::write(&temp, text).map_err(|e| format!("{}: {e}", temp.display()))?;
    fs::rename(&temp, path).map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("{}: {e}", path.display())
    })
}

fn read_menu_values(path: &std::path::Path) -> std::collections::BTreeMap<String, String> {
    read_runtime_file(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            let (key, value) = (key.trim(), value.trim());
            (!key.is_empty() && !value.is_empty()).then(|| (key.to_string(), value.to_string()))
        })
        .collect()
}

fn menu_value<'a>(menu: &'a std::collections::BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    menu.get(key).map(String::as_str)
}

/// The runtime's menu_style.ini stores on/off choices as 1/0 and some switches inverted; convert
/// the launcher's readable choice into the value the runtime's menu_choices reads.
fn decode_menu_value(key: &str, value: &str) -> String {
    match key {
        "mfg_unlocker" | "stretch" => if value == "on" { "1".into() } else { "0".into() },
        "ds_triggers" | "ds_haptics" | "panel_small_detail" => match value {
            "auto" | "on" => "1".into(),
            "off" => "0".into(),
            _ => value.into(),
        },
        "advisor" => if value == "on" { "1".into() } else { "0".into() },
        "perf_overlay" => match value { "0" | "off" => "off".into(), "mini" => "mini".into(), _ => "medium".into() },
        "display_mode" => if value == "borderless" { "borderless".into() } else { "windowed".into() },
        _ => value.into(),
    }
}

/// Updates `key = value` in place in a runtime settings.ini, keeping comments and sections intact.
/// Returns whether the text changed.
fn set_ini_key(text: &mut String, key: &str, value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut found = None;
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t.starts_with(';') || t.starts_with('#') || t.starts_with('[') {
            continue;
        }
        if let Some((k, _)) = t.split_once('=') {
            if k.trim() == key {
                found = Some(i);
            }
        }
    }
    match found {
        Some(i) => {
            let comment = lines[i].find([';', '#']).map(|at| lines[i][at..].to_string()).unwrap_or_default();
            let line = if comment.is_empty() {
                format!("{key} = {value}")
            } else {
                format!("{key} = {value} {comment}")
            };
            if lines[i] != line {
                lines[i] = line;
                *text = lines.join("\n") + "\n";
                true
            } else {
                false
            }
        }
        None => {
            lines.push(format!("{key} = {value}"));
            *text = lines.join("\n") + "\n";
            true
        }
    }
}

fn normalise_runtime_value(key: &str, value: &str) -> String {
    let v = value.trim();
    match key {
        "frame_rate" => {
            if v.eq_ignore_ascii_case("unlimited") {
                "unlimited".into()
            } else if v.parse::<u16>().is_ok_and(|n| (1..=1000).contains(&n)) {
                v.to_string()
            } else {
                String::new()
            }
        }
        "resolution" | "runtime_resolution" => {
            if ["3840x2160", "5120x1440", "3440x1440", "3840x1200", "2560x1440", "1920x1080", "1664x936", "1280x720"].contains(&v) {
                v.into()
            } else {
                String::new()
            }
        }
        "frame_generation" => match v.to_ascii_lowercase().as_str() {
            "off" | "2x" | "3x" | "4x" | "5x" | "6x" => v.to_ascii_lowercase(),
            "0" => "off".into(),
            n @ ("1" | "2") => if n == "1" { "2x".into() } else { "2x".into() },
            "3" => "3x".into(), "4" => "4x".into(), "5" => "5x".into(), "6" => "6x".into(),
            _ => String::new(),
        },
        "upscaler_sharpening" => {
            if v.eq_ignore_ascii_case("off") { "off".into() }
            else if v.parse::<f32>().is_ok_and(|n| (0.0..=1.0).contains(&n)) { v.into() }
            else { String::new() }
        }
        "hdr_paper_white" => v.parse::<f32>().ok().filter(|n| (80.0..=500.0).contains(n)).map(|n| format_number(n)).unwrap_or_default(),
        "hdr_peak_nits" => v.parse::<f32>().ok().filter(|n| (200.0..=10000.0).contains(n)).map(|n| format_number(n)).unwrap_or_default(),
        "exposure" => {
            if v.eq_ignore_ascii_case("off") { "0.0".into() }
            else { v.parse::<f32>().ok().filter(|n| (-2.0..=2.0).contains(n)).map(|n| format_number(n)).unwrap_or_default() }
        }
        "upscaler_mode" => match v.to_ascii_lowercase().as_str() {
            "native" | "ultra quality" | "quality" | "balanced" | "performance" | "ultra performance" => v.to_ascii_lowercase(),
            _ => String::new(),
        },
        "draw_scale" => {
            let n = v.trim_end_matches('%').parse::<f32>().ok().map(|n| if v.ends_with('%') { n } else { n * 100.0 });
            n.filter(|n| (20.0..=150.0).contains(n)).map(|n| format!("{}%", format_number(n))).unwrap_or_default()
        }
        "hud_scale" => {
            let n = v.trim_end_matches('%').parse::<f32>().ok().map(|n| if v.ends_with('%') { n } else if n <= 1.5 { n * 100.0 } else { n });
            n.filter(|n| [50.0, 75.0, 100.0, 125.0, 150.0].contains(&n)).map(|n| format!("{}%", format_number(n))).unwrap_or_default()
        }
        "scaling_mode" => ["1/1", "1/2", "2/3", "3/4", "4/5", "5/6", "7/8", "9/10", "11/12", "14/15", "29/30"].contains(&v).then(|| v.to_string()).unwrap_or_default(),
        "panel_scale" => v.trim_end_matches('%').parse::<u16>().ok().filter(|n| (50..=150).contains(n) && *n % 10 == 0).map(|n| n.to_string()).unwrap_or_default(),
        "panel_opacity" => v.trim_end_matches('%').parse::<u16>().ok().filter(|n| [0, 25, 50, 75, 100].contains(n)).map(|n| n.to_string()).unwrap_or_default(),
        "panel_corner" => ["top-left", "top-right", "bottom-left", "bottom-right", "below-status-bars"].contains(&v).then(|| v.to_string()).unwrap_or_default(),
        "panel_color" => ["black", "plum", "graphite", "navy", "petrol", "forest", "wine", "violet", "brown", "midnight"].contains(&v).then(|| v.to_string()).unwrap_or_default(),
        "panel_small_detail" | "mfg_unlocker" | "stretch" | "nvapi_cvv" | "hdr" | "ray_reconstruction" | "antilag2" | "vignette" | "film_grain" | "lens_flares" | "weather_fix" | "first_person_on_foot" | "first_person_vehicle" | "taa" | "motion_blur" | "invert_y" | "wheel_invert" => match v.to_ascii_lowercase().as_str() {
            "on" | "1" | "true" | "yes" | "boost" => if key == "taa" { "1".into() } else { "on".into() },
            "0" | "off" | "false" | "no" => if key == "taa" { "0".into() } else { "off".into() },
            _ => String::new(),
        },
        "reflex" => ["off", "on", "boost"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "frame_generator" => ["dlss", "fsr", "mvfg", "ditto"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "upscaler" => ["off", "dlss", "fsr", "dittosr", "xess", "anr"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "texture_detail" => match v.to_ascii_lowercase().as_str() { "full" | "1 level down" | "2 levels down" => v.to_ascii_lowercase(), _ => String::new() },
        "hud_placement" => ["centered", "screen edges"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "fg_backend" => ["ngx", "streamline"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "perf_overlay" => match v.to_ascii_lowercase().as_str() { "0" | "off" | "false" | "no" => "0".into(), "mini" => "mini".into(), "1" | "on" | "medium" | "true" | "yes" => "1".into(), _ => String::new() },
        "advisor" => match v.to_ascii_lowercase().as_str() { "on" | "1" | "true" | "yes" => "on".into(), "off" | "0" | "false" | "no" => "off".into(), _ => String::new() },
        "display_mode" => ["windowed", "borderless"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "controls" => ["auto", "direct", "mnk", "pad"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "prompts" => ["auto", "xbox", "playstation", "nintendo", "keys"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "ds_triggers" | "ds_haptics" => ["auto", "on", "off"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "ds_trigger_strength" => ["strong", "medium", "weak", "off"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "ds_lightbar" => ["dynamic", "off", "blue", "red", "amber", "magenta", "white"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "haptics_gain" => {
            let gain = v.trim_end_matches(" dB");
            ["0", "4", "6", "8", "10", "12", "14"].contains(&gain).then(|| gain.to_string()).unwrap_or_default()
        }
        "sensitivity" => v.parse::<f32>().ok().filter(|n| (0.25..=3.0).contains(n)).map(|n| format_number(n)).unwrap_or_default(),
        "vehicle_auto_center" => ["auto", "on", "off"].contains(&v.to_ascii_lowercase().as_str()).then(|| v.to_ascii_lowercase()).unwrap_or_default(),
        "stream_budget" | "card_budget" => v.parse::<u64>().ok().filter(|n| *n > 0 && *n <= 65536).map(|n| n.to_string()).unwrap_or_default(),
        "fov_third_on_foot" | "fov_third_vehicle" | "fov_first_on_foot" | "fov_first_vehicle" => v.parse::<u16>().ok().filter(|n| (80..=120).contains(n) && n % 5 == 0).map(|n| n.to_string()).unwrap_or_default(),
        "language" | "runtime_language" => ["en", "de", "fr", "pl", "tr", "zh-CN", "zh-TW", "es", "pt-BR", "ru", "it"].contains(&v).then(|| v.to_string()).unwrap_or_default(),
        _ => {
            // Remaining F10 options are quality strings and numeric ranges from the runtime's own menu.
            match v.to_ascii_lowercase().as_str() {
                "low" | "medium" | "high" | "ultra" | "0" | "1" | "2" | "3" | "4" | "6" | "8" | "16" | "32" | "64" | "128" => v.into(),
                _ => if v.parse::<f32>().is_ok() { v.to_string() } else { String::new() },
            }
        }
    }
}

fn format_number(n: f32) -> String {
    let text = format!("{n:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn normalise_runtime(runtime: &mut RuntimeSettings) {
    for key in RUNTIME_KEYS {
        if let Some(slot) = runtime.value_mut(key) {
            let normal = normalise_runtime_value(key, slot);
            *slot = normal;
        }
    }
}

/// The values for a settings row in the Settings page. An empty string is the runtime's own
/// Default choice (the game's saved value), so untouched rows change nothing.
pub fn runtime_choices(key: &str) -> &'static [&'static str] {
    match key {
        "frame_rate" => &["", "15", "20", "25", "30", "40", "60", "75", "90", "100", "120", "144", "165", "240", "360", "unlimited"],
        "upscaler" => &["", "off", "dlss", "fsr", "dittosr", "xess", "anr"],
        "upscaler_mode" => &["", "native", "ultra quality", "quality", "balanced", "performance", "ultra performance"],
        "upscaler_sharpening" => &["", "off", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1"],
        "ray_reconstruction" => &["", "off", "on"],
        "hud_placement" => &["", "centered", "screen edges"],
        "hud_scale" => &["", "50%", "75%", "100%", "125%", "150%"],
        "exposure" => &["", "-2.0", "-1.5", "-1.0", "-0.75", "-0.5", "-0.25", "0.0", "+0.25", "+0.5", "+0.75", "+1.0", "+1.5", "+2.0"],
        "hdr" => &["", "off", "on"],
        "hdr_paper_white" => &["", "80", "100", "120", "150", "203", "250", "300", "400", "500"],
        "hdr_peak_nits" => &["", "400", "600", "800", "1000", "1500", "2000", "4000"],
        "frame_generation" => &["", "off", "2x", "3x", "4x", "5x", "6x"],
        "frame_generator" => &["", "dlss", "fsr", "mvfg", "ditto"],
        "reflex" => &["", "off", "on", "boost"],
        "antilag2" => &["", "off", "on"],
        "texture_detail" => &["", "full", "1 level down", "2 levels down"],
        "draw_scale" => &["", "20%", "30%", "40%", "50%", "60%", "70%", "80%", "90%", "100%", "110%", "120%", "130%", "140%", "150%"],
        "nvapi_cvv" => &["", "off", "on"],
        "first_person_on_foot" | "first_person_vehicle" => &["", "off", "on"],
        "fov_third_on_foot" | "fov_third_vehicle" | "fov_first_on_foot" | "fov_first_vehicle" => &["", "80", "85", "90", "95", "100", "105", "110", "115", "120"],
        "vignette" | "film_grain" | "lens_flares" | "weather_fix" => &["", "off", "on"],
        "scaling_mode" => &["", "1/1", "1/2", "2/3", "3/4", "4/5", "5/6", "7/8", "9/10", "11/12", "14/15", "29/30"],
        "taa" => &["", "0", "1", "2"],
        "motion_blur" => &["", "off", "on"],
        "motion_blur_limit" => &["", "4", "8", "12", "16", "24", "32"],
        "motion_blur_scale" => &["", "0.25", "0.5", "0.75", "1", "1.5", "2"],
        "gamma" => &["", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30"],
        "sync_interval" => &["", "1", "2", "3", "4"],
        "mfg_unlocker" => &["", "off", "on"],
        "fg_backend" => &["", "ngx", "streamline"],
        "perf_overlay" => &["", "0", "mini", "1"],
        "advisor" => &["", "on", "off"],
        "panel_scale" => &["", "50", "60", "70", "80", "90", "100", "110", "120", "130", "140", "150"],
        "panel_corner" => &["", "top-left", "top-right", "bottom-left", "bottom-right", "below-status-bars"],
        "panel_opacity" => &["", "50", "0", "25", "75", "100"],
        "panel_color" => &["", "black", "plum", "graphite", "navy", "petrol", "forest", "wine", "violet", "brown", "midnight"],
        "panel_small_detail" => &["", "on", "off"],
        "display_mode" => &["", "windowed", "borderless"],
        "stretch" => &["", "off", "on"],
        "stream_budget" => &["", "2000", "3000", "4000", "5000", "6000"],
        "card_budget" => &["", "4096", "6144", "8192", "10240", "12288"],
        "controls" => &["", "auto", "direct", "mnk", "pad"],
        "prompts" => &["", "auto", "xbox", "playstation", "nintendo", "keys"],
        "ds_triggers" | "ds_haptics" => &["", "auto", "on", "off"],
        "ds_trigger_strength" => &["", "strong", "medium", "weak", "off"],
        "ds_lightbar" => &["", "dynamic", "off", "blue", "red", "amber", "magenta", "white"],
        "haptics_gain" => &["", "8", "0", "4", "6", "10", "12", "14"],
        "sensitivity" => &["", "1", "0.25", "0.5", "0.75", "1.25", "1.5", "2", "3"],
        "invert_y" | "wheel_invert" => &["", "off", "on"],
        "vehicle_auto_center" => &["", "on", "auto", "off"],
        "runtime_language" => &["", "en", "de", "fr", "pl", "tr", "zh-CN", "zh-TW", "es", "pt-BR", "ru", "it"],
        "runtime_resolution" => &["", "3840x2160", "5120x1440", "3440x1440", "3840x1200", "2560x1440", "1920x1080", "1664x936", "1280x720"],
        "desired_fps" => &["", "30", "40", "60"],
        "grass_lod" | "object_detail_distance" | "texture_distance_all" | "texture_distance_high_mat" | "texture_distance_medium_mat" | "texture_distance_low_mat" | "texture_distance_buildings" | "texture_distance_objects" | "texture_distance_hd_models" | "texture_distance_lone_hd" => &["", "0.25", "0.5", "0.75", "1", "1.5", "2", "4"],
        "texture_distance_distant" => &["", "0.5", "1", "1.5", "2", "3", "4", "8"],
        "texture_distance_far_1" => &["", "1", "2", "3", "4", "6", "8", "16"],
        "texture_distance_far_2" => &["", "2", "4", "6", "8", "12", "16", "32"],
        "texture_distance_far_3" => &["", "4", "8", "12", "16", "24", "32", "64"],
        "texture_distance_far_4" => &["", "8", "16", "24", "32", "48", "64", "128"],
        "small_cull_threshold" => &["", "0", "0.5", "1", "2", "4"],
        "texture_upgrades_a_frame" => &["", "1", "2", "5", "10", "20", "40"],
        "texture_streaming_quality" | "people_texture_limit" | "people_props_texture_limit" | "rt_directional_shadows" | "rt_local_shadows" | "shadow_alpha_shadow_quality" | "shadow_grass_shadows" | "shadow_soft_shadows" | "tree_quality" | "imposter_quality" | "vehicle_texture_limit" | "volumetrics_lighting_quality" | "water_lighting_quality" | "water_simulation_quality" | "water_surface_wave_sim_quality" | "water_tessellation_quality" | "weapon_texture_limit" | "timecycle_quality" => &["", "low", "medium", "high", "ultra"],
        "directional_shadow_quality" | "global_illumination_quality" | "lighting_quality" | "local_shadow_quality" | "mirror_quality" | "particle_quality" | "reflection_quality" | "subsurface_scatter_quality" | "tessellation" | "texture_quality" | "volumetrics_quality" | "water_quality" | "alpha_transmission" | "bvh_quality" | "decal_quality" | "deepsurface_quality" | "fur_display_quality" | "hair_gpu_memory_budget" | "hair_simulation_quality" | "pom_quality" | "shadow_alpha_shadow_quality" => &["", "low", "medium", "high", "ultra"],
        "graphics_quality_preset" | "decoration_texture_shift" | "directional_screen_space_shadow_quality" | "lens_flares_screen_res_div_exponent" | "world_height_shadow_quality" => &["", "0", "1", "2", "3"],
        "async_compute_enabled" | "damage_models_enabled" | "rt_lod_light_shadows" | "rt_dynamic_shadows" | "shadow_alpha_tinted_shadows" | "shadow_long_shadows" | "shadow_particle_shadows" | "transfer_queues_enabled" | "tree_tessellation_enabled" | "volumetrics_raymarch_resolution_unclamped" | "water_reflection_ssr" | "map_msaa" | "vrs_enabled" => &["", "off", "on"],
        "sharpen_intensity" => &["", "0", "0.25", "0.5", "0.75", "1", "1.25", "1.5", "2"],
        "ssro_sample_count" => &["", "1", "2", "4", "8"],
        "vehicle_lod_bias" => &["", "-1", "-0.5", "0", "0.5", "1"],
        "vehicle_hd_count" => &["", "0", "1", "2", "3", "4", "6", "8"],
        "water_reflection_res_x" => &["", "256", "512", "1024", "2048"],
        "water_reflection_res_y" => &["", "128", "256", "512", "1024"],
        "texture_level_bias" => &["", "-2", "-1", "-0.5", "0", "0.5", "1"],
        _ => &[""],
    }
}

impl Default for RuntimeSettings {
    fn default() -> Self {
        Self {
            frame_rate: String::new(), upscaler: String::new(), upscaler_mode: String::new(),
            upscaler_sharpening: String::new(), ray_reconstruction: String::new(),
            hud_placement: String::new(), hud_scale: String::new(), exposure: String::new(),
            hdr: String::new(), hdr_paper_white: String::new(), hdr_peak_nits: String::new(),
            frame_generation: String::new(), frame_generator: String::new(), reflex: String::new(),
            antilag2: String::new(), texture_detail: String::new(), draw_scale: String::new(),
            nvapi_cvv: String::new(), first_person_on_foot: String::new(), first_person_vehicle: String::new(),
            fov_third_on_foot: String::new(), fov_third_vehicle: String::new(),
            fov_first_on_foot: String::new(), fov_first_vehicle: String::new(),
            vignette: String::new(), film_grain: String::new(), lens_flares: String::new(),
            weather_fix: String::new(), scaling_mode: String::new(), taa: String::new(),
            motion_blur: String::new(), motion_blur_limit: String::new(), motion_blur_scale: String::new(),
            gamma: String::new(), sync_interval: String::new(), mfg_unlocker: String::new(),
            fg_backend: String::new(), perf_overlay: String::new(), advisor: String::new(),
            panel_scale: String::new(), panel_corner: String::new(), panel_opacity: String::new(),
            panel_color: String::new(), panel_small_detail: String::new(), display_mode: String::new(),
            stretch: String::new(), stream_budget: String::new(), card_budget: String::new(),
            controls: String::new(), prompts: String::new(), ds_triggers: String::new(),
            ds_trigger_strength: String::new(), ds_lightbar: String::new(), ds_haptics: String::new(),
            haptics_gain: String::new(), sensitivity: String::new(), invert_y: String::new(),
            wheel_invert: String::new(), vehicle_auto_center: String::new(),
            runtime_language: String::new(), runtime_resolution: String::new(),
            desired_fps: String::new(), directional_shadow_quality: String::new(),
            global_illumination_quality: String::new(), graphics_quality_preset: String::new(),
            lighting_quality: String::new(), local_shadow_quality: String::new(),
            mirror_quality: String::new(), particle_quality: String::new(),
            reflection_quality: String::new(), subsurface_scatter_quality: String::new(),
            tessellation: String::new(), texture_quality: String::new(),
            volumetrics_quality: String::new(), water_quality: String::new(),
            async_compute_enabled: String::new(), alpha_transmission: String::new(),
            bvh_quality: String::new(), damage_models_enabled: String::new(),
            decal_quality: String::new(), decoration_texture_shift: String::new(),
            deepsurface_quality: String::new(), directional_screen_space_shadow_quality: String::new(),
            fur_display_quality: String::new(), hair_gpu_memory_budget: String::new(),
            hair_simulation_quality: String::new(), grass_lod: String::new(),
            object_detail_distance: String::new(), texture_distance_all: String::new(),
            texture_distance_high_mat: String::new(), texture_distance_medium_mat: String::new(),
            texture_distance_low_mat: String::new(), texture_distance_buildings: String::new(),
            texture_distance_objects: String::new(), texture_distance_hd_models: String::new(),
            texture_distance_lone_hd: String::new(), texture_distance_distant: String::new(),
            texture_distance_far_1: String::new(), texture_distance_far_2: String::new(),
            texture_distance_far_3: String::new(), texture_distance_far_4: String::new(),
            small_cull_threshold: String::new(), texture_upgrades_a_frame: String::new(),
            texture_streaming_quality: String::new(), lens_flares_screen_res_div_exponent: String::new(),
            people_texture_limit: String::new(), people_props_texture_limit: String::new(),
            pom_quality: String::new(), rt_directional_shadows: String::new(),
            rt_local_shadows: String::new(), rt_lod_light_shadows: String::new(),
            rt_dynamic_shadows: String::new(), shadow_alpha_shadow_quality: String::new(),
            shadow_alpha_tinted_shadows: String::new(), shadow_grass_shadows: String::new(),
            shadow_long_shadows: String::new(), shadow_particle_shadows: String::new(),
            shadow_soft_shadows: String::new(), sharpen_intensity: String::new(),
            ssro_sample_count: String::new(), transfer_queues_enabled: String::new(),
            tree_quality: String::new(), tree_tessellation_enabled: String::new(),
            imposter_quality: String::new(), vehicle_lod_bias: String::new(),
            vehicle_texture_limit: String::new(), vehicle_hd_count: String::new(),
            volumetrics_lighting_quality: String::new(),
            volumetrics_raymarch_resolution_unclamped: String::new(),
            water_lighting_quality: String::new(), water_reflection_res_x: String::new(),
            water_reflection_res_y: String::new(), water_reflection_ssr: String::new(),
            water_simulation_quality: String::new(), water_surface_wave_sim_quality: String::new(),
            water_tessellation_quality: String::new(), weapon_texture_limit: String::new(),
            world_height_shadow_quality: String::new(), map_msaa: String::new(),
            vrs_enabled: String::new(), timecycle_quality: String::new(),
            texture_level_bias: String::new(),
        }
    }
}

/// All keys in `RuntimeSettings`, including the display name aliases.
pub const RUNTIME_KEYS: [&str; 144] = [
    "frame_rate","upscaler","upscaler_mode","upscaler_sharpening","ray_reconstruction","hud_placement",
    "hud_scale","exposure","hdr","hdr_paper_white","hdr_peak_nits","frame_generation","frame_generator",
    "reflex","antilag2","texture_detail","draw_scale","nvapi_cvv","first_person_on_foot",
    "first_person_vehicle","fov_third_on_foot","fov_third_vehicle","fov_first_on_foot","fov_first_vehicle",
    "vignette","film_grain","lens_flares","weather_fix","scaling_mode","taa","motion_blur",
    "motion_blur_limit","motion_blur_scale","gamma","sync_interval","mfg_unlocker","fg_backend",
    "perf_overlay","advisor","panel_scale","panel_corner","panel_opacity","panel_color",
    "panel_small_detail","display_mode","stretch","stream_budget","card_budget","controls","prompts",
    "ds_triggers","ds_trigger_strength","ds_lightbar","ds_haptics","haptics_gain","sensitivity",
    "invert_y","wheel_invert","vehicle_auto_center","runtime_language","runtime_resolution",
    "desired_fps","directional_shadow_quality","global_illumination_quality","graphics_quality_preset",
    "lighting_quality","local_shadow_quality","mirror_quality","particle_quality","reflection_quality",
    "subsurface_scatter_quality","tessellation","texture_quality","volumetrics_quality","water_quality",
    "async_compute_enabled","alpha_transmission","bvh_quality","damage_models_enabled","decal_quality",
    "decoration_texture_shift","deepsurface_quality","directional_screen_space_shadow_quality",
    "fur_display_quality","hair_gpu_memory_budget","hair_simulation_quality","grass_lod",
    "object_detail_distance","texture_distance_all","texture_distance_high_mat",
    "texture_distance_medium_mat","texture_distance_low_mat","texture_distance_buildings",
    "texture_distance_objects","texture_distance_hd_models","texture_distance_lone_hd",
    "texture_distance_distant","texture_distance_far_1","texture_distance_far_2","texture_distance_far_3",
    "texture_distance_far_4","small_cull_threshold","texture_upgrades_a_frame",
    "texture_streaming_quality","lens_flares_screen_res_div_exponent","people_texture_limit",
    "people_props_texture_limit","pom_quality","rt_directional_shadows","rt_local_shadows",
    "rt_lod_light_shadows","rt_dynamic_shadows","shadow_alpha_shadow_quality",
    "shadow_alpha_tinted_shadows","shadow_grass_shadows","shadow_long_shadows","shadow_particle_shadows",
    "shadow_soft_shadows","sharpen_intensity","ssro_sample_count","transfer_queues_enabled","tree_quality",
    "tree_tessellation_enabled","imposter_quality","vehicle_lod_bias","vehicle_texture_limit",
    "vehicle_hd_count","volumetrics_lighting_quality","volumetrics_raymarch_resolution_unclamped",
    "water_lighting_quality","water_reflection_res_x","water_reflection_res_y","water_reflection_ssr",
    "water_simulation_quality","water_surface_wave_sim_quality","water_tessellation_quality",
    "weapon_texture_limit","world_height_shadow_quality","map_msaa","vrs_enabled","timecycle_quality",
    "texture_level_bias","language","resolution"
];

/// `auto` or a number, optionally with a second one after `:`, `x` or `/` (`scripts/play-d3d12.ps1`'s pattern).
fn valid_aspect(text: &str) -> bool {
    fn number(text: &str) -> bool {
        let (whole, fraction) = match text.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (text, None),
        };
        !whole.is_empty()
            && whole.chars().all(|c| c.is_ascii_digit())
            && fraction.is_none_or(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()))
    }
    text == "auto"
        || number(text)
        || text
            .split_once([':', 'x', '/'])
            .is_some_and(|(a, b)| number(a) && number(b))
}

/// Part of a card's name, or `#<index>`: letters, digits, spaces and `# . ( ) + - _`.
pub(crate) fn valid_adapter(text: &str) -> bool {
    crate::cards::valid_adapter(text)
}

/// Launcher-only appearance preferences, stored alongside the existing settings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GlassSettings {
    pub frost: f32,
    pub refraction: f32,
    pub highlight: f32,
    pub tint: f32,
    /// Where the light stands, across and down the window from its top left. The rim brightens on the
    /// side facing it and the highlight lands on that side, so glass reads as lit rather than drawn.
    #[serde(skip)]
    pub light: (f32, f32),
    /// How much the edge catches the light. `highlight` strokes the old hairline rim; this is the
    /// whole bevel.
    pub rim: f32,
    /// How far the colour splits across the bevel: warm on the outside, cool within.
    pub fringe: f32,
    /// Where the highlight falls between the middle (0) and the lit rim (1), and how bright it is (1).
    pub specular: (f32, f32),
}

impl Default for GlassSettings {
    fn default() -> Self {
        Self {
            frost: 0.94,
            refraction: 0.48,
            highlight: 0.55,
            tint: 0.46,
            light: (0.5, 0.22),
            rim: 0.44,
            fringe: 0.10,
            specular: (0.85, 0.10),
        }
    }
}

impl GlassSettings {
    fn from_json(value: Option<&serde_json::Value>) -> Self {
        let mut glass: Self = value.cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
        glass.frost = glass.frost.clamp(0.0, 1.0);
        glass.refraction = glass.refraction.clamp(0.0, 1.0);
        glass.highlight = glass.highlight.clamp(0.0, 1.0);
        glass.tint = glass.tint.clamp(0.0, 0.8);
        glass.light = (glass.light.0.clamp(0.0, 1.0), glass.light.1.clamp(0.0, 1.0));
        glass.rim = glass.rim.clamp(0.0, 1.0);
        glass.fringe = glass.fringe.clamp(0.0, 0.6);
        glass.specular = (glass.specular.0.clamp(0.0, 1.0), glass.specular.1.clamp(0.0, 1.0));
        glass
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub game_dir: String,
    pub data_dir: String,
    pub mods_dir: String,
    pub dlss: bool,
    pub ray_tracing: bool,
    pub hardware_rt: bool,
    pub smooth_motion: bool,
    pub precompile: bool,
    pub precompile_all: bool,
    /// "classic" (the usual engine) or "native" (the experimental native engine).
    pub engine: String,
    /// VR mode: PLAY sets `VICKI_VR=1`: Classic presents a head-tracked stereo VR view; Native a virtual screen.
    pub vr: bool,
    pub skip_intro: bool,
    pub use_eight_pipeline_workers: bool,
    pub series_x: bool,
    pub quality: bool,
    pub resolution: String,
    pub capture: bool,
    pub log: bool,
    pub series_s: bool,
    /// PS5 Pro: the Series X console with Victoria's PS5 Pro picture preset (`picture_preset`).
    pub ps5_pro: bool,
    pub dlss_mode: String,
    pub frame_gen: i32,
    pub no_frame_gen: bool,
    pub fsr_frame_gen: bool,
    pub fg_limit: String,
    pub aspect: String,
    pub present_scale: String,
    pub adapter: String,
    pub last_switches: String,
    pub background: String,
    pub glass: GlassSettings,
    pub check_updates: bool,
    pub language: String,
    pub dred: bool,
    pub advanced: String,
    pub kbm_binds: String,
    pub fetch_needed: bool,
    /// F10 options written through to the runtime's settings.ini/menu_style.ini on save and launch.
    pub runtime: RuntimeSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            game_dir: String::new(),
            data_dir: String::new(),
            mods_dir: String::new(),
            dlss: true,
            ray_tracing: false,
            hardware_rt: false,
            smooth_motion: false,
            precompile: true,
            precompile_all: false,
            engine: "classic".into(),
            vr: false,
            skip_intro: true,
            use_eight_pipeline_workers: false,
            series_x: false,
            quality: false,
            resolution: String::new(),
            capture: false,
            log: false,
            series_s: false,
            ps5_pro: false,
            dlss_mode: String::new(),
            frame_gen: 0,
            no_frame_gen: false,
            fsr_frame_gen: false,
            fg_limit: String::new(),
            aspect: String::new(),
            present_scale: String::new(),
            adapter: String::new(),
            last_switches: String::new(),
            background: String::new(),
            glass: GlassSettings::default(),
            check_updates: true,
            language: String::new(),
            dred: false,
            advanced: String::new(),
            kbm_binds: String::new(),
            fetch_needed: true,
            runtime: RuntimeSettings::default(),
        }
    }
}

impl Settings {
    /// The pairs the Tk launcher's `normalise` enforces.
    pub fn normalise(&mut self) {
        if self.series_s {
            self.series_x = false;
            self.ps5_pro = false;
        } else if self.ps5_pro {
            self.series_x = true;
        }
        if !self.precompile {
            self.precompile_all = false;
        }
        if !ENGINES.contains(&self.engine.as_str()) {
            self.engine = "classic".into();
        }
        if !matches!(self.frame_gen, 0 | 2 | 3 | 4 | 5 | 6) {
            self.frame_gen = 0;
        }
        if !ASPECTS.contains(&self.aspect.as_str()) && !valid_aspect(&self.aspect) {
            self.aspect.clear();
        }
        if !valid_adapter(&self.adapter) {
            self.adapter.clear();
        }
        if !RESOLUTIONS.contains(&self.resolution.as_str()) {
            self.resolution.clear();
        }
        if !DLSS_MODES.contains(&self.dlss_mode.as_str()) {
            self.dlss_mode.clear();
        }
        if !PRESENT_SCALES.contains(&self.present_scale.as_str()) {
            self.present_scale.clear();
        }
        if !FG_LIMITS.contains(&self.fg_limit.as_str()) {
            self.fg_limit.clear();
        }
        if !LANGUAGES.contains(&self.language.as_str()) {
            self.language.clear();
        }
        normalise_runtime(&mut self.runtime);
    }

    pub fn load() -> Self {
        if let Ok(text) = fs::read_to_string(config_path())
            && let Some(settings) = Self::settings_from_json(&text)
        {
            return settings;
        }
        if let Some(path) = legacy_config_path()
            && let Ok(text) = fs::read_to_string(path)
            && let Some(settings) = legacy_settings_from_json(&text)
        {
            return settings;
        }
        Self::default()
    }

    fn settings_from_json(text: &str) -> Option<Self> {
        let value = serde_json::from_str::<serde_json::Value>(text).ok()?;
        let object = value.as_object()?;
        let text = |key: &str| {
            object
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        };
        let flag = |key: &str, default: bool| {
            object
                .get(key)
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(default)
        };
        let mut settings = Self {
            game_dir: text("game_dir").unwrap_or_default(),
            data_dir: text("data_dir").unwrap_or_default(),
            mods_dir: text("mods_dir").unwrap_or_default(),
            dlss: flag("dlss", true),
            ray_tracing: flag("ray_tracing", false),
            hardware_rt: flag("hardware_rt", false),
            smooth_motion: flag("smooth_motion", false),
            precompile: flag("precompile", true),
            precompile_all: flag("precompile_all", false),
            engine: text("engine").unwrap_or_else(|| "classic".into()),
            vr: flag("vr", false),
            skip_intro: flag("skip_intro", true),
            use_eight_pipeline_workers: flag("use_eight_pipeline_workers", false),
            series_x: flag("series_x", false),
            quality: flag("quality", false),
            resolution: text("resolution").unwrap_or_default(),
            capture: flag("capture", false),
            log: flag("log", false),
            series_s: flag("series_s", false),
            ps5_pro: flag("ps5_pro", false),
            dlss_mode: text("dlss_mode").unwrap_or_default(),
            frame_gen: object
                .get("frame_gen")
                .and_then(serde_json::Value::as_i64)
                .and_then(|n| i32::try_from(n).ok())
                .unwrap_or(0),
            no_frame_gen: flag("no_frame_gen", false),
            fsr_frame_gen: flag("fsr_frame_gen", false),
            fg_limit: text("fg_limit").unwrap_or_default(),
            aspect: text("aspect").unwrap_or_default(),
            present_scale: text("present_scale").unwrap_or_default(),
            adapter: text("adapter").unwrap_or_default(),
            last_switches: text("last_switches").unwrap_or_default(),
            background: text("background").unwrap_or_default(),
            glass: GlassSettings::from_json(object.get("glass")),
            check_updates: flag("check_updates", true),
            language: text("language").unwrap_or_default(),
            dred: flag("dred", false),
            advanced: text("advanced").unwrap_or_default(),
            kbm_binds: text("kbm_binds").unwrap_or_default(),
            fetch_needed: flag("fetch_needed", true),
            runtime: object
                .get("runtime")
                .cloned()
                .and_then(|v| serde_json::from_value::<RuntimeSettings>(v).ok())
                .unwrap_or_default(),
        };
        settings.aspect = settings.aspect.trim().to_string();
        settings.adapter = settings.adapter.trim().to_string();
        settings.normalise();
        Some(settings)
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let mut text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        text.push('\n');
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(())
    }

    /// Kept from Victoria: writes its F10-style options to the old runtime's settings files.
    /// The Mandy bench never calls this; Mandy keeps its own F1 settings and files.
    pub fn apply_runtime_settings(&self) -> Result<(), String> {
        let profile = runtime_profile_dir(&runtime_data_root(self.data_dir.trim()));
        let settings_path = runtime_settings_path(&profile);
        let menu_path = runtime_menu_path(&profile);
        if let Some(dir) = settings_path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let mut settings_text = read_runtime_file(&settings_path)?;
        if settings_text.trim().is_empty() {
            settings_text = "[picture]\n[untested]\n[layer]\n".to_string();
        }
        let mut menu = read_menu_values(&menu_path);
        let mut changed_settings = false;
        let mut changed_menu = false;

        for key in RUNTIME_KEYS {
            if matches!(key, "language" | "resolution" | "runtime_language" | "runtime_resolution") {
                continue; // handled through the launcher's runtime_* aliases below
            }
            let Some(value) = self.runtime.value(key) else { continue };
            let value = normalise_runtime_value(key, value);
            if value.is_empty() {
                continue;
            }
            if RUNTIME_MENU_KEYS.contains(&key) {
                let stored = decode_menu_value(key, &value);
                if menu_value(&menu, key) != Some(stored.as_str()) {
                    menu.insert(key.to_string(), stored);
                    changed_menu = true;
                }
            } else if set_ini_key(&mut settings_text, key, &value) {
                changed_settings = true;
            }
        }
        // The runtime reads `language` and `resolution` from settings.ini. They are exposed as
        // runtime_language/runtime_resolution so the older launcher fields keep their meaning.
        for (alias, key) in [("runtime_language", "language"), ("runtime_resolution", "resolution")] {
            if let Some(value) = self.runtime.value(alias) {
                let value = normalise_runtime_value(key, value);
                if !value.is_empty() && set_ini_key(&mut settings_text, key, &value) {
                    changed_settings = true;
                }
            }
        }
        if changed_settings {
            write_runtime_file(&settings_path, &settings_text)?;
        }
        if changed_menu {
            let mut out = String::new();
            for (key, value) in &menu {
                out.push_str(&format!("{key} = {value}\r\n"));
            }
            write_runtime_file(&menu_path, &out)?;
        }
        Ok(())
    }

    /// The same value the runtime would use for an F10 key, for display in the launcher before a
    /// write happens. `None` means the runtime has no value and its default applies.
    pub fn runtime_value_for(&self, key: &str) -> Option<String> {
        let own = self.runtime.value(key)?;
        (!own.trim().is_empty()).then(|| normalise_runtime_value(key, own))
    }

    /// Victoria's data folder (`VICKI_DATA_DIR`): the setting, else `%LOCALAPPDATA%\Victoria\data`.
    /// Saves live under `<data>/7952987A/saves` (see [`crate::saves::saves_root`]).
    pub fn data_root(&self) -> PathBuf {
        let dir = self.data_dir.trim();
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
        victoria_data_root()
    }
}

/// Mandy's old Tauri launcher config: `%APPDATA%\app.mandy.launcher\launcher-config.json`,
/// or a portable `launcher-config.json` beside the launcher exe.
fn legacy_config_path() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from))
    {
        candidates.push(dir.join("launcher-config.json"));
    }
    if let Some(dir) = dirs::config_dir() {
        candidates.push(dir.join("app.mandy.launcher").join("launcher-config.json"));
    }
    candidates.into_iter().find(|path| path.is_file())
}

/// Imports the old Mandy launcher's settings: folders, console, skip intro, advanced options
/// and language. Its cache folder becomes `VICKI_CACHE_DIR` in Advanced.
fn legacy_settings_from_json(text: &str) -> Option<Settings> {
    let value = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')).ok()?;
    let paths = value.get("paths");
    let launch = value.get("launch");
    let str_at = |obj: Option<&serde_json::Value>, key: &str| {
        obj.and_then(|v| v.get(key)).and_then(serde_json::Value::as_str).map(str::to_string)
    };
    let mut settings = Settings::default();
    settings.game_dir = str_at(paths, "gameDir").unwrap_or_default();
    settings.data_dir = str_at(paths, "dataDir").unwrap_or_default();
    if let Some(console) = str_at(launch, "console") {
        match console.as_str() {
            "series-x" => {
                settings.series_x = true;
                settings.series_s = false;
            }
            "series-s" => {
                settings.series_s = true;
                settings.series_x = false;
            }
            _ => {}
        }
    }
    if let Some(skip) = launch.and_then(|v| v.get("skipIntro")).and_then(serde_json::Value::as_bool) {
        settings.skip_intro = skip;
    }
    settings.advanced = str_at(launch, "advanced").unwrap_or_default();
    if let Some(cache) = str_at(paths, "cacheDir") {
        let cache = cache.trim();
        if !cache.is_empty() && !settings.advanced.contains("VICKI_CACHE_DIR") {
            if !settings.advanced.trim().is_empty() {
                settings.advanced.push('\n');
            }
            settings.advanced.push_str(&format!("VICKI_CACHE_DIR={cache}"));
        }
    }
    if let Some(language) = value.get("language").and_then(serde_json::Value::as_str) {
        settings.language = language.to_string();
    }
    settings.normalise();
    Some(settings)
}

/// Victoria's default data folder (`VICKI_DATA_DIR`).
pub fn victoria_data_root() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Victoria")
        .join("data")
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Victoria")
}

pub fn config_path() -> PathBuf {
    config_dir().join("launcher.json")
}

pub fn logs_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Victoria")
        .join("logs")
}

pub fn captures_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Victoria")
        .join("captures")
}

pub fn game_exe_present(folder: &str) -> bool {
    !folder.trim().is_empty() && PathBuf::from(folder.trim()).join(EXPECTED_EXE).is_file()
}

pub fn mods_dir_of(settings: &Settings, repo: &std::path::Path) -> PathBuf {
    let dir = settings.mods_dir.trim();
    if dir.is_empty() {
        repo.join("mods")
    } else {
        PathBuf::from(dir)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn runtime_settings_normalise_and_decode_menu_values() {
        let mut r = RuntimeSettings::default();
        r.frame_rate = "Unlimited".into();
        r.frame_generation = "4".into();
        r.upscaler_mode = "  Balanced ".into();
        r.mfg_unlocker = "on".into();
        r.fg_backend = "Streamline".into();
        r.advisor = "off".into();
        r.display_mode = "Borderless".into();
        r.hud_scale = "75".into();
        normalise_runtime(&mut r);
        assert_eq!(r.frame_rate, "unlimited");
        assert_eq!(r.frame_generation, "4x");
        assert_eq!(r.upscaler_mode, "balanced");
        assert_eq!(r.mfg_unlocker, "on");
        assert_eq!(r.fg_backend, "streamline");
        assert_eq!(r.advisor, "off");
        assert_eq!(r.display_mode, "borderless");
        assert_eq!(r.hud_scale, "75%");
        assert_eq!(decode_menu_value("mfg_unlocker", "on"), "1");
        assert_eq!(decode_menu_value("mfg_unlocker", "off"), "0");
        assert_eq!(decode_menu_value("advisor", "off"), "0");
        assert_eq!(decode_menu_value("display_mode", "borderless"), "borderless");
    }

    #[test]
    fn all_runtime_keys_are_reachable_and_choices_cover_every_key() {
        let runtime = RuntimeSettings::default();
        for key in RUNTIME_KEYS {
            assert!(runtime.value(key).is_some(), "missing {}", key);
            assert!(!runtime_choices(key).is_empty(), "no choices for {}", key);
        }
        assert_eq!(runtime_choices("frame_rate").len(), 16);
        assert!(runtime_choices("frame_rate").contains(&"unlimited"));
    }

    #[test]
    fn glass_preferences_keep_defaults_for_old_files_and_bound_saved_values() {
        assert_eq!(GlassSettings::from_json(None), GlassSettings::default());
        let value = serde_json::json!({"frost": 0.4, "refraction": 5.0, "tint": -0.1});
        let glass = GlassSettings::from_json(Some(&value));
        assert_eq!(glass.frost, 0.4);
        assert_eq!(glass.refraction, 1.0);
        assert_eq!(glass.tint, 0.0);
        assert_eq!(glass.highlight, GlassSettings::default().highlight);
        assert_eq!(GlassSettings::from_json(Some(&serde_json::to_value(glass).unwrap())), glass);
    }

    use super::*;

    #[test]
    fn normalise_drops_what_the_script_would_refuse() {
        let mut settings = Settings {
            series_s: true,
            series_x: true,
            precompile: false,
            precompile_all: true,
            frame_gen: 7,
            resolution: "9999".into(),
            dlss_mode: "ultra".into(),
            aspect: "banana".into(),
            adapter: "bad!".into(),
            present_scale: "fit".into(),
            fg_limit: "144".into(),
            ..Settings::default()
        };
        settings.normalise();
        assert!(!settings.series_x);
        assert!(!settings.precompile_all);
        assert_eq!(settings.frame_gen, 0);
        assert!(settings.resolution.is_empty());
        assert_eq!(settings.dlss_mode, "ultra");
        assert!(settings.aspect.is_empty());
        assert!(settings.adapter.is_empty());
        assert_eq!(settings.present_scale, "fit");
        assert!(settings.fg_limit.is_empty());
    }

    #[test]
    fn ps5_pro_is_the_series_x_with_its_picture_preset() {
        let mut pro = Settings { ps5_pro: true, series_s: false, series_x: false, ..Settings::default() };
        pro.normalise();
        assert!(pro.ps5_pro && pro.series_x && !pro.series_s);
        let mut small = Settings { ps5_pro: true, series_s: true, ..Settings::default() };
        small.normalise();
        assert!(small.series_s && !small.ps5_pro && !small.series_x);
        let mut parsed = Settings::settings_from_json(r#"{"ps5_pro": true}"#).unwrap();
        assert!(parsed.ps5_pro && parsed.series_x && !parsed.series_s);
        parsed = Settings::settings_from_json(r#"{"ps5_pro": true, "series_s": true}"#).unwrap();
        assert!(parsed.series_s && !parsed.ps5_pro);
    }

    #[test]
    fn aspect_and_adapter_patterns() {
        for good in ["auto", "16", "21:9", "1.5x2.0", "32/9"] {
            assert!(valid_aspect(good), "{good}");
        }
        for bad in ["16:", ":9", "1.", "banana", "16:9:3"] {
            assert!(!valid_aspect(bad), "{bad}");
        }
        assert!(valid_adapter("NVIDIA GeForce RTX 2080 Ti"));
        assert!(valid_adapter("#1"));
        assert!(!valid_adapter("bad!"));
    }

    #[test]
    fn legacy_mandy_launcher_settings_are_imported() {
        let text = r#"{
            "paths": {"gameDir": "D:\\Games\\Victoria", "dataDir": "D:\\MandyData", "cacheDir": "D:\\MandyCache"},
            "launch": {"console": "series-x", "skipIntro": false, "advanced": "VICKI_FG_LIMIT_FPS=60"}
        }"#;
        let s = legacy_settings_from_json(text).expect("legacy config should import");
        assert_eq!(s.game_dir, r"D:\Games\Victoria");
        assert_eq!(s.data_dir, r"D:\MandyData");
        assert!(s.series_x && !s.series_s);
        assert!(!s.skip_intro);
        assert!(s.advanced.contains("VICKI_FG_LIMIT_FPS=60"));
        assert!(s.advanced.contains(r"VICKI_CACHE_DIR=D:\MandyCache"));
    }

    #[test]
    fn the_defaults_match_the_tk_launcher() {
        let settings = Settings::default();
        assert!(settings.dlss);
        assert!(settings.precompile);
        assert!(settings.check_updates);
        assert!(settings.fetch_needed);
        assert_eq!(settings.frame_gen, 0);
        assert_eq!(settings.fg_limit, "");
        assert_eq!(settings.language, "");
        assert_eq!(settings.engine, "classic");
        assert!(!settings.vr);
    }

    #[test]
    fn vr_mode_is_saved_and_defaults_off() {
        let parsed = Settings::settings_from_json(r#"{"vr": true}"#).unwrap();
        assert!(parsed.vr);
        let missing = Settings::settings_from_json("{}").unwrap();
        assert!(!missing.vr);
        let wrong = Settings::settings_from_json(r#"{"vr": "yes"}"#).unwrap();
        assert!(!wrong.vr);
        let json = serde_json::to_string(&Settings { vr: true, ..Settings::default() }).unwrap();
        assert!(json.contains(r#""vr":true"#), "{json}");
    }

    #[test]
    fn engine_accepts_the_two_engines_and_nothing_else() {
        let mut settings = Settings::default();
        settings.engine = "native".into();
        settings.normalise();
        assert_eq!(settings.engine, "native");
        settings.engine = "banana".into();
        settings.normalise();
        assert_eq!(settings.engine, "classic");
    }
}

