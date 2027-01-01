#!/usr/bin/env bash
# speed311.sh <machine>: batch311 against 310 (row 479 of B311.md). First the instruction counts, which nothing beside them changes, so any machine will
# do; then the clock, on a machine with nothing else on it: Java always, every row where a count is more than 2 % higher or with ALWAYS_TIME=yes.
# A row more than 5 % slower by the clock, twice, is red, and so is a row not measured or with another output. Both are built at paths of one length. Behind it two_runs and two_runs_sequences, which want a quiet machine too.
# OLD=<commit>: another commit in place of the tip of batch310.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: speed311.sh <machine>"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B311-it/programs/time311; W=$R-b311speed; LOG=$HOME/.cobaltite/logs/b311-speed.log
base=$(git -C "$R" rev-parse "${OLD:-batch310}")
git -C "$R" merge-base --is-ancestor "$base" batch311 || { echo "batch311 does not have ${base:0:10}: join it first, else what is new there is counted as a gain or loss of 311"; exit 1; }
if [ -d "$W" ]; then git -C "$W" checkout -q --detach batch311; else git -C "$R" worktree add -q --detach "$W" batch311; fi
mkdir -p "$W/it311/time311"; cp "$P"/*.py "$W/it311/time311/"
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "export ALWAYS_TIME=${ALWAYS_TIME:-no}; ( $(sed "s/@BASE@/$base/" "$P/cmd.txt")
); echo \"== speed \$?\"; cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test two_runs_sequences -- --nocapture; echo \"== two_runs \$?\"" > "$LOG" 2>&1 || code=$?
echo "310=${base:0:10} tip=$(git -C "$W" rev-parse --short=10 HEAD) exit=$code log=$LOG"
grep -E '^load|^quiet|: 310 |^COUNTS|^CLOCK|OVER|NOT MEASURED|DIFFERENT|^== |^test result|FAILED|panicked|^error' "$LOG" || true
[ "$code" = 0 ] && [ "$(grep -cE '^== (clock|speed|two_runs) 0$' "$LOG")" = 3 ] && ! grep -q 'DIFFERENT RESULTS\|NOT MEASURED' "$LOG"
