# Victoria bench agent system

Reusable working system for coding agents on `D:\Victoria-Mandy-Bench`. It is plain Markdown plus one read-only
shell script, so any agent can use it (Freebuff, Claude Code, Codex, OpenCode and others). `AGENTS.md` at the repo
root is the single guide; this folder expands it into roles and playbooks.

## Read in this order

1. `AGENTS.md` — rules, layout, builds, and the current state in one place.
2. `D:\vicki\10 Bench\Bench State.md` and the last entry of `Bench Log.md` — live snapshot and trail (second brain).
3. The matching headings of `BENCH.md` — search the headings; do not load all 1,100 lines.
4. `D:\Victoria-perf\runs\<run>.log.report.txt`, or `stage0_report.py` / `compare_runs.py` — numbers from the logs.
5. The module's `//!` doc and the relevant `docs/*.md` page before guessing.

## Files

| Path | Use |
|---|---|
| `preflight.sh` | Read-only snapshot: git state, built exes, next A/B run and flags, newest logs, running Victoria, launcher and Obsidian processes, vault state. Run `bash agents/preflight.sh`. |
| `roles/*.md` | Briefs to hand to a delegated agent. Give a subagent the role file, its scope, its inputs and the report you want. |
| `workflows/*.md` | Step-by-step plays for one kind of job. Follow the one that matches; do not invent another loop. |

### Roles (`roles/`)

| Role | Kind | Does | Never does |
|---|---|---|---|
| `scout.md` | read-only | finds code and explains a path with `file:line` | edit files |
| `speed-analyst.md` | read-only | reads A/B logs, runs the Python report tools, states a verdict | edit source, call a route change a flag win |
| `runtime-dev.md` | writer | changes runtime crates, runs the smallest test, builds once, copies the exe | run the game, commit, touch the launcher |
| `launcher-dev.md` | writer | changes the glass launcher, runs its tests and build, copies the exe | claim the UI looks right without viewing it |
| `shader-dev.md` | writer | ports or fixes shader sources, rebuilds `shader-replace/` | use game data or uncredited code |
| `update-importer.md` | writer | reports and applies a Mandy tag with `mandy_cherry.py`, resolves conflicts | reset the tree or drop fork edits |
| `reviewer.md` | read-only | checks a diff against the request and the rules, ranks gaps | fix code |
| `scribe.md` | writer | updates `BENCH.md`, `AGENTS.md`, and the vault notes | invent results or mark unverified work as verified |

### Workflows (`workflows/`)

| Workflow | When |
|---|---|
| `session-start.md` | every new chat |
| `session-end.md` | before the final reply |
| `speed-ab.md` | setting or reading an A/B arm, or picking the next lever |
| `runtime-change.md` | any edit under `crates/`, `apps/victoria/` or `native/` |
| `launcher-change.md` | any edit under `launcher/victoria-glass/` or `launcher/rust-glass/` |
| `shader-change.md` | any edit under `shaders/replace/` or the shader replacement path |
| `mandy-update.md` | bringing in a new Mandy tag |
| `vault-sync.md` | recording work in the Obsidian vault |

## Splitting work across agents

- One writer per file and per area. Give the writer exclusive ownership; all other agents stay read-only.
- Good splits: scout plus speed analyst in parallel; runtime dev plus launcher dev; one writer plus a reviewer;
  two shader families in separate files.
- Do not run two builds at once. Never start the game or a preload; the user starts runs unless they explicitly
  ask you to.
- Give each subagent: the role file path, the exact question or scope, the files it owns or must not touch, and the
  report format. Ask for findings and diffs, not file dumps.
- Wait for all reports before you finish; apply the findings yourself.

## Rules for every role

- English only in chat, docs, comments and commit messages.
- Read facts from files and logs. Quote `file:line`. Call a guess a hypothesis.
- No game data, keys or binaries in the repo or the vault.
- From the repo root, run `python -I tools/no-game-data/check_no_game_data.py <changed files>` after any edit. Untracked files are not
  in `git ls-files`, so pass them by name.
- Do not commit, push, reset, clean, deploy or change production data unless the user asks.
- Never claim behavior you did not see. Say what ran, what passed, what failed and what was not checked.
- Keep scratch files in `D:\Victoria-perf` or the system temp folder and remove them when done.
- Decide the test first; build once.

## Keeping this system current

- Update a role card or workflow when a path, command or rule changes. Keep each card short (one screen).
- The vault is the memory, not this folder. Sessions: write results to `D:\vicki\10 Bench\Bench State.md` and
  `Bench Log.md`; the full record stays in `BENCH.md`.
- If `AGENTS.md` and a role card disagree, `AGENTS.md` wins; fix the card.
