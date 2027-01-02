#!/usr/bin/env python3
"""T1467 design model: the case-state gate of tools/dev/precheck.py, run against the PCK rows (fixtures) and against
the real commits of the 2027-01-02 incident and its neighbours (git), for selfcheck/T1467-logs/rule-against-rows.log."""
import json
import os
import re
import subprocess
import sys

REPO = "/home/demo/Workspaces/koopa-rs"
FACT = re.compile(r"\b(run|compiled|java|check|graph) (\S+)")
REFUSING = {"refused", "no", "stops"}
NOT_YET = "--- not yet "
PROGRAM_FOLDERS = re.compile(r"apps/cobaltite-cli/tests/(?:compile/|graph/cases/|flow/programs/|oracle-statements/)")
EXTRA_PROGRAMS = ("apps/cobaltite-cli/tests/evaluate_when_programs.txt", "apps/cobaltite-cli/tests/floating_moves.txt",
                  "apps/cobaltite-cli/tests/external_float_refusals.txt")


def executable_case_file(path):
    if re.fullmatch(r"(?:crates|apps)/[^/]+/tests/(?:.*/)?\w+_cases\.(?:txt|json)", path):
        return True
    return path in EXTRA_PROGRAMS or bool(PROGRAM_FOLDERS.match(path))


def product_code(path):
    return (path.startswith(("crates/", "apps/", "vendor/")) or path in ("Cargo.toml", "Cargo.lock")) \
        and not executable_case_file(path) and not path.endswith(".md")


def solid(state):
    """A way mark which claims the tree does what the case says (the satisfied claims); the rest is not-yet, defect or unused."""
    return state in ("right", "yes", "holds")


def case_parts(block):
    """(facts line, marks, not_yet [(way|None, words)], seen, body) of a *_cases.txt block."""
    lines = block.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    facts_line, marks, not_yet, seen, body = None, {}, [], [], []
    part = None
    for line in lines[1:]:
        if line.startswith(NOT_YET):
            rest = line[len(NOT_YET):]
            if rest.startswith("(") and ") " in rest:
                way, words = rest[1:].split(") ", 1)
                way = way.replace(" 255", "")
            else:
                way, words = None, rest
            not_yet.append((way, words))
            continue
        if line.startswith("--- "):
            name = line[4:].split(" ", 1)[0]
            if name in ("seen", "today"):
                part = name
                continue
            part = "other"
            if facts_line is None and line.startswith(("--- status ", "--- run ")):
                found = dict(FACT.findall(line))
                if found:
                    facts_line, marks = line, {"run": "yes", **found}
                    continue
            body.append(line)
            continue
        if part == "seen":
            seen.append(line)
        elif part != "today":
            body.append(line)
    return {"facts": facts_line, "marks": marks, "not_yet": not_yet, "seen": "\n".join(seen).strip(), "body": "\n".join(body).strip()}


def json_parts(row):
    return {"state": row.get("state"), "body": json.dumps({k: v for k, v in row.items() if k != "state"}, sort_keys=True, ensure_ascii=False)}


class Fixture:
    """A change made of files: base text and new text of each changed path, and the commit subjects."""
    def __init__(self, base, new, subjects=()):
        self.files = {p: p for p in new}
        self._base, self._new, self.subjects = dict(base), dict(new), list(subjects)

    def old(self, path):
        return self._base.get(path, "")

    def new(self, path):
        return self._new.get(path, "")


def is_design_change(change):
    if any(product_code(p) for p in change.files):
        return False
    if any(p.startswith(".claude/ledger/selfcheck/") for p in change.files):
        return True
    return any(s.startswith("Design") for s in change.subjects)


def blocks_of(path, text):
    if path.endswith(".json"):
        try:
            rows = json.loads(text or "[]")
        except ValueError:
            return {}
        return {r.get("id"): r for r in rows if isinstance(r, dict) and r.get("id")}
    out, parts = {}, re.split(r"^=== ", text.replace("\r", ""), flags=re.M)
    for p in parts[1:]:
        out[p.split(None, 1)[0]] = p.rstrip()
    return {k: v for k, v in out.items() if k}


def rows_of(text):
    lines = [l for l in (text or "").replace("\r", "").split("\n") if l]
    if not lines:
        return {}
    head = lines[0].split("\t")
    out = {}
    for l in lines[1:]:
        c = l.split("\t")
        if len(c) == len(head):
            out[c[0]] = dict(zip(head, c))
    return out


def gate(change, strict=None):
    """Errors of the case-state gate. strict: whether the design change rule applies; None: ask is_design_change."""
    errors = []
    case_files = sorted(p for p in change.files if executable_case_file(p))
    tables = sorted(p for p in change.files if p.startswith("design/cases/") and p.endswith(".tsv"))
    if strict is None:
        strict = is_design_change(change)
    changed_rows = {}
    for p in tables:
        old, new = rows_of(change.old(p)), rows_of(change.new(p))
        for rid, row in new.items():
            if old.get(rid) != row:
                changed_rows[rid.lower()] = (p, row)
    for p in case_files:
        if not re.search(r"_cases\.(txt|json)$", p):
            continue
        old_text, new_text = change.old(p), change.new(p)
        old_blocks, new_blocks = blocks_of(p, old_text), blocks_of(p, new_text)
        uses_ny = "--- not yet " in new_text or "--- not yet " in old_text
        fam_right = bool(re.search(r"(?:strings|arithmetic)_cases\.txt$", p))
        for cid, block in new_blocks.items():
            if old_blocks.get(cid) == block:
                continue
            if p.endswith(".json"):
                info = json_parts(block)
                if info["state"] not in ("holds", "wrong"):
                    errors.append(f"{p}: {cid}: state {info['state']} is not holds or wrong")
                elif strict and solid(info["state"]):
                    base = json_parts(old_blocks[cid]) if old_blocks.get(cid) else None
                    if not base or not solid(base["state"]) or base["body"] != info["body"]:
                        why = "the case is new" if not base else ("its program changed" if base["body"] != info["body"] else f"it was {base['state']} at the base")
                        errors.append(f"{p}: {cid}: {info['state']}, but this design change (no code under crates/ or apps/) cannot make the tree satisfy it: {why}. Mark it with what the tree gives today (wrong + what it shows), or land this case with the code task")
                continue
            info = case_parts(block)
            marks = info["marks"]
            if not marks:
                continue
            for w, m in marks.items():
                known = ("right", "wrong", "refused", "?") if fam_right else ("yes", "no", "wrong", "refused", "stops", "open", "n/a", "read", "not looked at", "unknown")
                if m not in known:
                    errors.append(f"{p}: {cid}: {w} is {m}, not one of {' '.join(known)}")
            if uses_ny or fam_right:
                for w, m in marks.items():
                    if w in ("check", "graph"):
                        continue
                    if m in REFUSING:
                        ms = [x for x in info["not_yet"] if x[0] is None or x[0] == w]
                        if not ms:
                            errors.append(f"{p}: {cid}: {w} is {m}, and no `--- not yet <words>` line says why")
                        elif not any(len(words.split()) > 1 for _, words in ms):
                            errors.append(f"{p}: {cid}: {w} is {m}, and its `--- not yet` line has one word only")
                for way, words in info["not_yet"]:
                    if way in ("check", "graph"):
                        continue
                    if way is None:
                        if not any(v in REFUSING for w2, v in marks.items() if w2 in ("run", "compiled", "java")):
                            errors.append(f"{p}: {cid}: a `--- not yet` line is for no way which refuses")
                    elif marks.get(way) not in REFUSING:
                        errors.append(f"{p}: {cid}: a `--- not yet ({way})` line is for a way which is not refusing ({marks.get(way)})")
            if cid.lower() in changed_rows:
                rp, row = changed_rows[cid.lower()]
                for w in ("run", "compiled", "java", "check", "graph"):
                    if w in row and w in marks:
                        rc, m = row[w], marks[w]
                        if rc == "yes" and m in ("refused", "no", "?", "not looked at", "n/a", "read"):
                            errors.append(f"{rp}: {cid}: {w} yes, but its program says {w} {m} in {p}")
                        if rc == "no" and row.get("state") == "ok" and m in ("right", "yes"):
                            errors.append(f"{rp}: {cid}: {w} no, but its program says {w} {m} in {p}")
            if strict:
                base = case_parts(old_blocks[cid]) if old_blocks.get(cid) else None
                for w, m in marks.items():
                    if solid(m):
                        base_mark = base["marks"].get(w) if base else None
                        if not base or not solid(base_mark) or base["body"] != info["body"]:
                            why = "the case is new" if not base else ("its program or expectation changed" if base["body"] != info["body"] else f"the base tree has it {base_mark}")
                            errors.append(f"{p}: {cid}: {w} is {m}, but this design change (no code under crates/ or apps/) cannot make the tree satisfy it: {why}. "
                                          f"Mark it with what the tree gives today (not yet: `{w} refused` + `--- not yet <words>`, or `{w} wrong` + `--- seen <shown>`), or land this case with the code task")
    # A changed row whose program block itself did not change still has to agree with it.
    for rid, (rp, row) in changed_rows.items():
        for p in case_files:
            if not re.search(r"_cases\.txt$", p):
                continue
            old_blocks, blocks = blocks_of(p, change.old(p)), blocks_of(p, change.new(p))
            cid = next((c for c in blocks if c.lower() == rid), None)
            if cid is None or old_blocks.get(cid) != blocks[cid]:
                continue
            info = case_parts(blocks[cid])
            for w in ("run", "compiled", "java", "check", "graph"):
                if w in row and w in info["marks"]:
                    rc, m = row[w], info["marks"][w]
                    if rc == "yes" and m in ("refused", "no", "?", "not looked at", "n/a", "read"):
                        errors.append(f"{rp}: {rid}: {w} yes, but its program says {w} {m} in {p}")
                    if rc == "no" and row.get("state") == "ok" and m in ("right", "yes"):
                        errors.append(f"{rp}: {rid}: {w} no, but its program says {w} {m} in {p}")
    return errors


# ---- fixtures: the PCK rows ----
R = "apps/cobaltite-cli/tests/strings_cases.txt"
Y = "apps/cobaltite-cli/tests/data_cases.txt"
J = "apps/cobaltite-cli/tests/source_cases.json"
T = "design/cases/strings-functions.tsv"
TY = "design/cases/data-descriptions.tsv"
TJ = "design/cases/index.tsv"
HEAD = "id\tsituation\texpected\tsource\trun\tcompiled\tjava\ttest\tstate\n"
HEAD_Y = "id\tsituation\texpected\tsource\trun\tcompiled\tjava\ttest\tstate\tforms\tcheck\tgraph\n"
row = lambda cells: HEAD + "\t".join(cells) + "\n"
row_y = lambda cells: HEAD_Y + "\t".join(cells) + "\n"
notyet = "--- not yet not supported in Java: this thing\n"


def rcase(ways, extra="", body="01 a pic x.\nprocedure division.\ndisplay a\n"):
    return f"=== X-1 one (P)\n--- {ways}\n{body}{extra}"


def design(**files):
    base = {p: (v[0] if isinstance(v, tuple) else "") for p, v in files.items()}
    new = {p: (v[1] if isinstance(v, tuple) else v) for p, v in files.items()}
    new.setdefault(".claude/ledger/selfcheck/T0001-design.tsv", "x\n")
    return Fixture(base, new, ["Design T0001: x"])


def code_case(**files):
    base = {p: (v[0] if isinstance(v, tuple) else "") for p, v in files.items()}
    new = {p: (v[1] if isinstance(v, tuple) else v) for p, v in files.items()}
    new["crates/cobaltite-java/src/Cobol.java"] = "class Cobol {}\n"
    return Fixture(base, new, ["T0001-3 code: x"])


r_row = lambda run="yes", compiled="yes", java="yes", state="ok": row(["X-1", "sum", "shown: 1", "ours: a", run, compiled, java, "t::t", state])
y_row = lambda run="yes", compiled="yes", java="yes", state="ok": row_y(["DAT-001", "x", "shown: 1", "ours: a", run, compiled, java, "t::t", state, "", "yes", "yes"])

TESTS = []
def case(id, fixture, expect):
    TESTS.append((id, fixture, expect))

case("PCK-001", design(**{R: rcase("run right compiled right java right"), T: r_row()}), 3)
case("PCK-002", design(**{R: rcase("run right compiled right java refused", extra=notyet), T: r_row()}), 3)
case("PCK-003", design(**{R: rcase("run refused compiled refused java refused", extra=notyet), T: r_row("no", "no", "no")}), 0)
case("PCK-004", design(**{R: rcase("run right compiled right java wrong", extra="--- seen 2\n"), T: r_row(state="defect")}), 2)
case("PCK-005", design(**{R: (rcase("run right compiled right java refused", extra=notyet), rcase("run right compiled right java wrong", extra="--- seen 2\n")), T: (r_row("yes", "yes", "no"), r_row("yes", "yes", "yes", "defect"))}), 0)
case("PCK-006", design(**{R: (rcase("run right compiled right java refused", extra=notyet), rcase("run right compiled right java refused", extra=notyet)), T: (r_row("yes", "yes", "no"), r_row("yes", "yes", "no", "refused"))}), 0)
case("PCK-007", design(**{R: (rcase("run right compiled right java right"), rcase("run right compiled right java right", body="01 b pic x.\nprocedure division.\ndisplay b\n"))}), 3)
case("PCK-008", design(**{R: (rcase("run right compiled right java refused", extra=notyet), rcase("run right compiled right java right"))}), 1)
case("PCK-009", design(**{Y: "=== DAT-001 one (P)\n--- status 0 run yes compiled yes java yes\nprogram\n--- out\n1\n", TY: y_row()}), 3)
case("PCK-010", design(**{Y: "=== DAT-001 one (P)\n--- status 0 run yes compiled yes java no\n--- not yet (java) not supported in Java: this thing\nprogram\n--- out\n1\n", TY: y_row(java="no")}), 2)
case("PCK-011", design(**{Y: "=== DAT-001 one (P)\n--- status 0 run no compiled no java no\n--- not yet not supported: this thing\nprogram\n--- out\n1\n", TY: y_row("no", "no", "no", "defect")}), 0)
case("PCK-012", design(**{J: json.dumps([{"id": "CPR-001", "state": "holds", "shows": ["x"]}]), TJ: row(["CPR-001", "x", "shown: x", "ours: a", "yes", "no", "no", "t::t", "ok"])}), 1)
case("PCK-013", design(**{J: json.dumps([{"id": "CPR-001", "state": "wrong", "shows": ["x"]}])}), 0)
case("PCK-014", design(**{R: rcase("run refused compiled refused java refused")}), 3)
case("PCK-015", design(**{R: rcase("run refused compiled refused java refused", extra="--- not yet oneword\n")}), 3)
case("PCK-016", design(**{R: (rcase("run right compiled refused java refused", extra="--- not yet not supported in Java: this thing\n"), rcase("run right compiled refused java refused", extra="--- not yet not supported in Java: this thing\n--- not yet (run) more words for run\n"))}), 1)
case("PCK-017", design(**{R: (rcase("run right compiled right java right"), rcase("run right compiled right java maybe"))}), 1)
case("PCK-018", design(**{J: json.dumps([{"id": "CPR-001", "state": "ok", "shows": ["x"]}])}), 1)
case("PCK-019", design(**{R: rcase("run refused compiled refused java refused", extra=notyet), T: r_row("no", "no", "yes")}), 1)
case("PCK-020", design(**{R: (rcase("run right compiled right java right"), rcase("run right compiled right java right")), T: (r_row(), r_row("yes", "yes", "no"))}), 1)
case("PCK-021", code_case(**{R: rcase("run right compiled right java right"), T: r_row()}), 0)
case("PCK-022", code_case(**{R: rcase("run right compiled right java right"), T: r_row()}), 0)
case("PCK-023", Fixture({R: rcase("run right compiled right java right")}, {R: rcase("run right compiled right java right", body="01 b pic x.\nprocedure division.\ndisplay b\n")}), 0)
case("PCK-024", Fixture({R: rcase("run refused compiled refused java refused", extra=notyet)}, {R: rcase("run right right" and "run right compiled right java right")}), 0)
case("PCK-025", Fixture({}, {"docs/using/a.md": "x\n"}), 0)

PREDICATE = [
    ("PCK-026", Fixture({}, {".claude/ledger/selfcheck/T0001-design.tsv": "x\n", R: rcase("run right compiled right java right")})),
    ("PCK-027", Fixture({}, {R: rcase("run right compiled right java right")}, ["Design T0001: x"])),
    ("PCK-028", Fixture({}, {R: rcase("run right compiled right java right")}, ["T0001 unit: fix"])),
]

CASESTATE = [
    ("PCK-029", design(**{R: rcase("run right compiled right java right")}), "errors"),
    ("PCK-030", Fixture({R: rcase("run right compiled right java right")}, {R: rcase("run right compiled right java wrong", extra="--- seen 2\n")}), "run"),
    ("PCK-031", code_case(**{R: rcase("run right compiled right java right")}), "code"),
    ("PCK-032", Fixture({}, {"docs/using/a.md": "x\n"}), "none"),
]

PLAN = [("PCK-033", [R, T], True), ("PCK-034", [R, T], True), ("PCK-035", ["apps/cobaltite-cli/tests/compile/a.cbl"], True),
        ("PCK-036", [T], True)]


def whole_tree():
    import glob
    bad = []
    for p in sorted(glob.glob(os.path.join(REPO, "apps/*/tests/*_cases.txt"))):
        rel = os.path.relpath(p, REPO)
        text = open(p, encoding="utf-8", errors="replace").read()
        fam_right = bool(re.search(r"(?:strings|arithmetic)_cases\.txt$", rel))
        uses_ny = "--- not yet " in text
        for cid, b in blocks_of(rel, text).items():
            info = case_parts(b)
            marks = info["marks"]
            if not marks:
                continue
            known = ("right", "wrong", "refused", "?") if fam_right else ("yes", "no", "wrong", "refused", "stops", "open", "n/a", "read", "not looked at", "unknown")
            bad += [(rel, cid, w, mk, "vocab") for w, mk in marks.items() if mk not in known]
            if uses_ny or fam_right:
                for w, mk in marks.items():
                    if w in ("check", "graph"):
                        continue
                    if mk in REFUSING:
                        ms = [x for x in info["not_yet"] if x[0] is None or x[0] == w]
                        if not ms:
                            bad.append((rel, cid, w, mk, "no not-yet"))
                        elif not any(len(wd.split()) > 1 for _, wd in ms):
                            bad.append((rel, cid, w, mk, "short not-yet"))
                for way, words in info["not_yet"]:
                    if way in ("check", "graph"):
                        continue
                    if way is None:
                        if not any(v in REFUSING for w2, v in marks.items() if w2 in ("run", "compiled", "java")):
                            bad.append((rel, cid, "?", "unused"))
                    elif marks.get(way) not in REFUSING:
                        bad.append((rel, cid, way, marks.get(way), "unused way"))
    return bad


def report():
    passed = failed = 0
    bad = whole_tree()
    ok = not bad
    print(f"{'PASS' if ok else 'FAIL'} PCK-037 whole_tree_structure errors={len(bad)}")
    passed += ok
    failed += not ok
    for id, fixture, expect in TESTS:
        errs = gate(fixture)
        ok = len(errs) == expect
        print(f"{'PASS' if ok else 'FAIL'} {id} expected_errors={expect} got={len(errs)}" + (f" first=\"{errs[0][:110]}\"" if errs else ""))
        passed += ok
        failed += not ok
    for id, fixture in PREDICATE:
        got = is_design_change(fixture)
        expect = id != "PCK-028"
        ok = got == expect
        print(f"{'PASS' if ok else 'FAIL'} {id} design_change={got}")
        passed += ok
        failed += not ok
    for id, fixture, expect in CASESTATE:
        errs = gate(fixture)
        changed = any(executable_case_file(p) for p in fixture.files)
        code = any(product_code(p) for p in fixture.files)
        if expect == "errors":
            ok = bool(errs)
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state design range errors={len(errs)}")
        elif expect == "run":
            ok = not errs and changed and not code
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state errors={len(errs)} needs_run={changed and not code}")
        elif expect == "code":
            ok = not errs and code
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state errors={len(errs)} code_in_range={code} needs_run={changed and not code}")
        else:
            ok = not errs and not changed
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state errors={len(errs)} changed_case_files={changed}")
        passed += ok
        failed += not ok
    for id, paths, expect in PLAN:
        got = any(executable_case_file(p) or (p.startswith("design/cases/") and p.endswith(".tsv")) for p in paths)
        ok = got == expect
        print(f"{'PASS' if ok else 'FAIL'} {id} case_file_plan={got} (plan lines emitted by the current mapped: see today.log)")
        passed += ok
        failed += not ok
    print(f"MODEL: {passed} passed, {failed} failed")
    return failed


def real_commits():
    sys.path.insert(0, os.path.join(REPO, "tools/dev"))
    import precheck
    print("\n-- real commits (the rule model against git) --")
    for base, head, label in [("45c5711b61^", "45c5711b61", "45c5711b61 Design T1460 (the incident, main red)"),
                              ("70c5bf98d0^", "70c5bf98d0", "70c5bf98d0 fix: mark with main's Java state"),
                              ("72de561c87^", "72de561c87", "72de561c87 Design T1460 round 2"),
                              ("5e0a50f8ee^", "5e0a50f8ee", "5e0a50f8ee T1351 unit: fix case programs")]:
        old = os.getcwd()
        os.chdir(REPO)
        try:
            ch = precheck.Change(base, head)
            subjects = precheck.git("log", "--format=%s", f"{ch.base}..{ch.head}").splitlines()
        finally:
            os.chdir(old)
        fx = Fixture({}, {p: "" for p in ch.files}, subjects)
        fx.old, fx.new = ch.old, ch.new
        errs = gate(fx)
        print(f"{label}: files={len(ch.files)} design_change={is_design_change(fx)} model_errors={len(errs)}" + (f" first=\"{errs[0][:130]}\"" if errs else ""))


if __name__ == "__main__":
    bad = report()
    real_commits()
    sys.exit(1 if bad else 0)
