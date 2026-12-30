#!/bin/bash
# r.sh rules.toml prog... : run only
c=${TRY_COBALTITE:-/home/demo/Workspaces/koopa-rs/target/debug/cobaltite}; R=$1; shift
for f in "$@"; do echo "##### $f"; timeout 60 $c run --rules $R $f.cbl </dev/null 2>&1 | grep -v ': note:' | cut -c1-520 | head -${N:-24}; echo "-- ${PIPESTATUS[0]}"; done
