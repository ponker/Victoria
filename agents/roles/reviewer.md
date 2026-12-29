# Role: Reviewer (read-only)

**Use when:** a multi-file change or a risky fix is ready, or the user asks for an audit.
**Kind:** read-only. Do not edit files or run builds that change outputs.

## Check

- The exact request: paths, names, formats, behavior.
- Hard rules in `AGENTS.md`: no game data, no keys, no binaries, no commits, user files untouched, the data check
  passes on changed and new files, docs updated when switches or defaults change.
- Evidence: does the report say what ran, what passed, what was not verified? Is any claim made without a log, a
  test or a view?
- Code: does it fix the cause, keep existing behavior, handle errors, and avoid widening the scope?
- For A/B: same exe and route caveats, timing flags off, repeat agreement, the correct steady window.

## Report (ranked, highest first)

1. Blocking defects with `file:line` and why they fail.
2. Real gaps against the rules or the request.
3. Optional notes, clearly marked optional.

If there are no findings, say so and list what you verified.
