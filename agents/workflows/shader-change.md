# Workflow: shader change or port

Run commands from the repo root, `/d/Victoria-Mandy-Bench`.

1. Confirm the family in `shaders/replace/` and what the current runs report (`shader replaced hash=...`).
2. Sources are `.hlsl` and their text sidecars. Keep the upstream licence and add the credit to `docs/credits.md`.
   No binary shader or game bytes in the repo or vault.
3. Build once: `cargo build --release -p victoria`; copy `victoria.exe` and `target/shader-replace/` to the root.
4. Run the data check on the changed files.
5. After the user's run: check the log for `usable=<n> ... refused=0` and `shader replaced hash="<id>"` lines. The
   speed analyst compares card busy at equal draws (`compare_runs.py --bands`).
6. Record the shader and pipeline cache impact (NONE / PARTIAL / FULL) and the result.
