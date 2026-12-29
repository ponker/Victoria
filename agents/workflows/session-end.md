# Workflow: session end

1. Run the checks the change needs: one focused test or build, and the data check after any edit (from the repo
   root): `python -I tools/no-game-data/check_no_game_data.py <changed and new files>`.
2. Update the records (scribe): `BENCH.md` entry, short facts in `AGENTS.md`, vault `Bench State.md` and a dated
   entry in `Bench Log.md`. Update `Bench Speed Work.md` if a run finished.
3. Make sure no scratch files are left in the repo or next to the game.
4. Final reply, English only, short: what changed, what passed, what failed, what was not checked. No commit unless
   the user asks.
