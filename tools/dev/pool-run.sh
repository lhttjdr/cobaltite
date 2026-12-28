#!/usr/bin/env bash
# pool-run.sh <machine> <worktree> '<command>'
#
# Sends a worktree (tracked and new files, also what is not committed, without reference/) to a machine of the
# build pool and runs the command there, in a folder and a target dir of its own: ~/src-<name> and ~/t-<name>, where
# <name> is the name of the worktree without "koopa-rs-". Ends with the exit code of the command.
# The commits are sent too, so tools/dev/precheck.sh runs there as well:
#   tools/dev/pool-run.sh "$id" ../koopa-rs-<task> 'tools/dev/precheck.sh'
# <machine> is an id of `~/.cobaltite/ec2/pool.sh list`. The settings of the pool are not in this repository.
set -euo pipefail
[ $# = 3 ] || { sed -n '2,10s/^# \{0,1\}//p' "$0" >&2; exit 2; }
id=$1 tree=$(cd "$2" && git rev-parse --show-toplevel) command=$3
name=$(basename "$tree"); name=${name#koopa-rs-}
keys=${COBALTITE_POOL:-$HOME/.cobaltite/ec2}
address=$("$keys/pool.sh" list | awk -v id="$id" '$1 == id { print $5 }')
[ -n "$address" ] || { echo "pool-run: no machine $id in the pool" >&2; exit 2; }
there() {
  ssh -i "$keys/key.pem" -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile="$keys/pool_hosts" \
    -o HostKeyAlias="$id" -o ConnectTimeout=20 -o ServerAliveInterval=30 "ubuntu@$address" "$@"
}
cd "$tree"
# One run at a time for each worktree: a second one would change the files under the first.
exec 9>"${TMPDIR:-/tmp}/pool-run-$name.lock"
flock -n 9 || { echo "pool-run: another run of $name is under way; waiting" >&2; flock 9; }

git ls-files -z --cached --others --exclude-standard | grep -zv '^reference/' |
  while IFS= read -r -d '' file; do if [ -e "$file" ] || [ -L "$file" ]; then printf '%s\0' "$file"; fi; done |
  tar --null -T - -czf - |
  there "set -e; rm -rf ~/new-$name; mkdir -p ~/new-$name ~/src-$name; tar -xzf - -C ~/new-$name
    rsync -a --checksum --delete --exclude /target --exclude /.git ~/new-$name/ ~/src-$name/; rm -rf ~/new-$name"

# The history comes from the public repository without its contents, the commits it does not have from here, and so do
# the contents of the three trees a comparison with main reads: fetched one by one from there they would take minutes.
head=$(git rev-parse HEAD) main=$(git rev-parse main) public=$(git remote get-url origin)
there -n "[ -d ~/history.git ] || { git clone -q --bare --filter=blob:none $public ~/history.new.$name && mv -T ~/history.new.$name ~/history.git; }
  [ -d ~/src-$name/.git ] || cp -a ~/history.git ~/src-$name/.git
  cd ~/src-$name; git config core.bare false"
known=$(there -n "git -C ~/src-$name for-each-ref --format='%(objectname)'")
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

# The image has no sccache. Its cache is in S3 (POOL.md), one for all machines and the full test.
if ! there -n 'test -x ~/.cargo/bin/sccache'; then
  sccache=$(find "$HOME/.local/share/mise/installs/sccache/latest/" -type f -name sccache | head -1)
  there "cat > ~/.cargo/bin/sccache.$$ && chmod +x ~/.cargo/bin/sccache.$$ && mv ~/.cargo/bin/sccache.$$ ~/.cargo/bin/sccache" < "$sccache"
fi

there -n "source ~/.cargo/env; cd ~/src-$name; ulimit -n 65536
  export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=\$HOME/t-$name COBALTITE_ORACLE_SLOT=\${COBALTITE_ORACLE_SLOT:-task}
  export RUSTC_WRAPPER=sccache SCCACHE_REGION=ap-northeast-1 SCCACHE_S3_KEY_PREFIX=rust
  export SCCACHE_BUCKET=cobaltite-sccache-d7f182d91518e9adbfa21fe9a9
  cargo clippy --version >/dev/null 2>&1 || rustup -q component add clippy
  export LD_LIBRARY_PATH=\$HOME/oracle/instantclient
  $command"
