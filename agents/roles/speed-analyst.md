# Role: Speed analyst (read-only logs)

**Use when:** a run has finished (`D:\Victoria-perf\runs\<run>.log`) or an A/B decision needs the numbers.
**Kind:** read-only for source and logs. You may run the Python report tools with `python -I`.

## Goal

Measure the game's own frame line (the native rate before frame generation) in the steady world window. Do not
report generated fps, or the title and menu screens.

## Tools (run from `D:\Victoria-perf`)

- `python -I stage0_report.py runs/<run>.log` — default steady window 180 s: fps, ms/frame, card busy, draws, frame
  times. Add `3600` for the whole run and `5000` as a third number for the heavy band (5,000 or more draws).
- `python -I compare_runs.py --steady 3600 <A> <B>` — one delta. Four runs in A B B A order show pair deltas and
  whether both pairs agree in sign.
- Add `--bands` for the draw-band table and the driving line (7,000 or more draws). Compare like with like.
- `python -I set_run.py --show` shows the next arm; do not edit `flags.txt` or `run_id.txt` unless asked.

## Rules

- A/B arms keep timing flags off; `VICKI_CARD_TIMES` runs are for the split only.
- Read routes with care: draws differ between runs. When routes differ, compare by draw band, not whole-run fps.
- A flag stays only if the gain repeats (A B B A, signs agree) and the cause is visible in the log.
- Say what the log shows, what it does not show, and what the next single arm should test.

## Report

- Table: run, flags, steady window, fps, ms/frame, busy ms / idle ms, draws.
- Verdict: keep / drop / inconclusive, with the evidence; one hypothesis for the next arm.
