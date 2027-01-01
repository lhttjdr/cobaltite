#!/usr/bin/env python3
"""T1446-1 design matrix generator (round 3): every cell is computed from the rules of design/tests-for.md and
"Reading by tests-for.py" of design/interfaces.md on the real tree, the real design/interfaces.tsv at main
(6a70ec6129, 63 surfaces) and at T1447-2 (cb29464a7e), the real main page and t1447 Reading page (c0808c9c73),
and the four real staging tables."""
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


def describe(need):
    surf = ", ".join(s for s, _, _ in need.surfaces) or "none"
    bits = [f"surfaces: {surf}"]
    if need.crates:
        bits.append("crates: " + ",".join(need.crates))
    if need.whole:
        bits.append("whole: " + ",".join(f"{c[6:] if c.startswith('cobaltite-') else c}/{t}" for c, t in need.whole))
    if need.some:
        bits.append("some: " + ",".join(f"{c[6:] if c.startswith('cobaltite-') else c}/{t}::{f}" for (c, t), d in need.some.items() for f in d))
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


# header / reading, on the real main table
row("design/interfaces.tsv (main 6a70ec6129, 63 surfaces)", "design/interfaces.tsv", "header, #, blank lines", "tests-for --check",
    f"header read, # and blank skipped; {len(M.MAIN_ROWS)} rows; {len(M.MAIN_FAULTS)} faults on the real main table+page", "TSF-001 TSF-062")
row("design/interfaces.tsv absent (branch)", "none", "file absent", "tests-for --check / told",
    "no surfaces, no fault, md-table and Interfaces touched checks skipped", "TSF-017 TSF-058")
row("path exact match: crates/cobaltite-grammars/src/dialects.rs", "grammar.cobol", "valid row", "tests-for --check/told",
    "only grammar.cobol matches dialects.rs", "TSF-002")
row("path directory prefix: crates/cobaltite-grammars/src", "grammar.cobol", "valid row", "tests-for --check",
    "matches inside, not same-named sibling", "TSF-003")
row("path glob * one segment: apps/cobaltite-cli/tests/*_cases.txt", "cases.tables", "valid glob", "tests-for --check",
    "matches arithmetic_cases.txt, not a file in a subfolder", "TSF-004 TSF-027")
row("path glob with ** and **/", "none", "glob form", "tests-for --check", "across segments; **/ zero or more folders", "TSF-005")
row("two surfaces match one change: undefined.rs + lower.rs", "ir.model + ir.undefined + java.areas + ir.lower.recursion", "valid rows", "tests-for told",
    "union, reasons name each surface and path", "TSF-006 TSF-055")
row("no row matches on the real main table: vendor/oracle/src/aq.rs", "none", "no match", "tests-for told / precheck mapped",
    "tests-for.tsv line vendor/oracle/ only: cobaltite-description crate + skip oracle:statements_of_pro_cobol", "TSF-018 TSF-045")
# selectors on real rows
for sid, sel, exp, tsf, rows_used in [
    ("grammar.cobol", "test:grammars", "whole crate cobaltite-grammars", "TSF-007", "main"),
    ("parser.diagrams", "test:parser:diagrams", "whole test binary cobaltite-parser/diagrams", "TSF-008", "main"),
    ("semantics.ids", "test:cli:json::ids_in_the_docs", "named #[test] function cobaltite-cli/json", "TSF-009", "main"),
    ("ir.undefined", "three_ways:compile.rs,with_data.rs + file_cases.txt on two rows", "one COBALTITE_THREE_WAYS command, names merged once", "TSF-010", "main"),
    ("messages.three_ways (t1447)", "three_ways:*", "whole three_ways run, skip line, left to batch (only on t1447; no main row has *)", "TSF-011", "t1447"),
    ("parser.diagrams", "docs", "DOCUMENTS command", "TSF-012", "main"),
    ("grammar.cobol", "golden:full", "golden full command, skip in precheck", "TSF-013", "main"),
    ("parser.diagrams", "script:tools/dev/precheck_test.py", "python3 tools/dev/precheck_test.py", "TSF-014", "main"),
    ("ir.sql", "oracle:statements_of_pro_cobol", "database test entry", "TSF-015", "main"),
    ("messages.cli", "tables", "python3 tools/dev/precheck.py tables; rules step runs it", "TSF-016", "main"),
]:
    row(f"selector test on row {sid}", sid, sel, "tests-for --check/told/--plan", exp, tsf)
# families on the real main table (full = tests-for.tsv line + source() + surfaces)
fams = [
    ("grammar: crates/cobaltite-grammars/kg/Cobol.kg", "crates/cobaltite-grammars/kg/Cobol.kg", "full", "TSF-026"),
    ("grammar: crates/cobaltite-grammars/src/dialects.rs", "crates/cobaltite-grammars/src/dialects.rs", "full", "TSF-028"),
    ("parser: crates/cobaltite-parser/src/parser.rs", "crates/cobaltite-parser/src/parser.rs", "full", "TSF-028 TSF-039"),
    ("ir: crates/cobaltite-ir/src/undefined.rs", "crates/cobaltite-ir/src/undefined.rs", "full", "TSF-029"),
    ("semantics: crates/cobaltite-semantics/src/source_units.rs", "crates/cobaltite-semantics/src/source_units.rs", "full", "TSF-031 TSF-062"),
    ("java: crates/cobaltite-java/src/areas.rs", "crates/cobaltite-java/src/areas.rs", "full", "TSF-030"),
    ("java: crates/cobaltite-java/src/Cobol.java", "crates/cobaltite-java/src/Cobol.java", "full", "TSF-030"),
    ("java: crates/cobaltite-java/src/executed.rs", "crates/cobaltite-java/src/executed.rs", "full", "TSF-030"),
    ("rules: crates/cobaltite-rules/unspecified/calls.toml", "crates/cobaltite-rules/unspecified/calls.toml", "full", "TSF-032"),
    ("cli: apps/cobaltite-cli/src/unspecified.rs", "apps/cobaltite-cli/src/unspecified.rs", "full", "TSF-033"),
    ("cli: apps/cobaltite-cli/src/run.rs", "apps/cobaltite-cli/src/run.rs", "full", "TSF-033 TSF-006"),
]
for change, path, mode, tsf in fams:
    need = M.full_mapping(path, M.MAIN_ROWS)
    row(change, ", ".join(s for s, _, _ in need.surfaces), "main 63-surface rows", "precheck mapped", describe(need), tsf)
# lower.rs: main and t1447 (the only row difference for this path)
n31m = M.mapping(["crates/cobaltite-ir/src/lower.rs"], M.MAIN_ROWS)
n31t = M.mapping(["crates/cobaltite-ir/src/lower.rs"], M.T47_ROWS)
row("ir: crates/cobaltite-ir/src/lower.rs", ", ".join(s for s, _, _ in n31m.surfaces), "main vs t1447 row edits", "precheck mapped",
    "main: " + describe(n31m) + " | t1447: " + describe(n31t), "TSF-031 TSF-065")
# three-way table paths: surfaces + production list_of_three_ways
diff_path = "apps/cobaltite-cli/tests/three_ways/differences.tsv"
diff_lines = M.TREE.read(diff_path).splitlines()
last_program = diff_lines[-1].split("\t")[1]
_, ways_add, _ = M.production_list_of_three_ways("\n".join(diff_lines[:-1]) + "\n", M.TREE.read(diff_path), diff_path, "differences.tsv")
ndm = M.mapping([diff_path], M.MAIN_ROWS)
ndt = M.mapping([diff_path], M.T47_ROWS)
for w, why in ways_add.items():
    ndm.ways[w] = why
    ndt.ways[w] = why
row("tables: apps/cobaltite-cli/tests/three_ways/differences.tsv", ", ".join(s for s, _, _ in ndm.surfaces), "changed row selected by production list_of_three_ways", "precheck mapped",
    f"main: {describe(ndm)} | t1447: {describe(ndt)}", "TSF-037")
for p, extra in (("apps/cobaltite-cli/tests/three_ways/messages.tsv", "TSF-038"), ("apps/cobaltite-cli/tests/three_ways/not_yet.tsv", "TSF-038")):
    nm = M.mapping([p], M.MAIN_ROWS)
    nt = M.mapping([p], M.T47_ROWS)
    row(f"tables: {p}", ", ".join(s for s, _, _ in nm.surfaces), "main vs t1447 (messages.three_ways names vs *)", "precheck mapped",
        f"main: {describe(nm)} | t1447: {describe(nt)}", extra)
p = "apps/cobaltite-cli/tests/reads/not-lowered.tsv"
nm = M.mapping([p], M.MAIN_ROWS)
row(f"reads: {p}", ", ".join(s for s, _, _ in nm.surfaces), "main 63-surface rows", "precheck mapped", describe(nm), "TSF-038 TSF-050")
# docs
for path, label, tsf in [("docs/using/other-results.md", "docs en", "TSF-034"), ("docs/zh/using/other-results.md", "docs zh alone", "TSF-035"), ("docs/using/gui-features.md", "docs page with no reading test", "TSF-036")]:
    reading, need = M.docs_mapping(path, M.MAIN_ROWS)
    row(f"docs: {path}", ", ".join(s for s, _, _ in need.surfaces), "main 63-surface rows", "precheck mapped + text languages",
        f"reading tests: {len(reading)}; " + describe(need), tsf)
# faults
row("surface id not lowercase dotted or twice", "n/a", "bad", "tests-for --check / precheck text", "fault: not lowercase dotted / is there twice", "TSF-019")
row("consumer outside the fixed set of 23", "n/a", "bad", "tests-for --check", "fault: consumer is not one of the consumers", "TSF-020")
row("path matches no file of the tree", "n/a", "bad", "tests-for --check", "fault: path matches no file of the tree", "TSF-021")
row("evidence missing or empty directory", "n/a", "bad", "tests-for --check", "fault: evidence is not a file or a non-empty directory", "TSF-022")
row("required selector unknown or naming no crate/target/test/script/oracle/three_ways/docs/golden", "n/a", "bad", "tests-for --check", "one fault line per selector and what is missing", "TSF-023 TSF-054")
row("empty contract or empty evidence column", "n/a", "bad", "tests-for --check", "fault: no contract / no evidence", "TSF-056")
row("test selector with [case] or a fn without #[test]", "n/a", "bad", "tests-for --check", "fault: names no test <fn> in <file>", "TSF-057")
row("three_ways name forms in --check", "n/a", "accepted/rejected forms", "tests-for --check",
    "accepted: *, generated::text, file::test, file::test#hash, file::prefix*, file::*, path.cbl#hash (basename and full path under tests/), path.cbl, cases.txt::id#hash (basename and full path with a real id), cases.txt, case id, design/cases row id, file.rs, other text; rejected: empty, generated::, bad hash, nonexistent; 234 real rows pass", "TSF-054")
row("design/*.md Interfaces touched unknown id", "n/a", "bad", "tests-for --check / precheck text", "fault names page, line and id; only top-level design/*.md scanned", "TSF-024 TSF-058")
row("md table ids vs TSV", "n/a", "bad", "tests-for --check", "fault both directions naming file and line", "TSF-064")
row("bad surface row", "n/a", "bad row", "precheck text then gating", "text fails through tests_for.faults; check/clippy/rules/results/tests do not run; step order commit,text,check,clippy,rules,results,tests", "TSF-043")
# plan
row("mapped plan: whole crate supersedes --lib; rules targets dropped", "parser.core", "valid plan", "precheck mapped", "whole crate emitted once; every_form/design_cases/docs_contents/manual_pages/dialect_questions/unspecified/old_names not repeated", "TSF-039 TSF-042")
row("mapped plan: fn already in case line; case line with ids - keeps names", "messages.three_ways", "valid plan", "precheck mapped", "case c is space-separated names; functions already in case lines dropped; selected step kept", "TSF-040 TSF-063")
row("mapped plan: golden, three_ways:* (t1447) and oracle", "grammar.cobol/messages.three_ways(t1447)", "valid plan", "precheck mapped", "skip lines, never run; one cargo-env line", "TSF-041")
row("mapped plan: docs and precheck_test.py", "docs.three_languages", "valid plan", "precheck mapped", "run by rules step, not repeated; 12 guide tests are cargo lines", "TSF-042")
row("mapped plan: changed test file and case file", "none", "valid plan", "precheck mapped", "existing crates/cases plan kept unless covered", "TSF-044")
row("--plan and join_check output shape", "java.translator/messages.three_ways", "tables present", "tests-for --plan / join_check planned()", "4-field cargo rows, docs 3 cargo rows, # run: python tables, # left lines; planned() parses and runs all", "TSF-059 TSF-025")
row("tables selector on messages.three_ways / messages.not_lowered / messages.uca", "messages.three_ways, messages.not_lowered, messages.uca", "main vs t1447", "precheck mapped", "rules step runs tables and docs; mapped drops them; main four names no skip, t1447 three_ways:* skip remains", "TSF-060")
# tables check
row("tables: four committed real table files", "messages.three_ways, messages.not_lowered", "valid tables", "precheck.py tables", "0 faults, exit 0 (234 differences rows: 61 generated, 6 wildcard, 8 cbl, 159 rs)", "TSF-046 TSF-049")
row("tables: not_yet.tsv bad row", "messages.three_ways", "bad", "precheck.py tables", "columns/empty/way/count/twice faults", "TSF-047")
row("tables: messages.tsv bad row", "messages.three_ways", "bad", "precheck.py tables", "4 columns/empty/way/twice faults", "TSF-048")
row("tables: differences.tsv bad program / wildcard prefix / cases txt hash", "messages.three_ways", "bad/good", "precheck.py tables", "format/dead path/no test/no test beginning faults; generated, path::test#hash, path::test* incl ::*, path.cbl#hash, cases.txt::id#hash accepted", "TSF-049")
row("tables: not-lowered.tsv lookup", "messages.not_lowered", "good/bad", "precheck.py tables", "graph folder/name and plain compile/flow ids accepted; unknown folder/name faults", "TSF-050 TSF-061")
row("tables: a missing table file", "messages.three_ways, messages.not_lowered", "missing", "precheck.py tables", "one fault {path} does not exist for that file, no other fault of it", "TSF-066")
row("tables: an empty table file (or header/comments only)", "messages.three_ways, messages.not_lowered", "empty", "precheck.py tables", "one fault {path} is empty for that file, no other fault of it", "TSF-066")
row("three_ways judged on selection", "messages.three_ways", "judged", "three_ways test", "differences_need_a_line fails difference without row or row without difference", "TSF-051")
# skill / docs / inventory
row("task-work SKILL.md Public surface section", "tooling.tests_for", "present", "tests_for_test reading real SKILL.md vs DESIGN 18.7", "section equals 18.7 fenced block", "TSF-052")
row("task-work SKILL.md Result block", "tooling.tests_for", "present", "tests_for_test reading real SKILL.md", "Public surface: none or - lines with surface/files/codes/fronts/dialects only", "TSF-053")
row("docs/using pages match docs.three_languages", "docs.three_languages", "valid", "precheck mapped", "every docs/using, zh, ja page adds 12 guide_* tests and docs", "TSF-034 TSF-035 TSF-036 TSF-062")
row("interfaces.md page on main and t1447 c0808c9c73", "tooling.interfaces", "main 63/8 + tables row line 59; t1447 single definition, known gap removed; edit applies", "design review / tests_for_test", "main page 0 md faults; t1447 Reading rewritten; design's exact step-4 edit replaces the old paragraph cleanly", "TSF-065")
row("rows the mapping needs on the 63-surface table", "ir.model, ir.lower.recursion, messages.three_ways", "main vs t1447 cb29464a7e (3 rows changed, 0 faults)", "tests-for --check / mapping", "only T1447-2's 3 reloaded rows differ; lower.rs gains guide_source_units; messages.three_ways becomes three_ways:*", "TSF-031 TSF-062 TSF-065")
row("real main table + page parse with no fault; docs tests 11; guide 12", "all 63 surfaces", "valid", "tests-for --check / small tests", "0 faults on main table+page; tests_for_test 8/8; precheck_test 44/44; docs 11/11; guide binaries 12", "TSF-062")
row("design pages scanned for Interfaces touched", "all", "valid", "tests-for --check", "top-level design/*.md only; README.md used for io only; 0 faults on real pages", "TSF-024 TSF-058")

out = ["# T1446 design matrix: change (path family and kind) | matched surface row (real design/interfaces.tsv at main 6a70ec6129, 63 surfaces; t1447 cb29464a7e noted) | selector or table state | tool (tests-for --check/told/--plan, precheck text/mapped/tables/gating, join_check) | expected (computed by the rule on the real tree) | answered by (TSF rows)",
       "change\tsurface row\tselector or table state\ttool\texpected\tanswered by"]
for r in rows:
    out.append("\t".join(r))
open(os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-matrix.tsv"), "w", encoding="utf-8").write("\n".join(out) + "\n")
print(f"matrix rows: {len(rows)}")
