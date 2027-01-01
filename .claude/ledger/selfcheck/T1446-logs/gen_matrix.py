#!/usr/bin/env python3
"""Writes selfcheck/T1446-matrix.tsv: the combinations of the T1446 design (change x surface row x selector x tool), each
answered by the TSF rows of design/cases/tests-for.tsv, or none: with the reason."""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1446-matrix.tsv")
HEADER = ["# T1446 design matrix: change (path family and kind) | surface row (match state) | selector or table state | tool "
          "(tests-for --check/told/--plan, precheck text/mapped/tables/precheck.sh) | expected | answered by (TSF rows or none: why)"]
ROWS = [
    # A. reading the inventory table
    ("any change", "design/interfaces.tsv absent", "valid", "tests-for --check/told", "no surface rows, no fault", "TSF-017"),
    ("any change", "row matches exactly", "test:<crate>", "tests-for told", "whole crate command", "TSF-002 TSF-007"),
    ("any change", "row matches exactly", "test:<crate>:<target>", "tests-for told", "whole test binary", "TSF-008"),
    ("any change", "row matches exactly", "test:<crate>:<target>::<fn>", "tests-for told", "named test function", "TSF-009"),
    ("any change", "row matches exactly", "test:<crate>:<target>::<fn>[case]", "tests-for --check", "accepted: function before [case]", "TSF-054"),
    ("any change", "row matches directory prefix", "valid", "tests-for told", "all files below the directory", "TSF-003"),
    ("any change", "path glob * one segment", "valid", "tests-for --check", "matches files in that segment only", "TSF-004"),
    ("any change", "path glob ** across segments", "valid", "tests-for --check", "matches nested files", "TSF-005"),
    ("any change", "two rows match", "valid", "tests-for told", "union, no repeated command, reasons name each surface and path", "TSF-006 TSF-055"),
    ("any change", "no row matches", "valid", "tests-for --check/told", "unchanged tests-for.tsv mapping only", "TSF-018 TSF-045"),
    ("any change", "row matches, *.kg glob entry", "test:parser + three_ways:<names>", "tests-for --check/told", "matches a .kg under the glob", "TSF-027"),
    ("any change", "header/comments/blank lines", "valid", "tests-for --check", "header read, comments and blank lines skipped", "TSF-001"),
    # B. selectors
    ("any change", "matched row", "three_ways:<names>", "tests-for told/--plan", "one COBALTITE_THREE_WAYS command, names comma merged", "TSF-010"),
    ("any change", "matched row", "three_ways:*", "tests-for told/--plan", "whole three_ways left to the full test", "TSF-011 TSF-041"),
    ("any change", "matched row", "docs", "tests-for told/--plan", "DOCUMENTS command; rules step runs it", "TSF-012 TSF-042"),
    ("any change", "matched row", "golden:full", "tests-for told/--plan", "golden command printed, left to the full test", "TSF-013 TSF-041"),
    ("any change", "matched row", "script:<path>", "tests-for told/--plan", "python3 <path>", "TSF-014"),
    ("any change", "matched row", "oracle:<fn>", "tests-for told/--plan", "database run; precheck skip line", "TSF-015 TSF-041"),
    ("any change", "matched row", "tables", "tests-for told/--plan", "python3 tools/dev/precheck.py tables", "TSF-016"),
    ("any change", "matched row", "three_ways:<name forms>", "tests-for --check", "test file, cases file, case id, generated::*, text accepted", "TSF-054"),
    ("any change", "matched row", "unknown selector", "tests-for --check", "fault: is not a selector", "TSF-023"),
    ("any change", "matched row", "test:<crate> without crate", "tests-for --check", "fault: names no crate", "TSF-023"),
    ("any change", "matched row", "test:<crate>:<target> without target", "tests-for --check", "fault: names no test target", "TSF-023"),
    ("any change", "matched row", "test:<crate>:<target>::<fn> without function", "tests-for --check", "fault: names no test", "TSF-023"),
    ("any change", "matched row", "script:<path> without file", "tests-for --check", "fault: names no script", "TSF-023"),
    ("any change", "matched row", "oracle:<fn> without function", "tests-for --check", "fault: names no oracle test", "TSF-023"),
    ("any change", "matched row", "three_ways:<name> without file/test", "tests-for --check", "fault: names no three_ways name", "TSF-023"),
    # C. row faults and Interfaces touched
    ("any change", "row with bad surface id / duplicate", "valid", "tests-for --check", "fault: not lowercase dotted / is there twice", "TSF-019"),
    ("any change", "row with bad consumer", "valid", "tests-for --check", "fault: consumer is not one of the consumers", "TSF-020"),
    ("any change", "row path matches no file", "valid", "tests-for --check", "fault: path matches no file of the tree", "TSF-021"),
    ("any change", "row evidence is no file or empty directory", "valid", "tests-for --check", "fault: evidence is not a file or a non-empty directory", "TSF-022"),
    ("design page change", "design/*.md Interfaces touched", "unknown surface id", "tests-for --check", "fault: Interfaces touched names surface, which the table does not have", "TSF-024"),
    ("design page change", "design/*.md Interfaces touched", "known surface id", "tests-for --check", "no fault", "TSF-024"),
    # D. the three families
    ("grammar: crates/cobaltite-grammars/kg/Cobol.kg", "grammar.cobol", "test:grammars test:parser test:rules:every_form golden:full three_ways:<names> docs", "tests-for told/--plan", "parser tests (diagrams pinned counts included), every_form, docs, three_ways selection; golden left to full", "TSF-026 TSF-025"),
    ("grammar: any crates/cobaltite-grammars/kg/*.kg", "grammar.* row glob", "valid", "tests-for --check", "the .kg matches the row with the glob entry", "TSF-027"),
    ("parser: crates/cobaltite-parser/src/parser.rs", "parser.core", "test:parser three_ways:compile.rs", "precheck mapped", "whole cobaltite-parser (supersedes --lib), selection, docs/every_form from rules step", "TSF-028 TSF-039"),
    ("parser: crates/cobaltite-parser/src/parser.rs", "parser.diagrams", "test:parser:diagrams test:rules:every_form docs script", "precheck mapped", "diagrams test via parser crate or target; rules step runs every_form/docs", "TSF-008 TSF-039 TSF-042"),
    ("ir: crates/cobaltite-ir/src/undefined.rs", "ir.undefined", "test:interp:mf_hostfd test:java:mf_hostfd test:cli:compile three_ways:compile.rs,with_data.rs,...", "precheck mapped", "interp/java whole test targets, concrete three_ways selection (run/compiled/Java)", "TSF-029 TSF-030"),
    ("ir: crates/cobaltite-ir/src/undefined.rs", "ir.undefined + ir.place.size", "three_ways concrete (after row edit)", "tests-for told", "concrete selection not *", "TSF-029 TSF-030"),
    ("java: crates/cobaltite-java/src/areas.rs", "java.areas", "three_ways concrete (after row edit)", "precheck mapped", "selection runs in precheck, no * left", "TSF-030"),
    ("java: crates/cobaltite-java/src/areas.rs", "java.areas (as committed: three_ways:*)", "three_ways:*", "precheck mapped", "skip line: whole run left to batch; concrete selection required by T1446", "TSF-011 TSF-041"),
    ("java: crates/cobaltite-java/src/Cobol.java", "java.runtime", "test:java arithmetic/strings/table/directive cases + three_ways concrete", "precheck mapped", "java tests + concrete selection", "TSF-030 TSF-010"),
    ("lowering: crates/cobaltite-ir/src/lower.rs", "ir.model + ir.lower.recursion", "test:cli:reads test:semantics:forbidden three_ways:compile.rs,objects.rs", "precheck mapped", "semantics, reads (not-lowered table), selection", "TSF-031"),
    ("lowering: crates/cobaltite-semantics/src/source_units.rs", "semantics.source_units", "test:semantics test:cli:source_units ...", "tests-for told", "source-units tests from the row", "TSF-028 TSF-031"),
    ("messages: crates/cobaltite-rules/unspecified/calls.toml", "messages.uca", "tables three_ways:unspecified.rs,... docs", "precheck mapped", "tables check, selection, docs; tables check runs in rules step", "TSF-032 TSF-016 TSF-042"),
    ("messages: apps/cobaltite-cli/src/unspecified.rs", "messages.cli (row added)", "test:cli:* tables three_ways:<names> docs", "precheck mapped", "cli tests, tables, selection", "TSF-033"),
    ("messages: apps/cobaltite-cli/src/run.rs", "cli.commands", "valid", "tests-for told", "existing tests-for row (input with_data settings)", "TSF-045"),
    ("tables: apps/cobaltite-cli/tests/three_ways/differences.tsv", "messages.three_ways", "three_ways:<program> tables", "tests-for told/precheck mapped", "changed program selected; tables check; whole three_ways skip only when three_ways:*", "TSF-037 TSF-041"),
    ("tables: apps/cobaltite-cli/tests/three_ways/messages.tsv", "messages.three_ways", "tables", "precheck mapped", "tables check from surface; no program selected by a comment change", "TSF-038"),
    ("tables: apps/cobaltite-cli/tests/three_ways/not_yet.tsv", "messages.three_ways", "tables", "precheck mapped", "tables check; existing crates step runs the three_ways test binary", "TSF-038"),
    ("tables: apps/cobaltite-cli/tests/reads/not-lowered.tsv", "messages.not_lowered", "tables test:cli:reads", "precheck mapped", "reads test + tables check", "TSF-037 TSF-031"),
    # E. docs family
    ("docs: docs/using/other-results.md (en)", "docs.three_languages", "docs + tests reading the page", "tests-for told/precheck mapped", "zh/ja block-parity reading tests and docs", "TSF-034"),
    ("docs: docs/zh/using/other-results.md alone", "docs.three_languages", "docs + reading tests", "precheck mapped/text", "same reading tests; language check allows one translation", "TSF-035"),
    ("docs: docs/using/gui-features.md (no reading test)", "docs.three_languages", "docs", "tests-for told", "docs command only", "TSF-036"),
    ("docs: docs/using/other-results.md", "docs.three_languages", "three_ways:<names>", "tests-for told", "none: a docs page names no three_ways selector; docs family is reading tests + docs", "none: docs pages are pinned by reading tests and the docs command, not three_ways"),
    ("docs: docs/using/other-results.md", "no row matches", "valid", "precheck mapped", "reading tests still come from page(); no surface needed", "TSF-034 TSF-018"),
    # F. precheck plan, dedupe, order
    ("any source change", "matched row", "test:<crate> supersedes crates --lib", "precheck mapped", "whole crate emitted once; --lib of that crate dropped", "TSF-039"),
    ("any source change", "matched row", "test:<target>::<fn> already in cases", "precheck mapped", "named function not repeated", "TSF-040"),
    ("any source change", "matched row", "golden:full / three_ways:* / oracle", "precheck mapped", "skip lines, not run; named in the report", "TSF-041"),
    ("any source change", "matched row", "docs / every_form / docs_contents / tests_for_test.py / tables", "precheck mapped", "covered by the rules step, not repeated", "TSF-039 TSF-042"),
    ("any source change", "row with fault", "bad selector", "precheck text/tests", "text fails via tests-for --check before mapped tests start", "TSF-043"),
    ("test file changed", "no surface", "valid", "precheck mapped", "existing crates/cases plan unchanged (whole changed test binary)", "TSF-044"),
    ("case file changed", "no surface", "valid", "precheck mapped", "existing COBALTITE_CASES plan unchanged", "TSF-044"),
    ("source with no mapping", "no surface", "valid", "precheck mapped", "same plan as today (--lib of the changed crate)", "TSF-045"),
    ("any change", "matched row", "python3 script not in rules step", "precheck mapped", "python line run and counted", "TSF-014 TSF-042"),
    ("any change", "matched row", "unknown syntax", "precheck mapped", "none: mapped reads only the selector grammar; an unknown selector is a text-step fault first", "none: a bad selector stops precheck text (TSF-043) before mapped is called"),
    # G. tables check
    ("tables check", "four table files", "valid tables", "precheck.py tables", "exit 0, no fault", "TSF-046"),
    ("not_yet.tsv", "row columns/way/count/duplicate", "bad", "precheck.py tables", "fault at row: columns, empty cell, way, count, twice", "TSF-047"),
    ("messages.tsv", "row columns/way/(not MF)/duplicate", "bad", "precheck.py tables", "fault at row: columns, empty cell, way, twice", "TSF-048"),
    ("differences.tsv", "program format/dead path/missing test/generated", "bad/good", "precheck.py tables", "fault for bad program; generated:: accepted", "TSF-049"),
    ("reads/not-lowered.tsv", "program id", "not a program of the folders", "precheck.py tables", "fault: is in no tests/compile, tests/flow/programs or tests/graph/cases folder", "TSF-050"),
    ("three_ways selection", "difference without a row / row with no difference", "judged by three_ways", "three_ways test", "difference without a row fails; a row for a program that ran with no difference fails; stale not_yet/messages rows only in the full run", "TSF-051"),
    ("three_ways selection", "dialect-scoped grammar change", "three_ways:dialect:MF", "any tool", "none: no dialect selector; three_ways cannot select by dialect (design/interfaces.md known gap); rows name files/tests covering the dialects", "none: COBALTITE_THREE_WAYS has no dialect form; the inventory rows name the covering files/tests (T1447 known gap)"),
    ("three_ways selection", "selection name matches no program", "bad", "three_ways test", "three_ways itself fails: no program for the name", "TSF-054"),
    # H. skill
    ("task-work skill", "Public surface checklist", "present", "text", "checklist names shared files, grammar, lowering, Java mirror, messages", "TSF-052"),
    ("task-work skill Result", "Public surface block", "present", "text", "Result carries surface ids changed, consumers, and changed shared files", "TSF-053"),
]

with open(OUT, "w", encoding="utf-8") as f:
    f.write("\n".join(HEADER) + "\n")
    f.write("\t".join(["change", "surface row", "selector or table state", "tool", "expected", "answered by"]) + "\n")
    for r in ROWS:
        f.write("\t".join(r) + "\n")
print(f"{len(ROWS)} matrix rows -> {OUT}")
