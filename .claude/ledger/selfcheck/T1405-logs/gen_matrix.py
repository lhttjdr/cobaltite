#!/usr/bin/env python3
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS
OUT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1405-matrix.tsv"))
def feat(i):
    if i.startswith("MDR-7") and int(i.split("-")[1]) <= 747: return "ARITH directive"
    if i.startswith("MDR-"): return "five JAVA-* directives: VC-9.0 guard, grammar guard"
    if i.startswith("MUF-"): return "CONTENT-OF bare in an argument of a function of the user"
    if i.startswith("STF-50") or i == "STF-510": return "UUID4 / CONTENT-OF"
    if i in ("STF-499","STF-500","STF-501","STF-502","STF-503","STF-504"): return "UUID4"
    if i.startswith("STF-5") and int(i.split("-")[1]) <= 527: return "CONTENT-OF general function"
    if i.startswith("STF-5"): return "comma between two digits in an argument"
    return ""
rows = []
for r in ROWS:
    f = ("UUID4" if r["id"] in ("STF-499","STF-500","STF-501","STF-502","STF-503","STF-504") else
         "CONTENT-OF function" if 505 <= int(r["id"].split("-")[1]) <= 527 and r["id"].startswith("STF-") else
         "comma in argument" if r["id"].startswith("STF-5") else
         "CONTENT-OF bare in user function" if r["id"].startswith("MUF-") else
         "ARITH" if r["id"].startswith("MDR-7") and int(r["id"].split("-")[1]) <= 747 else
         "Java directive guard")
    where = {
      "ARITH": "options/mf.rs, options/settings.rs (Effect::ArithmeticExtend), directives/MF.toml, lower.rs/operands.rs",
      "Java directive guard": "directives/MF.toml five entries, kg/Directives.kg:100-101, options/mf.rs missing_at_level",
      "UUID4": "ir/functions.rs -> runtime calls.rs TextFunction::Uuid4 + functions::uuid4; interp/native/LLVM; Java functions.rs + Cobol.uuid4",
      "CONTENT-OF function": "ir/functions.rs content_of -> TextCall/NumberCall ContentOf; runtime calls.rs; Java functions.rs",
      "CONTENT-OF bare in user function": "semantics/user_functions.rs argument() Way::Content; ir/activations.rs fill_argument; ir/functions.rs content_of",
      "comma in argument": "base.rs commaSeparatesDigits (innermost argument|subscript); decimal_comma.rs; CobolPreprocessing.kg comments",
    }[f]
    for way in ("run", "compiled", "Java"):
        ans = r["id"]
        if way == "Java" and r["id"].startswith("MUF-"):
            ans = r["id"] + " (java: no — Java refuses a source with a function of the user)"
        rows.append((f, where, r["dialect"] + (" with --rules " + r["rules"] if r["rules"] else ""), r["state"] + " / " + r["kind"], way, ans))
# extra combinations not rows
extra = [
 ("ARITH", "DIALECT\"ENTCOBOL\" list sets ARITHMETIC\"ENTCOBOL\" at its place (order before ARITH)", "MF:VC-9.0", "MDR-739..742", "check", "none: check --for does not run the code of the ARITH directive; the directive is lowered before run, compiled and Java alike; options dump pins the outcome"),
 ("ARITH", "directive in $SET", "MF:VC-8.0..VC-12.0", "COMPAT/EXTEND forms, NO, bare, other value", "lint", "none: lint has no rule on directives; the message is the run refusal (MDR-731..747); bare ARITH was uncertain in check today (study pool2.log) and is a sure directive refusal after the form is added"),
 ("ARITH", "directive in $SET", "MF:VC-9.0", "38/39 digits, 18/19 digits, 18-digit literal", "graph", "none: graph reads a program whose directives are accepted; no item limit rule in graph; MDR-731, 733, 734 run"),
 ("ARITH", "directives/MF.toml release key", "MF:VC-3.0 and VC-4.0", "page not here; table has since.\"VC-3.0\" kept", "run", "none: decided in design (no page here contradicts the table); rows start at VC-8.0 (MDR-747) and VC-12.0 (MDR-746) and VC-9.0 (MDR-731..)"),
 ("UUID4", "ir/functions.rs count(0) + part_of_result", "MF:VC-8.0..VC-12.0, IBM:6.1/6.4", "36 chars, version 4, hyphens, two calls", "run/compiled/Java", "STF-499..504, MDR? none"),
 ("UUID4", "check --for run,compile,java", "MF:VC-9.0", "STF-499 program", "check", "none: today one diagnostic run.program.not-executable (pool2.log uuid4-check-json); after the arm 0 diagnostics and complete in the three ways (test:cli:check_for planned)"),
 ("UUID4", "lint and graph", "MF:VC-9.0", "STF-499 program", "lint/graph", "none: lint and graph have no rule on intrinsic functions (grep UUID4 in cobaltite-lint/graph empty)"),
 ("UUID4", "other dialects", "GC, ISO, RM, ACU, ILE, Tandem, Fujitsu", "UUID4 not in their function tables", "run", "none: refused as any other function of the user by the rule table (intrinsics.rs OF_* unchanged)"),
 ("CONTENT-OF function", "argument classes", "MF:VC-9.0", "alphabetic, alphanumeric, group, integer, numeric, COMP-3, COMP-5, literal, subscripted, reference-modified, expression, function result", "run/compiled/Java", "STF-510..518, STF-522"),
 ("CONTENT-OF function", "argument classes refused", "MF:VC-9.0, IBM:6.4", "edited, bit, pointer, object, external floating-point, COMP-1/COMP-2, figurative constant, subscript ALL", "run/compiled/Java", "STF-519..521, STF-523; bit/pointer/object/external float share the class refusal branch of content_of (STF-519) and external float has the existing not-yet check at functions.rs:288 (none: no row; same message as every function)"),
 ("CONTENT-OF function", "national and UTF-8", "MF:VC-9.0", "PIC N, PIC U, N\"..\"", "run", "none: national items refused for Micro Focus at the item (existing message); PIC U refused at the item (existing message, national.rs); IBM national row STF-526"),
 ("CONTENT-OF function", "release set", "MF:VC-7.0/8.0, VC-9.0, VC-10.0, VC-11.0, VC-12.0, IBM:6.3, IBM:6.4", "first with and one before", "run/compiled/Java", "STF-505..509, STF-524..527; MF:VC-7.0 none: same release refusal path as 8.0 (STF-509)"),
 ("CONTENT-OF function", "Cobol.kg:8833-8836 condition and comment; intrinsics.rs OF_MF/mf_has", "MF:VC-8.0..VC-12.0, IBM:6.4", "grammar and rules agree", "run", "STF-505..509, STF-524..527; test:rules intrinsics_by_the_syntax_of_the_rules (planned cases for VC-8.0 false, VC-9.0/10.0/11.0/12.0 true, LEVEL-22 true, IBM 6.3 false, IBM 6.4 true)"),
 ("CONTENT-OF function", "check --for run,compile,java", "MF:VC-9.0", "STF-505..523 programs", "check", "none: 0 diagnostics and complete for ok rows; class refusal is a lowering error at the function node (planned check_for test); lint and graph have no rule"),
 ("CONTENT-OF bare", "argument of function of the user", "MF:VC-9.0..VC-12.0", "bare content-of(x), FUNCTION CONTENT-OF(x), literal, subscripted, shorter X into P, exact 9.0 examples", "run/compiled (Java refused: function of the user)", "MUF-659..664, 668"),
 ("CONTENT-OF bare", "argument of a parameterized section / DISPLAY / expression", "MF:VC-9.0", "content-of(x) outside a function of the user", "run", "none: unchanged per PM (1) (DISPLAY content-of(x) stays CONTENT-OF is not defined; the general format with FUNCTION is STF-505..518)"),
 ("CONTENT-OF bare", "edited inner, two arguments, VC-8.0", "MF:VC-9.0, MF:VC-8.0", "MUF-666, MUF-667, MUF-665", "run", "MUF-665..667"),
 ("CONTENT-OF", "check, lint, graph for user-function CONTENT-OF", "MF:VC-9.0", "MUF-659 program", "check/lint/graph", "none: check --for run,compile has no issue (Way::Content as for a literal); --for java reports the existing Java refusal of every function of the user (MUF-147); lint and graph unchanged"),
 ("comma in argument", "argument places", "MF:VC-9.0, VC-12.0", "section call as function, function call, intrinsic function", "run/compiled/Java", "STF-528, 530, 532; VC-12.0 same rule (no row: dialect independent; MF releases all use SeparatesSubscripts)"),
 ("comma in argument", "CALL USING, subscript, DISPLAY outside argument", "MF:VC-9.0", "STF-534..537", "run/compiled/Java", "STF-534..537"),
 ("comma in argument", "GnuCOBOL", "GC", "comma separates everywhere as today", "run", "none: CommaBetweenDigits::Separates unchanged; study pool5.log comma_max_c/comma_max GC = 9; existing gnucobol tests"),
 ("comma in argument", "IBM, ISO 1985, RM, ACU, ILE, Tandem, Fujitsu", "other dialects", "comma between digits refused as today", "run", "none: CommaBetweenDigits::Refused unchanged"),
 ("comma in argument", "DECIMAL-POINT IS COMMA", "MF", "comma between digits is the decimal point", "run", "none: the separated rule requires periodIsDecimalPoint (CobolPreprocessing.kg:241); unchanged; existing DECIMAL-POINT IS COMMA tests"),
 ("comma in argument", "check, lint, graph, formatter", "MF:VC-9.0", "programs STF-528..537", "check/lint/graph/formatter", "none: check --for run,compile,java has no diagnostics for ok rows and reports the refused ones at lowering; lint and graph have no rule on commas; the formatter sees separators as spaces and tokens, unchanged (no row)"),
 ("Java directive guard", "five $SET at 8.0 and 9.0; >>JAVA-CALLABLE/JAVA-SHAREABLE at 8.0 and 9.0", "MF:VC-8.0, VC-9.0", "MDR-748..760", "run/compiled/Java/check", "MDR-748..760; check --for on >>JAVA-CALLABLE at 8.0 reports the parser/option refusal (not a lowering error); lint none: no rule; graph none: source directive before the program"),
 ("Java directive guard", "JAVA-CALLABLE $SET at 9.0", "MF:VC-9.0", "plain/NO forms nothing", "run", "none: existing options.rs micro_focus_rest_of_the_list takes JAVA-CALLABLE without effect, and the study pool logs; MDR-748 covers >>JAVA-CALLABLE 9.0; no new row"),
 ("Java directive guard", ">>JAVA-PACKAGE-NAME, $SET JAVA-SHAREABLE, CALL \"Java...\"", "MF:VC-9.0", "D5 items", "run", "none: slice 5 of T1405 (PM (2): no JAVA-SHAREABLE entry; D5), not this slice"),
 ("Java directive guard", "IBM:6.4", "IBM:6.4", ">>JAVA-CALLABLE/JAVA-SHAREABLE", "run", "none: Directives.kg IBM<6.4 guard unchanged; IBM 6.4 pages 721-723; no row (unchanged by this slice)"),
]
for what, where, dial, state, way, ans in extra:
    rows.append((what, where, dial, state, way, ans))
with open(OUT, "w", encoding="utf-8") as f:
    f.write("# dimensions: what is used | where it goes | dialect and level | size or state | way (run / compiled / Java / check / lint / graph / ir) | answer (row id, test, probe, or none: reason)\n")
    f.write("what\twhere\tdialect and level\tsize or state\tway\tanswer\n")
    for r in rows:
        f.write("\t".join(r) + "\n")
print("wrote", OUT, len(rows), "combinations")
