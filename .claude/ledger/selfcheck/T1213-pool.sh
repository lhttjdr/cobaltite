# T1213, the one collected run, in the worktree on a pool machine:
#   /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1213-debugging "$(grep -v '^#' <this file>)"
# After it is green: commit, then tools/dev/precheck.sh 83f15aaea (which needs the commit).
t="cargo test --locked --no-fail-fast"
$t -p cobaltite-cobol -p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-backend -p cobaltite-interp
$t -p cobaltite-java --test programs --test micro_focus --test gnucobol --test keyed_and_sorted --test files_and_calls --test refused_when_run
$t -p cobaltite-lsp --test server
$t -p cobaltite-cli --lib
$t -p cobaltite-cli --test debugging_lines --test source_cases --test copy_left --test help --test input --test settings --test rules --test user_rules --test with_data --test copybooks --test line_endings --test flow_trace --test table_cases --test check_for --test semantics --test coverage --test format --test graph_warnings --test guide_copybooks --test arithmetic_cases --test gc_tabs --test java_names -- --nocapture
$t -p cobaltite-cli --test data_cases -- structure_cases a_sum_in_a_copybook_is_named_hrlhlhrwri10 the_guide_on_reports_in_copybooks_hrlhlhrwri10 the_guide_on_clauses_of_a_screen_group_hrlhlhpdf501
$t -p cobaltite-cli --test file_cases -- the_page_of_other_results_has_the_message_of_files_1030
COBALTITE_GOLDEN=full $t --release -p cobaltite-cli --test golden -- --nocapture
COBALTITE_GOLDEN=full $t --release -p cobaltite-backend --test backend whole_cobol85_suite
COBALTITE_RUN_RESULTS=1 $t -p cobaltite-cli --test three_ways results_of_run -- --nocapture
$t -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases
