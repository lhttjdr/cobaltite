#!/usr/bin/env bash
# go.sh [ids]: builds and runs the integration cases of B310, in the root of the worktree which has this folder as it310/.
# WITH=T1150,T1331 or WITH=all for the expected tasks which are in the tree; without it only the certain ones are asked.
# Ends with 1 if the build fails (nothing runs then), for any difference, and for an id, a way or an example of the guide which is not there.
# IT_BIN: another program in place of the built one, for faults310.py alone.
set -euo pipefail
T=${CARGO_TARGET_DIR:-target}; LOG=$(mktemp)
if ! cargo build --locked -p cobaltite-cli -p cobaltite-native > "$LOG" 2>&1; then
  grep -E "^error" -A8 "$LOG" | head -60 || true; tail -3 "$LOG"; rm -f "$LOG"; echo "GO: the build failed, nothing was run"; exit 1
fi
tail -1 "$LOG"; rm -f "$LOG"
BIN=${IT_BIN:-$T/debug/cobaltite}
LIB=$(ls $T/debug/libcobaltite_native.a $T/debug/deps/libcobaltite_native*.a 2>/dev/null | head -1 || true)
[ -x "$BIN" ] && [ -n "$LIB" ] || { echo "GO: $BIN or the native library is not there"; exit 1; }
OUT=$(mktemp -d /tmp/it310-XXXXXX); trap 'rm -rf "$OUT"' EXIT
if python3 -B it310/ways.py "$BIN" "$LIB" "$OUT" "$@"; then echo "GO: all equal"; else echo "GO: FAILED"; exit 1; fi
