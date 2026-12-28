#!/usr/bin/env bash
# seed-target.sh <worktree> [<source-target>]
#
# A new worktree starts with a warm build directory, not from nothing: a CoW copy
# (reflink on btrfs) shares the extents of the main checkout's target/ (this repo:
# ~/Workspaces/koopa-rs/target), so it costs no disk and takes seconds. Cargo then
# rebuilds only the crates whose inputs changed, and sccache (RUSTC_WRAPPER in
# mise.toml, cache in ~/Workspaces/.sccache) turns everything already compiled
# anywhere into a cache hit.
#
# The source is ALWAYS the main checkout koopa-rs/target, never another worktree's:
# a worktree and its target may be removed when its task merges, and the copy would
# go with it. If koopa-rs/target is missing or old, build it there first:
#   cd ~/Workspaces/koopa-rs && mise exec -- cargo check --locked --workspace --tests
#
# Usage: tools/dev/seed-target.sh ../koopa-rs-t0693-mf-filetype21
set -euo pipefail
to=${1:?worktree path}
from=${2:-$HOME/Workspaces/koopa-rs/target}
to=$(cd "$to" && pwd)

if [ ! -d "$from/debug" ]; then
  echo "seed-target: no build in $from (run cargo check there first), nothing copied" >&2
  exit 1
fi
if [ -e "$to/target/debug" ]; then
  echo "seed-target: $to/target already has a build; remove it first (rm -rf $to/target) to reseed" >&2
  exit 1
fi
mkdir -p "$to/target"
if cp -a --reflink=always "$from/." "$to/target/" 2>/dev/null; then
  echo "seed-target: $to/target is a CoW copy of $from (shared extents)"
else
  echo "seed-target: reflink not available, doing a full copy of $from" >&2
  cp -a "$from/." "$to/target/"
fi
du -sh "$to/target" 2>/dev/null | sed 's/^/seed-target: apparent size /'
