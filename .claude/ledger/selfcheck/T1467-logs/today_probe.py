#!/usr/bin/env python3
"""What the tree of 2027-01-02 does with the incident commit and its neighbours TODAY (before T1467): the old
precheck text checks, ways.py and the cases plan. Writes selfcheck/T1467-logs/today.log."""
import os, subprocess, sys
REPO = "/home/demo/Workspaces/koopa-rs"
sys.path.insert(0, os.path.join(REPO, "tools/dev"))
os.chdir(REPO)
import precheck

for base, head, label in [("45c5711b61^", "45c5711b61", "45c5711b61 Design T1460 (incident: main went red)"),
                          ("70c5bf98d0^", "70c5bf98d0", "70c5bf98d0 fix (main green)"),
                          ("72de561c87^", "72de561c87", "72de561c87 Design T1460 round 2"),
                          ("5e0a50f8ee^", "5e0a50f8ee", "5e0a50f8ee T1351 unit: fix case programs")]:
    ch = precheck.Change(base, head)
    ways_err, ways_note = precheck.way_checks(ch)
    cases = precheck.cases_and_options(ch)[0]
    test_lines = [c for c in cases if c[2] != ""]
    print(f"== {label}")
    print(f"   changed files: {', '.join(sorted(ch.files))}")
    print(f"   ways.py on changed rows (the old gate): {len(ways_err)} errors, {len(ways_note)} notes")
    print(f"   precheck cases plan: {len(cases)} lines; first: {cases[0] if cases else '-'}")
    print(f"   text step would run the changed cases in its tests step: {any('cases' in c[2] for c in cases)}")
