#!/bin/sh
# Regenerates the golden outputs for crates/cobaltite-cobol/tests/golden.rs.
#
# Usage: tools/golden-cobol/generate.sh [KOOPA_JAVA_DIR]
# KOOPA_JAVA_DIR defaults to ../koopa (relative to the repository root) and
# must contain koopa.jar and lib/*.jar. Run from the repository root.
set -e
K=${1:-../koopa}
SEP=":"
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) SEP=";" ;; esac
CP="$K/koopa.jar${SEP}$K/lib/*"
OUT=$(mktemp -d)
javac -J-XX:-UsePerfData -nowarn -cp "$CP" -d "$OUT" tools/golden-cobol/GoldenCobol.java
DATA=crates/cobaltite-cobol/tests/data
GOLD=crates/cobaltite-cobol/tests/golden

# Each case: NAME FILE FORMAT STAGE [TABLENGTH [TABSTOPS]]
grep -v '^#' tools/golden-cobol/cases.txt | while read -r name file format stage rest; do
  [ -z "$name" ] && continue
  # shellcheck disable=SC2086
  java -XX:-UsePerfData -cp "$OUT${SEP}$CP" GoldenCobol "$DATA/$file" "$format" "$stage" $rest > "$GOLD/$name.txt"
  echo "$name"
done
rm -rf "$OUT"
