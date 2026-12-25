#!/usr/bin/env bash
# Starts Oracle Database Free in a container for the tests of Pro*COBOL and of the interpreter of
# PL/SQL, and waits until it is ready.
#
#   bash tools/oracle-db.sh          the container cobaltite-oracle, which stays; prints the two
#                                    variables which the tests need
#   . tools/oracle-db.sh             the same, and exports them (tools/oracle-test.sh does this)
#
# On Linux x64 with sudo, such as the build machines on EC2. It takes Docker and unzip from apt if
# they are missing, Oracle Instant Client Basic Lite (under its own license from Oracle) for
# ODPI-C, and the image gvenzl/oracle-free (under the Oracle Free Use Terms and Conditions) with
# the user COBALTITE. Nothing of Oracle goes into the repository.
#
# A container which runs is used again, so a second call returns at once; `sudo docker rm -f
# cobaltite-oracle` removes it. The tests of the database run at once since each program uses its own tables
# (apps/cobaltite-cli/tests/oracle.rs); two tests which run the same programs lock each other.
#
# Variables:
#   COBALTITE_ORACLE_SLOT   which set of containers: task, by default, or merge, see below
#   COBALTITE_ORACLE_IMAGE  the image; by default Oracle AI Database 26ai Free 23.26.4, which the
#                           cases of tests and docs/evidence/README.md were measured with
#   COBALTITE_ORACLE_KEEP   when sourced: the container cobaltite-oracle (of the slot), which stays,
#                           rather than one which is removed when the shell ends
#   COBALTITE_ORACLE_PORT   the port on this machine, 1521 (1531 in the slot merge)
#   COBALTITE_ORACLE_WAIT   how many minutes the database may take to start, 10 (30 with another
#                           character set, whose database is made at the first start)
#   COBALTITE_ORACLE_PROCESSES  the least PROCESSES of the instance, 400; set once, see below
#   COBALTITE_INSTANT_CLIENT  where Instant Client is, ~/oracle/instantclient
#   COBALTITE_ORACLE_CHARSET  the character set of the database: AL32UTF8, that of the image
#                           above, by default; another one, such as JA16SJIS, is a database of
#                           its own, see below
#
# Slots: two sets of containers, so that the Oracle tests of a merge and those of a task do not
# wait for each other. Each slot has its own containers (and so its own databases), ports and lock:
#
#   slot   containers                                            ports       lock
#   task   cobaltite-oracle, cobaltite-oracle-<set>              1521, 1522  /tmp/cobaltite-oracle-task.lock
#   merge  cobaltite-oracle-merge, cobaltite-oracle-merge-<set>  1531, 1532  /tmp/cobaltite-oracle-merge.lock
#
# tools/oracle-test.sh takes the lock of its slot; this script takes none. The images are shared.
#
# With another character set, such as COBALTITE_ORACLE_CHARSET=JA16SJIS, the image is built here,
# as that of gvenzl has its database made already, in AL32UTF8:
#
# - from oracle/docker-images, OracleDatabase/SingleInstance/dockerfiles/23.26.0/Containerfile.free
#   (under the Universal Permissive License 1.0), taken from GitHub at the commit $images_commit;
#   nothing of it goes into the repository;
# - with the RPM of Oracle AI Database 26ai Free 23.26.4 from download.oracle.com (under the Oracle
#   Free Use Terms and Conditions), the release whose mappings tests and docs/evidence/README.md have;
# - its createDB.sh makes the database with ORACLE_CHARACTERSET at the first start of the
#   container.
#
# The image cobaltite/oracle-free-<set>:23.26.4 stays on this machine and is built once: some 15 to
# 20 minutes, some 25 GB of disk while it is built and 10 GB after. The container
# cobaltite-oracle-<set> (cobaltite-oracle-merge-<set>) always stays, as its database takes some 10
# to 20 minutes to make; the port is 1522 (1532) unless COBALTITE_ORACLE_PORT tells another. The
# connect string is in COBALTITE_ORACLE_<set>, such as COBALTITE_ORACLE_JA16SJIS, not in
# COBALTITE_ORACLE, so that both databases can be up together; the tests which need one are
# skipped without it (apps/cobaltite-cli/tests/oracle_sjis.rs).
set -euo pipefail

slot=${COBALTITE_ORACLE_SLOT:-task}
case "$slot" in
  task) prefix=cobaltite-oracle offset=0 ;;
  merge) prefix=cobaltite-oracle-merge offset=10 ;;
  *) echo "COBALTITE_ORACLE_SLOT is task or merge, not $slot"; exit 1 ;;
esac

charset=${COBALTITE_ORACLE_CHARSET:-AL32UTF8}
charset=${charset^^}
case "$charset" in
  '' | *[!A-Z0-9]*) echo "COBALTITE_ORACLE_CHARSET is no name of a character set: $charset"; exit 1 ;;
esac
images_commit=e8be1c6e0738911d319d0b6573f8d637dbf86738
rpm=https://download.oracle.com/otn-pub/otn_software/db-free/oracle-ai-database-free-26ai-23.26.4-1.el8.x86_64.rpm
keep=${COBALTITE_ORACLE_KEEP:-}
# Not sourced: the container stays, as nothing would use one which is removed at once.
[ "${BASH_SOURCE[0]}" = "$0" ] && keep=1
if [ "$charset" = AL32UTF8 ]; then
  image=${COBALTITE_ORACLE_IMAGE:-gvenzl/oracle-free:23-slim@sha256:48a3d9db7fa7c2a2fdbdf5fff7502c93e807349a2d625718fe61668cc3daa844}
  [ -n "$keep" ] && name=$prefix || name=$prefix-$$
  port=${COBALTITE_ORACLE_PORT:-$((1521 + offset))}
  variable=COBALTITE_ORACLE
  wait=${COBALTITE_ORACLE_WAIT:-10}
else
  lower=$(printf '%s' "$charset" | tr 'A-Z' 'a-z')
  image=${COBALTITE_ORACLE_IMAGE:-cobaltite/oracle-free-$lower:23.26.4}
  keep=1
  name=$prefix-$lower
  port=${COBALTITE_ORACLE_PORT:-$((1522 + offset))}
  variable=COBALTITE_ORACLE_$charset
  wait=${COBALTITE_ORACLE_WAIT:-30}
fi
client=${COBALTITE_INSTANT_CLIENT:-$HOME/oracle/instantclient}

for tool in docker:docker.io unzip:unzip; do
  if ! command -v "${tool%%:*}" >/dev/null; then
    sudo apt-get update -qq && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${tool#*:}" >/dev/null
  fi
done
docker=(sudo docker)

# The image of another character set, built once. Containerfile.free has RUN --mount, which needs
# BuildKit, that is docker-buildx.
if [ "$charset" != AL32UTF8 ] && ! "${docker[@]}" image inspect "$image" >/dev/null 2>&1; then
  if ! "${docker[@]}" buildx version >/dev/null 2>&1; then
    sudo apt-get update -qq && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq docker-buildx >/dev/null
  fi
  context=$(mktemp -d)
  curl -fsSL "https://codeload.github.com/oracle/docker-images/tar.gz/$images_commit" |
    tar -xz -C "$context" --strip-components=5 "docker-images-$images_commit/OracleDatabase/SingleInstance/dockerfiles/23.26.0"
  echo "building $image from oracle/docker-images $images_commit: some 15 to 20 minutes"
  "${docker[@]}" buildx build --load --build-arg "INSTALL_FILE_1=$rpm" --build-arg DB_EDITION=free \
    -t "$image" -f "$context/Containerfile.free" "$context" >"$context.log" 2>&1 ||
    { tail -40 "$context.log"; echo "the image $image was not built"; exit 1; }
  rm -rf "$context" "$context.log"
  # The cache of the build, some 15 GB; the image is what is used again.
  "${docker[@]}" builder prune -af >/dev/null 2>&1 || true
fi

# Instant Client: the latest Basic Lite for Linux x64, with libaio, which Ubuntu 24.04 calls
# libaio.so.1t64.
if ! ls "$client"/libclntsh.so* >/dev/null 2>&1; then
  mkdir -p "$client.zip.d"
  curl -fsSL -o "$client.zip.d/basiclite.zip" https://download.oracle.com/otn_software/linux/instantclient/instantclient-basiclite-linuxx64.zip
  (cd "$client.zip.d" && unzip -q -o basiclite.zip)
  rm -rf "$client" && mv "$client.zip.d"/instantclient_* "$client" && rm -rf "$client.zip.d"
fi
if ! ldconfig -p | grep -q 'libaio\.so\.1 '; then
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq libaio1t64 >/dev/null 2>&1 || true
  aio=$(ls /usr/lib/x86_64-linux-gnu/libaio.so.1t64* 2>/dev/null | head -1)
  [ -n "$aio" ] && ln -sf "$aio" "$client/libaio.so.1"
fi

if [ -z "$keep" ]; then
  trap '"${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true' EXIT
fi
if [ "$("${docker[@]}" inspect -f '{{.State.Running}}' "$name" 2>/dev/null)" != true ]; then
  "${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true
  if [ "$charset" = AL32UTF8 ]; then
    "${docker[@]}" run -d --name "$name" -p "$port:1521" \
      -e ORACLE_RANDOM_PASSWORD=yes -e APP_USER=COBALTITE -e APP_USER_PASSWORD=COBALTITE "$image" >/dev/null
  else
    # SYS gets a password which nothing needs: this script logs on as SYSDBA in the container.
    "${docker[@]}" run -d --name "$name" -p "$port:1521" \
      -e ORACLE_CHARACTERSET="$charset" -e ORACLE_PWD="$(openssl rand -hex 12)" "$image" >/dev/null
  fi
fi
for _ in $(seq 1 $((wait * 12))); do
  # Not grep -q, which stops reading: with pipefail, docker logs then fails of SIGPIPE once the log is long.
  "${docker[@]}" logs "$name" 2>&1 | grep 'DATABASE IS READY TO USE' >/dev/null && break
  if [ "$("${docker[@]}" inspect -f '{{.State.Running}}' "$name")" != true ]; then
    "${docker[@]}" logs "$name" | tail -20; echo "the database did not start"; exit 1
  fi
  sleep 5
done
"${docker[@]}" logs "$name" 2>&1 | grep 'DATABASE IS READY TO USE' >/dev/null || { echo "the database was not ready after $wait minutes"; exit 1; }

# The image of oracle/docker-images has no APP_USER: the user COBALTITE with the password COBALTITE,
# as gvenzl/oracle-free makes it. ORA-01920 when it is there already. And the character set which
# the database has, as createDB.sh makes it only at the first start of the container.
if [ "$charset" != AL32UTF8 ]; then
  printf '%s\n' 'ALTER SESSION SET CONTAINER = FREEPDB1;' \
    'CREATE USER COBALTITE IDENTIFIED BY COBALTITE QUOTA UNLIMITED ON USERS;' \
    'GRANT CONNECT, RESOURCE, CREATE VIEW, CREATE MATERIALIZED VIEW, CREATE SYNONYM TO COBALTITE;' 'EXIT' |
    "${docker[@]}" exec -i "$name" sqlplus -s / as sysdba | grep -E 'ORA-' | grep -v 'ORA-01920' && { echo "the user COBALTITE was not made"; exit 1; } || true
  made=$(printf '%s\n' 'SET HEADING OFF FEEDBACK OFF PAGESIZE 0' \
    "SELECT VALUE FROM NLS_DATABASE_PARAMETERS WHERE PARAMETER = 'NLS_CHARACTERSET';" 'EXIT' |
    "${docker[@]}" exec -i "$name" sqlplus -s / as sysdba | tr -d ' \r\n')
  [ "$made" = "$charset" ] || { echo "the database of $name has the character set $made, not $charset: sudo docker rm -f $name"; exit 1; }
fi

# PROCESSES of the instance, at least COBALTITE_ORACLE_PROCESSES (400): the images have 200, of which
# some 90 are background processes of the idle instance, and each session of a test is a dedicated
# server process. When they are all taken the listener blocks the handler and refuses CONNECT with
# TNS-12516 ("DEDICATED handler blocked by listener: load = 199" in its listener.log); the program then
# goes on without a connection and its next statement gives ORA-01012. That happened in the merge test
# (T0582), where the machine is loaded and the processes of the tests live longer. PROCESSES is not
# modifiable while the instance runs (Database Reference 23, PROCESSES, GUID-B757AF80): it goes into the
# spfile and the instance starts again, once for each container, which keeps it. The start stops what
# else uses that database, so it belongs under the lock of the slot, as tools/oracle-test.sh and the
# merge test hold it while they call this script; this script takes no lock.
processes=${COBALTITE_ORACLE_PROCESSES:-400}
parameter() {
  printf '%s\n' 'SET HEADING OFF FEEDBACK OFF PAGESIZE 0' "SELECT VALUE FROM V\$PARAMETER WHERE NAME = '$1';" 'EXIT' |
    "${docker[@]}" exec -i "$name" sqlplus -s / as sysdba | tr -d ' \r\n'
}
had=$(parameter processes)
case "$had" in '' | *[!0-9]*) echo "PROCESSES of $name could not be read: $had"; exit 1 ;; esac
if [ "$had" -lt "$processes" ]; then
  echo "PROCESSES of $name is $had: set to $processes, and the instance starts again" >&2
  restarted=$(printf '%s\n' "ALTER SYSTEM SET PROCESSES = $processes SCOPE = SPFILE;" 'SHUTDOWN IMMEDIATE' 'STARTUP' \
    'ALTER PLUGGABLE DATABASE ALL OPEN;' 'EXIT' | "${docker[@]}" exec -i "$name" sqlplus -s / as sysdba)
  printf '%s\n' "$restarted" | grep -E '^(ORA|SP2)-' | grep -v '^ORA-65019' >/dev/null && { printf '%s\n' "$restarted"; echo "PROCESSES of $name was not set; if the instance does not start again, sudo docker rm -f $name makes a new one at the next call"; exit 1; }
  [ "$(parameter processes)" = "$processes" ] || { echo "PROCESSES of $name is $(parameter processes) after the start, not $processes; sudo docker rm -f $name makes a new one at the next call"; exit 1; }
  # The service registers with the listener again some seconds after the start: until then CONNECT
  # is refused (ORA-12514).
  for _ in $(seq 1 60); do
    echo EXIT | "${docker[@]}" exec -i "$name" sqlplus -s -L COBALTITE/COBALTITE@//localhost:1521/FREEPDB1 >/dev/null 2>&1 && break
    sleep 2
  done
  echo EXIT | "${docker[@]}" exec -i "$name" sqlplus -s -L COBALTITE/COBALTITE@//localhost:1521/FREEPDB1 >/dev/null 2>&1 ||
    { echo "FREEPDB1 of $name does not take CONNECT after the start"; exit 1; }
fi

# The user SCOTT with the password TIGER, as which the sample programs of the Pro*COBOL guides log
# on; the test of the samples makes its tables and packages from the guide. ORA-01920 when it is
# there already.
printf '%s\n' 'ALTER SESSION SET CONTAINER = FREEPDB1;' \
  'CREATE USER SCOTT IDENTIFIED BY TIGER QUOTA UNLIMITED ON USERS;' \
  'GRANT CONNECT, RESOURCE TO SCOTT;' 'EXIT' |
  "${docker[@]}" exec -i "$name" sqlplus -s / as sysdba | grep -E 'ORA-' | grep -v 'ORA-01920' && { echo "the user SCOTT was not made"; exit 1; } || true

# The DIRECTORY of the BFILE tests (tests/oracle/lobload): /tmp/cobaltite-lob in the container,
# with image.gif holding "HELLO", and the right of the user COBALTITE to make directory objects.
# The statements are made again each time, and give no error when what they make is there.
"${docker[@]}" exec "$name" sh -c 'mkdir -p /tmp/cobaltite-lob && printf HELLO > /tmp/cobaltite-lob/image.gif && chmod 755 /tmp/cobaltite-lob && chmod 644 /tmp/cobaltite-lob/image.gif' || { echo "the file of the BFILE tests was not made"; exit 1; }
printf '%s\n' 'ALTER SESSION SET CONTAINER = FREEPDB1;' \
  'GRANT CREATE ANY DIRECTORY TO COBALTITE;' \
  "CREATE OR REPLACE DIRECTORY CBL_LOB_DIR AS '/tmp/cobaltite-lob';" 'EXIT' |
  "${docker[@]}" exec -i "$name" sqlplus -s / as sysdba | grep -E 'ORA-' && { echo "the directory CBL_LOB_DIR was not made"; exit 1; } || true

export "$variable=//localhost:$port/FREEPDB1"
export LD_LIBRARY_PATH=$client${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  echo "export $variable=//localhost:$port/FREEPDB1"
  echo "export LD_LIBRARY_PATH=$client\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}"
fi
