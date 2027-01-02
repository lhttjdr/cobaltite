#!/usr/bin/env bash
# beside314.sh <machine>: what pool-merge.sh does not run, on the tip of merge-20270102-b314: the cases of 314,
# ODBC, ArcadeDB, the merged tools/pm workspace tests and build, the frozen-DB copy (cases 520, 532) and precheck.
# In a worktree of its own, so that the branch stays clean. Ends with 1 on a red step.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: beside314.sh <machine>"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B314-it/programs; W=$R-b314-it; LOG=$HOME/.cobaltite/logs/b314-beside.log
if [ ! -d "$W" ]; then git -C "$R" worktree add -q --detach "$W" 702ca0e3a6; fi
rm -rf "$W/it314"; mkdir -p "$W/it314"; cp -r "$P/." "$W/it314/"
if [ -f "$HOME/.cobaltite/pm/backup/pm-2027-01-02-1202.db" ]; then gzip -1 -c "$HOME/.cobaltite/pm/backup/pm-2027-01-02-1202.db" > "$W/it314/frozen.db.gz"; else sqlite3 "$HOME/.cobaltite/pm/pm.db" ".backup /tmp/b314-live.db" && gzip -1 -c /tmp/b314-live.db > "$W/it314/frozen.db.gz"; fi
cp "$P/baseline-burn.json" "$W/it314/baseline-burn.json"
cmd=$(cat <<'C'
step() { echo "== begins $1"; bash -c "$2"; echo "== step $1 exit $?"; }
cd ~/src
step cases-314 'bash it314/go.sh'
step tools-pm 'cd tools/pm && cargo test --locked --workspace -j 2 --no-fail-fast'
step pm-build 'cd tools/pm && cargo build --locked -p pm-server -p pm-cli'
step frozen-db 'python3 -B it314/frozen314.py'
step odbc 'bash tools/odbc-test.sh --no-fail-fast'
step arcadedb 'bash tools/arcadedb-test.sh --no-fail-fast'
step precheck 'tools/dev/precheck.sh --no-tests main'
C
)
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') exit=$code log=$LOG"
grep -E '^== step|^GO:|^CASES:|FAILED|panicked|^error|Skipped|has overflowed|signal:' "$LOG" | cut -c1-240 || true
exit $code
