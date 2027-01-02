#!/usr/bin/env python3
"""What the tree of 2027-01-02 does TODAY with the valid look-alike commits and the row-only and program-folder
commits named in the design (before T1467): the old ways.py check, the cases plan and mapped. Writes today_lookalikes.log."""
import os
import sys

REPO = "/home/demo/Workspaces/koopa-rs"
sys.path.insert(0, os.path.join(REPO, "tools/dev"))
os.chdir(REPO)
import precheck

CASES = [
    ("371dbddf04^", "371dbddf04", "371dbddf04 code+case (program_headers_cases.txt + crates/)"),
    ("480b7ce95^", "480b7ce95", "480b7ce95 code+case (design/cases/usage-bytes.tsv + crates/)"),
    ("25963ff99b^", "25963ff99b", "25963ff99b row-only tools change (design/cases/tests-for.tsv + tools/dev)"),
    ("5e0a50f8ee^", "5e0a50f8ee", "5e0a50f8ee T1351 unit: fix case programs"),
    ("a2427364d3^", "a2427364d3", "a2427364d3 program folder compile/*.cbl"),
    ("a28e49a93d^", "a28e49a93d", "a28e49a93d row-only design change (design/cases/openesql-null.tsv)"),
]
for base, head, label in CASES:
    ch = precheck.Change(base, head)
    ways_err, ways_note = precheck.way_checks(ch)
    cases = precheck.cases_and_options(ch)[0]
    mapped = precheck.mapped(ch)
    print(f"== {label}")
    print(f"   changed files: {', '.join(sorted(ch.files))}")
    print(f"   ways.py on changed rows: {len(ways_err)} errors, {len(ways_note)} notes")
    print(f"   precheck cases plan: {len(cases)} lines" + (f"; first: {cases[0]}" if cases else ""))
    print(f"   mapped: {len(mapped)} lines; case lines: {sum(1 for l in mapped if l[0] == 'case')}; "
          f"compile line: {any(l[0] == 'cargo' and '--test compile' in l[3] for l in mapped)}")
print("== today there is no executable_case_file, no case_state_checks and no --no-tests guard in tools/dev:")
print("   grep -c 'executable_case_file\\|case_state_checks\\|no_tests' tools/dev/precheck.py tools/dev/tests-for.py tools/dev/precheck.sh")
