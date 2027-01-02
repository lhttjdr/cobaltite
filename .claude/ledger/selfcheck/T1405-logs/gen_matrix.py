#!/usr/bin/env python3
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS
OUT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1405-matrix.tsv"))

def feature(r):
    i = r["id"]
    n = int(i.split("-")[1])
    if i.startswith("MDR-") and n <= 747: return "ARITH"
    if i.startswith("MDR-"): return "Java directive guard"
    if i.startswith("MUF-"): return "CONTENT-OF bare in an argument of a function of the user"
    if i in ("STF-175",) or (i.startswith("STF-") and 500 <= n <= 504): return "UUID4"
    if i.startswith("STF-") and (505 <= n <= 527 or 538 <= n <= 546): return "CONTENT-OF general function"
    if i.startswith("STF-"): return "comma between two digits in an argument"
    raise RuntimeError(i)

WHERE = {
    "ARITH": "options/mf.rs, options/settings.rs (Effect::ArithmeticExtend), directives/MF.toml, lower.rs/operands.rs/national.rs",
    "Java directive guard": "directives/MF.toml five entries, kg/Directives.kg:100-101, semantics/options.rs line(), rules/options/settings.rs Line::Other",
    "UUID4": "ir/functions.rs -> runtime calls.rs TextFunction::Uuid4 + functions::next/uuid4; interp/native/LLVM; Java functions.rs + Functions.nextRandom/uuid4 + Cobol.uuid4",
    "CONTENT-OF general function": "ir/functions.rs content_of + content_of_class + content_of_page -> TextCall/NumberCall ContentOf; runtime calls.rs; Java functions.rs",
    "CONTENT-OF bare in an argument of a function of the user": "semantics/user_functions.rs argument() Way::Content; ir/activations.rs fill_argument + content_of_class; ir/functions.rs content_of",
    "comma between two digits in an argument": "crates/cobaltite-grammars/src/base.rs commaSeparatesDigits (innermost argument|subscript); decimal_comma.rs; CobolPreprocessing.kg comments",
}
EXTRA = [
 # per-feature check cells
 ("ARITH", "check --json --for run on the ARITH programs (lowers with the settings)", "MF:VC-8.0, VC-9.0, VC-12.0",
  "check --for run reports run.program.not-executable at the item/literal for MDR-732 (38), MDR-734 (18), MDR-735 (18), MDR-740 (31), MDR-742 (18), MDR-746 (18); complete 0 diagnostics for the ok rows MDR-731, 733, 739, 741, 743, 744, 747; option refusals MDR-736..738, MDR-745 as check.unsupported.feature + run.program.not-executable. Tried today with arithmetic\"vsc2\" + PIC 9(19): run.program.not-executable not supported: N has more than 18 digits (main binary); arith_ext_39.cbl check --for run reported N has more than 38 digits", "check", "MDR-731..747 (check --for run)"),
 ("Java directive guard", "check --json --for run on MDR-748..760", "MF:before VC-9.0 (VC-7.0..VC-8.0), VC-9.0",
  "0 diagnostics and complete for MDR-748, 750 at 9.0; refused rows MDR-749, 751..756 (before VC-9.0) and MDR-757..760 (9.0, bare option refusal) give check.unsupported.feature + run.program.not-executable with their message (tried on main's binary with $SET JAVAGENPROGS\"X\": check.unsupported.feature + run.program.not-executable)", "check", "MDR-748..760 (check --for run)"),
 ("UUID4", "check --json --for run,compile,java on STF-175, STF-500..504", "MF:VC-8.0..VC-12.0, IBM:6.1/6.4",
  "0 diagnostics and complete in the three ways after the arm; today run.program.not-executable not supported: function uuid4 (pool2.log uuid4-check-json)", "check", "STF-175, STF-500..504 (test:cli:check_for planned)"),
 ("CONTENT-OF general function", "check --json --for run,compile,java on STF-505..527, 538..546", "MF:VC-8.0..VC-12.0, IBM:6.3/6.4, GC",
  "0 diagnostics and complete for ok rows STF-505..508, 510..518, 522, 524..526; release/class/GC refusals are lowering errors reported at the function node for the refused rows STF-509, 519..521, 523, 527, 538..546", "check", "STF-505..527, STF-538..546"),
 ("CONTENT-OF bare in an argument of a function of the user", "check --json --for run,compile,java on MUF-659..670", "MF:VC-8.0, VC-9.0..VC-12.0, IBM:6.4, GC",
  "check --for run,compile has 0 diagnostics for ok rows MUF-659..664, 668; --for java reports the existing refusal of every source with a function of the user (MUF-147); refusals MUF-665..667, 669, 670 reported at the argument/name", "check", "MUF-659..670"),
 ("comma between two digits in an argument", "check --json --for run,compile,java on STF-528..537, 547..552", "MF:VC-9.0",
  "0 diagnostics for ok rows STF-528..532, 547..549 and the spaced controls; refused rows STF-533..537, 550..552 reported at lowering", "check", "STF-528..537, STF-547..552"),
 # per-feature lint cells
 ("ARITH", "lint on the ARITH programs", "MF:VC-8.0..VC-12.0", "no lint rule on ARITH; ok rows no diagnostics; option refusals MDR-736..738, 745 as uncertain (as today)", "lint", "none: no lint rule; MDR-731..747 run/check"),
 ("Java directive guard", "lint on MDR-748..760", "MF:before VC-9.0 (VC-7.0..VC-8.0), VC-9.0", "no lint rule on directives; option/directive refusals are not lint rules", "lint", "none: no lint rule; MDR-748..760 run/check"),
 ("UUID4", "lint and graph on STF-175, STF-500..504", "MF:VC-9.0, IBM:6.4", "no lint or graph rule on intrinsic functions (grep UUID4 in cobaltite-lint/graph empty)", "lint", "none: no rule; STF-175, STF-500..504 run"),
 ("CONTENT-OF general function", "lint and graph on STF-505..527, 538..546", "MF:VC-9.0, IBM:6.4, GC", "no lint or graph rule on CONTENT-OF; graph analyses items; lowering refusals are those of run", "lint", "none: no rule; STF-505..527, STF-538..546 run/check"),
 ("CONTENT-OF bare in an argument of a function of the user", "lint and graph on MUF-659..670", "MF:VC-9.0", "lint and graph unchanged: no new rule; the graph shows CALLS/PASSES as for other arguments", "lint", "none: no new rule; MUF-659..670 run/check"),
 ("comma between two digits in an argument", "lint and graph and formatter on STF-528..537, 547..552", "MF:VC-9.0", "no lint or graph rule on commas; formatter sees separators as spaces/tokens, unchanged", "lint", "none: no rule; STF-528..537, STF-547..552 run/check"),
 # ir cells per feature
 ("ARITH", "ir on the ARITH programs", "MF:VC-8.0..VC-12.0", "ARITH changes Settings only; no new IR node; the lowering item/literal limit refusal is the same in ir and run (ir lowers with the same settings)", "ir", "MDR-732, 734, 735, 740, 742, 746 (refusals at lowering); MDR-731, 733, 739, 741, 743, 744, 747 (same IR as without the directive)"),
 ("Java directive guard", "ir on MDR-748..760", "MF:before VC-9.0 (VC-7.0..VC-8.0), VC-9.0", "directive lines are read before lowering; a refused option/directive stops before IR; accepted ones change no IR", "ir", "MDR-748..760 (refusals at options; accepted rows same IR)"),
 ("UUID4", "ir on STF-175, STF-500..504", "MF:VC-8.0..VC-12.0, IBM:6.1/6.4", "ir shows the UUID4 call as a TextCall with TextFunction::Uuid4, counted as no-argument function; the refmod row as part_of_result", "ir", "STF-175, STF-500..504"),
 ("CONTENT-OF general function", "ir on STF-505..527, 538..546", "MF:VC-8.0..VC-12.0, IBM:6.3/6.4, GC", "ir shows TextCall ContentOf for text/national and NumberCall[ContentOf] for numeric; class/release/GC refusals are lowering errors", "ir", "STF-505..527, STF-538..546"),
 ("CONTENT-OF bare in an argument of a function of the user", "ir on MUF-659..670", "MF:VC-8.0, VC-9.0..VC-12.0, IBM:6.4, GC", "ir lowers Way::Content; fill_argument unwraps content-of(x), applies content_of_class, then COMPUTE/MOVE fills the copy; FUNCTION CONTENT-OF(x) shows ContentOf", "ir", "MUF-659..670"),
 ("comma between two digits in an argument", "ir on STF-528..537, 547..552", "MF:VC-9.0", "ir shows the arguments separated as the spaced control does (two arguments for a(8,9 + c(5)), max(8,9) etc.); subscripts stay two subscripts", "ir", "STF-528..537, STF-547..552"),

 # explicit graph cells per feature (read: no graph rule on these)
 ("ARITH", "graph on the ARITH programs", "MF:VC-8.0..VC-12.0", "no graph rule on ARITH (grep ARITH in cobaltite-graph empty); items are analysed from their PICTURE as today; options/item limits are decided by run/check/ir", "graph", "none: no graph rule; MDR-731, 733, 739, 741, 743, 744, 747 run"),
 ("Java directive guard", "graph on MDR-748..760", "MF:before VC-9.0 (VC-7.0..VC-8.0), VC-9.0", "no graph rule on compiler directives; a >> line before the program changes no item or flow", "graph", "none: no graph rule; MDR-748..760 run/check"),
 ("Java directive guard", "earlier release: MF:VC-7.0 (LEVEL-21, --rules MF) >>JAVA-CALLABLE/>>JAVA-SHAREABLE and the five $SET options", "MF:VC-7.0 (before VC-9.0)",
  ">>JAVA-CALLABLE and >>JAVA-SHAREABLE run today with exit 0 showing x and stop after the guard with the release message; --strict already warned 'JAVA-CALLABLE: Micro Focus Visual COBOL and Enterprise Developer 7.0 (MFLEVEL 21) does not have this instruction, which came with 22' and is unchanged. The five $SET options are refused before and now: today 'not supported: the option JAVA-CALLABLE, which is no directive of level 21: the contents of Visual COBOL and Enterprise Developer 6.0 and 7.0 do not have it', after the guard the 9.0 release message", "run", "MDR-749, MDR-751..756 (the guard asks !descends(VC-9.0)/missing_at_level before VC-9.0; probe today at MF:LEVEL-21: >>JAVA-CALLABLE exit 0, shows x; selfcheck/T1405-logs/earlier-release.log)"),
 ("UUID4", "graph on STF-175, STF-500..504", "MF:VC-8.0..VC-12.0, IBM:6.1/6.4", "no graph rule on intrinsic functions (grep UUID4 in cobaltite-graph empty)", "graph", "none: no graph rule; STF-175, STF-500..504 run"),
 ("CONTENT-OF general function", "graph on STF-505..527, 538..546", "MF:VC-8.0..VC-12.0, IBM:6.3/6.4, GC", "no graph rule on CONTENT-OF; items and flow are those of the program (an intrinsic argument is read); no new graph output", "graph", "none: no graph rule; STF-505..527, STF-538..546 run/check"),
 ("CONTENT-OF bare in an argument of a function of the user", "graph on MUF-659..670", "MF:VC-9.0", "graph unchanged: CALLS via=function and PASSES as for other arguments; no new graph rule", "graph", "none: no new graph rule; MUF-659..668 run"),
 ("comma between two digits in an argument", "graph and formatter on STF-528..537, 547..552", "MF:VC-9.0", "no graph rule on commas; the formatter sees separators as spaces/tokens, unchanged; graph analyses the same arguments as the spaced control", "graph", "none: no graph rule; STF-528..537, STF-547..552 run/check"),
 # other dialect cells per feature
 ("ARITH", "other DIALECT values with ARITHMETIC (VSC2, OSVS, ANSI, OS390, SAA1/2, RM)", "MF (dialects inside MF)", "COMPAT=18 alone; EXTEND reads the ARITHMETIC list of the current DIALECT (ENTCOBOL/OS390 31; VSC2/OSVS 18; MF/ANSI/ISO2002/ROCKET/SAA/RM 38); order as DIALECT page", "run", "MDR-739..742 (ENTCOBOL); none: only ENTCOBOL and MF examples on GUID-6BDF1E81; the dialect list is read from directive_sets/MF.toml (design/mf-directives.md)"),
 ("Java directive guard", "IBM:6.4", "IBM:6.4", ">>JAVA-CALLABLE and >>JAVA-SHAREABLE accepted as today (IBM<6.4 guard unchanged; IBM 6.4 pages 721-723); five $SET keys are MF entries", "run", "none: unchanged by this slice; IBM 6.4 pages 721-723"),
 ("UUID4", "other dialects", "GC, ISO, RM, ACU, ILE, Tandem, Fujitsu, Hitachi", "UUID4 not in their function tables (intrinsics.rs OF_* unchanged): refused as a function of the user by the rule table", "run", "none: refused by the intrinsic table; IBM rows STF-502, STF-503 and MF rows STF-175, STF-500, STF-501, STF-504"),
 ("CONTENT-OF general function", "IBM:6.3/6.4 and GnuCOBOL; other dialects", "IBM:6.3, IBM:6.4, GC, ISO/RM/ACU/ILE/Tandem/Fujitsu/Hitachi",
  "IBM 6.3 refused with release message STF-527; IBM 6.4 executes STF-524..526, STF-544; GnuCOBOL refused with its stated message STF-538; others: not in their intrinsic tables (Some(false) or unknown), refused by the release/unknown branch", "run", "STF-527, STF-524..526, STF-544, STF-538; none: other dialects have no page and no row, the intrinsic table refuses"),
 ("CONTENT-OF bare in an argument of a function of the user", "IBM:6.4 and GnuCOBOL; other dialects", "IBM:6.4, GC, others", "functions of the user exist only for Micro Focus (rules.dialect().user_functions true only MF): in IBM 6.4 and GnuCOBOL the bare form is a subscripted name refused CONTENT-OF is not defined (MUF-669, MUF-670); FUNCTION CONTENT-OF(x) works at IBM 6.4 and is refused in GC; other dialects same name error", "run", "MUF-669, MUF-670; none: no functions of the user there"),
 ("comma between two digits in an argument", "GnuCOBOL and other dialects; DECIMAL-POINT IS COMMA; CALL USING", "GC, other dialects, MF with DPC-IN-SUBSCRIPT", "GC separates everywhere as today (pool5.log comma_max_c/comma_max GC = 9); IBM/ISO/RM/ACU/ILE/Tandem/Fujitsu refuse as today; DECIMAL-POINT IS COMMA keeps comma as decimal point (CobolPreprocessing.kg:241); CALL USING stays arg (STF-536)", "run", "STF-536; none: CommaBetweenDigits::Separates/Refused and periodIsDecimalPoint unchanged; study pool5.log and existing tests"),
 ("comma between two digits in an argument", "argument places: section, user function, intrinsic, functionWithoutKeyword, managed, tableContents, index, contentValues", "MF:VC-9.0", "each argument place separates digits across the comma in run, compiled and Java (Folder.ways)", "run", "STF-528, 530, 532 (section and intrinsic), STF-547 (user function F2), STF-548 (functionWithoutKeyword MAX via REPOSITORY), STF-549 (managed INVOKE), STF-550 (tableContents), STF-551 (index), STF-552 (contentValues)"),
]

rows = []
for r in ROWS:
    f = feature(r)
    for way in ("run", "compiled", "Java"):
        ans = r["id"]
        if way == "Java" and r["id"].startswith("MUF-"):
            ans = r["id"] + " (java: no — Java refuses a source with a function of the user; MUF-669/670 name error)"
        rows.append((f, WHERE[f], r["dialect"] + (" with --rules " + r["rules"] if r["rules"] else ""), r["state"] + " / " + r["kind"], way, ans))
for what, where, dial, state, way, ans in EXTRA:
    rows.append((what, where, dial, state, way, ans))
# sort so features stay together and ways in a stable order
order = {"ARITH": 0, "Java directive guard": 1, "UUID4": 2, "CONTENT-OF general function": 3,
         "CONTENT-OF bare in an argument of a function of the user": 4, "comma between two digits in an argument": 5}
rows.sort(key=lambda r: (order[r[0]], r[4], r[5]))
with open(OUT, "w", encoding="utf-8") as f:
    f.write("# dimensions: what is used | where it goes | dialect and level | size or state | way (run / compiled / Java / check / lint / graph / ir) | answer (row id, test, probe, or none: reason)\n")
    f.write("# every feature has run, compiled, Java rows from the planned rows and explicit check, lint, graph and ir cells; see the EXTRA cells in gen_matrix.py\n")
    f.write("what\twhere\tdialect and level\tsize or state\tway\tanswer\n")
    for r in rows:
        f.write("\t".join(r) + "\n")
print("wrote", OUT, len(rows), "combinations")
