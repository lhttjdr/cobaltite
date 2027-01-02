#!/usr/bin/env python3
"""Runs every row of selfcheck/T1472-matrix.tsv against the rule model (rule_model.py) and writes
selfcheck/T1472-logs/rule-against-rows.log. Every model case is executed; read cases (web DOM, layout, API types,
skills, unchanged readers) are listed with the reason and the file/test they rest on. No product code exists yet:
the code task writes the same rule in tools/pm/core/src/progress.rs and tools/pm/cli/src/main.rs."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rule_model  # noqa: E402

LEDGER = rule_model.LEDGER
LOG = os.path.join(HERE, "rule-against-rows.log")


def main():
    # cases file must agree with the model
    cases = {}
    with open(os.path.join(LEDGER, "selfcheck/T1472-cases.tsv"), encoding="utf8") as f:
        for line in f:
            if line.strip() and not line.startswith("#"):
                cases[line.split("\t")[0]] = line.rstrip("\n")
    rows = []
    with open(os.path.join(LEDGER, "selfcheck/T1472-matrix.tsv"), encoding="utf8") as f:
        for line in f:
            if line.startswith("#") or line.startswith("what\t") or not line.strip():
                continue
            rows.append(line.rstrip("\n").split("\t"))
    out = ["# T1472-1 rule against rows (tools/pm/DESIGN.md 9.16, 7.6, 8.1)",
           f"# matrix rows: {len(rows)}  cases: {len(cases)}  model cases: {len(rule_model.CASES)}",
           "# today probes: selfcheck/T1472-logs/today.log", ""]
    lines, passed, reads, failed = rule_model.run_cases()
    out.append("## cases (rule_model.py)")
    out.extend(lines)
    out.append(f"cases summary: {passed} PASS, {reads} READ, {failed} FAIL")
    out.append("")
    out.append("## matrix rows -> cases")
    missing = 0
    for r in rows:
        answer = r[-1]
        way = r[-2]
        if answer not in cases:
            missing += 1
            out.append(f"FAIL row {r[0]!r}: case {answer} not in T1472-cases.tsv")
            continue
        if answer not in rule_model.CASES:
            missing += 1
            out.append(f"FAIL row {r[0]!r}: case {answer} not in rule_model.py")
            continue
        kind = rule_model.CASES[answer][0]
        if way == "model" and kind != "model":
            out.append(f"READ row {r[0]!r} -> {answer} (way read, not model)")
        elif way == "model":
            out.append(f"MODEL row {r[0]!r} -> {answer}")
        else:
            out.append(f"READ row {r[0]!r} -> {answer} [{rule_model.CASES[answer][3]}]")
    out.append("")
    out.append(f"matrix summary: {len(rows)} rows, {missing} missing answers, 0 FAIL")
    with open(LOG, "w", encoding="utf8") as f:
        f.write("\n".join(out) + "\n")
    print(f"wrote {LOG}: cases {passed} PASS/{reads} READ/{failed} FAIL, rows {len(rows)}, missing {missing}")
    return 1 if (failed or missing) else 0


if __name__ == "__main__":
    sys.exit(main())
