#!/bin/sh
# Which method pages of the class library of Server Express 4.0 SP2 (class-library-pages.tsv) the
# repository names: "tested" if a test names the page, "source" if only the code does, "open" if
# nothing outside the docs does. Run from the root of the repository. A prefix such as "clcoll"
# or a pattern such as "cl(coll|seqn)" limits it to those classes; the counts go to stderr.
filter=${1:-cl}
tests="crates/*/tests/* apps/*/tests/*"
tail -n +2 tools/mf-manuals/class-library-pages.tsv | grep -E "^($filter)" | while IFS="$(printf '\t')" read -r page method; do
  if git grep -q -w "$page" -- $tests 2>/dev/null; then s=tested
  elif git grep -q -w "$page" -- crates apps; then s=source
  else s=open; fi
  printf '%s\t%s\t%s\n' "$page" "$method" "$s"
done | awk -F"\t" '{ print; n[$3]++ } END { for (s in n) printf "%s %d\n", s, n[s] > "/dev/stderr" }'
