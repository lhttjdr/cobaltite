#!/usr/bin/env python3
"""Write selfcheck/T1461-matrix.tsv: the combinations of the T1461 design, slice 1 (0..34).
Dimensions: what is used | where it goes | dialect and level | size or state | way (run / compiled / Java / check / lint / graph / ir) | answer."""
LEDGER = "/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1461-matrix.tsv"
rows = []
def add(what, where, dialect, state, way, answer):
    rows.append([what, where, dialect, state, way, answer])

# --- planned rows STF-477..498, each in the ways its row claims ---
cases = [
 ("STF-477", "FACTORIAL(29) in PIC 9(38)", "runtime calls.rs number_function_of Forty branch", "MF default (Precision::Forty)", "literal 29", ["run", "compiled", "Java"]),
 ("STF-478", "FACTORIAL(30) in PIC 9(38)", "runtime calls.rs number_function_of Forty branch", "MF default (Precision::Forty)", "literal 30", ["run", "compiled", "Java"]),
 ("STF-479", "FACTORIAL(31) in PIC 9(38)", "runtime calls.rs number_function_of Forty branch", "MF default (Precision::Forty)", "literal 31", ["run", "compiled", "Java"]),
 ("STF-480", "FACTORIAL(32) in PIC 9(38)", "runtime calls.rs number_function_of Forty branch", "MF default (Precision::Forty)", "literal 32", ["run", "compiled", "Java"]),
 ("STF-481", "FACTORIAL(33) in PIC 9(38)", "runtime calls.rs number_function_of Forty branch", "MF default (Precision::Forty)", "literal 33", ["run", "compiled", "Java"]),
 ("STF-482", "FACTORIAL(34) / 10 in PIC 9(38)", "runtime calls.rs Forty branch; Java Functions.mfFactorial + fortyQuotient", "MF default (Precision::Forty)", "34! 39 digits > i128, / 10 gives 38 digits", ["run", "compiled", "Java"]),
 ("STF-483", "FACTORIAL(34) compared with A * 10", "runtime compare in Forty; Java BigDecimal.compareTo", "MF default (Precision::Forty)", "IF FACTORIAL(34) = A * 10 (A PIC 9(38))", ["run", "compiled", "Java"]),
 ("STF-484", "FACTORIAL(34) into PIC 9(38) by COMPUTE without ON SIZE ERROR", "runtime put_result; Java Cobol.undefined with max u128::MAX", "MF default (Precision::Forty)", "size error undefined refusal", ["run", "compiled", "Java"]),
 ("STF-485", "FACTORIAL(34) into PIC 9(38) by MOVE", "runtime MOVE CUT; Java Cobol.truncate with max u128::MAX", "MF default (Precision::Forty)", "MOVE truncates leading digit silently", ["run", "compiled", "Java"]),
 ("STF-486", "FACTORIAL(34) into PIC 9(38) by COMPUTE ON SIZE ERROR", "runtime put_result ON SIZE ERROR branch; Java Cobol.fits", "MF default (Precision::Forty)", "target unchanged, ON SIZE ERROR phrase", ["run", "compiled", "Java"]),
 ("STF-487", "FACTORIAL(35) refused in slice 1", "runtime calls.rs Forty branch factorial_forty None -> invalid_argument", "MF default (Precision::Forty)", "35 is not a valid argument (temporary until the later slice)", ["run", "compiled", "Java"]),
 ("STF-488", "FACTORIAL(A / B) computed fractional (7 / 2)", "runtime integer(0) None -> invalid_argument; Java mfFactorial fraction check", "MF default (Precision::Forty)", "3.5 written with 37 decimals (java told 3.5)", ["run", "compiled", "Java"]),
 ("STF-489", "FACTORIAL(1 / 10000000) tiny computed fraction", "same; Java toPlainString", "MF default (Precision::Forty)", "plain 0.0000001... (java told 0.0000001)", ["run", "compiled", "Java"]),
 ("STF-490", "FACTORIAL(19-digit item) named whole", "runtime invalid_argument; Java mfFactorial i128 fits", "MF default (Precision::Forty)", "1234567890123456789 is not a valid argument", ["run", "compiled", "Java"]),
 ("STF-491", "FACTORIAL(38-digit item) named whole", "runtime invalid_argument; Java mfFactorial i128 fits", "MF default (Precision::Forty)", "38 nines is not a valid argument", ["run", "compiled", "Java"]),
 ("STF-492", "FACTORIAL(A * 10) = 10^38 (39 digits within i128) named whole", "runtime invalid_argument; Java mfFactorial i128 fits", "MF default (Precision::Forty)", "1000...0 (39 digits) is not a valid argument", ["run", "compiled", "Java"]),
 ("STF-493", "FACTORIAL(FACTORIAL(34)) argument beyond i128: generic", "runtime invalid_argument None -> generic; Java mfFactorial outside i128", "MF default (Precision::Forty)", "an argument of the function is not valid", ["run", "compiled", "Java"]),
 ("STF-494", "FACTORIAL(2.5) literal refused before the run", "ir functions.rs:629 integers(1) shape check", "MF default (Precision::Forty)", "FACTORIAL needs integers", ["run", "compiled", "Java"]),
 ("STF-495", "ARITHMETIC\"ROCKET\" FACTORIAL(34) / 10", "runtime calls.rs Forty branch (same Precision::Forty rules)", "MF ARITHMETIC\"ROCKET\"", "same as STF-482", ["run", "compiled", "Java"]),
 ("STF-496", "ARITHMETIC\"VSC2\" FACTORIAL(29) refused as before", "runtime functions::factorial(29, 30) None; Java date()/Cobol.factorial unchanged", "MF ARITHMETIC\"VSC2\" (Precision::Limited)", "29 is not a valid argument (java told there is no room)", ["run", "compiled", "Java"]),
 ("STF-497", "FACTORIAL(34) as a subscript (Decimal context)", "interp evaluate -> Forty::decimal None; Java Cobol.occurrence", "MF default (Precision::Forty)", "a number has more than 38 digits (java told subscript message)", ["run", "compiled", "Java"]),
 ("STF-498", "FACTORIAL of an item, qualified, REDEFINES, table element, computed", "runtime value_of item -> Forty; Java item big()", "MF default (Precision::Forty)", "29 and 30 values in five moves/computes", ["run", "compiled", "Java"]),
]
for cid, what, where, dialect, state, ways in cases:
    for way in ways:
        answer = cid
        if cid == "STF-488" and way == "Java":
            answer = cid + " (--- told java 3.5 is not a valid argument of the function)"
        if cid == "STF-489" and way == "Java":
            answer = cid + " (--- told java 0.0000001 is not a valid argument of the function)"
        if cid == "STF-496" and way == "Java":
            answer = cid + " (unchanged: there is no room for the factorial of 29)"
        if cid == "STF-497" and way == "Java":
            answer = cid + " (--- told java a subscript of T is 2952...000, and has to be from 1 to 3)"
        add(what, where, dialect, state, way, answer)

# --- unchanged rows and neighbours ---
for way in ["run", "compiled", "Java"]:
    add("FACTORIAL(0), (5), (19) in PIC 9(18)", "runtime calls.rs Forty branch", "MF default", "unchanged values", way, "STF-139 (unchanged)")
    add("FACTORIAL(28) in PIC 9(38)", "runtime calls.rs Forty branch", "MF default", "unchanged value 00000000304888344611713860501504000000", way, "STF-139 family; probe selfcheck/T1461-logs/design-probes.log FACTORIAL(28); study probes.log")
    add("FACTORIAL(-1)", "runtime calls.rs Forty branch invalid_argument; Java mfFactorial sign", "MF default", "java message now run's", way, "STF-179 (run/compiled unchanged; java told java removed)")
    add("FACTORIAL(COMP-2 item 5.6)", "ir UAR001 rule unchanged", "MF default", "unsettled UAR001 (not this rule)", way, "STF-265 (unchanged)")
    add("FACTORIAL of item PIC 9(38) VALUE 20, 29 today", "runtime value_of item", "MF default", "item path", way, "STF-498 (item); probe FACTORIAL(20) value 24329020081766400000 in study probes.log")
    add("FACTORIAL(29..34) as ARITHMETIC\"ISO2002\"/\"ANSI\"", "runtime calls.rs Forty branch (same Precision::Forty)", "MF ARITHMETIC ISO2002/ANSI", "same as default", way, "STF-477..482 rule; MF.toml:395-405; probe today d_iso2002/d_ansi refuse 29 like d_mf")

# --- check, lint, analyze (graph), ir ---
for what, state in [
    ("FACTORIAL(34) / 10 (STF-482)", "34!/10 in PIC 9(38)"),
    ("FACTORIAL(34) COMPUTE without ON SIZE ERROR (STF-484)", "size error undefined at run, no lowering diagnostic"),
    ("FACTORIAL(34) ON SIZE ERROR (STF-486)", "ON SIZE ERROR branch"),
    ("FACTORIAL(2.5) (STF-494)", "lowering refusal FACTORIAL needs integers"),
    ("FACTORIAL(A / B) (STF-488)", "fractional computed argument"),
    ("ARITHMETIC\"ROCKET\"/\"VSC2\" rows (STF-495, STF-496)", "$set arithmetic"),
]:
    add(what, "check --for run,compile,java", "MF default", state, "check",
        "check_for.rs::factorial_34_is_complete_in_three_ways_wsq1742952182721_pzm1742953020927 (new test; probe today on f34d/sf498: 0 diagnostics, complete in 3 ways; STF-494 is a lowering refusal so reports refused_by all three)")
    add(what, "lint (cobaltite-lint; no rule on function arguments or bounds)", "MF default", state, "lint",
        "none: no rule reads a function bound or argument (grep Factorial in cobaltite-lint, cobaltite-semantics: only the name table types.rs:1823); probe today f34d: SCP001 only")
    add(what, "analyze graph export (cobaltite-graph)", "MF default", state, "graph",
        "none: no Factorial or form rule in cobaltite-graph; analyze output unchanged by this rule (read; control-flow/data-flow unchanged)")
for what, dialect, state, answer in [
    ("FACTORIAL(34) / 10", "MF default", "Factorial[39.0](34)", "directive_cases.rs::factorial_form_is_39_at_forty_wsq1742952182721_pzm1742953020927 (new CLI ir test); today probe shows Factorial[30.0]"),
    ("FACTORIAL(20) in PIC 9(18)", "GC default (Precision::Exact)", "Factorial[30.0](20)", "same new ir test (GC stays 30); today probe selfcheck/T1461-logs/design-probes.log"),
    ("FACTORIAL(20) in PIC 9(18)", "IBM default (Precision::Limited)", "Factorial[30.0](20)", "same new ir test (IBM stays 30); today probe"),
    ("FACTORIAL(29) in PIC 9(31)", "IBM CBL ARITH(EXTEND) (Precision::Limited31)", "Factorial[31.0](29)", "same new ir test (IBM EXTEND stays 31); today probe"),
    ("FACTORIAL(29) in PIC 9(31)", "MF ARITHMETIC\"ENTCOBOL\" (Precision::Limited31)", "Factorial[31.0](29)", "none: same non-Forty path as IBM EXTEND; probe today shows Factorial[31.0]; no new test row (D2 keeps MF non-Forty unchanged)"),
    ("FACTORIAL(29) in PIC 9(18)", "MF ARITHMETIC\"VSC2\"/\"OSVS\" (Precision::Limited/OsVs)", "Factorial[30.0](29)", "STF-496 (VSC2); probe today ir"),
]:
    add("IR form of FACTORIAL", "crates/cobaltite-ir/src/functions.rs:634; ir command show.rs:535", dialect, state, "ir", answer)

# --- dialects and levels (D2: unchanged outside Precision::Forty) ---
for way in ["run", "compiled", "Java"]:
    add("FACTORIAL(28) and (29)", "runtime functions::factorial(28/29, 30); Java Cobol.factorial", "GC (Precision::Exact)", "28 works, 29 refused; Java 29 there is no room", way,
        "crates/cobaltite-interp/tests/gnucobol.rs::displaying_functions (FACTORIAL(25), unchanged); Java guard crates/cobaltite-java/tests/gnucobol.rs::factorial_stays_cobol_factorial_in_gnucobol_and_ibm_wsq1742952182721 (new: contains Cobol.factorial, not mfFactorial); probe today")
    add("FACTORIAL(28) and (29)", "runtime functions::factorial(28/29, 30); Java Cobol.factorial", "IBM default (Precision::Limited)", "28 works, 29 refused; Java 29 there is no room", way,
        "same Java GC/IBM guard test; probe today")
    add("FACTORIAL(29) and (30)", "runtime functions::factorial(29, 31) allowed, 30 refused", "IBM CBL ARITH(EXTEND) (Precision::Limited31)", "29 works 8841761993739701954543616000000, 30 refused", way,
        "crates/cobaltite-interp/tests/options.rs:92 ibm_digits (29 stays); Java EXTEND refused unchanged (study); probe today")
    add("FACTORIAL(29) and (30)", "runtime functions::factorial(29, 31) allowed, 30 refused", "MF ARITHMETIC\"ENTCOBOL\"/\"OS390\" (Precision::Limited31)", "29 works, 30 refused as today", way,
        "probe today d_entcobol: 29 value, 30 refused; non-Forty gate keeps it (MF.toml:412)")
    add("FACTORIAL(29)", "runtime calls.rs Forty branch gated on Precision::Forty", "MF ARITHMETIC\"VSC2\" (Limited) / \"OSVS\" (OsVs)", "29 refused as today", way,
        "STF-496 (VSC2); probe today d_osvs refuses 29; MF.toml:408,416")
    add("FACTORIAL(29)", "rules of the run file decide Precision", "ISO:2014 with --rules MF / GC / IBM", "MF rules Forty (new), GC Exact / IBM Limited (unchanged)", way,
        "none: no ISO:2014 row; rules file decides as probed today for d_mf/d_iso2002/d_ansi; read rules run.rs:1191")
    add("FACTORIAL(25)", "runtime functions::factorial unchanged", "RM/COBOL and other dialects with FACTORIAL", "RM bound unchanged; dialects without the function refuse at lowering", way,
        "none: unchanged; no page of this task; grep intrinsics.rs:88,222,324,417,442 and dialect tables")

# --- argument and store forms (cases.md) ---
for what, where, dialect, state, way, answer in [
    ("FACTORIAL of a group", "ir number_value / semantics class", "MF default", "group is no number", "run", "none: refused before as not a number; unchanged; probe today"),
    ("FACTORIAL of a reference-modified item", "semantics class of the part", "MF default", "alphanumeric part", "run", "none: not a number, unchanged; probe today"),
    ("FACTORIAL of a level 78 constant", "semantics constant Decimal", "MF default", "same as literal", "run", "STF-477 family (literal path); none: level 78 is lowered to its number literal; read"),
    ("FACTORIAL of a LINKAGE item / item of a contained program / DECLARE", "runtime number_function_of N::Forty", "MF default", "item value path", "run", "STF-498 (item value); none: section or scope changes only value_of, the Forty branch reads N::Forty; no new rule; read"),
    ("FACTORIAL in fixed format", "parser/lowering unchanged", "MF fixed", "same program as STF-498", "run", "none: free format STF rows and fixed apps/cobaltite-cli/tests/compile/functions.cbl (FACTORIAL(I+3), (I-3) unchanged); grammar untouched"),
    ("FACTORIAL of a copybook item", "copybook preprocessing", "MF default", "same item path", "run", "none: preprocessing unchanged; item path STF-498"),
    ("FACTORIAL(34) MOVE into numeric-edited PIC Z(38)9", "edit.rs:259 postcondition", "MF default", "39-digit value > i128", "run", "none: pre-existing fault reachable with SUM(A A) today (recorded separately); not this rule"),
    ("FACTORIAL(34) in a subscript (35!/37!/42! of later slice)", "interp evaluate / Java occurrence", "MF default", "Decimal context of 39 digits", "run", "STF-497 (34!); later slice rows for 35!.. witness for Java difference already today with 28! * 10^9"),
    ("FACTORIAL(34) DISPLAY", "ir statements.rs:1656 can_show_number", "MF default", "refused before the run", "run", "none: unchanged refusal not supported: DISPLAY of a function which gives a number, for IBM and Micro Focus; probe today disp.cbl"),
]:
    add(what, where, dialect, state, way, answer)

# --- compiler direct and Java notes ---
for way in ["run", "compiled", "Java"]:
    add("FACTORIAL(34) with ON SIZE ERROR", "store path differs from COMPUTE without phrase", "MF default", "STF-486", way, "STF-486")
    add("FACTORIAL(34) MOVE", "store path CUT differs from COMPUTE", "MF default", "STF-485", way, "STF-485")
    add("FACTORIAL(34) into PIC 9(18) with COMPUTE", "runtime put_result size error", "MF default", "size error undefined (value > 18 digits)", way, "none: same size-error rule as STF-484; probe study mv39 formula; no row")

# --- write ---
with open(LEDGER, "w") as f:
    f.write("# dimensions: what is used | where it goes | dialect and level | size or state | way (run / compiled / Java / check / lint / graph / ir) | answer (row id, test, probe, or none: reason)\n")
    f.write("what\twhere\tdialect and level\tsize or state\tway\tanswer\n")
    for r in rows:
        f.write("\t".join(r) + "\n")
print("rows", len(rows), "written", LEDGER)
