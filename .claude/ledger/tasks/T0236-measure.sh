#!/bin/bash
# T0236, on EC2 through ec2.sh (CARGO_TARGET_DIR set): lsp_phases before (main's uses.rs, built in
# target-before) and after (the worktree) on every program of the lsp_latency corpora, opened and
# edited (a DISPLAY after the first paragraph header from the middle on). Prints the differences of
# the output without the times (counts, owners and model hashes), "same n/14", and model_ms of the
# open and the edited version, ROUNDS times each.
set -u
W=$HOME/standard-85/w/t0236-uses-analyze
A=$CARGO_TARGET_DIR/release/examples/lsp_phases
B=$W/target-before/release/examples/lsp_phases
ROUNDS=${ROUNDS:-3}
mkdir -p $W/edited
strip() { grep '"kind":"version"' "$1" | sed -E 's/"[a-z_]+_ms":[0-9.]+,//g'; }
times() { grep -o '"model_ms":[0-9.]*' "$1" | cut -d: -f2 | paste -sd/; }
n=0; same=0
for s in 3k 10k 30k; do
  for f in $W/lat/$s/*.pco; do
    e=$W/edited/$s-$(basename $f)
    m=$(( $(wc -l < "$f") / 2 ))
    awk -v m=$m '{print} NR>=m && !done && /^       [A-Z0-9][A-Z0-9-]*\.[ \t\r]*$/ {print "           DISPLAY \"T0236\"."; done=1}' "$f" > "$e"
    cmp -s "$f" "$e" && echo "note: no paragraph header found in $s/$(basename $f); edited = opened"
    for r in $(seq $ROUNDS); do
      "$B" "$f" "$f" "$e" > $W/before.json
      "$A" "$f" "$f" "$e" > $W/after.json
      echo "$s $(basename $f) round $r model_ms before $(times $W/before.json) after $(times $W/after.json)"
    done
    n=$((n+1))
    if [ "$(strip $W/before.json)" = "$(strip $W/after.json)" ]; then
      same=$((same+1))
    else
      echo "DIFF $s $(basename $f)"; diff <(strip $W/before.json) <(strip $W/after.json) | head -6
    fi
  done
done
echo "same $same/$n"
