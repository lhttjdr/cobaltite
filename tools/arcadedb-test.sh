#!/usr/bin/env bash
# Runs the tests of `cobaltite analyze` with ArcadeDB, which are ignored without it: those of
# `apps/cobaltite-cli/tests/graph.rs` named `arcadedb_*`.
#
#   bash tools/arcadedb-test.sh [more options of cargo test]
#
# From the root of the repository, on Linux x64 with sudo, such as the build machines on EC2. The
# server is that of tools/arcadedb.sh, which stays and is used again.
set -euo pipefail

. "$(dirname "${BASH_SOURCE[0]}")/arcadedb.sh"
cargo test -p cobaltite-cli --test graph --locked "$@" -- --include-ignored
