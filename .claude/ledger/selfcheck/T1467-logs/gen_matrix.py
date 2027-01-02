#!/usr/bin/env python3
"""Writes selfcheck/T1467-matrix.tsv: the combinations of the case-state gate and the PCK row which answers each."""
import os
DIM = ("# dimensions: change kind (design | code+case | unit-fix | row-only-tools | range | docs-only | raw-test-doc | n/a) | "
       "case family (right-txt | yes-txt | dialect-txt | no-facts | duplicate-id | json | row+program | row only | program folder | all tables | markdown | none) | "
       "mark | base state (absent | right | refused | no | holds | wrong | n/a | run=n/a | n/a) | way (run/compiled/java | state | n/a) | "
       "command checked (text | case-state | mapped | precheck.sh | predicate)")
ROWS = [
    # change | family | mark | base | way | command | answer
    ("design", "right-txt", "new right (row+program)", "absent", "run/compiled/java", "text", "PCK-001"),
    ("design", "right-txt", "new case: run/compiled right, java refused+not-yet; row java yes", "absent", "run/compiled/java", "text", "PCK-002"),
    ("design", "right-txt", "new case: all refused+not-yet, row no", "absent", "run/compiled/java", "text", "PCK-003"),
    ("design", "right-txt", "new case: run/compiled right, java wrong+seen (defect row)", "absent", "run/compiled", "text", "PCK-004"),
    ("design", "right-txt", "right->wrong downgrade", "right", "java", "text", "PCK-005"),
    ("design", "right-txt", "row changed, block unchanged", "right", "run/compiled/java", "text", "PCK-006"),
    ("design", "right-txt", "right, body changed", "right", "run/compiled/java", "text", "PCK-007"),
    ("design", "right-txt", "refused->right upgrade", "refused", "java", "text", "PCK-008"),
    ("design", "yes-txt", "new yes (row+program)", "absent", "run/compiled/java", "text", "PCK-009"),
    ("design", "yes-txt", "new yes: run/compiled yes, java no+not-yet", "absent", "run/compiled", "text", "PCK-010"),
    ("design", "yes-txt", "new yes: all no+not-yet, row no", "absent", "run/compiled/java", "text", "PCK-011"),
    ("design", "json", "new holds", "absent", "state", "text", "PCK-012"),
    ("design", "json", "new wrong", "absent", "state", "text", "PCK-013"),
    ("design", "json", "existing holds, body changed", "holds", "state", "text", "PCK-038"),
    ("design", "json", "wrong upgraded to holds, same body", "wrong", "state", "text", "PCK-039"),
    ("design", "right-txt", "refused, no not-yet line", "absent", "run/compiled/java", "text", "PCK-014"),
    ("design", "right-txt", "not-yet one word", "absent", "run/compiled/java", "text", "PCK-015"),
    ("design", "right-txt", "not-yet for a way which is right", "right", "run", "text", "PCK-016"),
    ("design", "right-txt", "mark not in the family", "right", "java", "text", "PCK-017"),
    ("design", "json", "state not holds/wrong", "absent", "state", "text", "PCK-018"),
    ("design", "row+program", "row yes, program refused (same id)", "absent", "java", "text", "PCK-019"),
    ("design", "row+program", "row no state ok, program right (same id)", "right", "java", "text", "PCK-020"),
    ("code+case", "right-txt", "new right with code in the diff and --no-tests", "absent", "run/compiled/java", "precheck.sh", "PCK-021"),
    ("code+case", "row+program", "row yes, program right with code", "absent", "java", "text", "PCK-022"),
    ("unit-fix", "right-txt", "right unchanged, body changed", "right", "run/compiled/java", "text", "PCK-023"),
    ("unit-fix", "right-txt", "refused->right upgrade (no code, no design mark; no error)", "refused", "java", "text", "PCK-024"),
    ("docs-only", "none", "no executable case file", "n/a", "n/a", "text", "PCK-025"),
    ("n/a", "right-txt", "design predicate: selfcheck touched", "n/a", "n/a", "predicate", "PCK-026"),
    ("n/a", "right-txt", "design predicate: Design subject", "n/a", "n/a", "predicate", "PCK-027"),
    ("n/a", "right-txt", "design predicate: neither (unit subject)", "n/a", "n/a", "predicate", "PCK-028"),
    ("n/a", "right-txt", "case-state design range: new right", "absent", "java", "case-state", "PCK-029"),
    ("n/a", "right-txt", "case-state no-code range: downgrade only", "right", "java", "case-state", "PCK-030"),
    ("n/a", "right-txt", "case-state range with code: new right", "absent", "java", "case-state", "PCK-031"),
    ("n/a", "none", "case-state no executable case file (docs or tests README.md)", "n/a", "n/a", "case-state", "PCK-032"),
    ("design", "right-txt", "case-table + row change: mapped case line", "absent", "n/a", "mapped", "PCK-033"),
    ("design", "right-txt", "--no-tests on a design change adding a not-yet-only refused case+row (no product code): refused; gate without flag: 0 errors", "absent", "run/compiled/java", "precheck.sh/text", "PCK-034"),
    ("n/a", "program folder", "compile .cbl changed: mapped compile line", "n/a", "n/a", "mapped", "PCK-035"),
    ("design", "row only", "row-only design change: mapped case line", "absent", "n/a", "mapped", "PCK-036"),
    ("n/a", "all tables", "whole tree scan of every *_cases.txt block", "n/a", "run/compiled/java/check/graph", "text", "PCK-037"),
    ("row-only-tools", "row only", "row + tools change with --no-tests: allowed", "n/a", "n/a", "precheck.sh", "PCK-040"),
    ("n/a", "program folder", "executable_case_file over folder samples incl. two tests/**/README.md", "n/a", "n/a", "predicate", "PCK-041"),
    ("docs-only", "markdown", "two tests/**/README.md changed: not executable case file, not product code, --no-tests allowed", "n/a", "n/a", "predicate/text/case-state", "PCK-041/PCK-032"),
    ("design", "program folder", "tests/inline/a.cbl changed: design change, no R3 fault, --no-tests refused, run line printed", "absent", "n/a", "text/precheck.sh/case-state", "PCK-042"),
    ("range", "right-txt", "Design commit (not-yet) + unit-fix commit (body changed, right): judged per commit", "right", "run/compiled/java", "text/case-state", "PCK-043"),
    ("design", "no-facts", "new yes-family block with only `--- status 0` and `--- not yet (java)` (marks {})", "absent", "n/a", "text", "PCK-044"),
    ("design", "dialect-txt", "new plain_write block with `--- dialect MF run n/a compiled n/a java n/a`", "absent", "run/compiled/java", "text", "PCK-045"),
    ("design", "dialect-txt", "`--- dialect` facts line upgraded run n/a -> run yes, body unchanged", "run=n/a", "run", "text", "PCK-046"),
    ("design", "duplicate-id", "two blocks share id X-1; the first block's body changes, marks stay right/right/right", "right", "run/compiled/java", "text", "PCK-047"),
    ("design", "duplicate-id", "two yes-family blocks share DAT-001; the first block's body changes, marks no + not-yet", "no", "run/compiled/java", "text", "PCK-048"),
    ("design", "duplicate-id", "extra occurrence of X-1 claiming right is new; trailing duplicate removed has nothing to check", "right", "run/compiled/java", "text", "PCK-049"),
]

def main():
    out = [DIM, "change\tfamily\tmark\tbase\tway\tcommand\tanswer"]
    out += ["\t".join(r) for r in ROWS]
    path = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1467-matrix.tsv"))
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(out) + "\n")
    print(f"wrote {os.path.relpath(path)}: {len(ROWS)} rows")

if __name__ == "__main__":
    main()
