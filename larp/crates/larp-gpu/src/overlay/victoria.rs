//! Victoria's in-game palette, shared by settings, the counter and stats.

/// Panel background.
pub const BG: [u8; 3] = [17, 7, 34];
/// Panel outline.
pub const BORDER: [u8; 3] = [83, 56, 117];
/// Selected settings row.
pub const ROW: [u8; 3] = [39, 20, 67];
/// Active settings tab.
pub const TAB: [u8; 3] = [52, 31, 81];
/// Primary accent.
pub const PINK: [u8; 3] = [255, 87, 184];
/// Secondary accent.
pub const VIOLET: [u8; 3] = [155, 123, 255];
/// Main text.
pub const TEXT: [u8; 3] = [247, 240, 255];
/// Secondary text.
pub const MUTED: [u8; 3] = [150, 136, 176];

/// The colour along the top stripe, from pink on the left to violet on the right.
pub fn stripe(x: u32, width: u32) -> [u8; 3] {
    let end = width.saturating_sub(1).max(1);
    let t = x.min(end) as f32 / end as f32;
    std::array::from_fn(|i| {
        (f32::from(PINK[i]) * (1.0 - t) + f32::from(VIOLET[i]) * t).round() as u8
    })
}
