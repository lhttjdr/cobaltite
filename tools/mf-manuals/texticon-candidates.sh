#!/bin/sh
# texticon-candidates.sh [texticons.txt] > candidates.tsv
#
# Picks from the icons of single rules in the Language Reference of Enterprise Developer 11.0
# (reference/micro-focus/boxes/texticons.txt: page, title, the icons and the sentence) those
# which FLAG could report. Columns: page, title, icons, kind, dialects, words, sentence.
# - kind: "allow" for a sentence which allows something (できる, よい, 可能, 許される),
#   "forbid" for one which forbids it (できない, ならない, 許されない, いけない), else "other".
#   An allowing sentence without an icon of a dialect makes an extension of the others; a
#   forbidding one is the limit of the dialects on it, which only reading tells.
# - dialects: those which FLAG checks and the icons leave out. OSVS stands for DOS/VS COBOL
#   too, and ANS85 for VS COBOL II (HRLHLHNOTN).
# - words: the words of the sentence in capitals, which may be syntax the parser sees.
# Sentences without icons are left out: they are of the standard of 1974, which all have.
# texticon-review.tsv has the decisions on these, by the line in the output.
f=${1:-reference/micro-focus/boxes/texticons.txt}
awk -F'\t' '
BEGIN { n = split("OSVS VSC2 ANS85 COB370 OS390 ENT ISO2002", flag, " ") }
{
    icons = ""; text = $3
    while (match(text, /^ *\[[A-Z0-9-]+\]/)) { icons = icons substr(text, RSTART, RLENGTH); text = substr(text, RSTART + RLENGTH) }
    gsub(/ /, "", icons)
    if (icons == "") next
    kind = "other"
    if (text ~ /できない|てはならない|ではならない|許されない|いけない/) kind = "forbid"
    else if (text ~ /できる|できます|てもよい|でもよい|可能|許される|許可される/) kind = "allow"
    lacking = ""
    for (i = 1; i <= n; i++) {
        d = flag[i]
        has = index(icons, "[" d "]") > 0
        if (d == "VSC2" && index(icons, "[ANS85]") > 0) has = 1
        if (!has) lacking = lacking (lacking == "" ? "" : " ") d
    }
    words = ""; rest = text
    while (match(rest, /[A-Z][A-Z0-9-]*[A-Z0-9]/)) {
        w = substr(rest, RSTART, RLENGTH); rest = substr(rest, RSTART + RLENGTH)
        if (w !~ /^(COBOL|ANSI|ISO|IBM|OS|VS|DOS|II|MF|XOPEN|ENT|NET|JVM|DBCS|ASCII|EBCDIC|ANS|UNIX|CICS|SQL|API|ID)$/ && index(" " words " ", " " w " ") == 0)
            words = words (words == "" ? "" : " ") w
    }
    print $1 "\t" $2 "\t" icons "\t" kind "\t" lacking "\t" words "\t" text
}' "$f"
