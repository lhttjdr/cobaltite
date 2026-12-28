#!/usr/bin/env bash
# Runs the tests with an Oracle Database, which are ignored without one: those of
# `apps/cobaltite-cli/tests/oracle.rs`, `oracle_sjis.rs` and `settings.rs`, and the cases of the interpreter of PL/SQL which Oracle
# runs (`cobaltite-description`, `cases_of_plsql_by_oracle`), with the feature `oracle`.
#
#   bash tools/oracle-test.sh [more options of cargo test]
#
# From the root of the repository, on Linux x64 with sudo, such as the build machines on EC2. The
# database is that of tools/oracle-db.sh, which tells what it takes from Oracle. Without
# COBALTITE_ORACLE_KEEP=1 the container is one of this run, on a free port, removed after the tests; with it, it is
# cobaltite-oracle (cobaltite-oracle-merge in the slot merge), which stays and is used again.
# The test of the programs translated to Java takes the Oracle JDBC driver (ojdbc11, under the
# Oracle Free Use Terms and Conditions) from Maven Central, and needs a JDK, 17 or later.
#
# With COBALTITE_ORACLE_JA16SJIS=start it also starts the database in JA16SJIS of tools/oracle-db.sh
# (COBALTITE_ORACLE_CHARSET=JA16SJIS, built the first time on this machine, which takes some 30 to
# 40 minutes), for `apps/cobaltite-cli/tests/oracle_sjis.rs`; with a connect string there it uses
# that database; without it those tests are skipped.
#
# Each suite has databases of its own (PDB) in the containers, which this script makes before the
# tests, gives them in COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS, and drops after them, also
# when they fail or the run is interrupted (tools/oracle-pdb.sh). So no suite and no other run
# meets its tables, and runs on the same containers need not wait for each other. A database
# elsewhere, which COBALTITE_ORACLE_JA16SJIS names, is used as it is.
#
#   suite     tests                                                         databases
#   plsql     cobaltite-description                                         both
#   oracle    apps/cobaltite-cli/tests/oracle.rs                            both
#   sjis      apps/cobaltite-cli/tests/oracle_sjis.rs                       JA16SJIS
#   settings  apps/cobaltite-cli/tests/settings.rs                          AL32UTF8
#
# The suites run one after another. Each has at most 12 tests at once (RUST_TEST_THREADS), and a test
# of many programs at most 6 of them at once (COBALTITE_TEST_JOBS), unless these are set: with one for
# each core, a run starts some 100 `javac` and as many programs, which fills the memory of a machine
# that others use too.
#
# COBALTITE_ORACLE_SUITES names the suites to run, all four by default. COBALTITE_ORACLE_SLOT=task
# (the default) or merge chooses the set of containers of tools/oracle-db.sh.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export RUST_TEST_THREADS=${RUST_TEST_THREADS:-12} COBALTITE_TEST_JOBS=${COBALTITE_TEST_JOBS:-6}
slot=${COBALTITE_ORACLE_SLOT:-task}
case "$slot" in
  task) sjis=cobaltite-oracle-ja16sjis sjis_port=1522 ;;
  merge) sjis=cobaltite-oracle-merge-ja16sjis sjis_port=1532 ;;
  *) echo "COBALTITE_ORACLE_SLOT is task or merge, not $slot"; exit 1 ;;
esac
read -r -d '' -a list <<<"${COBALTITE_ORACLE_SUITES:-plsql oracle sjis settings}" || true
[ ${#list[@]} -gt 0 ] || { echo "COBALTITE_ORACLE_SUITES names no suite"; exit 1; }
suites=" ${list[*]} "
for suite in "${list[@]}"; do
  case "$suite" in plsql | oracle | sjis | settings) ;; *) echo "COBALTITE_ORACLE_SUITES: there is no suite $suite"; exit 1 ;; esac
done

# Before the containers start, so that a run which is stopped then removes what it started.
trap 'exit 130' INT
trap 'exit 143' TERM HUP
sjis_here=
if [ "${COBALTITE_ORACLE_JA16SJIS:-}" = start ]; then
  started=$(COBALTITE_ORACLE_CHARSET=JA16SJIS COBALTITE_ORACLE_PORT= COBALTITE_ORACLE_IMAGE= bash "$here/oracle-db.sh") ||
    { echo "$started"; echo "the database in JA16SJIS did not start"; exit 1; }
  eval "$(printf '%s\n' "$started" | grep '^export ')"
  sjis_here=1
fi
. "$here/oracle-db.sh"

made=$(mktemp -d)
cleanup() {
  # A `create` which still runs would make databases after the `drop`; it ends after its present step.
  local creates
  creates=$(jobs -pr)
  [ -z "$creates" ] || { kill $creates 2>/dev/null; wait $creates 2>/dev/null; } || true
  bash "$here/oracle-pdb.sh" drop "$name" $$ || true
  [ -z "$sjis_here" ] || bash "$here/oracle-pdb.sh" drop "$sjis" $$ || true
  # As the trap of tools/oracle-db.sh, which this one replaces.
  [ -n "${COBALTITE_ORACLE_KEEP:-}" ] || sudo docker rm -f "$name" >/dev/null 2>&1 || true
  rm -rf "$made"
}
trap cleanup EXIT
# The databases of the suites $4 on which are to run, in container $2, into the file $1. In the
# background only, where `create` takes the place of the shell, so that `cleanup` reaches it.
databases() {
  local file=$1 container=$2 port=$3 suite wanted=()
  shift 3
  for suite; do [[ $suites != *" $suite "* ]] || wanted+=("$suite"); done
  [ ${#wanted[@]} -eq 0 ] || exec bash "$here/oracle-pdb.sh" create "$container" "$port" $$ "${wanted[@]}" >"$made/$file"
}
databases al32utf8 "$name" "$port" plsql oracle settings &
first=$!
second=
[ -z "$sjis_here" ] || { databases ja16sjis "$sjis" "$sjis_port" plsql oracle sjis & second=$!; }
wait $first
[ -z "$second" ] || wait $second
# Runs `cargo test` for the suite $1, if it is to run, with its databases.
suite() {
  local suite=$1 at at_sjis=${COBALTITE_ORACLE_JA16SJIS:-}
  shift
  [[ $suites == *" $suite "* ]] || return 0
  at=$(sed -n "s/^$suite //p" "$made/al32utf8" 2>/dev/null) || true
  [ -z "$sjis_here" ] || at_sjis=$(sed -n "s/^$suite //p" "$made/ja16sjis")
  echo "suite $suite: ${at:-no database in AL32UTF8}, ${at_sjis:-no database in JA16SJIS}"
  (
    unset COBALTITE_ORACLE COBALTITE_ORACLE_JA16SJIS
    [ -z "$at" ] || export COBALTITE_ORACLE=$at
    [ -z "$at_sjis" ] || export COBALTITE_ORACLE_JA16SJIS=$at_sjis
    cargo test --features oracle --locked "$@"
  )
}
# All suites, also when one fails; the exit is 1 if any does. The tests of a suite run at once: each
# program of `tests/oracle` uses its own tables (CBL_...), the tests which run the same programs
# (`with_the_database_and_with_the_answers` and `in_java_with_the_database`) lock each other in
# `tests/oracle.rs`, and the other tests use other tables or SCOTT.
#
# A CONNECT which the listener refuses leaves the program without a connection, and what it does next
# fails with ORA-01012 (T0582): so the run ends with the refusals which the listeners of its databases
# logged meanwhile, such as TNS-12516 when all PROCESSES are taken, and the most processes and
# sessions which each instance had since it started (V$RESOURCE_LIMIT); other runs on the same
# containers count there too. Only of the containers of the slot which run here (not of a database
# elsewhere which COBALTITE_ORACLE_JA16SJIS names); the report never stops the run nor changes its
# exit code: its functions are called with `|| true`, in which bash does not exit at a failure.
declare -A logged=()
listener_log() { sudo docker exec "$1" sh -c 'cat /opt/oracle/diag/tnslsnr/*/listener/trace/listener.log' 2>/dev/null; }
listeners_before() {
  local c
  for c in "$name" "$sjis"; do
    [ "$(sudo docker inspect -f '{{.State.Running}}' "$c" 2>/dev/null)" = true ] || continue
    logged[$c]=$(listener_log "$c" | wc -l)
  done
}
listeners_after() {
  local c refused
  for c in "${!logged[@]}"; do
    refused=$(listener_log "$c" | tail -n +$((${logged[$c]} + 1)) | grep -E 'TNS-|blocked')
    echo "listener of $c: $(printf '%s' "$refused" | grep -c '^TNS-') refusals during the run"
    printf '%s\n' "$refused" | grep -E 'TNS-|blocked' | sed 's/^[0-9A-Z-]* [0-9:]* \* //' | sort | uniq -c | sort -rn | head -5
    printf '%s\n' 'SET HEADING OFF FEEDBACK OFF PAGESIZE 0' \
      "SELECT RESOURCE_NAME || ' ' || MAX_UTILIZATION || ' of ' || LIMIT_VALUE FROM V\$RESOURCE_LIMIT WHERE RESOURCE_NAME IN ('processes', 'sessions');" 'EXIT' |
      sudo docker exec -i "$c" sqlplus -s / as sysdba | sed "s/^/most $c: /"
  done
}
listeners_before || true
# The runtime of compiled programs, which cargo test does not build.
cargo build --features oracle --locked -p cobaltite-native || exit 1
failed=0
suite plsql -p cobaltite-description "$@" -- --include-ignored || failed=1
suite oracle -p cobaltite-cli --test oracle "$@" -- --include-ignored || failed=1
suite sjis -p cobaltite-cli --test oracle_sjis "$@" -- --include-ignored || failed=1
suite settings -p cobaltite-cli --test settings "$@" -- --include-ignored || failed=1
listeners_after || true
exit $failed
