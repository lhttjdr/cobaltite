#!/usr/bin/env python3
"""T1263 design model: predicts each row under slice 1 and slice 2 from the rules of design/files.md."""
import sys, os

IBM_CIT = ("Enterprise COBOL 6.5 Language Reference, p. 444; no IBM manual from OS/VS COBOL of 1983 to "
           "Enterprise COBOL 6.5 tells what these bytes hold, see docs/evidence/README.md#ibm-rest-of-area")
ISO_CIT = "X3.23-1985 XI-14"
GAP = ("not supported: RETURN INTO T of S, whose record descriptions all describe alphanumeric items, while T is "
       "not an elementary alphanumeric item or an alphanumeric group: Enterprise COBOL 6.5 Language Reference p. 444 "
       "gives RETURN INTO for these only when the records and the INTO item are alphanumeric, or when the records are "
       "not all alphanumeric (X3.23-1985 XI-15 rule 5); make T an elementary alphanumeric item (PICTURE X)")
NEEDS = "it is not known how user executes this: there is no rule for run.files.return-rest-of-area"
PASSED_RET = ("R is used, with bytes which INITIALIZE of R left as they were, without a value, as those of FILLER, "
              "of an index data item or a pointer, or of an item which REPLACING does not name: RETURN of a shorter "
              "record left these bytes undefined (docs/using/other-results.md)")

def invalid(d, area="35362020"):
    if d in ("MF", "MF HOSTFD"):
        return 'stop3:S does not have a valid number in it, but X"%s" (error 163, COBRT163)' % area
    return 'stop3:S does not have a valid number in it, but X"%s"' % area

def citation(d, f=None):
    f = f or {}
    ibm_page = IBM_CIT if d == "IBM" else ISO_CIT
    if f.get("citation_by_rest_of_area"):
        # the wrong keying: IBM kept gets the ISO page, ISO undefined gets the IBM page
        if d == "IBM": return ISO_CIT
        if d == "ISO:1985": return IBM_CIT
    return ibm_page

def ret_stop(item, d, f=None):
    return "stop:RETURN %s is used, but RETURN left it undefined, as the record of S was shorter (%s)" % (item, citation(d, f))

def call_stop(d, f=None):
    return 'stop:CALL what is after R(1:2) in its record is used by SUB, whose parameter A is longer, but RETURN left it undefined, as the record of S was shorter (%s)' % citation(d, f)

def answer_stop(d, f=None):
    return ('stop:CALL what is after R(1:2) in its record can be used by "SUB", which is no program of the run, '
            'but RETURN left it undefined, as the record of S was shorter (%s)' % citation(d, f))

def cics_stop(d="IBM", f=None):
    return "stop:LINK R is used, but RETURN left it undefined, as the record of S was shorter (%s)" % citation(d, f)

# id, case, slice, dialect, shape, expected, today, test, ways, note
T = "apps/cobaltite-cli/tests/file_cases.rs::file_cases"
CICS = "crates/cobaltite-interp/tests/cics.rs::undefined_bytes_passed_by_link"
ROWS = []
def R(id, case, sl, d, shape, exp, today, ways, note, test=T):
    ROWS.append((id, case, sl, d, shape, exp, today, test, ways, note))

R("FILES-1332","FILES-1332a","1","MF","varying_into_right","      12.","    12  .","yes yes yes","updated row")
R("FILES-1332","FILES-1332b","1","IBM","varying_into_right","      12.","    12  .","yes yes yes","updated row")
R("FILES-1332","FILES-1332c","1","ISO:1985","varying_into_right","      12.","    12  .","yes yes yes","updated row")
R("FILES-1571","FILES-1571","2","IBM","w2_var_numeric","56          .",invalid("IBM"),"yes yes yes","new row: W2 IBM, rule 1; today stop 3")
R("FILES-1572","FILES-1572","2","IBM","w2_var_right","      56.","    56  .","yes yes yes","new row: W2c IBM, rule 1; today    56  .")
R("FILES-1573","FILES-1573","2","IBM","w2_fixed_numeric","000000002500.",invalid("IBM","00000019"),"yes yes yes","new row: rule 2, first on tie R COMP")
R("FILES-1580","FILES-1580","2","IBM","w2_fixed_refused","refused:"+("A is alphabetic, so it cannot be moved to T, which is numeric: RETURN INTO moves the record as MOVE does; a record with PICTURE X is moved as an integer"),invalid("IBM","61626364"),"yes yes yes","new row: rule 2 MOVE check refuses A PIC A(4) before the run")
R("FILES-1574","FILES-1574a","2","IBM","w1_move_r",ret_stop("R","IBM"),"089273961600\\n98","yes yes yes","W1 IBM; stop at MOVE R TO T")
R("FILES-1574","FILES-1574b","2","ISO:1985","w1_move_r",ret_stop("R","ISO:1985"),"0892739616.00\\n98","yes yes yes","W1 ISO; new stop")
R("FILES-1575","FILES-1575a","2","IBM","w3_move_rn",ret_stop("RN","IBM"),"2 089273961600   \\n4 096005151300","yes yes yes","W3 IBM")
R("FILES-1575","FILES-1575b","2","ISO:1985","w3_move_rn",ret_stop("RN","ISO:1985"),"2 0892739616.00   \\n4 0960051513.00","yes yes yes","W3 ISO")
R("FILES-1576","FILES-1576a","2","IBM","w8_move_rb",ret_stop("RB","IBM"),"2 089273961600\\n4 zz zz","yes yes yes","W8 IBM")
R("FILES-1576","FILES-1576b","2","ISO:1985","w8_move_rb",ret_stop("RB","ISO:1985"),"2 0892739616.00\\n4 zz zz","yes yes yes","W8 ISO")
R("FILES-1577","FILES-1577a","2","IBM","call_beyond",call_stop("IBM"),"56    .","yes yes no","CALL after RETURN, IBM")
R("FILES-1577","FILES-1577b","2","ISO:1985","call_beyond",call_stop("ISO:1985"),"56    .","yes yes no","the same, ISO")
R("FILES-1577","FILES-1577c","2","MF","call_beyond","56    .","56    .","yes yes no","look-alike: MF unchanged")
R("FILES-1578","FILES-1578","2","IBM","cics_beyond",cics_stop("IBM"),"runs Q shows the padded record","yes read n/a","CICS LINK/XCTL; IBM stops", CICS)
R("FILES-1579","FILES-1579a","1","IBM","cut46_right","  0025.","  0025.","yes yes no","cut 4 of 6; IBM unchanged (one description, item size 4)")
R("FILES-1579","FILES-1579b","1","ISO:1985","cut46_right","  0025.","0025  .","yes yes no","cut 4 of 6; ISO changes in slice 1")
R("FILES-1579","FILES-1579c","1","MF","cut46_right","  0025.","0025  .","yes yes no","cut 4 of 6; MF changes in slice 1")
R("FILES-1581","FILES-1581a","2","ISO:1985","w2_var_numeric",invalid("ISO:1985"),invalid("ISO:1985"),"read read read","look-alike: W2-like ISO unchanged (D6; Java '56  ' is not a number)")
R("FILES-1581","FILES-1581b","2","ISO:1985","w2_var_right","    56  .","    56  .","read read read","look-alike: W2c ISO unchanged (D6)")
R("FILES-1581","FILES-1581c","2","MF","w2_var_numeric",invalid("MF"),invalid("MF"),"read read read","look-alike: W2-like MF unchanged (D1(a))")
R("FILES-1581","FILES-1581d","2","MF","w2_var_right","    56  .","    56  .","read read read","look-alike: W2c MF unchanged (D1(a))")
R("FILES-1581","FILES-1581e","2","MF HOSTFD","w2_var_numeric",invalid("MF HOSTFD"),invalid("MF HOSTFD"),"read read read","look-alike: HRCDRHCDIR8S no effect on SORT")
R("FILES-1582","FILES-1582","1","GC","varying_into_right","    12  .","    12  .","read read read","look-alike: cobc 3.2 measured; GC excluded from slice 1")
R("FILES-1583","FILES-1583a","2","IBM","w2b","56          /9999        .","56          /9999        .","read read read","look-alike: W2b group move")
R("FILES-1583","FILES-1583b","2","ISO:1985","w2b","56          /9999        .","56          /9999        .","read read read","look-alike: W2b")
R("FILES-1583","FILES-1583c","2","MF","w2b","56          /9999        .","56          /9999        .","read read read","look-alike: W2b")
R("FILES-1584","FILES-1584a","2","IBM","initialize","told:RETURN-passed","    .","yes yes yes","INITIALIZE passes over the RETURN mark of the FILLER")
R("FILES-1584","FILES-1584b","2","ISO:1985","initialize","told:RETURN-passed","    .","yes yes yes","the same, ISO")
R("FILES-1585","FILES-1585a","2","MF","w1_move_r","089273961600\\n98","089273961600\\n98","read read read","look-alike: W1 MF unchanged")
R("FILES-1585","FILES-1585b","2","MF","w3_move_rn","2 089273961600   \\n4 096005151300","2 089273961600   \\n4 096005151300","read read read","look-alike: W3 MF unchanged")
R("FILES-1585","FILES-1585c","2","MF","w8_move_rb","2 089273961600\\n4 zz zz","2 089273961600\\n4 zz zz","read read read","look-alike: W8 MF unchanged")
R("FILES-1586","FILES-1586","2","IBM","within","[56]2\\n[99]4","[56]2\\n[99]4","read read read","look-alike: W5/W7 use bytes within length")
R("FILES-1587","FILES-1587","2","IBM","one_length","089273961600","089273961600","read read read","look-alike: CHK-174/175/176, one length")
R("FILES-1588","FILES-1588","1","user","rules_missing","refused:"+NEEDS,"runs","no no no","user rule file without files.return-rest-of-area; needs() refuses at RETURN of the several-length SD")
R("FILES-1589","FILES-1589a","2","IBM","override_ibm_kept",ret_stop("RN","IBM"),"2 089273961600   \\n4 096005151300","yes yes yes","rule file extends IBM with files.rest-of-area = kept; page stays p. 444")
R("FILES-1589","FILES-1589b","2","ISO:1985","override_iso_undefined",ret_stop("RN","ISO:1985"),"2 0892739616.00   \\n4 0960051513.00","yes yes yes","rule file extends ISO1985 with files.rest-of-area = undefined; page stays XI-14")
R("FILES-1590","FILES-1590a","1","IBM","gap_numeric","refused:"+GAP,invalid("IBM"),"yes yes yes","D8: several all-alphanumeric descriptions into 9(10)V99")
R("FILES-1590","FILES-1590b","1","ISO:1985","gap_numeric","refused:"+GAP,invalid("ISO:1985"),"yes yes yes","D8: the same, ISO rule 5")
R("FILES-1590","FILES-1590c","1","MF","gap_numeric",invalid("MF"),invalid("MF"),"read read read","look-alike: MF not refused (D1(a), unchanged stop 3)")
R("FILES-1591","FILES-1591a","2","IBM","atend",ret_stop("RN","IBM"),"089273961600","yes yes yes","RETURN AT END keeps the RETURN marks")
R("FILES-1591","FILES-1591b","2","ISO:1985","atend",ret_stop("RN","ISO:1985"),"0892739616.00","yes yes yes","the same, ISO")
R("FILES-1591","FILES-1591c","2","MF","atend","089273961600","089273961600","read read read","look-alike: MF unchanged")
R("FILES-1592","FILES-1592","2","IBM","second","99/4","99/4","read read read","second successful RETURN defines the area again")
R("FILES-1593","FILES-1593","2","MF","cics_beyond","runs Q shows the padded record","runs Q shows the padded record","yes read n/a","MF CICS LINK/XCTL look-alike", CICS)
R("FILES-1594","FILES-1594a","2","IBM","call_answer",answer_stop("IBM"),"56    .","yes yes no","CALL answered by the input description ([[calls]])")
R("FILES-1594","FILES-1594b","2","ISO:1985","call_answer",answer_stop("ISO:1985"),"56    .","yes yes no","the same, ISO")

def is_gc(d): return d == "GC"
def is_mf(d): return d in ("MF", "MF HOSTFD")
def is_ibm(d): return d == "IBM"
def is_iso(d): return d == "ISO:1985"
def rule_value(d, f):
    # value of files.return-rest-of-area (before any control drops the marks)
    if d == "IBM": return "ibm"
    if d == "ISO:1985": return "iso1985"
    if is_mf(d) and f.get("mf_marks"): return "ibm"
    return "none"

def properties(shape):
    p = dict(nrec=1, all_alnum=True, varying=False, smallest=2, size=4, target="none", into=False,
             use_after=False, cics=False, call=False, answer=False, gap=False, full=None, ret2=False, at_end=False)
    if shape == "varying_into_right": p.update(nrec=2, all_alnum=True, varying=True, into=True, target="right8")
    elif shape == "w2_var_numeric": p.update(nrec=2, all_alnum=False, varying=False, into=True, target="numeric", smallest=2, size=4)
    elif shape == "w2_var_right": p.update(nrec=2, all_alnum=False, varying=False, into=True, target="right8", smallest=2, size=4)
    elif shape == "w2_fixed_numeric": p.update(nrec=2, all_alnum=False, varying=False, into=True, target="numeric", smallest=4, size=4)
    elif shape == "w2_fixed_refused": p.update(nrec=2, all_alnum=False, varying=False, into=True, target="numeric", smallest=4, size=4)
    elif shape == "w1_move_r": p.update(nrec=2, all_alnum=False, varying=False, smallest=2, size=4, use_after="R")
    elif shape == "w3_move_rn": p.update(nrec=2, all_alnum=False, varying=True, smallest=2, size=4, use_after="RN")
    elif shape == "w8_move_rb": p.update(nrec=2, all_alnum=False, varying=True, smallest=2, size=4, use_after="RB")
    elif shape == "call_beyond": p.update(nrec=1, all_alnum=True, varying=True, smallest=2, size=6, call=True, use_len=3)
    elif shape == "call_answer": p.update(nrec=1, all_alnum=True, varying=True, smallest=2, size=6, answer=True, use_len=3)
    elif shape == "cics_beyond": p.update(nrec=1, all_alnum=True, varying=True, smallest=2, size=6, cics=True, use_len=3)
    elif shape == "cut46_right": p.update(nrec=1, all_alnum=False, varying=True, smallest=4, size=6, into=True, target="right6", item_size=4)
    elif shape == "w2b": p.update(nrec=2, all_alnum=False, varying=True, smallest=2, size=4, into=True, target="w2b")
    elif shape == "within": p.update(nrec=2, all_alnum=False, varying=True, smallest=2, size=4, use_after="within")
    elif shape == "one_length": p.update(nrec=1, all_alnum=False, varying=False, smallest=4, size=4, use_after="within")
    elif shape == "initialize": p.update(nrec=1, all_alnum=True, varying=True, smallest=2, size=4, initialize=True)
    elif shape == "gap_numeric": p.update(nrec=2, all_alnum=True, varying=False, smallest=2, size=4, into=True, target="numeric", gap=True)
    elif shape == "atend": p.update(nrec=1, all_alnum=True, varying=True, smallest=2, size=4, use_after="RN", at_end=True)
    elif shape == "second": p.update(nrec=1, all_alnum=True, varying=True, smallest=2, size=4, use_after="second", ret2=True)
    elif shape == "override_ibm_kept": p.update(nrec=2, all_alnum=False, varying=True, smallest=2, size=4, use_after="RN")
    elif shape == "override_iso_undefined": p.update(nrec=2, all_alnum=False, varying=True, smallest=2, size=4, use_after="RN")
    elif shape == "rules_missing": p.update(nrec=2, all_alnum=True, varying=True, into=True, target="right8")
    return p

def model(d, shape, sl, flags=None):
    f = flags or {}
    p = properties(shape)
    gc, mf, ibm, iso = is_gc(d), is_mf(d), is_ibm(d), is_iso(d)
    # has_rest per dialect
    by_clause = p["varying"] and not gc
    if ibm: has_rest = True
    elif iso: has_rest = p["smallest"] != p["size"]
    elif gc: has_rest = p["smallest"] != p["size"]
    elif mf: has_rest = p["smallest"] != p["size"] and by_clause
    else: has_rest = p["smallest"] != p["size"]
    w2_like = p["nrec"] > 1 and not p["all_alnum"] and not by_clause
    varying_records = p["varying"] or p["smallest"] != p["size"]
    lr = has_rest and (not gc or f.get("no_gc_exclusion")) and ((not w2_like) or f.get("no_w2_guard_s1"))
    rule1 = sl == 2 and not f.get("no_rule1") and ibm and w2_like and varying_records
    if rule1: lr = True
    # rule 2: IBM only, W2-like fixed, return into
    rule2 = sl == 2 and not f.get("no_rule2") and ibm and w2_like and not varying_records and p["into"]
    # marks
    rr = rule_value(d, f)
    marks = sl == 2 and rr != "none" and p["smallest"] < p["size"] and not gc
    if ibm and f.get("no_ibm_marks"): marks = False
    if iso and f.get("no_iso_marks"): marks = False
    if f.get("ignore_marks_for_gap"): pass
    # refusals before the run (slice 1)
    if shape == "rules_missing":
        if sl >= 1 and not f.get("no_needs"):
            return "refused:" + NEEDS
        return "    12  ." if not lr or sl == 1 else "      12."
    if shape == "gap_numeric":
        # gap refusal applies in IBM/ISO (return_rest ibm/iso1985); control drops it
        if rr in ("ibm", "iso1985") and not f.get("no_gap_refusal"):
            return "refused:" + GAP
        # without the refusal, slice 1 lr would silently cut: 56 -> 000000005600
        if lr and not f.get("no_gap_refusal"):
            return "000000005600"
        return invalid(d)
    # W2-like INTO
    if shape in ("w2_var_numeric", "w2_var_right", "w2_fixed_numeric", "w2_fixed_refused"):
        group_by_clause = by_clause
        group_move = group_by_clause or (rule1 and not f.get("no_rule1"))
        # D6: marks are after INTO; if placed before, the INTO source read meets the marks
        marks_before = marks and f.get("marks_before_into") and not lr
        if marks_before:
            return ret_stop("R", d, f)
        if shape == "w2_fixed_refused":
            if rule2:
                if f.get("rule2_last_tie"):
                    return "000000002500."
                return "refused:" + ("A is alphabetic, so it cannot be moved to T, which is numeric: RETURN INTO moves the record as MOVE does; a record with PICTURE X is moved as an integer")
            return invalid(d, "61626364")
        if shape == "w2_fixed_numeric":
            if rule2:
                if f.get("rule2_last_tie"):
                    return invalid(d, "35362020") if False else invalid(d, "00000019")
                return "000000002500."
            return invalid(d, "00000019")
        if group_move:
            if shape == "w2_var_numeric":
                if ibm and rule1 or (not ibm and lr):
                    return "56          " if not ibm else "56          ."
                return invalid(d)
            return "      56." if (ibm and rule1) else ("      56." if lr else "    56  .")
        if lr:
            if shape == "w2_var_numeric":
                if iso: return "0000000056.00"
                return "000000005600" if not mf else "0000000056.00"
            return "      56." if ibm else "      56."
        if shape == "w2_var_numeric": return invalid(d)
        return "    56  ."
    if shape == "varying_into_right":
        if lr:
            return "      12."
        return "    12  ."
    if shape == "cut46_right":
        if lr: return "  0025."
        if ibm and p["nrec"] == 1: return "  0025."
        return "0025  ."
    if shape == "w2b":
        return "56          /9999        ."
    if shape == "within":
        return "[56]2\\n[99]4"
    if shape == "one_length":
        return "089273961600"
    if shape == "initialize":
        if marks and not f.get("no_pass_over_return"):
            return "told:RETURN-passed"
        if marks and f.get("no_pass_over_return"):
            return ret_stop("R", d, f)
        return "    ."
    if shape == "second":
        if marks and f.get("no_defines_at_return"):
            return ret_stop("R2", d, f)
        return "99/4"
    if shape == "atend":
        if marks:
            return ret_stop("RN", d, f)
        return "089273961600" if not iso else "0892739616.00"
    if shape in ("w1_move_r", "w3_move_rn", "w8_move_rb"):
        item = {"w1_move_r": "R", "w3_move_rn": "RN", "w8_move_rb": "RB"}[shape]
        if marks:
            return ret_stop(item, d, f)
        if shape == "w1_move_r":
            today = "089273961600\\n98" if not iso else "0892739616.00\\n98"
        elif shape == "w3_move_rn":
            today = "2 089273961600   \\n4 096005151300" if not iso else "2 0892739616.00   \\n4 0960051513.00"
        else:
            today = "2 089273961600\\n4 zz zz" if not iso else "2 0892739616.00\\n4 zz zz"
        return today
    if shape == "call_beyond":
        if marks:
            return call_stop(d, f)
        return "56    ."
    if shape == "call_answer":
        if marks:
            return answer_stop(d, f)
        return "56    ."
    if shape == "cics_beyond":
        if marks:
            return cics_stop(d, f)
        return "runs Q shows the padded record"
    if shape in ("override_ibm_kept", "override_iso_undefined"):
        if marks:
            return ret_stop("RN", d, f)
        return "2 089273961600   \\n4 096005151300" if not iso else "2 0892739616.00   \\n4 0960051513.00"
    return "?"

def test_model():
    out = []; bad = 0
    for (id, case, sl, d, shape, exp, today, test, ways, note) in ROWS:
        pred1 = model(d, shape, 1); pred2 = model(d, shape, 2)
        target = pred1 if sl == "1" else pred2
        ok = target == exp
        if not ok: bad += 1
        out.append((id, case, sl, d, exp, today, pred1, pred2, "MATCH" if ok else "DIFFER"))
    return out, bad

def controls():
    out = []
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
        ("drop the gap refusal (D8)", {"no_gap_refusal": True}),
        ("drop the needs ask", {"no_needs": True}),
        ("cite the page by files.rest-of-area", {"citation_by_rest_of_area": True}),
        ("drop the pass_over of RETURN marks", {"no_pass_over_return": True}),
        ("drop defines at a second RETURN", {"no_defines_at_return": True}),
    ]:
        changed = []
        for (id, case, sl, d, shape, exp, today, test, ways, note) in ROWS:
            if model(d, shape, 1 if sl == "1" else 2, flags) != exp:
                changed.append(case)
        out.append((name, changed))
    return out

def write_cases(path):
    hdr = ("# T1263 design cases: rows of design/cases/files.tsv FILES-1332 and FILES-1571..1594 and their cases.\n"
           "# Rows 1571..1594 were added to design/cases/files.tsv by this design (1332 updated); the programs of the rows which name file_cases (1571..1577, 1579, 1580) are in file_cases.txt in the not-yet shape (wrong/read), the rest of the programs and the other tests are added by T1263-3 with the code.\n"
           "# columns: table row id | case id | slice | dialect | shape | expected (design) | test | ways | today | model slice 1 | model slice 2 | note\n")
    lines = [hdr, "row\tcase\tslice\tdialect\tshape\texpected\ttest\tways\ttoday\tmodel1\tmodel2\tnote\n"]
    for (id, case, sl, d, shape, exp, today, test, ways, note) in ROWS:
        lines.append("\t".join([id, case, sl, d, shape, exp, test, ways, today, model(d, shape, 1), model(d, shape, 2), note]) + "\n")
    open(path, "w").write("".join(lines))

def write_log(path):
    res, bad = test_model()
    lines = ["T1263 rule-against-rows.log: the model of design/files.md run over T1263-cases.tsv rows\n",
             "Model: model_rows.py; rows: %d; MATCH %d, DIFFER %d\n" % (len(res), sum(1 for r in res if r[-1] == "MATCH"), bad)]
    for r in res:
        lines.append("%s\t%s\tslice %s\t%s\texpected=%r\ttoday=%r\tmodel1=%r\tmodel2=%r\t%s\n" % r)
    lines.append("\nToday probes: selfcheck/T1263-logs/today-probes.log; today-java.log; study ~/.cobaltite/scratch-moved/T1263/today.txt\n")
    lines.append("\nControls (each dropped condition must make rows DIFFER; program just outside named in T1263-cases.tsv):\n")
    for name, changed in controls():
        lines.append("control %-46s -> DIFFER on: %s\n" % (name, ", ".join(changed) if changed else "NONE (control failed)"))
    open(path, "w").write("".join(lines))
    if bad:
        print("DIFFER rows:", [r for r in res if r[-1] != "MATCH"])
    print("model: %d rows, %d MATCH, %d DIFFER" % (len(res), len(res) - bad, bad))
    for name, changed in controls():
        print("control %-46s: %d rows DIFFER %s" % (name, len(changed), ", ".join(changed)))
    return bad

if __name__ == "__main__":
    here = os.path.dirname(os.path.abspath(__file__))
    write_cases(os.path.join(here, "..", "T1263-cases.tsv"))
    sys.exit(1 if write_log(os.path.join(here, "rule-against-rows.log")) else 0)
