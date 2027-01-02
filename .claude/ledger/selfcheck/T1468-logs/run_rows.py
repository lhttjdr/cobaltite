#!/usr/bin/env python3
"""Runs every row and case of T1468 against the rule model and against today's installed pm binary (read-only), and
writes selfcheck/T1468-logs/rule-against-rows.log. The token of this run is read from /tmp/d-T1468-1.txt only to probe
`pm brief` and `pm new --template nothing` (which changes nothing) and is replaced by <token> before anything is written."""

import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rule_model  # noqa: E402
import gen_matrix  # noqa: E402

LOG = os.path.join(HERE, "rule-against-rows.log")
PM = os.path.expanduser("~/.cobaltite/pm/bin/pm")


def token():
    for path in (os.environ.get("T1468_TOKEN_FILE", ""), "/tmp/disp-T1468c2.txt", "/tmp/d-T1468-1.txt"):
        if not path:
            continue
        try:
            text = open(path, encoding="utf8").read()
        except OSError:
            continue
        m = re.search(r"-t (\S+) brief", text)
        if m:
            return m.group(1)
    return None


def probes(redact):
    out = []
    cmds = [
        ("template brief today (no token)", [PM, "template", "brief"]),
        ("template --help today", [PM, "template", "--help"]),
        ("new --help today", [PM, "new", "--help"]),
    ]
    t = token()
    if t:
        cmds.append(("brief today on the old brief of this issue", [PM, "-t", t, "brief"]))
        cmds.append(("new unknown template with brief 'a' today (nothing made)", [PM, "-t", t, "new", "probe-no-create", "--template", "nothing", "--brief", "a"]))
    for label, cmd in cmds:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
        text = (p.stdout + p.stderr).replace(t, "<token>") if t else p.stdout + p.stderr
        cut = "\n".join(text.splitlines()[:14])
        out.append(f"-- {label}\n$ {label.split(' today')[0]}\n{cut}\nrc={p.returncode}")
    return out


def matrix_check():
    rows = []
    with open(os.path.join(gen_matrix.LEDGER, "selfcheck/T1468-matrix.tsv"), encoding="utf8") as f:
        for line in f:
            if line.startswith("#") or line.startswith("brief_form\t") or not line.strip():
                continue
            rows.append(line.rstrip("\n").split("\t"))
    cases = {}
    for cid, desc, call, expected in rule_model.CASES:
        cases[cid] = (call() == expected, desc)
    bad = 0
    lines = []
    for r in rows:
        answer = r[-1]
        if answer.startswith("BR-"):
            ok, desc = cases.get(answer, (False, "no case"))
            what = "PASS" if ok else "FAIL"
            if not ok:
                bad += 1
            lines.append(f"{what} matrix {r[0]} | {r[1]} | {r[2]} | {r[3]} -> {answer} {desc}")
        else:
            lines.append(f"READ matrix {r[0]} | {r[1]} | {r[2]} | {r[3]} -> {answer}")
    return lines, len(rows), bad


def main():
    sections = []
    sections.append("# T1468-1 rule against rows (tools/pm/DESIGN.md 5.1)")
    sections.append("# 1. today probes of the installed pm binary (read-only; token replaced by <token>)")
    sections.extend(probes(True))
    sections.append(f"# 2. the rule model against the {len(rule_model.CASES)} cases of selfcheck/T1468-cases.tsv")
    import io
    from contextlib import redirect_stdout
    buf = io.StringIO()
    with redirect_stdout(buf):
        failed = rule_model.main()
    sections.extend(buf.getvalue().splitlines())
    sections.append("# 3. every row of selfcheck/T1468-matrix.tsv against its case")
    mlines, nrows, mbad = matrix_check()
    sections.extend(mlines)
    sections.append(f"MATRIX RESULT rows={nrows} failed={mbad} model_cases={len(rule_model.CASES)} model_failed={failed}")
    with open(LOG, "w", encoding="utf8") as f:
        f.write("\n".join(sections) + "\n")
    print(f"wrote {LOG}: model_failed={failed} matrix_rows={nrows} matrix_failed={mbad}")
    return 1 if (failed or mbad) else 0


if __name__ == "__main__":
    raise SystemExit(main())
