// SPDX-License-Identifier: GPL-3.0-or-later

//! The mod catalogue from `allgta6mods.com`, and what each entry actually needs.
//!
//! The site lists every mod on one page and hosts no files: each entry links to its creator's own
//! GitHub release. So this module reads that one page, keeps the rows in a cache beside
//! `launcher.json`, and classifies each row by the runtime its own text names.
//!
//! Nothing here guesses. A mod is called LARP-compatible only when its listing text says so; the
//! rest are labelled with whatever runtime they do name, or "not stated".

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Where the full listing lives. One request: the page carries all of it, no pagination.
pub const LISTING: &str = "https://allgta6mods.com/mods/";
/// The site's root, for a mod's own page.
const SITE: &str = "https://allgta6mods.com";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Entry {
    /// The last path segment of `/mod/<slug>/`; unique, and what the page is fetched by.
    pub slug: String,
    pub name: String,
    pub author: String,
    pub blurb: String,
    /// The site's category key, such as `mod-menus`; empty when the card had none.
    pub category: String,
    /// The card's platform field, such as `pc` or `ps5 pc`.
    pub platforms: String,
    pub stars: u32,
    /// `YYYY-MM-DD` from the card, or empty.
    pub updated: String,
    /// The creator's repository, such as `ACDevkit/Kerosene`. The listing's cards do not link it, so
    /// this is empty until [`resolve_repo`] reads the mod's own page. Without it a mod cannot be
    /// installed; Open still works.
    #[serde(default)]
    pub repo: String,
    /// Every word of the card, lowercased. What the search box matches and what `support` reads.
    pub text: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Catalog {
    /// When this was read, as `YYYY-MM-DD HH:MM`, for the page to show.
    pub read_at: String,
    pub entries: Vec<Entry>,
}

/// What a mod says it runs on, compared with what this launcher runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Support {
    /// Its own text names LARP.
    Larp,
    /// Its own text names ViceHook, which the Victoria runtime loads natively.
    ViceHook,
    /// Its own text names VISE, which the Victoria runtime supports beside the executable.
    Vise,
    /// Its text names a different runtime, or only builds for a console.
    Elsewhere(String),
    /// It names no runtime at all, so nothing is claimed either way.
    Unknown,
}

impl Support {
    /// Whether Victoria can run a mod that names this runtime.
    pub fn runs_here(&self) -> bool {
        matches!(self, Support::Larp | Support::ViceHook | Support::Vise)
    }
}

impl Entry {
    /// The page to open for this mod, where its author's download is linked.
    pub fn page(&self) -> String {
        format!("{SITE}/mod/{}/", self.slug)
    }

    /// What the entry says it needs. Only the listing's own words are used.
    pub fn support(&self) -> Support {
        // A console-only patch cannot run under a Windows layer whatever else it says.
        if self.platforms.trim() == "ps5" {
            return Support::Elsewhere("PS5 only".into());
        }
        let text = self.text.as_str();
        // `larpcity` is an emulator that carries LARP in its name, so the word boundary matters.
        if has_word(text, "larp") {
            return Support::Larp;
        }
        // ViceHook and VISE run under Victoria now, so they are compatible rather than "elsewhere".
        if has_word(text, "vicehook") {
            return Support::ViceHook;
        }
        if has_word(text, "vise") {
            return Support::Vise;
        }
        // The other named loaders, in the order a reader would recognise them.
        for (needle, name) in [
            ("scripthook", "ScriptHook VI"),
            ("vodka", "VODKA"),
            ("victory", "VIctory"),
            ("darner", "Darner"),
            ("cnf", "CNF"),
            ("jaxe", "Jaxe"),
            ("foxhound", "foxhound"),
        ] {
            if has_word(text, needle) {
                return Support::Elsewhere(name.into());
            }
        }
        Support::Unknown
    }

    /// The category as the page shows it: `mod-menus` reads "Mod menus".
    pub fn category_label(&self) -> String {
        let words: Vec<String> = self
            .category
            .split('-')
            .filter(|w| !w.is_empty())
            .enumerate()
            .map(|(i, w)| {
                let mut chars = w.chars();
                let first = chars.next().map(|c| c.to_string()).unwrap_or_default();
                if i == 0 {
                    // Only the first word is a heading; `menus` stays lower case.
                    first.to_uppercase() + chars.as_str()
                } else {
                    first + chars.as_str()
                }
            })
            .collect();
        words.join(" ")
    }
}

/// Whether `text` contains `word` on its own, not inside a longer one.
fn has_word(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    let start = match text.find(word) {
        Some(start) => start,
        None => return false,
    };
    let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
    let end = start + word.len();
    let after_ok = end >= bytes.len() || !bytes[end].is_ascii_alphanumeric();
    before_ok && after_ok
}

/// Reads every card on the listing page.
pub fn parse_listing(html: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut rest = html;
    // Each card is one `<a class="card" …>…</a>`. Anchoring on the class keeps sidebar links out.
    while let Some(at) = rest.find("<a class=\"card\"") {
        rest = &rest[at + "<a class=\"card\"".len()..];
        let Some(tag_end) = rest.find('>') else { break };
        let tag = &rest[..tag_end];
        let body_end = rest.find("</a>").map(|i| i).unwrap_or(rest.len());
        let body = &rest[..body_end];
        rest = &rest[body_end..];
        if let Some(entry) = card(tag, body) {
            entries.push(entry);
        }
    }
    entries
}

/// One card: its attributes, and the heading, blurb and byline in its body.
fn card(tag: &str, body: &str) -> Option<Entry> {
    let href = attr(tag, "href")?;
    // Only a mod's own address counts; the listing also carries `/category/…` links as cards in the
    // filter bar, and those are not mods.
    let slug = href.strip_prefix("/mod/")?.trim_end_matches('/').to_string();
    if slug.is_empty() {
        return None;
    }
    let name = between(body, "<h3>", "</h3>").map(decode).filter(|s| !s.is_empty());
    let name = name.unwrap_or_else(|| attr(tag, "data-name").unwrap_or_else(|| slug.clone()));
    let blurb = between(body, "<p>", "</p>").map(decode).unwrap_or_default();
    let author = byline(body);
    let stars = attr(tag, "data-stars").and_then(|s| s.parse().ok()).unwrap_or(0);
    let updated = attr(tag, "data-updated")
        .map(|s| s.chars().take(10).collect::<String>())
        .unwrap_or_default();
    let text = attr(tag, "data-text").unwrap_or_default().to_lowercase();
    // The blurb and byline are part of what the entry says, even when `data-text` is short.
    let text = format!("{text} {} {}", blurb.to_lowercase(), author.to_lowercase());
    Some(Entry {
        slug,
        name,
        author,
        blurb,
        category: attr(tag, "data-cat").unwrap_or_default(),
        platforms: attr(tag, "data-plat").unwrap_or_default(),
        stars,
        updated,
        repo: String::new(),
        text,
    })
}

/// The author from a card's byline, which is either plain text (`by NotHGM`) or a link to the
/// author's profile (`by <a …>ACDevkit</a>`).
fn byline(body: &str) -> String {
    // The byline is the last thing in a card's meta row, so the span's end may have been cut off
    // along with anything after a link. The name runs to whichever comes first.
    const MARK: &str = "class=\"by\">";
    let Some(start) = body.find(MARK) else { return String::new() };
    let after = &body[start + MARK.len()..];
    let raw = match after.find("<a ") {
        // `by <a …>Name</a>`, or `by <a …>Name` when the card's body was cut along with the link.
        Some(link) => {
            let name = after[link..].split_once('>').map(|(_, rest)| rest).unwrap_or("");
            name.split_once("</a>").map(|(name, _)| name).unwrap_or(name)
        }
        // `by Name</span>`, which may itself have been cut short.
        None => after.split_once("</span>").map(|(name, _)| name).unwrap_or(after),
    };
    decode(raw).trim_start_matches("by ").trim().to_string()
}

/// The creator's repository from a mod's own page.
///
/// The listing does not link repositories; each mod's page carries a "View source code" and a
/// "Download on GitHub" link to it. The first GitHub profile-shaped link on the page is the one.
pub fn repo_from_page(html: &str) -> String {
    let mut from = 0;
    while let Some(at) = html[from..].find("href=\"https://github.com/") {
        let start = from + at + "href=\"https://github.com/".len();
        let rest = &html[start..];
        let end = rest.find(['"', '\'']).unwrap_or(rest.len());
        let path = rest[..end].trim_end_matches('/');
        let mut parts = path.split('/');
        let (Some(owner), Some(name)) = (parts.next(), parts.next()) else {
            from = start;
            continue;
        };
        // A repository name never carries these; a search or a topic page does.
        let ok = |s: &str| {
            !s.is_empty()
                && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        };
        if ok(owner) && ok(name) {
            return format!("{owner}/{name}");
        }
        from = start;
    }
    String::new()
}

/// Reads one mod's page and keeps its repository in the cache.
pub fn resolve_repo(catalog: &mut Catalog, slug: &str) -> Result<String, String> {
    let html = fetch_text(&format!("{SITE}/mod/{slug}/"))?;
    let repo = repo_from_page(&html);
    if repo.is_empty() {
        return Err(format!("{slug}'s page does not link a GitHub repository."));
    }
    if let Some(entry) = catalog.entries.iter_mut().find(|e| e.slug == slug) {
        entry.repo = repo.clone();
    }
    let _ = save(catalog);
    Ok(repo)
}

/// An attribute's value, with the quotes taken off.
fn attr(tag: &str, name: &str) -> Option<String> {
    let at = tag.find(&format!("{name}=\""))? + name.len() + 2;
    let rest = &tag[at..];
    let end = rest.find('"')?;
    Some(decode(&rest[..end]))
}

/// The text between two markers.
fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let rest = &text[start..];
    let end = rest.find(close)?;
    Some(&rest[..end])
}

/// The handful of entities the listing uses. Anything else is left as it is.
fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let entity_len = rest.find(';').filter(|i| *i <= 10);
        let Some(len) = entity_len else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..len];
        let replaced = match entity {
            "amp" => Some('&'),
            "quot" => Some('"'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "#39" | "apos" => Some('\''),
            "#x27" => Some('\''),
            other => other.strip_prefix('#').and_then(|n| n.parse::<u32>().ok()).and_then(char::from_u32),
        };
        match replaced {
            Some(c) => {
                out.push(c);
                rest = &rest[len + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Where the parsed catalogue is kept, beside `launcher.json`.
pub fn cache_path() -> PathBuf {
    crate::settings::config_path().with_file_name("mods-catalog.json")
}

/// The cached catalogue, if one has been read before.
pub fn load() -> Option<Catalog> {
    let text = std::fs::read_to_string(cache_path()).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save(catalog: &Catalog) -> Result<(), String> {
    let path = cache_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(catalog).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Reads the listing now. Slow (a network round trip), so callers run it off the frame thread.
pub fn fetch() -> Result<Catalog, String> {
    let site = fetch_text(LISTING)?;
    let entries = parse_listing(&site);
    if entries.is_empty() {
        return Err("allgta6mods answered, but no mod cards were on the page. The site's layout may have changed.".into());
    }
    let mut catalog = Catalog { read_at: now(), entries };
    catalog.entries.sort_by(|a, b| b.updated.cmp(&a.updated).then(a.name.cmp(&b.name)));
    let _ = save(&catalog);
    Ok(catalog)
}

/// Where downloads and unpacked archives are kept: the Windows temp folder.
pub fn scratch_dir() -> PathBuf {
    std::env::temp_dir().join("victoria-catalog")
}

/// `YYYY-MM-DD HH:MM`, local time.
fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()
}

/// Downloads `url` as text, through PowerShell.
///
/// The launcher already shells out for everything it runs (see `commands.rs`), and this keeps a TLS
/// stack out of the binary. The child is hidden so no console window flashes up.
fn fetch_text(url: &str) -> Result<String, String> {
    use std::process::Command;
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    let file = dir.join("mods.html");
    let _ = std::fs::remove_file(&file);
    let script = format!(
        "$ProgressPreference='SilentlyContinue'; \
         try {{ Invoke-WebRequest -Uri '{url}' -OutFile '{}' -UseBasicParsing -TimeoutSec 30 }} \
         catch {{ Write-Error $_.Exception.Message; exit 1 }}",
        file.display()
    );
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().map_err(|e| format!("cannot run PowerShell: {e}"))?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        let why = why.trim();
        return Err(if why.is_empty() {
            "allgta6mods could not be reached.".into()
        } else {
            format!("allgta6mods could not be read: {why}")
        });
    }
    std::fs::read_to_string(&file).map_err(|e| format!("cannot read the downloaded page: {e}"))
}

/// The catalogue's answer per row, keyed by slug, so a mod naming many runtimes can be corrected by
/// hand without editing the parser.
type Corrections = BTreeMap<String, Support>;

fn corrections_path() -> PathBuf {
    crate::settings::config_path().with_file_name("mods-catalog-support.json")
}

fn load_corrections() -> Corrections {
    std::fs::read_to_string(corrections_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Writes one hand correction, keeping the others.
fn note_correction(slug: &str, support: &Support) -> Result<(), String> {
    let mut all = load_corrections();
    all.insert(slug.to_string(), support.clone());
    let text = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    std::fs::write(corrections_path(), text).map_err(|e| format!("cannot write: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: &str = r#"<a class="card" href="/mod/kerosene-acdevkit/" data-card data-cat="mod-menus" data-plat="pc" data-stars="537" data-updated="2026-12-13T02:46:47Z" data-name="kerosene" data-text="kerosene gta vi mod menu / trainer for victory, foxhound, darner, larp, ocean drive and vodka acdevkit vicehook">
<div class="card-body"><h3>Kerosene</h3><p>A mod menu.</p>
<div class="meta"><span class="by">by <a href="https://github.com/ACDevkit">ACDevkit</a></span><span class="star">537</span><span class="chip pc">PC</span></div></div></a>"#;

    #[test]
    fn byline_shapes() {
        let plain = r#"<div class="meta"><span class="by">by NotHGM</span><span class="star">1</span></div>"#;
        let linked = r#"<div class="meta"><span class="by">by <a href="https://github.com/ACDevkit">ACDevkit</a></span><span class="star">1</span></div>"#;
        assert_eq!(byline(plain), "NotHGM");
        assert_eq!(byline(linked), "ACDevkit");
    }

    /// A card's body ends at the first `</a>`, so a byline that links the author would cut it short.
    #[test]
    fn a_linked_byline_is_read_whole() {
        let card = r##"<a class="card" href="/mod/k/" data-plat="pc" data-text="a">
<div class="card-body"><h3>K</h3><p>A mod menu.</p>
<div class="meta"><span class="by">by <a href="https://github.com/ACDevkit">ACDevkit</a></span></div></div></a>"##;
        let entries = parse_listing(card);
        assert_eq!(entries[0].author, "ACDevkit");
    }

    #[test]
    fn both_byline_shapes_are_read() {
        let plain = r#"<div class="meta"><span class="by">by NotHGM</span><span class="star">1</span></div>"#;
        assert_eq!(byline(plain), "NotHGM");
        let linked = r#"<div class="meta"><span class="by">by <a href="https://github.com/a">ACDevkit</a></span></div>"#;
        assert_eq!(byline(linked), "ACDevkit");
    }

    #[test]
    fn a_card_reads_its_own_fields() {
        let entries = parse_listing(CARD);
        assert_eq!(entries.len(), 1);
        let e = &entries[0];
        assert_eq!(e.slug, "kerosene-acdevkit");
        assert_eq!(e.name, "Kerosene");
        assert_eq!(e.author, "ACDevkit");
        assert_eq!(e.blurb, "A mod menu.");
        assert_eq!(e.category, "mod-menus");
        assert_eq!(e.platforms, "pc");
        assert_eq!(e.stars, 537);
        assert_eq!(e.updated, "2026-12-13");
        // The listing's cards do not link a repository; that comes from the mod's own page.
        assert_eq!(e.repo, "");
        assert_eq!(e.page(), "https://allgta6mods.com/mod/kerosene-acdevkit/");
        assert_eq!(e.category_label(), "Mod menus");
    }

    #[test]
    fn a_repository_is_read_from_the_mod_page() {
        let page = r#"<a href="https://github.com/ACDevkit/Kerosene/releases/tag/v0.13.0">Download on GitHub</a>
                      <a href="https://github.com/ACDevkit/Kerosene">View source code</a>"#;
        assert_eq!(repo_from_page(page), "ACDevkit/Kerosene");
        // Searches and bare profiles are not repositories.
        assert_eq!(repo_from_page(r#"<a href="https://github.com/search?q=x">x</a>"#), "");
        assert_eq!(repo_from_page(r#"<a href="https://github.com/ACDevkit">x</a>"#), "");
        assert_eq!(repo_from_page("nothing"), "");
    }

    #[test]
    fn a_named_runtime_decides_support_and_larp_wins() {
        let kerosene = parse_listing(CARD).remove(0);
        // It names both LARP and ViceHook; the runtime this launcher is wins.
        assert_eq!(kerosene.support(), Support::Larp);

        let vicehook_only = Entry {
            text: "a plugin for vicehook".into(),
            platforms: "pc".into(),
            ..Default::default()
        };
        assert_eq!(vicehook_only.support(), Support::ViceHook);
        assert!(vicehook_only.support().runs_here());

        let vise_only = Entry {
            text: "a luau script for vise".into(),
            platforms: "pc".into(),
            ..Default::default()
        };
        assert_eq!(vise_only.support(), Support::Vise);
        assert!(vise_only.support().runs_here());

        // Naming both hooks resolves to ViceHook (native DLL/ASI), which Victoria also runs.
        let both = Entry {
            text: "works with vise and vicehook".into(),
            platforms: "pc".into(),
            ..Default::default()
        };
        assert_eq!(both.support(), Support::ViceHook);

        let silent = Entry { text: "a save editor".into(), platforms: "pc".into(), ..Default::default() };
        assert_eq!(silent.support(), Support::Unknown);
        assert!(!silent.support().runs_here());
        assert!(!Support::Elsewhere("VODKA".into()).runs_here());
    }

    #[test]
    fn names_inside_other_words_do_not_count() {
        // `larpcity` is an emulator, not the runtime, and `viseras` is not VISE.
        let city = Entry { text: "for larpcity only".into(), platforms: "pc".into(), ..Default::default() };
        assert_eq!(city.support(), Support::Unknown);
        let visor = Entry { text: "a viseras overlay".into(), platforms: "pc".into(), ..Default::default() };
        assert_eq!(visor.support(), Support::Unknown);
        // A whole word does.
        let real = Entry { text: "works on larp".into(), platforms: "pc".into(), ..Default::default() };
        assert_eq!(real.support(), Support::Larp);
    }

    #[test]
    fn a_console_only_patch_is_not_offered_as_pc() {
        let patch = Entry {
            text: "works on larp".into(),
            platforms: "ps5".into(),
            ..Default::default()
        };
        assert_eq!(patch.support(), Support::Elsewhere("PS5 only".into()));
    }

    #[test]
    fn entities_and_missing_fields_are_handled() {
        let html = r#"<a class="card" href="/mod/x/" data-plat="pc" data-text="a">
<h3>Jack &amp; Jill&#39;s mod</h3><p>Fast &amp; loose</p></a>"#;
        let entries = parse_listing(html);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "Jack & Jill's mod");
        assert_eq!(entries[0].blurb, "Fast & loose");
        // No byline, no category: both are empty rather than invented.
        assert_eq!(entries[0].author, "");
        assert_eq!(entries[0].category_label(), "");
    }

    #[test]
    fn a_card_without_a_slug_is_skipped() {
        assert!(parse_listing(r#"<a class="card" href="/category/tools/"><h3>Tools</h3></a>"#).is_empty());
    }

    #[test]
    fn the_cache_round_trips() {
        let catalog = Catalog {
            read_at: "2026-12-16 10:00".into(),
            entries: parse_listing(CARD),
        };
        let text = serde_json::to_string(&catalog).unwrap();
        let back: Catalog = serde_json::from_str(&text).unwrap();
        assert_eq!(back.entries.len(), 1);
        assert_eq!(back.entries[0].name, "Kerosene");
        assert_eq!(back.read_at, "2026-12-16 10:00");
    }

    /// The real page, when the repository has kept a copy of it beside the crate. This is the test
    /// that catches the site changing its markup, which no fixture can.
    #[test]
    fn the_live_listing_still_parses() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("catalog-sample")
            .join("mods.html");
        let Ok(html) = std::fs::read_to_string(&path) else {
            eprintln!("no {}; skipping", path.display());
            return;
        };
        let entries = parse_listing(&html);
        assert!(entries.len() > 100, "only {} cards parsed", entries.len());
        let kerosene = entries.iter().find(|e| e.slug == "kerosene-acdevkit").expect("Kerosene is listed");
        assert_eq!(kerosene.name, "Kerosene");
        assert_eq!(kerosene.author, "ACDevkit");
        assert_eq!(kerosene.support(), Support::Larp);
        // A card does not carry the repository: that is read from the mod's own page by
        // `resolve_repo`, so it is empty here and an install asks for the page first.
        // Every row has the fields the page draws.
        for e in &entries {
            assert!(!e.slug.is_empty() && !e.name.is_empty(), "{:?} is incomplete", e.slug);
            assert!(!e.page().contains("//mod"), "{} has a broken address", e.slug);
        }
        assert_eq!(entries.iter().filter(|e| e.support() == Support::Larp).count() > 0, true);
    }
}
