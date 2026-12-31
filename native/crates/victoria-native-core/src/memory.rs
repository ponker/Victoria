//! How long the allocator keeps freed pages before Windows gets them back, chosen before the global allocator is first used.
//!
//! From Tequila v1.0.0's `native/crates/larp-core/src/large_pages.rs` (`purge_delay_for`, `mimalloc_purge_delay_ms`; adapted there from larp-more-better
//! v0.6.3, GPL-3.0-or-later): hosts with more than 20 GiB of physical RAM keep freed pages for 5000 ms instead of 200 ms, so pages are not handed back
//! to Windows and taken anew in a row during play; 20 GiB and less keep the conservative 200 ms, so shared video memory spills never compete with kept
//! arenas. `VICKI_MIMALLOC_PURGE_MS` overrides it. Written here: the switch's name (`VICKI_MIMALLOC_PURGE_MS`), the stack-only name lookup and tests.
use std::ffi::c_long;

/// Set before launch: milliseconds, `auto`, or `off`/`false`/`no`.
pub const PURGE_ENV: &str = "VICKI_MIMALLOC_PURGE_MS";
/// mimalloc's `MI_OPTION_PURGE_DELAY` on a PC with 20 GiB of RAM or less: pages go back to Windows after 200 ms.
pub const DEFAULT_PURGE_LOW_RAM_MS: c_long = 200;
/// The same with more than 20 GiB of RAM: 5 s, so freed pages are not handed back and taken anew during play.
pub const DEFAULT_PURGE_HIGH_RAM_MS: c_long = 5000;
/// The physical RAM above which [`DEFAULT_PURGE_HIGH_RAM_MS`] is used.
const TWENTY_GIB: u64 = 20 << 30;
/// What firmware takes of the RAM Windows reports as total, when SMBIOS cannot be asked.
const FIRMWARE_ALLOWANCE: u64 = 512 << 20;

/// `MI_OPTION_PURGE_DELAY` in milliseconds from `said` (`VICKI_MIMALLOC_PURGE_MS`) and the PC's installed physical RAM in bytes.
pub fn purge_delay_for(said: Option<&str>, phys_bytes: u64) -> c_long {
    let default = if phys_bytes > TWENTY_GIB { DEFAULT_PURGE_HIGH_RAM_MS } else { DEFAULT_PURGE_LOW_RAM_MS };
    let Some(v) = said.map(str::trim).filter(|v| !v.is_empty()) else {
        return default;
    };
    if v.eq_ignore_ascii_case("auto") {
        return default;
    }
    if ["off", "false", "no"].iter().any(|w| v.eq_ignore_ascii_case(w)) {
        return DEFAULT_PURGE_LOW_RAM_MS;
    }
    match v.parse::<i64>() {
        Ok(ms) => ms.clamp(-1, 3_600_000) as c_long,
        Err(_) => default,
    }
}

#[repr(C)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}
const _: () = assert!(std::mem::size_of::<MemoryStatusEx>() == 64);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetEnvironmentVariableW(name: *const u16, buffer: *mut u16, size: u32) -> u32;
    fn GetPhysicallyInstalledSystemMemory(total_memory_in_kilobytes: *mut u64) -> i32;
    fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
}

/// Installed physical RAM in bytes, from SMBIOS (with [`FIRMWARE_ALLOWANCE`] added when SMBIOS cannot be asked). Stack only: no allocator.
fn physical_ram_bytes() -> u64 {
    let mut kb = 0u64;
    // SAFETY: stack out-parameter for SMBIOS installed physical memory in KiB.
    if unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) } != 0 && kb != 0 {
        return kb.saturating_mul(1024);
    }
    let mut status = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    // SAFETY: `length` is set to `sizeof(MEMORYSTATUSEX)`; the call fills the structure it names.
    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 && status.total_phys != 0 {
        return status.total_phys.saturating_add(FIRMWARE_ALLOWANCE);
    }
    0
}

/// Stack-only query for `mi_option_set_default(MI_OPTION_PURGE_DELAY, ...)` before the global allocator is first used.
pub fn mimalloc_purge_delay_ms() -> c_long {
    let phys = physical_ram_bytes();
    let mut wide = [0u16; 64];
    let mut name = [0u16; 32];
    if PURGE_ENV.len() >= name.len() {
        return purge_delay_for(None, phys);
    }
    for (dst, &byte) in name.iter_mut().zip(PURGE_ENV.as_bytes()) {
        *dst = byte as u16;
    }
    // SAFETY: a NUL-terminated UTF-16 name on the stack and a stack destination buffer.
    let len = unsafe { GetEnvironmentVariableW(name.as_ptr(), wide.as_mut_ptr(), wide.len() as u32) } as usize;
    if len == 0 || len >= wide.len() {
        return purge_delay_for(None, phys);
    }
    let mut ascii = [0u8; 64];
    for (dst, &ch) in ascii[..len].iter_mut().zip(&wide[..len]) {
        *dst = if ch <= 0x7f { ch as u8 } else { b'?' };
    }
    purge_delay_for(std::str::from_utf8(&ascii[..len]).ok(), phys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purge_delay_scales_with_physical_ram_above_20_gib_and_honors_overrides() {
        let low = 8u64 << 30;
        let sixteen = 16u64 << 30;
        let twenty = TWENTY_GIB;
        let twenty_four = 24u64 << 30;
        let high = 32u64 << 30;

        assert_eq!(purge_delay_for(None, low), 200);
        assert_eq!(purge_delay_for(None, sixteen), 200);
        assert_eq!(purge_delay_for(None, twenty), 200);
        assert_eq!(purge_delay_for(None, twenty + 1), 5000);
        assert_eq!(purge_delay_for(None, twenty_four), 5000);
        assert_eq!(purge_delay_for(None, high), 5000);

        for auto in ["", "  ", "auto", " AUTO "] {
            assert_eq!(purge_delay_for(Some(auto), sixteen), 200);
            assert_eq!(purge_delay_for(Some(auto), twenty_four), 5000);
        }
        for off in ["off", " OFF ", "false", "no"] {
            assert_eq!(purge_delay_for(Some(off), high), 200);
            assert_eq!(purge_delay_for(Some(off), low), 200);
        }
        assert_eq!(purge_delay_for(Some("0"), high), 0);
        assert_eq!(purge_delay_for(Some("200"), high), 200);
        assert_eq!(purge_delay_for(Some(" 2500 "), low), 2500);
        assert_eq!(purge_delay_for(Some("-1"), low), -1);
        assert_eq!(purge_delay_for(Some("-99"), high), -1);
        assert_eq!(purge_delay_for(Some("99999999"), low), 3_600_000);
        assert_eq!(purge_delay_for(Some("invalid"), sixteen), 200);
        assert_eq!(purge_delay_for(Some("invalid"), high), 5000);

        let detected = physical_ram_bytes();
        assert!(detected > 0);
        if std::env::var_os(PURGE_ENV).is_none() {
            assert_eq!(mimalloc_purge_delay_ms(), purge_delay_for(None, detected));
        }
    }
}
