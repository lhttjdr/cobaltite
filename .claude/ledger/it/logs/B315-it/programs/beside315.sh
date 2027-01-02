#!/usr/bin/env bash
# beside315.sh <machine>: what pool-merge.sh does not run, on the tip of merge-20270102-b315 (1cd37d4eef):
# cases of 315, ODBC, ArcadeDB, tools/pm workspace tests, the frozen-DB copy and precheck.
# B315-3 ran ODBC, ArcadeDB and frozen db on the pool and tools/pm/web/tools on devbox; precheck needs --batch at the results list commit.
# In a worktree of its own, so that the branch stays clean. Ends with 1 on a red step.
set -euo pipefail
[ $# = 1 ] && [ "$1" != any ] || { echo "usage: beside315.sh <machine>"; exit 2; }
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B315-it/programs; W=$R-b315-it; LOG=$HOME/.cobaltite/logs/b315-beside.log
if [ ! -d "$W" ]; then git -C "$R" worktree add -q --detach "$W" 1cd37d4eef; fi
rm -rf "$W/it315"; mkdir -p "$W/it315"; cp -r "$P/." "$W/it315/"
sqlite3 "$HOME/.cobaltite/pm/pm.db" ".backup /tmp/b315-live.db" && gzip -1 -c /tmp/b315-live.db > "$W/it315/frozen.db.gz"
cmd=$(cat <<'C'
step() { echo "== begins $1"; bash -c "$2"; echo "== step $1 exit $?"; }
cd ~/src
step cases-315 'bash it315/go.sh'
step tools-pm 'cd tools/pm && TZ=Asia/Tokyo cargo test --locked --workspace -j 2 --no-fail-fast'
step pm-build 'cd tools/pm && cargo build --locked -p pm-server -p pm-cli'
step frozen-db 'python3 -B it315/frozen315.py'
step odbc 'bash tools/odbc-test.sh --no-fail-fast'
step arcadedb 'bash tools/arcadedb-test.sh --no-fail-fast'
step precheck 'tools/dev/precheck.sh --no-tests --batch main'
C
)
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') exit=$code log=$LOG"
grep -E '^== step|^GO:|^CASES:|FAILED|panicked|^error|Skipped|has overflowed|signal:' "$LOG" | cut -c1-240 || true
exit $code
