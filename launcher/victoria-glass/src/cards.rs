// SPDX-License-Identifier: GPL-3.0-or-later

//! The graphics cards Windows has drivers for, and what a start may ask of them. This is the Rust side of
//! `tools/victoria_launcher.py`'s `read_display_class`, `card_entries`, `card_facts`, `for_card`, `card_mask`,
//! `needed_files` and `adapter_options`.

use crate::settings::Settings;
use std::path::Path;

/// One display adapter from the registry's display class.
#[derive(Clone, Debug)]
pub struct Card {
    pub name: String,
    pub memory: u64,
}

impl Card {
    pub fn vendor(&self) -> &'static str {
        card_vendor(&self.name)
    }
}

/// What the Settings rules know of the card the game runs on (`card_facts`).
#[derive(Clone, Debug)]
pub struct CardFacts {
    /// A card was read at all.
    pub known: bool,
    /// An NVIDIA card is among the judged cards.
    pub nvidia: bool,
    pub vendor: String,
    /// The largest `qwMemorySize` of the display class, in bytes (play-nvidia.ps1's `$vram`).
    pub vram: u64,
    /// The names of the judged cards.
    pub names: Vec<String>,
}

impl Default for CardFacts {
    fn default() -> Self {
        Self {
            known: false,
            nvidia: true,
            vendor: String::new(),
            vram: 0,
            names: Vec::new(),
        }
    }
}

/// The display class's subkeys: `{"DriverDesc", "MatchingDeviceId", qwMemorySize}`.
#[cfg(windows)]
pub fn read_entries() -> Vec<Card> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    const DISPLAY_CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    const CARD_MEMORY: &str = "HardwareInformation.qwMemorySize";

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(root) = hklm.open_subkey(DISPLAY_CLASS) else {
        return Vec::new();
    };
    let mut cards = Vec::new();
    for name in root.enum_keys().flatten() {
        if !name.chars().all(|c| c.is_ascii_digit()) {
            continue; // Configuration, Properties
        }
        let Ok(key) = root.open_subkey(&name) else {
            continue;
        };
        let driver = key.get_value::<String, _>("DriverDesc").unwrap_or_default();
        let driver = driver.trim().to_string();
        if driver.is_empty() || driver.to_ascii_lowercase().starts_with("microsoft ") {
            continue;
        }
        let device = key
            .get_value::<String, _>("MatchingDeviceId")
            .unwrap_or_default();
        if !device.is_empty() && !device.to_ascii_lowercase().starts_with("pci\\") {
            continue; // a virtual display, not a card on the PCI bus
        }
        let memory = match key.get_raw_value(CARD_MEMORY) {
            Ok(value) if value.bytes.len() == 8 => {
                let bytes: [u8; 8] = value.bytes.as_ref().try_into().unwrap_or([0; 8]);
                u64::from_le_bytes(bytes)
            }
            _ => 0,
        };
        if !cards
            .iter()
            .any(|card: &Card| card.name.eq_ignore_ascii_case(&driver))
        {
            cards.push(Card {
                name: driver,
                memory,
            });
        }
    }
    cards
}

#[cfg(not(windows))]
pub fn read_entries() -> Vec<Card> {
    Vec::new()
}

/// `"nvidia"`, `"amd"` or `"intel"` from a card's name; `""` for another maker.
pub fn card_vendor(name: &str) -> &'static str {
    let low = name.to_ascii_lowercase();
    if low.contains("nvidia") {
        "nvidia"
    } else if low.contains("amd") || low.contains("radeon") {
        "amd"
    } else if low.contains("intel") {
        "intel"
    } else {
        ""
    }
}

/// The facts about the card the game runs on (`card_facts`). `adapter` is the Graphics card list's value: the
/// cards whose name contains it (any case) are judged; without one, or when no card has it, every card.
pub fn facts_from(entries: &[Card], adapter: &str) -> CardFacts {
    let vram = entries.iter().map(|card| card.memory).max().unwrap_or(0);
    if entries.is_empty() {
        return CardFacts {
            known: false,
            nvidia: true,
            vendor: String::new(),
            vram,
            names: Vec::new(),
        };
    }
    let wanted = adapter.trim().to_lowercase();
    let mut judged: Vec<&Card> = if wanted.is_empty() {
        entries.iter().collect()
    } else {
        entries
            .iter()
            .filter(|card| card.name.to_lowercase().contains(&wanted))
            .collect()
    };
    if judged.is_empty() {
        judged = entries.iter().collect();
    }
    let vendors: Vec<&str> = judged.iter().map(|card| card.vendor()).collect();
    let nvidia = vendors.contains(&"nvidia");
    let vendor = if nvidia {
        "nvidia".to_string()
    } else {
        vendors
            .iter()
            .find(|v| !v.is_empty())
            .map(|v| v.to_string())
            .unwrap_or_default()
    };
    CardFacts {
        known: true,
        nvidia,
        vendor,
        vram,
        names: judged.iter().map(|card| card.name.clone()).collect(),
    }
}

/// `ADAPTER` in the Tk launcher: part of a card's name, or `#<index>`.
pub fn valid_adapter(text: &str) -> bool {
    text.chars().count() <= 64
        && text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | ' ' | '#' | '.' | '(' | ')' | '+' | '-'))
}

/// What `-Adapter` gets for the card `name`: the name itself when it fits, else its longest part that does.
pub fn adapter_value(name: &str) -> String {
    let name = name.trim();
    if valid_adapter(name) {
        return name.to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() || matches!(c, '_' | ' ' | '#' | '.' | '(' | ')' | '+' | '-') {
            current.push(c);
        } else if !current.is_empty() {
            parts.push(current.trim().to_string());
            current.clear();
        }
    }
    if !current.is_empty() {
        parts.push(current.trim().to_string());
    }
    parts.sort_by_key(|part| std::cmp::Reverse(part.len()));
    let best: String = parts
        .first()
        .map(|part| part.chars().take(64).collect())
        .unwrap_or_default();
    let best = best.trim().to_string();
    if valid_adapter(&best) {
        best
    } else {
        String::new()
    }
}

/// The Graphics card list as (value, label): Default, each card by its name, then the saved value when no card
/// gives it (`adapter_options`).
pub fn adapter_options(entries: &[Card], saved: &str) -> Vec<(String, String)> {
    let mut options: Vec<(String, String)> = vec![(String::new(), "Default".into())];
    for card in entries {
        let value = adapter_value(&card.name);
        if !value.is_empty() && !options.iter().any(|(v, _)| *v == value) {
            options.push((value, card.name.clone()));
        }
    }
    if !saved.is_empty() && !options.iter().any(|(v, _)| v == saved) {
        options.push((saved.to_string(), saved.to_string()));
    }
    options
}

/// The settings PLAY passes on `card` (`for_card`): without an NVIDIA card, DLSS, its mode, DLSS frame
/// generation's multiplier and Smooth Motion are off; the saved settings keep their values.
pub fn for_card(settings: &Settings, card: &CardFacts) -> Settings {
    if card.nvidia {
        return settings.clone();
    }
    let hidden = settings.dlss && !settings.dlss_mode.is_empty();
    let mut run = settings.clone();
    run.dlss = false;
    run.dlss_mode.clear();
    run.smooth_motion = false;
    if !run.no_frame_gen && !run.fsr_frame_gen {
        run.frame_gen = 0;
    }
    if hidden
        && run.series_s
        && !run.resolution.is_empty()
        && run.resolution.chars().all(|c| c.is_ascii_digit())
        && run.resolution.parse::<u32>().unwrap_or(0) > 1080
    {
        run.resolution.clear();
    }
    run
}

/// The `-CardMask` of a start on `card`: the switches an NVIDIA card's F1 menu must leave alone, without one.
pub fn card_mask(card: &CardFacts) -> Vec<String> {
    if card.nvidia {
        Vec::new()
    } else {
        ["NoDlss", "NoFrameGen", "SmoothMotion"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    }
}

/// `play-nvidia.ps1`'s test for DLSS frame generation's cards: `$card -match 'RTX\s*(40|50)\d\d'`.
fn dlss_fg_card(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    let mut rest = low.as_str();
    while let Some(pos) = rest.find("rtx") {
        let after = rest[pos + 3..].trim_start();
        let bytes = after.as_bytes();
        if bytes.len() >= 4
            && (bytes[0] == b'4' || bytes[0] == b'5')
            && bytes[1] == b'0'
            && bytes[2].is_ascii_digit()
            && bytes[3].is_ascii_digit()
        {
            return true;
        }
        rest = &rest[pos + 3..];
    }
    false
}

pub fn dlss_present(repo: &Path) -> bool {
    let sdk = repo.join("d3d12").join("nvidia-sdk");
    [
        ["DLSS", "lib", "Windows_x86_64", "x64", "nvsdk_ngx_d.lib"].as_slice(),
        ["DLSS", "lib", "Windows_x86_64", "rel", "nvngx_dlss.dll"].as_slice(),
        ["Streamline", "bin", "x64", "sl.interposer.dll"].as_slice(),
    ]
    .iter()
    .all(|rel| rel.iter().fold(sdk.clone(), |path, part| path.join(part)).is_file())
}

pub fn fidelityfx_present(repo: &Path) -> bool {
    let dir = repo
        .join("d3d12")
        .join("amd-sdk")
        .join("FidelityFX")
        .join("bin");
    ["amd_fidelityfx_loader_dx12.dll", "amd_fidelityfx_framegeneration_dx12.dll"]
        .iter()
        .all(|name| dir.join(name).is_file())
}

/// The fetches (`tool_command` names) a start needs and that are not done yet (`needed_files`).
pub fn needed_files(card: &CardFacts, repo: &Path, settings: &Settings) -> Vec<&'static str> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let mut needed = Vec::new();
    let mut fsr = settings.fsr_frame_gen;
    if card.known {
        let uses_dlss =
            settings.dlss || !(settings.no_frame_gen || settings.fsr_frame_gen);
        if card.nvidia
            && card.names.iter().any(|name| name.to_lowercase().contains("rtx"))
            && uses_dlss
            && !dlss_present(repo)
        {
            needed.push("get_dlss");
        }
        if !card.names.iter().any(|name| dlss_fg_card(name)) {
            fsr = true;
        }
    }
    if fsr && !fidelityfx_present(repo) {
        needed.push("get_fidelityfx");
    }
    needed
}

/// The note under Frame generation when FSR 3 is chosen and AMD's DLLs are not here.
pub fn fsr3_note(fg_mode: &str, present: bool, fetch: bool) -> Option<&'static str> {
    if fg_mode != "fsr" || present {
        return None;
    }
    if fetch {
        Some("AMD's FSR 3 files are not here yet: PLAY downloads them first (about 29 MB).")
    } else {
        Some("AMD's FSR 3 files are not here, so FSR 3 stays off: Tools > Fetch AMD FidelityFX files.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, memory: u64) -> Card {
        Card {
            name: name.into(),
            memory,
        }
    }

    #[test]
    fn vendors_and_fg_cards() {
        assert_eq!(card_vendor("NVIDIA GeForce RTX 2080 Ti"), "nvidia");
        assert_eq!(card_vendor("AMD Radeon RX 7900 XTX"), "amd");
        assert_eq!(card_vendor("Intel(R) Arc(TM) A770"), "intel");
        assert_eq!(card_vendor("Microsoft Basic Render Driver"), "");
        assert!(dlss_fg_card("NVIDIA GeForce RTX 4070"));
        assert!(dlss_fg_card("NVIDIA GeForce RTX 5090"));
        assert!(dlss_fg_card("NVIDIA GeForce RTX 4090 Ti"));
        assert!(!dlss_fg_card("NVIDIA GeForce RTX 3080"));
        assert!(!dlss_fg_card("NVIDIA GeForce RTX 2080 Ti"));
    }

    #[test]
    fn a_non_nvidia_card_turns_dlss_off() {
        let entries = vec![card("AMD Radeon RX 7900 XTX", 24 << 30)];
        let facts = facts_from(&entries, "");
        assert!(facts.known);
        assert!(!facts.nvidia);
        assert_eq!(facts.vendor, "amd");
        let settings = Settings {
            dlss: true,
            dlss_mode: "quality".into(),
            smooth_motion: true,
            frame_gen: 4,
            series_s: true,
            resolution: "1440".into(),
            ..Settings::default()
        };
        let run = for_card(&settings, &facts);
        assert!(!run.dlss);
        assert!(run.dlss_mode.is_empty());
        assert!(!run.smooth_motion);
        assert_eq!(run.frame_gen, 0);
        assert!(run.resolution.is_empty());
        assert_eq!(card_mask(&facts), ["NoDlss", "NoFrameGen", "SmoothMotion"]);
        // The saved settings keep their values.
        assert!(settings.dlss);
        assert_eq!(settings.frame_gen, 4);
    }

    #[test]
    fn adapter_choices_keep_a_long_name_usable() {
        assert_eq!(adapter_value("NVIDIA GeForce RTX 2080 Ti"), "NVIDIA GeForce RTX 2080 Ti");
        let value = adapter_value("NVIDIA GeForce RTX 2080 Ti (rev. 1.0)");
        assert!(valid_adapter(&value));
        let entries = vec![card("NVIDIA GeForce RTX 2080 Ti", 11 << 30)];
        let options = adapter_options(&entries, "#1");
        assert_eq!(options[0].0, "");
        assert_eq!(options.last().unwrap().0, "#1");
    }
}
