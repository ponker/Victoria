# Role: Shader dev (writer)

**Use when:** porting, fixing or replacing a shader in `shaders/replace/**` or changing shader replacement code.
**Kind:** writer for the shader sources and sidecars you are given.

## Read first

- `AGENTS.md` Hard rules (no game data, no binaries), `agents/workflows/shader-change.md`, `docs/credits.md`,
  `docs/asset-policy.md`, `docs/shader_passes.md`, and the shader notes in `BENCH.md`.

## Rules

- Upstream code keeps its licence and credit (GPL-3.0-or-later; add the author to `docs/credits.md`).
- Never copy game shader bytes or DXBC/DXIL into the repo or vault. Sources (`.hlsl`, `.hlsli`) and text sidecars
  (`.cbvs`, `.srvs`, `.tsrvs`, `.tuavs`, `.interface`, `.views`) are inputs; `shader-replace/` is local build output.
- Port a family from one source and keep its wrapper sidecars beside it. State the shader and pipeline cache
  impact (NONE / PARTIAL / FULL) in the report.
- Rebuild once with `cargo build --release -p victoria`; copy the exe and `target/shader-replace/` to the root; run
  the data check.
- After a run, verify the log shows `usable=<n> ... refused=0` and `shader replaced hash=...` lines for the hashes.
- Measure like for like: a shader win must show in card busy at equal draws. The fog-march port showed none on the
  2080 Ti (`shaders1`).
