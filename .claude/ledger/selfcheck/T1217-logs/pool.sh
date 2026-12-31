#!/usr/bin/env bash
# T1217, what is run in the pool, in this order: pool.sh tests | controls | (commit) | precheck. Logs beside this file.
set -uo pipefail
H=$(cd "$(dirname "$0")" && pwd); W=/home/demo/Workspaces/koopa-rs-t1217-plain-write; R="/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh ${POOL:-any} $W"
T='cargo test --locked --no-fail-fast'; F='apps/cobaltite-cli/tests/file_cases.rs'
ROWS=$(seq -f 'FILES-%g' -s, 1170 1236 | sed 's/,FILES-1231//'),FILES-945,FILES-946
case ${1:-} in
tests) # the list of tests-for.py, the rows first
  $R "set -x; COBALTITE_CASES=$ROWS $T -p cobaltite-cli --test file_cases -- file_cases --nocapture
  $T -p cobaltite-cli --test file_cases -- dev_stdout_is a_report_with_both files_as_the_guide record_zero every_row_has the_page_of_other
  $T -p cobaltite-runtime --lib -- files:: connection:: keyed::
  $T -p cobaltite-rules
  $T -p cobaltite-ir --lib -- tests::
  $T -p cobaltite-java --lib -- files::
  $T -p cobaltite-interp --test mf_organization --test mf_record_locks --test mf_assign_printer --test programs --test micro_focus --test gnucobol --test micro_focus_dialects --test mf_run_time_directives --test options --test micro_focus_probes
  $T -p cobaltite-java --test mf_record_locks --test run_records --test keyed_and_sorted --test files_and_calls --test nested_and_shared --test recursion --test programs --test micro_focus --test gnucobol --test unspecified
  $T -p cobaltite-cli --test flow_trace --test two_runs --test table_cases --test call_cases --test compile --test directive_cases --test java_names --test policy_of_file --test rules --test user_rules --test unspecified
  $T -p cobaltite-cli --test arithmetic_cases -- the_guide_on
  $T -p cobaltite-cli --test data_cases -- the_guide_on
  $T -p cobaltite-cli --test gc_tabs -- the_guide_on
  $T -p cobaltite-cli --test unit_test every_jvm
  COBALTITE_CASES=external-advancing-level-mf,external-advancing-mf $T -p cobaltite-cli --test format --test graph_warnings
  COBALTITE_THREE_WAYS=apps/cobaltite-cli/tests/file_cases.txt,apps/cobaltite-cli/tests/compile/external-advancing-mf.cbl,$F $T -p cobaltite-cli --test three_ways -- three_ways --nocapture
  COBALTITE_RUN_RESULTS=1 $T -p cobaltite-cli --test three_ways results_of_run -- --nocapture
  $T -p cobaltite-parser --test diagrams -- overview" > "$H/tests-1.log" 2>&1 ;;
controls) # one build with each condition behind MUT=<number> (controls.patch); the named rows have to turn red
  P=$(base64 -w0 "$H/controls.patch")
  $R "echo $P | base64 -d | git apply || exit 9; $T -p cobaltite-cli --test file_cases --no-run || exit 9
  while read -r m rows; do echo \"=== MUT \$m: \$rows\"; MUT=\$m COBALTITE_CASES=\$rows $T -p cobaltite-cli --test file_cases -- file_cases 2>&1 | grep -E '^FILES|cases differ|test result'; done <<'L'
0 $ROWS
1 FILES-1191,FILES-1193
2 FILES-1230
3 FILES-1211
4 FILES-1212
5 FILES-1197
6 FILES-1225,FILES-1227
7 FILES-1232
8 FILES-1233
10 FILES-1201,FILES-1202
11 FILES-1186,FILES-1189,FILES-1212
12 FILES-1186
13 FILES-1206
14 FILES-1186,FILES-1189
15 FILES-1212
L
  echo '=== MUT 9'; MUT=9 $T -p cobaltite-cli --test file_cases -- dev_stdout_is 2>&1 | grep -E 'panicked|test result'
  echo $P | base64 -d | git apply -R" > "$H/controls.log" 2>&1 ;;
precheck) $R 'tools/dev/precheck.sh 118f80ca7' > "$H/precheck.log" 2>&1 ;;
*) sed -n 2p "$0"; exit 2 ;;
esac
