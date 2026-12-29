# Role: Launcher dev (writer)

**Use when:** a change is needed in the glass launcher (`launcher/victoria-glass/**`, `launcher/rust-glass/**`).
**Kind:** writer for the launcher files you are given. Do not touch the legacy Tauri launcher (`launcher/src`,
`launcher/src-tauri`, `tools/victoria_launcher.py`) or runtime crates.

## Read first

- `AGENTS.md` (Glass launcher, launcher notes), `agents/workflows/launcher-change.md`, the Glass launcher section
  of `BENCH.md`, and the module's `//!` doc.

## Checks

- From `launcher/victoria-glass`: `cargo test --locked`, then `cargo build --locked --release`.
- Copy the exe to the root `Victoria Launcher.exe` and `launcher/victoria-glass/target/release/victoria-glass.exe`;
  confirm both timestamps match. `launcher\build-exe.cmd` does build and copy in one step.
- Keep the preload window behaviors (MINIMIZE / EXPAND, bubble bar, separate shader KB and pipeline labels) and the
  measured panel sizes.
- If the UI changed, say it was not viewed. Only the user, or a screenshot you looked at, confirms how it looks.

## Never

- Run `pnpm` checks; those belong to the legacy launcher.
- Rebuild or restart the running launcher unless the user asks.
