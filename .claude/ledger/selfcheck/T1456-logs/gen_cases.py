#!/usr/bin/env python3
"""Writes .claude/ledger/selfcheck/T1456-cases.tsv from rule_model.CASES (id, case, input, expected, evidence)."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import rule_model  # noqa: E402


def expected_text(exp):
    if isinstance(exp, dict):
        return "; ".join(f"{k}={v if not isinstance(v, str) else v}" for k, v in exp.items())
    if isinstance(exp, list):
        if not exp:
            return "(no line)"
        return " | ".join("None" if v is None else str(v) for v in exp)
    return str(exp)


def main():
    out = os.path.join(LEDGER, "selfcheck/T1456-cases.tsv")
    with open(out, "w", encoding="utf8") as f:
        f.write("# T1456-1 cases: the wake watchdog (tools/pm/DESIGN.md 6.1a). Format: id, case, input, expected, evidence.\n")
        f.write("# Task kind: tool (tools/pm Rust). Not applicable: COBOL statements, dialects, run/compiled/Java/check/lint/graph; see matrix none rows.\n")
        for cid, desc, _fn, exp in rule_model.CASES:
            f.write(f"{cid}\t{desc}\t{desc}\t{expected_text(exp)}\tDESIGN 6.1a; watchdog.rs test {cid}; model log selfcheck/T1456-logs/rule-against-rows.log\n")
    print(out)


if __name__ == "__main__":
    main()
