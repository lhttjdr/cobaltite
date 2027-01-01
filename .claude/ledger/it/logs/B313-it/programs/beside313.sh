#!/usr/bin/env bash
# beside313.sh <machine>: what pool-merge.sh does not run, on the tip of merge-20270102-r3, beside the full test: the cases of 313, the planted faults,
# ODBC, ArcadeDB, random of the Java crate with the seeds of this delivery and one of 311, the tests of the scripts, the results of run and two_runs.
# In a worktree of its own, so that the branch stays clean. Ends with 1 if a result is not explained, if a step is red, was skipped or did not run.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: beside313.sh <machine>, not that of speed313.sh"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; I=$R/.claude/ledger/it/logs; P=$I/B313-it/programs; W=$R-b313beside; LOG=$HOME/.cobaltite/logs/b313-beside.log
TIP=$(git -C "$R" rev-parse merge-20270102-r3)
if [ -d "$W" ]; then git -C "$W" checkout -q --detach "$TIP"; else git -C "$R" worktree add -q --detach "$W" "$TIP"; fi
rm -rf "$W/it313"; mkdir -p "$W/it313"; cp -r "$P/." "$W/it313/"
STEPS=13
cmd=$(cat <<'C'
step() { echo "== begins $1"; bash -c "$2"; echo "== step $1 exit $?"; }
step cases-313 'bash it313/go.sh 486 487 488 489 490 491 494 495 496 512 515'
step faults-313 'python3 -B it313/faults313.py'
step results 'bash it313/results.sh > ~/results313.txt; cat ~/results313.txt; grep -q "^test result: ok. 1 passed" ~/results313.txt'
step odbc 'bash tools/odbc-test.sh --no-fail-fast'
step arcadedb 'bash tools/arcadedb-test.sh --no-fail-fast'
for s in 3130101 3130201 3130301 3130401 3130501 3110101; do step "random-$s" "COBALTITE_SEED=$s cargo test --locked --no-fail-fast -p cobaltite-java --test random"; done
step tools 'r=0; for t in tools/dev/*_test.py; do echo "$t"; python3 "$t" 2>&1 | tail -3; [ ${PIPESTATUS[0]} = 0 ] || r=1; done; exit $r'
step two_runs 'cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test two_runs_sequences'
C
)
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') exit=$code log=$LOG"
grep -E '^== step|^TOTAL|^GO:|^test result|FAILED|panicked|^error|but in Java|Skipped|has overflowed|signal:|^run results: [0-9]+ programs, ' "$LOG" | cut -c1-240 || true
ran=$(grep -c '^== step' "$LOG" || true); red=$(grep '^== step' "$LOG" | grep -vc 'exit 0$' || true); skipped=$(grep -c '^Skipped: the tests through ODBC' "$LOG" || true)
cd "$W"; verdict=0
sed -n '/^changed\t/p; /^run results: /p; /^test result: ok. 1 passed/p' "$LOG" > "$HOME/.cobaltite/logs/b313-results.txt"
python3 -I "$P/by_rule.py" "$HOME/.cobaltite/logs/b313-results.txt" > "$HOME/.cobaltite/logs/b313-explained.log" 2>&1 || verdict=1
head -20 "$HOME/.cobaltite/logs/b313-explained.log" | cut -c1-240
echo "beside313: results $([ $verdict = 0 ] && echo explained || echo NOT EXPLAINED); $ran of $STEPS steps ended, $red red, $skipped skipped"
[ "$code" = 0 ] && [ "$ran" = "$STEPS" ] && [ "$red" = 0 ] && [ "$skipped" = 0 ] && [ "$verdict" = 0 ]
