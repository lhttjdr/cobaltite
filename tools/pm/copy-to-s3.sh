#!/usr/bin/env bash
# copy-to-s3.sh <backup of the database> [...]        copies the file of the day into the private bucket, packed, under pm/
# copy-to-s3.sh --get <YYYY-MM-DD> <new file>         fetches the one of a day, unpacked, for `pm-server restore --from`
# copy-to-s3.sh --files <folder>                      copies the contents of the files which are not there yet, under pm/files/
# copy-to-s3.sh --list
#
# The server runs the first form each day (--copy-command), with a backup which it has made with VACUUM INTO and looked at; when this
# fails, `pm wake` says so. The name of the bucket stands in ~/.cobaltite/reference-bucket and not in this repository; the right to write
# there is that of the user's own settings of aws. The bucket is the one which holds reference/; only pm/ in it is touched, and nothing
# there is deleted: one file a day, a second one of the same day takes its place.
set -euo pipefail
file=${PM_BUCKET_FILE:-$HOME/.cobaltite/reference-bucket}
[ -s "$file" ] || { echo "no name of a bucket in $file" >&2; exit 1; }
bucket=s3://$(tr -d '[:space:]' < "$file")/pm
cd "$HOME" # aws of mise reads the mise.toml of the folder in which it stands
sound() { # a database, whole
  python3 -I - "$1" <<'PY'
import sqlite3, sys
found = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True).execute("PRAGMA integrity_check").fetchone()[0]
sys.exit(None if found == "ok" else f"{sys.argv[1]}: {found}")
PY
}
work=$(mktemp -d "${TMPDIR:-/tmp}/pm-copy.XXXXXX"); trap 'rm -r -- "$work"' EXIT
case ${1:-} in
--list) aws s3 ls "$bucket/" ;;
--get)
  [ $# = 3 ] && [ ! -e "$3" ] || { echo "copy-to-s3.sh --get <YYYY-MM-DD> <new file>" >&2; exit 2; }
  aws s3 cp --only-show-errors "$bucket/pm-$2.db.gz" "$work/a.gz"
  gzip -dc "$work/a.gz" > "$work/a.db"; sound "$work/a.db"; cp "$work/a.db" "$3"
  echo "$3: the copy of $2" ;;
--files)
  [ $# = 2 ] && [ -d "$2" ] || { echo "copy-to-s3.sh --files <folder>" >&2; exit 2; }
  # A content is named by its sum and never changes: what has its name and size there is it. A line each: size, name.
  here() { (cd "$1" && find . -type f ! -name '.new-*' -printf '%s files/%P\n') | LC_ALL=C sort; }
  there() { { aws s3 ls "$bucket/files/" --recursive || true; } | sed -n 's|^[^ ]* *[^ ]* *\([0-9]*\) pm/\(files/.*\)$|\1 \2|p' | LC_ALL=C sort; }
  here "$2" > "$work/here"; there > "$work/there"
  LC_ALL=C comm -23 "$work/here" "$work/there" > "$work/new"
  while read -r _ name; do aws s3 cp --only-show-errors "$2/${name#files/}" "$bucket/$name" < /dev/null; done < "$work/new"
  there > "$work/there"
  LC_ALL=C comm -23 "$work/here" "$work/there" > "$work/missing"
  [ ! -s "$work/missing" ] || { echo "$(wc -l < "$work/missing") files are not there or have another size: $(head -1 "$work/missing")" >&2; exit 1; }
  echo "files: $(wc -l < "$work/new") new of $(wc -l < "$work/here")" ;;
""|-*) sed -n '2,5p' "$0" >&2; exit 2 ;;
*)
  sound "$1"
  day=$(date -r "$1" +%Y-%m-%d); gzip -c "$1" > "$work/a.gz"
  aws s3 cp --only-show-errors "$work/a.gz" "$bucket/pm-$day.db.gz"
  # What stands there now has the size of what was sent.
  there=$(aws s3 ls "$bucket/pm-$day.db.gz" | awk '{print $3}')
  [ "$there" = "$(stat -c %s "$work/a.gz")" ] || { echo "the copy of $day has ${there:-no} bytes, not $(stat -c %s "$work/a.gz")" >&2; exit 1; }
  echo "pm-$day.db.gz: $there bytes" ;;
esac
