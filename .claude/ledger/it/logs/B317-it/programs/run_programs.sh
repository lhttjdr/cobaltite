#!/usr/bin/env bash
# run_programs.sh: runs the four B317 integration programs of cases 590-593 in every way those cases name
# (free format, MF): run; compiled (compile then execute the program); Java (java --classes then java);
# check --json --for run,compile,java (K); plain check (k); lint (L); analyze (G). Run inside the worktree root
# after `cargo build --locked -p cobaltite-cli`; B317-3 runs it on the full-test tree beside317.sh builds.
# Output: one block `== <program> <way>` for each way, its combined output, and `rc=<exit status>` of the way
# (for compiled, `compile rc=<c>` then `rc=<program exit>`); cases317.py reads these blocks.
set -u
bin=${COBALTITE_BIN:-target/debug/cobaltite}
case "$bin" in
  /*) ;;
  *) bin="$PWD/$bin" ;;
esac
d=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/b317-programs.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT

run_way() { # label args...
  label=$1; shift
  echo "== $label"
  "$@" 2>&1
  echo "rc=$?"
}

screenmix_run() { # label [extra run args...]
  label=$1; shift
  echo "== $label"
  "$bin" run --format free --dialect MF --input "$d/keys.toml" "$@" "$d/screenmix.cbl" 2>&1
  echo "rc=$?"
}

compiled_way() { # label src [extra compile args...]
  label=$1; src=$2; shift 2
  echo "== $label"
  outbin="$work/bin_$(printf '%s' "$label" | tr ' -' '__')"
  "$bin" compile --format free --dialect MF "$@" -o "$outbin" "$src" 2>&1
  crc=$?
  echo "compile rc=$crc"
  if [ $crc -ne 0 ]; then echo "rc=$crc"; return; fi
  case "$label" in
    screenmix*) ( cd "$work" && COBALTITE_INPUT="$d/keys.toml" "$outbin" ) 2>&1 ;;
    *) ( cd "$work" && "$outbin" ) 2>&1 ;;
  esac
  echo "rc=$?"
}

java_way() { # label src [extra java args...]
  label=$1; src=$2; shift 2
  echo "== $label"
  dir="$work/classes_$(printf '%s' "$label" | tr ' -' '__')"
  mkdir -p "$dir"
  "$bin" java --format free --dialect MF "$@" --classes -o "$dir" "$src" 2>&1
  crc=$?
  echo "java rc=$crc"
  if [ $crc -ne 0 ]; then echo "rc=$crc"; return; fi
  main=$(grep -l "public static void main(" "$dir"/*.java 2>/dev/null | head -1)
  if [ -z "$main" ]; then echo "no class with a main"; echo "rc=1"; return; fi
  cls=$(basename "$main" .java)
  java -Xss64m -XX:-UsePerfData -cp "$dir" "$cls" 2>&1
  echo "rc=$?"
}

check_json_way() { # label src
  echo "== $1"
  "$bin" check --json --for run,compile,java --format free --dialect MF "$2" 2>&1
  echo "rc=$?"
}

check_way() { # label src
  echo "== $1"
  "$bin" check --format free --dialect MF "$2" 2>&1
  echo "rc=$?"
}

lint_way() { # label src
  echo "== $1"
  "$bin" lint --format free --dialect MF "$2" 2>&1
  echo "rc=$?"
}

analyze_way() { # label src
  label=$1; src=$2
  echo "== $label"
  dir="$work/analyze_$(printf '%s' "$label" | tr ' -' '__')"
  mkdir -p "$dir"
  cp "$src" "$dir/"
  ( cd "$dir" && "$bin" analyze --compress none -o out ) 2>&1
  rc=$?
  if [ -s "$dir/out/graph.ndjson" ]; then echo "graph=yes"; else echo "graph=no"; fi
  echo "rc=$rc"
}

# 590: one_statement in run, compiled, Java, check --json --for, check, lint, analyze
run_way "one_statement run" "$bin" run --format free --dialect MF "$d/one_statement.cbl"
compiled_way "one_statement compiled" "$d/one_statement.cbl"
java_way "one_statement java" "$d/one_statement.cbl"
check_json_way "one_statement check" "$d/one_statement.cbl"
check_way "one_statement check-plain" "$d/one_statement.cbl"
lint_way "one_statement lint" "$d/one_statement.cbl"
analyze_way "one_statement analyze" "$d/one_statement.cbl"

# 591: rocket in run, compiled, Java, check --json --for
run_way "rocket run" "$bin" run --format free --dialect MF "$d/rocket.cbl"
compiled_way "rocket compiled" "$d/rocket.cbl"
java_way "rocket java" "$d/rocket.cbl"
check_json_way "rocket check" "$d/rocket.cbl"

# 592: call_pair in run, compiled, Java
run_way "call_pair run" "$bin" run --format free --dialect MF "$d/call_pair.cbl"
compiled_way "call_pair compiled" "$d/call_pair.cbl"
java_way "call_pair java" "$d/call_pair.cbl"

# 593: screenmix default and unguaranteed in run and compiled, and check --json --for
screenmix_run "screenmix default run"
compiled_way "screenmix default compiled" "$d/screenmix.cbl"
screenmix_run "screenmix unguaranteed run" --unspecified USC055=unguaranteed
compiled_way "screenmix unguaranteed compiled" "$d/screenmix.cbl" --unspecified USC055=unguaranteed
check_json_way "screenmix check" "$d/screenmix.cbl"
