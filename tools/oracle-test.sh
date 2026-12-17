#!/usr/bin/env bash
# Runs the tests of Pro*COBOL with an Oracle Database, which are ignored without one: those of
# `apps/cobaltite-cli/tests/oracle.rs` and of `cobaltite-description` with the feature `oracle`.
#
#   bash tools/oracle-test.sh [more options of cargo test]
#
# From the root of the repository, on Linux x64 with sudo, such as the build machine on EC2. It
# starts Oracle Database Free in a container (gvenzl/oracle-free, under the Oracle Free Use Terms
# and Conditions) with the user COBALTITE, takes Oracle Instant Client Basic Lite (under its own
# license from Oracle) for ODPI-C, waits until the database is ready, runs the tests with
# COBALTITE_ORACLE, and removes the container. Nothing of Oracle goes into the repository.
set -euo pipefail

image=${COBALTITE_ORACLE_IMAGE:-gvenzl/oracle-free:23-slim}
name=cobaltite-oracle-$$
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

trap '"${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true' EXIT
"${docker[@]}" run -d --name "$name" -p "$port:1521" \
  -e ORACLE_RANDOM_PASSWORD=yes -e APP_USER=COBALTITE -e APP_USER_PASSWORD=COBALTITE "$image" >/dev/null
for _ in $(seq 1 120); do
  "${docker[@]}" logs "$name" 2>&1 | grep -q 'DATABASE IS READY TO USE' && break
  if [ "$("${docker[@]}" inspect -f '{{.State.Running}}' "$name")" != true ]; then
    "${docker[@]}" logs "$name" | tail -20; echo "the database did not start"; exit 1
  fi
  sleep 5
done
"${docker[@]}" logs "$name" 2>&1 | grep -q 'DATABASE IS READY TO USE' || { echo "the database was not ready after 10 minutes"; exit 1; }

export COBALTITE_ORACLE=//localhost:$port/FREEPDB1
export LD_LIBRARY_PATH=$client${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
cargo test -p cobaltite-description --features oracle --locked "$@"
cargo test -p cobaltite-cli --features oracle --test oracle --locked "$@" -- --include-ignored
