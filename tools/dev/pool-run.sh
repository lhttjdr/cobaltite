#!/usr/bin/env bash
# pool-run.sh <machine> <worktree> '<command>'
# pool-run.sh --seed <machine> [<commit>]     builds main (or <commit>) once, for the tasks to start from
# pool-run.sh --clean <machine> <name>        removes the folders of a finished task
#
# Sends a worktree (tracked and new files, also what is not committed; of reference/ only two manuals) to a machine of the
# build pool and runs the command there. Ends with the exit code of the command.
# The commits are sent too, so tools/dev/precheck.sh runs there as well:
#   tools/dev/pool-run.sh "$id" ../koopa-rs-<task> 'tools/dev/precheck.sh'
# <machine> is an id of `~/.cobaltite/ec2/pool.sh list`, or "any": the machine where this task ran last, if it has a place,
# else the one with the fewest runs. Exit code 75: the machine went away during the run; nothing was run again.
# The settings of the pool are not in this repository.
#
# Every task has folders of its own, ~/src-<name> and ~/t-<name> (<name>: the worktree without "koopa-rs-"), but its
# command sees them as ~/src and ~/t, in a mount namespace of its own: with the same paths and flags as the full test
# (pool-lane.sh), sccache finds what any task or the full test has compiled. Where the machine has a seed, ~/t starts as
# the finished build of it, and ~/t-<name> holds only what the task built itself: from outside, look there for the rest
# in vain. At once on a machine of 32 cores: 5 runs and 3 cargo builds; of 16 cores 3 runs, of 8 cores 2, and 1 build.
# No build with less than 8 GB free.
#
# Which machine: the PM service says which one is emptiest (tools/pm/DESIGN.md, 6.3), from what is measured each minute, and why a run
# waits. When it does not answer within 2 seconds, does not know the machines, or gives twice one without a free place, this script
# chooses by itself, by its locks and pool-load.tsv. The locks are the last word in any case. POOL_THIS=1 and POOL_FIRST=1 do not ask.
#
# Each run (not --clean) leaves a record for the PM service (tools/pm/DESIGN.md, 6.3), whatever happens to the run: small
# files in ~/.cobaltite/pm/spool (COBALTITE_PM_SPOOL), one when it was asked for, one when it has a machine, one at its
# end; the last one has all of it. null: not known. Without the last file the run was killed. No run waits for the
# service, or fails because a record cannot be written.
set -euo pipefail
usage() { sed -n '2,26s/^# \{0,1\}//p' "$0" >&2; exit 2; }
mode=run
case ${1:-} in
  --seed) mode=seed; shift; [ $# = 1 ] || [ $# = 2 ] || usage
    id=$1 tree=$(git -C "$(dirname "$0")" rev-parse --show-toplevel 2>/dev/null || git rev-parse --show-toplevel) name=seed
    commit=$(git -C "$tree" rev-parse --verify "${2:-main}^{commit}") ;;
  --clean) mode=clean; shift; [ $# = 2 ] || usage; id=$1 tree=$PWD name=${2#koopa-rs-} ;;
  *) [ $# = 3 ] || usage
    id=$1 tree=$(cd "$2" && git rev-parse --show-toplevel) command=$3
    name=$(basename "$tree"); name=${name#koopa-rs-} ;;
esac
# The name becomes a part of paths and of mount options.
[[ $name =~ ^[A-Za-z0-9_][A-Za-z0-9._-]*$ ]] || { echo "pool-run: the name $name has other characters than letters, digits, . _ -" >&2; exit 2; }
keys=${COBALTITE_POOL:-$HOME/.cobaltite/ec2}
[ "$id" != any ] || [ "$mode" = run ] || { echo "pool-run: --$mode needs the id of a machine" >&2; exit 2; }
# The machines of a full test under way (pool-merge.sh) are not for "any": other runs there make its tests pass their time limit.
testing() { local d; for d in "$HOME"/.cobaltite/logs/pm-2*; do [ -n "$(find "$d" -maxdepth 0 -mmin -120 2>/dev/null)" ] && ! grep -qs '^pm_green' "$d/summary.txt" && cat "$d"/id[0-9] 2>/dev/null; done; true; }
reserved() { cat "$keys/reserved" 2>/dev/null || true; }
is_reserved_for_me() { reserved | awk -v m="$1" -v n="$name" '$1 == m && index(n, $2) == 1 {f = 1} END {exit !f}'; }
not_for_me() { reserved | awk -v n="$name" 'NF > 1 && index(n, $2) != 1 {print "-e " $1}'; }
machines() { "$keys/pool.sh" list | { if [ "$id" = any ]; then grep -vwF -e none-is-testing $(testing | awk '{print "-e " $1}') $(not_for_me) || true; else cat; fi; } | awk -v id="$id" '(id == "any" ? $3 == "running" : $1 == id) && $5 ~ /^[0-9.]+$/ { print $1, $5, ($2 ~ /\.8xlarge$/ ? 5 : $2 ~ /\.4xlarge$/ ? 3 : $2 ~ /\.2xlarge$/ ? 2 : 5) }'; }
# A machine which is named is a wish: runs which name one all go to the same, while others are idle. It is taken when it is less than half
# full, else the emptiest. POOL_THIS=1 insists. A delivery (b307, b307-x) keeps the machines of the file `reserved`: "<machine> <name>".
wish=
if [ "$mode" = run ] && [ "$id" != any ] && [ -z "${POOL_THIS:-}${POOL_FIRST:-}" ] && ! is_reserved_for_me "$id"; then wish=$id id=any; fi
up=$(machines)
if [ -z "$up" ]; then
  if [ "$id" = any ]; then echo "pool-run: no machine is running in the pool" >&2
  else echo "pool-run: no machine $id in the pool; \"any\" takes one that runs" >&2; fi
  exit 2
fi
read -r _ address _ <<< "$up"
there() {
  ssh -i "$keys/key.pem" -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile="$keys/pool_hosts" \
    -o HostKeyAlias="$id" -o ConnectTimeout=20 -o ServerAliveInterval=30 "ubuntu@$address" "$@"
}
javac=$(dirname "$(readlink -f "$0")")/pool-javac
cd "$tree"

spool=${COBALTITE_PM_SPOOL:-$HOME/.cobaltite/pm/spool} asked_at=${EPOCHREALTIME/[.,]/} began_at= others= over= given_by=script wanted=${wish:-$id}
request=$asked_at-$$
record() { # asked | began | ended [<exit code, or nothing when it is not known>]
  [ "$mode" != clean ] || return 0
  (
    set +e; umask 077; now=${EPOCHREALTIME/[.,]/} file=$request-$1.json
    if [ "$1" = asked ]; then
      mkdir -p "$spool" || exit
      sent=$(git rev-parse -q --verify HEAD) branch=$(git branch --show-current) changes=null
      if [ "$mode" = seed ]; then sent=$commit branch= changes=false # a commit, not the worktree
      elif lines=$(timeout 10 git --no-optional-locks status --porcelain); then changes=false; [ -z "$lines" ] || changes=true; fi
      about=$(jq -cn --arg commit "$sent" --arg branch "$branch" --argjson uncommitted "$changes" \
        '{commit: $commit, branch: $branch, uncommitted: $uncommitted} | map_values(if . == "" then null else . end)')
    else about=$(jq -c '{commit, branch, uncommitted}' "$spool/$request-asked.json"); fi
    task=; [[ ! $name =~ ^[tT]([0-9]{4})([^0-9]|$) ]] || task=T${BASH_REMATCH[1]}
    machine=; [ -z "$began_at" ] || machine=$id
    first=false; [ -z "${POOL_FIRST:-}" ] || first=true
    ended=null; [ "$1" != ended ] || ended=$now
    if jq -cn --arg event "$1" --arg request "$request" --argjson pid $$ --arg kind "$mode" --argjson first "$first" --arg task "$task" \
      --arg worktree "$tree" --arg command "${command:-}" --arg wanted "$wanted" --arg machine "$machine" --arg given_by "$([ -z "$machine" ] || echo "$given_by")" --argjson others "${others:-null}" \
      --argjson asked "$asked_at" --argjson began "${began_at:-null}" --argjson ended "$ended" --argjson exit_code "${2:-null}" --argjson git "${about:-null}" '
      def known: if . == "" then null else . end; def seconds: if . then . / 1e6 else null end;
      {event: $event, request: $request, pid: $pid, kind: $kind, first: $first, task: ($task | known), worktree: $worktree}
      + ($git // {commit: null, branch: null, uncommitted: null})
      + {command: ($command | known), wanted: $wanted, machine: ($machine | known), given_by: ($given_by | known), others: $others,
         asked: ($asked | seconds), began: ($began | seconds), ended: ($ended | seconds), exit_code: $exit_code}' > "$spool/.$file"
    then mv "$spool/.$file" "$spool/$file"; else rm -f "$spool/.$file"; fi
  ) > /dev/null 2>&1 < /dev/null 8>&- 9>&- || true
}
# The exit code stays what it is. A signal comes here too, with the code of what ended before it: a 0 without "over" is not known.
last() {
  local code=$1
  [ -z "$began_at" ] || { code=0; (ended "$1") || code=$?; }
  if [ "$code" = 0 ] && [ -z "$over" ]; then record ended; else record ended "$code"; fi
  exit "$code"
}
record asked
trap 'last $?' EXIT
# One run at a time for each worktree: a second one would change the files under the first.
# One folder for everybody, pool-merge.sh too, and never TMPDIR: a run with another TMPDIR saw no lock of the full test, took its machines
# as empty and slowed it.
locks=${COBALTITE_POOL_LOCKS:-/tmp} last=${COBALTITE_POOL_LOCKS:-/tmp}/pool-run-$name.machine
exec 9>"$locks/pool-run-$name.lock"
flock -n 9 || { echo "pool-run: another run of $name is under way; waiting" >&2; flock 9; }
# At most so many runs at once on a machine as `machines` tells for its size: more only make every one of them slower. POOL_FIRST=1 (the batch's own run) does not wait.
# How full a machine is by its load, 10 for three times its cores (5 places are 32 cores), as pool-watch.sh measured it in the last 3 minutes: five
# small runs are less than one large one.
measured() {
  local file=${COBALTITE_POOL_LOAD:-$HOME/.cobaltite/pool-load.tsv}
  [ -n "$(find "$file" -mmin -3 2>/dev/null)" ] || return 0
  awk -v m="$1" -v most="$2" '$1 == m && $4 + 0 > 0 {printf "%d", $4 * 10 / (most * 6.4 * 3)}' "$file"
}
by_load() { # the machines of $up: first the one of the last run unless it is half full, then the emptiest
  local machine ip most i runs before full weight; before=${wish:-$(cat "$last" 2>/dev/null || true)}
  while read -r machine ip most; do
    runs=0; for ((i = 1; i <= most; i++)); do flock -n "$locks/pool-run-place-$machine-$i.lock" true || runs=$((runs + 1)); done
    full=$((runs * 10 / most)) weight=$(measured "$machine" "$most"); [ "${weight:-0}" -le "$full" ] || full=$weight
    echo "$([ "$machine" = "$before" ] && [ "$full" -le 5 ] && echo 0 || echo 1) $full $runs $machine $ip $most"
  done <<< "$up" | sort -k1,1n -k2,2n -k6,6nr
}
# The first free place of a machine, held by descriptor 8 until the end of this script; `runs`: how many others are there.
place_on() { # <machine>
  local i free= most one
  one=$("$keys/pool.sh" list | awk -v id="$1" '$1 == id && $3 == "running" && $5 ~ /^[0-9.]+$/ { print $5, ($2 ~ /\.8xlarge$/ ? 5 : $2 ~ /\.4xlarge$/ ? 3 : $2 ~ /\.2xlarge$/ ? 2 : 5) }')
  [ -n "$one" ] || return 1
  read -r address most <<< "$one"
  runs=0; for ((i = 1; i <= most; i++)); do flock -n "$locks/pool-run-place-$1-$i.lock" true && free="$free $i" || runs=$((runs + 1)); done
  for i in $free; do
    exec 8>>"$locks/pool-run-place-$1-$i.lock"
    if flock -n 8; then id=$1; return 0; fi
  done
  exec 8>&-; return 1
}
answered= service=${COBALTITE_PM_SERVER:-127.0.0.1:8766} token_file=${COBALTITE_PM_TOKEN:-$HOME/.cobaltite/pm/pool.token}
says() { # <seconds> <address> [<body>]: one of the three answers, or fails. The token is not among the words of a process.
  local answer
  answer=$(curl -sf --connect-timeout 2 --max-time "$1" ${3:+-X POST -H "Content-Type: application/json" --data-binary "$3"} \
    --config <(printf 'header = "Authorization: Bearer %s"\n' "$(cat "$token_file")") "http://$service$2" 2>/dev/null) || return 1
  jq -ec 'select(type == "object") | select((.machine | type) == "string" or (.place | type) == "number" or (.not_known | type) == "string")' <<< "$answer" 2>/dev/null
}
from_service() { # takes a place on the machine which the service names; fails when this script has to choose
  local answer machine reason before= full=0
  [ -r "$token_file" ] && [ -z "${POOL_THIS:-}${POOL_FIRST:-}" ] || return 1
  answer=$(says 2 /api/tests "$(jq -cn --arg request "$request" --arg worktree "$tree" --arg command "$command" --arg wish "$wanted" '{request: $request, worktree: $worktree, command: $command, wish: $wish}' 2>/dev/null)") || return 1
  answered=1
  while :; do
    machine=$(jq -r '.machine // empty' <<< "$answer") reason=$(jq -r '.reason // .not_known // empty' <<< "$answer")
    if [ -n "$machine" ]; then
      if place_on "$machine"; then given_by=service; echo "pool-run: took $id: $reason" >&2; return 0; fi
      full=$((full + 1)); [ "$full" -lt 2 ] || return 1
      answer=$(says 2 "/api/tests/$request/turn?full=$machine") || return 1
    elif jq -e '.place' <<< "$answer" >/dev/null; then
      [ "$reason" = "$before" ] || echo "pool-run: waiting, place $(jq -r .place <<< "$answer"): $reason" >&2
      before=$reason
      answer=$(says 35 "/api/tests/$request/turn?wait=30") || return 1
    else echo "pool-run: the service does not know the machines ($reason)" >&2; return 1; fi
  done
}
if [ "$mode" = run ] && from_service; then echo "$id" > "$last"
elif [ "$mode" = run ]; then
  # It may have waited for the service for long: the machines of before can have ended, and an ended one looks like the emptiest.
  if [ -n "$answered" ]; then
    up=$(machines)
    [ -n "$up" ] || { echo "pool-run: error: while this run waited for a place, $([ "$id" = any ] && echo "the last machine" || echo "$id") went away; nothing was run" >&2; exit 75; }
  fi
  said= turns=0 asked=$id
  while :; do
    while read -r _ _ runs id address most; do
      [ -z "${POOL_FIRST:-}" ] || break 2
      for ((i = 1; i <= most; i++)); do
        exec 8>>"$locks/pool-run-place-$id-$i.lock"
        if flock -n 8; then break 3; fi
      done
    done <<< "$(by_load)"
    id=$asked
    [ -n "$said" ] || { said=1; echo "pool-run: no place for a run on $([ "$id" = any ] && echo "any machine" || echo "$id"); waiting" >&2; }
    sleep 3; turns=$((turns + 1))
    if [ $((turns % 10)) = 0 ]; then
      up=$(machines)
      [ -n "$up" ] || { echo "pool-run: error: while this run waited for a place, $([ "$id" = any ] && echo "the last machine" || echo "$id") went away; nothing was run" >&2; exit 75; }
    fi
  done
  [ -z "$said" ] || echo "pool-run: running now" >&2
  [ "$asked" != any ] || echo "pool-run: took $id ($runs other runs there)" >&2
  echo "$id" > "$last"
fi

# ssh ends with 255 when the connection is lost, but a command can end so too: the list of the pool tells which it was.
ended() {
  local code=$1 try list
  [ "$code" = 255 ] || exit "$code"
  for try in 1 2 3 4 5 6; do
    if ! list=$("$keys/pool.sh" list); then echo "pool-run: error: no connection to $id, and the pool cannot be asked whether it is still there" >&2; exit 255; fi
    if ! grep -q "^$id[[:space:]]" <<< "$list"; then
      echo "pool-run: error: the machine $id went away during the run (AWS took it back, or it was ended). The run has no result, its files there are lost, and nothing was run again. \"any\" as <machine> takes one that runs." >&2
      exit 75
    fi
    if there -n true 2>/dev/null; then echo "pool-run: ended with 255; $id is there and answers" >&2; exit 255; fi
    [ "$try" = 6 ] || sleep 5
  done
  echo "pool-run: error: $id does not answer, but is still in the pool" >&2; exit 255
}
began_at=${EPOCHREALTIME/[.,]/} others=${runs:-}
record began

# What runs on the machine: box <step> <name> [<command or commit>].
box=$(cat <<'BOX'
set -euo pipefail
step=$1 name=$2 what=${3:-} H=$HOME; P=$H/pool; T=$P/tasks/$name
say() { echo "pool-run: $*" >&2; }
mkdir -p "$P/bin" "$P/slots" "$P/seeds" "$T" "$H/src" "$H/t"
# The run holds this lock, and so does everything it left running: two overlays never share a folder.
idle() {
  exec 9>>"$T/lock"
  flock -n 9 || { say "a run of $name is still under way on the machine; waiting"; flock 9; }
  exec 9>&-
}
room() {
  local free; free=$(df --output=avail -BM "$H" | tail -1 | tr -dc 0-9)
  [ "$free" -ge 8192 ] || { say "error: only $((free / 1024)) GB free on the machine, 8 are needed; remove finished tasks (pool-run.sh --clean <machine> <name>): $(cd "$H" && du -sh t-* 2>/dev/null | tr '\n\t' ', ')"; exit 3; }
}

# cargo of the runs: a build takes one of 3 places (one, on a machine with fewer than 32 cores). "cargo test" builds in its place and tests without it. What is built
# already waits for no place: cargo is tried first with a compiler that refuses (sccache below, with POOL_PROBE).
cargo_with_places() {
  cat > "$P/bin/cargo.$$" <<'CARGO'
#!/usr/bin/env bash
real=$HOME/.cargo/bin/cargo slots=$HOME/pool/slots
build=() sub= norun=
for a; do
  [ "$a" != -- ] || break
  case $a in --version|-V|--help|-h) exec "$real" "$@" ;; --no-run|--doc) norun=1 ;; esac
  case $a in -*|+*) ;; *) [ -n "$sub" ] || sub=$a ;; esac
  build+=("$a")
done
case $sub in build|b|check|c|clippy|test|t|run|r|bench|doc|rustc|nextest|llvm-cov) ;; *) exec "$real" "$@" ;; esac
# All tasks have the same paths, so in a folder which two of them use cargo would take the code of one for the other's.
folder=${CARGO_TARGET_DIR:-$HOME/t} next=
for a in "${build[@]}"; do [ -z "$next" ] || folder=$a; next=; case $a in --target-dir) next=1 ;; --target-dir=*) folder=${a#*=} ;; esac; done
case $folder in
  *..*) bad=1 ;; "$HOME/t"|"$HOME/t/"*|"$HOME/src/"*) bad= ;; /*) bad=1 ;; *) bad= ;;
esac
[ -z "$bad" ] || { echo "error: the target dir $folder is not the task's own; use one below \$HOME/t, such as \$HOME/t/oracle. Nothing was built." >&2; exit 3; }
place() {
  local i said= places='1 2 3'; [ "$(nproc)" -ge 32 ] || places=1
  exec 8>>"$slots/queue"; flock -n 8 || { said=1; echo "pool-run: waiting for a place to build (others wait too)" >&2; flock 8; }
  while :; do
    for i in $places; do
      exec 7>>"$slots/$i"
      if flock -n 7; then flock -u 8; exec 8>&-; [ -z "$said" ] || echo "pool-run: building now" >&2; echo "$POOL_NAME" > "$slots/$i.name"; break 2; fi
    done
    [ -n "$said" ] || { said=1; echo "pool-run: ${places##* } build(s) running ($(cat "$slots"/[123].name 2>/dev/null | tr '\n' ' ')); waiting" >&2; }
    sleep 2
  done
  free=$(df --output=avail -BM "$HOME" | tail -1 | tr -dc 0-9)
  [ "$free" -ge 8192 ] || { echo "error: only $((free / 1024)) GB free on the machine, 8 are needed; nothing was built. Remove finished tasks: pool-run.sh --clean <machine> <name>" >&2; exit 3; }
}
built() { # is there nothing to compile? Only for commands that do no more than compile with sccache
  local probe
  case $sub in test|t|build|b|check|c|clippy) ;; *) return 1 ;; esac
  case " ${build[*]} " in *" --doc "*) return 1 ;; esac
  [ "${RUSTC_WRAPPER:-}" = sccache ] && [ "$(command -v sccache)" = "${BASH_SOURCE[0]%/*}/sccache" ] || return 1
  probe=("${build[@]}"); case $sub:$norun in test:|t:) probe+=(--no-run) ;; esac
  POOL_PROBE=1 "$real" "${probe[@]}" >/dev/null 2>&1 </dev/null
}
if built; then exec "$real" "$@"; fi
place
# What cargo starts must not keep the place (a server of sccache lives on).
case $sub:$norun in
  test:|t:) "$real" "${build[@]}" --no-run 1>&2 7>&- || exit; exec 7>&-; exec "$real" "$@" ;;
  *) "$real" "$@" 7>&- ;;
esac
CARGO
  # Cargo asks the compiler for its version and settings ("-", crate ___) also when nothing is to be compiled, and build
  # scripts (NUM_JOBS is set for them only) keep what a trial compilation tells them: both get the true answer.
  cat > "$P/bin/sccache.$$" <<'SCCACHE'
#!/usr/bin/env bash
if [ -n "${POOL_PROBE:-}" ] && [ -z "${NUM_JOBS:-}" ]; then
  case " $* " in *" --crate-name ___ "*) ;; *" --crate-name "*) exit 1 ;; esac
fi
exec "$HOME/.cargo/bin/sccache" "$@"
SCCACHE
  # An unchanged one keeps its time: cargo asks the compiler again when its wrapper is newer.
  chmod +x "$P/bin/cargo.$$" "$P/bin/sccache.$$"; mv "$P/bin/cargo.$$" "$P/bin/cargo"
  if cmp -s "$P/bin/sccache.$$" "$P/bin/sccache"; then rm "$P/bin/sccache.$$"; else mv "$P/bin/sccache.$$" "$P/bin/sccache"; fi
}

# Runs <script> as this user where <source> is ~/src and <target> (over the build <seed>, if there is one) is ~/t.
inside() { # <source> <target> <seed or none> <script>
  mkdir -p "$1" "$2" "$T/work"; cargo_with_places
  # shellcheck disable=SC2016 # the variables are those of the inner shell
  sudo -E unshare --mount bash -c '
    set -e; H=$1 T=$2 source=$3 target=$4 seed=$5 user=$6 path=$7 script=$8
    exec 9>>"$T/lock"; flock -n 9 || { echo "pool-run: another run of this task has just started" >&2; exit 3; }
    mount --bind "$source" "$H/src"
    if [ "$seed" = none ]; then mount --bind "$target" "$H/t"
    else mount -t overlay overlay -o "lowerdir=$H/pool/seeds/$seed/target,upperdir=$target,workdir=$T/work" "$H/t"; mount --bind "$H/t" "$target"; fi
    ulimit -n 65536; cd "$H/src"
    exec setpriv --reuid "$user" --regid "$user" --init-groups env -u SUDO_USER -u SUDO_UID -u SUDO_GID -u SUDO_COMMAND \
      HOME="$H" USER="$user" LOGNAME="$user" PATH="$path" POOL_TASK="$T" bash -c "$script"
  ' pool "$H" "$T" "$1" "$2" "$3" "$(id -un)" "$PATH" "$4"
}
# The settings of pool-lane.sh: sccache looks at every CARGO_ variable, so another one here is another key there.
# The server of sccache starts the compiler itself and would do it in its own namespace, with the files of its own task:
# each run has a server of its own.
settings='source ~/.cargo/env; export PATH=$HOME/pool/bin:$PATH POOL_NAME=${POOL_TASK##*/}
  export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=$HOME/t
  export COBALTITE_ORACLE_SLOT=${COBALTITE_ORACLE_SLOT:-task}
  export RUSTC_WRAPPER=sccache SCCACHE_REGION=ap-northeast-1 SCCACHE_S3_KEY_PREFIX=rust
  export SCCACHE_BUCKET=cobaltite-sccache-d7f182d91518e9adbfa21fe9a9
  export SCCACHE_SERVER_UDS=$POOL_TASK/sccache.sock; rm -f "$SCCACHE_SERVER_UDS"
  sccache --start-server >"$POOL_TASK/sccache.log" 2>&1 9>&- || { echo "pool-run: sccache does not start, building without it:" >&2; cat "$POOL_TASK/sccache.log" >&2; unset RUSTC_WRAPPER; }
  trap '\''sccache --stop-server 2>/dev/null | grep -E "^(Compile requests|Cache hits|Cache misses|Non-cacheable calls) +[0-9]" | tr -s " \n" " " | sed "s/^/pool-run: sccache: /; s/\$/\n/" >&2'\'' EXIT
  cargo clippy --version >/dev/null 2>&1 || rustup -q component add clippy
  export LD_LIBRARY_PATH=$HOME/oracle/instantclient
  # What tests read besides the worktree: without it they skip and are green.
  export COBALTITE_PCW=$HOME/ref/personal-cobol-1.1 COBALTITE_PROCOBOL_GUIDE=$HOME/ref/pro-cobol-12.1-programmers-guide-ja
  export JACOCO_LIB=$HOME/ref/jacoco KOOPA_JAVA=$HOME/koopa COBALTITE_COBC=$HOME/standard-85/cobc/usr/bin/cobc
  for f in "$COBALTITE_PCW" "$COBALTITE_PROCOBOL_GUIDE" "$JACOCO_LIB" "$KOOPA_JAVA" "$COBALTITE_COBC"; do
    [ -e "$f" ] || echo "pool-run: warning: $f is not on this machine; the tests that read it skip" >&2; done
'

case $step in
receive) # the files of the worktree as a tar on stdin
  room; idle
  rm -rf "$H/new-$name"; mkdir -p "$H/new-$name" "$H/src-$name"; tar -xzf - -C "$H/new-$name"
  if [ ! -e "$T/seed" ]; then
    exec 6>>"$P/seeds.lock"; flock 6 # so that the seed is not removed now
    seed=none; [ ! -e "$P/seed" ] || seed=$(basename "$(readlink "$P/seed")")
    # Files which are those of the seed get its times, so that cargo takes its build for them.
    [ "$seed" = none ] || rsync -a --checksum --delete --exclude /.git "$P/seeds/$seed/src/" "$H/src-$name/"
    echo "$seed" > "$T/seed"; exec 6>&-
    say "$name starts from the build of ${seed:0:9}"
  fi
  # Without the times of the development machine: a file which changes gets the time of now, and is newer than any build
  # before. With its own time an edit made before that build, and sent after it, would look built.
  rsync -rlp --checksum --delete --exclude /target --exclude /.git "$H/new-$name/" "$H/src-$name/"; rm -rf "$H/new-$name" ;;
manuals) # those which the machine does not have, as a tar on stdin
  new=$(mktemp -d "$H/ref.new.XXXXXX"); tar -xzf - -C "$new"; mkdir -p "$H/ref"
  for manual in "$new"/*; do [ -e "$H/ref/${manual##*/}" ] || mv -T "$manual" "$H/ref/${manual##*/}" || [ -e "$H/ref/${manual##*/}" ]; done
  rm -rf "$new" ;;
run)
  room; idle
  export POOL_COMMAND=$what
  inside "$H/src-$name" "$H/t-$name" "$(cat "$T/seed")" "$settings"'bash -c "$POOL_COMMAND"' ;;
seed) # the files of the commit as a tar on stdin
  room; idle; D=$P/seeds/$what
  if [ -e "$D" ]; then say "the build of ${what:0:9} is there already"; exit 0; fi
  sudo rm -rf "$D.new"; mkdir -p "$D.new/src" "$D.new/target"; tar -xzf - -C "$D.new/src"
  find "$D.new/src" -exec touch -h -d 2001-01-01 {} +
  inside "$D.new/src" "$D.new/target" none "$settings"'set -e
    cargo check --locked --workspace --tests
    cargo test --locked --workspace --exclude cobaltite-gui --no-run'
  mv -T "$D.new" "$D"; ln -sfn "seeds/$what" "$P/seed.new"; mv -T "$P/seed.new" "$P/seed"
  exec 6>>"$P/seeds.lock"; flock 6
  for old in "$P"/seeds/*; do
    [ "$old" = "$D" ] || grep -qsxF "$(basename "$old")" "$P"/tasks/*/seed || { say "removing the seed ${old##*/}, no task uses it"; rm -rf "$old"; }
  done
  du -sh "$D/target" >&2 ;;
clean)
  exec 9>>"$T/lock"; flock -n 9 || { say "a run of $name is under way; nothing was removed"; exit 3; }
  sudo rm -rf "$H/src-$name" "$H/t-$name" "$H/new-$name" "$T"; df -h "$H" | tail -1 >&2 ;;
esac
BOX
)
box() { local step; step=$(printf '%q ' "$@"); there "bash -c $(printf %q "$box") box $step"; }

[ "$mode" != clean ] || { box clean "$name" < /dev/null; exit; }

# The pool image of 2026-12-31 carries sccache; on an older machine this installs it. Its cache is in S3 (POOL.md), one for all machines and the full test.
if ! there -n 'test -x ~/.cargo/bin/sccache'; then
  sccache=$(find "$HOME/.local/share/mise/installs/sccache/latest/" -type f -name sccache | head -1)
  there "cat > ~/.cargo/bin/sccache.$$ && chmod +x ~/.cargo/bin/sccache.$$ && mv ~/.cargo/bin/sccache.$$ ~/.cargo/bin/sccache" < "$sccache"
fi

# The Java runtime of Cobaltite is compiled once on a machine, not in every case (tools/dev/pool-javac).
if [ -f "$javac" ] && ! there -n "cmp -s pool/bin/javac <(echo $(base64 -w0 < "$javac") | base64 -d)"; then
  there "mkdir -p pool/bin && cat > pool/bin/javac.$$ && chmod +x pool/bin/javac.$$ && mv pool/bin/javac.$$ pool/bin/javac" < "$javac"
fi

# Manuals and JaCoCo that tests read, as pool-merge.sh sends them.
if ! there -n 'test -s ~/ref/personal-cobol-1.1/base.cbl && test -s ~/ref/pro-cobol-12.1-programmers-guide-ja/pco02prc.htm && test -d ~/ref/jacoco'; then
  tar -C "$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")/reference" -czf - --transform 's,^\(micro-focus\|oracle\)/,,' \
    micro-focus/personal-cobol-1.1 oracle/pro-cobol-12.1-programmers-guide-ja -C "$keys" jacoco |
    there 'mkdir -p ~/ref && tar -xzf - -C ~/ref'
fi

[ "$mode" != seed ] || { git archive --format=tar "$commit" -- . ':(exclude)reference' | gzip -1 | box seed "$name" "$commit"; over=1; exit; }

git ls-files -z --cached --others --exclude-standard | grep -zv '^reference/' |
  while IFS= read -r -d '' file; do if [ -e "$file" ] || [ -L "$file" ]; then printf '%s\0' "$file"; fi; done |
  tar --null -T - -czf - | box receive "$name"

# Manuals which tests read and git does not have (pcw.rs, oracle.rs), from the main checkout, as a worktree has none: with
# the names and variables of pool-merge.sh and pool-lane.sh.
if ! there -n 'test -s ~/ref/personal-cobol-1.1/base.cbl && test -s ~/ref/pro-cobol-12.1-programmers-guide-ja/pco02prc.htm'; then
  reference=${POOL_REFERENCE:-$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")/reference}
  tar -C "$reference" -czf - --transform 's,^\(micro-focus\|oracle\)/,,' \
    micro-focus/personal-cobol-1.1 oracle/pro-cobol-12.1-programmers-guide-ja | box manuals "$name" ||
    { echo "pool-run: the manuals which tests read did not come from $reference (POOL_REFERENCE)" >&2; exit 2; }
fi

# The history comes from the public repository without its contents, the commits it does not have from here, and so do
# the contents of the three trees a comparison with main reads: fetched one by one from there they would take minutes.
head=$(git rev-parse HEAD) main=$(git rev-parse main) public=$(git remote get-url origin)
there -n "[ -d ~/history.git ] || { git clone -q --bare --filter=blob:none $public ~/history.new.$name && mv -T ~/history.new.$name ~/history.git; }
  [ -d ~/src-$name/.git ] || cp -a ~/history.git ~/src-$name/.git
  cd ~/src-$name; git config core.bare false"
known=$(there -n "git -C ~/src-$name for-each-ref --format='%(objectname)'; cut -d' ' -f1 ~/src-$name/.git/sent 2>/dev/null || true")
base=$(git merge-base "$head" "$main")
sent=$(there -n "cat ~/src-$name/.git/sent 2>/dev/null || true")
files() { for commit in "$@"; do if git cat-file -e "$commit" 2>/dev/null; then git ls-tree -r "$commit" | awk '$4 !~ /^reference\// && $2 == "blob" { print $3 }'; fi; done | sort -u; }
{
  { printf '%s\n' "$head" "$main"; for commit in $known; do if git cat-file -e "$commit" 2>/dev/null; then echo "^$commit"; fi; done; } |
    git rev-list --objects --no-object-names --stdin
  # shellcheck disable=SC2086 # the commits are words
  comm -23 <(files "$head" "$main" "$base") <(files $sent)
} | sort -u | git pack-objects --stdout -q |
  there "set -e; cd ~/src-$name; git index-pack --stdin >/dev/null; echo $head $main $base > .git/sent
    git update-ref refs/heads/main $main; git update-ref --no-deref HEAD $head; git read-tree HEAD
    git ls-files -z reference | git update-index --skip-worktree -z --stdin"

box run "$name" "$command" < /dev/null
over=1
