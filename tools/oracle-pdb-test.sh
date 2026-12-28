#!/usr/bin/env bash
# Tests tools/oracle-pdb.sh, and what tools/oracle-test.sh does with it, with the containers of
# tools/oracle-db.sh which run on this machine, beside other runs on them:
#
#   bash tools/oracle-pdb-test.sh [task|merge] [ja16sjis]      the slot, and its second container
#
# It takes up to five places for databases, and drops only what it made. The runs of
# tools/oracle-test.sh have a `cargo` which tests nothing, as it is about what is round the tests.
# Prints `ok` or what is wrong, which is also its exit code.
set -euo pipefail
slot=${1:-task}
case "$slot" in task) container=cobaltite-oracle port=1521 ;; merge) container=cobaltite-oracle-merge port=1531 ;; *) echo "task or merge, not $slot"; exit 2 ;; esac
[ "${2:-}" != ja16sjis ] || { container=$container-ja16sjis port=$((port + 1)); }
tools=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
pdb=$tools/oracle-pdb.sh
wrong() { echo "wrong: $*"; exit 1; }
sessions=()
work=$(mktemp -d)
cleanup() {
  for p in "${sessions[@]}"; do bash "$pdb" drop "$container" "$p" 2>/dev/null || true; kill "$p" 2>/dev/null || true; done
  rm -rf "$work"
}
trap cleanup EXIT
all() {
  printf '%s\n' 'SET HEADING OFF FEEDBACK OFF PAGESIZE 0' 'SELECT NAME FROM V$PDBS;' EXIT |
    sudo docker exec -i "$container" sqlplus -s / as sysdba
}
there() { all | grep -x "$1" >/dev/null; }
query() { # <connect string on this machine> <user/password> <statement>
  printf '%s\n' 'SET HEADING OFF FEEDBACK OFF PAGESIZE 0' "$3" EXIT |
    sudo docker exec -i "$container" sqlplus -s -L "$2@//localhost:1521/${1##*/}" | tr -d ' \t\r\n'
}
# Three runs: processes which live as long as they are told.
for _ in 1 2 3; do sleep 1000 & sessions+=($!); done
a=${sessions[0]} b=${sessions[1]} lost=${sessions[2]}

# Two runs at once, each with a database for the same suite, and one for another suite.
bash "$pdb" create "$container" "$port" "$a" plsql >"$work/a" &
one=$!
bash "$pdb" create "$container" "$port" "$b" plsql >"$work/b" & two=$!
wait $one || wrong "create of the first run"
wait $two || wrong "create of the second run"
at_a=$(sed -n 's/^plsql //p' "$work/a") at_b=$(sed -n 's/^plsql //p' "$work/b")
[[ $at_a == "//localhost:$port/CBL_R"*_PLSQL && $at_b == "//localhost:$port/CBL_R"*_PLSQL && $at_a != "$at_b" ]] || wrong "the names $at_a and $at_b"

# A table of one is not in the other, and the users of the tests are in both.
query "$at_a" COBALTITE/COBALTITE 'CREATE TABLE CBL_ONLY_A (N NUMBER);' >/dev/null
count="SELECT COUNT(*) FROM USER_TABLES WHERE TABLE_NAME = 'CBL_ONLY_A';"
[ "$(query "$at_a" COBALTITE/COBALTITE "$count")" = 1 ] || wrong "the table is not in its own database"
[ "$(query "$at_b" COBALTITE/COBALTITE "$count")" = 0 ] || wrong "the table is in the database of the other run"
for at in "$at_a" "$at_b"; do
  [ "$(query "$at" SCOTT/TIGER 'SELECT USER FROM DUAL;')" = SCOTT ] || wrong "SCOTT does not log on to $at"
  [ "$(query "$at" COBALTITE/COBALTITE "SELECT COUNT(*) FROM ALL_DIRECTORIES WHERE DIRECTORY_NAME = 'CBL_LOB_DIR';")" = 1 ] || wrong "CBL_LOB_DIR is not in $at"
done

# A run which is gone without dropping its database: the next `create` drops it, and not those of
# the runs which live.
at_lost=$(bash "$pdb" create "$container" "$port" "$lost" settings | sed -n 's/^settings //p')
there "${at_lost##*/}" || wrong "$at_lost was not made"
kill "$lost"
wait "$lost" 2>/dev/null || true
bash "$pdb" create "$container" "$port" "$a" oracle >/dev/null 2>&1 || wrong "create after a lost run"
! there "${at_lost##*/}" || wrong "$at_lost of a lost run is still there"
there "${at_a##*/}" && there "${at_b##*/}" || wrong "a database of a run which lives was dropped"

# No place: with 0 minutes to wait it says so at once, and makes nothing.
if COBALTITE_ORACLE_PDB_WAIT=0 bash "$pdb" create "$container" "$port" "$b" s{1..18} >"$work/full" 2>&1; then wrong "create of more than MAX_PDBS databases"; fi
grep -q "$container has no place for 18 databases, only for [0-9]* (MAX_PDBS); there are:.*${at_b##*/}" "$work/full" || wrong "the message of no place: $(cat "$work/full")"
there "${at_b##*/}" || wrong "create without a place dropped a database"
! all | grep "${at_b%_PLSQL}_S[0-9]" >/dev/null || wrong "create without a place made some"

# A failure on the way, here of the second of two, whose folder is a file: exit 1 and no connect
# strings, and `drop` takes the first.
run_b=${at_b##*/} run_b=${run_b%_PLSQL}
sudo docker exec "$container" touch "/opt/oracle/oradata/FREE/${run_b}_BAD"
if bash "$pdb" create "$container" "$port" "$b" good bad >"$work/half" 2>"$work/half.err"; then wrong "create of a database whose folder is a file"; fi
sudo docker exec "$container" rm -f "/opt/oracle/oradata/FREE/${run_b}_BAD"
[ ! -s "$work/half" ] && grep -q '^ORA-' "$work/half.err" || wrong "a failure on the way: $(cat "$work/half" "$work/half.err")"
there "${run_b}_GOOD" || wrong "the first database was not made before the failure"

# `drop` takes all of its run, and only those.
bash "$pdb" drop "$container" "$a"
! there "${at_a##*/}" && ! there "$(basename "${at_a%_PLSQL}_ORACLE")" || wrong "a database is left after drop"
there "${at_b##*/}" || wrong "drop took the database of another run"
bash "$pdb" drop "$container" "$b"
! all | grep "$run_b" >/dev/null || wrong "a database of the second run is left after drop"

# Too few places by one, until a run drops its database: `create` waits, says so, and goes on. It is
# stopped at its first database, as all would take minutes; `drop` waits for its lock.
bash "$pdb" create "$container" "$port" "$a" plsql >/dev/null
limit=$(echo "SELECT VALUE FROM V\$PARAMETER WHERE NAME = 'max_pdbs';" | sudo docker exec -i "$container" sqlplus -s / as sysdba | grep -oE '[0-9]+')
places=$((limit + 1 - $(all | grep -c '[A-Z]')))
bash "$pdb" create "$container" "$port" "$b" $(seq -f 'w%g' $((places + 1))) >"$work/waits" 2>&1 &
waits=$!
for _ in $(seq 240); do grep -q waiting "$work/waits" && break; sleep 0.5; done
grep -q "$container has no place for $((places + 1)) databases, only for $places (MAX_PDBS)" "$work/waits" || wrong "the message of a wait: $(cat "$work/waits")"
! there "${run_b}_W1" || wrong "create made a database without a place for all"
bash "$pdb" drop "$container" "$a"
for _ in $(seq 240); do ! there "${run_b}_W1" || break; sleep 0.5; done
there "${run_b}_W1" || wrong "create does not go on when there is a place: $(cat "$work/waits")"
kill "$waits" && wait "$waits" 2>/dev/null || true
bash "$pdb" drop "$container" "$b"
! all | grep "$run_b" >/dev/null || wrong "a database is left of a create which was stopped"

# Whole runs of tools/oracle-test.sh, in the first container only.
[ "${2:-}" != ja16sjis ] || { echo ok; exit 0; }
mkdir "$work/bin"
cat >"$work/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
# Tests nothing: says which databases it got, and fails, or stays while a file is there, if it is told to.
echo "cargo ${COBALTITE_ORACLE:-none} ${COBALTITE_ORACLE_JA16SJIS:-none} $*"
echo "threads ${RUST_TEST_THREADS:-none} jobs ${COBALTITE_TEST_JOBS:-none}"
case "$*" in *"${FAKE_FAILS:-no such}"*) exit 101 ;; *) while [ -e "${FAKE_STAYS:-/no such}" ]; do sleep 0.2; done ;; esac
CARGO
chmod +x "$work/bin/cargo"
run() { env "$@" PATH="$work/bin:$PATH" COBALTITE_ORACLE_SLOT="$slot" COBALTITE_ORACLE_KEEP=1 bash "$tools/oracle-test.sh"; }
of_log() { sed -n "s,^cargo //localhost:$port/\(CBL_R[^ ]*\) .*,\1,p" "$1"; }

# All suites run after one fails, each with its own database; the exit is not 0, and none is left.
# A database elsewhere, which COBALTITE_ORACLE_JA16SJIS names, is given to the tests as it is.
# COBALTITE_ORACLE is that of the script, whatever it was before.
if run RUST_TEST_THREADS=3 COBALTITE_TEST_JOBS=2 COBALTITE_ORACLE=//before:1/Y COBALTITE_ORACLE_JA16SJIS=//elsewhere:1/X FAKE_FAILS=cobaltite-description >"$work/fails" 2>&1; then wrong "a failed suite gives exit 0"; fi
[ "$(of_log "$work/fails" | sort -u | wc -l)" = 3 ] || wrong "the suites after a failed one: $(cat "$work/fails")"
[ "$(grep -c '^cargo .* //elsewhere:1/X ' "$work/fails")" = 4 ] || wrong "the database elsewhere: $(cat "$work/fails")"
[ "$(grep -cx 'threads 3 jobs 2' "$work/fails")" = 4 ] || wrong "threads which are set: $(cat "$work/fails")"
for name in $(of_log "$work/fails"); do ! there "$name" || wrong "$name is left after a failed suite"; done
run -u COBALTITE_ORACLE_JA16SJIS -u RUST_TEST_THREADS -u COBALTITE_TEST_JOBS COBALTITE_ORACLE_SUITES=settings >"$work/passes" 2>&1 || wrong "a run without a failure: $(cat "$work/passes")"
grep -q "^cargo //localhost:$port/CBL_R[^ ]* none " "$work/passes" && [ "$(grep -c '^cargo ' "$work/passes")" = 1 ] || wrong "COBALTITE_ORACLE_SUITES: $(cat "$work/passes")"
grep -qx 'threads 12 jobs 6' "$work/passes" || wrong "the threads of a run: $(cat "$work/passes")"
for name in $(of_log "$work/passes"); do ! there "$name" || wrong "$name is left after a run"; done
if run COBALTITE_ORACLE_SUITES=setings >"$work/unknown" 2>&1; then wrong "a suite which there is not gives exit 0"; fi

# A run which is killed in the middle, beside one which lives: the next run drops its database, and
# the one which lives keeps its own to its end.
touch "$work/stay"
env PATH="$work/bin:$PATH" COBALTITE_ORACLE_SLOT="$slot" COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=settings FAKE_STAYS="$work/stay" \
  bash "$tools/oracle-test.sh" >"$work/killed" 2>&1 &
killed=$!
run COBALTITE_ORACLE_SUITES=settings FAKE_STAYS="$work/stay" >"$work/lives" 2>&1 &
lives=$!
for _ in $(seq 240); do [ -n "$(of_log "$work/killed")" ] && [ -n "$(of_log "$work/lives")" ] && break; sleep 0.5; done
kill -9 "$killed"
wait "$killed" 2>/dev/null || true
name=$(of_log "$work/killed")
there "$name" || wrong "the database $name of the killed run"
run COBALTITE_ORACLE_SUITES=settings >"$work/next" 2>&1 || wrong "the run after a killed one: $(cat "$work/next")"
grep -q "dropping $name, left by a lost run" "$work/next" && ! there "$name" || wrong "$name of a killed run is left: $(cat "$work/next")"
there "$(of_log "$work/lives")" || wrong "the database of a run which lives was dropped"
# The instance does not start again while a run has a database there. Only in the slot merge: if this
# went wrong, it would stop what others do in the slot task.
if [ "$slot" = merge ]; then
  if COBALTITE_ORACLE_SLOT=$slot COBALTITE_ORACLE_PROCESSES=100000 bash "$tools/oracle-db.sh" >"$work/processes" 2>&1; then wrong "more PROCESSES while a run lives"; fi
  grep -q "it cannot start again while tests use.*$(of_log "$work/lives")" "$work/processes" || wrong "the message of PROCESSES: $(cat "$work/processes")"
fi
rm "$work/stay"
wait "$lives" || wrong "the run beside a killed one: $(cat "$work/lives")"
! there "$(of_log "$work/lives")" || wrong "the database of the run beside a killed one is left"

# A run which gets SIGTERM ends with its suite, not with 0, and drops its database.
touch "$work/stay"
env PATH="$work/bin:$PATH" COBALTITE_ORACLE_SLOT="$slot" COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=settings FAKE_STAYS="$work/stay" \
  bash "$tools/oracle-test.sh" >"$work/ended" 2>&1 &
ended=$!
for _ in $(seq 240); do [ -n "$(of_log "$work/ended")" ] && break; sleep 0.5; done
name=$(of_log "$work/ended")
there "$name" || wrong "the run which gets SIGTERM has no database: $(cat "$work/ended")"
kill "$ended"
rm "$work/stay"
code=0; wait "$ended" || code=$?
[ $code = 143 ] || wrong "exit $code after SIGTERM: $(cat "$work/ended")"
! there "$name" || wrong "$name is left after SIGTERM"
echo ok
