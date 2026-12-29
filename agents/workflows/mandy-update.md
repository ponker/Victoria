# Workflow: bring in a Mandy update

Read `AGENTS.md` (Updating from Mandy), `CONTRIBUTING.md`, and `git show <tag>:AGENTS.md` first.

1. `python -I /d/Victoria-perf/mandy_cherry.py report <tag> [--base <prev>]`; keep the report in `/d/Victoria-perf/`.
2. Review new / clean / merge / conflict / removed. Never reset or clean the tree.
3. Apply: `python -I /d/Victoria-perf/mandy_cherry.py apply <tag> [--base <prev>] [--only <substr>]`.
4. Resolve conflicts by hand, keeping fork edits; check `Cargo.lock` workspace versions, locale JSON, and that no
   conflict markers remain.
5. Focused tests and the data check; build once only when asked. Update README versions, `AGENTS.md` state,
   `BENCH.md` record, and the vault.
6. State the shader and pipeline cache impact and what was not run.
