#!/bin/bash
# Runs `cobaltite analyze` on the programs which the tests of the interpreter and of the Java
# run time parse, most of them built with format! from fragments (docs/ai/ai-loop.md, "The programs
# of the tests").
#
#   tools/analyze-test-sources.sh [<folder>]     # from the root of the repository
#
# 1. Runs the tests of cobaltite-interp and cobaltite-java with COBALTITE_DUMP_SOURCES=<folder>/dump:
#    each text which they parse without a file is written to dump/<test>/<format>[-<dialect>]/<hash>.cbl
#    (see CobolParser::dump_source). Whether the tests pass does not matter here.
# 2. Makes a project of each of those folders for each dialect (cobaltite.toml with its format and
#    dialect: that of the parser if it had one, otherwise mf, gc and ibm) and analyzes it with the
#    debug build of cobaltite, which has the overflow checks.
# 3. A run which ends with another exit code than 0, or panics, is run again program by program.
#
# <folder> defaults to $CARGO_TARGET_DIR/test-sources (or target/test-sources). What it finds is in
# <folder>/report.txt, one line each: FAILED for a run (a group, or a program alone) which failed or
# panicked, ERROR for an error in a manifest, STDERR for a run which wrote to standard error,
# DUPLICATE for a vertex id which a unit has twice, EMPTY-NAME for a program id with an empty name.
# The script exits with 1 if there is any.
set -u
root=$(pwd)
target=${CARGO_TARGET_DIR:-$root/target}
out=${1:-$target/test-sources}
jobs=${JOBS:-$(nproc)}
rm -rf "$out"
mkdir -p "$out/dump" "$out/projects"

echo "== dumping the programs of the tests"
COBALTITE_DUMP_SOURCES="$out/dump" cargo test --locked --no-fail-fast -p cobaltite-interp -p cobaltite-java >"$out/tests.log" 2>&1
grep -E "^test result" "$out/tests.log" | awk '{p+=$4; f+=$6} END {print "tests: " p " passed, " f " failed (failures do not matter here; see tests.log)"}'
find "$out/dump" -name '*.part' -delete
echo "programs: $(find "$out/dump" -name '*.cbl' | wc -l)"

echo "== building cobaltite"
cargo build --locked -p cobaltite-cli >"$out/build.log" 2>&1 || { tail -20 "$out/build.log"; exit 2; }
cobaltite=$target/debug/cobaltite

# project <dir> <format> <dialect> <files…>
project() {
    local dir=$1 format=$2 dialect=$3; shift 3
    mkdir -p "$dir"
    printf '[project]\nname = "t"\nsources = ["."]\n\n[source]\nformat = "%s"\ndialect = "%s"\n' "$format" "$dialect" >"$dir/cobaltite.toml"
    cp "$@" "$dir/"
}

# analyzed <project dir>: runs analyze, writes <dir>.exit and <dir>.err
analyzed() {
    local dir=$1
    "$cobaltite" analyze --project "$dir" -o "$dir.out" -j 1 >"$dir.log" 2>"$dir.err"
    echo $? >"$dir.exit"
}
export -f analyzed
export cobaltite

echo "== analyzing"
: >"$out/groups"
for group in "$out"/dump/*/*/; do
    group=${group%/}
    test=$(basename "$(dirname "$group")")
    kind=$(basename "$group")
    format=${kind%%-*}
    case $kind in
        *-mf) dialects=mf ;;
        *-gc) dialects=gc ;;
        *-ibm) dialects=ibm ;;
        *-fujitsu|*-hitachi|*-rm) dialects=${kind#*-} ;;
        *-iso) dialects=iso:1985 ;;
        *-*) dialects="mf gc ibm" ;;
        *) dialects="mf gc ibm" ;;
    esac
    for dialect in $dialects; do
        dir=$out/projects/$test.$kind.$dialect
        project "$dir" "$format" "$dialect" "$group"/*.cbl
        echo "$dir" >>"$out/groups"
    done
done
xargs -d '\n' -P "$jobs" -I{} bash -c 'analyzed "$1"' _ {} <"$out/groups"

# Program by program for the groups which failed.
: >"$out/single"
while read -r dir; do
    if [ "$(cat "$dir.exit")" != 0 ] || grep -q "panicked" "$dir.err"; then
        format=$(sed -n 's/^format = "\(.*\)"/\1/p' "$dir/cobaltite.toml")
        dialect=$(sed -n 's/^dialect = "\(.*\)"/\1/p' "$dir/cobaltite.toml")
        for f in "$dir"/*.cbl; do
            one=$dir.single/$(basename "$f" .cbl)
            project "$one" "$format" "$dialect" "$f"
            echo "$one" >>"$out/single"
        done
    fi
done <"$out/groups"
xargs -d '\n' -P "$jobs" -I{} bash -c 'analyzed "$1"' _ {} <"$out/single"

# The report.
python3 - "$out" <<'EOF'
import collections, gzip, json, os, sys
out = sys.argv[1]
lines = []
def read(p):
    try:
        return open(p, encoding="utf-8", errors="replace").read()
    except OSError:
        return ""
def first_line(err):
    return next((l for l in err.splitlines() if "panicked" in l or "error" in l.lower()), err.strip().splitlines()[0] if err.strip() else "")
def failed(d):
    code = read(d + ".exit").strip()
    return code != "0" or "panicked" in read(d + ".err"), code
groups = sorted(read(os.path.join(out, "groups")).split())
singles = sorted(read(os.path.join(out, "single")).split())
# A run which failed is reported, also when each of its programs passes alone.
for d in groups:
    bad, code = failed(d)
    if bad:
        lines.append(f"FAILED group exit {code}: {d}: {first_line(read(d + '.err'))}")
for d in singles:
    bad, code = failed(d)
    if bad:
        lines.append(f"FAILED exit {code}: {d}/{os.path.basename(d)}.cbl: {first_line(read(d + '.err'))}")
# Whatever was written to standard error, whatever the exit code.
for d in groups + singles:
    err = read(d + ".err").strip()
    if err:
        lines.append(f"STDERR {d}: {err.splitlines()[0]}")
for d in groups:
    try:
        manifest = json.load(open(os.path.join(d + ".out", "manifest.json"), encoding="utf-8"))
    except (OSError, ValueError):
        manifest = {}
    for name, u in (manifest.get("units") or {}).items():
        for e in u.get("errors", []) or []:
            lines.append(f"ERROR {d}/{name}: {e}")
    # A vertex id twice in one unit: two things of the program which the graph cannot tell apart. A
    # program id with an empty name: one ending with / or with // in it.
    seen = collections.Counter()
    try:
        with gzip.open(os.path.join(d + ".out", "graph.ndjson.gz"), "rt", encoding="utf-8") as f:
            for line in f:
                v = json.loads(line)
                unit = v.get("properties", {}).get("unit")
                if v["type"] == "node" and unit not in (None, "shared", "links"):
                    seen[(unit, v["id"])] += 1
    except OSError:
        pass
    for (unit, id), n in sorted(seen.items()):
        if n > 1:
            lines.append(f"DUPLICATE {d}/{unit}: {id} ({n} vertices)")
        if id.startswith("program:") and (id.endswith("/") or "//" in id):
            lines.append(f"EMPTY-NAME {d}/{unit}: {id}")
open(os.path.join(out, "report.txt"), "w", encoding="utf-8").write("".join(l + "\n" for l in lines))
count = lambda kind: sum(l.startswith(kind + " ") for l in lines)
print(f"groups: {len(groups)}; failed: {count('FAILED')}; errors: {count('ERROR')}; stderr: {count('STDERR')}; duplicate ids: {count('DUPLICATE')}; empty names: {count('EMPTY-NAME')}")
print("report: " + os.path.join(out, "report.txt"))
sys.exit(1 if lines else 0)
EOF
