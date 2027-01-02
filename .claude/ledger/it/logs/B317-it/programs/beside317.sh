#!/usr/bin/env bash
# beside317.sh <machine> [tip]: what pool-merge.sh does not run, on the tip of the merged batch (default
# merge-20270102-b317): tools/dev python suites, pool_run_test, tools/pm workspace in B315's environment
# (TZ=Asia/Tokyo and the coordinator session id, incl. the pre-existing main tests; jobs binaries 21/14/3,
# progress 39, cli commands 15, server http 35, pm-core lib 68 -> 42 binaries / 679 passed with T1472),
# tools/pm check/build, precheck.sh main, results_of_run, ODBC and ArcadeDB, a CLI build and the integration
# programs of cases 590-593 in every way those cases name (run_programs.sh), then cases 585-616. Web suites
# (T1472): npm ci, vitest 19 files/220, web build, Playwright e2e/progress.spec.ts 2 pass on the development
# machine, in this worktree, as B315/B316 ran them (node and Chrome are there). Each step's log is
# it317-<step>.log and its exit code it317-<step>.rc in B317_LOGS (default .claude/ledger/selfcheck/B317-logs).
# Docs (B317-4), the full summary (it317-full-summary.txt), the results list after-list run
# (it317-results-after-list.log) and the frozen DB (B317-3/B317-4) are written by them into B317_LOGS.
set -euo pipefail
if [ $# -lt 1 ] || [ $# -gt 2 ]; then echo "usage: beside317.sh <machine> [tip]"; exit 2; fi
R=/home/demo/Workspaces/koopa-rs; P=$R/.claude/ledger/it/logs/B317-it/programs; W=$R-b317-it
LOGDIR=${B317_LOGS:-$R/.claude/ledger/selfcheck/B317-logs}
LOG=$HOME/.cobaltite/logs/b317-beside.log
TIP=${2:-merge-20270102-b317}
if [ ! -d "$W" ]; then git -C "$R" worktree add -q --detach "$W" "$TIP"; else git -C "$W" checkout -q --detach "$TIP"; fi
rm -rf "$W/it317"; mkdir -p "$W/it317"; cp -r "$P/." "$W/it317/"
cmd=$(cat <<'C'
step() { n=$1; shift; echo "== begins $n"; bash -c "$1"; rc=$?; echo "== step $n exit $rc"; }
SESS=215b6b09-ba77-41d6-92c1-1048233cb3b0
cd ~/src
step precheck_test 'python3 -B tools/dev/precheck_test.py'
step tests_for_test 'python3 -B tools/dev/tests_for_test.py'
step ways_test 'python3 -B tools/dev/ways_test.py'
step join_check_test 'python3 -B tools/dev/join_check_test.py'
step branch_check_test 'python3 -B tools/dev/branch_check_test.py'
step speed_test 'python3 -B tools/dev/speed_test.py'
step pool_run_test 'python3 -B tools/dev/pool_run_test.py'
step pm-rust "cd tools/pm && TZ=Asia/Tokyo CLAUDE_CODE_SESSION_ID=$SESS cargo test --locked --workspace -j 8 --no-fail-fast -- --test-threads=1"
step pm-check 'cd tools/pm && cargo check --locked --workspace --tests'
step pm-build 'cd tools/pm && cargo build --locked -p pm-server -p pm-cli'
step precheck 'tools/dev/precheck.sh main'
step results-run 'cd ~/src && env -u COBALTITE_THREE_WAYS COBALTITE_RUN_RESULTS=1 cargo test --locked -p cobaltite-cli --test three_ways results_of_run -- --exact --nocapture'
step odbc 'bash tools/odbc-test.sh --no-fail-fast'
step arcadedb 'bash tools/arcadedb-test.sh --no-fail-fast'
step build-cli 'cd ~/src && cargo build --locked -p cobaltite-cli'
step programs 'cd ~/src && bash it317/run_programs.sh'
C
)
code=0
env -u TMPDIR POOL_THIS=1 "$R/tools/dev/pool-run.sh" "$1" "$W" "$cmd" > "$LOG" 2>&1 || code=$?
mkdir -p "$LOGDIR"
# T1472 web suites on the development machine (node and Chrome are here; B315/B316 practice), logs in B317_LOGS.
run_web() {
  n=$1; shift
  rc=0
  ( cd "$W/tools/pm/web" && "$@" ) > "$LOGDIR/it317-$n.log" 2>&1 || rc=$?
  echo "$rc" > "$LOGDIR/it317-$n.rc"
}
run_web web-install npm ci --no-audit --no-fund
run_web vitest ./node_modules/.bin/vitest run
run_web web-build npm run build
run_web playwright ./node_modules/.bin/playwright test e2e/progress.spec.ts
python3 -I - "$LOG" "$LOGDIR" <<'PY'
import os, re, sys
log, outdir = sys.argv[1], sys.argv[2]
lines = open(log, encoding='utf8', errors='replace').read().splitlines()
cur, buf, rc = None, [], None


def flush():
    if cur is None:
        return
    open(os.path.join(outdir, f'it317-{cur}.log'), 'w', encoding='utf8').write('\n'.join(buf) + '\n')
    open(os.path.join(outdir, f'it317-{cur}.rc'), 'w', encoding='utf8').write(f'{rc if rc is not None else -1}\n')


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
( cd "$W" && B317_LOGS="$LOGDIR" B317_BASE=main python3 -B it317/cases317.py )
cases=$?
set -e
echo "tip=$(git -C "$W" rev-parse --short=10 HEAD) tree=$(git -C "$W" rev-parse 'HEAD^{tree}') remote_exit=$code cases_exit=$cases log=$LOG logs=$LOGDIR"
grep -E '^== step|^CASE |^CASES:|^FAILED:' "$LOG" 2>/dev/null | tail -40 || true
exit $(( code || cases ))
