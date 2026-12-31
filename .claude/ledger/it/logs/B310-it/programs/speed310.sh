#!/usr/bin/env bash
# speed310.sh <machine>: on that machine ALONE, the speed of batch310 against 308 (nine rounds: check, analyze, run, compiled, Java), and then two_runs
# and two_runs_sequences. Both are built at paths of one length. It waits up to 20 minutes for a load below 2, and measures nothing without it.
# Not more than 5 % slower (B310.md, "Suites").
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: speed310.sh <machine>, one with nothing else on it"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B310-it/programs/time310; W=$R-b310speed; LOG=$HOME/.cobaltite/logs/b310-speed.log
# 308 is what main has: it is pushed. What main has beyond the commit from which batch310 goes on may only be the ledger.
base=$(git -C "$R" merge-base main batch310)
git -C "$R" diff --quiet "$base" main -- . ':!.claude' || { echo "batch310 does not have all of main: join it first"; exit 1; }
if [ -d "$W" ]; then git -C "$W" checkout -q --detach batch310; else git -C "$R" worktree add -q --detach "$W" batch310; fi
mkdir -p "$W/it310"; cp "$P/time310.py" "$W/it310/"
two='cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test two_runs_sequences -- --nocapture; echo "== two_runs $?"'
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "( $(sed "s/@BASE@/$base/" "$P/cmd.txt")
); echo \"== speed \$?\"; $two" > "$LOG" 2>&1 || code=$?
echo "308=${base:0:10} tip=$(git -C "$W" rev-parse --short=10 HEAD) exit=$code log=$LOG"
grep -E '^load|^quiet|^instructions|: 308 |DIFFERENT|^== |test result|FAILED|panicked|^error' "$LOG" || true
[ "$code" = 0 ] && [ "$(grep -cE '^== (speed|two_runs) 0$' "$LOG")" = 2 ] && ! grep -q 'DIFFERENT RESULTS' "$LOG"
