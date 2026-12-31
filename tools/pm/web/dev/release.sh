#!/bin/bash
# release.sh: a finished copy of the committed screens for the ports which the user looks at, /home/demo/tmp/pm-screens/<commit>.
# `live` there is a link which is renamed over the old one only when the copy is complete, so a build or a merge here is never seen.
# The servers run from live/web/dev; new pages show with a reload, a changed ledger.py or trial.py needs them started again.
set -euo pipefail
web=$(cd "$(dirname "$0")/.." && pwd)
root=$(git -C "$web" rev-parse --show-toplevel)
if [ -n "$(git -C "$root" status --porcelain -- tools/pm)" ]; then echo "tools/pm has changes which are not committed" >&2; exit 1; fi
commit=$(git -C "$root" rev-parse --short=10 HEAD)
to=/home/demo/tmp/pm-screens
if [ -e "$to/$commit" ]; then echo "$to/$commit is there already" >&2; exit 1; fi
mkdir -p "$to/$commit.new"
git -C "$root" archive HEAD tools/pm | tar -x -C "$to/$commit.new" --strip-components=2
cd "$web"
npx tsc --noEmit
npx vite build --outDir "$to/$commit.new/web/dist" --emptyOutDir
test -s "$to/$commit.new/web/dist/index.html"
mv -T "$to/$commit.new" "$to/$commit"
ln -s "$commit" "$to/live.new"
mv -T "$to/live.new" "$to/live"
echo "live: $to/$commit"
