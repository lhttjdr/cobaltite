#!/bin/sh
# Regenerates the parser goldens in expected/ from the Java implementation.
# Usage: KOOPA=/path/to/koopa [JAVA=/path/to/java] tools/golden-parser/regen.sh
#
# Suites (paths relative to the Java project):
#   cobol85.tsv     testsuite/cobol85, all COBOL files, FIXED, no preprocessing
#                   (Cobol85RegressionTest)
#   cobol85_pp.tsv  testsuite/cobol85/*.CBL, preprocessing, copybook path
#                   testsuite/cobol85 (Cobol85PreprocessingTest)
#   koopa.tsv       testsuite/koopa/test.CBL (FIXED)
#   koopa_free.tsv  testsuite/koopa/free.CBL (FREE)
# plus the full normalised XML of a few files in expected/xml/.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
KOOPA=${KOOPA:-../koopa}
JAVA=${JAVA:-java}
SEP=":"
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) SEP=";" ;; esac
CP="$KOOPA/koopa.jar$SEP$KOOPA/lib/*"
OUT="$HERE/expected"
TMP=${TMPDIR:-/tmp}/golden-parser-xml
mkdir -p "$OUT/xml"
rm -rf "$TMP"

run() {
  "$JAVA" -XX:-UsePerfData -Dkoopa.xml.include_positioning=true -Dfile.encoding=UTF-8 -Dkoopa.encoding=UTF-8 \
    -cp "$CP" "$HERE/GoldenParser.java" "$@"
}

cd "$KOOPA"
run --full "$TMP/plain" "$OUT/cobol85.tsv" testsuite/cobol85
run --full "$TMP/pp" --preprocess -I testsuite/cobol85 --only-cbl "$OUT/cobol85_pp.tsv" testsuite/cobol85
run "$OUT/koopa.tsv" testsuite/koopa/test.CBL
run --free "$OUT/koopa_free.tsv" testsuite/koopa/free.CBL

# A few complete documents, to make XML differences easy to inspect.
for f in ALTL1.CPY SG302M.CBL SM301M.CBL; do
  cp "$TMP/plain/$f.xml" "$OUT/xml/$f.xml"
done
for f in SM301M.CBL SM401M.CBL; do
  cp "$TMP/pp/$f.xml" "$OUT/xml/pp.$f.xml"
done
rm -rf "$TMP"
