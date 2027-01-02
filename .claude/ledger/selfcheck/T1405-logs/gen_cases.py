#!/usr/bin/env python3
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS
import model_rows
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1405-cases.tsv")
out = os.path.abspath(out)
with open(out, "w", encoding="utf-8") as f:
    f.write("# T1405 design (slice 1: ARITH, a comma in an argument, CONTENT-OF, UUID4, the Java directive guard) cases: planned rows added by the code task (T1405-3) with the code, in the table named.\n")
    f.write("# Row ranges taken by T1405: STF 499-558 (slice 1: STF-499..527 in strings-functions.tsv, STF-528..537 in strings-dialects.tsv), MDR 731-760 (mf-directives.tsv), MUF 659-678 (slice 1: MUF-659..668 in mf-user-functions.tsv), STR 427-446 (slices 2-3), DAT 985-1014 (slice 4), DFL 1136-1155 (slices 2-3), LIB 164-203, MLT 080-089, LVP 019-028 (slice 5). STF-499 is STF-175 updated (it runs now); MUF-281 loses its content-of (X) refusal case.\n")
    f.write("# columns: table | id | situation (title and tsv row) | expected (tsv wording) | source | ways (run/compiled/java) | test | state | program (lines separated by ' ; ') | today with the existing binary (selfcheck/T1405-logs/today-probes.log) | model (selfcheck/T1405-logs/rule-against-rows.log) | note\n")
    f.write("table\tid\tsituation\texpected\tsource\tways\ttest\tstate\tprogram\ttoday\tmodel\tnote\n")
    for r in ROWS:
        prog = " ; ".join(r["program"].strip("\n").splitlines())
        cells = [r["table"], r["id"], r["situation"], r["expected"], r["source"], r["ways"], r["test"], r["state"], prog, r["today"], r["new"], r["note"]]
        cells = [c.replace("\n", "\\n") for c in cells]
        f.write("\t".join(cells) + "\n")
print("wrote", out, len(ROWS), "rows")
