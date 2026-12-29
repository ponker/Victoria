#!/usr/bin/env bash
# Read-only preflight for a new session on the Victoria Mandy Bench. It changes nothing.
set -u

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
perf="/d/Victoria-perf"
vault="/d/vicki/10 Bench"
status="$(git -C "$repo" status --porcelain 2>/dev/null || true)"

echo "== preflight $(date -u '+%Y-%m-%d %H:%M UTC') =="
echo "repo      $repo"
echo "branch    $(git -C "$repo" branch --show-current 2>/dev/null || echo unknown)"
echo "head      $(git -C "$repo" log -1 --format='%h %s' 2>/dev/null | cut -c1-80 || echo unknown)"
echo "dirty     $(printf '%s\n' "$status" | grep -c . || true) entries ($(printf '%s\n' "$status" | grep -c '^??' || true) untracked; uncommitted is normal)"
for f in "victoria.exe" "Victoria Launcher.exe"; do
  if [ -f "$repo/$f" ]; then
    echo "built     $f: $(ls -l --time-style=long-iso "$repo/$f" | awk '{print $5 " B, " $6 " " $7}')"
  else
    echo "built     $f: missing"
  fi
done

echo "== next A/B run (D:\\Victoria-perf) =="
if [ -f "$perf/run_id.txt" ]; then
  echo "run id    $(tr -d '\r\n' < "$perf/run_id.txt")"
  if [ -f "$perf/run_path.txt" ]; then
    logp="$(tr -d '\r' < "$perf/run_path.txt")"
    if [ -e "$logp" ]; then echo "log       $logp (already exists)"; else echo "log       $logp (new)"; fi
  fi
  echo "flags     $(grep -v '^[[:space:]]*#' "$perf/flags.txt" 2>/dev/null | tr -d '\r' | grep . | paste -sd ', ' - || true)"
else
  echo "run id    missing (no run_id.txt)"
fi

echo "== newest run logs =="
ls -t "$perf/runs"/*.log 2>/dev/null | head -5 | while IFS= read -r f; do
  echo "  $(ls -l --time-style=long-iso "$f" | awk '{print $6 " " $7 " " $5 " B"}')  $(basename "$f")"
done

echo "== processes (victoria, launcher, obsidian) =="
procs="$(ps -W 2>/dev/null | grep -iE 'victoria|victoria-glass|obsidian' | grep -v grep || true)"
if [ -n "$procs" ]; then
  printf '%s\n' "$procs" | sed -E 's/[[:space:]]+/ /g' | cut -c1-140 | sed 's/^/  /'
else
  echo "  none"
fi

echo "== vault =="
if [ -f "$vault/Bench State.md" ]; then
  echo "state     D:\\vicki\\10 Bench\\Bench State.md (updated $(ls -l --time-style=long-iso "$vault/Bench State.md" | awk '{print $6 " " $7}'))"
else
  echo "state     missing: D:\\vicki\\10 Bench\\Bench State.md"
fi
echo "next      read AGENTS.md (top), D:\\vicki\\10 Bench\\Bench State.md, then agents/workflows/session-start.md"
