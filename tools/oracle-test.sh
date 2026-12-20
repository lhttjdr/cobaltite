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
# Both, also when the first fails; the exit is 1 if either does. One test at a time: the tests of
# the programs and those of Java run the same programs with the same user and tables, which they
# create and drop, so in parallel they would undo each other's tables.
failed=0
cargo test -p cobaltite-description --features oracle --locked "$@" -- --include-ignored --test-threads=1 || failed=1
cargo test -p cobaltite-cli --features oracle --test oracle --locked "$@" -- --include-ignored --test-threads=1 || failed=1
exit $failed
