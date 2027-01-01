#!/usr/bin/env bash
# beside310.sh <machine>: what pool-merge.sh does not run, on the tip of batch310, beside the full test: the cases of 310 and of 308
# (457 here, 428 in B309), ODBC, ArcadeDB, random of the Java crate with the seeds of this delivery and two of 309, and the results of run (458). About 30 minutes.
# In a worktree of its own, so that batch310 stays clean. Ends with 1 if a step is red, was skipped, or did not run. The speed is speed310.sh.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: beside310.sh <machine>, not that of speed310.sh"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; I=$R/.claude/ledger/it/logs; P=$I/B310-it/programs; W=$R-b310beside; LOG=$HOME/.cobaltite/logs/b310-beside.log
if [ -d "$W" ]; then git -C "$W" checkout -q --detach batch310; else git -C "$R" worktree add -q --detach "$W" batch310; fi
mkdir -p "$W/it310" "$W/it308"
cp -r "$P/." "$W/it310/"; cp -r "$P/it308/." "$W/it308/"
STEPS=12
cmd=$(cat <<'C'
step() { echo "== begins $1"; bash -c "$2"; echo "== step $1 exit $?"; }
step cases-310 'WITH=T1331,T1369 bash it310/go.sh'
step cases-308 'WITH=T1135,T1125 bash it308/go.sh'
step odbc 'bash tools/odbc-test.sh --no-fail-fast'
step arcadedb 'bash tools/arcadedb-test.sh --no-fail-fast'
for s in 3100101 3100201 3100301 3100401 3100501 3090201 3090501; do step "random-$s" "COBALTITE_SEED=$s cargo test --locked --no-fail-fast -p cobaltite-java --test random"; done
step results 'bash it310/results.sh > ~/results310.txt; cat ~/results310.txt; grep -q "^test result: ok. 1 passed" ~/results310.txt'
C
)
code=0
# POOL_THIS: a machine which is only wished for is left for one reserved for b310, which is that of the speed.
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') exit=$code log=$LOG"
grep -E '^== step|^TOTAL|^GO:|^test result|FAILED|panicked|^error|but in Java|Skipped|has overflowed|signal:|^run results: [0-9]+ programs, ' "$LOG" | cut -c1-240 || true
grep '^changed' "$LOG" > "$HOME/.cobaltite/logs/b310-results.log" || true
python3 -I "$P/explained.py" "$HOME/.cobaltite/logs/b310-results.log" D309="$I/B309-it/results-joined.log" > "$HOME/.cobaltite/logs/b310-explained.log" || true
# One is left for certain, that of T1323: guide_replace.rs::replace_ends_at_end_program_within_a_line_hrlhlhcomp03. The bound is 3366 programs.
python3 -I "$P/by_rule.py" "$HOME/.cobaltite/logs/b310-explained.log" "$I/B309-it/results-joined.log" || true
ran=$(grep -c '^== step' "$LOG" || true); red=$(grep '^== step' "$LOG" | grep -vc 'exit 0$' || true); skipped=$(grep -c '^Skipped: the tests through ODBC' "$LOG" || true)
echo "beside310: $ran of $STEPS steps ended, $red red, $skipped skipped"
[ "$code" = 0 ] && [ "$ran" = "$STEPS" ] && [ "$red" = 0 ] && [ "$skipped" = 0 ]
