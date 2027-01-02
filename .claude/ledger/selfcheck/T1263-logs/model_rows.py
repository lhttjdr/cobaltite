#!/usr/bin/env python3
"""T1263 design model: predicts each row under slice 1 and slice 2 from the rules of design/files.md."""
import sys

# Observable names
def invalid(dialect, area="35362020"):
    if dialect in ("MF", "MF HOSTFD"):
        return "stop3:S does not have a valid number in it, but X\"%s\" (error 163, COBRT163)" % area
    return "stop3:S does not have a valid number in it, but X\"%s\"" % area

def return_stop(item, dialect):
    if dialect == "IBM":
        return "stop:RETURN %s is used, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)" % item
    return "stop:RETURN %s is used, but RETURN left it undefined, as the record of S was shorter (X3.23-1985 XI-14)" % item

def call_stop(dialect):
    if dialect == "IBM":
        return "stop:CALL what is after R(1:2) in its record is used by SUB, whose parameter A is longer, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)"
    return "stop:CALL what is after R(1:2) in its record is used by SUB, whose parameter A is longer, but RETURN left it undefined, as the record of S was shorter (X3.23-1985 XI-14)"

def cics_stop():
    return "stop:LINK R is used, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)"

# features:
# shape: what program does; use: where bytes are used; variable: smallest < record.size; w2like; varying; kind
ROWS = [
 # id, case, slice, dialect, shape, expected, today, test, ways, note
 ("FILES-1332","FILES-1332a","1","MF","varying_into_right","      12.","    12  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","updated row; FILES-1332b IBM, FILES-1332c ISO the same"),
 ("FILES-1332","FILES-1332b","1","IBM","varying_into_right","      12.","    12  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","updated row"),
 ("FILES-1332","FILES-1332c","1","ISO:1985","varying_into_right","      12.","    12  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","updated row"),
 ("FILES-1571","FILES-1571","2","IBM","w2_var_numeric","56          .","stop3:S does not have a valid number in it, but X\"35362020\"","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","new row: W2 IBM, rule 1; today stop 3"),
 ("FILES-1572","FILES-1572","2","IBM","w2_var_right","      56.","    56  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","new row: W2c IBM, rule 1; today    56  ."),
 ("FILES-1573","FILES-1573","2","IBM","w2_fixed_numeric","000000002500.","stop3:S does not have a valid number in it, but X\"00000019\"","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","new row: rule 2, first on tie R COMP; today stop 3"),
 ("FILES-1580","FILES-1580","2","IBM","w2_fixed_refused","refused:A is alphabetic, so it cannot be moved to T, which is numeric: RETURN INTO moves the record as MOVE does; a record with PICTURE X is moved as an integer","stop3:S does not have a valid number in it, but X\"61626364\"","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","new row: rule 2 MOVE check refuses A PIC A(4) before the run"),
 ("FILES-1574","FILES-1574a","2","IBM","w1_move_r","stop:RETURN R is used, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)","089273961600\\n98","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","W1 IBM; new stop at MOVE R TO T"),
 ("FILES-1574","FILES-1574b","2","ISO:1985","w1_move_r","stop:RETURN R is used, but RETURN left it undefined, as the record of S was shorter (X3.23-1985 XI-14)","0892739616.00\\n98","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","W1 ISO; new stop"),
 ("FILES-1575","FILES-1575a","2","IBM","w3_move_rn","stop:RETURN RN is used, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)","2 089273961600   \\n4 096005151300","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","W3 IBM; new stop at MOVE RN TO T"),
 ("FILES-1575","FILES-1575b","2","ISO:1985","w3_move_rn","stop:RETURN RN is used, but RETURN left it undefined, as the record of S was shorter (X3.23-1985 XI-14)","2 0892739616.00   \\n4 0960051513.00","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","W3 ISO; new stop"),
 ("FILES-1576","FILES-1576a","2","IBM","w8_move_rb","stop:RETURN RB is used, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)","2 089273961600\\n4 zz zz","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","W8 IBM; new stop at MOVE RB TO T"),
 ("FILES-1576","FILES-1576b","2","ISO:1985","w8_move_rb","stop:RETURN RB is used, but RETURN left it undefined, as the record of S was shorter (X3.23-1985 XI-14)","2 0892739616.00\\n4 zz zz","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","W8 ISO; new stop"),
 ("FILES-1577","FILES-1577a","2","IBM","call_beyond","stop:CALL what is after R(1:2) in its record is used by SUB, whose parameter A is longer, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)","56    .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","CALL after RETURN; Java refuses: not supported in Java: CALL with R, which is shorter than A"),
 ("FILES-1577","FILES-1577b","2","ISO:1985","call_beyond","stop:CALL what is after R(1:2) in its record is used by SUB, whose parameter A is longer, but RETURN left it undefined, as the record of S was shorter (X3.23-1985 XI-14)","56    .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","the same"),
 ("FILES-1577","FILES-1577c","2","MF","call_beyond","56    .","56    .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","look-alike: MF unchanged"),
 ("FILES-1578","FILES-1578","2","IBM","cics_beyond","stop:LINK R is used, but RETURN left it undefined, as the record of S was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; ...)","runs Q shows the padded record","crates/cobaltite-interp/tests/cics.rs::undefined_bytes_passed_by_link","yes yes n/a","CICS LINK/XCTL COMMAREA; today not run in the CLI (in-process harness), same mechanism as UKC-029 with READ marks"),
 ("FILES-1579","FILES-1579a","1","IBM","cut46_right","  0025.","  0025.","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","cut 4 of 6; IBM unchanged; Java refuses RECORD CONTAINS with more characters than in the records of S"),
 ("FILES-1579","FILES-1579b","1","ISO:1985","cut46_right","  0025.","0025  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","cut 4 of 6; ISO changes in slice 1"),
 ("FILES-1579","FILES-1579c","1","MF","cut46_right","  0025.","0025  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","cut 4 of 6; MF changes in slice 1"),
 ("FILES-1581","FILES-1581a","2","ISO:1985","w2_var_numeric","stop3:S does not have a valid number in it, but X\"35362020\"","stop3:S does not have a valid number in it, but X\"35362020\"","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W2-like ISO unchanged (D6, Java '56  ' is not a number)"),
 ("FILES-1581","FILES-1581b","2","ISO:1985","w2_var_right","    56  .","    56  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W2c ISO unchanged (D6)"),
 ("FILES-1581","FILES-1581c","2","MF","w2_var_numeric","stop3:S does not have a valid number in it, but X\"35362020\" (error 163, COBRT163)","stop3:S does not have a valid number in it, but X\"35362020\" (error 163, COBRT163)","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","look-alike: W2-like MF unchanged (D1(a); Java refuses records with fewer characters than RECORD CONTAINS has in S)"),
 ("FILES-1581","FILES-1581d","2","MF","w2_var_right","    56  .","    56  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","look-alike: W2c MF unchanged (Java refuses as W1)"),
 ("FILES-1581","FILES-1581e","2","MF HOSTFD","w2_var_numeric","stop3:S does not have a valid number in it, but X\"35362020\" (error 163, COBRT163)","stop3:S does not have a valid number in it, but X\"35362020\" (error 163, COBRT163)","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","look-alike: HRCDRHCDIR8S no effect on SORT"),
 ("FILES-1582","FILES-1582","1","GC","varying_into_right","    12  .","    12  .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: measured with cobc 3.2; GC excluded from slice 1 length_read"),
 ("FILES-1583","FILES-1583a","2","IBM","w2b","56          /9999        .","56          /9999        .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W2b group move, both slices unchanged"),
 ("FILES-1583","FILES-1583b","2","ISO:1985","w2b","56          /9999        .","56          /9999        .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W2b"),
 ("FILES-1583","FILES-1583c","2","MF","w2b","56          /9999        .","56          /9999        .","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W2b"),
 ("FILES-1585","FILES-1585a","2","MF","w1_move_r","089273961600\\n98","089273961600\\n98","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes no","look-alike: W1 MF unchanged, Java MF refuses as before"),
 ("FILES-1585","FILES-1585b","2","MF","w3_move_rn","2 089273961600   \\n4 096005151300","2 089273961600   \\n4 096005151300","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W3 MF unchanged"),
 ("FILES-1585","FILES-1585c","2","MF","w8_move_rb","2 089273961600\\n4 zz zz","2 089273961600\\n4 zz zz","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W8 MF unchanged"),
 ("FILES-1586","FILES-1586","2","IBM","within","[56]2\\n[99]4","[56]2\\n[99]4","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: W5/W7 use only bytes within length; W6 one length; both slices unchanged"),
 ("FILES-1587","FILES-1587","2","IBM","one_length","089273961600","089273961600","apps/cobaltite-cli/tests/file_cases.rs::file_cases","yes yes yes","look-alike: CHK-174/175/176, FILES-264/277/305/308/311/546/1093/1113/1272/1290-1295 unchanged (one length or full return)"),
]

def has_rest(dialect, shape):
    if shape in ("w2_var_numeric","w2_var_right","w2_fixed_numeric","w2_fixed_refused"):
        if dialect in ("MF", "MF HOSTFD"):
            return False  # record-contains fixed makes smallest = size
        return True
    if shape in ("varying_into_right","cut46_right","w2b","w3_move_rn","w8_move_rb","call_beyond","cics_beyond"):
        return True
    if shape in ("w1_move_r","within","one_length"):
        # W1/W5/W7 have two descriptions of different sizes (smallest 2 < 4)
        return True
    return False

def w2like(shape):
    return shape in ("w2_var_numeric","w2_var_right","w2_fixed_numeric","w2_fixed_refused","w1_move_r")

def varying_clause(shape):
    return shape in ("varying_into_right","cut46_right","w2b","w3_move_rn","w8_move_rb","call_beyond","cics_beyond")

def variable(shape):
    return shape in ("w2_var_numeric","w2_var_right","w1_move_r","varying_into_right","cut46_right","w2b","w3_move_rn","w8_move_rb","call_beyond","cics_beyond")

def model(dialect, shape, slice_no, flags=None):
    f = flags or {}
    gc = dialect == "GC"
    mf = dialect in ("MF","MF HOSTFD")
    ibm = dialect == "IBM"
    iso = dialect == "ISO:1985"
    hr = has_rest(dialect, shape)
    # slice 1 length_read
    lr = hr and ((not gc and not w2like(shape)) if not f.get("no_w2_guard_s1") else (not gc or f.get("include_gc_s1"))) if not f.get("no_gc_exclusion") else hr
    if not hr:
        lr = False
    # slice 2 adds length for W2-like IBM variable
    if slice_no == 2 and not f.get("no_rule1") and ibm and w2like(shape) and variable(shape) and shape in ("w2_var_numeric","w2_var_right"):
        lr = True
    group_by_clause = varying_clause(shape) and not gc and dialect != "GC"  # MF group-except-lines; IBM/ISO group
    if gc:
        group_by_clause = False
    rule1 = slice_no == 2 and not f.get("no_rule1") and ibm and w2like(shape) and variable(shape) and shape in ("w2_var_numeric","w2_var_right")
    group_move = group_by_clause or rule1
    marks = slice_no == 2 and not f.get("no_marks") and hr and ((ibm or iso) and not (f.get("no_ibm_marks") and ibm) and not (f.get("no_iso_marks") and iso) or (mf and f.get("mf_marks")))
    if f.get("ignore_variable_for_marks"):
        marks = slice_no == 2 and (ibm or iso) and not gc
    # shapes
    if shape == "varying_into_right":
        if lr:
            return "      12."
        return "    12  ."
    if shape == "cut46_right":
        if lr:
            return "  0025."
        return "0025  ."
    if shape == "w2_var_numeric":
        if rule1 or (group_by_clause and lr):
            return "56          ." if ibm else "56          "
        if lr:
            return "0000000056.00" if iso else "000000005600"
        return invalid(dialect)
    if shape == "w2_var_right":
        if rule1 or (group_by_clause and lr):
            return "      56."
        if lr:
            return "      56."
        return "    56  ."
    if shape == "w2_fixed_numeric":
        if slice_no == 2 and not f.get("no_rule2") and ibm and w2like(shape) and not variable(shape):
            return "000000002500."
        return invalid(dialect, "00000019")
    if shape == "w2_fixed_refused":
        if slice_no == 2 and not f.get("no_rule2") and ibm and w2like(shape) and not variable(shape):
            if f.get("rule2_last_tie"):
                return "000000002500."
            return "refused:A is alphabetic, so it cannot be moved to T, which is numeric: RETURN INTO moves the record as MOVE does; a record with PICTURE X is moved as an integer"
        return invalid(dialect, "61626364")
    if shape in ("w1_move_r","w3_move_rn","w8_move_rb"):
        if shape == "w1_move_r":
            item = "R"; today = "089273961600\\n98" if ibm or mf else "0892739616.00\\n98"
        elif shape == "w3_move_rn":
            item = "RN"; today = "2 089273961600   \\n4 096005151300" if ibm or mf else "2 0892739616.00   \\n4 0960051513.00"
        else:
            item = "RB"; today = "2 089273961600\\n4 zz zz" if ibm or mf else "2 0892739616.00\\n4 zz zz"
        if marks and not f.get("marks_before_into"):
            return return_stop(item, dialect)
        return today
    if shape == "w3_move_rn" and mf:
        return "2 089273961600   \\n4 096005151300"
    if shape == "call_beyond":
        if marks and not f.get("marks_before_into"):
            return call_stop(dialect)
        return "56    ."
    if shape == "cics_beyond":
        if marks:
            return cics_stop()
        return "runs Q shows the padded record"
    if shape == "w2b":
        return "56          /9999        ."
    if shape == "within":
        return "[56]2\\n[99]4"
    if shape == "one_length":
        return "089273961600"
    return "?"

def test_model():
    out = []
    bad = 0
    for (id, case, sl, d, shape, expected, today, test, ways, note) in ROWS:
        pred2 = model(d, shape, 2)
        pred1 = model(d, shape, 1)
        target = pred1 if sl == "1" else pred2
        # Slice 1 rows expect the slice-1 result; slice 2 rows expect the slice-2 result.
        ok = target == expected
        if not ok:
            bad += 1
        out.append((id, case, sl, d, expected, today, pred1, pred2, "MATCH" if ok else "DIFFER"))
    return out, bad

def controls():
    # (name, flags, rows that must DIFFER)
    c = []
    def count(flags):
        bad = []
        for (id, case, sl, d, shape, expected, today, test, ways, note) in ROWS:
            target = model(d, shape, 1 if sl == "1" else 2, flags)
            if target != expected:
                bad.append(case)
        return bad
    for name, flags in [
        ("drop W2-like guard of slice 1", {"no_w2_guard_s1": True}),
        ("include GnuCOBOL in slice 1 length", {"no_gc_exclusion": True}),
        ("place RETURN marks before the INTO move", {"marks_before_into": True}),
        ("drop RETURN marks for IBM", {"no_ibm_marks": True}),
        ("drop RETURN marks for ISO:1985", {"no_iso_marks": True}),
        ("mark Micro Focus too", {"mf_marks": True}),
        ("drop IBM rule 1 in slice 2", {"no_rule1": True}),
        ("drop IBM rule 2 in slice 2", {"no_rule2": True}),
        ("rule 2 picks the second description on a tie", {"rule2_last_tie": True}),
    ]:
        c.append((name, count(flags)))
    return c

def write_cases():
    hdr = "# T1263 design cases: planned and changed rows (added by T1263-3 with the code unless noted; FILES-1332 updated in this design).\n"
    hdr += "# columns: table row id | case id | slice | dialect | shape (program) | expected (design) | test | ways | today (today-probes.log; study today.txt for Java) | model slice 1 | model slice 2 | note\n"
    hdr += "row\tcase\tslice\tdialect\tshape\texpected\ttest\tways\ttoday\tmodel1\tmodel2\tnote\n"
    lines = [hdr]
    for (id, case, sl, d, shape, expected, today, test, ways, note) in ROWS:
        lines.append("\t".join([id, case, sl, d, shape, expected, test, ways, today, model(d, shape, 1), model(d, shape, 2), note]) + "\n")
    open("../T1263-cases.tsv", "w").write("".join(lines))

def write_log():
    res, bad = test_model()
    lines = []
    lines.append("T1263 rule-against-rows.log: the model of design/files.md run over T1263-cases.tsv rows\n")
    lines.append("Model: model_rows.py; rows: %d; MATCH %d, DIFFER %d\n" % (len(res), sum(1 for r in res if r[-1]=="MATCH"), bad))
    for r in res:
        lines.append("%s\t%s\tslice %s\t%s\texpected=%r\ttoday=%r\tmodel1=%r\tmodel2=%r\t%s\n" % r)
    lines.append("\nToday probes: selfcheck/T1263-logs/today-probes.log; study witnesses and Java: ~/.cobaltite/scratch-moved/T1263/today.txt\n")
    lines.append("\nControls (each dropped condition must make rows DIFFER; program just outside named in T1263-cases.tsv):\n")
    for name, changed in controls():
        lines.append("control %-42s -> DIFFER on: %s\n" % (name, ", ".join(changed) if changed else "NONE (control failed)"))
    open("rule-against-rows.log", "w").write("".join(lines))
    if bad:
        print("DIFFER rows:", [r for r in res if r[-1] != "MATCH"])
    print("model: %d rows, %d MATCH, %d DIFFER" % (len(res), len(res)-bad, bad))
    for name, changed in controls():
        print("control %-42s: %d rows DIFFER" % (name, len(changed)))
    return bad

if __name__ == "__main__":
    write_cases()
    sys.exit(1 if write_log() else 0)
