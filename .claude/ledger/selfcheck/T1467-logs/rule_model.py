#!/usr/bin/env python3
"""T1467 design model: the case-state gate of tools/dev/precheck.py, run against the PCK rows (fixtures) and against
the real commits of the 2027-01-02 incident and its neighbours (git), for selfcheck/T1467-logs/rule-against-rows.log.

Round 3: executable_case_file is every file under (crates|apps)/<pkg>/tests/ except *.rs and *.md; case_parts reads the
facts line from the first leading `--- ` line matching FACT that is not `--- not yet`/`--- ways` (so plain_write's
`--- dialect MF run n/a ...` is read, and the old `run starts` mark of 4 debugging blocks is fixed); R1 skips a block
with no facts line/marks (16 debugging_lines blocks with not-yet lines); PCK-034's fixture is not-yet-only and the whole
gate is tried without --no-tests; PCK-044..046 cover those shapes.
Round 4: a block is keyed by place (its id and its occurrence index among the blocks of that id in file order), not by
id alone: blocks_of returns an ordered list of (id, block) pairs, so repeated ids are all kept (program_headers_cases.txt
245 blocks / 48 ids, library_cases.txt 140/134, library_text_cases.txt 108/107); parent and commit blocks are paired by
id and occurrence index; an extra occurrence is a new block and a missing one is removed; tree_stats/whole_tree/
ways_parity iterate every block (638 blocks without a facts line: 204 host_variable + 117 debugging_lines + 245
program_headers + 72 screen). PCK-047..049 cover duplicate ids."""
import json
import os
import re
import sys

REPO = "/home/demo/Workspaces/koopa-rs"
FACT = re.compile(r"\b(run|compiled|java|check|graph) (\S+)")
REFUSING = {"refused", "no", "stops"}
NOT_YET = "--- not yet "
TEST_FOLDER = re.compile(r"(?:crates|apps)/[^/]+/tests/")
NO_TESTS_MSG = ("this change touches executable case files ({files}); --no-tests would skip their state check: "
                "run the tests step, or the commands of precheck.py case-state <base>")


def executable_case_file(path):
    """Every file under a crate's or app's tests/ which a test runs as a case, program, fixture or expectation;
    the test code (*.rs) is product code, and a Markdown page (*.md) is neither product code nor a case file."""
    return bool(TEST_FOLDER.match(path)) and not path.endswith((".rs", ".md"))


def product_code(path):
    return (path.startswith(("crates/", "apps/", "vendor/")) or path in ("Cargo.toml", "Cargo.lock")) \
        and not executable_case_file(path) and not path.endswith(".md")


def solid(state):
    """A way mark which claims the tree does what the case says (the satisfied claims); the rest is not-yet, defect or unused."""
    return state in ("right", "yes", "holds")


def case_parts(block):
    """(facts line, marks, not_yet [(way|None, words)], seen, body) of a *_cases.txt block.

    The facts line is the first of the leading `--- ` lines (those directly after the title, before the first line
    which does not start with `--- `) that matches FACT and is not a `--- not yet ...` line and not a `--- ways ...`
    line. That reads `--- status ...` (most files), `--- run ...` (strings_cases, arithmetic_cases) and
    `--- dialect ...` (all 203 blocks of plain_write_cases.txt); it reads nothing from `--- not yet (run) k is not a
    program, and a run starts ...` (DBL-026/037/043/095) nor from `--- ways run compile` (program_headers_cases.txt).
    A block whose leading lines have no such line (e.g. `--- status 0` alone) has marks {}."""
    lines = block.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    facts_line, facts_at, marks, not_yet, seen, body = None, None, {}, [], [], []
    for n, line in enumerate(lines[1:], 1):
        if not line.startswith("--- "):
            break
        if line.startswith((NOT_YET, "--- ways ")):
            continue
        found = dict(FACT.findall(line))
        if found:
            # What is refused in every way is refused by `compile` too, which the files of the library routines call `no`.
            if found.get("java") == "refused" and found.get("compiled") == "no":
                found["compiled"] = "refused"
            facts_line, facts_at, marks = line, n, {"run": "yes", **found}
            break
    part = None
    for n, line in enumerate(lines[1:], 1):
        if n == facts_at:
            continue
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
            body.append(line)
            continue
        if part == "seen":
            seen.append(line)
        elif part != "today":
            body.append(line)
    return {"facts": facts_line, "marks": marks, "not_yet": not_yet, "seen": "\n".join(seen).strip(), "body": "\n".join(body).strip()}


def json_parts(row):
    return {"state": row.get("state"), "body": json.dumps({k: v for k, v in row.items() if k != "state"}, sort_keys=True, ensure_ascii=False)}


class Commit:
    """One commit: the base and new text of each changed path, its file list and its subject."""
    def __init__(self, base, new, subject=""):
        self.files = {p: p for p in new}
        self._base, self._new, self.subject = dict(base), dict(new), subject

    def old(self, path):
        return self._base.get(path, "")

    def new(self, path):
        return self._new.get(path, "")


class Range:
    """Commits base..head in order; each judged as a commit of its own (its subject and its files)."""
    def __init__(self, *commits):
        self.commits = list(commits)
        self.files = {}
        for c in self.commits:
            for p in c._new:
                self.files[p] = p


class Fixture(Commit):
    """A single-commit change made of files: base text and new text of each changed path, and the subjects."""
    def __init__(self, base, new, subjects=()):
        super().__init__(base, new, subjects[0] if subjects else "")


def is_design_commit(commit):
    if any(product_code(p) for p in commit.files):
        return False
    if any(p.startswith(".claude/ledger/selfcheck/") for p in commit.files):
        return True
    return commit.subject.startswith("Design")


def touches_case(change):
    return any(executable_case_file(p) for p in change.files)


def no_tests_guard(change, no_tests):
    if not no_tests or not touches_case(change) or any(product_code(p) for p in change.files):
        return []
    files = ", ".join(sorted(p for p in change.files if executable_case_file(p)))
    return [NO_TESTS_MSG.format(files=files)]


def blocks_of(path, text):
    """Blocks in file order as (id, block) pairs; repeated ids keep every block (keyed by place, not by id)."""
    if path.endswith(".json"):
        try:
            rows = json.loads(text or "[]")
        except ValueError:
            return []
        return [(r.get("id"), r) for r in rows if isinstance(r, dict) and r.get("id")]
    out, parts = [], re.split(r"^=== ", text.replace("\r", ""), flags=re.M)
    for p in parts[1:]:
        cid = p.split(None, 1)[0]
        if cid:
            out.append((cid, p.rstrip()))
    return out


def occurrences(blocks):
    """{id: [block in file order]} - a parent and a commit block are paired by id and occurrence index in file order."""
    out = {}
    for cid, b in blocks:
        out.setdefault(cid, []).append(b)
    return out


def block_at(blocks, cid, k=0):
    """The k-th block of id cid in file order, or None."""
    same = [b for c, b in blocks if c == cid]
    return same[k] if k < len(same) else None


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


def commit_checks(change, strict):
    errors = []
    case_files = sorted(p for p in change.files if executable_case_file(p))
    tables = sorted(p for p in change.files if p.startswith("design/cases/") and p.endswith(".tsv"))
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
        old_occ = occurrences(blocks_of(p, old_text))
        new_blocks = blocks_of(p, new_text)
        uses_ny = "--- not yet " in new_text or "--- not yet " in old_text
        fam_right = bool(re.search(r"(?:strings|arithmetic)_cases\.txt$", p))
        seen = {}
        for cid, block in new_blocks:
            # Pair by id and occurrence index in file order: the k-th block of an id is compared with the parent's k-th.
            k = seen.get(cid, 0)
            seen[cid] = k + 1
            olds = old_occ.get(cid, [])
            old_block = olds[k] if k < len(olds) else None
            if old_block == block:
                continue
            if p.endswith(".json"):
                info = json_parts(block)
                if info["state"] not in ("holds", "wrong"):
                    errors.append(f"{p}: {cid}: state {info['state']} is not holds or wrong")
                elif strict and solid(info["state"]):
                    base = json_parts(old_block) if old_block is not None else None
                    if not base or not solid(base["state"]) or base["body"] != info["body"]:
                        why = "the case is new" if not base else ("its program or expectation changed" if base["body"] != info["body"] else f"the base tree has it {base['state']}")
                        errors.append(f"{p}: {cid}: {info['state']}, but this design change (no code under crates/ or apps/) cannot make the tree satisfy it: {why}. Mark it wrong with what it shows, or land this case with the code task")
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
                            errors.append(f"{p}: {cid}: {w} is {m}, and its `--- not yet` line has one word only; give two words or more")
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
                base = case_parts(old_block) if old_block is not None else None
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
            old_occ = occurrences(blocks_of(p, change.old(p)))
            seen = {}
            for cid, block in blocks_of(p, change.new(p)):
                k = seen.get(cid, 0)
                seen[cid] = k + 1
                if cid.lower() != rid:
                    continue
                olds = old_occ.get(cid, [])
                old_block = olds[k] if k < len(olds) else None
                if old_block != block:
                    continue
                info = case_parts(block)
                for w in ("run", "compiled", "java", "check", "graph"):
                    if w in row and w in info["marks"]:
                        rc, m = row[w], info["marks"][w]
                        if rc == "yes" and m in ("refused", "no", "?", "not looked at", "n/a", "read"):
                            errors.append(f"{rp}: {rid}: {w} yes, but its program says {w} {m} in {p}")
                        if rc == "no" and row.get("state") == "ok" and m in ("right", "yes"):
                            errors.append(f"{rp}: {rid}: {w} no, but its program says {w} {m} in {p}")
    return errors


def gate(change, no_tests=False):
    """Errors of the case-state gate: each commit of the change is judged on its own (R1, R2, R3 when the commit is
    a design commit), then the --no-tests guard over the whole change."""
    commits = change.commits if isinstance(change, Range) else [change]
    errors = []
    for commit in commits:
        errors += commit_checks(commit, is_design_commit(commit))
    errors += no_tests_guard(change, no_tests)
    return errors


def run_lines_of(plan):
    """The `run:` lines case-state prints for the plan lines of mapped(change)."""
    out = []
    for kind, env, crate, a, b, c in plan:
        if kind == "case":
            prefix = f"COBALTITE_CASES={a} " if a != "-" else ""
            out.append(f"run: {prefix}cargo test --locked -p {crate} --test {b} -- {c}")
        elif kind in ("cargo", "cargo-env") and a.startswith("--test ") and "three_ways" not in a:
            prefix = f"{env} " if env and env != "-" else ""
            out.append(f"run: {prefix}cargo test --locked -p {crate} {a}")
    return out


# ---- fixtures: the PCK rows ----
R = "apps/cobaltite-cli/tests/strings_cases.txt"
D = "apps/cobaltite-cli/tests/debugging_lines_cases.txt"
PW = "apps/cobaltite-cli/tests/plain_write_cases.txt"
MD = "apps/cobaltite-cli/tests/oracle-defects/README.md"
MD2 = "crates/cobaltite-parser/tests/diagrams/README.md"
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


TESTS = []  # (id, fixture, expected errors, no_tests)
def case(id, fixture, expect, no_tests=False):
    TESTS.append((id, fixture, expect, no_tests))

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
case("PCK-021", code_case(**{R: rcase("run right compiled right java right"), T: r_row()}), 0, no_tests=True)
case("PCK-022", code_case(**{R: rcase("run right compiled right java right"), T: r_row()}), 0)
case("PCK-023", Fixture({R: rcase("run right compiled right java right")}, {R: rcase("run right compiled right java right", body="01 b pic x.\nprocedure division.\ndisplay b\n")}), 0)
case("PCK-024", Fixture({R: rcase("run refused compiled refused java refused", extra=notyet)}, {R: rcase("run right compiled right java right")}), 0)
case("PCK-025", Fixture({}, {"docs/using/a.md": "x\n"}), 0)
case("PCK-038", design(**{J: (json.dumps([{"id": "CPR-001", "state": "holds", "shows": ["x"]}]), json.dumps([{"id": "CPR-001", "state": "holds", "shows": ["y"]}]))}), 1)
case("PCK-039", design(**{J: (json.dumps([{"id": "CPR-001", "state": "wrong", "shows": ["x"]}]), json.dumps([{"id": "CPR-001", "state": "holds", "shows": ["x"]}]))}), 1)
case("PCK-040", Fixture({T: row(["X-1", "sum", "shown: 1", "ours: a", "yes", "yes", "no", "t::t", "ok"]),
                          "tools/dev/precheck.py": "old\n" },
                         {T: row(["X-1", "sum", "shown: 1", "ours: a", "yes", "yes", "no", "t::t", "refused"]),
                          "tools/dev/precheck.py": "new\n"}, ["T1446-2 round 2: x"]), 0, no_tests=True)
case("PCK-042", design(**{"apps/cobaltite-cli/tests/inline/a.cbl": "01 a pic x.\n"}), 0)
case("PCK-042/--no-tests", design(**{"apps/cobaltite-cli/tests/inline/a.cbl": "01 a pic x.\n"}), 1, no_tests=True)
# PCK-044: a block with only `--- status 0` and a `--- not yet` line has no facts line and no marks; R1 skips it.
case("PCK-044", design(**{D: "=== DBL-999 x (P)\n--- not yet (java) not supported in Java: this thing\n--- status 0\nprogram\n"}), 0)
# PCK-045: a plain_write block whose facts line is `--- dialect MF run n/a compiled n/a java n/a told 19 21`.
case("PCK-045", design(**{PW: "=== FILES-9999 x (P)\n--- dialect MF run n/a compiled n/a java n/a told 19 21\nprogram\n"}), 0)
# PCK-046: a design change upgrading `run n/a` to `run yes` in a `--- dialect` facts line.
case("PCK-046", design(**{PW: ("=== FILES-1360a org\n--- dialect MF run n/a compiled n/a java n/a told 19 21\nprogram\n",
                               "=== FILES-1360a org\n--- dialect MF run yes compiled n/a java n/a told 19 21\nprogram\n")}), 1)

# PCK-047..049: repeated ids are paired by id and occurrence index in file order (blocks_of is an ordered list, not a dict).
DUP1 = "=== X-1 one (P)\n--- run right compiled right java right\n01 a pic x.\nprocedure division.\ndisplay a\n"
DUP2 = "=== X-1 two (P)\n--- run right compiled right java right\n01 b pic x.\nprocedure division.\ndisplay b\n"
DUP1_CHANGED = DUP1.replace("display a\n", "display z\n")
case("PCK-047", design(**{R: (DUP1 + "\n" + DUP2, DUP1_CHANGED + "\n" + DUP2)}), 3)
# PCK-048: yes-family duplicate-id look-alike: the first block's body changes, marks no with a not-yet line -> 0 errors.
YND1 = "=== DAT-001 one (P)\n--- status 0 run no compiled no java no\n--- not yet not supported: this thing\nprogram\n"
YND2 = "=== DAT-001 two (P)\n--- status 0 run no compiled no java no\n--- not yet not supported: this thing\nprogram\n"
YND1_CHANGED = YND1.replace("program\n", "programx\n")
case("PCK-048", design(**{Y: (YND1 + "\n" + YND2, YND1_CHANGED + "\n" + YND2)}), 0)
# PCK-049: an extra occurrence of an existing id is a new block (3 tree-today errors when it claims right, even with the
# same text as the base block); removing the trailing duplicate is a removed block with nothing to check (0 errors).
case("PCK-049", design(**{R: (DUP1, DUP1 + "\n" + DUP1)}), 3)

# PCK-043: a range of a Design commit (not-yet rows) and a unit-fix commit whose body change keeps right marks.
X2 = rcase("run right compiled right java right").replace("X-1", "X-2")
C1 = Commit({R: X2}, {R: X2 + "\n=== X-1 one (P)\n--- run refused compiled refused java refused\n--- not yet not supported in Java: this thing\n",
                      T: r_row("no", "no", "no"), ".claude/ledger/selfcheck/T0001-design.tsv": "x\n"}, "Design T0001: x")
C2_BASE = {R: C1.new(R)}
C2 = Commit(C2_BASE, {R: C1.new(R).replace("display a\n", "display b\n")}, "T0001 unit: fix case programs")
RANGE1 = Range(C1, C2)

PREDICATE = [
    ("PCK-026", Fixture({}, {".claude/ledger/selfcheck/T0001-design.tsv": "x\n", R: rcase("run right compiled right java right")}, ["Design T0001: x"])),
    ("PCK-027", Fixture({}, {R: rcase("run right compiled right java right")}, ["Design T0001: x"])),
    ("PCK-028", Fixture({}, {R: rcase("run right compiled right java right")}, ["T0001 unit: fix"])),
]

CASESTATE = [
    ("PCK-029", design(**{R: rcase("run right compiled right java right")}), "errors"),
    ("PCK-030", Fixture({R: rcase("run right compiled right java right")}, {R: rcase("run right compiled right java wrong", extra="--- seen 2\n")}), "run"),
    ("PCK-031", code_case(**{R: rcase("run right compiled right java right")}), "code"),
    ("PCK-032", Fixture({}, {"docs/using/a.md": "x\n"}), "none"),
    ("PCK-032", Fixture({}, {MD: "readme\n", MD2: "readme\n"}, ["docs: readmes in tests"]), "none"),
]

FOLDER_SAMPLES_TRUE = [
    "apps/cobaltite-cli/tests/compile/a.cbl", "apps/cobaltite-cli/tests/flow/controls/a.cbl",
    "apps/cobaltite-cli/tests/flow/programs/a.cbl", "apps/cobaltite-cli/tests/graph/calls/src/a.cbl",
    "apps/cobaltite-cli/tests/graph/cases/mf/src/a.cbl", "apps/cobaltite-cli/tests/graph/text/src/a.cbl",
    "apps/cobaltite-cli/tests/inline/a.cbl", "apps/cobaltite-cli/tests/usage-bytes/a.cbl",
    "apps/cobaltite-cli/tests/settings/ITEMIN", "apps/cobaltite-cli/tests/settings/cobaltite.toml",
    "apps/cobaltite-cli/tests/oracle/a.cbl", "apps/cobaltite-cli/tests/oracle-sjis/a.cbl",
    "apps/cobaltite-cli/tests/oracle-refused/a.cbl", "apps/cobaltite-cli/tests/oracle-statements/a.cbl",
    "apps/cobaltite-cli/tests/strings_cases.txt", "apps/cobaltite-cli/tests/source_cases.json",
    "apps/cobaltite-cli/tests/floating_moves.txt", "apps/cobaltite-cli/tests/mq/client.c",
    "crates/cobaltite-interp/tests/pcw/a.cbl", "crates/cobaltite-parser/tests/micro_focus/a.cbl",
    "crates/cobaltite-cobol/tests/data/a.cbl", "crates/cobaltite-semantics/tests/understood/a.cob",
]
FOLDER_SAMPLES_FALSE = [
    "apps/cobaltite-cli/tests/compile.rs", "apps/cobaltite-cli/tests/three_ways/corpus.rs",
    "crates/cobaltite-interp/tests/pcw.rs", "apps/cobaltite-cli/src/run.rs", "design/precheck.md",
    "tools/dev/precheck.py", "docs/using/a.md", MD, MD2,
]


def whole_tree():
    import glob
    bad = []
    for p in sorted(glob.glob(os.path.join(REPO, "apps/*/tests/*_cases.txt"))):
        rel = os.path.relpath(p, REPO)
        text = open(p, encoding="utf-8", errors="replace").read()
        fam_right = bool(re.search(r"(?:strings|arithmetic)_cases\.txt$", rel))
        uses_ny = "--- not yet " in text
        for cid, b in blocks_of(rel, text):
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


def tree_stats():
    """Counts of the whole tree: blocks with no facts line, debugging_lines blocks with not-yet lines and no marks,
    plain_write blocks with a `--- dialect` facts line."""
    import glob
    no_facts = 0
    no_facts_by_file = {}
    dbl_blocks, dbl_lines, plain, no_mark_lines = [], 0, 0, []
    for p in sorted(glob.glob(os.path.join(REPO, "apps/*/tests/*_cases.txt"))):
        rel = os.path.relpath(p, REPO)
        text = open(p, encoding="utf-8", errors="replace").read()
        for cid, b in blocks_of(rel, text):
            info = case_parts(b)
            if not info["marks"]:
                no_facts += 1
                name = rel.rsplit("/", 1)[-1]
                no_facts_by_file[name] = no_facts_by_file.get(name, 0) + 1
                for way, _ in info["not_yet"]:
                    if way not in ("check", "graph"):
                        no_mark_lines.append((name, cid, way))
                if rel.endswith("debugging_lines_cases.txt") and info["not_yet"]:
                    dbl_blocks.append(cid)
                    dbl_lines += len(info["not_yet"])
            elif rel.endswith("plain_write_cases.txt") and info["facts"].startswith("--- dialect "):
                plain += 1
    return {"no_facts": no_facts, "no_facts_by_file": no_facts_by_file, "dbl_blocks": sorted(dbl_blocks), "dbl_lines": dbl_lines, "plain": plain,
            "no_mark_lines": no_mark_lines}


def ways_parity():
    """Today's ways.ways_of_case against case_parts' marks over every real block, and ways.look old vs new."""
    import glob, importlib.util
    sys.path.insert(0, os.path.join(REPO, "tools/dev"))
    sys.dont_write_bytecode = True
    import ways as w
    diffs, plain = [], {}
    for p in sorted(glob.glob(os.path.join(REPO, "apps/*/tests/*_cases.txt"))):
        rel = os.path.relpath(p, REPO)
        text = open(p, encoding="utf-8", errors="replace").read()
        for cid, b in blocks_of(rel, text):
            old, new = w.ways_of_case(b), case_parts(b)["marks"]
            if old != new:
                diffs.append((rel.rsplit("/", 1)[-1], cid, old, new))
            if rel.endswith("plain_write_cases.txt"):
                key = tuple(sorted(new.items()))
                plain[key] = plain.get(key, 0) + 1
    cwd = os.getcwd()
    os.chdir(REPO)
    try:
        tree = w.tests_for.Tree()
        old_errors, old_notes = w.look(tree, w.all_rows(tree))
        new_parts = {}
        def new_ways_of_case(program):
            if program not in new_parts:
                new_parts[program] = case_parts(program)["marks"]
            return new_parts[program]
        w.ways_of_case = new_ways_of_case
        tree2 = w.tests_for.Tree()
        new_errors, new_notes = w.look(tree2, w.all_rows(tree2))
    finally:
        os.chdir(cwd)
    return diffs, plain, (len(old_errors), len(old_notes), len(new_errors), len(new_notes)), (old_errors, old_notes, new_errors, new_notes)


def report():
    passed = failed = 0
    bad = whole_tree()
    ok = not bad
    st = tree_stats()
    print(f"{'PASS' if ok else 'FAIL'} PCK-037 whole_tree_structure errors={len(bad)} blocks_without_facts={st['no_facts']} "
          f"no_facts_by_file={dict(sorted(st['no_facts_by_file'].items()))} "
          f"debugging_no_marks={len(st['dbl_blocks'])} not_yet_lines={st['dbl_lines']} plain_write_dialect={st['plain']} "
          f"not_yet_lines_without_marks_would_be={len(st['no_mark_lines'])}")
    if st["dbl_lines"] != 20 or len(st["dbl_blocks"]) != 16 or st["no_facts"] != 638:
        print(f"FAIL PCK-037 debugging_blocks={st['dbl_blocks']} lines={st['dbl_lines']} no_facts={st['no_facts']}")
        failed += 1
    passed += ok
    failed += not ok
    for id, fixture, expect, no_tests in TESTS:
        errs = gate(fixture, no_tests=no_tests)
        ok = len(errs) == expect
        extra = f" first=\"{errs[0][:110]}\"" if errs else ""
        if id == "PCK-042/--no-tests":
            ok = ok and any("tests/inline/a.cbl" in e for e in errs)
            extra = f" msg=\"{errs[0][:150]}\"" if errs else ""
        print(f"{'PASS' if ok else 'FAIL'} {id} no_tests={no_tests} expected_errors={expect} got={len(errs)}{extra}")
        passed += ok
        failed += not ok
    for id, fixture in PREDICATE:
        got = is_design_commit(fixture)
        expect = id != "PCK-028"
        ok = got == expect
        print(f"{'PASS' if ok else 'FAIL'} {id} design_change={got}")
        passed += ok
        failed += not ok
    for id, fixture, expect in CASESTATE:
        errs = gate(fixture)
        changed = touches_case(fixture)
        code = any(product_code(p) for p in fixture.files)
        if expect == "errors":
            ok = bool(errs)
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state design range errors={len(errs)}")
        elif expect == "run":
            ok = not errs and changed and not code
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state errors={len(errs)} needs_run={changed and not code} (run lines printed from mapped: see 5e0a50f8ee below)")
        elif expect == "code":
            ok = not errs and code
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state errors={len(errs)} code_in_range={code} needs_run={changed and not code}")
        else:
            ok = not errs and not changed
            print(f"{'PASS' if ok else 'FAIL'} {id} case-state errors={len(errs)} changed_case_files={changed}")
        passed += ok
        failed += not ok
    # PCK-041: executable_case_file over the test folders.
    wrong = [p for p in FOLDER_SAMPLES_TRUE if not executable_case_file(p)] + [p for p in FOLDER_SAMPLES_FALSE if executable_case_file(p)]
    ok = not wrong
    print(f"{'PASS' if ok else 'FAIL'} PCK-041 executable_case_file samples_true={len(FOLDER_SAMPLES_TRUE)} samples_false={len(FOLDER_SAMPLES_FALSE)} wrong={wrong}")
    passed += ok
    failed += not ok
    # PCK-041/PCK-032: a Markdown page under tests (the two real README.md) is not an executable case file, not product
    # code; a change of it is no design change, --no-tests is allowed and case-state says no executable case file changed.
    md_change = Fixture({}, {MD: "readme\n", MD2: "readme\n"}, ["docs: readmes under tests"])
    ok = not executable_case_file(MD) and not executable_case_file(MD2) and not product_code(MD) and not product_code(MD2) \
        and not touches_case(md_change) and not is_design_commit(md_change) and not gate(md_change) and not gate(md_change, no_tests=True)
    print(f"{'PASS' if ok else 'FAIL'} PCK-041 markdown_under_tests touch_case={touches_case(md_change)} no_tests_errors={len(gate(md_change, no_tests=True))} "
          f"case_state={'none' if not touches_case(md_change) else 'changed'}")
    passed += ok
    failed += not ok
    # PCK-042: design change touching a program folder.
    folder = design(**{"apps/cobaltite-cli/tests/inline/a.cbl": "01 a pic x.\n"})
    ok = is_design_commit(folder) and not product_code("apps/cobaltite-cli/tests/inline/a.cbl") and touches_case(folder)
    print(f"{'PASS' if ok else 'FAIL'} PCK-042 program_folder_design_change={is_design_commit(folder)} product_code={product_code('apps/cobaltite-cli/tests/inline/a.cbl')} touches_case={touches_case(folder)}")
    passed += ok
    failed += not ok
    # PCK-034: a design change marking only not-yet rows (R + a row); the whole gate with --no-tests is refused with
    # the message, and the whole gate without --no-tests passes (0 errors). Exit 1 is precheck.py text's exit code
    # (1 if found else 0) and precheck.sh's last line [ "$result" = ok ] after step text fails (FAILED: text).
    d_nt = design(**{R: rcase("run refused compiled refused java refused", extra=notyet), T: r_row("no", "no", "no")})
    g1, g0 = gate(d_nt, no_tests=True), gate(d_nt, no_tests=False)
    ok = is_design_commit(d_nt) and len(g1) == 1 and g1[0] == NO_TESTS_MSG.format(files=R) and not g0
    ok = ok and not gate(code_case(**{R: rcase("run right compiled right java right")}), no_tests=True)
    ok = ok and not gate(d_nt, no_tests=False)
    print(f"{'PASS' if ok else 'FAIL'} PCK-034 design_not_yet_only no_tests=True errors={len(g1)} no_tests=False errors={len(g0)} "
          f"msg=\"{g1[0][:120] if g1 else ''}\"")
    passed += ok
    failed += not ok
    # PCK-045/046: `--- dialect` facts line read; marks {run n/a, compiled n/a, java n/a}; an upgrade of `run` to yes is
    # a tree-today fault, so R3 does not skip plain_write_cases.txt.
    pw_block = "=== FILES-1360a org\n--- dialect MF run n/a compiled n/a java n/a told 19 21\nprogram\n"
    pw_up = pw_block.replace("run n/a", "run yes")
    m45 = case_parts(block_at(blocks_of(PW, pw_block), "FILES-1360a"))["marks"]
    e46 = gate(Fixture({PW: pw_block}, {PW: pw_up}, ["Design T0001: upgrade dialect facts line"]), no_tests=False)
    ok = m45 == {"run": "n/a", "compiled": "n/a", "java": "n/a"} and len(e46) == 1 and "the base tree has it n/a" in e46[0]
    print(f"{'PASS' if ok else 'FAIL'} PCK-045/046 dialect_facts_marks={m45} upgrade_errors={len(e46)} first=\"{e46[0][:110] if e46 else ''}\"")
    passed += ok
    failed += not ok
    # PCK-047..049: repeated ids are paired by occurrence, not collapsed by id.
    e47 = gate(design(**{R: (DUP1 + "\n" + DUP2, DUP1_CHANGED + "\n" + DUP2)}))
    e48 = gate(design(**{Y: (YND1 + "\n" + YND2, YND1_CHANGED + "\n" + YND2)}))
    e49 = gate(design(**{R: (DUP1, DUP1 + "\n" + DUP1)}))
    e_rem = gate(design(**{R: (DUP1 + "\n" + DUP2, DUP1)}))
    ok = len(e47) == 3 and all("its program or expectation changed" in e for e in e47) \
        and len(e48) == 0 and len(e49) == 3 and all("the case is new" in e for e in e49) and len(e_rem) == 0
    print(f"{'PASS' if ok else 'FAIL'} PCK-047/048/049 duplicate_ids first_changed_errors={len(e47)} lookalike_errors={len(e48)} "
          f"extra_occurrence_errors={len(e49)} removed_errors={len(e_rem)}")
    passed += ok
    failed += not ok
    # ways_of_case keeps its answer for every block except the 4 debugging blocks with `--- not yet (run) ... run starts`:
    # old {'run': 'starts'}, new {}; whole-tree ways.py output is the same before and after.
    diffs, plain, counts, pair = ways_parity()
    want_plain = {tuple(sorted({"run": "n/a", "compiled": "n/a", "java": "n/a"}.items())): 149,
                  tuple(sorted({"run": "refused", "compiled": "n/a", "java": "n/a"}.items())): 50,
                  tuple(sorted({"run": "yes", "compiled": "n/a", "java": "n/a"}.items())): 4}
    ok = len(diffs) == 4 and all(cid in ("DBL-026", "DBL-037", "DBL-043", "DBL-095") and old == {"run": "starts"} and new == {} for _, cid, old, new in diffs) \
        and plain == want_plain and counts[0] == counts[2] and counts[1] == counts[3] and pair[0] == pair[2] and pair[1] == pair[3]
    forms = {",".join(k + "=" + v for k, v in x): n for x, n in plain.items()}
    print(f"{'PASS' if ok else 'FAIL'} PCK-045 ways_of_case_changed_blocks={[(d[1], d[2], d[3]) for d in diffs]} "
          f"plain_write_forms={forms} "
          f"ways_look_old={counts[0]}errors/{counts[1]}notes ways_look_new={counts[2]}errors/{counts[3]}notes")
    passed += ok
    failed += not ok
    # PCK-043: a range with a Design commit and a unit-fix commit is judged per commit.
    errs = gate(RANGE1)
    ok = not errs
    print(f"{'PASS' if ok else 'FAIL'} PCK-043 range Design+unit-fix commits={len(RANGE1.commits)} subjects={[c.subject for c in RANGE1.commits]} errors={len(errs)}")
    passed += ok
    failed += not ok
    # PCK-036: a row-only change is not a case-file change and may use --no-tests.
    rowonly = Fixture({T: row(["X-1", "sum", "shown: 1", "ours: a", "yes", "yes", "no", "t::t", "ok"]), "tools/dev/precheck.py": "old\n"},
                      {T: row(["X-1", "sum", "shown: 1", "ours: a", "yes", "yes", "no", "t::t", "refused"]), "tools/dev/precheck.py": "new\n"},
                      ["T1446-2 round 2: x"])
    ok = not touches_case(rowonly) and not gate(rowonly, no_tests=True)
    print(f"{'PASS' if ok else 'FAIL'} PCK-036 row_only_tools touches_case={touches_case(rowonly)} errors_no_tests={len(gate(rowonly, no_tests=True))}")
    passed += ok
    failed += not ok
    print(f"MODEL: {passed} passed, {failed} failed")
    return failed


def git_range(base, head):
    sys.path.insert(0, os.path.join(REPO, "tools/dev"))
    import precheck
    old = os.getcwd()
    os.chdir(REPO)
    try:
        ch = precheck.Change(base, head)
        shas = precheck.git("rev-list", "--reverse", f"{ch.base}..{ch.head}").split()
        commits = []
        for sha in shas:
            sub = precheck.Change(sha + "^", sha)
            subj = precheck.git("log", "-1", "--format=%s", sha).strip()
            c = Commit({}, {p: "" for p in sub.files}, subj)
            c.old, c.new = sub.old, sub.new
            commits.append(c)
        return Range(*commits), ch
    finally:
        os.chdir(old)


def real_commits():
    sys.path.insert(0, os.path.join(REPO, "tools/dev"))
    import precheck
    print("\n-- real commits (the rule model against git) --")
    for base, head, label in [("45c5711b61^", "45c5711b61", "45c5711b61 Design T1460 (the incident, main red)"),
                              ("70c5bf98d0^", "70c5bf98d0", "70c5bf98d0 fix: mark with main's Java state"),
                              ("72de561c87^", "72de561c87", "72de561c87 Design T1460 round 2"),
                              ("5e0a50f8ee^", "5e0a50f8ee", "5e0a50f8ee T1351 unit: fix case programs"),
                              ("371dbddf04^", "371dbddf04", "371dbddf04 code+case (--no-tests look-alike)"),
                              ("480b7ce95^", "480b7ce95", "480b7ce95 code+case (--no-tests look-alike)"),
                              ("25963ff99b^", "25963ff99b", "25963ff99b row-only tools change (--no-tests look-alike)")]:
        commit, ch = git_range(base, head)
        old = os.getcwd()
        os.chdir(REPO)
        try:
            plan = precheck.mapped(ch)
        finally:
            os.chdir(old)
        errs = gate(commit, no_tests=False)
        errs_nt = gate(commit, no_tests=True)
        runs = run_lines_of(plan)
        print(f"{label}: files={len(ch.files)} commits={len(commit.commits)} design={[is_design_commit(c) for c in commit.commits]} "
              f"touches_case={touches_case(commit)} code={any(product_code(p) for p in commit.files)} "
              f"errors={len(errs)} errors_no_tests={len(errs_nt)} run_lines={len(runs)}"
              + (f" first=\"{errs[0][:130]}\"" if errs else ""))
        if head == "5e0a50f8ee":
            print(f"   first run line: {runs[0] if runs else '-'}")
    # PCK-033: a case-table change in mapped (70c5); PCK-035: a compile program in mapped (a2427364d3);
    # PCK-036: a row-only change in mapped (a28e49a93d).
    for base, head, label, want in [("70c5bf98d0^", "70c5bf98d0", "PCK-033 mapped case line (strings_cases)", ("case", "strings_cases")),
                                    ("a2427364d3^", "a2427364d3", "PCK-035 mapped compile line", ("cargo", "--test compile")),
                                    ("a28e49a93d^", "a28e49a93d", "PCK-036 mapped row-only case line (openesql_null)", ("case", "openesql_null"))]:
        old = os.getcwd()
        os.chdir(REPO)
        try:
            ch = precheck.Change(base, head)
            plan = precheck.mapped(ch)
        finally:
            os.chdir(old)
        if want[0] == "case":
            hit = [l for l in plan if l[0] == "case" and l[4] == want[1]]
        else:
            hit = [l for l in plan if l[0] == "cargo" and want[1] in l[3]]
        print(f"{label}: plan_lines={len(plan)} hit={bool(hit)} first={hit[0] if hit else '-'}")
        if head == "a2427364d3":
            print(f"   executable_case_file(compile/a.cbl)={executable_case_file('apps/cobaltite-cli/tests/compile/a.cbl')}; sample compile line: {run_lines_of(hit)[:1]}")


if __name__ == "__main__":
    bad = report()
    real_commits()
    sys.exit(1 if bad else 0)
