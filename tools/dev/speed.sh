#!/usr/bin/env bash
# speed.sh <worktree> [<base>]
#
# Did this task make check, analyze, run, compiled programs or Java slower? Counts the instructions of the last commit of the worktree and of the
# base on a machine of the pool (tools/dev/speed.py has the rows), and writes speed.log into the folder of the task in the ledger, beside its
# other logs. The remote run is cut at 600 s. About 5 minutes behind the wait for a place; what else runs there changes nothing.
#
# <base>: the commit on which the work began; without it the nearest one which main or a delivery (batch310) had.
# tests-for.py names this script when a change needs it, and gate.py takes no unit test of such a task without the log.
# Ends with 0: no row is more than 2 % over the base; 1: one is, so the task looks why (or says in its hand-in why it has to be); 2: not measured.
#
# SPEED_MACHINE=<id>: on this one. SPEED_LOG=<file>: another place for the log. SPEED_ROWS="check MOVES": only these; a word matching no row is refused.
# SPEED_BOUND=5: a delivery against the bound of 5 % instead of the 2 % of a task; a finite number >= 0, any other value is refused.
set -euo pipefail
[ $# = 1 ] || [ $# = 2 ] || { sed -n '2,/^set/{/^set/d;s/^# \{0,1\}//p}' "$0" >&2; exit 2; }
say() { echo "speed: $*" >&2; }
worktree=$1 name=$(basename "$1")
[ -d "$worktree" ] || { say "$worktree is no worktree of git"; exit 2; }
tree=$(git -C "$worktree" rev-parse --show-toplevel 2>/dev/null) || { say "$worktree is no worktree of git"; exit 2; }
[ -n "$tree" ] || { say "$worktree is no worktree of git"; exit 2; }
here=$(cd "$(dirname "$(readlink -f "$0")")" && pwd)
cd "$tree"
changes=$(git --no-optional-locks status --porcelain -- crates apps vendor Cargo.toml Cargo.lock)
[ -z "$changes" ] || { say "the last commit is measured, and these are not in it: commit first"; head -5 <<< "$changes" >&2; exit 2; }
tip=$(git rev-parse HEAD)
if [ -n "${2:-}" ]; then
  base=$(git rev-parse --verify -q "$2^{commit}" 2>/dev/null) || base=""
  [ -n "$base" ] || { say "the base $2 is no commit before ${tip:0:10}"; exit 2; }
else
  # --needed exits 2 when no base is known, and 1 on a failure of the tool itself (kept on stderr, not called a missing base).
  status=0 errfile=$(mktemp)
  needed=$(python3 -B "$here/speed.py" --needed HEAD 2>"$errfile") || status=$?
  if [ "$status" = 2 ]; then
    rm -f "$errfile"; say "no base is known for ${tip:0:10}: name it"; exit 2
  fi
  if [ "$status" != 0 ]; then
    cat "$errfile" >&2; rm -f "$errfile"
    say "not measured: speed.py --needed failed, status $status"; exit 2
  fi
  rm -f "$errfile"
  base=${needed%%$'\n'*}
fi
git merge-base --is-ancestor "$base" "$tip" || { say "the base $base is no commit before ${tip:0:10}"; exit 2; }
[ "$base" != "$tip" ] || { say "the base is the commit itself: name the one on which the work began"; exit 2; }
main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
log=${SPEED_LOG:-}
if [ -z "$log" ]; then
  [[ "$(basename "$tree") $(git branch --show-current)" =~ [tT]([0-9]{4}) ]] || { say "no task in the name of $name: SPEED_LOG=<file>"; exit 2; }
  log=$main/.claude/ledger/selfcheck/T${BASH_REMATCH[1]}-logs/speed.log
fi
python3 -B "$here/speed.py" --bound || exit 2
mkdir -p "$(dirname "$log")"
# Both are built at paths of one length: the length alone moves a compiled row by about 5 %.
there=$(cat <<'THERE'
set -u; W=$HOME/t/speed; D=$W/bin; begun=$SECONDS
clean() { cd "$HOME/src" && for v in old new; do git worktree remove --force "$W/$v" 2>/dev/null; done; rm -rf "$W"; git worktree prune; }
trap clean EXIT; clean; mkdir -p "$D"
command -v valgrind >/dev/null || [ -x ~/vg/usr/bin/valgrind ] || { sudo -n apt-get update -q; sudo -n DEBIAN_FRONTEND=noninteractive apt-get -o DPkg::Lock::Timeout=120 install -y -q valgrind; } >/tmp/speed-valgrind.log 2>&1 || tail -3 /tmp/speed-valgrind.log
build() { # <old|new> <commit>
  git worktree add -q --detach "$W/$1" "$2" && cd "$W/$1" && CARGO_TARGET_DIR=$W/out-$1 cargo build --locked -p cobaltite-cli -p cobaltite-native >"$W/$1.log" 2>&1 \
    || { echo "SPEED: not measured, $1 ($2) does not build:"; grep -E '^error' -A5 "$W/$1.log" | head -30; return 1; }
  mkdir -p "$D/$1" && cp "$W/out-$1/debug/cobaltite" "$D/$1/" && cp "$(ls "$W/out-$1/debug/libcobaltite_native.a" "$W/out-$1"/debug/deps/libcobaltite_native*.a 2>/dev/null | head -1)" "$D/$1/libcobaltite_native.a"
}
build old "$BASE" & a=$!; build new "$TIP" & b=$!
wait $a && wait $b || exit 2
echo "built in $((SECONDS - begun)) s"
python3 -B - "$D/old" "$D/new" $ROWS <<'PYTHON'
@PYTHON@
PYTHON
THERE
)
program=$(cat "$here/speed.py")
script="${there/@PYTHON@/"$program"}"
# The assignments set what the remote script and speed.py read; `timeout` cuts the remote run at 600 s.
command="BASE=$base TIP=$tip ROWS=$(printf '%q' "${SPEED_ROWS:-}") SPEED_BOUND='${SPEED_BOUND:-}' timeout --kill-after=30 600 bash -c $(printf '%q' "$script")"
begun=$SECONDS code=0
{ echo "== speed of $tip against $base"; echo "# $(date '+%F %H:%M'), $(git log -1 --format=%s "$tip" | cut -c1-120)"; } > "$log.new"
err=$log.new.err
rm -f "$err" && mkfifo "$err"
tee -a "$log.new" < "$err" >&2 & teepid=$!
env -u TMPDIR ${SPEED_MACHINE:+POOL_THIS=1} "$here/pool-run.sh" "${SPEED_MACHINE:-any}" "$tree" "$command" >> "$log.new" 2> "$err" || code=$?
wait "$teepid" || true
rm -f "$err"
echo "# $((SECONDS - begun)) s with the wait for a place, exit $code" >> "$log.new"
mv "$log.new" "$log"
grep -vE '^pool-run: sccache' "$log"; echo "log: $log"
if [ "$code" = 124 ] || [ "$code" = 137 ]; then say "not measured: the measurement did not end within 600 s"; exit 2; fi
grep -q '^SPEED: ' "$log" || exit 2
[ "$code" -le 2 ] || code=2
exit "$code"
