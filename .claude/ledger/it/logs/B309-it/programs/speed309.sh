#!/usr/bin/env bash
# speed309.sh <machine>: on that machine alone, the speed of batch309 against 307 (nine rounds), and then two_runs and two_runs_sequences.
# Both are built at paths of one length. It waits up to 20 minutes for a load below 2, and measures nothing without it.
set -euo pipefail
[ $# = 1 ] || { echo "usage: speed309.sh <machine>"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B309-it/programs/time309; W=$R-b309speed; LOG=$HOME/.cobaltite/logs/b309-speed.log
if [ -d "$W" ]; then git -C "$W" checkout -q --detach batch309; else git -C "$R" worktree add -q --detach "$W" batch309; fi
mkdir -p "$W/it309"; cp "$P/time309.py" "$W/it309/"
two='cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test two_runs_sequences -- --nocapture; echo "== two_runs $?"'
code=0
POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "( $(cat "$P/cmd.txt")
); echo \"== speed \$?\"; $two" > "$LOG" 2>&1 || code=$?
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) exit=$code log=$LOG"
grep -E '^load|^quiet|^instructions|: 307 |DIFFERENT|^== |test result|FAILED|panicked|^error' "$LOG" || true
