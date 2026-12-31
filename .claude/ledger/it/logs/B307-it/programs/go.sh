#!/usr/bin/env bash
# go.sh [ids]: builds and runs the cases; without ids also 332 (coverage) and 333 (the editor). The results come back as text.
set -e
cargo build --locked -p cobaltite-cli -p cobaltite-native -p cobaltite-lsp 2>&1 | tail -3
T=${CARGO_TARGET_DIR:-target}; LIB=$(ls $T/debug/libcobaltite_native.a $T/debug/deps/libcobaltite_native*.a 2>/dev/null | head -1)
OUT=/tmp/it307-$$
python3 -B it307/ways.py $T/debug/cobaltite "$LIB" $OUT "$@"
if [ $# = 0 ] || [[ " $* " == *" 332 "* ]]; then python3 -B it307/cov307.py $T/debug/cobaltite $OUT; fi
if [ $# = 0 ] || [[ " $* " == *" 333 "* ]]; then python3 -B it307/lsp307.py $T/debug/cobaltite-lsp $OUT; fi
echo "#### json"; gzip -c $OUT/results.json | base64 -w0; echo
rm -rf $OUT
