#!/usr/bin/env python3
"""Writes selfcheck/T1467-cases.tsv: the PCK rows in the 9-column format of design/README.md, the exact file the code
task copies to design/cases/precheck.tsv. Script rows carry n/a n/a n/a for run/compiled/java and state ok."""
import os

SOURCE = 'ours: design/precheck.md, "The gate"'
P = "tools/dev/precheck_test.py::"
TF = "tools/dev/tests_for_test.py::"
ROWS = [
    ("PCK-001", "A design change (no product code under crates/ or apps/, a selfcheck path or a Design subject) adds a strings-family program and row marked right/yes/ok",
     "three errors, one for each new right (run/compiled/java)", P + "test_a_design_change_may_not_mark_a_case_right"),
    ("PCK-002", "The same design change marks run/compiled right and java refused with `--- not yet`, row java yes",
     "three errors: tree-today for the new run and compiled, agreement for java yes vs refused", P + "test_changed_row_and_program_agree"),
    ("PCK-003", "A design change adds a strings-family program with every way refused and one `--- not yet` line of two or more words, row no/no/no",
     "no error: not-yet marks are excluded from R3", P + "test_not_yet_marks_are_excluded"),
    ("PCK-004", "A design change adds a strings-family program run/compiled right, java wrong with `--- seen`, row state defect",
     "two errors for the new run/compiled right; `wrong` is excluded", P + "test_a_design_change_may_not_mark_a_case_right"),
    ("PCK-005", "Existing case id: base run/compiled right, java refused; design change marks java wrong with `--- seen`, row state defect",
     "no error: a downgrade of a way, body unchanged", P + "test_unchanged_right_and_not_yet_downgrades_pass"),
    ("PCK-006", "Existing case id unchanged; only its design/cases row changes (state ok to refused, same cells)",
     "no error: the block is not changed; no row/program disagreement", P + "test_unchanged_right_and_not_yet_downgrades_pass"),
    ("PCK-007", "Existing case id keeps run/compiled/java right, its program body changes, design change",
     "three errors, one per right way: the body at the base differs", P + "test_a_design_change_may_not_mark_a_case_right"),
    ("PCK-008", "Existing case id: base java refused; design change marks java right",
     "one error: upgrade of a way the base does not have right", P + "test_a_design_change_may_not_mark_a_case_right"),
    ("PCK-009", "A design change adds a yes-family program `--- status 0 run yes compiled yes java yes` and row yes/yes/yes",
     "three errors, one for each new yes", P + "test_a_design_change_may_not_mark_a_case_right"),
    ("PCK-010", "A design change adds a yes-family program run/compiled yes, java no with `--- not yet (java) ...`",
     "errors for the run/compiled yes only; java no is excluded", P + "test_a_design_change_may_not_mark_a_case_right"),
    ("PCK-011", "A design change adds a yes-family program run no compiled no java no with a `--- not yet` line",
     "no error: not-yet marks excluded", P + "test_not_yet_marks_are_excluded"),
    ("PCK-012", "A design change adds a source_cases.json row with `\"state\": \"holds\"`",
     "one error: holds is a right claim", P + "test_json_and_mark_vocabulary"),
    ("PCK-013", "A design change adds a source_cases.json row with `\"state\": \"wrong\"`",
     "no error", P + "test_json_and_mark_vocabulary"),
    ("PCK-014", "A strings-family program marks a way refused with no `--- not yet` line",
     "three errors, one per refusing way (run/compiled/java)", P + "test_structure_of_a_case"),
    ("PCK-015", "A strings-family program has a `--- not yet` line of one word",
     "three errors, one per refusing way: two words or more", P + "test_structure_of_a_case"),
    ("PCK-016", "A `--- not yet (run) ...` line for a way marked right",
     "one error: the line is for no refusing way", P + "test_structure_of_a_case"),
    ("PCK-017", "A yes-family mark outside the vocabulary (java maybe)",
     "one error: java is maybe, not one of the family words", P + "test_json_and_mark_vocabulary"),
    ("PCK-018", "A source_cases.json row with `\"state\": \"ok\"`",
     "one error: state is not holds or wrong", P + "test_json_and_mark_vocabulary"),
    ("PCK-019", "Changed row says java yes, changed program same id says java refused",
     "one agreement error naming the row file, id, way and mark", P + "test_changed_row_and_program_agree"),
    ("PCK-020", "Changed row says java no state ok, same-id program (block unchanged) says java right",
     "one agreement error", P + "test_changed_row_and_program_agree"),
    ("PCK-021", "A change with code under crates/ adds a program marked right and a row, run with --no-tests",
     "no error: a code change may skip the tests step and is checked by the tests step", P + "test_a_code_change_is_not_refused_by_the_text_gate"),
    ("PCK-022", "The same with row and program changed together, row yes program right",
     "no error", P + "test_a_code_change_is_not_refused_by_the_text_gate"),
    ("PCK-023", "A unit fix (no product code, no selfcheck, subject not Design) changes a case program body and keeps its right marks",
     "no text error: not a design change; case-state prints the run command", P + "test_a_unit_fix_of_case_programs_is_not_a_design_change"),
    ("PCK-024", "A unit fix (no product code, no selfcheck, subject not Design) upgrades java refused to right",
     "no text error; case-state prints the run command for the changed id", P + "test_a_unit_fix_of_case_programs_is_not_a_design_change"),
    ("PCK-025", "A docs-only change",
     "no error; case-state says no executable case file changed", P + "test_case_state_command"),
    ("PCK-026", "Design predicate: no product code and a path under .claude/ledger/selfcheck/",
     "design_change is true", P + "test_design_change_needs_no_code_and_a_design_mark"),
    ("PCK-027", "Design predicate: no product code and a commit subject starting with Design",
     "design_change is true", P + "test_design_change_needs_no_code_and_a_design_mark"),
    ("PCK-028", "Design predicate: no product code, no selfcheck path, subject `unit: fix`",
     "design_change is false", P + "test_design_change_needs_no_code_and_a_design_mark"),
    ("PCK-029", "case-state over a range with a design change adding a right mark",
     "exits 1 with the tree-today error; no run line", P + "test_case_state_command"),
    ("PCK-030", "case-state over a range with no product code and a changed case table (downgrade only)",
     "exits 0; prints `run: COBALTITE_CASES=<ids> cargo test --locked -p <crate> --test <target> -- <functions>`", P + "test_case_state_command"),
    ("PCK-031", "case-state over a range with code under crates/ or apps/",
     "exits 0; no run line (the full test of the range covers them)", P + "test_case_state_command"),
    ("PCK-032", "case-state over a range touching no executable case file (docs only, or the two tests/.../README.md pages)",
     "exits 0 with `case-state: ok (no executable case file changed)`; a Markdown page under tests is not a case file and --no-tests is allowed", P + "test_case_state_command"),
    ("PCK-033", "A case-table-only change (a *_cases.txt and a design/cases row)",
     "mapped has a `case` line whose ids are the changed ids and whose target and function are the table's test", P + "test_a_case_table_is_in_the_mapped_plan"),
    ("PCK-034", "precheck.sh --no-tests on a design change (no product code) adding a not-yet-only refused case with `--- not yet` to strings_cases.txt and a row no/no/no",
     "whole gate with --no-tests: 1 error, the message names the case file, precheck.py text exits 1 (precheck.sh FAILED: text, exit 1); whole gate without --no-tests: 0 errors", P + "test_no_tests_is_refused_for_case_files"),
    ("PCK-035", "A change of one .cbl in apps/cobaltite-cli/tests/compile/",
     "mapped has the compile test line; executable_case_file is true for the file", P + "test_a_case_table_is_in_the_mapped_plan"),
    ("PCK-036", "A change of one design/cases row with no case program file",
     "mapped has the `case` line for the row's ids in the test named by the row", P + "test_a_case_table_is_in_the_mapped_plan"),
    ("PCK-037", "Whole-tree scan of every *_cases.txt block with R1, over all 13,580 blocks (counted as blocks in file order, repeated ids kept)",
     "0 structure errors on the tree at the commit: 638 blocks with no facts line are skipped (204 host_variable, 117 debugging_lines, 245 program_headers = 245 blocks / 48 ids, 72 screen; 16 debugging_lines blocks, 20 not-yet lines), 203 plain_write blocks read from `--- dialect`", P + "test_the_real_case_tables_are_clean"),
    ("PCK-038", "A design change changes the body of an existing source_cases.json row that stays holds",
     "one error: its program or expectation changed", P + "test_json_and_mark_vocabulary"),
    ("PCK-039", "A design change upgrades a source_cases.json row from wrong to holds with the same body",
     "one error: the base tree has it wrong", P + "test_json_and_mark_vocabulary"),
    ("PCK-040", "A row-only tools change (a design/cases row and tools/dev) run with --no-tests",
     "no error: it touches no executable case file and no product code, so --no-tests is allowed", P + "test_no_tests_is_refused_for_case_files"),
    ("PCK-041", "executable_case_file over sample paths: program folders, oracle folders, crate tests folders, case tables and fixture config against tests/*.rs, src/*.rs, design, tools, docs and the two tests/**/README.md",
     "true for all 22 case data samples and false for all 9 code, doc and Markdown samples; a change of the two README.md: touches_case false, --no-tests allowed, case-state says no executable case file changed", TF + "test_executable_case_files_survey_the_test_folders; " + P + "test_case_state_command"),
    ("PCK-042", "A design change touches one program-folder file apps/cobaltite-cli/tests/inline/a.cbl",
     "executable_case_file true, product_code false, design_change true, no R3 fault; --no-tests refused naming the file; case-state prints the mapped run lines", P + "test_a_design_change_of_a_program_folder"),
    ("PCK-043", "A range of a Design commit (not-yet row, selfcheck) and a unit-fix commit (changed body, right marks)",
     "each commit judged on its own: 0 errors; a range-level design_change would refuse the unit fix", P + "test_a_range_is_checked_commit_by_commit"),
    ("PCK-044", "A yes-family block with only `--- status 0` and a `--- not yet (java)` line (no facts line, marks {})",
     "no error: R1 skips a block with no marks; the 16 real debugging_lines blocks (20 not-yet lines) would otherwise be 20 faults", P + "test_a_block_without_a_facts_line_is_skipped"),
    ("PCK-045", "A design change adds a plain_write-family block with facts line `--- dialect MF run n/a compiled n/a java n/a told 19 21`",
     "marks are {run n/a, compiled n/a, java n/a} read from `--- dialect`: 0 errors; ways_of_case keeps its answer for all 203 plain_write blocks", P + "test_a_dialect_facts_line; tools/dev/ways_test.py::test_case_parts"),
    ("PCK-046", "A design change upgrades `run n/a` to `run yes` in a plain_write `--- dialect` facts line (body unchanged)",
     "one error: tree-today, the base tree has it n/a (R3 reads plain_write_cases.txt)", P + "test_a_dialect_facts_line"),
    ("PCK-047", "A design change changes the first of two strings-family blocks that share id X-1 (two occurrences of X-1 in file order), body changed, marks stay right/right/right",
     "three errors, one per right way: tree-today `its program or expectation changed` on the first occurrence; the second occurrence is unchanged (the earlier block is paired with its parent occurrence, not dropped and not compared with the later block of that id)", P + "test_duplicate_ids_are_paired_by_occurrence"),
    ("PCK-048", "A design change changes the first of two yes-family blocks that share id DAT-001, marks run no compiled no java no with `--- not yet`",
     "no error: the duplicate-id look-alike; both occurrences are paired by id and occurrence index, and `no` marks are excluded from R3", P + "test_duplicate_ids_are_paired_by_occurrence"),
    ("PCK-049", "A design change adds an extra occurrence of an existing id X-1 marked right/right/right with the same text as the base block; a design change removes the trailing duplicate of X-1",
     "extra occurrence: three errors `the case is new` (an occurrence with no parent counterpart is a new block); removed trailing occurrence: no error (a missing occurrence is a removed block with nothing to check)", P + "test_duplicate_ids_are_paired_by_occurrence"),
]


def main():
    out = ["id\tsituation\texpected\tsource\trun\tcompiled\tjava\ttest\tstate"]
    for id, situation, expected, test in ROWS:
        for cell in (id, situation, expected, SOURCE, test):
            assert "\t" not in cell and "\n" not in cell and cell == cell.strip(), cell
        out.append("\t".join([id, situation, expected, SOURCE, "n/a", "n/a", "n/a", test, "ok"]))
    path = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1467-cases.tsv"))
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(out) + "\n")
    print(f"wrote {os.path.relpath(path)}: {len(ROWS)} rows, 9 columns")


if __name__ == "__main__":
    main()
