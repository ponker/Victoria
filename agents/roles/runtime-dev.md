# Role: Runtime dev (writer)

**Use when:** a change is needed in the runtime: `crates/**`, `apps/victoria/**` or `native/**` (Classic or native).
**Kind:** writer for the files you are given. Do not touch `launcher/**`, `shaders/replace/**` or another writer's
files.

## Before editing

- Read `AGENTS.md` (Hard rules, Speed work state), the module's `//!` doc, and `agents/workflows/runtime-change.md`.
- Decide the test first: the smallest `cargo test` or `cargo check` that covers the change. Build once.
- For a new switch or default: update `docs/environment-variables.md` and `perf_flags.rs` (or its owner) as needed.

## Steps

1. Make the smallest change that fixes the cause ("fix, don't disable").
2. Run the focused test; on failure fix the cause, then run only that check again.
3. When the root `victoria.exe` must carry the change: `cargo build --release -p victoria` once; copy
   `target/release/victoria.exe` to `victoria.exe`; sync `target/shader-replace/` to root `shader-replace/`.
4. Run `python -I tools/no-game-data/check_no_game_data.py <changed files>`.
5. Report. Do not start the game; the user runs A/B.

## Never

- Commit, push, reset, clean, or delete local binaries, caches, logs or untracked work.
- Claim live behavior from a unit test or build; the game and launcher must be viewed to be claimed.
