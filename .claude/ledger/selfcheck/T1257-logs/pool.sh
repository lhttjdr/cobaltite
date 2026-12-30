#!/usr/bin/env bash
# T1257 and T1258 in the pool: pool.sh tests | controls | precheck. The PM starts the machine. About 25, 15 and 40 minutes.
set -uo pipefail
R=/home/demo/Workspaces/koopa-rs; W=$R-t1257-code; L=$R/.claude/ledger/selfcheck
run() { "$R/tools/dev/pool-run.sh" any "$1" "$2"; }
C='cargo test --locked --no-fail-fast -p cobaltite-cli --test'
SHS=SHS-141,SHS-142,SHS-143,SHS-144,SHS-145,SHS-146,SHS-147,SHS-148,SHS-149,SHS-150
HIT=HIT-199,HIT-200,HIT-201,HIT-202,HIT-203,HIT-204
FIL=$(seq -s, -f 'FILES-%g' 1300 1324)
# On edba63e37 the runtime of Java does not compile, so every case with Java is red: a join left isAlphanumeric twice in CobolSql.java.
# The PM takes 88eeb9a61 (t1227-calls) into the branch, or joins the branches, first.
if [ "$(grep -c 'boolean isAlphanumeric(int' "$W/crates/cobaltite-java/src/CobolSql.java")" != 1 ]; then
  echo "first: git -C $W cherry-pick 88eeb9a61" >&2; exit 1
fi
case ${1:-} in
tests)
  # The whole tables of the two areas, as the code of all areas and of each WRITE changed; 117 new cases are in them: 46 SHS, 9 HIT,
  # 62 FILES. Expected: all green, nothing skipped but Oracle, MQ and ODBC.
  run "$W" "$C call_cases -- --exact --nocapture shared_storage_cases
    $C hitachi_cases -- --nocapture
    $C file_cases -- --nocapture
    $C data_cases -- --exact --nocapture the_guide_on_first_values_in_java_hrlhlhpdf40r
    $C arithmetic_cases -- --nocapture guide
    cargo test --locked --no-fail-fast -p cobaltite-runtime
    cargo test --locked --no-fail-fast -p cobaltite-java" > "$L/T1257-logs/tests.log" 2>&1
  cp "$L/T1257-logs/tests.log" "$L/T1258-logs/tests.log"
  grep -E 'test result|FAILED|panicked|^error|overflow|signal|kipped' "$L/T1257-logs/tests.log" ;;
controls)
  # One build of a copy with every condition behind MUT; each line has to be red, by the test which T125?-code.tsv names.
  X=$HOME/.cobaltite/scratch-moved/T1257/koopa-rs-t1257-controls
  [ -d "$X" ] || git -C "$W" worktree add --detach "$X" t1257-code || exit
  git -C "$X" checkout -q -- . && git -C "$X" checkout -q --detach t1257-code && git -C "$X" checkout -q -- . && git -C "$X" apply "$L/T1257-logs/controls.patch" || exit
  J='cargo test --locked --no-fail-fast -p cobaltite-java --test starting_values --'
  run "$X" "
    for n in 1 3 4; do echo == MUT=\$n; MUT=\$n $C call_cases -- --exact shared_storage_cases; done
    for n in 2 5 6 8 9 15 16 17 18; do echo == MUT=\$n; MUT=\$n $J; done
    echo == MUT=7; MUT=7 COBALTITE_CASES=$HIT $C hitachi_cases -- --exact hitachi_cases
    for n in 10 11 12 13 14; do echo == MUT=\$n; MUT=\$n COBALTITE_CASES=$FIL $C file_cases -- --exact file_cases; done" > "$L/T1257-logs/controls.log" 2>&1
  grep -E '^== |test result|cases differ|^test .*FAILED' "$L/T1257-logs/controls.log" ;;
precheck)
  run "$W" "tools/dev/precheck.sh edba63e37" > "$L/T1257-logs/precheck.log" 2>&1
  cp "$L/T1257-logs/precheck.log" "$L/T1258-logs/precheck.log"; tail -n 25 "$L/T1257-logs/precheck.log" ;;
*) sed -n 2p "$0" ;;
esac
