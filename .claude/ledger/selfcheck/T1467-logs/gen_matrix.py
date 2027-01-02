#!/usr/bin/env python3
"""Writes selfcheck/T1467-matrix.tsv: the combinations of the case-state gate and the PCK row which answers each."""
import os
ROWS = [
    # change | family | mark | base | way | command | answer
    ("design", "right-txt", "new right (row+program)", "absent", "run/compiled/java", "text", "PCK-001"),
    ("design", "right-txt", "new case: run/compiled right, java refused+not-yet; row java yes", "absent", "compiled/java", "text", "PCK-002"),
    ("design", "right-txt", "new case: all refused+not-yet, row no", "absent", "run/compiled/java", "text", "PCK-003"),
    ("design", "right-txt", "new case: run/compiled right, java wrong+seen (defect row)", "absent", "run/compiled/java", "text", "PCK-004"),
    ("design", "right-txt", "right->wrong downgrade", "right", "java", "text", "PCK-005"),
    ("design", "right-txt", "row changed, block unchanged", "right", "run/compiled/java", "text", "PCK-006"),
    ("design", "right-txt", "right, body changed", "right", "run/compiled", "text", "PCK-007"),
    ("design", "right-txt", "refused->right upgrade", "refused", "java", "text", "PCK-008"),
    ("design", "yes-txt", "new yes (row+program)", "absent", "run/compiled/java", "text", "PCK-009"),
    ("design", "yes-txt", "new yes: run/compiled yes, java no+not-yet", "absent", "run/compiled", "text", "PCK-010"),
    ("design", "yes-txt", "new yes: all no+not-yet, row no", "absent", "run/compiled/java", "text", "PCK-011"),
    ("design", "json", "new holds", "absent", "run", "text", "PCK-012"),
    ("design", "json", "new wrong", "absent", "run", "text", "PCK-013"),
    ("design", "right-txt", "refused, no not-yet line", "absent", "run/compiled/java", "text", "PCK-014"),
    ("design", "right-txt", "not-yet one word", "absent", "run/compiled/java", "text", "PCK-015"),
    ("design", "right-txt", "not-yet for a way which is right", "right", "run", "text", "PCK-016"),
    ("design", "right-txt", "mark not in the family", "right", "java", "text", "PCK-017"),
    ("design", "json", "state not holds/wrong", "absent", "run", "text", "PCK-018"),
    ("design", "row+program", "row yes, program refused (same id)", "absent", "java", "text", "PCK-019"),
    ("design", "row+program", "row no state ok, program right (same id)", "right", "java", "text", "PCK-020"),
    ("code+case", "right-txt", "new right with code in the diff", "absent", "java", "text", "PCK-021"),
    ("code+case", "row+program", "row yes, program right with code", "absent", "java", "text", "PCK-022"),
    ("unit-fix", "right-txt", "right unchanged, body changed", "right", "run/compiled/java", "text", "PCK-023"),
    ("unit-fix", "right-txt", "no upgraded to right (no code, no design mark)", "refused", "java", "text", "PCK-024"),
    ("docs-only", "none", "no executable case file", "n/a", "n/a", "text", "PCK-025"),
    ("n/a", "right-txt", "design predicate: selfcheck touched", "n/a", "n/a", "predicate", "PCK-026"),
    ("n/a", "right-txt", "design predicate: Design subject", "n/a", "n/a", "predicate", "PCK-027"),
    ("n/a", "right-txt", "design predicate: neither (unit fix)", "n/a", "n/a", "predicate", "PCK-028"),
    ("n/a", "right-txt", "design range: new right", "absent", "java", "case-state", "PCK-029"),
    ("n/a", "right-txt", "no-code range: downgrade only", "right", "java", "case-state", "PCK-030"),
    ("n/a", "right-txt", "range with code: new right", "absent", "java", "case-state", "PCK-031"),
    ("n/a", "none", "no executable case file", "n/a", "n/a", "case-state", "PCK-032"),
    ("n/a", "none", "case-only change mapped to its test", "n/a", "n/a", "mapped", "PCK-033"),
    ("n/a", "none", "--no-tests guard on a case-only change", "n/a", "n/a", "precheck.sh", "PCK-034"),
    ("n/a", "program folder", "changed .cbl in tests/compile", "n/a", "n/a", "mapped", "PCK-035"),
    ("n/a", "row only", "changed design/cases row, no program file", "n/a", "n/a", "mapped", "PCK-036"),
    ("n/a", "all tables", "whole tree scan of every *_cases.txt block", "n/a", "run/compiled/java/check/graph", "text", "PCK-037"),
]

def main():
    out = ["# dimensions: change kind (design | code+case | unit-fix | docs-only | n/a) | case family (right-txt | yes-txt | json | row+program | row only | program folder | none) | mark | base state (absent | right | refused | no | n/a) | way | command checked (text | case-state | mapped | precheck.sh | predicate)",
           "change\tfamily\tmark\tbase\tway\tcommand\tanswer"]
    out += ["\t".join(r) for r in ROWS]
    path = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "T1467-matrix.tsv"))
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(out) + "\n")
    print(f"wrote {os.path.relpath(path)}: {len(ROWS)} rows")

if __name__ == "__main__":
    main()
