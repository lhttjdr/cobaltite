#!/usr/bin/env python3
"""Generate T1263-matrix.tsv: dimensions then one line per combination, answered by row ids or none with reason."""
out = []
out.append("# dimensions: what is used | where it goes | dialect and level | size or state | way (run / compiled / Java / check / lint / graph / ir) | answer (row id, probe, or none: reason)")
out.append("what\twhere\tdialect and level\tsize or state\tway\tanswer")

def add(what, where, dialect, size, way, answer):
    out.append("\t".join([what, where, dialect, size, way, answer]))

# 1. FILES-1332 RETURN INTO X(8) JUSTIFIED of 2 of 4, RECORD VARYING, slice 1
for d in ["IBM 6.5", "ISO:1985", "MF", "MF HOSTFD", "GC"]:
    for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
        if way == "ir":
            ans = "FILES-1332; describe_files/got_record/return_record/cbl_return_record/CobolSort.whole (design/files.md slice 1)"
        elif way in ("check", "lint", "graph"):
            ans = "none: no new diagnostic; check/lint/graph read no record length (design/files.md)"
        elif d == "GC":
            ans = "FILES-1582 (look-alike, unchanged 12.)" if way != "Java" else "none: Java not tested for GC W4; GC has whole area (cobc 3.2, probe w4 GC)"
        elif d == "MF HOSTFD":
            ans = "FILES-1332 (same as MF; HRCDRHCDIR8S no effect on SORT; today-probes.log)" if way == "run" else "FILES-1332 (same as MF)"
        elif d == "MF" and way == "Java":
            ans = "FILES-1332; MF Java refuses only W1-like two 01s without VARYING (java/src/lib.rs:606); FILES-1332a has VARYING, runs"
        else:
            ans = "FILES-1332"
        add("RETURN INTO X(8) JUSTIFIED of 2 of 4 (RECORD VARYING)", "files", d, "2 of 4, slice 1", way, ans)

# 2. W2-like variable IBM W2/W2c
for shape, row in [("W2 INTO 9(10)V99", "FILES-1571"), ("W2c INTO X(8) JUSTIFIED RIGHT", "FILES-1572")]:
    for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
        if way == "ir":
            ans = row + "; is_group_move rule 1, length_read slice 2, got_record sends cut characters, ReturnMarks"
        elif way in ("check", "lint", "graph"):
            ans = "none: rule 1 group move has no MOVE table check; no diagnostic (design/files.md)"
        else:
            ans = row
        add("RETURN INTO 9(10)V99 / X(8) RIGHT of W2-like IBM variable-length", "files", "IBM 6.5", "2 of 4, slice 2", way, ans)

# 3. W2-like IBM fixed rule 2 and refusal
for what, row in [("rule 2 MOVE of R 9(9) COMP", "FILES-1573"), ("rule 2 MOVE of A PIC A(4) refused", "FILES-1580")]:
    for way in ["run", "compiled", "Java", "check", "lint", "graph", "ir"]:
        if way == "ir":
            ans = row + "; fixed_return_record/largest_record, got_record one, types.rs MOVE check"
        elif way == "check":
            ans = row + (" (check tells the same MOVE table error)" if row == "FILES-1580" else " (no error, MOVE allowed)")
        elif way in ("lint", "graph"):
            ans = "none: lint/graph read no INTO kinds or selected record; no diagnostic"
        else:
            ans = row
        add(what + " after RETURN of fixed W2-like IBM SD (two 01s, 4 bytes)", "files", "IBM 6.5", "4 of 4, slice 2", way, ans)

# 4. W2-like ISO D6 / MF D1(a) look-alikes
for shape, row, d, size in [
    ("W2 INTO 9(10)V99 stops as number", "FILES-1581a", "ISO:1985", "2 of 4, slices 1-2"),
    ("W2c INTO X(8) RIGHT gives spaces", "FILES-1581b", "ISO:1985", "2 of 4, slices 1-2"),
    ("W2 INTO 9(10)V99 stops error 163", "FILES-1581c", "MF", "2 of 4, slices 1-2"),
    ("W2 INTO 9(10)V99 stops error 163", "FILES-1581e", "MF HOSTFD", "2 of 4, slices 1-2"),
    ("W2c INTO X(8) RIGHT gives spaces", "FILES-1581d", "MF", "2 of 4, slices 1-2"),
]:
    for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
        if way == "Java":
            ans = row + (" (ISO Java: '56  ' is not a number)" if d == "ISO:1985" else " (Java MF refuses records with fewer characters than RECORD CONTAINS has in S)")
        elif way in ("check", "lint", "graph"):
            ans = "none: no new diagnostic; behavior unchanged"
        else:
            ans = row
        add(shape, "files", d, size, way, ans)

# 5. W1/W3/W8 RETURN short then MOVE beyond
for shape, row_ibm, row_iso, row_mf in [
    ("W1 SD two 01s RETURN then MOVE R", "FILES-1574a", "FILES-1574b", "FILES-1585a"),
    ("W3 RECORD VARYING RETURN then MOVE RN", "FILES-1575a", "FILES-1575b", "FILES-1585b"),
    ("W8 MERGE VARYING RETURN then MOVE RB", "FILES-1576a", "FILES-1576b", "FILES-1585c"),
]:
    for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
        if way == "ir":
            ans = f"{row_ibm}/{row_iso}/{row_mf}; return_marks, ReturnMarks after Return, left_by, watches"
        elif way in ("check", "lint", "graph"):
            ans = "none: no pre-run diagnostic; the run stops at the use (design/unknown-contents.md)"
        else:
            ans = f"{row_ibm} (IBM), {row_iso} (ISO:1985), {row_mf} (MF unchanged)" if way != "Java" else f"{row_ibm} (IBM), {row_iso} (ISO:1985), {row_mf} (Java MF W1 refuses as before; W3/W8 run)"
        add(shape, "files", "IBM, ISO:1985, MF", "2 of 4, slice 2", way, ans)

# 6. CALL longer parameter after RETURN
for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
    if way == "ir":
        ans = "FILES-1577; return_marks union in reach/check_behind, left_by cause, text_behind"
    elif way in ("check", "lint", "graph"):
        ans = "none: no pre-run diagnostic (Java refuses by its existing shorter-argument rule)"
    elif way == "Java":
        ans = "none: Java refuses at translation: not supported in Java: CALL with R, which is shorter than A (existing limit, FILES-1577 note)"
    else:
        ans = "FILES-1577a/b/c"
    add("CALL SUB USING R(1:2) with 6-byte parameter after RETURN of 3-byte record", "files/CALL", "IBM, ISO:1985, MF", "3 of 6, slice 2", way, ans)

# 7. CICS COMMAREA after RETURN
for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
    if way == "Java":
        ans = "n/a: Java does not translate CICS"
    elif way in ("check", "lint", "graph"):
        ans = "none: CICS is not checked for marks before the run"
    else:
        ans = "FILES-1578 (cics.rs::undefined_bytes_passed_by_link; compile.rs fixture undefined-return-link-ibm.cbl)"
    add("EXEC CICS LINK PROGRAM(Q) COMMAREA(R) after RETURN of 3 of 6", "files/CICS", "IBM 6.5", "3 of 6, slice 2", way, ans)

# 8. cut 4 of 6 (FILES-1579, FILES-264)
for d in ["IBM 6.5", "ISO:1985", "MF"]:
    for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
        if way == "Java":
            ans = "none: Java refuses RECORD CONTAINS with more characters than in the records of S (existing FILES-264 limit)"
        elif way in ("check", "lint", "graph"):
            ans = "none: no diagnostic; behavior changes at run in ISO/MF"
        else:
            ans = "FILES-1579" + (" (IBM already 0025.)" if d == "IBM 6.5" else " (slice 1 cuts 4 of 6)")
        add("RETURN INTO X(6) JUSTIFIED RIGHT of 4 of 6", "files", d, "4 of 6, slice 1", way, ans)

# 9. W2b look-alike
for d in ["IBM 6.5", "ISO:1985", "MF"]:
    for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
        ans = "FILES-1583" if way in ("run", "compiled", "Java") else "none: no diagnostic"
        add("RETURN INTO 9(10)V99 of W2b (RECORD VARYING group move)", "files", d, "2 of 4 and 4 of 4, slices 1-2", way, ans)

# 10. One length and within-length look-alikes
for what, rows, d, size in [
    ("one-length SD RETURN AT END and full return", "CHK-174, CHK-175, CHK-176", "IBM 6.5", "4 of 4 or 6 of 6 (one length)"),
    ("SORT fills one-length SD with spaces (RETURN INTO)", "FILES-1113, FILES-1290, FILES-1093, FILES-305, FILES-1272a/b/c", "IBM, ISO:1985, MF", "full record (one length)"),
    ("RETURN INTO of an item in the record (URR061 unguaranteed)", "FILES-546", "IBM 6.5", "8 of 8"),
    ("RETURN then use only bytes within length", "FILES-1586 (W5/W7/W6)", "IBM, ISO:1985, MF", "2 of 4 / 4 of 4"),
]:
    for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
        ans = rows if way in ("run", "compiled", "Java") else "none: no diagnostic change"
        add(what, "files", d, size + ", slices 1-2", way, ans)

# 11. rules and language fields
for way in ["run", "compiled", "Java", "check", "lint", "graph", "ir"]:
    ans = "FILES-1571..1580, FILES-1588, FILES-1589; files.return-rest-of-area values ibm (IBM; citation p. 444), iso1985 (ISO; XI-14), none (MF, GC) with the citation in the value; SELDOM_NEEDED Some(ReturnRest::None) but needs() asked at RETURN of a several-length SD (FILES-1588); not in FILE_RULES (design/files.md:559-561, semantic-rules)"
    if way in ("check", "lint", "graph"):
        ans = "none: no rule/diagnostic surfaces in check/lint/graph; the rule changes run behavior only (the needs refusal is at lowering)"
    add("files.return-rest-of-area values ibm/iso1985/none and needs", "rules", "IBM, ISO1985, MF, GC; user rule file without the key", "rule value / missing key", way, ans)

# 12. READ unchanged
for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
    ans = "none: READ marks keep files.rest-of-area = undefined and tracks (design/files.md); existing READ rows stay"
    add("READ of a shorter record (unchanged boundary)", "files", "IBM, ISO:1985 kept, GC kept, MF HOSTFD", "read of 2 of 6", way, ans)

# 13. D7 non-Own sort SD
for way in ["run", "compiled", "Java", "ir", "check"]:
    add("RETURN of a non-Own sort SD (GLOBAL/EXTERNAL)", "files", "IBM 6.5, ISO:1985, MF, GC", "none: no program can describe it", way,
        "none: SD has no EXTERNAL/GLOBAL clause (Cobol.kg:2567), 01 EXTERNAL refused (EXTERNAL here), GLOBAL FD not for SORT (today-probes.log D7); D7 unreachable")

# 14. Java areas/tracks/set_record details
for way in ["run", "compiled", "Java"]:
    ans = "FILES-1574a/b, FILES-1575a/b, FILES-1576a/b, FILES-1571/1572" if way == "Java" else "n/a for Java files; see Java rows"
    add("Java tracks_file/find_areas/storage_behind/returnTo after INTO", "java.areas/java.runtime", "IBM, ISO:1985", "several lengths", way, ans)

# 15. rule file without the key (FILES-1588)
for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
    if way == "ir":
        ans = "FILES-1588; return_statement needs(\"run.files.return-rest-of-area\") where a RETURN of a several-length SD occurs"
    elif way in ("check", "lint", "graph"):
        ans = "none: no diagnostic of check/lint/graph; the refusal is at lowering in run/compiled/Java"
    else:
        ans = "FILES-1588 (refused before the run: it is not known how user executes this: there is no rule for run.files.return-rest-of-area)"
    add("user rule file without files.return-rest-of-area", "rules/file section", "user rule file, syntax IBM", "several-length SD RETURN", way, ans)

# 16. override of files.rest-of-area (FILES-1589)
for d, row in [("IBM, rule file extends IBM with rest-of-area kept", "FILES-1589a"), ("ISO:1985, rule file extends ISO1985 with rest-of-area undefined", "FILES-1589b")]:
    for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
        ans = row if way in ("run", "compiled", "Java") else "none: no new diagnostic"
        add("RETURN marks with files.rest-of-area overridden", "rules/file section", d, "2 of 4, slice 2", way, ans)

# 17. gap of p. 444 (FILES-1590)
for d, row in [("IBM 6.5", "FILES-1590a"), ("ISO:1985", "FILES-1590b"), ("MF", "FILES-1590c (look-alike, unchanged)")]:
    for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
        if way == "ir":
            ans = row.split(' ')[0] + "; got_record refuses the gap in IBM/ISO (return_rest ibm/iso1985); MF unchanged"
        elif way in ("check", "lint", "graph"):
            ans = "none: no check/lint/graph diagnostic; lowering refusal (IBM/ISO) or unchanged (MF)"
        else:
            ans = row
        add("RETURN INTO 9(10)V99 of several all-alphanumeric record descriptions", "files", d, "2 of 4, slice 1", way, ans)

# 18. RETURN AT END, second RETURN, INITIALIZE passed over
for what, d, row, size in [
    ("RETURN short then RETURN AT END then use", "IBM 6.5", "FILES-1591a", "2 of 4, slice 2"),
    ("RETURN short then RETURN AT END then use", "ISO:1985", "FILES-1591b", "2 of 4, slice 2"),
    ("RETURN short then RETURN AT END then use", "MF", "FILES-1591c", "2 of 4, slice 2 (unchanged)"),
    ("second successful RETURN (short then full; reverse)", "IBM, ISO:1985", "FILES-1592", "4 of 4, slice 2"),
    ("INITIALIZE passed over a RETURN mark then DISPLAY", "IBM 6.5", "FILES-1584a", "2 of 4, slice 2"),
    ("INITIALIZE passed over a RETURN mark then DISPLAY", "ISO:1985", "FILES-1584b", "2 of 4, slice 2"),
]:
    for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
        if way == "ir":
            ans = row + "; ReturnMarks, Return defines the area, pass_over PassedBy::Return, passed_text"
        elif way in ("check", "lint", "graph"):
            ans = "none: no diagnostic; run-time same/stop/tell"
        else:
            ans = row
        add(what, "files", d, size, way, ans)

# 19. MF CICS look-alike and CALL answered by the description
for way in ["run", "compiled", "Java", "check", "lint", "graph"]:
    if way == "Java":
        ans = "n/a: Java does not translate CICS"
    elif way in ("check", "lint", "graph"):
        ans = "none: CICS is not checked for marks before the run"
    else:
        ans = "FILES-1593 (MF goes on, Q shows the padded record; cics.rs::undefined_bytes_passed_by_link MF case)"
    add("EXEC CICS LINK COMMAREA after RETURN (MF look-alike)", "files/CICS", "MF", "3 of 6, slice 2", way, ans)
for d, row in [("IBM 6.5", "FILES-1594a"), ("ISO:1985", "FILES-1594b")]:
    for way in ["run", "compiled", "Java", "ir", "check", "lint", "graph"]:
        if way == "Java":
            ans = "none: Java takes no description [[calls]] (as UKC-112)"
        elif way == "ir":
            ans = row + "; check_behind_answered / text_answered with Left::Return"
        elif way in ("check", "lint", "graph"):
            ans = "none: no pre-run diagnostic"
        else:
            ans = row + " (compile fixture undefined-return-call-answer-ibm.cbl)"
        add("CALL answered by [[calls]] after RETURN of a short record", "files/CALL", d, "3 of 6, slice 2", way, ans)

open("../T1263-matrix.tsv", "w").write("\n".join(out) + "\n")
print("matrix rows:", len(out) - 2)
