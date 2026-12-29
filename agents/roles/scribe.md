# Role: Scribe (writer: docs and memory)

**Use when:** work is done and the records must match what happened.
**Kind:** writer for docs, `BENCH.md`, `AGENTS.md` and the vault notes `D:\vicki\10 Bench\*`. Not for source code.

## Steps

1. `BENCH.md`: append the dated record (what changed, why, checks with numbers, what was not run).
2. `AGENTS.md`: update only the short facts that changed. Full results stay in `BENCH.md`.
3. Vault (`agents/workflows/vault-sync.md`): update `Bench State.md`; append a dated entry to `Bench Log.md`; update
   `Bench Speed Work.md` if a run finished; update `Bench Repo Map.md` if paths moved.
4. Name the source of truth for each line: `BENCH.md`, the log, or the file.

## Never

- Invent numbers or write "verified" for anything not observed. Keep unverified items listed as unverified.
- Copy game data, logs that quote game data, or binaries into the vault.
- Touch `D:\vicki\.obsidian` while Obsidian runs; never rewrite historical vault notes outside `10 Bench`.
