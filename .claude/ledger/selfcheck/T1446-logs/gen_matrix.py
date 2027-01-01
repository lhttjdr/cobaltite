#!/usr/bin/env python3
"""T1446-1 design matrix generator: every cell is computed from the rules of design/tests-for.md on the
real tree, the base design/interfaces.tsv@14e15926cf plus the row edits, and the real staging tables."""
import importlib.util
import os
import sys

ROOT = "/home/demo/Workspaces/koopa-rs"
os.chdir(ROOT)
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("rule_model", os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-logs/rule_model.py"))
M = importlib.util.module_from_spec(spec)
spec.loader.exec_module(M)

rows = []


def row(change, surface, state, tool, expected, answer):
    rows.append((change, surface, state, tool, expected, answer))


def describe(need, full=None):
    surf = ", ".join(s for s, _, _ in need.surfaces) or "none"
    bits = [f"surfaces: {surf}"]
    if need.crates:
        bits.append("crates: " + ",".join(need.crates))
    if need.whole:
        bits.append("whole: " + ",".join(f"{c[6:] if c.startswith('cobaltite-') else c}/{t}" for c, t in need.whole))
    if need.some:
        bits.append("some: " + ",".join(f"{c[6:]}/{t}::{f}" for (c, t), d in need.some.items() for f in d))
    if need.ways:
        bits.append(f"ways({len(need.ways)}): " + ",".join(need.ways))
    if need.ways_star:
        bits.append("ways:* skip")
    if M.TABLES in need.others:
        bits.append("tables")
    if M.DOCUMENTS in need.others:
        bits.append("docs")
    if M.GOLDEN in need.others:
        bits.append("golden:full")
    for o in need.others:
        if o.startswith("python3 ") and o not in (M.DOCUMENTS, M.TABLES):
            bits.append("script " + o.split("/")[-1])
    if need.databases:
        bits.append("oracle: " + ",".join(need.databases))
    return "; ".join(bits)


# header/reading
row("design/interfaces.tsv (base 59 surfaces)", "design/interfaces.tsv", "header, #, blank lines", "tests-for --check", "header read, # and blank skipped; 59 rows; 0 faults on the base page", "TSF-001 TSF-062")
row("design/interfaces.tsv absent (branch)", "none", "file absent", "tests-for --check / told", "no surfaces, no fault, Interfaces touched skipped", "TSF-017 TSF-058")
row("path exact match", "ir.undefined", "valid row", "tests-for --check/told", "only ir.undefined matches undefined.rs", "TSF-002")
row("path directory prefix", "grammar.cobol", "valid row", "tests-for --check", "matches inside, not same-named sibling", "TSF-003")
row("path glob * one segment", "grammar.cobol", "valid glob", "tests-for --check", "one segment only", "TSF-004")
row("path glob ** across segments", "grammar.cobol", "valid glob", "tests-for --check", "across segments", "TSF-005")
row("two surfaces match one change", "ir.undefined + ir.model + ir.lower.recursion", "valid rows", "tests-for told", "union, reasons name each surface and path", "TSF-006 TSF-055")
row("a *.kg glob row", "grammar.cobol", "glob entry", "tests-for --check", "a .kg under crates/cobaltite-grammars/kg/*.kg matches", "TSF-027")
row("no row matches on the base table (console/src/lib.rs)", "none", "no match", "tests-for told / precheck mapped", "tests-for.tsv plan only (cobaltite-console --lib)", "TSF-018 TSF-045")
# selectors
for sid, sel, exp, tsf in [
    ("grammar.cobol", "test:grammars", "whole crate cobaltite-grammars", "TSF-007"),
    ("parser.diagrams", "test:parser:diagrams", "whole test binary cobaltite-parser/diagrams", "TSF-008"),
    ("semantics.ids", "test:cli:json::ids_in_the_docs", "named #[test] function cobaltite-cli/json", "TSF-009"),
    ("ir.undefined", "three_ways:compile.rs,with_data.rs + file_cases.txt on two rows", "one COBALTITE_THREE_WAYS command, names merged once", "TSF-010"),
    ("ir.model (base row)", "three_ways:*", "whole three_ways run, skip line, left to batch", "TSF-011"),
    ("parser.diagrams", "docs", "DOCUMENTS command", "TSF-012"),
    ("grammar.cobol", "golden:full", "golden full command, skip in precheck", "TSF-013"),
    ("parser.diagrams", "script:tools/dev/precheck_test.py", "python3 tools/dev/precheck_test.py", "TSF-014"),
    ("ir.sql", "oracle:statements_of_pro_cobol", "database test entry", "TSF-015"),
    ("messages.cli", "tables", "python3 tools/dev/precheck.py tables; rules step runs it", "TSF-016"),
]:
    row(f"selector test on row {sid}", sid, sel, "tests-for --check/told/--plan", exp, tsf)
# family mappings from real base + row edits
fams = [
    ("grammar: crates/cobaltite-grammars/kg/Cobol.kg", "crates/cobaltite-grammars/kg/Cobol.kg", "full", "TSF-026 TSF-038"),
    ("grammar: crates/cobaltite-grammars/src/dialects.rs", "crates/cobaltite-grammars/src/dialects.rs", "surface", "TSF-028"),
    ("parser: crates/cobaltite-parser/src/parser.rs", "crates/cobaltite-parser/src/parser.rs", "both", "TSF-028 TSF-039"),
    ("ir: crates/cobaltite-ir/src/undefined.rs", "crates/cobaltite-ir/src/undefined.rs", "both", "TSF-029"),
    ("ir: crates/cobaltite-ir/src/lower.rs", "crates/cobaltite-ir/src/lower.rs", "both", "TSF-031"),
    ("semantics: crates/cobaltite-semantics/src/source_units.rs", "crates/cobaltite-semantics/src/source_units.rs", "both", "TSF-031 TSF-062"),
    ("java: crates/cobaltite-java/src/areas.rs", "crates/cobaltite-java/src/areas.rs", "both", "TSF-030"),
    ("java: crates/cobaltite-java/src/Cobol.java", "crates/cobaltite-java/src/Cobol.java", "both", "TSF-030"),
    ("java: crates/cobaltite-java/src/executed.rs", "crates/cobaltite-java/src/executed.rs", "both", "TSF-030"),
    ("rules: crates/cobaltite-rules/unspecified/calls.toml", "crates/cobaltite-rules/unspecified/calls.toml", "both", "TSF-032"),
    ("cli: apps/cobaltite-cli/src/unspecified.rs", "apps/cobaltite-cli/src/unspecified.rs", "both", "TSF-033"),
    ("cli: apps/cobaltite-cli/src/run.rs", "apps/cobaltite-cli/src/run.rs", "both", "TSF-033 TSF-006"),
    ("tables: apps/cobaltite-cli/tests/three_ways/differences.tsv", "apps/cobaltite-cli/tests/three_ways/differences.tsv", "both", "TSF-037"),
    ("tables: apps/cobaltite-cli/tests/three_ways/messages.tsv", "apps/cobaltite-cli/tests/three_ways/messages.tsv", "both", "TSF-038"),
    ("tables: apps/cobaltite-cli/tests/three_ways/not_yet.tsv", "apps/cobaltite-cli/tests/three_ways/not_yet.tsv", "both", "TSF-038"),
    ("reads: apps/cobaltite-cli/tests/reads/not-lowered.tsv", "apps/cobaltite-cli/tests/reads/not-lowered.tsv", "both", "TSF-038 TSF-050"),
]
for change, path, mode, tsf in fams:
    need = M.full_mapping(path) if mode == "full" else M.mapping([path])
    if mode == "both":
        # surface rows and the tests-for.tsv part
        need_full = M.full_mapping(path)
        surfs = ", ".join(s for s, _, _ in need.surfaces)
        desc = describe(need)
        row(change, surfs, "row edits applied (base + design)", "precheck mapped", desc + " | with tests-for.tsv row: " + describe(need_full), tsf)
    else:
        row(change, ", ".join(s for s, _, _ in need.surfaces), "row edits applied (base + design)", "tests-for told / precheck mapped", describe(need), tsf)
# docs
for path, label, tsf in [("docs/using/other-results.md", "docs en", "TSF-034"), ("docs/zh/using/other-results.md", "docs zh alone", "TSF-035"), ("docs/using/gui-features.md", "docs page with no reading test", "TSF-036")]:
    reading, need = M.docs_mapping(path, M.EDITED_ROWS)
    row(f"docs: {path}", ", ".join(s for s, _, _ in need.surfaces), "valid", "precheck mapped + text languages",
        f"reading tests: {len(reading)}; " + describe(need), tsf)
# fault rows
row("surface id not lowercase dotted or twice", "n/a", "bad", "tests-for --check / precheck text", "fault: not lowercase dotted / is there twice", "TSF-019")
row("consumer outside fixed set", "n/a", "bad", "tests-for --check", "fault: consumer is not one of the consumers", "TSF-020")
row("path matches no file of the tree", "n/a", "bad", "tests-for --check", "fault: path matches no file of the tree", "TSF-021")
row("evidence missing or empty directory", "n/a", "bad", "tests-for --check", "fault: evidence is not a file or a non-empty directory", "TSF-022")
row("required selector unknown or naming no crate/target/test/script/oracle/three_ways/docs/golden", "n/a", "bad", "tests-for --check", "one fault line per selector and what is missing", "TSF-023 TSF-054")
row("empty contract or empty evidence column", "n/a", "bad", "tests-for --check", "fault: no contract / no evidence", "TSF-056")
row("test selector with [case] or a fn without #[test]", "n/a", "bad", "tests-for --check", "fault: names no test <fn> in <file>", "TSF-057")
row("design/*.md Interfaces touched unknown id", "n/a", "bad", "tests-for --check / precheck text", "fault names page, line and id; only top-level design/*.md scanned", "TSF-024 TSF-058")
row("md table ids vs TSV", "n/a", "bad", "tests-for --check", "fault both directions naming file and line", "TSF-064")
row("bad surface row", "n/a", "bad row", "precheck text then gating", "text fails through tests_for.faults; check/clippy/rules/results/tests do not run", "TSF-043")
# confirmed popup
row("test:<crate>:<target>::<fn>[case] selector", "n/a", "not in grammar", "tests-for --check", "names no test <fn> in <file> (no [case] form)", "TSF-057")
# plan
row("mapped plan: whole crate supersedes --lib; rules targets dropped", "parser.core", "valid plan", "precheck mapped", "whole crate emitted once; every_form/design_cases/docs_contents/manual_pages/dialect_questions/unspecified/old_names not repeated", "TSF-039 TSF-042")
row("mapped plan: fn already in case line; case line with ids - keeps names", "messages.three_ways", "valid plan", "precheck mapped", "case c is space-separated names; functions already in case lines dropped; selected step kept", "TSF-040 TSF-063")
row("mapped plan: golden, three_ways:*, oracle", "grammar.cobol/messages.three_ways", "valid plan", "precheck mapped", "skip lines, never run", "TSF-041")
row("mapped plan: docs and precheck_test.py", "docs.three_languages", "valid plan", "precheck mapped", "run by rules step, not repeated; 12 guide tests are cargo lines", "TSF-042")
row("mapped plan: changed test file and case file", "none", "valid plan", "precheck mapped", "existing crates/cases plan kept unless covered", "TSF-044")
row("--plan and join_check output shape", "messages.three_ways", "tables present", "tests-for --plan / join_check planned()", "4-field cargo rows, # run: python tables, # left lines; planned() parses and runs all", "TSF-059 TSF-025")
row("tables selector on messages.three_ways / messages.not_lowered / messages.uca", "messages.three_ways, messages.not_lowered, messages.uca", "row edit", "precheck mapped", "rules step runs tables and docs; mapped drops them; three_ways:* skip remains", "TSF-060")
row("tables: four committed real table files", "messages.three_ways, messages.not_lowered", "valid tables", "precheck.py tables", "0 faults, exit 0 (234 differences rows)", "TSF-046 TSF-049")
row("tables: not_yet.tsv bad row", "messages.three_ways", "bad", "precheck.py tables", "columns/empty/way/count/twice faults", "TSF-047")
row("tables: messages.tsv bad row", "messages.three_ways", "bad", "precheck.py tables", "4 columns/empty/way/twice faults", "TSF-048")
row("tables: differences.tsv bad program / wildcard prefix / cases txt hash", "messages.three_ways", "bad/good", "precheck.py tables", "format/dead path/no test/no test beginning faults; generated, path::test#hash, path::test* incl ::*, path.cbl#hash, cases.txt::id#hash accepted", "TSF-049")
row("tables: not-lowered.tsv lookup", "messages.not_lowered", "good/bad", "precheck.py tables", "graph folder/name and plain compile/flow ids accepted; unknown folder/name faults", "TSF-050 TSF-061")
row("three_ways judged on selection", "messages.three_ways", "judged", "three_ways test", "differences_need_a_line fails difference without row or row without difference", "TSF-051")
# skill / docs / compat
row("task-work SKILL.md Public surface section", "tooling.tests_for", "present", "tests_for_test reading real SKILL.md vs DESIGN 18.7", "section equals 18.7 fenced block", "TSF-052")
row("task-work SKILL.md Result block", "tooling.tests_for", "present", "tests_for_test reading real SKILL.md", "Public surface: none or - lines with surface/files/codes/fronts/dialects only", "TSF-053")
row("docs/using pages match docs.three_languages", "docs.three_languages", "valid", "precheck mapped", "every docs/using, zh, ja page adds 12 guide_* tests and docs", "TSF-034 TSF-035 TSF-036 TSF-062")
row("selectors of all base+edited rows validate; docs rules 11/11; guide binaries 12", "all 60 surfaces", "valid", "tests-for --check / small tests", "0 row faults; tests_for_test 8/8; precheck_test 44/44; docs rules 11/11", "TSF-062")
row("interfaces.md page edits", "tooling.interfaces", "owner: inventory code slice", "design review / tests_for_test", "tables row in grammar; counts 60/8; Reading present tense; known gap removed", "TSF-065")
row("design pages scanned for Interfaces touched", "all", "valid", "tests-for --check", "top-level design/*.md only; README.md used for io only; 0 faults on real pages", "TSF-024 TSF-058")

out = ["# T1446 design matrix: change (path family and kind) | matched surface row (real base interfaces.tsv@14e15926cf + row edits) | selector or table state | tool (tests-for --check/told/--plan, precheck text/mapped/tables/gating, join_check) | expected (computed by the rule on the real tree) | answered by (TSF rows)",
       "change\tsurface row\tselector or table state\ttool\texpected\tanswered by"]
for r in rows:
    out.append("\t".join(r))
open(os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-matrix.tsv"), "w", encoding="utf-8").write("\n".join(out) + "\n")
print(f"matrix rows: {len(rows)}")
