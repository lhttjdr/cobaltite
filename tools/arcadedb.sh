#!/usr/bin/env bash
# Starts ArcadeDB in a container for the tests of `cobaltite analyze` (docs/ai/graph-export/README.md), and
# waits until it is ready.
#
#   bash tools/arcadedb.sh           the container cobaltite-arcadedb, which stays; prints the
#                                    variables which the tests need
#   . tools/arcadedb.sh              the same, and exports them (tools/arcadedb-test.sh does this)
#
# On Linux x64 with sudo, such as the build machines on EC2. It takes Docker from apt if it is
# missing, and the official image arcadedata/arcadedb (Apache License 2.0). Nothing of ArcadeDB
# goes into the repository.
#
# A container which runs is used again, so a second call returns at once; `sudo docker rm -f
# cobaltite-arcadedb` removes it. The folder COBALTITE_ARCADEDB_IMPORT of this machine is
# /import in the container: a test writes the graph there, and IMPORT DATABASE reads it as
# file:///import/<name>.
#
# Variables:
#   COBALTITE_ARCADEDB_IMAGE   the image; by default ArcadeDB 26.12.1, pinned by its digest
#   COBALTITE_ARCADEDB_PORT    the port of HTTP on this machine, 2480
#   COBALTITE_ARCADEDB_IMPORT  the folder which is /import, /tmp/cobaltite-arcadedb
#   COBALTITE_ARCADEDB_WAIT    how many seconds the server may take to start, 120
set -euo pipefail

image=${COBALTITE_ARCADEDB_IMAGE:-arcadedata/arcadedb:26.12.1@sha256:6d1f66511614d59c8d696963eefb6be176bc65d23986df2c66d99871c02f4892}
name=cobaltite-arcadedb
port=${COBALTITE_ARCADEDB_PORT:-2480}
import=${COBALTITE_ARCADEDB_IMPORT:-/tmp/cobaltite-arcadedb}
password=cobaltite-test
wait=${COBALTITE_ARCADEDB_WAIT:-120}

if ! command -v docker >/dev/null; then
  sudo apt-get update -qq && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq docker.io >/dev/null
fi
docker=(sudo docker)

mkdir -p "$import"
chmod 777 "$import"
running=$("${docker[@]}" inspect -f '{{.State.Running}} {{.Config.Image}}' "$name" 2>/dev/null || true)
if [ "$running" != "true $image" ]; then
  "${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true
  "${docker[@]}" run -d --name "$name" -p "$port:2480" -v "$import:/import" \
    -e JAVA_OPTS="-Darcadedb.server.rootPassword=$password -Darcadedb.server.restoreImportAllowLocalUrls=true" "$image" >/dev/null
fi
ready=
for _ in $(seq 1 "$wait"); do
  if [ "$(curl -s -o /dev/null -w '%{http_code}' "http://localhost:$port/api/v1/ready")" = 204 ]; then ready=1; break; fi
  if [ "$("${docker[@]}" inspect -f '{{.State.Running}}' "$name")" != true ]; then
    "${docker[@]}" logs "$name" 2>&1 | tail -20; echo "ArcadeDB did not start"; exit 1
  fi
  sleep 1
done
[ -n "$ready" ] || { echo "ArcadeDB was not ready after $wait seconds"; exit 1; }

export COBALTITE_ARCADEDB=http://root:$password@localhost:$port
export COBALTITE_ARCADEDB_IMPORT=$import
if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  echo "export COBALTITE_ARCADEDB=$COBALTITE_ARCADEDB"
  echo "export COBALTITE_ARCADEDB_IMPORT=$COBALTITE_ARCADEDB_IMPORT"
fi
