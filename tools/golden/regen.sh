#!/bin/sh
# Regenerates the golden outputs in expected/ from the Java implementation.
# Usage: KOOPA=/path/to/koopa tools/golden/regen.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
KOOPA=${KOOPA:-../koopa}
SEP=":"
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) SEP=";" ;; esac
CP="$KOOPA/koopa.jar$SEP$KOOPA/lib/*"

java -XX:-UsePerfData "$HERE/MakeInputs.java" "$HERE/inputs"
mkdir -p "$HERE/expected"
for f in "$HERE"/inputs/*.txt; do
  name=$(basename "$f" .txt)
  for mode in basic lines lines-nonsticky bash; do
    java -XX:-UsePerfData -cp "$CP" "$HERE/GoldenTokens.java" "$mode" "$f" "$name.txt" > "$HERE/expected/$name.$mode"
  done
done
java -XX:-UsePerfData -cp "$CP" "$HERE/GoldenTokens.java" xml "$HERE/inputs/xml.txt" "xml.txt" > "$HERE/expected/xml.xml"
java -XX:-UsePerfData -Dkoopa.xml.include_positioning=true -cp "$CP" "$HERE/GoldenTokens.java" xml "$HERE/inputs/xml.txt" "xml.txt" > "$HERE/expected/xml.pos.xml"
