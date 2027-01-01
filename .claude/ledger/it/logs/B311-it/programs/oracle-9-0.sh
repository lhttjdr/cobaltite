#!/usr/bin/env bash
# oracle-9-0.sh, in the root of a worktree which nothing else uses: row 485 of B311: the programs of Micro Focus in tests/oracle as MF:VC-9.0, against a
# real Oracle Database, with run, compiled and Java: the same .out as for `--dialect mf`. The .args are turned for this run and put back behind it.
# The programs of the other dialects run along, as the test takes the folder as a whole.
set -euo pipefail
D=apps/cobaltite-cli/tests/oracle
git diff --quiet -- "$D" 2>/dev/null || { echo "oracle-9-0: $D is changed already"; exit 1; }
back() { for f in "${turned[@]}"; do sed -i 's/--dialect mf:vc-9\.0\b/--dialect mf/' "$f"; done; }
mapfile -t turned < <(grep -l -- '--dialect mf\b' "$D"/*.args)
echo "oracle-9-0: ${#turned[@]} programs as MF:VC-9.0"; [ "${#turned[@]}" -ge 21 ]
trap back EXIT; sed -i 's/--dialect mf\b/--dialect mf:vc-9.0/' "${turned[@]}"
COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh --no-fail-fast with_the_database
