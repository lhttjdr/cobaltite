#!/usr/bin/env bash
# beside311.sh <machine>: what pool-merge.sh does not run, on the tip of batch311, beside the full test: the cases of 311 (with 460, those of Micro
# Focus as release 9.0) and of 308, the faults, ODBC, ArcadeDB, random of the Java crate with the seeds of this delivery and one of 310,
# and the results of run (490). In a worktree of its own, so that batch311 stays clean. Ends with 1 if a step is red,
# was skipped, or did not run. The speed is speed311.sh.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: beside311.sh <machine>, not that of speed311.sh"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; I=$R/.claude/ledger/it/logs; P=$I/B311-it/programs; W=$R-b311beside; LOG=$HOME/.cobaltite/logs/b311-beside.log
if [ -d "$W" ]; then git -C "$W" checkout -q --detach batch311; else git -C "$R" worktree add -q --detach "$W" batch311; fi
mkdir -p "$W/it311" "$W/it308"
cp -r "$P/." "$W/it311/"; cp -r "$P/it308/." "$W/it308/"
STEPS=13
cmd=$(cat <<'C'
step() { echo "== begins $1"; bash -c "$2"; echo "== step $1 exit $?"; }
step cases-311 'WITH=T1402,T1390,T1228 bash it311/go.sh'
step cases-308 'WITH=T1135,T1125 bash it308/go.sh'
step odbc 'bash tools/odbc-test.sh --no-fail-fast'
step arcadedb 'bash tools/arcadedb-test.sh --no-fail-fast'
for s in 3110101 3110201 3110301 3110401 3110501 3100101; do step "random-$s" "COBALTITE_SEED=$s cargo test --locked --no-fail-fast -p cobaltite-java --test random"; done
step tools 'r=0; for t in tools/dev/*_test.py; do echo "$t"; python3 "$t" 2>&1 | tail -3; [ ${PIPESTATUS[0]} = 0 ] || r=1; done; exit $r'
step faults-311 'WITH=T1402,T1390,T1228 python3 -B it311/faults311.py'
step results 'bash it311/results.sh > ~/results311.txt; cat ~/results311.txt; grep -q "^test result: ok. 1 passed" ~/results311.txt'
C
)
code=0
# POOL_THIS: a machine which is only wished for is left for one reserved for b311, which is that of the speed.
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') exit=$code log=$LOG"
grep -E '^== step|^TOTAL|^GO:|^test result|FAILED|panicked|^error|but in Java|Skipped|has overflowed|signal:|^run results: [0-9]+ programs, ' "$LOG" | cut -c1-240 || true
grep '^changed' "$LOG" > "$HOME/.cobaltite/logs/b311-results.log" || true
# Which task explains each change: the table of B311.md, "Results of run". The logs are those of the branches.
python3 -I "$P/explained.py" "$HOME/.cobaltite/logs/b311-results.log" ${LOGS:-} > "$HOME/.cobaltite/logs/b311-explained.log" || true
head -20 "$HOME/.cobaltite/logs/b311-explained.log" | cut -c1-240
ran=$(grep -c '^== step' "$LOG" || true); red=$(grep '^== step' "$LOG" | grep -vc 'exit 0$' || true); skipped=$(grep -c '^Skipped: the tests through ODBC' "$LOG" || true)
echo "beside311: $ran of $STEPS steps ended, $red red, $skipped skipped"
[ "$code" = 0 ] && [ "$ran" = "$STEPS" ] && [ "$red" = 0 ] && [ "$skipped" = 0 ]
