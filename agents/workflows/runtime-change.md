# Workflow: runtime change

Run commands from the repo root, `/d/Victoria-Mandy-Bench`.

1. Decide the test first. Read the module `//!` doc and the call path (scout if needed).
2. Edit only the files you own. Fix the cause; do not disable a feature.
3. Smallest check:
   - `cargo test -p <crate> <filter>` or `cargo test --release -p victoria-gpu --lib -- <filter>`
   - `cargo check -p victoria --bin victoria` for a type check
   - F3 overlay: `cargo test -p larp-overlay` and `cargo test -p victoria-gpu overlay::`
   - F1 / F4 menus: `cargo test -p victoria-menu`
   - mods and native: `cargo test --release -p victoria --bin victoria -- mods:: mod_files:: native::`
4. Build once when the root exe must change: `cargo build --release -p victoria`; copy
   `target/release/victoria.exe` to `victoria.exe`; sync `target/shader-replace/` to root `shader-replace/` if the
   build touched it.
5. `python -I tools/no-game-data/check_no_game_data.py <changed files>`.
6. Record with `session-end.md`. The game and launcher stay unverified unless the user ran or viewed them.
