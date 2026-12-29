# Workflow: speed A/B loop

Goal: a steady 30 fps on the game's own frame line (before frame generation): 1920x1080, DLSS Quality, frame
generation 3x, ray tracing on, fps limit off. Current: about 25 to 26 fps and GPU-bound; see
`D:\vicki\10 Bench\Bench Speed Work.md`.

1. Hypothesis first: one flag or one code change. Write what result would confirm it.
2. Set the arm from `D:\Victoria-perf`: `python -I set_run.py <run_id> [VICKI_NAME=value ...]`, then check with
   `./run_test.cmd check`. The base environment comes from `run_test.cmd`; no timing flag in an A/B arm.
3. The user runs `run_test.cmd` (double-click), plays, and closes the game normally. Do not start it yourself unless
   the user asks.
4. When `runs/<run_id>.log` and `.report.txt` exist:
   - `python -I stage0_report.py runs/<run_id>.log` (default 180 s) and with `3600` for the whole run.
   - `python -I compare_runs.py --steady 3600 [--bands] <base> <arm>`; use A B B A order for a switch that stays.
   - Compare by draw band when routes differ. Check idle ms and preparing ms, not only fps.
5. Verdict: keep / drop / inconclusive. Record it in `Bench Speed Work.md`, `Bench Log.md`, `BENCH.md` and the
   `AGENTS.md` result bullet. Set the next arm with `set_run.py`.

Traps:

- `VICKI_CARD_TIMES=1` adds about +24 ms/frame; `light` adds about 1 to 2 ms plus read-backs. Timer runs are not
  speed tests.
- The default 180 s window can be tiny when world frames end early; pass `3600` for the whole run.
- Old logs differ by base; never compare fps without draws.
- The frame line with 3,000 or more draws is world play; lower counts are menus or loading.
