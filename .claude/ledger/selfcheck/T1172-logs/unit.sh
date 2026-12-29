#!/bin/bash
# The tests of T1172, in order; run in ~/src of a pool machine. $1: first | rest
set -o pipefail
one() { echo "##### $*"; "$@" 2>&1 | grep -E '^test |^test result|FAILED|panicked|error|warning|overflow|signal|kipped|differ|cases \(|report-|assertion|left:|right:|told|which is' | grep -v '^test .* ok$' | cut -c1-600; }
R=$(seq -f 'REPORT-%03g' -s, 1 67 | sed 's/REPORT-040,//;s/REPORT-063,//')
if [ "$1" = first ]; then
  one cargo check --locked --tests -p cobaltite-semantics -p cobaltite-ir -p cobaltite-rules -p cobaltite-parser -p cobaltite-cli
  one env COBALTITE_CASES=$R cargo test --locked --no-fail-fast -p cobaltite-cli --test table_cases -- --exact table_cases --nocapture
  one cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- names_of_two_reports totals_of_a_report --nocapture
  one cargo test --locked --no-fail-fast -p cobaltite-cli --test graph_cases -- files_and_items_of_qualified --nocapture
  one cargo test --locked --no-fail-fast -p cobaltite-cli --test flow_trace -- use_reporting --nocapture
  one cargo test --locked --no-fail-fast -p cobaltite-semantics --test options
  one cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects -- a_report_name
else
  one cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp -p cobaltite-grammars -p cobaltite-parser -p cobaltite-rules
  one cargo test --locked --no-fail-fast -p cobaltite-java --test reports
  one cargo test --locked --no-fail-fast -p cobaltite-cli --test rules --test user_rules --test semantics --test check_for --test graph_cases --test graph --test graph_warnings --test flow_trace
  one env COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden -- --nocapture
fi
