# One run in the pool for the part of the code which is begun:
#   tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1221-jacoco "$(cat <this file>)"
cargo test --locked --no-fail-fast -p cobaltite-java --test record --test programs --test micro_focus --test gnucobol --test descriptions --test markup --test sql --test random --test hexadecimal -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-cli --bin cobaltite jacoco_lines:: -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-ir --lib
cargo test --locked --no-fail-fast -p cobaltite-cli --test coverage --test java_names --test unit_test -- --nocapture
