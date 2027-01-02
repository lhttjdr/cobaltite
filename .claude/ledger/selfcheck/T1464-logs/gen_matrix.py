#!/usr/bin/env python3
"""Write selfcheck/T1464-matrix.tsv: the combinations of the T1464 design.
Dimensions: what is used | where it goes | dialect and level | size or state | way (run/compiled/Java/check/lint/graph) | answer."""
import os

LEDGER = "/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1464-matrix.tsv"

rows = []
def add(what, where, dialect, state, way, answer):
    rows.append([what, where, dialect, state, way, answer])

# --- the seconds limit, Micro Focus default (ARITHMETIC"MF", Precision::Forty) ---
for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787 is_exact() (Java t1460 accepts_86400_seconds)", "MF default (Forty)", "literal 86400", way, "STF-466")
add("COMBINED-DATETIME argument-2 86400", "check --for run,compile,java", "MF default", "comb86400.cbl literal 86400", "check", "check_for.rs::functions_in_java_which_were_refused_before_are_translated_pbd1742952181635_lus1742952186621 (0 diagnostics, complete in three ways)")
add("COMBINED-DATETIME argument-2 86400", "lint/flow/semantics", "MF default", "literal 86400", "lint", "none: no rule on function arguments (semantics/types.rs:1822 lists the function as a number only)")
add("COMBINED-DATETIME argument-2 86400", "graph", "MF default", "literal 86400", "graph", "none: no argument rule; graph unchanged (T1460 check_for lint/graph unchanged)")

for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME argument-2 86400.00", "runtime calls.rs:787; written() keeps the scale", "MF default (Forty)", "literal 86400.00", way, "STF-467")
    add("COMBINED-DATETIME argument-2 86400.00", "runtime calls.rs:787; written() keeps the scale", "MF default (Forty)", "item PIC 9(5)V9(2) VALUE 86400.00", way, "STF-468")
    add("COMBINED-DATETIME argument-2 86400 computed", "runtime calls.rs:787", "MF default (Forty)", "86399 + 1", way, "STF-469")
    add("COMBINED-DATETIME order of checks", "runtime calls.rs:784-793 seconds before day", "MF default (Forty)", "day 0, seconds 86400: tells 86400 not 0", way, "STF-470")
    add("COMBINED-DATETIME valid look-alike", "runtime calls.rs:787", "MF default (Forty)", "86399.9999999 accepted, shows BEFORE / 015106986399", way, "STF-471")
    add("COMBINED-DATETIME valid look-alike", "runtime calls.rs:787", "MF default (Forty)", "-0.00 accepted as 0, shows BEFORE / 015106900000", way, "STF-472")
    add("COMBINED-DATETIME valid look-alike", "runtime calls.rs:787", "MF default (Forty)", "remedy 86399 (guide block COMB86399) shows 015106986399", way, "strings_cases.rs::the_guide_on_combined_datetime_86400_pbd1742952181635_trl1742953050894")
    add("COMBINED-DATETIME refused before the change", "runtime calls.rs:787", "MF default (Forty)", "86400.0000001 refused naming it", way, "STF-458 (unchanged)")
    add("COMBINED-DATETIME refused before the change", "runtime calls.rs:787", "MF default (Forty)", "-0.0000001 refused plain form", way, "STF-457 (unchanged)")
    add("COMBINED-DATETIME day of 38 nines (MF-only row)", "runtime calls.rs:790 / functions::date_of_integer", "MF default (Forty)", "MOVE ALL '9' TO A PIC 9(38); tells whole value", way, "STF-460 (unchanged; MF only: GC refuses earlier at MOVE ALL, IBM earlier at A has more than 18 digits)")
    add("COMBINED-DATETIME day A + A of 38 digits", "runtime calls.rs:790; no Decimal", "MF default (Forty)", "A + A 39 digits: generic message", way, "STF-465 (unchanged)")
    add("COMBINED-DATETIME day A / B computed", "runtime calls.rs:790", "MF default (Forty)", "PIC 99 3 / 2: 1.500...0 told at statement", way, "STF-464 (unchanged; java told 1.5)")
for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME day boundary", "runtime calls.rs:790 / functions::date_of_integer", "MF default (Forty)", "day 0, -1, 3067672 refused; 3067671 accepted", way, "STF-453; STF-454; STF-455; STF-461 (unchanged)")
    add("COMBINED-DATETIME day 38 nines probe", "runtime calls.rs:790", "GC", "MOVE ALL '9' TO A PIC 9(38)", way, "none: GC refuses earlier at MOVE ALL '9' (A is a number, which cannot receive this constant), probe selfcheck/T1464-logs/probes.log sday38 gc; row MF-only per T1464-1 review")
    add("COMBINED-DATETIME day 38 nines probe", "runtime calls.rs:790", "IBM", "A PIC 9(38)", way, "none: IBM refuses earlier at lowering not supported: A has more than 18 digits, probe selfcheck/T1464-logs/probes.log sday38 ibm; row MF-only per T1464-1 review")

# --- check/lint/graph for the other values (same lowering and runtime path) ---
for what, state in [("86400.00 literal", "86400.00"), ("scale-2 item", "PIC 9(5)V9(2) VALUE 86400.00"), ("computed 86399 + 1", "86399 + 1"), ("lowering rows", "1.5 and INTDATE LILIAN"), ("accepted look-alikes", "86399.9999999 and -0.00")]:
    add("COMBINED-DATETIME values", "check/lint/graph", "MF default", state, "lint", "none: no argument rule; no diagnostic difference (reader semantics/types.rs:1822)")
    add("COMBINED-DATETIME values", "check/lint/graph", "MF default", state, "graph", "none: no argument rule; graph unchanged (reader)")
add("COMBINED-DATETIME values", "check --for run,compile,java", "MF default", "all values above: invalid value ends the run at the statement, not at lowering", "check", "check_for.rs test named above (comb86400 0 diagnostics, complete)")

# --- ARITHMETIC"VSC2"/"OSVS" and explicit ARITHMETIC"MF" ---
for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787; rules Precision::OsVs (is_limited true, is_exact false)", "MF ARITHMETIC\"VSC2\" at program start", "literal 86400 already refused", way, "STF-473 (unchanged refusal)")
    add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787; rules Precision::OsVs/Limited (is_limited true, is_exact false)", "MF ARITHMETIC\"OSVS\" at program start", "literal 86400 already refused", way, "STF-474 (unchanged refusal)")
for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787", "MF with $SET ARITHMETIC\"MF\" (same rules as default)", "literal 86400", way, "STF-466; probe s86400mf (today accepts 015106986400, after rule refuses by the same predicate)")
add("COMBINED-DATETIME directive after code", "$SET ARITHMETIC mid-program", "MF", "$SET ARITHMETIC\"VSC2\" after first COBOL line", "run", "none: already refused HRCDRHCDIR1A (probe smidvsc2); unchanged")

# --- GnuCOBOL: exact, accepts 86400 ---
add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787 rules.is_exact() true", "GC (Exact)", "(1 86400) = 000001.864", "run", "crates/cobaltite-interp/tests/gnucobol.rs::displaying_more_functions (line 1139, stays green)")
add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787 rules.is_exact() true", "GC (Exact)", "(1 86400) = 000001.864", "compiled", "crates/cobaltite-interp/tests/gnucobol.rs::displaying_more_functions; gnucobol.rs::combined_datetime_in_gnucobol_and_ibm_pbd1742952181635_trl1742953050894 (three ways)")
add("COMBINED-DATETIME argument-2 86400", "Java accepts_86400_seconds() = is_exact() (t1460)", "GC (Exact)", "(1 86400) = 000001.864; item 86400 = 000151069.86400", "Java", "crates/cobaltite-java/tests/gnucobol.rs::combined_datetime_in_gnucobol_and_ibm_pbd1742952181635_trl1742953050894 (GCM1, GCM2)")
add("COMBINED-DATETIME argument-2 86400.00", "runtime calls.rs:787 rules.is_exact() true", "GC (Exact)", "literal/item 86400.00 accepted (0151069.86400)", "run", "probe selfcheck/T1464-logs/probes.log s86400dot00 gc (accepts today and after: is_exact true); none: same Decimal compare as 86400, no new row")
add("COMBINED-DATETIME argument-2 86400.00", "runtime calls.rs:787", "GC (Exact)", "literal/item 86400.00", "compiled", "probe s86400dot00 gc; runtime shared with run (native/src/calls.rs:362-373)")
add("COMBINED-DATETIME argument-2 86400.00", "Java accepts_86400_seconds() = is_exact() (t1460)", "GC (Exact)", "literal/item 86400.00", "Java", "none: same compareTo as 86400 in Functions.java:239-247, is_exact true; no separate GC 86400.00 row, GCM1/GCM2 cover GC 86400")
for rules in ["GC+IBM", "GC+MF", "GC+MVS", "GC+RM", "GC+BS2000", "GC-LP64", "GC-LLP64"]:
    if rules == "GC+IBM":
        add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787 rules.is_exact() true (GC-run.toml arithmetic exact, no override in GC+IBM.toml)", "GC with rules GC," + rules, "literal 86400 = 0000001864", "run", "gnucobol.rs::displaying_more_functions (GC+IBM row); probe selfcheck/T1464-logs/probes.log GC,GC+IBM")
        add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787", "GC with rules GC," + rules, "literal 86400", "compiled", "none: read native/src/calls.rs:362-373 uses the same runtime; run row gnucobol.rs::displaying_more_functions")
        add("COMBINED-DATETIME argument-2 86400", "Java accepts_86400_seconds() = is_exact()", "GC with rules GC," + rules, "literal 86400", "Java", "none: read accepts_86400_seconds()=is_exact() true; no GC+IBM Java test; GC Java test GCM1/GCM2 covers GC")
    else:
        add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787 rules.is_exact() true (GC-run.toml exact, no arithmetic in " + rules + ".toml)", "GC with rules GC," + rules, "literal 86400", "run", "probe selfcheck/T1464-logs/probes.log GC," + rules + " (accepts today); none: no permanent per-rule row, all GC+* keep exact by their files")
        add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787", "GC with rules GC," + rules, "literal 86400", "compiled", "none: read native/src/calls.rs:362-373 calls the same runtime; run probed")
        add("COMBINED-DATETIME argument-2 86400", "Java accepts_86400_seconds() = is_exact()", "GC with rules GC," + rules, "literal 86400", "Java", "none: read is_exact true; no per-rule Java test; GC Java test covers GC")
for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME 86400.0000001 and -0.0000001", "runtime calls.rs:787", "GC (Exact)", "86400.0000001 refused; -0.0000001 refused; 86399.9999999 and -0.00 accepted", way, "probe selfcheck/T1464-logs/probes.log gc (unchanged; same predicate)")

# --- ISO:2014 with --rules ---
for rules, expected in [("GC", "accepts 0151069.86400"), ("MF", "refuses after the change (accepts 015106986400 today, defect); is_exact false"), ("IBM", "refuses 86400 today and after; is_exact false")]:
    for way in ["run", "compiled", "Java"]:
        if rules == "MF":
            ans = "STF-466 (same runtime predicate on MF rules); probe selfcheck/T1464-logs/probes.log iso:2014 --rules MF today"
        else:
            ans = "probe selfcheck/T1464-logs/probes.log iso:2014 --rules " + rules + " (" + expected + "); none: no ISO:2014 test of this rule, rules given decide"
        add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787 rules.is_exact() / Java accepts_86400_seconds", "ISO:2014 with --rules " + rules, "literal 86400", way, ans)

# --- IBM ---
for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME argument-2 86400", "runtime calls.rs:787 is_exact false; Java accepts_86400_seconds false", "IBM (Limited)", "86400 told 86400 is not a valid argument; 86400.00 told 86400.00", way, "crates/cobaltite-java/tests/gnucobol.rs::combined_datetime_in_gnucobol_and_ibm_pbd1742952181635_trl1742953050894 (IBMB1, IBMB3; unchanged)")
    add("COMBINED-DATETIME 86399.9999999 and -0.00", "runtime calls.rs:787", "IBM (Limited)", "accepted, 015106986399 and 015106900000", way, "probe selfcheck/T1464-logs/probes.log ibm (unchanged)")
    add("COMBINED-DATETIME day A / B computed", "runtime", "IBM (Limited)", "PIC 99 3 / 2 -> integer day 1, runs 000000000000000001", way, "probe selfcheck/T1464-logs/probes.log sfracday ibm (look-alike; STF-464 is MF)")
    add("COMBINED-DATETIME day of 38 nines", "ir/functions.rs lowering", "IBM (Limited)", "A PIC 9(38)", way, "none: IBM refuses earlier at lowering not supported: A has more than 18 digits (probe sday38 ibm); row MF-only")
add("COMBINED-DATETIME INTDATE(\"LILIAN\")", "ir/functions.rs:659-661 and IBM options", "IBM", "$SET INTDATE\"LILIAN\"", "run", "none: IBM has no SET directive: not supported: the option INTDATE\"LILIAN\", as the compiler has no SET directive (probe llilian ibm)")

# --- lowering refusals ---
for way in ["run", "compiled", "Java"]:
    add("COMBINED-DATETIME fractional literal day", "ir/functions.rs:656-658", "MF default", "COMBINED-DATETIME(1.5 1) before the run", way, "STF-475")
    add("COMBINED-DATETIME INTDATE LILIAN", "ir/functions.rs:659-661", "MF default", "$SET INTDATE\"LILIAN\" before the run", way, "STF-476")
for way, evidence in [("run", "probe selfcheck/T1464-logs/probes.log lfrac gc / lfrac ibm"), ("compiled", "none: lowering ir/functions.rs:656-658 runs before code generation; read"), ("Java", "none: lowering ir/functions.rs:656-658 runs before translation; java probe on main gave the same message (probes.log lfrac)")]:
    add("COMBINED-DATETIME fractional literal day", "ir/functions.rs:656-658 (no dialect condition)", "GC", "COMBINED-DATETIME(1.5 1) same lowering message", way, evidence)
    add("COMBINED-DATETIME fractional literal day", "ir/functions.rs:656-658 (no dialect condition)", "IBM", "1.5 literal day same lowering message", way, evidence)
for way, evidence in [("run", "probe selfcheck/T1464-logs/probes.log llilian gc / llilian ibm"), ("compiled", "none: read options/intdate: GC has no INTDATE option (options_dump: mf, ibm only), runs as without it; IBM refuses the option at lowering"), ("Java", "none: read same lowering/options path; GC runs as run, IBM refuses the option")]:
    add("COMBINED-DATETIME INTDATE LILIAN", "ir/functions.rs:659-661; options INTDATE", "GC", "$SET INTDATE\"LILIAN\" runs 000000000000151069", way, evidence)
    add("COMBINED-DATETIME INTDATE LILIAN", "ir/functions.rs:659-661; options INTDATE", "IBM", "$SET INTDATE\"LILIAN\" refused as unknown option not supported: the option INTDATE\"LILIAN\", as the compiler has no SET directive", way, evidence)
add("COMBINED-DATETIME arity", "ir/functions.rs", "MF/GC/IBM", "COMBINED-DATETIME(1) needs 2 arguments", "run", "probe selfcheck/T1464-logs/probes.log larity; none: unchanged, no new row asked")

# --- other dialects: function not there ---
for dialect in ["Hitachi", "HITACHI64", "RM/COBOL", "ISO:1985"]:
    add("COMBINED-DATETIME", "grammar Cobol.kg:8878 / ir function list", dialect, "s86400.cbl", "run", "none: dialect does not have the function, refused at lowering as today (selfcheck/T1464-logs/probes.log:282-293; rule-against-rows.log:316-326); unchanged, no row")

# --- docs and checks ---
add("guide section combined-datetime-86400", "docs/using/strings-functions.md en/zh/ja (end of the page, after What runs now)", "MF default", "refusal block COMB86400 (BEFORE + 86400 message) and remedy COMB86399 (015106986399)", "run", "strings_cases.rs::the_guide_on_combined_datetime_86400_pbd1742952181635_trl1742953050894")
add("guide section combined-datetime-86400", "docs/using/strings-functions.md en/zh/ja", "MF default", "both blocks", "compiled", "strings_cases.rs::the_guide_on_combined_datetime_86400_pbd1742952181635_trl1742953050894")
add("guide section combined-datetime-86400", "docs/using/strings-functions.md en/zh/ja", "MF default", "both blocks", "Java", "strings_cases.rs::the_guide_on_combined_datetime_86400_pbd1742952181635_trl1742953050894")
add("other-results row", "docs/using/other-results.md en/zh/ja before More than 30 digits on the way", "MF (run, compiled; ISO:2014 --rules MF)", "argument-2 numerically 86400: before 015106986400, now 86400/86400.00 message, do 86399/015106986399, link #combined-datetime-86400; no code block", "docs", "arithmetic_cases.rs::the_guide_on_other_results (blocks equal in three languages)")
add("compatibility execution row", "docs/dialects/compatibility/execution.md en/zh/ja after line 1946/1365", "MF, GC, IBM", "argument-1 1..3067671; argument-2 0..<86400; 86400/86400.00 refused MF and IBM; GC measured (1 86400)=000001.864; seconds before day; fractional day refused before the run; INTDATE\"LILIAN\" refused before the run in Micro Focus", "docs", "docs_contents; design_cases (pages and links)")
add("compatibility README Java row on t1460 (:1274)", "docs/dialects/compatibility/README.md en/zh/ja", "MF, GC, IBM, others", "MF check, GC measured with (1 86400), IBM half with 86400/86400.00 refused", "docs", "none: no edit; agrees with execution row and T1460 (P8)")
add("template/guide tests destructuring", "strings_cases.rs:391,562; micro_focus.rs:1737; arithmetic_cases.rs:1430; strings_dialects.rs:426", "MF default", "new section at the end of the page (after What runs now); two cobol blocks after the anchor", "docs", "strings_cases.rs::the_guide_on_strings_and_functions_guid_5166b535_hrlhlhpdfc07_hrlhlhpdfc0b_hrlhlhpdf71a; micro_focus.rs::name_of_a_function_is_told_in_the_guide_hrlhlhpdf206; arithmetic_cases.rs::the_guide_on_other_results")
add("three_ways corpus", "apps/cobaltite-cli/tests/three_ways/results.tsv", "all", "no .cbl uses COMBINED-DATETIME (grep 2447 .cbl)", "run/compiled/Java", "none: results.tsv and messages.tsv unchanged; the new guide blocks are not corpus files")

header = "# dimensions: what | where | dialect and level | size or state | way (run / compiled / Java / check / lint / graph) | answer (row id, existing test, probe, or none: reason)"
columns = "what\twhere\tdialect and level\tsize or state\tway\tanswer"
with open(LEDGER, "w", encoding="utf8") as f:
    f.write(header + "\n")
    f.write(columns + "\n")
    for r in rows:
        assert len(r) == 6, r
        f.write("\t".join(r) + "\n")
print("wrote", LEDGER, len(rows), "rows")
