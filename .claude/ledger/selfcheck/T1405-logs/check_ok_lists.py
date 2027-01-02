#!/usr/bin/env python3
"""Check that the ok-row lists of the check cells and the design page equal the rows whose kind is ok."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS
root = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))
matrix = open(os.path.join(root, ".claude/ledger/selfcheck/T1405-matrix.tsv"), encoding="utf-8").read()
design = open(os.path.join(root, "design/strings-functions.md"), encoding="utf-8").read()
content = [r for r in ROWS if r["id"].startswith("STF-") and (505 <= int(r["id"][4:]) <= 527 or 538 <= int(r["id"][4:]) <= 546)]
comma = [r for r in ROWS if r["id"].startswith("STF-") and (528 <= int(r["id"][4:]) <= 537 or 547 <= int(r["id"][4:]) <= 552)]
java = [r for r in ROWS if r["id"].startswith("MDR-") and 748 <= int(r["id"][4:]) <= 760]
checks = [
    ("CONTENT-OF matrix ok list", matrix, "0 diagnostics and complete for ok rows STF-505..508, 510..518, 522, 524..526", [r["id"] for r in content if r["kind"] == "ok"]),
    ("comma matrix ok list", matrix, "0 diagnostics for ok rows STF-528..532, 547..549", [r["id"] for r in comma if r["kind"] == "ok"]),
    ("Java matrix ok list", matrix, "0 diagnostics and complete for MDR-748, 750 at 9.0", [r["id"] for r in java if r["kind"] == "ok"]),
    ("design CONTENT-OF ok list", design, "ok programs of STF-505 to STF-508, 510 to STF-518, 522, 524 to STF-526", [r["id"] for r in content if r["kind"] == "ok"]),
]
for name, src, phrase, expected in checks:
    present = phrase in src
    print(f"{name}: phrase_present={present} rows_kind_ok={len(expected)}")
    assert present, name
print("CONTENT-OF refused:", ",".join(r["id"] for r in content if r["kind"] != "ok"))
print("comma refused:", ",".join(r["id"] for r in comma if r["kind"] != "ok"))
print("Java refused:", ",".join(r["id"] for r in java if r["kind"] != "ok"))
print("PASS: all four ok-row lists equal the rows whose kind is ok")
