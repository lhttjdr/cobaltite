#!/usr/bin/env bash
# speed313.sh <machine>: merge-20270102-r3 against batch311 (509 of B313.md). First the instruction counts, which nothing beside them changes, so any
# machine will do; then the clock, on a machine with nothing else on it: Java always (PLAIN, ALTER), every row where a count is more than 2 % higher or
# with ALWAYS_TIME=yes. A row more than 5 % slower by the clock, twice, is red, and so is a row not measured or with another output. Both are built at
# paths of one length. Behind it two_runs and two_runs_sequences, which want a quiet machine too.
# OLD=<commit>: another commit in place of the tip of batch311.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: speed313.sh <machine>"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B313-it/programs; W=$R-b313speed; LOG=$HOME/.cobaltite/logs/b313-speed.log
BR=${BRANCH:-merge-20270102-r3}
base=$(git -C "$R" rev-parse "${OLD:-batch311}")
git -C "$R" merge-base --is-ancestor "$base" "$BR" || { echo "$BR does not have ${base:0:10}: join it first, else what is new there is counted as a gain or loss of 313"; exit 1; }
if [ -d "$W" ]; then git -C "$W" checkout -q --detach "$BR"; else git -C "$R" worktree add -q --detach "$W" "$BR"; fi
mkdir -p "$W/it313/time313"; cp "$P/time313"/*.py "$W/it313/time313/"; cp "$P/time313/cmd.txt" "$W/it313/time313/"
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "export ALWAYS_TIME=${ALWAYS_TIME:-no}; ( $(sed "s/@BASE@/$base/" "$P/time313/cmd.txt")
); echo \"== speed \$?\"; cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test two_runs_sequences -- --nocapture; echo \"== two_runs \$?\"" > "$LOG" 2>&1 || code=$?
echo "311=${base:0:10} tip=$(git -C "$W" rev-parse --short=10 HEAD) exit=$code log=$LOG"
grep -E '^load|^quiet|: 311 |^COUNTS|^CLOCK|OVER|NOT MEASURED|DIFFERENT|^== |^test result|FAILED|panicked|^error' "$LOG" || true
[ "$code" = 0 ] && [ "$(grep -cE '^== (clock|speed|two_runs) 0$' "$LOG")" = 3 ] && ! grep -q 'DIFFERENT RESULTS\|NOT MEASURED' "$LOG"
