/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1314 '
C="cargo test --locked --no-fail-fast"
$C -p cobaltite-interp --test sql -- neighbours_of_the binary_items_of_more rows_processed 2>&1
$C -p cobaltite-java --test sql -- neighbours_of_the binary_items_of_more rows_processed 2>&1
$C -p cobaltite-cli --test sql_compiled -- neighbours_of_the binary_items_of_more rows_processed no_row_says the_values_of_a 2>&1
$C -p cobaltite-cli --test guide_directives -- guide 2>&1
' > $1 2>&1
