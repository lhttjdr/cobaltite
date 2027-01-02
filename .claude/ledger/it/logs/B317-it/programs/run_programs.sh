#!/usr/bin/env bash
# run_programs.sh: runs the four B317 integration programs of cases 590-593 with the built CLI in `run`
# (free format, MF), printing each program's stdout and stderr and its exit status. Run inside the worktree root
# after `cargo build --locked -p cobaltite-cli`; B317-3 runs it on the full-test tree beside317.sh builds.
set -u
bin=${COBALTITE_BIN:-target/debug/cobaltite}
d=$(cd "$(dirname "$0")" && pwd)
for f in one_statement rocket call_pair; do
  echo "== $f"
  "$bin" run --format free --dialect MF "$d/$f.cbl" 2>&1
  echo "rc=$?"
done
echo "== screenmix default"
"$bin" run --format free --dialect MF --input "$d/keys.toml" "$d/screenmix.cbl" 2>&1
echo "rc=$?"
echo "== screenmix unguaranteed"
"$bin" run --format free --dialect MF --input "$d/keys.toml" --unspecified USC055=unguaranteed "$d/screenmix.cbl" 2>&1
echo "rc=$?"
