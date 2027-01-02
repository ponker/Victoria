//! Victoria Mandy Bench defaults.
//!
//! The bench fork turns on five existing runtime tunables before the runtime reads the
//! environment. A value that is already set in the environment wins, so launcher
//! settings and direct starts can still override any default.
//!
//! - `VICKI_ALIAS_SHARE=1`: share the alias pool's host copies on every card.
//! - `VICKI_KEPT_MIPS_MB=256`: keep at most 256 MiB of mip levels.
//! - `VICKI_DRIVER_CACHE_TRIM=1`: trim the driver shader cache after startup.
//! - `VICKI_RESIDENCY_TITLE_HEAP=1`: keep the title's 174 MB graphics heap at the
//!   render targets' `HIGH` residency priority on a nearly full card.
//! - `VICKI_MENU=0`: keep Mandy's built-in F4 trainer off; the bench's F4 menu is Menyoo DX12.

/// The defaults this fork supplies, in the order [`missing_defaults`] returns them.
pub const BENCH_DEFAULTS: [(&str, &str); 5] = [
    ("VICKI_ALIAS_SHARE", "1"),
    ("VICKI_KEPT_MIPS_MB", "256"),
    ("VICKI_DRIVER_CACHE_TRIM", "1"),
    ("VICKI_RESIDENCY_TITLE_HEAP", "1"),
    ("VICKI_MENU", "0"),
];

/// The defaults whose variable `is_set` reports as unset.
pub fn missing_defaults<F>(is_set: F) -> Vec<(&'static str, &'static str)>
where
    F: Fn(&str) -> bool,
{
    BENCH_DEFAULTS
        .into_iter()
        .filter(|(name, _)| !is_set(name))
        .collect()
}

/// Set the bench defaults for variables that are not set in the process environment.
///
/// Call once at the top of `main`, before any thread starts or any other code reads
/// the environment.
pub fn apply_env_defaults() {
    for (name, value) in missing_defaults(|name| std::env::var_os(name).is_some()) {
        // SAFETY: `main` calls this before it starts a thread or reads another
        // environment variable, so no other thread can access the environment.
        unsafe {
            std::env::set_var(name, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BENCH_DEFAULTS, missing_defaults};

    #[test]
    fn fills_only_the_unset_variables() {
        let found = missing_defaults(|name| name == "VICKI_KEPT_MIPS_MB");
        assert_eq!(
            found,
            vec![
                ("VICKI_ALIAS_SHARE", "1"),
                ("VICKI_DRIVER_CACHE_TRIM", "1"),
                ("VICKI_RESIDENCY_TITLE_HEAP", "1"),
                ("VICKI_MENU", "0"),
            ]
        );
    }

    #[test]
    fn keeps_every_existing_value() {
        assert!(missing_defaults(|_| true).is_empty());
    }

    #[test]
    fn all_five_defaults_are_present() {
        let all = missing_defaults(|_| false);
        assert_eq!(all, BENCH_DEFAULTS.to_vec());
        assert_eq!(all.len(), 5);
    }
}
