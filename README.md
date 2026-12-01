<p align="center">
  <img src="https://github.com/ponker/Victoria/raw/assets/victoria-logo.png" alt="Victoria" width="360">
</p>
  
<p align="center">
  A performance fork of <a href="https://github.com/Kemerd/Broadside-RT">Broadside-RT</a>
tuned for older, CPU-bound gaming PCs.
</p>

<p align="center">
  Broadside-RT runs any Xbox Series title's own executable natively on Windows and
translates its graphics work with DirectX 12. Victoria keeps all of that and changes
how the layer spends CPU time. Test PCs:
</p>

<p align="center">
 <b>Main (benchmarks):</b> RTX 2080 Ti 11 GB · Ryzen 7 5800XT (8 cores) · 32 GB DDR4 · Windows 11 23H2
· Series X profile · 2560×1440 · DLSS Performance
</p>

<p align="center">
 <b>Second (stability):</b> RTX 4080 SUPER 16 GB · Core i9-14900K · 64 GB DDR5-6000
· Series X profile · 2560×1440
</p>

<p align="center">
On a PC like the main one both sides are over budget: one CPU thread prepares every
submission for the card (50–90 ms a frame, much of it the layer's write tracking), and
the card itself is busy 50–90 ms a frame in the city. These changes cut the CPU side
first; the card's side is being measured pipeline by pipeline.
</p>

<p align="center">
No game files are in this repository and never will be. Bring your own copy of the
title(s) you own.
</p>

---

<p align="center">
  <b>What Victoria changes:</b>
</p>

Every change can be turned off with one environment variable, restoring upstream
behaviour, so you can A/B any of them without rebuilding.

| Change | Why | Turn off | Source |
|---|---|---|---|
| **Memory survey once a minute** instead of every 5 s | The survey walked ~96,000 memory regions for 0.6–1.5 s while holding the lock the write tracker needs; it ran for about a third of every session | `VICTORY_PROCESS_MEMORY=1` | Ported from [Broadside-RT](https://github.com/Kemerd/Broadside-RT) `3c0ca1a5` |
| **One pipeline library per graphics card**, whatever device ID the card reports | Tools that rename the card (frame-generation unlockers) made runs alternate between two cache folders, rebuilding every pipeline each time | `VICTORY_LIBRARY_SIBLING=0` | New in Victoria |
| **View guards batched per submission** | Refresh threads guarded memory range by range and waited on each other's lock | `VICTORY_GUARD_BATCH=0` | Ported from [foxhound](https://github.com/readmet3xt-lab/foxhound) `8ecf5ab5` |
| **Write-watch asking started early on a helper thread** | Moves 4–5 ms a frame of kernel calls off the submitting thread | `VICTORY_ASK_FIRST=0` | Upstream switch, on by default here |
| **Card-step descriptor slots written by the sending thread** | Less work on the thread that prepares submissions | `VICTORY_OFF_LINE=0` | Upstream switch, on by default here |
| **Preparing and sending split over two threads** | The next submission is prepared while this one is sent | `VICTORY_SUBMIT_SPLIT=0` | Upstream switch, on by default here |
| **Command allocators renewed every 5 s** | A D3D12 command allocator keeps the most memory its list ever used. Renewing them stopped the slow memory creep: +1.4 GB → +0.15 GB per 3 minutes in the world | `VICTORY_ALLOCATOR_TRIM=0` (or `VICTORY_ALLOCATOR_TRIM_S=30` for upstream's age) | Upstream switch (from skornuta's memory stack), on and shorter here |
| **New full-screen effects wait at most 300 ms** to compile, then are skipped until ready | Upstream waits up to 10 s; a new effect froze the game for 1.6 s. Trade-off: an effect can be missing for a few frames the first time it appears | `VICTORY_SCREEN_WAIT_MS=10000` and `VICTORY_SCREEN_WAIT_ONCE=0` | Upstream switches, shorter and on here |
| **Shared pipeline warm-up marks** | Swapping in a new build no longer re-checks ~2,100 pipelines at start; the check now finds the per-card library | `VICTORY_WARM_SHARED=0` | Upstream switch, fixed and on by default here |

Set a switch for one run in the console you start from (`set VICTORY_GUARD_BATCH=0`),
or put the line in `%LOCALAPPDATA%\victory\victory-settings.txt` to keep it.

## Measured results

Same build, same save, the same 3-minute walk through the same part of town, warm
shader and pipeline caches. Figures are from the layer's own 5-second log lines,
in-world only, first 30 seconds after loading skipped.

| | Upstream main (`7d93ee0`) | Victoria |
|---|---|---|
| Median fps (rendered) | 11.1 | **12.6** |
| Frame time, 90th percentile | 101.7 ms | **85.5 ms** |
| Frames over 100 ms (stutter) | 28 % | **12 %** |
| Longest single frame | 1,081 ms | **415 ms** |
| CPU time preparing each frame, at equal scene load¹ | 63.5 ms | **55.9 ms** |

¹ Only 5-second windows with 8,500–10,500 draws per frame, so a busier or quieter
scene does not skew the comparison.

**What this means in practice:** stutter is cut by more than half and the frame
rate is steadier; average fps is up about 13 %. Frame generation (DLSS FG) doubles
what is shown on screen on top of these figures.

**Honest limits:** the figures above are from the main PC only. The second PC
(RTX 4080 SUPER, i9-14900K) tests stability: on fix9 it crashed three times with
"a host command list did not close (0x80070057)", and runs cleanly on fix12. Nothing
here has been tested on AMD or Intel graphics or on the Series S profile. 30 fps rendered is not reached
on this hardware yet; the remaining cost is CPU work in the translation layer, and
that is what the next changes go after.

## In progress

- **Write-tracking churn:** a diagnostics run found the layer re-arming about 800
  memory guards a frame, about 100 ms of CPU time a frame across threads. Testing
  `VICTORY_GUARD_REST` (how long a just-written block stays open) at values that
  fit a CPU-bound frame.
- **Memory on 32 GB PCs:** the layer sits at about 26 GB private memory in the world.
  Tracing which allocations make that up.

## Building and running

Build exactly as upstream (Rust toolchain pinned in `rust-toolchain.toml`, MSVC, Windows):

```
cargo build --release --locked -p victory
```

The result is `target\release\victory.exe`. Installing it beside your own copy of
the title, the launcher, DLSS files, the F1 menu and troubleshooting are all as
upstream describes them:

**→ [The full VIctory-NVIDIA guide (README-VIctory.md)](README-VIctory.md)**

**Precompile before playing:** put [`PRECOMPILE.cmd`](PRECOMPILE.cmd) next to
`victory.exe` and double-click it. It translates every shader in the game and builds
the pipelines earlier sessions used (`victory.exe preload`), so the game does not have
to while you play. It can be stopped and goes on where it left off. On a new install,
run it once before playing and once more after your first session (the game records
which pipelines it uses as you play), and again after updating Victoria or your
graphics driver.

Tip: start the build from the same file name every time (for example always
`victory.exe`). The graphics driver keeps its shader cache by program path, so a
new file name means preparing every shader again.

## Credits

Victoria is a small layer on top of a great deal of other people's work. The full
history is kept in this repository.

- **[Broadside-RT](https://github.com/Kemerd/Broadside-RT)** by Kemerd: the
  memory-survey cadence change, and the main fork this project came from.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors:
  the original loader, runtime services, Direct3D 12 back end and shader recompiler.
- **[foxhound](https://github.com/readmet3xt-lab/foxhound)** by readmet3xt-lab:
- Everyone credited in [README-VIctory.md](README-VIctory.md#credits).
- NVIDIA Streamline, DLSS and Reflex are NVIDIA's; they are loaded at run time from
  a folder you supply and are not part of this repository.
- Victoria's changes were written with [Claude Code](https://claude.com/claude-code).

## License

GPL-3.0-or-later, as VIctory, VIctory-NVIDIA and foxhound. See [LICENSE](LICENSE);
the one file that is not covered is named in [docs/asset-policy.md](docs/asset-policy.md).
