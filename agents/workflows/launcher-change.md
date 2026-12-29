# Workflow: glass launcher change

From `launcher/victoria-glass`:

1. `cargo test --locked`
2. `cargo build --locked --release`
3. Copy `target/release/victoria-glass.exe` to the root `Victoria Launcher.exe` and to
   `launcher/victoria-glass/target/release/victoria-glass.exe`; compare `ls -l --time-style=long-iso`.
   (`launcher\build-exe.cmd` does build and copy.) A separate `CARGO_TARGET_DIR` is faster but still copy both paths.
4. `cd /d/Victoria-Mandy-Bench && python -I tools/no-game-data/check_no_game_data.py <changed files>`.
5. If the UI changed, do not say it looks right: say it was not viewed, or look at a screenshot.

Rules: keep the preload window behavior and the measured panel sizes (see `AGENTS.md` and the Glass launcher
section of `BENCH.md`). Do not touch the legacy Tauri launcher or run pnpm.
