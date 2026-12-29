#!/usr/bin/env bash
# Pluggable databases (PDB) of their own for the suites of the Oracle tests, in a container of
# tools/oracle-db.sh which runs on this machine. tools/oracle-test.sh makes and drops them; with a
# database of its own a suite shares no table with the others, nor with another run.
#
#   bash tools/oracle-pdb.sh create <container> <port> <pid> <suite>...
#                      makes one for each suite and prints a line `<suite> //localhost:<port>/<name>` each
#   bash tools/oracle-pdb.sh drop <container> <pid>      drops those of the run <pid>
#   bash tools/oracle-pdb.sh lost <container> [held]     drops those of runs which are gone; held: the caller has the lock
#   bash tools/oracle-pdb.sh users <container> <name>    makes the users of the tests in a PDB
#
# <pid> is the process of the run. A PDB is called CBL_R<pid>_<its start>_<suite>, both in
# hexadecimal, the start in clock ticks since the machine started: that is one process and no
# other, so a PDB whose process is gone was left by a lost run, and `create` drops it first. The
# PDBs of a run which lives are left alone, and so is one whose name is not of that form. `create`
# ends when its run does, or at SIGTERM, after the statement which runs.
#
# A PDB is made of PDB$SEED, in some 8 s, and gets the users of the tests. A clone of a prepared PDB
# takes as long. The first on a machine whose disk is a new copy of an image takes up to 2 minutes, as
# the files of PDB$SEED are then read for the first time. Not of FREEPDB1, which has what earlier runs
# left there.
#
# Oracle Database Free takes MAX_PDBS, 18: with FREEPDB1 17 are left. `create` makes all of a run or
# none, so that two runs do not wait for each other half done, and waits COBALTITE_ORACLE_PDB_WAIT
# minutes, 20, for as many places as it needs; then it says which databases there are, and fails. When
# it fails on the way, `drop` takes what it made.
set -euo pipefail

usage() { sed -n '6,10p' "${BASH_SOURCE[0]}" >&2; exit 2; }
[ $# -ge 3 ] || [ "$#:${1:-}" = 2:lost ] || usage
[ "${1:-}" != lost ] || [ $# -eq 2 ] || [ "$#:$3" = 3:held ] || usage
command=$1 container=$2
data=/opt/oracle/oradata/FREE

# The statements of the standard input as SYSDBA; what they print, or their errors and exit 1.
# Errors which the pattern $1 names are none: what is to be made is there already, or is gone.
sql() {
  local out
  out=$({ echo 'SET HEADING OFF FEEDBACK OFF PAGESIZE 0 LINESIZE 300 VERIFY OFF'; cat; echo EXIT; } |
    sudo docker exec -i "$container" sqlplus -s / as sysdba) || { printf '%s\n' "$out" >&2; return 1; }
  if printf '%s\n' "$out" | grep -E '^(ORA|SP2)-' | grep -Ev "^(${1:-none})" >/dev/null; then
    printf '%s\n' "$out" >&2
    return 1
  fi
  printf '%s\n' "$out" | grep -Ev '^(ORA-.*)?$' || true
}

# The users of the tests:
# - COBALTITE with the password COBALTITE, with the roles gvenzl/oracle-free gives its APP_USER, or
#   with those of the other image; and the right to make directory objects, for the BFILE tests;
# - SCOTT with the password TIGER, as which the sample programs of the Pro*COBOL guides log on; the
#   test of the samples makes its tables and packages from the guide;
# - CBL_PLAIN with the password CBL_PLAIN, whose schema gets objects which hide those of SYS;
# - CBL_LOB_DIR, the DIRECTORY of the BFILE tests, on a folder which tools/oracle-db.sh makes in
#   the container.
charset() { echo "SELECT VALUE FROM NLS_DATABASE_PARAMETERS WHERE PARAMETER = 'NLS_CHARACTERSET';" | sql | tr -d ' \r\n'; }
users_sql() {
  local roles='CONNECT, RESOURCE, CREATE VIEW, CREATE MATERIALIZED VIEW, CREATE SYNONYM'
  [ "$1" != AL32UTF8 ] || roles=DB_DEVELOPER_ROLE
  printf '%s\n' 'CREATE USER COBALTITE IDENTIFIED BY COBALTITE QUOTA UNLIMITED ON USERS;' \
    "GRANT $roles TO COBALTITE;" 'GRANT CREATE ANY DIRECTORY TO COBALTITE;' \
    'CREATE USER SCOTT IDENTIFIED BY TIGER QUOTA UNLIMITED ON USERS;' 'GRANT CONNECT, RESOURCE TO SCOTT;' \
    'CREATE USER CBL_PLAIN IDENTIFIED BY CBL_PLAIN;' 'GRANT CREATE SESSION, CREATE PROCEDURE TO CBL_PLAIN;' \
    "CREATE OR REPLACE DIRECTORY CBL_LOB_DIR AS '/tmp/cobaltite-lob';"
}
# ORA-01920: the user is there already.
users() { { echo "ALTER SESSION SET CONTAINER = $1;"; users_sql "$(charset)"; } | sql ORA-01920 >/dev/null; }

# Of the instance: held while PDBs are made or dropped, not while a run uses them. Opened to read, as
# Linux lets nobody open a file of another user in /tmp to write (fs.protected_regular): so the runs of
# all users of the machine take the same lock.
lock() {
  local file=/tmp/cobaltite-oracle-pdb-$container.lock
  [ -e "$file" ] || (umask 022; : >>"$file") 2>/dev/null || true
  [ -r "$file" ] || { echo "the lock $file cannot be read" >&2; exit 1; }
  exec 9<"$file"
  flock 9
}
unlock() { exec 9>&-; }

# The PDB whose name begins with $1.
names() { echo "SELECT NAME FROM V\$PDBS WHERE INSTR(NAME, '$1') = 1 ORDER BY NAME;" | sql; }
# ORA-65020: closed already; ORA-65011: there is none.
drop() {
  printf '%s\n' "ALTER PLUGGABLE DATABASE $1 CLOSE IMMEDIATE;" "DROP PLUGGABLE DATABASE $1 INCLUDING DATAFILES;" |
    sql 'ORA-65020|ORA-65011' >/dev/null
  sudo docker exec "$container" sh -c "rm -rf '$data/$1'"
}
# The run <pid> as it is in a name; nothing if there is no such process.
run_of() {
  local stat
  stat=$(cat "/proc/$1/stat" 2>/dev/null) || return 0
  set -- "$1" ${stat##*) }
  printf 'CBL_R%X_%X' "$1" "${21}"
}
drop_lost() {
  local all name pid
  all=$(names CBL_R)
  for name in $all; do
    [[ $name =~ ^CBL_R([0-9A-F]+)_[0-9A-F]+_[A-Z0-9]+$ ]] || continue
    pid=$((16#${BASH_REMATCH[1]}))
    case "$name" in "$(run_of "$pid")"_*) ;; *) echo "dropping $name, left by a lost run" >&2; drop "$name" ;; esac
  done
}

free_places() { echo "SELECT (SELECT TO_NUMBER(VALUE) FROM V\$PARAMETER WHERE NAME = 'max_pdbs') - (SELECT COUNT(*) FROM V\$PDBS WHERE CON_ID > 2) FROM DUAL;" | sql | tr -d ' \r\n\t'; }

create() {
  local port=$1 pid=$2 run suite name places there until=$((SECONDS + 60 * ${COBALTITE_ORACLE_PDB_WAIT:-20})) waited=
  shift 2
  run=$(run_of "$pid")
  [ -n "$run" ] || { echo "there is no process $pid" >&2; exit 1; }
  lives() { [ "$(run_of "$pid")" = "$run" ] || { echo "the run $pid has ended: no databases for it" >&2; exit 1; }; }
  trap 'exit 143' TERM HUP
  while :; do
    lock
    lives
    drop_lost
    places=$(free_places)
    [[ $places =~ ^-?[0-9]+$ ]] || { echo "the free places of $container could not be read: $places" >&2; exit 1; }
    [ "$places" -lt $# ] || break
    there=$(names CBL_)
    unlock
    [ $SECONDS -lt $until ] || { echo "$container has no place for $# databases, only for $places (MAX_PDBS); there are:" $there >&2; exit 1; }
    [ -n "$waited" ] || echo "waiting up to ${COBALTITE_ORACLE_PDB_WAIT:-20} minutes: $container has no place for $# databases, only for $places (MAX_PDBS)" >&2
    waited=1
    sleep 10
  done
  for suite; do
    lives
    name=${run}_${suite^^}
    sql <<SQL
CREATE PLUGGABLE DATABASE $name ADMIN USER CBL_ADMIN IDENTIFIED BY CBL_ADMIN DEFAULT TABLESPACE USERS DATAFILE '$data/$name/users01.dbf' SIZE 10M AUTOEXTEND ON FILE_NAME_CONVERT = ('$data/pdbseed/', '$data/$name/');
ALTER PLUGGABLE DATABASE $name OPEN;
SQL
    users "$name"
    # The listener knows the service once it is registered, which REGISTER does at once.
    echo 'ALTER SYSTEM REGISTER;' | sql
  done
  unlock
  for suite; do
    name=${run}_${suite^^}
    for _ in $(seq 60); do
      echo EXIT | sudo docker exec -i "$container" sqlplus -s -L "COBALTITE/COBALTITE@//localhost:1521/$name" >/dev/null 2>&1 && break
      sleep 1
    done
    echo EXIT | sudo docker exec -i "$container" sqlplus -s -L "COBALTITE/COBALTITE@//localhost:1521/$name" >/dev/null 2>&1 ||
      { echo "$name of $container does not take CONNECT" >&2; exit 1; }
    echo "$suite //localhost:$port/$name"
  done
}

case "$command" in
  create)
    [ $# -ge 5 ] || usage
    create "${@:3}"
    ;;
  drop)
    run=$(run_of "$3")
    [ -n "$run" ] || { echo "there is no process $3" >&2; exit 1; }
    lock
    all=$(names "${run}_")
    for name in $all; do drop "$name"; done
    ;;
  lost)
    [ "${3:-}" = held ] || lock
    drop_lost
    ;;
  users) users "$3" ;;
  *) usage ;;
esac
