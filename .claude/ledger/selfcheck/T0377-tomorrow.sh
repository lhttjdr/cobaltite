#!/usr/bin/env bash
# T0377: everything which has not run on the tip of t0377-evidence-2, in one run of the pool. The log goes to selfcheck/T0377-logs/suites.log.
W=/home/demo/Workspaces/koopa-rs-t0377-evidence
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any $W "$(cat <<'CMD'
cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus --test sql --test rm_cobol -- unsettled byte_order_is_not
cargo test --locked --no-fail-fast -p cobaltite-rules
cargo test --locked --no-fail-fast -p cobaltite-cli --test input --test with_data --test settings --test call_cases --test compile --test table_cases --test procobol_statements --test control_cases --test policy_of_file --test java_names --test rules --test user_rules --test unspecified
cargo test --locked --no-fail-fast -p cobaltite-java --test files_and_calls --test nested_and_shared --test recursion --test programs --test micro_focus --test gnucobol --test keyed_and_sorted --test objects --test sql --test unspecified
cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_prototypes --test micro_focus_conventions --test programs --test micro_focus --test gnucobol --test pcw --test objects --test sql --test micro_focus_probes
cargo test --locked --no-fail-fast -p cobaltite-semantics --test prototypes
cargo test --locked --no-fail-fast -p cobaltite-cli --test format_corpus -- a_small_corpus
cargo test --locked --no-fail-fast -p cobaltite-cli --features oracle --test oracle -- refused_programs_share_no_object_with_the_others
cargo test --locked --no-fail-fast -p cobaltite-cli --test unit_test -- assumed_rules_are_told_for_a_suite
cargo test --locked --no-fail-fast -p cobaltite-interp --test rm_cobol -- byte_order_is_not_told_for_giving_by_reference
cargo test --locked --no-fail-fast -p cobaltite-ir --lib -- tests::
cargo test --locked --no-fail-fast -p cobaltite-parser --test diagrams -- diagrams_of_micro_focus diagrams_of_micro_focus_level_12 diagrams_of_micro_focus_levels_11_and_12_by_the_readings diagrams_of_ibm diagrams_of_fujitsu diagrams_of_acucobol diagrams_of_rm diagrams_of_hitachi acucobol_10_1_1_and_10_2_1_add_no_syntax_ecn_4483_4540 hitachi_syntax_by_edition_gd450576_gd450588 diagrams_of_open_esql before_accepted_from_must_precede_the_spec syntax_diagram_overview_is_current
cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases -- the_guide_on_unknown_parameters the_guide_on_filler_which_initialize_leaves_hrlhlhpdf90b the_guide_on_other_results
cargo test --locked --no-fail-fast -p cobaltite-cli --test data_cases -- a_sum_in_a_copybook_is_named_hrlhlhrwri10 the_guide_on_reports_in_copybooks_hrlhlhrwri10 the_guide_on_clauses_of_a_screen_group_hrlhlhpdf501
cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- the_page_of_other_results_has_the_message_of_files_1030
cargo test --locked --no-fail-fast -p cobaltite-cli --test unit_test every_jvm
cargo test --locked --no-fail-fast -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases
bash tools/dev/precheck.sh 3371a7131
until [ -e /run/oracle-ready ]; do sleep 2; done
bash tools/oracle-test.sh with_the_database_and_with_the_answers
CMD
)" > /home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T0377-logs/suites.log 2>&1
grep -E "FAILED|panicked|^error|kipped" /home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T0377-logs/suites.log; grep -c "^test result: ok" /home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T0377-logs/suites.log
# Green: RAD-074 gets its test (crates/cobaltite-interp/tests/sql.rs::unsettled_parts_of_the_run_rules_in_sql_guid_5ebbe48c_guid_f3afccf2), yes, yes, n/a and ok; then
# local-run.sh docs, fast-forward t0377-evidence to t0377-evidence-2, and the code gate.
