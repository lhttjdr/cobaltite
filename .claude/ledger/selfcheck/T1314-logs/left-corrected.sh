/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh ${2:-any} /home/demo/Workspaces/koopa-rs-t1314 '
C="cargo test --locked --no-fail-fast"
$C -p cobaltite-interp --test sql --test mf_record_locks 2>&1
$C -p cobaltite-java --test sql -- neighbours_of_the binary_items_of_more rows_processed groups_ indicators_after guide_of answers_for_calls 2>&1
$C -p cobaltite-cli --test sql_compiled -- --nocapture 2>&1
$C -p cobaltite-cli --test guide_directives --test check_for --test graph_cases --test flow_trace 2>&1
$C -p cobaltite-cli --test file_cases -- file_cases rows_of have_their both_kinds 2>&1
$C -p cobaltite-cli --test call_cases -- call_cases linkage_part 2>&1
$C -p cobaltite-cli --test arithmetic_cases -- floating_moves 2>&1
$C -p cobaltite-cli --test compile -- compiled_programs_do_what_run_does check_refuses_nothing hostfd null_without 2>&1
$C -p cobaltite-cli --test three_ways -- --nocapture 2>&1
COBALTITE_RUN_RESULTS=1 $C -p cobaltite-cli --test three_ways results_of_run -- --nocapture 2>&1
' > $1 2>&1
