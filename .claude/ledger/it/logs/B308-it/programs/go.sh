#!/usr/bin/env bash
# go.sh [ids]: builds and runs the cases; without ids also 370 (two runs), 371 (coverage) and 372 (the editor). The results come back as text.
# WITH= for a tree without T1135 and T1125, WITH=T1135 for one without T1125; without WITH both are in it.
# Ends with 1 if the build fails (nothing runs then), for any difference, and for an id or a way which is not there.
# IT_BIN and IT_LSP: other programs in place of the built ones, for faults308.py alone.
set -euo pipefail
T=${CARGO_TARGET_DIR:-target}; LOG=$(mktemp)
if ! cargo build --locked -p cobaltite-cli -p cobaltite-native -p cobaltite-lsp > "$LOG" 2>&1; then
  grep -E "^error" -A8 "$LOG" | head -60 || true; tail -3 "$LOG"; rm -f "$LOG"; echo "GO: the build failed, nothing was run"; exit 1
fi
tail -1 "$LOG"; rm -f "$LOG"
BIN=${IT_BIN:-$T/debug/cobaltite}; LSP=${IT_LSP:-$T/debug/cobaltite-lsp}
LIB=$(ls $T/debug/libcobaltite_native.a $T/debug/deps/libcobaltite_native*.a 2>/dev/null | head -1 || true)
[ -x "$BIN" ] && [ -x "$LSP" ] && [ -n "$LIB" ] || { echo "GO: $BIN, $LSP or the native library is not there"; exit 1; }
OUT=$(mktemp -d /tmp/it308-XXXXXX); trap 'rm -rf "$OUT"' EXIT
bad=0 all=1 ids=() more=" "
[ $# = 0 ] || all=0
for i in "$@"; do case $i in 370|371|372) more="$more$i " ;; *) ids+=("$i") ;; esac; done
wants() { [ $all = 1 ] || [[ $more == *" $1 "* ]]; }
if [ $all = 1 ] || [ ${#ids[@]} -gt 0 ]; then python3 -B it308/ways.py "$BIN" "$LIB" "$OUT" ${ids[@]+"${ids[@]}"} || bad=1; fi
if wants 370; then python3 -B it308/runs308.py "$BIN" "$LIB" "$OUT" || bad=1; fi
if wants 371; then python3 -B it308/cov308.py "$BIN" "$OUT" || bad=1; fi
if wants 372; then python3 -B it308/lsp308.py "$LSP" "$OUT" || bad=1; fi
if [ $bad = 0 ]; then echo "GO: all equal"; else echo "GO: FAILED"; fi
exit $bad
