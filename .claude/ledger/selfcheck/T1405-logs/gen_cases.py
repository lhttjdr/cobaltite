#!/usr/bin/env python3
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS
import model_rows
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1405-cases.tsv")
out = os.path.abspath(out)
with open(out, "w", encoding="utf-8") as f:
    f.write("# T1405 design (slice 1: ARITH, a comma in an argument, CONTENT-OF, UUID4, the Java directive guard) cases: planned rows added by the code task (T1405-3) with the code, in the table named.\n")
    f.write("# Row ids taken by T1405 slice 1: STF-175 updated in place, STF-500..552, MDR-731..760, MUF-659..670; later slices take the next free ids of their tables when designed, none reserved here. STF-499 is not used (STF-175 already has that id). MUF-281 loses its content-of (X) refusal case.\n")
    f.write("# columns: table | id | situation (title and tsv row) | expected (tsv wording) | source | ways (design/README.md vocabulary: run/compiled/java = yes|no|read|n/a, or the whole text for the planned ways) | test | state | program (lines separated by ' ; ') | today with main's code (selfcheck/T1405-logs/today-probes.log) | model (selfcheck/T1405-logs/rule-against-rows.log) | note\n")
    f.write("table\tid\tsituation\texpected\tsource\tways\ttest\tstate\tprogram\ttoday\tmodel\tnote\n")
    for r in ROWS:
        prog = " ; ".join(r["program"].strip("\n").splitlines())
        model_got = model_rows.model(r)
        cells = [r["table"], r["id"], r["situation"], r["expected"], r["source"], r["ways"], r["test"], r["state"], prog, r["today"], model_got, r["note"]]
        cells = [c.replace("\n", "\\n") for c in cells]
        f.write("\t".join(cells) + "\n")
print("wrote", out, len(ROWS), "rows")
