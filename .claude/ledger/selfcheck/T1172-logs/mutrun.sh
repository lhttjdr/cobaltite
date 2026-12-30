R=$(seq -f "REPORT-%03g" -s, 29 69 | sed "s/REPORT-040,//;s/REPORT-063,//;s/REPORT-068,//")
cargo test --locked --no-run -p cobaltite-semantics --test options 2>&1 | grep -E '^error|warning: unused' ; cargo test --locked --no-run -p cobaltite-cli --test table_cases --test graph_cases --test file_cases 2>&1 | grep -E '^error|warning: unused'
for m in 0 1 2 3 4 5 6 7 8 9 10 11 12 13; do export MUT=$m; echo "== MUT $m"
 COBALTITE_CASES=$R cargo test --locked -p cobaltite-cli --test table_cases -- --exact table_cases --nocapture 2>&1 | grep -E '^report-[0-9]+' | cut -d' ' -f1 | tr '\n' ' '
 cargo test --locked --no-fail-fast -p cobaltite-semantics --test options 2>&1 | grep 'FAILED$'
 cargo test --locked -p cobaltite-cli --test graph_cases -- files_and_items_of_qualified 2>&1 | grep 'FAILED$'
 cargo test --locked -p cobaltite-cli --test file_cases -- names_of_two_reports 2>&1 | grep 'FAILED$'
done
