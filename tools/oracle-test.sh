#!/usr/bin/env bash
# Runs the tests with an Oracle Database, which are ignored without one: those of
# `apps/cobaltite-cli/tests/oracle.rs`, and the cases of the interpreter of PL/SQL which Oracle
# runs (`cobaltite-description`, `cases_of_plsql_by_oracle`), with the feature `oracle`.
#
#   bash tools/oracle-test.sh [more options of cargo test]
#
# From the root of the repository, on Linux x64 with sudo, such as the build machines on EC2. The
# database is that of tools/oracle-db.sh, which tells what it takes from Oracle. Without
# COBALTITE_ORACLE_KEEP=1 the container is removed after the tests; with it, it is
# cobaltite-oracle, which stays and is used again, as the merge test does.
# The test of the programs translated to Java takes the Oracle JDBC driver (ojdbc11, under the
# Oracle Free Use Terms and Conditions) from Maven Central, and needs a JDK, 17 or later.
set -euo pipefail

. "$(dirname "${BASH_SOURCE[0]}")/oracle-db.sh"
# Both, also when the first fails; the exit is 1 if either does. The tests run at once: each
# program of `tests/oracle` uses its own tables (CBL_...), the tests which run the same programs
# (`with_the_database_and_with_the_answers` and `in_java_with_the_database`) lock each other in
# `tests/oracle.rs`, and the other tests use other tables or SCOTT.
failed=0
cargo test -p cobaltite-description --features oracle --locked "$@" -- --include-ignored || failed=1
cargo test -p cobaltite-cli --features oracle --test oracle --locked "$@" -- --include-ignored || failed=1
exit $failed
