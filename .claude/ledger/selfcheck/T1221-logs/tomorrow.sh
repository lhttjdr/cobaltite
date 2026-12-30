# One run in the pool, on a machine alone if possible (the last command takes long):
#   tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1221-jacoco "$(cat <this file>)" > <log>
[ -e $HOME/jacoco/lib/jacococli.jar ] || export JACOCO_LIB=$HOME/ref/jacoco; echo "JACOCO_LIB=$JACOCO_LIB"
cargo test --locked --no-fail-fast -p cobaltite-cli --bin cobaltite jacoco_lines:: -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-java --test record -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-cli --test jacoco --test coverage -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-cli --test unit_test --test help --test written_files --test java_names -- --nocapture
# What the changed runtime and the lowering reach
cargo test --locked --no-fail-fast -p cobaltite-java --test programs --test micro_focus --test gnucobol --test descriptions --test markup --test sql --test random --test hexadecimal
cargo test --locked --no-fail-fast -p cobaltite-ir --lib
cargo test --locked --no-fail-fast -p cobaltite-interp --test coverage --test programs
# The sweep: a part first, then all once (COV-132)
cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways coverage_of_java -- --nocapture
COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways coverage_of_java -- --nocapture
