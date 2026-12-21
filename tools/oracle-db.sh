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
#   COBALTITE_ORACLE_IMAGE  the image; by default Oracle AI Database 26ai Free 23.26.4, which the
#                           cases of tests and docs/evidence.md were measured with
#   COBALTITE_ORACLE_KEEP   when sourced: the container cobaltite-oracle, which stays, rather than
#                           one which is removed when the shell ends
#   COBALTITE_ORACLE_PORT   the port on this machine, 1521
#   COBALTITE_ORACLE_WAIT   how many minutes the database may take to start, 10
#   COBALTITE_INSTANT_CLIENT  where Instant Client is, ~/oracle/instantclient
set -euo pipefail

image=${COBALTITE_ORACLE_IMAGE:-gvenzl/oracle-free:23-slim@sha256:48a3d9db7fa7c2a2fdbdf5fff7502c93e807349a2d625718fe61668cc3daa844}
keep=${COBALTITE_ORACLE_KEEP:-}
# Not sourced: the container stays, as nothing would use one which is removed at once.
[ "${BASH_SOURCE[0]}" = "$0" ] && keep=1
[ -n "$keep" ] && name=cobaltite-oracle || name=cobaltite-oracle-$$
port=${COBALTITE_ORACLE_PORT:-1521}
client=${COBALTITE_INSTANT_CLIENT:-$HOME/oracle/instantclient}

for tool in docker:docker.io unzip:unzip; do
  if ! command -v "${tool%%:*}" >/dev/null; then
    sudo apt-get update -qq && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${tool#*:}" >/dev/null
  fi
done
docker=(sudo docker)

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

wait=${COBALTITE_ORACLE_WAIT:-10}
if [ -z "$keep" ]; then
  trap '"${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true' EXIT
fi
if [ "$("${docker[@]}" inspect -f '{{.State.Running}}' "$name" 2>/dev/null)" != true ]; then
  "${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true
  "${docker[@]}" run -d --name "$name" -p "$port:1521" \
    -e ORACLE_RANDOM_PASSWORD=yes -e APP_USER=COBALTITE -e APP_USER_PASSWORD=COBALTITE "$image" >/dev/null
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

export COBALTITE_ORACLE=//localhost:$port/FREEPDB1
export LD_LIBRARY_PATH=$client${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  echo "export COBALTITE_ORACLE=$COBALTITE_ORACLE"
  echo "export LD_LIBRARY_PATH=$client\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}"
fi
