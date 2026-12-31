#!/usr/bin/env bash
# after-T1396.sh <commit> <machine for three_ways> <machine for the suites> <machine for the time, or - if it was measured already>
# All that runs again after the commit of T1396, in one command. The machines are named and insisted on (POOL_THIS); two of them may be the same
# one: then its runs wait for each other, and the time is always last and alone. Worktrees of its own (ways308, suites308, time308), so that the tree of the
# delivery is not touched; logs b308-final-<date>-*.log, new for each start. Ends with 0 only if all is green and the time was measured.
set -uo pipefail; unset TMPDIR
[ $# = 4 ] || { sed -n '2,6s/^# //p' "$0"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; H=$(cd "$(dirname "$0")" && pwd); N=~/.cobaltite/logs/b308-final-$(date +%H%M); C=$(git -C $R rev-parse --verify "$1^{commit}") || exit 2
export TMPDIR=/home/demo/tmp
for w in ways308 suites308 time308; do
  d=/home/demo/Workspaces/koopa-rs-$w; [ -d $d ] || git -C $R worktree add -q --detach $d $C || exit 2
  git -C $d checkout -q --detach $C || exit 2
done
unset TMPDIR
mkdir -p $R-time308/it308 && cp "$H/time/time308.py" $R-time308/it308/
run() { POOL_THIS=1 $R/tools/dev/pool-run.sh "$1" $R-$2 "$3" > $N-$2.log 2>&1; local c=$?; echo "$(date +%H:%M) $2: exit $c, $N-$2.log"; echo $c > $N-$2.exit; }
WAYS='unset COBALTITE_THREE_WAYS; export COBALTITE_GOLDEN=full COBALTITE_TEST_SUDO=1; T="cargo test --locked -p cobaltite-cli --test three_ways"; $T --no-run || exit 9; $T -- --nocapture'
SUITES='export COBALTITE_TEST_SUDO=1; T="cargo test --locked --no-fail-fast"
  C="-p cobaltite-cli --test compile --test file_cases --test data_cases --test arithmetic_cases --test control_cases --test call_cases --test strings_cases --test table_cases --test library_routines --test unit_test --test coverage --test with_data --test flow_trace"
  L="-p cobaltite-native -p cobaltite-llvm --lib"; J="-p cobaltite-java --test objects --test looks"; I="-p cobaltite-interp --test objects --test options --test mf_hostfd --test sql"; R2="-p cobaltite-cli --test two_runs --test two_runs_sequences"; D="-p cobaltite-rules --test design_cases"
  for x in "$C" "$L" "$J" "$I" "$D" "$R2"; do $T $x --no-run || exit 9; done; rc=0
  for x in "$R2" "$C" "$L" "$J" "$I" "$D"; do COBALTITE_GOLDEN=full $T $x || rc=1; done
  echo "== NIST compiled"; COBALTITE_GOLDEN=full COBALTITE_NIST_COMPILE=1 CARGO_TARGET_DIR=$HOME/t/release308 cargo test --locked --release --no-fail-fast -p cobaltite-cli --test nist -- --nocapture || rc=1
  echo "== precheck"; tools/dev/precheck.sh --no-tests --batch main || rc=1; echo "SUITES rc=$rc"; exit $rc'
if [ "$2" = "$3" ]; then ( run "$2" ways308 "$WAYS"; run "$3" suites308 "$SUITES" ) & a=$!; b=$a
else run "$2" ways308 "$WAYS" & a=$!; run "$3" suites308 "$SUITES" & b=$!; fi
case $4 in $2) wait $a ;; esac; case $4 in $3) wait $b ;; esac
if [ "$4" = - ]; then echo 0 > $N-time308.exit; echo "the time was measured before: see its own log" > $N-time308.log; else run "$4" time308 "$(cat "$H/time/cmd.txt")"; fi
wait
for w in ways308 suites308; do echo "== $w"; awk '/Running /{split($0,x,"(");b=x[1]} /^test result/{print b, $4,$5,$6,$7}' $N-$w.log | sed 's/ *Running //' | cut -c1-110
  grep -nE "FAILED|panicked|^error|has overflowed|signal:|[Ss]kipped|three_ways: [0-9]+ (of|programs)|run results: [0-9]|does not differ|programs compiled|SUITES|^precheck of|no test target" $N-$w.log | cut -c1-240 | head -40; done
echo "== time"; sed -n '/^load/,$p' $N-time308.log | cut -c1-240
[ "$(cat $N-ways308.exit)$(cat $N-suites308.exit)$(cat $N-time308.exit)" = 000 ] && echo "AFTER-T1396: all ended with 0; read the percentages" || { echo "AFTER-T1396: not green"; exit 1; }
