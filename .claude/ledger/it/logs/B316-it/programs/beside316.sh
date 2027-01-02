#!/usr/bin/env bash
# beside316.sh <machine> [tip]: what pool-merge.sh does not run, on the tip of the merged batch (default merge-20270102-b316):
# tools/dev suites, hooks/install, tools/pm workspace in four zones (TZ=UTC, Asia/Tokyo, unset, America/Los_Angeles),
# session regen in UTC and Tokyo, tools/pm check/build, precheck.sh --no-tests main, results_of_run, ODBC and ArcadeDB,
# then cases 570-584 (each step's log is it316-<step>.log and its exit code it316-<step>.rc in B316_LOGS, default
# .claude/ledger/selfcheck/B316-logs). Web and docs logs (it316-{web-build,vitest,playwright,hooks,docs-tests}.log/.rc)
# and the full-test summary (it316-full-summary.txt) are written by B316-3 on the devbox into B316_LOGS.
set -euo pipefail
if [ $# -lt 1 ] || [ $# -gt 2 ]; then echo "usage: beside316.sh <machine> [tip]"; exit 2; fi
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B316-it/programs; W=$R-b316-it
LOGDIR=${B316_LOGS:-$R/.claude/ledger/selfcheck/B316-logs}
LOG=$HOME/.cobaltite/logs/b316-beside.log
TIP=${2:-merge-20270102-b316}
if [ ! -d "$W" ]; then git -C "$R" worktree add -q --detach "$W" "$TIP"; else git -C "$W" checkout -q --detach "$TIP"; fi
rm -rf "$W/it316"; mkdir -p "$W/it316"; cp -r "$P/." "$W/it316/"
cmd=$(cat <<'C'
step() { n=$1; shift; echo "== begins $n"; bash -c "$1"; rc=$?; echo "== step $n exit $rc"; }
cd ~/src
step precheck_test 'python3 -B tools/dev/precheck_test.py'
step tests_for_test 'python3 -B tools/dev/tests_for_test.py'
step ways_test 'python3 -B tools/dev/ways_test.py'
step join_check_test 'python3 -B tools/dev/join_check_test.py'
step branch_check_test 'python3 -B tools/dev/branch_check_test.py'
step speed_test 'python3 -B tools/dev/speed_test.py'
step install_test 'python3 tools/pm/install_test.py'
step copy_to_s3_test 'python3 tools/pm/copy_to_s3_test.py'
step pm-rust-utc 'cd tools/pm && TZ=UTC cargo test --locked --workspace -j 8 --no-fail-fast -- --test-threads=1'
step pm-rust-tokyo 'cd tools/pm && TZ=Asia/Tokyo cargo test --locked --workspace -j 8 --no-fail-fast -- --test-threads=1'
step pm-rust-unset 'cd tools/pm && env -u TZ cargo test --locked --workspace -j 8 --no-fail-fast -- --test-threads=1'
step pm-rust-la 'cd tools/pm && TZ=America/Los_Angeles cargo test --locked --workspace -j 8 --no-fail-fast -- --test-threads=1'
step regen-utc 'git -C ~/src checkout -q -- tools/pm/cli/tests/commands.txt; cd ~/src/tools/pm && TZ=UTC PM_WRITE_SESSION=1 cargo test --locked -p pm-cli --test commands a_session_of_each_command -- --exact --nocapture --test-threads=1; rc=$?; st=$(git -C ~/src status --porcelain tools/pm/cli/tests/commands.txt); sha=$(sha256sum ~/src/tools/pm/cli/tests/commands.txt | cut -d" " -f1); if [ -z "$st" ]; then echo "REGEN_ZONE=UTC REGEN_SAME=yes SHA=$sha"; else echo "REGEN_ZONE=UTC REGEN_SAME=no SHA=$sha"; fi; exit $rc'
step regen-tokyo 'git -C ~/src checkout -q -- tools/pm/cli/tests/commands.txt; cd ~/src/tools/pm && TZ=Asia/Tokyo PM_WRITE_SESSION=1 cargo test --locked -p pm-cli --test commands a_session_of_each_command -- --exact --nocapture --test-threads=1; rc=$?; st=$(git -C ~/src status --porcelain tools/pm/cli/tests/commands.txt); sha=$(sha256sum ~/src/tools/pm/cli/tests/commands.txt | cut -d" " -f1); if [ -z "$st" ]; then echo "REGEN_ZONE=Asia/Tokyo REGEN_SAME=yes SHA=$sha"; else echo "REGEN_ZONE=Asia/Tokyo REGEN_SAME=no SHA=$sha"; fi; exit $rc'
step pm-check 'cd tools/pm && cargo check --locked --workspace --tests'
step pm-build 'cd tools/pm && cargo build --locked -p pm-server -p pm-cli'
step precheck 'tools/dev/precheck.sh --no-tests main'
step results-run 'cd ~/src && env -u COBALTITE_THREE_WAYS COBALTITE_RUN_RESULTS=1 cargo test --locked -p cobaltite-cli --test three_ways results_of_run -- --exact --nocapture'
step odbc 'bash tools/odbc-test.sh --no-fail-fast'
step arcadedb 'bash tools/arcadedb-test.sh --no-fail-fast'
C
)
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
mkdir -p "$LOGDIR"
python3 -I - "$LOG" "$LOGDIR" <<'PY'
import os, re, sys
log, outdir = sys.argv[1], sys.argv[2]
lines = open(log, encoding='utf8', errors='replace').read().splitlines()
cur, buf, rc = None, [], None


def flush():
    if cur is None:
        return
    open(os.path.join(outdir, f'it316-{cur}.log'), 'w', encoding='utf8').write('\n'.join(buf) + '\n')
    open(os.path.join(outdir, f'it316-{cur}.rc'), 'w', encoding='utf8').write(f'{rc if rc is not None else -1}\n')


for l in lines:
    m = re.match(r'^== begins (.+)$', l)
    if m:
        flush()
        cur, buf, rc = m.group(1), [], None
        continue
    m = re.match(r'^== step (.+) exit (\d+)$', l)
    if m and cur == m.group(1):
        rc = int(m.group(2))
        continue
    if cur is not None:
        buf.append(l)
flush()
PY
set +e
( cd "$W" && B316_LOGS="$LOGDIR" B316_BASE=main python3 -B it316/cases316.py )
cases=$?
set -e
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') remote_exit=$code cases_exit=$cases log=$LOG logs=$LOGDIR"
grep -E '^== step|^CASE |^CASES:|^FAILED:' "$LOG" 2>/dev/null | tail -40 || true
exit $(( code || cases ))
