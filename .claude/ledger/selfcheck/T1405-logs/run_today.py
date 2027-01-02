#!/usr/bin/env python3
import os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS
BIN = "/home/demo/.cobaltite/local-targets/koopa-rs-t1464/debug/cobaltite"
WORK = os.path.expanduser("~/tmp/t1405-2/rows")
os.makedirs(WORK, exist_ok=True)
LOG = os.path.join(os.path.dirname(os.path.abspath(__file__)), "today-probes.log")
bad = 0
with open(LOG, "w", encoding="utf-8") as out:
    out.write("# Today probes of the planned rows of T1405 slice 1, with the binary built 2027-01-02 18:50 from worktree t1464 at 1e2b0f5534 (main 905b6ec9fa, which includes T1402/T1404/T1390; main 628e594d78 has no product code after it, and T1464 changes only COMBINED-DATETIME).\n")
    out.write("# Run at MF:VC-9.0 without --rules MF; the only --rules are IBM for IBM:6.1/6.3 and GC for GnuCOBOL. The 79 rows of the first design were re-run here on main's code; the older development binary (2026-12-31 21:52) is not used.\n")
    for r in ROWS:
        p = os.path.join(WORK, r["id"] + ".cbl")
        open(p, "w", encoding="utf-8").write(r["program"])
        cmd = [BIN, "run", "--format", "FREE", "--dialect", r["dialect"]]
        if r["rules"]:
            cmd += ["--rules", r["rules"]]
        cmd.append(p)
        o = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
        text = (o.stdout + o.stderr).replace("\r\n", "\n")
        out.write(f"### {r['id']} | {r['dialect']} | {' '.join(cmd[1:-1])} {os.path.basename(p)}\n")
        out.write(text)
        if not text.endswith("\n") and text:
            out.write("\n")
        out.write(f"[exit {o.returncode}]\n")
        today = r["today"]
        kind, val = today.split(":", 1)
        if kind == "OUT":
            ok = o.returncode == 0 and o.stdout == val
        elif kind == "REFUSED":
            ok = o.returncode != 0 and val in text and o.stdout == ""
        else:
            ok = False
        if not ok:
            bad += 1
            print(f"MISMATCH {r['id']}: today expected {today!r} got exit {o.returncode} out {o.stdout!r} err {o.stderr!r}")
print("rows", len(ROWS), "mismatches", bad)
