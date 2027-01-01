#!/usr/bin/env bash
# go.sh [ids]: builds and runs the integration cases of B311, in the root of the worktree which has this folder as it311/.
# WITH=T1150,T1331 or WITH=all for the tasks which are in the tree; with T1402 also case 460, every case of Micro Focus as release 9.0.
# Ends with 1 if the build fails (nothing runs then), for any difference, and for an id, a way or an example of the guide which is not there.
# IT_BIN: another program in place of the built one, for faults311.py alone.
set -euo pipefail
T=${CARGO_TARGET_DIR:-target}; LOG=$(mktemp)
if ! cargo build --locked -p cobaltite-cli -p cobaltite-native > "$LOG" 2>&1; then
  grep -E "^error" -A8 "$LOG" | head -60 || true; tail -3 "$LOG"; rm -f "$LOG"; echo "GO: the build failed, nothing was run"; exit 1
fi
tail -1 "$LOG"; rm -f "$LOG"
BIN=${IT_BIN:-$T/debug/cobaltite}
LIB=$(ls $T/debug/libcobaltite_native.a $T/debug/deps/libcobaltite_native*.a 2>/dev/null | head -1 || true)
[ -x "$BIN" ] && [ -n "$LIB" ] || { echo "GO: $BIN or the native library is not there"; exit 1; }
OUT=$(mktemp -d /tmp/it311-XXXXXX); trap 'rm -rf "$OUT"' EXIT
bad=0; ids=(); release=no; [ $# = 0 ] && [[ ,${WITH:-}, == *,T1402,* || ${WITH:-} == all ]] && release=yes
for i in "$@"; do [ "$i" = 460 ] && release=yes || ids+=("$i"); done
if [ $# = 0 ] || [ ${#ids[@]} -gt 0 ]; then python3 -B it311/ways.py "$BIN" "$LIB" "$OUT" ${ids[@]+"${ids[@]}"} || bad=1; fi
if [ $release = yes ]; then echo "== 460: as MF:VC-9.0"; IT_RELEASE=MF:VC-9.0 python3 -B it311/ways.py "$BIN" "$LIB" "$OUT" || bad=1
  [ -e it308/ways.py ] || { echo "GO: it308/ is not there: the cases of 308 at 9.0 were not asked"; bad=1; }
  echo "== 460: the cases of 308 as MF:VC-9.0"; IT_RELEASE=MF:VC-9.0 WITH=T1135,T1125 python3 -B it308/ways.py "$BIN" "$LIB" "$OUT" || bad=1; fi
if [ $bad = 0 ]; then echo "GO: all equal"; else echo "GO: FAILED"; exit 1; fi
