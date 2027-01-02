#!/usr/bin/env bash
# precheck.sh [--no-tests] [--batch] [<base>]
#
# What a review would return and a machine can find, before a commit goes to review. It looks at the
# commits since <base> (default main; for a branch cut from a batch, the commit it was cut from), and
# tells only of what they add. Run it in the worktree, with everything committed:
#   tools/dev/pool-run.sh <machine> <worktree> tools/dev/precheck.sh
# On the machine from which the pool is used (~/.cobaltite/ec2/pool.sh) only commit and text run, without cargo.
#
#   commit   nothing is left uncommitted: what is checked is what the reviewer gets
#   text     (precheck.py) refusals and codes which no test has; a page of the docs changed in one language only;
#            ledger ids, dates and CJK spacing in the docs; the totals and new rows of the inventory of refusals;
#            a form of a syntax diagram which is open again, or whose rows a merge lost; a new or changed row of design/cases
#            which says `yes` for a way that none of its tests goes (ways.py; what it cannot tell is at the end, to look at again);
#            what tests-for.py --check tells: a source file or a table of cases for which it knows no test, and the faults
#            of design/interfaces.tsv, its md table ids and the Interfaces touched blocks;
#            the case-state gate (design/precheck.md, "The gate"): a design commit may not mark a case right/yes/holds
#            which its parent tree does not have with the same body, and a changed row and program of an id must agree;
#            with --no-tests a change touching executable case files and having no product code is refused;
#            a fault here stops the run: check, clippy, rules, results and tests do not run
#   check    cargo check of the workspace without warnings
#   clippy   correctness and suspicious; `_` in a match which goes through Operation, End or Condition of the IR
#            (name the variants, or put #[allow(clippy::wildcard_enum_match_arm)] with the reason there)
#   rules    the tests which read the code and docs: dialect_questions, docs_contents, manual_pages, unspecified, old_names,
#            design_cases, every_form; the tests of the scripts: precheck, ways, tests_for, join_check, branch_check and speed (_test.py);
#            the three-way and reads tables (precheck.py tables)
#   results  what `run` does with each program of the tests, where code changed: each one whose result is not that of
#            apps/cobaltite-cli/tests/three_ways/results.tsv, or which does not run any more, has to be told in a commit message since
#            that list was made, in one line, with whole names:
#              Changed-results: <dialect, file or file::test>, ...: <why, or the page of the guide>
#            A dialect alone in an earlier commit covers no change of this branch: where nothing else tells a program, the base runs them
#            too (some minutes more), and what it had already is not of this branch.
#            Only the full test of a batch makes that list; with --batch its commit is taken, and shown (design/three-ways.md, section 5). Programs with EXEC SQL, CICS or DL/I are
#            not in it: what a change does to them is not seen here, and their own tests have to run.
#   tests    the plan of tests-for.py (design/tests-for.md): the changed test files and the unit tests of the changed
#            crates, the cross-front checks of the shared surfaces of design/interfaces.tsv, the changed programs of
#            *_cases.txt and rows of design/cases, the three-language docs tests and the three-way selection; golden
#            full, the whole three_ways run and the database tests are named in the counts as not run; --no-tests leaves
#            them out
#
# The block at its end goes into the report: the commit, the state of each step and the counts of the tests. Behind it
# stands what to look at again, which is no failure: the rows of design/cases whose diagram changed, the programs which
# a line by hand takes out of the comparison, and the changed cases of which no test ran a program or said that it did.
set -uo pipefail
tests=1
batch=()
while :; do
  case "${1:-}" in
    --no-tests) tests=0; shift ;;
    --batch) batch=(--batch); shift ;;
    *) break ;;
  esac
done
case "${1:-}" in -*) sed -n '2,/^set /{/^set /d;s/^# \{0,1\}//;p}' "$0" >&2; exit 2 ;; esac
base=${1:-main}
here=$(cd "$(dirname "$0")" && pwd)
cd "$(git rev-parse --show-toplevel)" || exit 2
git merge-base "$base" HEAD >/dev/null || { echo "precheck: no common commit with $base" >&2; exit 2; }
cargo=(cargo)
if command -v mise >/dev/null; then cargo=(mise exec -- cargo); fi
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
failed=()
commit=$(git rev-parse --short=9 HEAD)
report=()

# step <name> <command…>: runs it, shows what it printed only if it fails.
step() {
  local name=$1 start=$SECONDS state=ok
  shift
  "$@" >"$out/$name" 2>&1 || { state=FAILED; failed+=("$name"); }
  printf '%-8s %-6s %4d s\n' "$name" "$state" $((SECONDS - start))
  report+=("$name $state")
  if [ "$state" = FAILED ]; then tail -n 60 "$out/$name" | sed 's/^/  /'; fi
  [ "$state" = ok ]
}

committed() {
  local left
  left=$(git status --porcelain -- . ':!.claude/ledger') && [ -z "$left" ] || { echo "not committed:"; echo "$left"; return 1; }
}

check() {
  "${cargo[@]}" check --locked --workspace --tests --message-format=short >"$out/check.log" 2>&1
  local code=$?
  # cargo repeats the warnings of what it does not build again.
  if grep -E '(: |^)(warning|error)(\[|:)' "$out/check.log"; then return 1; fi
  if [ $code != 0 ]; then tail -n 30 "$out/check.log"; fi
  return $code
}

clippy() {
  "${cargo[@]}" clippy --locked --workspace --message-format=json -- -A clippy::all -W clippy::correctness -W clippy::suspicious \
    -W clippy::wildcard_enum_match_arm >"$out/clippy.json" 2>"$out/clippy.log" || { tail -n 30 "$out/clippy.log"; return 1; }
  python3 "$here/precheck.py" clippy "$base" <"$out/clippy.json"
}

# The tests which read the code and docs, and those of precheck.py.
rules() {
  local code=0
  python3 "$here/precheck_test.py" || code=1
  python3 "$here/ways_test.py" || code=1
  python3 "$here/tests_for_test.py" || code=1
  python3 "$here/join_check_test.py" || code=1
  python3 "$here/branch_check_test.py" || code=1
  python3 "$here/speed_test.py" || code=1
  python3 "$here/precheck.py" tables || code=1
  tested -p cobaltite-rules --test dialect_questions --test docs_contents --test manual_pages --test unspecified --test old_names \
    --test design_cases --test every_form || code=1
  return $code
}

# cargo test, with only the lines which tell of a failure; a binary which crashes prints no FAILED.
# With -e VAR=value the variable is assigned for the run (the line of COBALTITE_THREE_WAYS).
tested() {
  local prefix=() label="cargo test"
  if [ "${1:-}" = -e ]; then
    prefix=(env "$2")
    label="env $2 cargo test"
    shift 2
  fi
  "${prefix[@]}" "${cargo[@]}" test --locked --no-fail-fast "$@" >"$out/tested.log" 2>&1
  local code=$?
  # What a panic says is in the lines after it.
  awk '/panicked at/ { n = 5 } /FAILED|^error|overflow|signal:/ || n > 0 { print substr($0, 1, 600) } { n-- }' "$out/tested.log"
  awk -v what="$label $*" '/^test result:/ { p += $4; f += $6; i += $8; n++ }
    END { printf "%s: %d passed, %d failed, %d ignored (%d binaries)\n", what, p, f, i, n }' "$out/tested.log" >>"$out/counts"
  return $code
}

# The plan of the tests step as precheck.py mapped gives it (design/tests-for.md, The mapped plan of precheck.py).
changed_tests() {
  local kind env crate a b c code=0
  python3 "$here/precheck.py" mapped "$base" >"$out/plan" || return 1
  while IFS=$'\t' read -r kind env crate a b c; do
    [ -n "$kind" ] || continue
    case "$kind" in
      cargo)
        if [ "$a" = - ]; then tested -p "$crate" || code=1
        else
          # shellcheck disable=SC2086 # the options are words
          tested -p "$crate" $a || code=1
        fi ;;
      cargo-env)
        # shellcheck disable=SC2086 # the options are words
        tested -e "$env" -p "$crate" $a || code=1 ;;
      case)
        # shellcheck disable=SC2086 # the functions are words
        if [ "$a" = - ]; then
          tested -p "$crate" --test "$b" -- $c || code=1
        else
          COBALTITE_CASES=$a tested -p "$crate" --test "$b" -- "$c" || code=1
          { echo "given $a $b::$c"; grep -a ' cases (COBALTITE_CASES)' "$out/tested.log"; } >>"$out/selected"
        fi ;;
      python)
        if bash -c "$a" >"$out/python.log" 2>&1; then
          printf '%s: passed\n' "$a" >>"$out/counts"
        else
          code=1
          printf '%s: FAILED\n' "$a" >>"$out/counts"
          tail -n 30 "$out/python.log" | sed 's/^/  /'
        fi ;;
      skip)
        printf '%s\n' "$a" >>"$out/counts" ;;
      *)
        echo "precheck.py mapped: unknown kind '$kind'" >&2
        code=1 ;;
    esac
  done <"$out/plan"
  # A table tells the ids which it does not have, and is green: one of them has to have run each.
  if [ -f "$out/selected" ]; then
    grep -a ', this table has none of: ' "$out/selected" | cut -c1-300 >>"$out/counts"
    python3 "$here/precheck.py" selected <"$out/selected" 2>"$out/silent" || code=1
  fi
  return $code
}

# The same test on the commit from which the branch was cut, in a folder of its own. Fails when it does not come to its end.
results_of_base() {
  local at tree target code
  at=$(git merge-base "$base" HEAD) target=$(realpath -m "${CARGO_TARGET_DIR:-target}")/precheck-base
  tree=$target/tree
  git worktree remove --force "$tree" 2>/dev/null; git worktree prune
  git worktree add -q --detach "$tree" "$at" || return 1
  (cd "$tree" && env -u COBALTITE_THREE_WAYS COBALTITE_RUN_RESULTS=1 CARGO_TARGET_DIR="$target/out" \
    "${cargo[@]}" test --locked -p cobaltite-cli --test three_ways results_of_run -- --exact --nocapture) >"$out/base.log" 2>&1
  code=$?
  git worktree remove --force "$tree"; rm -rf "$target"
  [ $code = 0 ] && grep -q '^run results: [0-9]* programs' "$out/base.log" && echo "the base, ${at:0:9}: $(grep '^run results: [0-9]' "$out/base.log")" >>"$out/counts" && return 0
  echo "the run of the base, ${at:0:9}, did not come to its end:"; tail -n 5 "$out/base.log"; return 1
}

results() {
  # A selection which the shell has would compare a part.
  env -u COBALTITE_THREE_WAYS COBALTITE_RUN_RESULTS=1 "${cargo[@]}" test --locked -p cobaltite-cli --test three_ways results_of_run -- --exact --nocapture >"$out/results.log" 2>&1
  local code=$?
  if [ $code != 0 ] || ! grep '^run results: [^t]' "$out/results.log" >>"$out/counts"; then tail -n 30 "$out/results.log"; return 1; fi
  python3 "$here/precheck.py" results "$base" "${batch[@]}" <"$out/results.log" >"$out/changed"
  code=$?
  # Told by an earlier commit for a whole dialect only: whether they are of this branch is seen on the base, which costs some minutes.
  if [ $code != 0 ] && grep -q 'the results of the base are not known' "$out/changed" && results_of_base; then
    python3 "$here/precheck.py" results "$base" "${batch[@]}" --base-results "$out/base.log" <"$out/results.log" >"$out/changed"
    code=$?
  fi
  # Those told, with the programs below a name which does not say which.
  awk '/^run gives another result, as told/ { t = 1; print; next } t && /^  / { print; next } { t = 0 }' "$out/changed" >>"$out/counts"
  cat "$out/changed"
  return $code
}

step commit committed
# A text fault stops the run: a bad table row or table costs no build time.
gate=ok
step text python3 "$here/precheck.py" text "$base" "${batch[@]}" $([ $tests = 0 ] && echo --no-tests) || gate=FAILED
if [ "$gate" = ok ]; then
  # The machine from which the pool is used does not compile: only the steps without cargo run there.
  if [ -e "$HOME/.cobaltite/ec2/pool.sh" ]; then
    echo "precheck: this machine does not compile; for check, clippy, rules and tests: tools/dev/pool-run.sh <machine> <worktree> tools/dev/precheck.sh" >&2
    failed+=("not run here: check clippy rules tests")
  # What does not compile fails the rest too.
  elif step check check; then
    step clippy clippy
    step rules rules
    if [ -n "$(python3 "$here/precheck.py" code "$base")" ]; then step results results; fi
    if [ $tests = 1 ]; then step tests changed_tests; fi
  fi
fi
# The notes are made before the block, which must not say ok without them.
if ! python3 "$here/precheck.py" notes "$base" "${batch[@]}" >"$out/again" 2>"$out/notes"; then
  failed+=(notes); report+=("notes FAILED")
  tail -n 20 "$out/notes"
fi
if [ -f "$out/silent" ]; then cat "$out/silent" >>"$out/again"; fi
result=ok
if [ ${#failed[@]} != 0 ]; then result="FAILED: ${failed[*]}"; fi
echo
echo "precheck of $commit against $(git rev-parse --short=9 "$(git merge-base "$base" HEAD)"): $result ($SECONDS s)"
printf -v steps '%s, ' "${report[@]}"
echo "  ${steps%, }"
if [ $tests = 0 ]; then echo "  without the tests of the changed crates (--no-tests)"; fi
if [ -f "$out/counts" ]; then sed 's/^/  /' "$out/counts"; fi
if grep -q . "$out/again"; then echo "look at again:"; sed 's/^/  /' "$out/again"; fi
[ "$result" = ok ]
