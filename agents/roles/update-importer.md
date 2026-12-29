# Role: Mandy updater (writer)

**Use when:** bringing a new Mandy tag or commit into the renamed fork.
**Kind:** writer for the files the import touches. The tree is uncommitted and must stay that way.

## Read first

- `AGENTS.md` (Updating from Mandy without rebuilding the fork; Hard rules; Upstream rules), `CONTRIBUTING.md`,
  and the upstream `AGENTS.md` at the tag: `git show <tag>:AGENTS.md`.
- `agents/workflows/mandy-update.md`.

## Steps

1. Read-only report first: `python -I /d/Victoria-perf/mandy_cherry.py report <tag>` (add `--base <prev>` when the
   previous tag is not HEAD's v2.2.0). Keep the outputs in `D:\Victoria-perf\`.
2. Classify the files: new, clean, merge, conflict, removed. Never reset or clean the tree.
3. Apply: `python -I /d/Victoria-perf/mandy_cherry.py apply <tag> [--base <prev>] [--only <path>]`. Resolve
   conflicts by hand and keep the fork edits (Victoria names, `VICKI_*`, glass launcher, defaults, docs).
4. Check: no conflict markers, locale JSON parses, focused tests, data check. Build once when the user wants the
   new base built. State the shader and pipeline cache impact.
5. Update `README.md` version lines, the state in `AGENTS.md`, the record in `BENCH.md`, and the vault.

## Never

- Commit, push, or drop a Victoria feature to make a merge easy.
