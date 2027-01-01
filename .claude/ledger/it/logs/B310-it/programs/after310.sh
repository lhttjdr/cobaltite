#!/usr/bin/env bash
# after310.sh <machine>: behind the full test, on the tip of batch310 with the corrections (KeyedFile, error 163 of UNSTRING): the Java crate whole, the
# runtime, exit_status with its tables, file_cases, then three_ways whole, as the lane of the full test runs it. A machine of 32 cores of its own.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: after310.sh <machine>"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; W=$R-b310; LOG=$HOME/.cobaltite/logs/b310-after.log
[ -z "$(git -C "$W" status --porcelain)" ] || { echo "the worktree is not clean"; exit 1; }
cmd=$(cat <<'C'
T="cargo test --locked --no-fail-fast"; step() { echo "== begins $1"; bash -c "$2"; echo "== step $1 exit $?"; }
step check 'cargo check --locked --workspace --tests'
step runtime "$T -p cobaltite-runtime -p cobaltite-native"
step tables "$T -p cobaltite-cli --test exit_status --test call_cases --test file_cases --test strings_cases --test strings_dialects --test string_subscripts"
step java "$T -p cobaltite-java"
step three_ways "COBALTITE_GOLDEN=full COBALTITE_TEST_JOBS=24 $T -p cobaltite-cli --test three_ways -- --nocapture --skip coverage_of_java_is_that_of_run"
C
)
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') exit=$code log=$LOG"
grep -E '^== step|^warning|FAILED|panicked|^error|has overflowed|signal:|^test result: .*[1-9][0-9]* failed|^three_ways: |^run results: [0-9]+ programs, |are wrong' "$LOG" | cut -c1-240 || true
if grep -qE "not a whole run|a sample" "$LOG"; then echo "three_ways was NOT a whole run"; exit 1; fi
[ "$code" = 0 ] && [ "$(grep -c '^== step .* exit 0$' "$LOG")" = 5 ]
