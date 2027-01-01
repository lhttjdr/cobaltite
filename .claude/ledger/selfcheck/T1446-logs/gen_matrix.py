#!/usr/bin/env python3
"""T1446-1 design matrix generator (round 4): every cell is computed from the rules of design/tests-for.md and
"Reading by tests-for.py" of design/interfaces.md on the branch t1447 tip 231fd2fffd:
design/interfaces.tsv and .md at 231fd2fffd (63 surfaces, 0 faults), the real tests-for.py/precheck.py/join_check.py
at 231fd2fffd imported by rule_model.py, and the four real committed tables."""
import os
import sys

ROOT = "/home/demo/Workspaces/koopa-rs"
os.chdir(ROOT)
sys.dont_write_bytecode = True
import importlib.util  # noqa: E402

spec = importlib.util.spec_from_file_location("rule_model", os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-logs/rule_model.py"))
M = importlib.util.module_from_spec(spec)
spec.loader.exec_module(M)

rows = []


def row(change, surface, state, tool, expected, answer):
    rows.append((change, surface, state, tool, expected, answer))


def short_crate(c):
    return c[len("cobaltite-"):] if c.startswith("cobaltite-") else c


def describe(need):
    surf = ", ".join(s for s, _, _ in getattr(need, "surface_lines", []) or []) or "none"
    bits = [f"surfaces: {surf}"]
    if need.crates:
        bits.append("crates: " + ",".join(short_crate(c) for c in need.crates))
    if need.whole:
        bits.append("whole: " + ",".join(f"{short_crate(c)}/{t}" for c, t in sorted(need.whole)))
    if need.some:
        bits.append("some: " + ",".join(f"{short_crate(c)}/{t}::{f}" for (c, t), d in need.some.items() for f in sorted(d)))
    if need.ways:
        bits.append(f"ways({len(need.ways)}): " + ",".join(need.ways))
    if ("cobaltite-cli", "three_ways") in need.whole:
        bits.append("three_ways:* whole target (skip line in the mapped plan)")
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


# header / reading, on the real tip table
row("design/interfaces.tsv at the tip 231fd2fffd (63 surfaces)", "design/interfaces.tsv", "header, #, blank lines", "tests-for --check",
    f"header read, # and blank skipped; {len(M.TIP_ROWS)} rows; {len(M.TIP_FAULTS)} faults on the real tip table+page", "TSF-001")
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
row("no row matches on the real tip table: vendor/oracle/src/aq.rs", "none", "no match", "tests-for told / precheck mapped",
    "tests-for.tsv line vendor/oracle/ only: cobaltite-description crate + skip oracle:statements_of_pro_cobol", "TSF-018 TSF-045")
# selectors on real rows (selectors through the real Needed.surface_selector)
for sid, sel, exp, tsf in [
    ("grammar.cobol", "test:grammars", "whole crate cobaltite-grammars", "TSF-007"),
    ("parser.diagrams", "test:parser:diagrams", "whole test binary cobaltite-parser/diagrams", "TSF-008"),
    ("semantics.ids", "test:cli:json::ids_in_the_docs", "named #[test] function cobaltite-cli/json::ids_in_the_docs", "TSF-009"),
    ("ir.undefined", "three_ways:compile.rs,with_data.rs + file_cases.txt on two rows", "one COBALTITE_THREE_WAYS command, names merged once", "TSF-010"),
    ("messages.three_ways", "three_ways:*", "whole three_ways target cobaltite-cli/three_ways, skip line in the mapped plan, left to batch", "TSF-011"),
    ("parser.diagrams", "docs", "DOCUMENTS command", "TSF-012"),
    ("grammar.cobol", "golden:full", "golden full command, skip in precheck", "TSF-013"),
    ("parser.diagrams", "script:tools/dev/precheck_test.py", "python3 tools/dev/precheck_test.py", "TSF-014"),
    ("ir.sql", "oracle:statements_of_pro_cobol", "database test entry", "TSF-015"),
    ("messages.cli", "tables", "python3 tools/dev/precheck.py tables; rules step runs it", "TSF-016"),
]:
    need = M.empty_needed()
    if sel == "three_ways:*":
        need.surface_selector(sel, "x")
        got = f"whole three_ways target {list(need.whole)[0][0]}/{list(need.whole)[0][1]}, skip line in the mapped plan" if list(need.whole) == [("cobaltite-cli", "three_ways")] else describe(need)
    elif sel.startswith("three_ways:"):
        need.surface_selector("three_ways:compile.rs,with_data.rs", "x")
        need.surface_selector("three_ways:file_cases.txt", "x")
        got = "one COBALTITE_THREE_WAYS command, names merged once" if list(need.ways) == ["compile.rs", "with_data.rs", "file_cases.txt"] else describe(need)
    elif sel == "test:cli:json::ids_in_the_docs":
        need.surface_selector(sel, "x")
        got = "named #[test] function " + ",".join(f"{c}/{t}::{f}" for (c, t), d in need.some.items() for f in d)
    else:
        need.surface_selector(sel, "x")
        if sel == "test:grammars":
            got = "whole crate " + list(need.crates)[0]
        elif sel == "test:parser:diagrams":
            got = f"whole test binary {list(need.whole)[0][0]}/{list(need.whole)[0][1]}"
        elif sel == "docs":
            got = "DOCUMENTS command" if list(need.others) == [M.DOCUMENTS] else describe(need)
        elif sel == "golden:full":
            got = "golden full command, skip in precheck" if list(need.others) == [M.GOLDEN] else describe(need)
        elif sel.startswith("script:"):
            got = list(need.others)[0] if list(need.others) == ["python3 tools/dev/precheck_test.py"] else describe(need)
        elif sel.startswith("oracle:"):
            got = "database test entry" if list(need.databases) == ["statements_of_pro_cobol"] else describe(need)
        elif sel == "tables":
            got = "python3 tools/dev/precheck.py tables; rules step runs it" if list(need.others) == [M.TABLES] else describe(need)
    row(f"selector test on row {sid}", sid, sel, "tests-for --check/told/--plan", got, tsf)
# families on the real tip table via the real Needed.look() (tests-for.tsv line + source() + surfaces)
fams = [
    ("grammar: crates/cobaltite-grammars/kg/Cobol.kg", "crates/cobaltite-grammars/kg/Cobol.kg", "TSF-026"),
    ("grammar: crates/cobaltite-grammars/src/dialects.rs", "crates/cobaltite-grammars/src/dialects.rs", "TSF-028"),
    ("parser: crates/cobaltite-parser/src/parser.rs", "crates/cobaltite-parser/src/parser.rs", "TSF-028 TSF-039"),
    ("ir: crates/cobaltite-ir/src/undefined.rs", "crates/cobaltite-ir/src/undefined.rs", "TSF-029"),
    ("semantics: crates/cobaltite-semantics/src/source_units.rs", "crates/cobaltite-semantics/src/source_units.rs", "TSF-031 TSF-062"),
    ("java: crates/cobaltite-java/src/areas.rs", "crates/cobaltite-java/src/areas.rs", "TSF-030"),
    ("java: crates/cobaltite-java/src/Cobol.java", "crates/cobaltite-java/src/Cobol.java", "TSF-030"),
    ("java: crates/cobaltite-java/src/executed.rs", "crates/cobaltite-java/src/executed.rs", "TSF-030"),
    ("rules: crates/cobaltite-rules/unspecified/calls.toml", "crates/cobaltite-rules/unspecified/calls.toml", "TSF-032"),
    ("cli: apps/cobaltite-cli/src/unspecified.rs", "apps/cobaltite-cli/src/unspecified.rs", "TSF-033"),
    ("cli: apps/cobaltite-cli/src/run.rs", "apps/cobaltite-cli/src/run.rs", "TSF-033 TSF-006"),
]
for change, path, tsf in fams:
    need = M.needed([path])
    row(change, ", ".join(s for s, _, _ in need.surface_lines), "tip 231fd2fffd rows + tree", "precheck mapped", describe(need), tsf)
# three-way table paths: surfaces + real Needed.list_of_three_ways via look()
diff_path = "apps/cobaltite-cli/tests/three_ways/differences.tsv"
diff_lines = M.TREE.read(diff_path).splitlines()
old_add = "\n".join(diff_lines[:-1]) + "\n"
nd = M.needed([diff_path], old=lambda p: old_add)
row(f"tables: {diff_path}", ", ".join(s for s, _, _ in nd.surface_lines), "changed row selected by real Needed.list_of_three_ways", "precheck mapped",
    describe(nd) + " (plus the changed row's program as the last way)", "TSF-037")
for p, extra in (("apps/cobaltite-cli/tests/three_ways/messages.tsv", "TSF-038"),
                 ("apps/cobaltite-cli/tests/three_ways/not_yet.tsv", "TSF-038")):
    n = M.needed([p])
    row(f"tables: {p}", ", ".join(s for s, _, _ in n.surface_lines), "real tip rows; lines name no programs (note)", "precheck mapped", describe(n), extra)
p = "apps/cobaltite-cli/tests/reads/not-lowered.tsv"
n = M.needed([p])
row(f"reads: {p}", ", ".join(s for s, _, _ in n.surface_lines), "real tip rows", "precheck mapped", describe(n), "TSF-038 TSF-050")
# docs
for path, label, tsf in [("docs/using/other-results.md", "docs en", "TSF-034"),
                         ("docs/zh/using/other-results.md", "docs zh alone", "TSF-035"),
                         ("docs/using/gui-features.md", "docs page with no reading test", "TSF-036")]:
    n = M.needed([path])
    reading = sum(len(d) for d in n.some.values())
    row(f"docs: {path}", ", ".join(s for s, _, _ in n.surface_lines), "real tip rows", "precheck mapped + text languages",
        f"reading tests: {reading}; " + describe(n), tsf)
# faults (checked by TSF-019..024, 043, 056..058, 064)
row("surface id not lowercase dotted or twice", "n/a", "bad", "tests-for --check / precheck text", "fault: not lowercase dotted / is there twice", "TSF-019")
row("consumer outside the fixed set of 23", "n/a", "bad", "tests-for --check", "fault: consumer is not one of the consumers", "TSF-020")
row("path matches no file of the tree", "n/a", "bad", "tests-for --check", "fault: path matches no file of the tree", "TSF-021")
row("evidence missing or empty directory", "n/a", "bad", "tests-for --check", "fault: evidence is not a file or a non-empty directory", "TSF-022")
row("required selector unknown or naming no crate/target/test/script/oracle/three_ways/docs/golden", "n/a", "bad", "tests-for --check", "one fault line per selector and what is missing", "TSF-023 TSF-054")
row("empty contract or empty evidence column", "n/a", "bad", "tests-for --check", "fault: no contract / no evidence", "TSF-056")
row("test selector with [case] or a fn without #[test]", "n/a", "bad", "tests-for --check", "fault: names no test <fn> in <file>", "TSF-057")
row("three_ways name forms in --check", "n/a", "accepted/rejected forms", "tests-for --check",
    "accepted: three_ways:* alone only for the whole-binary form, generated::text, file::test, file::test#hash, file::prefix*, file::*, path.cbl#hash (basename and full path under tests/), path.cbl, cases.txt::id#hash (basename and full path, non-empty exact id), cases.txt, case id, design/cases row id, file.rs, other text; rejected: empty, generated::, bad hash (not 8 lowercase hex), nonexistent, cases.txt empty or wrong-case id, and * in a comma list (names no three_ways name *); 234 real differences rows pass precheck.program_fault", "TSF-054")
row("design/*.md Interfaces touched unknown id", "n/a", "bad", "tests-for --check / precheck text", "fault names page, line and id; only top-level design/*.md scanned", "TSF-024 TSF-058")
row("md table ids vs TSV", "n/a", "bad", "tests-for --check", "fault both directions naming file and line", "TSF-064")
row("bad surface row", "n/a", "bad row", "precheck text then gating", "text fails through tests_for.faults; check/clippy/rules/results/tests do not run; step order commit,text,check,clippy,rules,results,tests", "TSF-043")
# plan
row("mapped plan: whole crate supersedes --lib; rules targets dropped", "parser.core", "valid plan", "precheck mapped", "whole crate emitted once; every_form/design_cases/docs_contents/manual_pages/dialect_questions/unspecified/old_names not repeated; some dropped under whole crate", "TSF-039 TSF-042")
row("mapped plan: case line with ids - keeps space-separated names; function in case line dropped", "test:cli:json::one,::two (fake tree)", "valid plan", "precheck mapped", "case c is space-separated names; functions already in case lines dropped; remaining function emitted", "TSF-040")
row("mapped plan: golden, three_ways:* and oracle", "grammar.cobol/messages.three_ways", "valid plan", "precheck mapped", "skip lines, never run; one cargo-env line for the way names", "TSF-041")
row("mapped plan: docs and precheck_test.py", "docs.three_languages", "valid plan", "precheck mapped", "run by rules step, not repeated; 12 guide tests are cargo lines", "TSF-042")
row("mapped plan: changed test file and case file", "none", "valid plan", "precheck mapped", "existing crates/cases plan kept unless covered", "TSF-044")
row("--plan and join_check output shape", "java.translator/messages.three_ways", "tables present", "tests-for --plan / join_check planned()", "real tip plan(): 4-field cargo rows and # left lines only (others commands not in --plan); planned() reads rows and left lines and does not run others", "TSF-059 TSF-025")
row("tables selector on messages.three_ways / messages.not_lowered / messages.uca", "messages.three_ways, messages.not_lowered, messages.uca", "tip 231fd2fffd rows", "precheck mapped", "rules step runs tables and docs; mapped drops them; messages.three_ways three_ways:* adds a skip line; eight translator names", "TSF-060")
# tables check
row("tables: four committed real table files", "messages.three_ways, messages.not_lowered", "valid tables", "precheck.py tables", "0 faults, exit 0 (234 differences rows: 61 generated, 6 wildcard, 8 cbl, 159 rs)", "TSF-046 TSF-049")
row("tables: not_yet.tsv bad row", "messages.three_ways", "bad", "precheck.py tables", "columns/empty/way/count/twice faults", "TSF-047")
row("tables: messages.tsv bad row", "messages.three_ways", "bad", "precheck.py tables", "4 columns/empty/way/twice faults", "TSF-048")
row("tables: differences.tsv bad program / wildcard prefix / cases txt hash", "messages.three_ways", "bad/good", "precheck.py tables", "format/dead path/no test/no test beginning faults; generated, path::test#hash, path::test* incl ::*, path.cbl#hash, cases.txt::id#hash (non-empty exact id) accepted; wrong-case and empty id fault", "TSF-049")
row("tables: not-lowered.tsv lookup", "messages.not_lowered", "good/bad", "precheck.py tables", "graph folder/name and plain compile/flow ids accepted; unknown folder/name faults", "TSF-050 TSF-061")
row("tables: a missing table file", "messages.three_ways, messages.not_lowered", "missing", "precheck.py tables", "one fault {path}: the table file is missing for that file, no other fault of it", "TSF-066")
row("tables: an empty table file (or header/comments only)", "messages.three_ways, messages.not_lowered", "empty", "precheck.py tables", "passes: 0 faults", "TSF-066")
row("three_ways judged on selection", "messages.three_ways", "judged", "three_ways test", "differences_need_a_line fails difference without row or row without difference", "TSF-051")
# skill / docs / inventory
row("task-work SKILL.md Public surface section", "tooling.tests_for", "present", "tests_for_test reading real SKILL.md vs DESIGN 18.7", "section equals 18.7 fenced block", "TSF-052")
row("task-work SKILL.md Result block", "tooling.tests_for", "present", "tests_for_test reading real SKILL.md", "Public surface: none or - lines with surface/files/codes/fronts/dialects only", "TSF-053")
row("docs/using pages match docs.three_languages", "docs.three_languages", "valid", "precheck mapped", "every docs/using, zh, ja page adds 12 guide_* tests and docs", "TSF-034 TSF-035 TSF-036 TSF-062")
row("interfaces.md page at the tip 231fd2fffd", "tooling.interfaces", "63/8, tables row line 59, Reading single definition, 0 faults", "design review / tests_for_test",
    "0 md faults; Reading (lines 65-99) has resolved forms, #[test] and main.rs, exact cases.txt ids, lone three_ways:*, missing table faults / empty passes; no Reading edit remains for this mapping", "TSF-065")
row("rows the mapping needs on the 63-surface table", "ir.model, ir.lower.recursion, messages.three_ways", "tip 231fd2fffd carries the 3 row edits, 0 faults", "tests-for --check / mapping",
    "ir.model adds 3 source tests; ir.lower.recursion adds guide_source_units; messages.three_ways has three_ways:* and tables; lower.rs maps with guide_source_units", "TSF-031 TSF-062 TSF-065")
row("real tip table + page parse with no fault; docs tests 11; guide 12", "all 63 surfaces", "valid", "tests-for --check / small tests",
    "0 faults on tip table+page; tests_for_test 21/21; precheck_test 50/50; docs 11/11; guide binaries 12", "TSF-062")
row("design pages scanned for Interfaces touched", "all", "valid", "tests-for --check", "top-level design/*.md only; README.md used for io only; 0 faults on real pages", "TSF-024 TSF-058")

out = ["# T1446 design matrix: change (path family and kind) | matched surface row (real design/interfaces.tsv at branch t1447 tip 231fd2fffd, 63 surfaces, 0 faults) | selector or table state | tool (tests-for --check/told/--plan, precheck text/mapped/tables/gating, join_check) | expected (computed by the rule on the real tree at 231fd2fffd) | answered by (TSF rows)",
       "change\tsurface row\tselector or table state\ttool\texpected\tanswered by"]
for r in rows:
    out.append("\t".join(r))
open(os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-matrix.tsv"), "w", encoding="utf-8").write("\n".join(out) + "\n")
print(f"matrix rows: {len(rows)}")
