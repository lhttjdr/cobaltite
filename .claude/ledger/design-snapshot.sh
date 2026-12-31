#!/usr/bin/env bash
# design-snapshot.sh: keeps the design of every task in work as a commit of refs/design/<worktree>, also what lies
# there uncommitted beside code that was never compiled. Touches neither the worktree nor its branch or index.
export TMPDIR=/home/demo/tmp # /tmp has a quota
cd "$(git rev-parse --show-toplevel)" || exit 1
git worktree list --porcelain | sed -n 's/^worktree //p' | while read -r d; do
  n=$(basename "$d"); n=${n#koopa-rs-}; case $n in t[0-9]*) ;; *) continue ;; esac
  [ -n "$(git -C "$d" status --short -- design; git -C "$d" diff --name-only main...HEAD -- design)" ] || continue
  i=$(mktemp -u); GIT_INDEX_FILE=$i git -C "$d" read-tree HEAD; (cd "$d" && GIT_INDEX_FILE=$i git add -A -- design)
  t=$(GIT_INDEX_FILE=$i git -C "$d" write-tree); rm -f "$i"
  old=$(git rev-parse -q --verify "refs/design/$n"); [ -n "$old" ] && [ "$(git rev-parse "$old^{tree}")" = "$t" ] && continue
  c=$(echo "Design of $n, $(date '+%F %H:%M')" | git commit-tree "$t" -p "$(git -C "$d" rev-parse HEAD)" ${old:+-p "$old"}) && git update-ref "refs/design/$n" "$c" && echo "$n $(git rev-parse --short "$c")"
done
