#!/usr/bin/env bash
# go.sh [ids]: builds and runs the cases; the results come back as text
set -e
cargo build --locked -p cobaltite-cli -p cobaltite-native 2>&1 | tail -3
T=${CARGO_TARGET_DIR:-target}; LIB=$(ls $T/debug/libcobaltite_native.a $T/debug/deps/libcobaltite_native*.a 2>/dev/null | head -1)
python3 -B it307/ways.py $T/debug/cobaltite "$LIB" /tmp/it307-$$ "$@"
echo "#### json"; gzip -c /tmp/it307-$$/results.json | base64 -w0; echo
rm -rf /tmp/it307-$$
