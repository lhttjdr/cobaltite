#!/usr/bin/env python3
"""proof.py design|code: is the self-check of the author whole? For issues about COBOL (templates/software.toml).

The issue comes as JSON on the standard input: issue, ledger (folder), repository, branch, branch_shared, returns (of this task), files
(the logs which the service has, with those of selfcheck/T####-logs which this hand-over brings: number, name, made, path).
Ends with 1 and one line for each thing that is missing."""
import glob
import json
import os
import re
import subprocess
import sys

KINDS = {
    "reader": "every place that answers the same question or reads the same value (semantics, ir, interp, llvm and native, java, check, lint, graph, formatter), with the search that found it",
    "valid": "a valid program that looks like a refused one, or runs on main today, tried: the log",
    "refusal": 'each refusal: page, place, words, and its remedy tried as the message says it: the log; or "none"',
    "claim": "each sentence about what the code or a program does: file:line or log",
    "when": "the conditions of each rule: dialects, versions, directives, Pro*COBOL, platform, and what holds without them",
    "told": 'every guide page, compatibility row, case row and message that tells the state before the change, each corrected or still true; or "none: no behaviour changed"',
    "control": 'each condition of a new or changed rule, dropped alone: the test that turns red, and the program just outside of the condition; or "none: no rule changed"',
    "question": "a question of cases.md that applies, and the row that answers it",
}
PROVED = {"reader", "valid", "claim"}


def read(path):
    with open(path, encoding="utf8", errors="replace") as file:
        return file.read()


def exists(path, ledger, repository):
    path = os.path.expanduser(path)
    return any(os.path.exists(os.path.join(base, path)) for base in (ledger, repository, *glob.glob(glob.escape(repository) + "-*")))


def rows_of(path):
    return [line.split("\t") for line in read(path).splitlines() if line.strip() and line[0] != "#"]


def missing(task, given):
    issue, ledger, repository, returns = given["issue"], given["ledger"], given["repository"], given["returns"]
    at = lambda name: os.path.join(ledger, "selfcheck", f"{issue}-{name}")
    short = lambda path: os.path.relpath(path, ledger)
    points = re.findall(r"^(P\d+)\b", read(at("points.md")), re.M) if os.path.exists(at("points.md")) else []
    if not points:
        return [f'selfcheck/{issue}-points.md is missing: the reviewer writes the points of the review BEFORE the work begins (lines "P1 ..."); ask the PM']
    own, code = at(f"{task}.tsv"), at("code.tsv")
    if task == "design" and not os.path.exists(own) and os.path.exists(code):
        own = code  # a small issue has one proof for both
    if not os.path.exists(own):
        return [f"{short(own)} is missing (kinds: {', '.join(KINDS)}; see task-work, \"Self-check with proof\")"]
    rows = rows_of(own)
    if task == "design" and own != code and os.path.exists(code):
        rows += rows_of(code)  # a design changed while it was coded: the proof of the code counts for it too
    bad = []
    for row in rows:
        if len(row) < 3 or not row[1].strip() or not row[2].strip():
            bad.append("no evidence: " + " ".join(row)[:80])
        elif row[0] in PROVED and not row[2].startswith("none"):
            named = [re.sub(r":\d+(-\d+)?$", "", word.strip("`,;()")) for word in row[2].split() if "/" in word]
            numbers = set(re.findall(r"\bD\d{4,}\b", row[2])) & {file["number"] for file in given.get("files") or []}
            if not numbers and not any(exists(path, ledger, repository) for path in named):
                bad.append(f"{row[0]}: names no file or log that exists: {row[1][:60]}")

    # A log which is red, or older than the code it stands for, proves nothing.
    # Of each name the one made last counts, wherever it is.
    logs = {}
    for file in given.get("files") or []:
        if file["name"] in ("tests.log", "suites.log", "unit.log", "precheck.log") and file["made"] >= logs.get(file["name"], file)["made"]:
            logs[file["name"]] = file
    for log in logs.values():  # a test which is red and green later in the same log counts as green
        last = dict(re.findall(r"^\s*test (\S+) .*?(ok|FAILED)$", read(log["path"]), re.M))
        red = [name for name, result in last.items() if result == "FAILED"]
        if red:
            bad.append(f"{log['number'] or f'selfcheck/{issue}-logs'}/{log['name']} has a red test ({red[0]}): run it again on the commit, or name the log otherwise if it is of a control")
    branch = given.get("branch")
    if branch and logs and not given.get("branch_shared"):
        asked = subprocess.run(["git", "-C", repository, "log", "-1", "--no-merges", "--format=%ct", branch, "--", "crates", "apps"], capture_output=True, text=True)
        when = asked.stdout.strip()
        if when and max(log["made"] for log in logs.values()) < int(when):
            bad.append(f"the logs of selfcheck/{issue}-logs are older than the last commit of code in {branch}: run the tests on the commit")

    told = {p for row in rows if len(row) > 2 and row[2].strip() for p in re.findall(r"\bP\d+\b", row[1])}
    bad += [f"point {p} of selfcheck/{issue}-points.md has no line which answers it (name it in the second column)" for p in points if p not in told]
    bad += [f"no line of kind {kind}: {what}" for kind, what in KINDS.items() if not any(row[0] == kind for row in rows)]
    # The table of all combinations: the first line names the dimensions, each other line is one, with what answers it.
    if task == "design":
        matrix = at("matrix.tsv")
        cells = rows_of(matrix)[1:] if os.path.exists(matrix) else []
        if len(cells) < 4:
            bad.append(f"{short(matrix)} is missing: all combinations (what x where to x size x dialect x way), each with its row ids or `none: <reason>` in the last column")
        bad += [f"{short(matrix)}: nothing answers {' / '.join(c[:-1])[:90]}" for c in cells if c[-1].strip() in ("", "none", "none:", "?")][:12]
    if returns > 1 and sum(row[0] == "cause" for row in rows) < returns - 1:
        bad.append(f"{returns} returns: a line `cause` for each from the second on: the common cause, found with the PM, and the search that shows no other place has it")
    return bad


if __name__ == "__main__":
    found = missing(sys.argv[1], json.load(sys.stdin))
    print("\n".join(found) or "whole")
    sys.exit(bool(found))
