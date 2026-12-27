#!/usr/bin/env bash
# Runs the tests with an Oracle Database, which are ignored without one: those of
# `apps/cobaltite-cli/tests/oracle.rs`, `oracle_sjis.rs` and `settings.rs`, and the cases of the interpreter of PL/SQL which Oracle
# runs (`cobaltite-description`, `cases_of_plsql_by_oracle`), with the feature `oracle`.
#
#   bash tools/oracle-test.sh [more options of cargo test]
#
# From the root of the repository, on Linux x64 with sudo, such as the build machines on EC2. The
# database is that of tools/oracle-db.sh, which tells what it takes from Oracle. Without
# COBALTITE_ORACLE_KEEP=1 the container is removed after the tests; with it, it is
# cobaltite-oracle (cobaltite-oracle-merge in the slot merge), which stays and is used again.
# The test of the programs translated to Java takes the Oracle JDBC driver (ojdbc11, under the
# Oracle Free Use Terms and Conditions) from Maven Central, and needs a JDK, 17 or later.
#
# With COBALTITE_ORACLE_JA16SJIS=start it also starts the database in JA16SJIS of tools/oracle-db.sh
# (COBALTITE_ORACLE_CHARSET=JA16SJIS, built the first time on this machine, which takes some 30 to
# 40 minutes), for `apps/cobaltite-cli/tests/oracle_sjis.rs`; with a connect string there it uses
# that database; without it those tests are skipped.
#
# COBALTITE_ORACLE_SLOT=task (the default) or merge chooses the set of containers of
# tools/oracle-db.sh. The whole run holds the lock of the slot, /tmp/cobaltite-oracle-<slot>.lock,
# so that two runs on one slot do not use the same tables at once; runs on the two slots do not
# wait for each other. The merge test uses the slot merge, tasks the slot task.
set -euo pipefail

slot=${COBALTITE_ORACLE_SLOT:-task}
case "$slot" in
  task | merge) ;;
  *) echo "COBALTITE_ORACLE_SLOT is task or merge, not $slot"; exit 1 ;;
esac
lock=/tmp/cobaltite-oracle-$slot.lock
# Called under `flock $lock` already: the lock is held by a process of which this is a child, and
# taking it again would wait for ever. /proc/locks names the process which holds a flock.
held_above() {
  [ -e "$lock" ] || return 1
  local inode holders p
  inode=$(stat -c %i "$lock")
  holders=" $(awk -v i=":$inode" '$2 == "FLOCK" && substr($6, length($6) - length(i) + 1) == i { print $5 }' /proc/locks | tr '\n' ' ')"
  p=$PPID
  while [ "${p:-0}" -gt 1 ]; do
    case "$holders" in *" $p "*) return 0 ;; esac
    p=$(sed 's/.*) //' "/proc/$p/stat" 2>/dev/null | cut -d' ' -f2)
  done
  return 1
}
if [ "${COBALTITE_ORACLE_LOCKED:-}" != "$slot" ] && ! held_above; then
  flock -n "$lock" true 2>/dev/null || echo "waiting for $lock"
  COBALTITE_ORACLE_LOCKED=$slot exec flock "$lock" bash "${BASH_SOURCE[0]}" "$@"
fi

if [ "${COBALTITE_ORACLE_JA16SJIS:-}" = start ]; then
  started=$(COBALTITE_ORACLE_CHARSET=JA16SJIS COBALTITE_ORACLE_PORT= COBALTITE_ORACLE_IMAGE= bash "$(dirname "${BASH_SOURCE[0]}")/oracle-db.sh") ||
    { echo "$started"; echo "the database in JA16SJIS did not start"; exit 1; }
  eval "$(printf '%s\n' "$started" | grep '^export ')"
fi
. "$(dirname "${BASH_SOURCE[0]}")/oracle-db.sh"
# Both, also when the first fails; the exit is 1 if either does. The tests run at once: each
# program of `tests/oracle` uses its own tables (CBL_...), the tests which run the same programs
# (`with_the_database_and_with_the_answers` and `in_java_with_the_database`) lock each other in
# `tests/oracle.rs`, and the other tests use other tables or SCOTT.
#
# A CONNECT which the listener refuses leaves the program without a connection, and what it does next
# fails with ORA-01012 (T0582): so the run ends with the refusals which the listeners of its databases
# logged meanwhile, such as TNS-12516 when all PROCESSES are taken, and the most processes and
# sessions which each instance had since it started (V$RESOURCE_LIMIT). Only of the containers of
# the slot which run here (not of a database elsewhere which COBALTITE_ORACLE_JA16SJIS names); the
# report never stops the run nor changes its exit code: its functions are called with `|| true`, in
# which bash does not exit at a failure.
case "$slot" in task) sjis=cobaltite-oracle-ja16sjis ;; merge) sjis=cobaltite-oracle-merge-ja16sjis ;; esac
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
failed=0
cargo test -p cobaltite-description --features oracle --locked "$@" -- --include-ignored || failed=1
cargo test -p cobaltite-cli --features oracle --test oracle --test oracle_sjis --test settings --locked "$@" -- --include-ignored || failed=1
listeners_after || true
exit $failed
