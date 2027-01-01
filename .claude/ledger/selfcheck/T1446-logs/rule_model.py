#!/usr/bin/env python3
"""T1446-1 rule model (round 3): the rules of design/tests-for.md and "Reading by tests-for.py" of
design/interfaces.md, run against every TSF row, the real tree, the four committed tables, the real
design/interfaces.tsv and design/interfaces.md at main (63 surfaces) and at T1447-2's branch (table
edits cb29464a7e; Reading section c0808c9c73), the real task-work SKILL.md against DESIGN 18.7, and
the production tests-for.py (Needed.list_of_three_ways).

Rules modelled:
  A. reading and validating design/interfaces.tsv, md-table ids and Interfaces touched (interfaces.md,
     "Reading by tests-for.py"; main's page and t1447's page are checked as committed)
  B. selectors -> commands
  C. a change is the union of tests-for.tsv rows and every matched surface row (main rows and t1447 rows)
  D. precheck.py mapped plan, the --plan output and join_check.py planned()
  E. the three-way/reads tables check on the real files, bad mutations and missing/empty files
  F. docs pages -> page() reading tests + all matched surfaces (docs.three_languages: 12 guide tests)
  G. the task-work skill section equals DESIGN 18.7 and the block has the five fields of 18.1
"""
import csv
import os
import re
import shlex
import subprocess
import sys
from collections import OrderedDict

ROOT = "/home/demo/Workspaces/koopa-rs"
os.chdir(ROOT)
import importlib.util  # noqa: E402
sys.dont_write_bytecode = True
_spec = importlib.util.spec_from_file_location("tests_for", os.path.join(ROOT, "tools/dev/tests-for.py"))
TF = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(TF)  # the real tests-for.py (tests-for.tsv reader and list_of_three_ways)

TREE = TF.Tree()
FILES = set(TREE.files)
BASE_COMMIT = subprocess.run(["git", "rev-parse", "main"], capture_output=True, text=True, check=True).stdout.strip()
MAIN_SNAPSHOT = "6a70ec6129"        # main commit the real interfaces table/page are read at
T1447_TABLE_COMMIT = "cb29464a7e"   # T1447-2: reader, tables check and the three row edits
T1447_READING_COMMIT = "c0808c9c73" # T1447-2: Reading by tests-for.py rewritten from the code


def show(commit, path):
    return subprocess.run(["git", "show", f"{commit}:{path}"], capture_output=True, text=True, check=True).stdout


INTERFACES_MAIN = show(MAIN_SNAPSHOT, "design/interfaces.tsv")
INTERFACES_MD_MAIN = show(MAIN_SNAPSHOT, "design/interfaces.md")
INTERFACES_T1447 = show(T1447_TABLE_COMMIT, "design/interfaces.tsv")
INTERFACES_MD_T1447 = show(T1447_READING_COMMIT, "design/interfaces.md")
CONSUMERS = {"parser", "semantics", "ir", "run", "compiled", "java", "check", "lint", "graph", "format", "rules",
             "runtime", "description", "cli", "lsp", "gui", "project", "plsql", "mcs", "docs", "tests", "tooling", "design"}
DOCUMENTS = "cargo test --locked --no-fail-fast -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases"
GOLDEN = "COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden"
FULL_THREE_WAYS = "COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- three_ways"
TABLES = "python3 tools/dev/precheck.py tables"
RULES_PY = {"python3 tools/dev/precheck_test.py", "python3 tools/dev/ways_test.py", "python3 tools/dev/tests_for_test.py",
            "python3 tools/dev/join_check_test.py", "python3 tools/dev/branch_check_test.py", TABLES}
RULES_WHOLE = {("cobaltite-rules", t) for t in ("dialect_questions", "docs_contents", "manual_pages", "unspecified",
                                                "old_names", "design_cases", "every_form")}
GUIDE_TESTS = ["guide_assign", "guide_chains", "guide_copybooks", "guide_directives", "guide_exhibit", "guide_program_names",
               "guide_replace", "guide_shells", "guide_source_units", "guide_sqlerrd", "guide_strict", "guide_versions"]
HEADER = ["surface", "paths", "contract", "consumers", "required", "evidence"]
PASS, FAIL = [], []


def check(cid, name, got, want, ok=None):
    good = (got == want) if ok is None else ok
    (PASS if good else FAIL).append(cid)
    print(("MODEL PASS  " if good else "MODEL FAIL  ") + f"{cid} {name}" + ("" if good else f"  got={got!r} want={want!r}"))


# ---------- A. paths, test functions and the inventory ----------

def entry_matches(entry, path):
    if "*" in entry or "?" in entry:
        rx, at = [], 0
        for m in re.finditer(r"\*\*/|\*\*|\*|\?", entry):
            rx.append(re.escape(entry[at:m.start()]))
            rx.append({"**/": r"(?:.*/)?", "**": r".*", "*": r"[^/]*", "?": r"[^/]"}[m[0]])
            at = m.end()
        rx.append(re.escape(entry[at:]))
        return re.fullmatch("".join(rx), path) is not None
    return path == entry or path.startswith(entry + "/")


def path_matches(entry, path):
    return entry_matches(entry.rstrip("/"), path)


def named(whole, name):
    return whole == name or whole.endswith("/" + name)


def target_roots(name, files):
    """The test binary roots whose path is named by `name`: (crate, target, [files of its folder])."""
    out = []
    for f in files:
        m = re.fullmatch(r"((?:crates|apps)/[^/]+)/tests/(?:.+/)?([^/]+)\.rs", f)
        if m and named(f, name):
            folder = f[:-3]
            crate = m.group(1)
            target = f.rsplit("/tests/", 1)[1].removesuffix(".rs").removesuffix("/main")
            out.append((crate, target, [f]))
        elif f.endswith("/main.rs") and named(f, name):
            folder = f[:-len("/main.rs")]
            crate, target = folder.rsplit("/tests", 1)
            out.append((crate, target, [f]))
    return out


def test_fns_of(root):
    """The #[test] function names of a test binary: its root file and any file under tests/<target>/."""
    folder = root[:-3] if root.endswith(".rs") else root
    files = [f for f in FILES if f == root or f.startswith(folder + "/")]
    names = set()
    for f in files:
        for item in TREE.rust_of(f).items:
            if item.is_test:
                names.add(item.name)
    return names


def test_fns_named(name):
    names = set()
    roots = target_roots(name, FILES)
    for _, _, files_of_root in roots:
        names |= test_fns_of(files_of_root[0])
    return names, roots


def crate_exists(crate, files):
    return any(f in files for f in (f"crates/{crate}/Cargo.toml", f"apps/{crate}/Cargo.toml"))


def crate_has_tests(crate, files):
    if any(re.fullmatch(r"(crates|apps)/%s/tests/[^/]+\.rs" % re.escape(crate), f) or
           re.fullmatch(r"(crates|apps)/%s/tests/[^/]+/main\.rs" % re.escape(crate), f) for f in files):
        return True
    for f in files:
        if f.startswith((f"crates/{crate}/src/", f"apps/{crate}/src/")) and f.endswith(".rs"):
            if "#[test]" in TREE.read(f):
                return True
    return False


def case_table_ids():
    ids = set()
    for f in FILES:
        if f.endswith("_cases.txt") and "/tests/" in f:
            ids |= {i.lower() for i in TF.blocks(TREE.read(f)) if i}
        elif f.startswith("design/cases/") and f.endswith(".tsv"):
            for line in TREE.read(f).splitlines()[1:]:
                if line:
                    ids.add(line.split("\t")[0].lower())
    return ids


CASE_IDS = case_table_ids()


def check_three_ways(name, files):
    """Fault or None of one three_ways name (design/tests-for.md, "tests-for.py --check faults")."""
    if name == "":
        return "names no three_ways name (empty)"
    if name == "*":
        return None
    bad = f"names no three_ways name {name}"
    if name.startswith("generated::"):
        return None if len(name) > len("generated::") else bad
    if name.endswith("*"):
        base = name[:-1]
        if "::" not in base:
            return bad
        f, prefix = base.split("::", 1)
        fns, roots = test_fns_named(f)
        if not roots:
            return f"{bad}: no test file {f}"
        if not fns:
            return f"{bad}: {f} has no test"
        if prefix and not any(t.startswith(prefix) for t in fns):
            return f"{bad}: no test begins {prefix}"
        return None
    if "#" in name:
        place, h = name.rsplit("#", 1)
        if not re.fullmatch(r"[0-9a-f]{8}", h):
            return f"{bad}: hash is not 8 hex digits"
        if ".txt::" in place:
            cf, cid = place.split(".txt::", 1)
            tables = [f for f in files if (f == cf + ".txt" or f.endswith("/" + cf + ".txt")) and "/tests/" in f]
            if not tables:
                return f"{bad}: no cases table {cf}.txt"
            if not any(cid.lower() in {i.lower() for i in TF.blocks(TREE.read(t))} for t in tables):
                return f"{bad}: {cf}.txt has no case {cid}"
            return None
        if place.endswith(".cbl"):
            if any("/tests/" in f and (f == place or f.endswith("/" + place)) for f in files):
                return None
            return f"{bad}: no file {place}"
        if "::" in place:
            f, t = place.split("::", 1)
            fns, roots = test_fns_named(f)
            if not roots:
                return f"{bad}: no test file {f}"
            if t not in fns:
                return f"{bad}: no test {t}"
            return None
        return bad
    if "::" in name:
        f, t = name.split("::", 1)
        fns, roots = test_fns_named(f)
        if not roots:
            return f"{bad}: no test file {f}"
        if t not in fns:
            return f"{bad}: no test {t}"
        return None
    if name.endswith(".rs"):
        if target_roots(name, files):
            return None
        return f"{bad}: no test file"
    if name.endswith((".cbl", ".txt")):
        if any(f.endswith("/" + name) and "/tests/" in f for f in files):
            return None
        return f"{bad}: no file"
    return None  # a case id of design/cases or any other text (Pattern::Text)


def check_selector(s, files):
    """Fault (after the surface prefix) or None of one required selector."""
    if s in ("docs", "golden:full", "tables"):
        if s == "docs":
            for t in ("docs_contents", "manual_pages", "design_cases"):
                if not any(f in files for f in (f"apps/cobaltite-rules/tests/{t}.rs", f"crates/cobaltite-rules/tests/{t}.rs")):
                    return f"names no docs test {t}"
        if s == "golden:full" and not any(f in files for f in ("apps/cobaltite-cli/tests/golden.rs", "crates/cobaltite-cli/tests/golden.rs")):
            return "names no golden test"
        return None
    if s.startswith("test:"):
        rest = s[5:]
        left, sep, fn = rest.partition("::")
        parts = left.split(":")
        crate = "cobaltite-" + parts[0]
        if not crate_exists(crate, files):
            return f"names no crate {crate}"
        if len(parts) == 1:
            return None if crate_has_tests(crate, files) else f"names no tests in {crate}"
        if len(parts) > 2:
            return f"names no test target {parts[1]} in {crate}"
        target = parts[1]
        roots = [f for f in files if re.fullmatch(r"(crates|apps)/%s/tests/%s(?:\.rs|/main\.rs)" % (re.escape(crate), re.escape(target)), f)]
        if not roots:
            return f"names no test target {target} in {crate}"
        if not sep:
            return None
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", fn):
            return f"names no test {fn} in {roots[0]}"
        fns = test_fns_of(roots[0])
        if fn not in fns:
            return f"names no test {fn} in {roots[0]}"
        return None
    if s.startswith("three_ways:"):
        names = s[len("three_ways:"):]
        if not names:
            return "names no three_ways name (empty)"
        for name in names.split(","):
            why = check_three_ways(name, files)
            if why:
                return why
        return None
    if s.startswith("script:"):
        p = s[len("script:"):]
        if p in files and p.startswith("tools/dev/"):
            return None
        return f"names no script {p}"
    if s.startswith("oracle:"):
        fn = s[len("oracle:"):]
        text = TREE.read("apps/cobaltite-cli/tests/oracle.rs")
        return None if f"fn {fn}(" in text else f"names no oracle test {fn}"
    return f"is not a selector: {s}"


def parse_surfaces(text, files, with_faults=True, md_text=None):
    """(rows, faults) of design/interfaces.tsv; md_text defaults to design/interfaces.md of the working tree."""
    if text is None:
        return [], []
    rows, faults, seen = [], [], {}
    lines = text.replace("\r", "").split("\n")
    if not lines or lines[0].split("\t") != HEADER:
        return [], ["design/interfaces.tsv:1: the header is not surface<TAB>paths<TAB>contract<TAB>consumers<TAB>required<TAB>evidence"]
    for n, line in enumerate(lines[1:], 2):
        if not line or line.startswith("#"):
            continue
        cells = line.split("\t")
        if len(cells) != 6:
            faults.append(f"design/interfaces.tsv:{n}: {len(cells)} columns, not 6")
            continue
        surface, paths, contract, consumers, required, evidence = cells
        if surface in seen:
            faults.append(f"design/interfaces.tsv:{n}: surface {surface} is there twice")
        seen[surface] = n
        if not re.fullmatch(r"[a-z][a-z0-9_]*(\.[a-z0-9_]+)+", surface):
            faults.append(f"design/interfaces.tsv:{n}: surface {surface} is not lowercase dotted")
        if not contract.strip():
            faults.append(f"design/interfaces.tsv:{n}: surface {surface}: no contract")
        if not consumers.strip():
            faults.append(f"design/interfaces.tsv:{n}: surface {surface}: no consumer")
        for c in [c.strip() for c in consumers.split(";") if c.strip()]:
            if c not in CONSUMERS:
                faults.append(f"design/interfaces.tsv:{n}: surface {surface}: consumer {c} is not one of the consumers of design/interfaces.md")
        plist = [p.strip() for p in paths.split(";") if p.strip()]
        if not plist:
            faults.append(f"design/interfaces.tsv:{n}: surface {surface}: no path")
        for p in plist:
            if not any(path_matches(p, f) for f in files):
                faults.append(f"design/interfaces.tsv:{n}: surface {surface}: path {p} matches no file of the tree")
        selist = [s.strip() for s in required.split(";") if s.strip()]
        if not selist:
            faults.append(f"design/interfaces.tsv:{n}: surface {surface}: no required selector")
        for s in selist:
            why = check_selector(s, files)
            if why:
                faults.append(f"design/interfaces.tsv:{n}: surface {surface}: required {s} {why}")
        elist = [e.strip() for e in evidence.split(";") if e.strip()]
        if not elist:
            faults.append(f"design/interfaces.tsv:{n}: surface {surface}: no evidence")
        for e in elist:
            bare = e.rstrip("/")
            if not (bare in files or any(f.startswith(bare + "/") for f in files)):
                faults.append(f"design/interfaces.tsv:{n}: surface {surface}: evidence {e} is not a file or a non-empty directory in the tree")
        rows.append({"surface": surface, "paths": plist, "consumers": [c.strip() for c in consumers.split(";") if c.strip()],
                     "required": selist, "evidence": elist, "line": n})
    if with_faults and rows:
        faults += md_table_faults(lines, rows, files, md_text)
    return rows, faults


def md_table_faults(tsv_lines, rows, files, md_text=None):
    """The ids of design/interfaces.md's surface tables against design/interfaces.tsv, both ways."""
    if md_text is None:
        if "design/interfaces.md" not in files:
            return []
        md_text = TREE.read("design/interfaces.md")
    out = []
    in_md = {}
    inside = False
    for n, line in enumerate(md_text.splitlines(), 1):
        if re.match(r"^##\s+The surfaces\b", line):
            inside = True
            continue
        if inside and re.match(r"^##\s", line):
            break
        if not inside:
            continue
        m = re.match(r"^\|\s*`([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)`\s*\|", line)
        if m:
            in_md.setdefault(m.group(1), n)
    have = {r["surface"]: r["line"] for r in rows}
    for r in rows:
        if r["surface"] not in in_md:
            out.append(f"design/interfaces.tsv:{r['line']}: surface {r['surface']} has no row in the tables of design/interfaces.md")
    for sid, n in in_md.items():
        if sid not in have:
            out.append(f"design/interfaces.md:{n}: the table has surface {sid}, which design/interfaces.tsv does not have")
    return out


def touched_faults(design_pages, rows):
    """Top-level design/*.md Interfaces touched blocks naming a surface id not in the table."""
    known = {r["surface"] for r in rows}
    out = []
    for name, text in sorted(design_pages.items()):
        inside = False
        for n, line in enumerate(text.splitlines(), 1):
            if re.match(r"^#+\s.*Interfaces touched", line) or line.strip().startswith("Interfaces touched:"):
                inside = True
                rest = line.split("Interfaces touched:", 1)[1] if "Interfaces touched:" in line else ""
                for m in re.finditer(r"`([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)`", rest):
                    if m.group(1) not in known:
                        out.append(f"design/{name}:{n}: Interfaces touched names surface {m.group(1)}, which the table does not have")
                continue
            if inside:
                if line.startswith("#"):
                    inside = False
                    continue
                if not line.strip():
                    continue
                for m in re.finditer(r"`([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)`", line):
                    if m.group(1) not in known:
                        out.append(f"design/{name}:{n}: Interfaces touched names surface {m.group(1)}, which the table does not have")
    return list(dict.fromkeys(out))


def design_pages():
    return {f[len("design/"):]: TREE.read(f) for f in FILES if re.fullmatch(r"design/[^/]+\.md", f)}


def faults(tree, own=None, newest=None):
    """The one check --check and precheck.py text call (Sources.wrong + unread_tables + surfaces + Interfaces touched)."""
    own = own or TF.Sources(tree.read(TF.TABLE))
    out = list(own.wrong(tree, newest or TF.Sources(TF.newest_table(tree))))
    out += list(TF.unread_tables(tree))
    text = tree.read("design/interfaces.tsv") if "design/interfaces.tsv" in tree.files else None
    rows, surf = parse_surfaces(text, tree.files)
    out += surf
    if rows:
        out += touched_faults({k: v for k, v in design_pages().items() if k != "README.md"}, rows)
    return out


# ---------- B. selectors -> commands ----------

class Needed:
    def __init__(self):
        self.crates = OrderedDict()
        self.whole = OrderedDict()
        self.some = OrderedDict()
        self.others = OrderedDict()
        self.ways = OrderedDict()
        self.databases = OrderedDict()
        self.ways_star = False
        self.surfaces = []

    def add(self, kind, key, value, why):
        d = getattr(self, kind)
        if kind == "crates":
            d.setdefault(value, []).append(why)
        elif kind == "whole":
            d.setdefault(key, []).append(why)
        elif kind == "some":
            d.setdefault(key, {}).setdefault(value, []).append(why)
        elif kind == "others":
            d.setdefault(value, []).append(why)
        elif kind == "ways":
            for name in value.split(","):
                d.setdefault(name, []).append(why)
        elif kind == "databases":
            d.setdefault(key, []).append(why)


def add_selector(need, row, path, s):
    why = f"surface {row['surface']}: {path}"
    if s.startswith("test:"):
        left, _, fn = s[5:].partition("::")
        parts = left.split(":")
        crate = "cobaltite-" + parts[0]
        if len(parts) == 1:
            need.add("crates", crate, crate, why)
        elif not fn:
            need.add("whole", (crate, parts[1]), parts[1], why)
        else:
            need.add("some", (crate, parts[1]), fn, why)
    elif s.startswith("three_ways:"):
        names = s[len("three_ways:"):]
        if names == "*":
            need.ways_star = True
            need.others.setdefault(FULL_THREE_WAYS, []).append(why)
        else:
            need.add("ways", None, names, why)
    elif s == "docs":
        need.add("others", None, DOCUMENTS, why)
    elif s == "golden:full":
        need.add("others", None, GOLDEN, why)
    elif s == "tables":
        need.add("others", None, TABLES, why)
    elif s.startswith("script:"):
        need.add("others", None, "python3 " + s[len("script:"):], why)
    elif s.startswith("oracle:"):
        need.add("databases", s[len("oracle:"):], s[len("oracle:"):], why)


def map_change(paths, rows, need=None):
    need = need or Needed()
    for path in paths:
        for row in rows:
            if any(path_matches(p, path) for p in row["paths"]):
                need.surfaces.append((row["surface"], path, tuple(row["consumers"])))
                for s in row["required"]:
                    add_selector(need, row, path, s)
    return need


def surface_lines(need):
    return [f"surface {s} ({'; '.join(c)}): {p}" for s, p, c in dict.fromkeys(need.surfaces)]


def lines_of(need):
    """What tests-for.py (told) prints for the mapped part: shell command lines."""
    out = []
    for crate in need.crates:
        out.append(f"cargo test --locked --no-fail-fast -p {crate}")
    whole = [k for k in need.whole if k[0] not in need.crates]
    for crate in OrderedDict.fromkeys(c for c, _ in whole):
        ts = [t for c, t in whole if c == crate]
        out.append(f"cargo test --locked --no-fail-fast -p {crate} " + " ".join(f"--test {t}" for t in ts))
    for (crate, target), fns in need.some.items():
        if crate in need.crates or (crate, target) in need.whole:
            continue
        out.append(f"cargo test --locked --no-fail-fast -p {crate} --test {target} -- {' '.join(fns)}")
    for cmd in need.others:
        out.append(cmd)
    if need.ways:
        out.append(f"COBALTITE_THREE_WAYS={shlex.quote(','.join(need.ways))} cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- three_ways")
    for test in need.databases:
        out.append(f"COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh {test}")
    return out


# ---------- D. precheck mapped plan, --plan and join_check ----------

def precheck_plan(crates_plan, cases_plan, need):
    """Lines (kind, env, crate, a, b, c) as precheck.py mapped prints them."""
    out = []
    whole = OrderedDict((k, v) for k, v in need.whole.items() if k[0] not in need.crates)
    for crate, opts in crates_plan:
        if crate in need.crates:
            continue  # mapped whole crate supersedes its narrower options
        out.append(("cargo", "-", crate, " ".join(opts) or "-", "-", "-"))
    for crate in need.crates:
        out.append(("cargo", "-", crate, "-", "-", "-"))
    for crate, target in whole:
        if (crate, target) in RULES_WHOLE:
            continue
        if any(c == crate and target in o for c, o in crates_plan if ("--test " + target) in " ".join(o)):
            continue
        out.append(("cargo", "-", crate, f"--test {target}", "-", "-"))
    case_keys = {(c, t) for _, c, t, _ in cases_plan}
    for ids, c, t, n in cases_plan:
        if (c, t) in RULES_WHOLE:
            continue
        if c in need.crates or (c, t) in whole:
            continue
        out.append(("case", "-", c, ids, t, n))
    for (crate, target), fns in need.some.items():
        if crate in need.crates or (crate, target) in whole or (crate, target) in RULES_WHOLE:
            continue
        already = {n for ids, c, t, n in cases_plan if c == crate and t == target for n in n.split()}
        left = [f for f in fns if f not in already]
        if not left:
            continue
        out.append(("cargo", "-", crate, f"--test {target} -- {' '.join(left)}", "-", "-"))
    for cmd in need.others:
        if cmd == DOCUMENTS or cmd == TABLES or cmd in RULES_PY or cmd == "cargo check --locked --workspace --tests":
            continue  # rules step runs docs and the tool tests and tables; the check step runs the workspace check
        if cmd == GOLDEN or "golden" in cmd:
            out.append(("skip", "-", "-", "golden:full left to the full test of the batch", "-", "-"))
            continue
        if cmd == FULL_THREE_WAYS:
            out.append(("skip", "-", "-", "three_ways: whole run left to the full test of the batch", "-", "-"))
            continue
        if cmd.startswith(("python3 ", "bash ")):
            out.append(("python", "-", "-", cmd, "-", "-"))
            continue
        env = cmd.split(" ", 1)[0] if "=" in cmd.split(" ", 1)[0] else "-"
        rest = cmd.split(" ", 1)[1] if env != "-" else cmd
        out.append(("cargo-env", env, "-", rest, "-", "-"))
    if need.ways:
        out.append(("cargo-env", "COBALTITE_THREE_WAYS=" + ",".join(need.ways), "cobaltite-cli", "--test three_ways -- three_ways", "-", "-"))
    for test in need.databases:
        out.append(("skip", "-", "-", f"oracle {test}: needs a database", "-", "-"))
    return out


def plan_text(crates_plan, cases_plan, need):
    """tests-for.py --plan: 4-field cargo lines, # run: python/bash lines, # left lines (design/tests-for.md)."""
    out = []
    for crate, opts in crates_plan:
        if crate in need.crates:
            continue
        targets = [o[7:] for o in opts if o.startswith("--test ")]
        if targets:
            out += [(crate, t, "-", "") for t in targets]
        else:
            out += [(crate, "--lib" if "--lib" in opts else "--bins", "-", "")]
    for crate in need.crates:
        out.append((crate, "*", "-", ""))
    whole = OrderedDict((k, v) for k, v in need.whole.items() if k[0] not in need.crates)
    for crate, target in whole:
        out.append((crate, target, "-", ""))
    for ids, c, t, n in cases_plan:
        if c in need.crates or (c, t) in whole:
            continue
        out.append((c, t, ids, n))
    for (crate, target), fns in need.some.items():
        if crate in need.crates or (crate, target) in whole:
            continue
        already = {n for ids, c, t, n in cases_plan if c == crate and t == target for n in n.split()}
        left = [f for f in fns if f not in already]
        if left:
            out.append((crate, target, "-", " ".join(left)))
    if DOCUMENTS in need.others:
        for t in ("docs_contents", "manual_pages", "design_cases"):
            out.append(("cobaltite-rules", t, "-", ""))
    run = []
    for cmd in need.others:
        if cmd == DOCUMENTS or cmd == GOLDEN or cmd == FULL_THREE_WAYS or "golden" in cmd:
            continue
        if cmd.startswith(("python3 ", "bash ")):
            run.append(cmd)
        elif cmd == "cargo check --locked --workspace --tests":
            run.append(cmd)
    left = []
    for cmd in need.others:
        if "golden" in cmd:
            left.append(f"{cmd}: left to the full test")
    if need.ways or need.ways_star or any(c[1] == "three_ways" for c in out):
        left.append("three_ways: left to the full test")
    for test in need.databases:
        left.append(f"{test}: needs a database")
    return out, run, left


def join_check_planned(text):
    """The reading join_check.py::planned() makes of --plan: (cargo rows, python/bash commands, left lines)."""
    rows, run, left = [], [], []
    for line in text.splitlines():
        if not line:
            continue
        if line.startswith("# run: "):
            run.append(line[len("# run: "):])
        elif line.startswith("# "):
            left.append(line[2:])
        else:
            c, t, ids, f = line.split("\t")
            rows.append((c, t, tuple(f.split()), "" if ids == "-" else ids))
    return rows, run, left


def join_check_plan_text(plan_rows, run, left):
    lines = ["\t".join(r) for r in plan_rows]
    lines += [f"# run: {c}" for c in run]
    lines += [f"# {l}" for l in left]
    return "\n".join(lines)


# ---------- E. tables check (precheck.py tables) ----------

def rows_of_table(name, text):
    res = []
    for n, line in enumerate(text.replace("\r", "").split("\n"), 1):
        if not line or line.startswith("#"):
            continue
        if n == 1 and line.split("\t")[0] in ("program", "way", "what differs"):
            continue
        res.append((n, line.split("\t")))
    return res


def program_fault(p, files):
    """Fault or None of a differences.tsv program (is_of / Pattern::of of three_ways.rs and selection.rs)."""
    if p.startswith("generated::"):
        return None
    base = f"the program {p}"
    if p.endswith("*"):
        start = p[:-1]
        if "::" not in start:
            return f"{base} is not generated::…, path::test#hash, path::test* or path.cbl#hash"
        f, prefix = start.split("::", 1)
        fns, roots = test_fns_named(f)
        if not roots:
            return f"{base} is in no test: {f} does not exist"
        if prefix and not any(t.startswith(prefix) for t in fns):
            return f"{base} is in no test: {f} has no test beginning {prefix}"
        if not prefix and not fns:
            return f"{base} is in no test: {f} has no test"
        return None
    if "#" in p:
        place, h = p.rsplit("#", 1)
        if not re.fullmatch(r"[0-9a-f]{8}", h):
            return f"{base} is not generated::…, path::test#hash, path::test* or path.cbl#hash"
        if ".txt::" in place:
            cf, cid = place.split(".txt::", 1)
            tables = [f for f in files if (f == cf + ".txt" or f.endswith("/" + cf + ".txt")) and "/tests/" in f]
            if not tables:
                return f"{base} is in no test: {cf}.txt does not exist"
            if not any(cid.lower() in {i.lower() for i in TF.blocks(TREE.read(t))} for t in tables):
                return f"{base} is in no test: {cf}.txt is no cases table"
            return None
        if place.endswith(".cbl"):
            if any(f == place or f.endswith("/" + place) for f in files):
                return None
            return f"{base} is in no test: {place} does not exist"
        if "::" in place:
            f, t = place.split("::", 1)
            fns, roots = test_fns_named(f)
            if not roots:
                return f"{base} is in no test: {f} does not exist"
            if t not in fns:
                return f"{base} is in no test: {f} has no test {t}"
            return None
        return f"{base} is not generated::…, path::test#hash, path::test* or path.cbl#hash"
    return f"{base} is not generated::…, path::test#hash, path::test* or path.cbl#hash"


def not_lowered_fault(pid, files):
    if "/" in pid:
        folder, name = pid.split("/", 1)
        ok = folder in ("gc", "ibm", "mf", "mf-inside", "rm") and f"apps/cobaltite-cli/tests/graph/cases/{folder}/src/{name}.cbl" in files
        return None if ok else f"the program {pid} is in no tests/compile, tests/flow/programs or tests/graph/cases folder"
    ok = any(f in files for f in (f"apps/cobaltite-cli/tests/compile/{pid}.cbl", f"apps/cobaltite-cli/tests/flow/programs/{pid}.cbl"))
    return None if ok else f"the program {pid} is in no tests/compile, tests/flow/programs or tests/graph/cases folder"


def tables_faults(tables, files=FILES):
    """tables: name -> text for the four committed tables (a missing key or None: does not exist)."""
    out = []
    seen = {}
    def rows_of(name):
        text = tables.get(name)
        if text is None:
            out.append(f"{name} does not exist")
            return []
        found = rows_of_table(name, text)
        if not found:
            out.append(f"{name} is empty")
        return found
    for name, ways, cols, count_col in (("apps/cobaltite-cli/tests/three_ways/not_yet.tsv", ("compiled", "java"), (3, 4), True),
                                        ("apps/cobaltite-cli/tests/three_ways/messages.tsv", ("compiled", "java"), (4,), False)):
        for n, c in rows_of(name):
            if len(c) not in cols:
                out.append(f"{name}:{n}: {len(c)} columns, not {' or '.join(map(str, cols))}")
                continue
            if any(not x for x in c):
                out.append(f"{name}:{n}: a cell is empty")
            way = re.sub(r" \(not MF\)$", "", c[0]) if name.endswith("messages.tsv") else c[0]
            if way not in ways or (name.endswith("messages.tsv") and c[0] != way and not c[0].endswith(" (not MF)")):
                out.append(f"{name}:{n}: way '{c[0]}' is not compiled or java" + (" (with (not MF))" if name.endswith("messages.tsv") else ""))
            if count_col and len(c) == 4 and not re.fullmatch(r"[1-9][0-9]*", c[3]):
                out.append(f"{name}:{n}: the count '{c[3]}' is not a positive whole number")
            key = (name, tuple(c))
            if key in seen:
                out.append(f"{name}:{n}: the row is there twice (at {seen[key]})")
            seen[key] = n
    dname = "apps/cobaltite-cli/tests/three_ways/differences.tsv"
    for n, c in rows_of(dname):
        if len(c) != 3:
            out.append(f"{dname}:{n}: {len(c)} columns, not 3")
            continue
        if any(not x for x in c):
            out.append(f"{dname}:{n}: a cell is empty")
            continue
        why = program_fault(c[1].strip(), files)
        if why:
            out.append(f"{dname}:{n}: {why}")
        key = (dname, tuple(c))
        if key in seen:
            out.append(f"{dname}:{n}: the row is there twice (at {seen[key]})")
        seen[key] = n
    nname = "apps/cobaltite-cli/tests/reads/not-lowered.tsv"
    for n, c in rows_of(nname):
        if len(c) != 2:
            out.append(f"{nname}:{n}: {len(c)} columns, not 2")
            continue
        if any(not x for x in c):
            out.append(f"{nname}:{n}: a cell is empty")
        why = not_lowered_fault(c[0].strip(), files)
        if why:
            out.append(f"{nname}:{n}: {why}")
    return out


TABLE_NAMES = ("apps/cobaltite-cli/tests/three_ways/not_yet.tsv", "apps/cobaltite-cli/tests/three_ways/messages.tsv",
               "apps/cobaltite-cli/tests/three_ways/differences.tsv", "apps/cobaltite-cli/tests/reads/not-lowered.tsv")


def real_tables():
    return {n: TREE.read(n) for n in TABLE_NAMES}


# ---------- F. docs pages ----------

def reading_tests(path):
    """The tests which read a docs page, as page() of tests-for.py finds them (real sources)."""
    name = re.sub(r"^docs/(zh/|ja/)?", "", path)
    out = []
    if path.startswith("docs/") and "/" in name:
        for root in TREE.roots:
            for test in TREE.tests_using(root, lambda i: name in i.text, name):
                out.append((TF.package(root), root.rsplit("/", 1)[1][:-3], test.name))
    return out


def docs_mapping(path, rows):
    """Union of page(path) and every matched surface row: (reading tests, commands)."""
    need = map_change([path], rows)
    reading = reading_tests(path)
    for crate, target, fn in reading:
        need.add("some", (crate, target), fn, path)
    return reading, need


# ---------- real rows: design/interfaces.tsv at main and at T1447-2 ----------

def production_list_of_three_ways(old_text, new_text, path, name):
    """Call the production Needed.list_of_three_ways of tools/dev/tests-for.py on an old/new file text."""
    class ReadTree:
        def read(self, p):
            return new_text if p == path else TREE.read(p)
    class Fake:
        def __init__(self):
            self.tree = ReadTree()
            self.ways = {}
            self.notes = []
        def old(self, p):
            return old_text
    fake = Fake()
    result = TF.Needed.list_of_three_ways(fake, path, name)
    return result, fake.ways, fake.notes


# ---------- G. skill text against DESIGN 18.7 ----------

def design_187_block():
    text = TREE.read("tools/pm/DESIGN.md")
    m = re.search(r"### 18\.7 .*?\n.*?\n```\n(.*?)\n```", text, re.S)
    return m.group(1) if m else None


def skill_section():
    text = TREE.read(".claude/skills/task-work/SKILL.md")
    m = re.search(r"(## Public surface: read before coding, and write in your Result\n.*?)(?=\n## )", text, re.S)
    return m.group(1).strip() if m else None


def inventory_faults(tree):
    """Surface faults and Interfaces touched faults of a tree (empty when design/interfaces.tsv is absent)."""
    text = tree.read("design/interfaces.tsv") if "design/interfaces.tsv" in tree.files else None
    rows, surf = parse_surfaces(text, tree.files)
    out = list(surf)
    if rows:
        pages = {f[len("design/"):]: tree.read(f) for f in tree.files if re.fullmatch(r"design/[^/]+\.md", f)}
        out += touched_faults({k: v for k, v in pages.items() if k != "README.md"}, rows)
    return out


class NoInterfaces:
    """The real tree without design/interfaces.tsv."""
    def __init__(self, tree):
        self.tree = tree
        self.files = set(tree.files) - {"design/interfaces.tsv"}

    def read(self, path):
        return "" if path == "design/interfaces.tsv" else self.tree.read(path)

    def __getattr__(self, name):
        return getattr(self.tree, name)


# ---------- main checks ----------

MAIN_ROWS, MAIN_FAULTS = parse_surfaces(INTERFACES_MAIN, FILES, md_text=INTERFACES_MD_MAIN)
T47_ROWS, T47_FAULTS = parse_surfaces(INTERFACES_T1447, FILES, md_text=INTERFACES_MD_T1447)
BY = {r["surface"]: r for r in MAIN_ROWS}
T47_BY = {r["surface"]: r for r in T47_ROWS}
THREE_WAYS_TRANSLATOR = {"compile.rs", "programs.rs", "micro_focus.rs", "library_routines_java.rs", "arithmetic_cases.txt",
                         "strings_cases.txt", "control_cases.txt", "table_cases.txt"}


def mapping(paths, rows=None):
    return map_change(paths, MAIN_ROWS if rows is None else rows)


def full_mapping(path, rows=None):
    """tests-for.tsv line + source() rules of tests-for.py + every matched surface row."""
    rows = MAIN_ROWS if rows is None else rows
    need = map_change([path], rows)
    tests = TF.Sources(TREE.read(TF.TABLE)).tests(path)
    for t in tests or []:
        crate, _, name = t.partition(":")
        crate = "cobaltite-" + crate
        if t == "oracle:" + name or crate == "cobaltite-oracle" or t.startswith("oracle:"):
            need.add("databases", name, name, path)
        elif name:
            need.add("whole", (crate, name), name, path)
        else:
            need.add("crates", crate, crate, path)
    if path.endswith(".kg") or TF.package(path) == "cobaltite-core":
        for c in ("cobaltite-semantics", "cobaltite-interp"):
            need.add("crates", c, c, path)
        need.add("others", None, GOLDEN, path)
    return need


def line_number(text, needle):
    for n, line in enumerate(text.splitlines(), 1):
        if needle in line:
            return n
    return -1


def blockquote_of_design(heading, end):
    """The '> ' blockquote lines of design/tests-for.md between a start phrase and an end marker."""
    text = TREE.read("design/tests-for.md")
    start = text.find(heading)
    stop = text.find(end, start)
    if start < 0 or stop < 0:
        return None
    out = []
    for line in text[start:stop].splitlines():
        if line.startswith("> "):
            out.append(line[2:])
        elif line.strip() == ">":
            out.append("")
    return "\n".join(out)


def precheck_step_order():
    sh = TREE.read("tools/dev/precheck.sh")
    markers = [("commit", "step commit"), ("text", "step text"), ("check", "step check"), ("clippy", "step clippy"),
               ("rules", "step rules"), ("results", "step results"), ("tests", "step tests")]
    found = {name: sh.find(marker) for name, marker in markers}
    if any(v < 0 for v in found.values()):
        return []
    return [k for k, _ in sorted(found.items(), key=lambda kv: kv[1])]


def main():
    print(f"MAIN tree {BASE_COMMIT}; main committed interfaces.tsv@{MAIN_SNAPSHOT} ({len(MAIN_ROWS)} surfaces, {len(MAIN_FAULTS)} faults); "
          f"t1447 table@{T1447_TABLE_COMMIT} + Reading@{T1447_READING_COMMIT} ({len(T47_ROWS)} surfaces, {len(T47_FAULTS)} faults)")
    print(f"working-tree design/interfaces.tsv rows: {len([l for l in TREE.read('design/interfaces.tsv').splitlines()[1:] if l and not l.startswith('#')])}")
    # --- TSF-001..006 ---
    blines = INTERFACES_MAIN.split("\n")
    rr, ff = parse_surfaces("\n".join([blines[0], "# comment", ""] + blines[1:]), FILES, md_text=INTERFACES_MD_MAIN)
    check("TSF-001", "loads header, skips # and blank lines, 63 real main surfaces, no fault", (len(rr), ff), (63, []))
    check("TSF-002", "exact path dialects.rs matches only grammar.cobol on main",
          [r["surface"] for r in MAIN_ROWS if any(path_matches(p, "crates/cobaltite-grammars/src/dialects.rs") for p in r["paths"])],
          ["grammar.cobol"])
    check("TSF-003", "directory prefix matches inside, not same-named sibling", (entry_matches("crates/cobaltite-grammars/src", "crates/cobaltite-grammars/src/base.rs"),
          entry_matches("crates/cobaltite-grammars/src", "crates/cobaltite-grammars/srcX/a.rs")), (True, False))
    check("TSF-004", "one * is one segment (real cases.tables glob)", (entry_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/arithmetic_cases.txt"),
          entry_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/sub/x_cases.txt")), (True, False))
    check("TSF-005", "** is across segments", (entry_matches("crates/**/x.rs", "crates/a/b/x.rs"), entry_matches("crates/**/x.rs", "crates/x.rs"),
          entry_matches("crates/**/x.rs", "crates/a/b/y.rs")), (True, True, False))
    need = mapping(["crates/cobaltite-ir/src/undefined.rs", "crates/cobaltite-ir/src/lower.rs"])
    check("TSF-006", "two changes collect the union; reasons name surface and path",
          ({"ir.model", "ir.undefined", "java.areas", "ir.lower.recursion"} <= {s for s, _, _ in need.surfaces},
           any(s.startswith("surface ir.model:") for v in need.whole.values() for s in v),
           any(s.startswith("surface ir.lower.recursion:") for v in need.whole.values() for s in v)),
          (True, True, True))
    # --- TSF-007..016 selectors ---
    n = Needed(); add_selector(n, BY["grammar.cobol"], "x", "test:grammars")
    check("TSF-007", "test:<crate> is the whole crate", list(n.crates), ["cobaltite-grammars"])
    n = Needed(); add_selector(n, BY["parser.diagrams"], "x", "test:parser:diagrams")
    check("TSF-008", "test:<crate>:<target> is the whole test binary", list(n.whole), [("cobaltite-parser", "diagrams")])
    n = Needed(); add_selector(n, BY["semantics.ids"], "x", "test:cli:json::ids_in_the_docs")
    check("TSF-009", "test:<crate>:<target>::<fn> is the named #[test] function", {k: list(v) for k, v in n.some.items()}, {("cobaltite-cli", "json"): ["ids_in_the_docs"]})
    n = Needed()
    add_selector(n, BY["ir.undefined"], "x", "three_ways:compile.rs,with_data.rs")
    add_selector(n, BY["ir.undefined"], "x", "three_ways:file_cases.txt")
    check("TSF-010", "three_ways names merge into one command", (list(n.ways), len(n.others)), (["compile.rs", "with_data.rs", "file_cases.txt"], 0))
    star_sel = [s for s in T47_BY["messages.three_ways"]["required"] if s.startswith("three_ways:")]
    n = Needed(); add_selector(n, T47_BY["messages.three_ways"], "x", "three_ways:*")
    check("TSF-011", "three_ways:* is the whole run, left to the batch (t1447 messages.three_ways)", (star_sel, n.ways_star, FULL_THREE_WAYS in n.others, list(n.ways)),
          (["three_ways:*"], True, True, []))
    n = Needed(); add_selector(n, BY["parser.diagrams"], "x", "docs")
    check("TSF-012", "docs adds the document command", list(n.others), [DOCUMENTS])
    n = Needed(); add_selector(n, BY["grammar.cobol"], "x", "golden:full")
    check("TSF-013", "golden:full adds the golden command", list(n.others), [GOLDEN])
    n = Needed(); add_selector(n, BY["parser.diagrams"], "x", "script:tools/dev/precheck_test.py")
    check("TSF-014", "script adds python3", list(n.others), ["python3 tools/dev/precheck_test.py"])
    n = Needed(); add_selector(n, BY["ir.sql"], "x", "oracle:statements_of_pro_cobol")
    check("TSF-015", "oracle adds a database test", list(n.databases), ["statements_of_pro_cobol"])
    n = Needed(); add_selector(n, BY["messages.cli"], "x", "tables")
    check("TSF-016", "tables adds the consistency check", (list(n.others), "tables" in BY["messages.cli"]["required"]), ([TABLES], True))
    # --- TSF-017..024, 056..058, 064: faults ---
    check("TSF-017", "no interfaces.tsv: no surfaces and no fault", parse_surfaces(None, FILES), ([], []))
    need18 = mapping(["vendor/oracle/src/aq.rs"])
    full18 = full_mapping("vendor/oracle/src/aq.rs")
    check("TSF-018", "vendor/oracle/src/aq.rs matches no surface on main; tests-for.tsv row only",
          (need18.surfaces, list(need18.ways), list(full18.crates), list(full18.databases)),
          ([], [], ["cobaltite-description"], ["statements_of_pro_cobol"]))
    head = "\t".join(HEADER) + "\n"
    def faults_of(row, md_text=INTERFACES_MD_MAIN, wf=False):
        return parse_surfaces(head + row + "\n", FILES, with_faults=wf, md_text=md_text)[1]
    path_ok = "crates/cobaltite-ir/src/undefined.rs"
    ev_ok = "docs/using/"
    check("TSF-019", "bad surface id and duplicate",
          (any("is not lowercase dotted" in f for f in faults_of(f"Bad.surface\t{path_ok}\tc\tparser\tdocs\t{ev_ok}")),
           any("is there twice" in f for f in faults_of(f"a.b\t{path_ok}\tc\tparser\tdocs\t{ev_ok}\na.b\t{path_ok}\tc\tparser\tdocs\t{ev_ok}"))), (True, True))
    check("TSF-020", "bad consumer named", any("consumer frobnicator is not one of the consumers" in f for f in faults_of(f"a.b\t{path_ok}\tc\tfrobnicator\tdocs\t{ev_ok}")), True)
    check("TSF-021", "dead path named", any("path crates/nope/ matches no file of the tree" in f for f in faults_of(f"a.b\tcrates/nope/\tc\tparser\tdocs\t{ev_ok}")), True)
    check("TSF-022", "missing evidence named", (any("evidence docs/nope.md is not a file" in f for f in faults_of(f"a.b\t{path_ok}\tc\tparser\tdocs\tdocs/nope.md")),
          any("evidence crates/nope is not a file" in f for f in faults_of(f"a.b\t{path_ok}\tc\tparser\tdocs\tcrates/nope"))), (True, True))
    bad = faults_of(f"a.b\t{path_ok}\tc\tparser\tnosuch:cli; test:nosuch:cli; test:cli:nosuch; test:cli:json::no_such_test; script:tools/dev/nope.py; oracle:no_such; three_ways:nosuch.rs\tdocs/using/")
    check("TSF-023", "bad selectors each named", [any(w in f for f in bad) for w in ("is not a selector", "names no crate", "names no test target", "names no test", "names no script", "names no oracle test", "names no three_ways name")], [True] * 7)
    tf = touched_faults({"tests-for.md": "## Interfaces touched\n- `tooling.tests_for` (tooling, tests)\n- `nosuch.surface`\n"}, MAIN_ROWS)
    check("TSF-024", "Interfaces touched names an id not in the table", tf, ["design/tests-for.md:3: Interfaces touched names surface nosuch.surface, which the table does not have"])
    # TSF-025: surface lines, told commands, plan shape, join_check reading
    need25 = mapping(["apps/cobaltite-cli/tests/three_ways/messages.tsv"])
    ptxt = "\n".join([*surface_lines(need25), *lines_of(need25)])
    rows25, run25, left25 = plan_text([], [], need25)
    parsed25 = join_check_planned(join_check_plan_text(rows25, run25, left25))
    check("TSF-025", "surface line before commands; --plan 4-field rows, docs cargo rows, # run: python (tables), # left; planned() reads all",
          (surface_lines(need25)[0].startswith("surface java.translator ("), any("cargo test" in l for l in lines_of(need25)),
           all(len(r) == 4 for r in rows25), ("cobaltite-rules", "docs_contents", "-", "") in rows25,
           TABLES in run25, any("three_ways: left to the full test" in l for l in left25),
           len(parsed25[0]) == len(rows25), parsed25[1] == run25, parsed25[2] == left25),
          (True, True, True, True, True, True, True, True, True))
    # TSF-026..034 families on the real main table
    need = full_mapping("crates/cobaltite-grammars/kg/Cobol.kg")
    check("TSF-026", "Cobol.kg: tests-for row + source() crates (grammars, parser, kg, semantics, interp), surfaces grammar.cobol + semantics.source_units, ways 9",
          ([s for s, _, _ in need.surfaces] == ["grammar.cobol", "semantics.source_units"],
           all(c in need.crates for c in ("cobaltite-grammars", "cobaltite-parser", "cobaltite-kg", "cobaltite-semantics", "cobaltite-interp")),
           all(("cobaltite-cli", t) in need.whole for t in ("source_units", "source_cases", "guide_source_units", "graph_warnings")),
           ("cobaltite-rules", "every_form") in need.whole,
           DOCUMENTS in need.others, GOLDEN in need.others, len(need.ways) == 9),
          (True, True, True, True, True, True, True))
    check("TSF-027", "cases.tables glob matches arithmetic_cases.txt, not a subfolder file, and the entry exists",
          (entry_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/arithmetic_cases.txt"),
           entry_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/sub/x_cases.txt"),
           "apps/cobaltite-cli/tests/*_cases.txt" in BY["cases.tables"]["paths"]), (True, False, True))
    need = full_mapping("crates/cobaltite-parser/src/parser.rs")
    check("TSF-028", "parser.rs: matches parser.core only; crates core, parser, backend, semantics; cli semantics + check_for; ways compile.rs; golden",
          ([s for s, _, _ in need.surfaces], set(need.crates) >= {"cobaltite-parser", "cobaltite-core", "cobaltite-backend", "cobaltite-semantics"},
           ("cobaltite-cli", "semantics") in need.whole, ("cobaltite-cli", "check_for") in need.whole,
           list(need.ways) == ["compile.rs"], GOLDEN in need.others),
          (["parser.core"], True, True, True, True, True))
    need = full_mapping("crates/cobaltite-ir/src/undefined.rs")
    want_whole29 = {("cobaltite-interp", "programs"), ("cobaltite-java", "programs"), ("cobaltite-interp", "mf_hostfd"),
                    ("cobaltite-interp", "mf_organization"), ("cobaltite-interp", "micro_focus_bits"), ("cobaltite-java", "mf_hostfd"),
                    ("cobaltite-cli", "compile"), ("cobaltite-cli", "graph_cases"), ("cobaltite-cli", "reads"), ("cobaltite-cli", "with_data"),
                    ("cobaltite-cli", "file_cases"), ("cobaltite-cli", "flow_trace"), ("cobaltite-java", "files_and_calls"),
                    ("cobaltite-java", "starting_values"), ("cobaltite-cli", "jacoco"), ("cobaltite-cli", "coverage"), ("cobaltite-interp", "sql")}
    want_ways29 = ["compile.rs", "programs.rs", "graph_cases.rs", "with_data.rs", "file_cases.txt", "arithmetic_cases.txt",
                   "data_cases.txt", "table_cases.txt", "call_cases.txt", "pointers.rs", "files_and_calls.rs", "starting_values.rs"]
    check("TSF-029", "undefined.rs: matches ir.model, ir.undefined, java.areas; cobaltite-java crate; whole set; ways 12; golden",
          ([s for s, _, _ in need.surfaces], list(need.crates), want_whole29 <= set(need.whole), list(need.ways) == want_ways29, GOLDEN in need.others),
          (["ir.model", "ir.undefined", "java.areas"], ["cobaltite-java"], True, True, True))
    need = full_mapping("crates/cobaltite-java/src/areas.rs")
    want_ways30 = ["compile.rs", "programs.rs", "files_and_calls.rs", "starting_values.rs", "with_data.rs", "micro_focus.rs",
                   "library_routines_java.rs", "arithmetic_cases.txt", "strings_cases.txt", "control_cases.txt", "table_cases.txt", "pointers.rs"]
    check("TSF-030", "areas.rs: ir.place.size, java.translator, java.areas; union with concrete selection of 12 names; no star",
          ([s for s, _, _ in need.surfaces], list(need.ways) == want_ways30, not need.ways_star, FULL_THREE_WAYS not in need.others,
           ("cobaltite-java", "files_and_calls") in need.whole, ("cobaltite-java", "pointers") in need.whole, DOCUMENTS in need.others),
          (["ir.place.size", "java.translator", "java.areas"], True, True, True, True, True, True))
    need31_main = mapping(["crates/cobaltite-ir/src/lower.rs"], MAIN_ROWS)
    need31_t47 = mapping(["crates/cobaltite-ir/src/lower.rs"], T47_ROWS)
    check("TSF-031", "lower.rs: ir.model + ir.lower.recursion; reads, source_units, source_cases; guide_source_units only after T1447-2; ways 4",
          ([s for s, _, _ in need31_main.surfaces], ("cobaltite-semantics", "forbidden") in need31_main.whole,
           all(("cobaltite-cli", t) in need31_main.whole for t in ("reads", "source_units", "source_cases")),
           ("cobaltite-cli", "guide_source_units") not in need31_main.whole,
           ("cobaltite-cli", "guide_source_units") in need31_t47.whole,
           set(need31_main.ways) == {"compile.rs", "programs.rs", "graph_cases.rs", "objects.rs"},
           list(need31_t47.ways) == list(need31_main.ways)),
          (["ir.model", "ir.lower.recursion"], True, True, True, True, True, True))
    need = full_mapping("crates/cobaltite-rules/unspecified/calls.toml")
    want_ways32 = {"compile.rs", "arithmetic_cases.txt", "table_cases.txt", "file_cases.txt", "unspecified.rs", "policy_of_file.rs", "input.rs"}
    check("TSF-032", "calls.toml: java.unspecified + messages.uca; tests, tables, docs, precheck_test, ways 7",
          ([s for s, _, _ in need.surfaces], ("cobaltite-rules", "unspecified") in need.whole, ("cobaltite-java", "unspecified") in need.whole,
           ("cobaltite-cli", "unspecified") in need.whole, ("cobaltite-cli", "policy_of_file") in need.whole,
           TABLES in need.others, DOCUMENTS in need.others, "python3 tools/dev/precheck_test.py" in need.others,
           set(need.ways) == want_ways32),
          (["java.unspecified", "messages.uca"], True, True, True, True, True, True, True, True))
    need = full_mapping("apps/cobaltite-cli/src/unspecified.rs")
    want_ways33 = {"unspecified.rs", "policy_of_file.rs", "input.rs", "compile.rs", "with_data.rs"}
    check("TSF-033", "cli/unspecified.rs: messages.uca + messages.cli + cli.commands; tables, docs, precheck_test, ways 5",
          ([s for s, _, _ in need.surfaces], TABLES in need.others,
           all(("cobaltite-cli", t) in need.whole for t in ("input", "settings", "unspecified", "policy_of_file", "help", "scan", "terminal")),
           set(need.ways) == want_ways33),
          (["messages.uca", "messages.cli", "cli.commands"], True, True, True))
    # TSF-034..036 docs with real reading tests and union of surfaces (main rows)
    en = "docs/using/other-results.md"
    reading_en, need_en = docs_mapping(en, MAIN_ROWS)
    reading_zh, need_zh = docs_mapping("docs/zh/using/other-results.md", MAIN_ROWS)
    gui_reading, need_gui = docs_mapping("docs/using/gui-features.md", MAIN_ROWS)
    check("TSF-034", "docs en: 33 reading tests + docs.three_languages 12 guide tests + docs + precheck_test",
          (len(reading_en) == 33, [s for s, _, _ in need_en.surfaces] == ["docs.three_languages"],
           all(("cobaltite-cli", g) in need_en.whole for g in GUIDE_TESTS), DOCUMENTS in need_en.others,
           "python3 tools/dev/precheck_test.py" in need_en.others),
          (True, True, True, True, True))
    check("TSF-035", "docs zh alone: same 33 reading tests, same union, language check allows one translation",
          (reading_zh == reading_en, list(need_zh.whole) == list(need_en.whole), [s for s, _, _ in need_zh.surfaces] == ["docs.three_languages"],
           languages_expect(["docs/zh/using/other-results.md"]) == []),
          (True, True, True, True))
    check("TSF-036", "gui-features.md: no reading test; union is docs.three_languages (12 guide tests + docs + precheck_test)",
          (gui_reading == [], [s for s, _, _ in need_gui.surfaces] == ["docs.three_languages"],
           all(("cobaltite-cli", g) in need_gui.whole for g in GUIDE_TESTS), DOCUMENTS in need_gui.others,
           "python3 tools/dev/precheck_test.py" in need_gui.others),
          (True, True, True, True, True))
    # TSF-037 changed row of differences.tsv: production list_of_three_ways
    diff_path = "apps/cobaltite-cli/tests/three_ways/differences.tsv"
    real_diff = TREE.read(diff_path)
    diff_lines = real_diff.splitlines()
    last_program = diff_lines[-1].split("\t")[1]
    res_add, ways_add, notes_add = production_list_of_three_ways("\n".join(diff_lines[:-1]) + "\n", real_diff, diff_path, "differences.tsv")
    need37m = mapping([diff_path], MAIN_ROWS)
    for w, why in ways_add.items():
        need37m.ways[w] = why
    need37t = mapping([diff_path], T47_ROWS)
    for w, why in ways_add.items():
        need37t.ways[w] = why
    idx = next(i for i, l in enumerate(diff_lines) if l and not l.startswith("#") and "\t" in l and l.split("\t")[1] != "program")
    old_prog = diff_lines[idx].split("\t")[1]
    changed_line = "\t".join([diff_lines[idx].split("\t")[0], "generated::changed program"] + diff_lines[idx].split("\t")[2:])
    old_text = "\n".join(diff_lines[:idx] + [changed_line] + diff_lines[idx + 1:]) + "\n"
    res_ch, ways_ch, _ = production_list_of_three_ways(old_text, real_diff, diff_path, "differences.tsv")
    old_comma = real_diff
    new_comma = real_diff + "\njava status+out\tsome_case.txt::A-1#deadbeef,other\tx\n"
    res_com, ways_com, _ = production_list_of_three_ways(real_diff, real_diff + "\njava status+out\tgenerated::a,generated::b\tx\n", diff_path, "differences.tsv")
    res_hash, ways_hash, _ = production_list_of_three_ways(real_diff, real_diff + "\n# a comment only\n", diff_path, "differences.tsv")
    res_msg, ways_msg, notes_msg = production_list_of_three_ways(real_diff, real_diff + "\nengine out\tpath::x#00000000\tx\n", "apps/cobaltite-cli/tests/three_ways/messages.tsv", "messages.tsv")
    check("TSF-037", "differences.tsv changed row: production list_of_three_ways selects changed/added programs; tables; surfaces; main no *, t1447 * skip",
          (res_add is None and ways_add.get(last_program) == diff_path,
           old_prog in ways_ch and "generated::changed program" in ways_ch,
           list(ways_com) == ["generated::a*"],
           ways_hash == {},
           [s for s, _, _ in need37m.surfaces] == ["java.translator", "messages.three_ways", "corpus.compile_tests"],
           THREE_WAYS_TRANSLATOR <= set(need37m.ways) and last_program in need37m.ways and not need37m.ways_star,
           TABLES in need37m.others and DOCUMENTS in need37m.others and "python3 tools/dev/precheck_test.py" in need37m.others,
           need37t.ways_star and FULL_THREE_WAYS in need37t.others,
           THREE_WAYS_TRANSLATOR <= set(need37t.ways) and last_program in need37t.ways and "file_cases.txt" not in need37t.ways,
           ways_msg == {} and any("name the ones they are for in COBALTITE_THREE_WAYS" in x for x in notes_msg)),
          (True, True, True, True, True, True, True, True, True, True))
    # TSF-038 messages.tsv, not_yet.tsv, not-lowered.tsv
    for name, extra, surfaces, with_file_cases in (
            ("apps/cobaltite-cli/tests/three_ways/messages.tsv", ("compile", "flow_trace", "reads", "graph_cases", "golden"),
             ["java.translator", "messages.three_ways", "corpus.compile_tests"], True),
            ("apps/cobaltite-cli/tests/three_ways/not_yet.tsv", ("compile", "flow_trace", "reads", "graph_cases", "golden"),
             ["java.translator", "messages.three_ways", "corpus.compile_tests"], True),
            ("apps/cobaltite-cli/tests/reads/not-lowered.tsv", ("reads", "graph_cases", "compile", "flow_trace", "golden"),
             ["messages.not_lowered", "corpus.compile_tests"], False)):
        need = mapping([name], MAIN_ROWS)
        label = name.rsplit("/", 1)[1]
        if with_file_cases:
            check("TSF-038", f"{label}: tables, selection, surfaces, rows on main", (TABLES in need.others, all(("cobaltite-cli", t) in need.whole for t in extra),
                  [s for s, _, _ in need.surfaces] == surfaces, THREE_WAYS_TRANSLATOR <= set(need.ways), "file_cases.txt" in need.ways),
                  (True, True, True, True, True))
        else:
            check("TSF-038", f"{label}: tables, golden, selection, surfaces, rows", (TABLES in need.others, GOLDEN in need.others,
                  all(("cobaltite-cli", t) in need.whole for t in extra), [s for s, _, _ in need.surfaces] == surfaces, list(need.ways) == ["compile.rs"]),
                  (True, True, True, True, True))
    # TSF-039..045, 059, 060, 063 mapped plan
    need = mapping(["crates/cobaltite-parser/src/parser.rs"], MAIN_ROWS)
    plan = precheck_plan([("cobaltite-parser", ["--lib"])], [("-", "cobaltite-rules", "every_form", "some_fn")], need)
    cargos = [p for p in plan if p[0] == "cargo"]
    check("TSF-039", "mapped plan: whole crate supersedes --lib; rules targets (every_form, design_cases, docs_contents, manual_pages, dialect_questions, unspecified, old_names) not repeated; mapped whole crates added",
          (("cargo", "-", "cobaltite-parser", "-", "-", "-") in cargos,
           not any(p[2] == "cobaltite-parser" and p[3] == "--lib" for p in cargos),
           not any(p[0] == "case" and p[4] == "every_form" for p in plan),
           not any(p[0] == "cargo" and "every_form" in p[3] for p in plan),
           ("cargo", "-", "cobaltite-semantics", "-", "-", "-") in cargos),
          (True, True, True, True, True))
    need = mapping(["apps/cobaltite-cli/tests/three_ways/messages.tsv"], MAIN_ROWS)
    plan40 = precheck_plan([], [("-", "cobaltite-cli", "three_ways", "differences_need_a_line results_of_run")], need)
    case40 = [p for p in plan40 if p[0] == "case"]
    cargo40 = [p for p in plan40 if p[0] == "cargo" and p[2] == "cobaltite-cli" and "--test three_ways" in p[3]]
    check("TSF-040", "mapped plan: case line with ids - keeps space-separated names in c; functions already in case lines dropped",
          (any(p[4] == "three_ways" and p[5] == "differences_need_a_line results_of_run" for p in case40),
           not any("differences_need_a_line" in p[3] for p in cargo40),
           any("a_class_which_cannot_start_is_not_yet" in p[3] for p in cargo40)),
          (True, True, True))
    need41 = mapping(["apps/cobaltite-cli/tests/three_ways/messages.tsv"], T47_ROWS)
    need41.databases["statements_of_pro_cobol"] = ["x"]
    need41.others[GOLDEN] = ["x"]
    plan41 = precheck_plan([], [], need41)
    skips = [p[3] for p in plan41 if p[0] == "skip"]
    check("TSF-041", "mapped plan: golden, three_ways:* (messages.three_ways on t1447) and oracle are skip lines; selection is one cargo-env line",
          (any("golden:full" in s for s in skips), any("three_ways: whole run" in s for s in skips), any("needs a database" in s for s in skips),
           sum(1 for p in plan41 if p[0] == "cargo-env" and "COBALTITE_THREE_WAYS=" in p[1]) == 1),
          (True, True, True, True))
    need = mapping(["docs/using/other-results.md"], MAIN_ROWS)
    plan42 = precheck_plan([], [], need)
    check("TSF-042", "mapped plan: docs and precheck_test.py are run by the rules step, not repeated; guide tests are cargo rows",
          (DOCUMENTS in need.others, not any(p[0] == "python" and "docs_contents" in p[3] for p in plan42),
           not any(p[0] == "python" and "precheck_test.py" in p[3] for p in plan42),
           any(p[0] == "cargo" and p[3] == "--test guide_assign" for p in plan42)),
          (True, True, True, True))
    bad_text = INTERFACES_MAIN + "a.b\t" + path_ok + "\tc\tparser\tnosuch\t" + ev_ok + "\n"
    _, bf = parse_surfaces(bad_text, FILES, with_faults=False)
    check("TSF-043", "a bad surface row is a text-step fault and stops before cargo steps; the step order stays commit,text,check,clippy,rules,results,tests",
          (any("is not a selector" in f for f in bf), precheck_flow(bool(bf)) == ["commit", "text", "notes"],
           precheck_step_order() == ["commit", "text", "check", "clippy", "rules", "results", "tests"]),
          (True, True, True))
    plan44 = precheck_plan([("cobaltite-cli", ["--test", "a_cases"])], [("A-1", "cobaltite-cli", "a_cases", "a_cases")], Needed())
    check("TSF-044", "changed test file and case keep the existing crates/cases plan", (plan44[0][0], plan44[1][0]), ("cargo", "case"))
    need45 = full_mapping("vendor/oracle/src/aq.rs")
    plan45 = precheck_plan([], [], need45)
    check("TSF-045", "vendor/oracle/src/aq.rs: no surface; mapped plan is tests-for.tsv only: cobaltite-description whole crate + oracle skip",
          (need45.surfaces, list(need45.crates), list(need45.databases),
           ("cargo", "-", "cobaltite-description", "-", "-", "-") in plan45,
           any(p[0] == "skip" and "oracle statements_of_pro_cobol: needs a database" == p[3] for p in plan45)),
          ([], ["cobaltite-description"], ["statements_of_pro_cobol"], True, True))
    # TSF-046..050, 061, 066 tables
    tables = real_tables()
    check("TSF-046", "four committed real tables: no fault", tables_faults(tables), [])
    bad = dict(tables)
    bad["apps/cobaltite-cli/tests/three_ways/not_yet.tsv"] = tables["apps/cobaltite-cli/tests/three_ways/not_yet.tsv"] + "compiled\tx\ty\njava\t\tz\nweird\ta\tb\ncompiled\tc\td\t0\ncompiled\tc\td\t0\ncompiled\ta\tb\tc\td\n"
    f = tables_faults(bad)
    check("TSF-047", "not_yet faults on a mutated real table: columns, empty, way, count, duplicate",
          (sum("columns, not 3 or 4" in x for x in f) == 1, sum("a cell is empty" in x for x in f) >= 1, sum("way 'weird' is not compiled or java" in x for x in f) == 1,
           sum("not a positive whole number" in x for x in f) == 2, sum("there twice" in x for x in f) == 1), (True, True, True, True, True))
    bad = dict(tables)
    bad["apps/cobaltite-cli/tests/three_ways/messages.tsv"] = tables["apps/cobaltite-cli/tests/three_ways/messages.tsv"] + "java\tx\ty\njava\t\ty\tz\nweird\ta\tb\tc\njava (not MF)\ta\tb\tc\njava (not MF)\ta\tb\tc\n"
    f = tables_faults(bad)
    check("TSF-048", "messages faults on a mutated real table: 4 columns, empty, way, duplicate",
          (sum("3 columns, not 4" in x for x in f) == 1, sum("a cell is empty" in x for x in f) == 1,
           sum("way 'weird' is not compiled or java" in x for x in f) == 1, sum("there twice" in x for x in f) == 1), (True, True, True, True))
    bad = dict(tables)
    bad["apps/cobaltite-cli/tests/three_ways/differences.tsv"] = tables["apps/cobaltite-cli/tests/three_ways/differences.tsv"] + "java out\tnoHash\ta\njava out\tapps/nope.rs::x#deadbeef\ta\njava out\tapps/cobaltite-cli/tests/input.rs::no_such_test#deadbeef\ta\njava out\tapps/cobaltite-cli/tests/input.rs::zzz_*#deadbeef\ta\njava out\tapps/cobaltite-cli/tests/input.rs::zzz_*\ta\n"
    f = tables_faults(bad)
    forms = {"generated": 0, "wild": 0, "cbl": 0, "rs": 0, "other": 0}
    prog_rows = rows_of_table("apps/cobaltite-cli/tests/three_ways/differences.tsv", tables["apps/cobaltite-cli/tests/three_ways/differences.tsv"])
    for n, c in prog_rows:
        p = c[1]
        if p.startswith("generated::"):
            forms["generated"] += 1
        elif p.endswith("*"):
            forms["wild"] += 1
        elif ".cbl#" in p:
            forms["cbl"] += 1
        elif ".rs::" in p:
            forms["rs"] += 1
        else:
            forms["other"] += 1
    arith_id = next(i for i in TF.blocks(TREE.read("apps/cobaltite-cli/tests/arithmetic_cases.txt")) if i)
    cases_ok = program_fault(f"apps/cobaltite-cli/tests/arithmetic_cases.txt::{arith_id}#00000007", FILES) is None
    cases_bad = program_fault("apps/cobaltite-cli/tests/arithmetic_cases.txt::NO-SUCH#00000007", FILES) is not None
    all_real_ok = all(check_three_ways(c[1].strip(), FILES) is None for _, c in prog_rows)
    check("TSF-049", "differences real table: all 234 rows accepted (61 generated, 6 wildcard, 8 cbl#hash, 159 rs::test#hash); bad forms fault; cases.txt::id#hash accepted",
          (forms, all_real_ok, cases_ok, cases_bad,
           sum("is not generated::…, path::test#hash, path::test* or path.cbl#hash" in x for x in f) == 1,
           sum("apps/nope.rs does not exist" in x for x in f) == 1,
           sum("has no test no_such_test" in x for x in f) == 1,
           sum("has no test beginning zzz_" in x for x in f) == 1),
          ({"generated": 61, "wild": 6, "cbl": 8, "rs": 159, "other": 0}, True, True, True, True, True, True, True))
    real_nl = next(l.split("\t")[0] for l in tables["apps/cobaltite-cli/tests/reads/not-lowered.tsv"].splitlines()[1:] if l)
    plain_compile = next(f.rsplit("/", 1)[1][:-4] for f in FILES if f.startswith("apps/cobaltite-cli/tests/compile/") and f.endswith(".cbl"))
    plain_flow = next(f.rsplit("/", 1)[1][:-4] for f in FILES if f.startswith("apps/cobaltite-cli/tests/flow/programs/") and f.endswith(".cbl"))
    bad = dict(tables)
    bad["apps/cobaltite-cli/tests/reads/not-lowered.tsv"] = tables["apps/cobaltite-cli/tests/reads/not-lowered.tsv"] + "gc/nosuch\twhy\ndb2/dfl000\twhy\n"
    f = tables_faults(bad)
    check("TSF-050", "not-lowered fault on a mutated real table; real graph and plain compile/flow ids accepted (TSF-061)",
          (sum("is in no tests/compile, tests/flow/programs or tests/graph/cases folder" in x for x in f) == 2,
           not_lowered_fault(real_nl, FILES) is None, not_lowered_fault(plain_compile, FILES) is None,
           not_lowered_fault(plain_flow, FILES) is None, not_lowered_fault("db2/dfl325", FILES) is not None),
          (True, True, True, True, True))
    check("TSF-061", "not-lowered lookup forms: graph folder/name and plain compile/flow ids", (real_nl, plain_compile, plain_flow, not_lowered_fault("gc/nosuch", FILES)),
          (real_nl, plain_compile, plain_flow, "the program gc/nosuch is in no tests/compile, tests/flow/programs or tests/graph/cases folder"))
    # TSF-066 missing or empty table file
    dname, mname, nname, lname = TABLE_NAMES[2], TABLE_NAMES[1], TABLE_NAMES[0], TABLE_NAMES[3]
    miss = {k: v for k, v in tables.items() if k != dname}
    f_miss = tables_faults(miss)
    f_empty = {}
    for k, v in tables.items():
        empty = dict(tables)
        empty[k] = "" if k != nname else "way\tprogram\twhat differs\n"
        f_empty[k] = tables_faults(empty)
    check("TSF-066", "missing or empty table files fault with the exact words and no other fault of that file",
          (f_miss == [dname + " does not exist"], f_empty[mname] == [mname + " is empty"],
           f_empty[nname] == [nname + " is empty"], f_empty[dname] == [dname + " is empty"], f_empty[lname] == [lname + " is empty"]),
          (True, True, True, True, True))
    # TSF-051 three_ways itself
    check("TSF-051", "differences_need_a_line exists in three_ways.rs", "fn differences_need_a_line(" in TREE.read("apps/cobaltite-cli/tests/three_ways.rs"), True)
    # TSF-052, 053 skill text against DESIGN 18.7 (real files)
    block = design_187_block()
    section = skill_section()
    check("TSF-052", "SKILL.md Public surface section equals DESIGN 18.7 fenced block", (block is not None, section == block), (True, True))
    check("TSF-053", "skill Result block has the five fields of 18.1 and no consumers/changed field",
          (section is not None and "Public surface: none" in section and "- surface: <id> | files: <path or glob>, … | codes: … | fronts: … | dialects: …" in section
           and "consumers" in section and "changed" not in section.split("for each changed surface")[0].replace("changed surface", "")),
          True)
    # TSF-054 three_ways name forms in --check (all forms named in the design)
    compile_tests = test_fns_of("apps/cobaltite-cli/tests/compile.rs")
    sample_test = sorted(compile_tests)[0]
    sample_prefix = sample_test[:4]
    case_file = "apps/cobaltite-cli/tests/arithmetic_cases.txt"
    sample_case = next(i for i in TF.blocks(TREE.read(case_file)) if i)
    accepted = ["*", "generated::MF accept x", f"compile.rs::{sample_test}", f"compile.rs::{sample_test}#deadbeef",
                f"compile.rs::{sample_prefix}*", "compile.rs::*", "giving-mf.cbl", "giving-mf.cbl#deadbeef",
                "apps/cobaltite-cli/tests/compile/giving-mf.cbl#deadbeef", "arithmetic_cases.txt",
                f"arithmetic_cases.txt::{sample_case}#deadbeef", f"{case_file}::{sample_case}#deadbeef",
                sample_case, "TSF-001", "compile.rs", "any other text"]
    rejected = ["", "generated::", "nosuch.rs", "compile.rs::no_such_test", "nosuch.cbl", "nosuch.txt",
                "compile.rs::nosuchprefix*", "compile.rs::no_such_test#deadbeef", "apps/nope.cbl#deadbeef",
                f"compile.rs::{sample_test}#NOTHEX", f"compile.rs::{sample_test}#deadbee",
                "arithmetic_cases.txt::NO-SUCH#deadbeef", "nosuch.txt::x#deadbeef"]
    check("TSF-054", "three_ways name forms in --check: all accepted forms pass, all rejected fault, 234 real rows pass",
          ([check_three_ways(n, FILES) for n in accepted], [bool(check_three_ways(n, FILES)) for n in rejected], all_real_ok),
          ([None] * len(accepted), [True] * len(rejected), True))
    need = mapping(["crates/cobaltite-grammars/kg/Cobol.kg"], MAIN_ROWS)
    check("TSF-055", "reasons name surface and changed path",
          all(w.startswith("surface ") and ": crates/cobaltite-grammars/kg/Cobol.kg" in w for w in
              [x for v in need.crates.values() for x in v] + [x for v in need.whole.values() for x in v] + [x for d in need.some.values() for v in d.values() for x in v]),
          True)
    check("TSF-056", "empty contract and empty evidence fault",
          (any("surface a.b: no contract" in f for f in faults_of(f"a.b\t{path_ok}\t\tparser\tdocs\t{ev_ok}")),
           any("surface a.b: no evidence" in f for f in faults_of(f"a.b\t{path_ok}\tc\tparser\tdocs\t"))), (True, True))
    all_fn = set(re.findall(r"\bfn\s+(\w+)\s*\(", TREE.read("apps/cobaltite-cli/tests/json.rs")))
    not_tests = sorted(all_fn - test_fns_of("apps/cobaltite-cli/tests/json.rs"))
    helper = not_tests[0] if not_tests else None
    check("TSF-057", "function without #[test] or with [case] faults; a real #[test] fn accepted",
          (check_selector("test:cli:json::ids_in_the_docs", FILES),
           check_selector("test:cli:json::ids_in_the_docs[case]", FILES) is not None,
           (check_selector(f"test:cli:json::{helper}", FILES) is not None) if helper else True),
          (None, True, True))
    nif = NoInterfaces(TREE)
    pages = sorted(design_pages())
    check("TSF-058", "missing interfaces.tsv: no fault, Interfaces touched skipped; top-level design/*.md only",
          (inventory_faults(nif), all("/" not in p for p in pages), "tests-for.md" in pages, not any(p.startswith("cases/") for p in pages)),
          ([], True, True, True))
    # TSF-059, 060, 063 --plan/join_check and selected step
    need59 = mapping(["apps/cobaltite-cli/tests/three_ways/messages.tsv"], MAIN_ROWS)
    rows59, run59, left59 = plan_text([], [], need59)
    ptxt59 = join_check_plan_text(rows59, run59, left59)
    parsed_rows, parsed_run, parsed_left = join_check_planned(ptxt59)
    check("TSF-059", "--plan and join_check: 4-field cargo rows, docs 3 cargo rows, # run: python (tables), # left; planned() parses all",
          (all(len(r) == 4 for r in rows59), ("cobaltite-rules", "docs_contents", "-", "") in rows59,
           any(c == TABLES for c in run59), any("three_ways: left to the full test" in l for l in left59),
           len(parsed_rows) == len(rows59), parsed_run == run59, parsed_left == left59, TABLES in parsed_run),
          (True, True, True, True, True, True, True, True))
    need60m = mapping(["apps/cobaltite-cli/tests/three_ways/messages.tsv"], MAIN_ROWS)
    plan60m = precheck_plan([], [], need60m)
    need60t = mapping(["apps/cobaltite-cli/tests/three_ways/messages.tsv"], T47_ROWS)
    plan60t = precheck_plan([], [], need60t)
    check("TSF-060", "tables on messages.three_ways: rules step runs it; mapped drops tables/docs/precheck_test; main four names no skip, t1447 * skip",
          (TABLES in need60m.others, not any(p[0] == "python" for p in plan60m),
           not any(p[0] == "skip" and "three_ways: whole run" in p[3] for p in plan60m),
           "file_cases.txt" in need60m.ways and not need60m.ways_star,
           any(p[0] == "cargo-env" and "COBALTITE_THREE_WAYS=" in p[1] for p in plan60m),
           need60t.ways_star and any(p[0] == "skip" and "three_ways: whole run" in p[3] for p in plan60t)),
          (True, True, True, True, True, True))
    check("TSF-063", "mapped loop keeps the selected/not_run step for case lines with ids",
          precheck_selected_step() == (True, True), True)
    # TSF-064 md table ids both ways
    small_rows, _ = parse_surfaces(head + f"grammar.cobol\t{path_ok}\tc\tparser\tdocs\t{ev_ok}\n", FILES, with_faults=False)
    md_bad = "## The surfaces\n\n| `grammar.cobol` | crates/... |\n| `nosuch.surface` | x |\n"
    f64 = md_table_faults(None, small_rows + [{"surface": "messages.uca", "line": 5}], FILES, md_bad)
    check("TSF-064", "md table ids: missing in md and extra in md both fault with file and line",
          (any("design/interfaces.tsv:5: surface messages.uca has no row in the tables of design/interfaces.md" in x for x in f64),
           any("design/interfaces.md:4: the table has surface nosuch.surface, which design/interfaces.tsv does not have" in x for x in f64)), (True, True))
    # TSF-065 inventory page: main committed page, t1447 Reading, and the exact remaining edit
    tables_line = line_number(INTERFACES_MD_MAIN, "| `tables` |")
    t47_tables_line = line_number(INTERFACES_MD_T1447, "| `tables` |")
    main_rules_line = next((l for l in INTERFACES_MD_MAIN.splitlines() if l.startswith("| Rules, UCA codes and messages |")), "")
    t47_rules_line = next((l for l in INTERFACES_MD_T1447.splitlines() if l.startswith("| Rules, UCA codes and messages |")), "")
    design_page_text = TREE.read("design/tests-for.md")
    old_step4 = "`--plan` (`tools/dev/tests-for.py` line 1029 (`def plan`)) keeps its four fields and order"
    end_step4 = "not the `others` commands."
    quote = blockquote_of_design("Replace in step 4", "## Steps") or ""
    i0, i1 = INTERFACES_MD_T1447.find(old_step4), INTERFACES_MD_T1447.find(end_step4)
    edited_md = INTERFACES_MD_T1447[:i0] + quote + INTERFACES_MD_T1447[i1 + len(end_step4):] if i0 >= 0 and i1 > i0 else ""
    check("TSF-065", "main page 63/8 tables row line 59; t1447 c0808c9c73 single definition, resolved forms, known gap removed; design edit applies cleanly",
          ("Total: 63 surfaces in 11 areas" in INTERFACES_MD_MAIN, "| 8 |" in main_rules_line, tables_line == 59, MAIN_FAULTS == [],
           "| 8 |" in t47_rules_line, "Total: 63 surfaces" in INTERFACES_MD_T1447, t47_tables_line == 59,
           "does not read `design/interfaces.tsv` yet" not in INTERFACES_MD_T1447,
           "this section defines that reading from the code as it stands, and `design/tests-for.md` refers to it" in INTERFACES_MD_T1447,
           "which begins with the prefix" in INTERFACES_MD_T1447 and "is a `#[test]` function" in INTERFACES_MD_T1447,
           "tests/<target>/main.rs" in INTERFACES_MD_T1447, "a `.cbl` file of that path equal to it or ending with `/` plus it" in INTERFACES_MD_T1447,
           bool(quote) and i0 >= 0 and "serves `join_check.py`" in edited_md and "`# run: <command>`" in edited_md
           and "through its `faults(tree)`" in edited_md and "not the `others` commands." not in edited_md,
           "single definition" in design_page_text and "serves `join_check.py`" in design_page_text
           and "60 surfaces" not in design_page_text and "59-surface" not in design_page_text and "keep `three_ways:*`" not in design_page_text),
          (True, True, True, True, True, True, True, True, True, True, True, True, True, True))
    # TSF-062 backward compatibility and real inventory on main
    def run(cmd):
        return subprocess.run(cmd, capture_output=True, text=True, cwd=ROOT)
    tft = run(["python3", "tools/dev/tests_for_test.py"])
    pct = run(["python3", "tools/dev/precheck_test.py"])
    chk = run(["python3", "tools/dev/tests-for.py", "--check"])
    docs_log = TREE.read(".claude/ledger/selfcheck/T1446-logs/docs-tests.log") if ".claude/ledger/selfcheck/T1446-logs/docs-tests.log" in FILES else ""
    passed_docs = sum(int(m) for m in re.findall(r"test result: ok\. (\d+) passed; 0 failed", docs_log))
    check("TSF-062", "backward compatibility on main: tests_for_test 8/8, precheck_test 44/44, --check green, docs 11/11, guide 12, 63-surface table+page 0 faults",
          (re.search(r"Ran 8 tests", tft.stderr) is not None and "OK" in tft.stderr,
           re.search(r"Ran 44 tests", pct.stderr) is not None and "OK" in pct.stderr,
           chk.returncode == 0 and "every source file has its tests" in chk.stdout,
           passed_docs == 11, len([f for f in FILES if re.match(r"apps/cobaltite-cli/tests/guide_\w+\.rs$", f)]) == 12,
           len(MAIN_ROWS) == 63 and MAIN_FAULTS == []),
          (True, True, True, True, True, True))
    # P5-edit: T1447-2 row edits on the real main table
    changed_rows = sorted({r["surface"] for r in MAIN_ROWS} ^ {r["surface"] for r in T47_ROWS} |
                          {r["surface"] for r in MAIN_ROWS if r != T47_BY[r["surface"]]})
    added = {sid: sorted(set(T47_BY[sid]["required"]) - set(BY[sid]["required"])) for sid in ("ir.model", "ir.lower.recursion")}
    removed = {sid: sorted(set(BY[sid]["required"]) - set(T47_BY[sid]["required"])) for sid in ("messages.three_ways",)}
    check("P5-edit", "T1447-2 edits: exactly 3 rows changed on 63 surfaces, 0 faults, exact selectors; main and t1447 lower mapping differ only by guide_source_units",
          (len(MAIN_ROWS) == 63 and len(T47_ROWS) == 63, T47_FAULTS == [], changed_rows,
           added, removed,
           "three_ways:*" in T47_BY["messages.three_ways"]["required"] and "tables" in T47_BY["messages.three_ways"]["required"]),
          (True, True, ["ir.lower.recursion", "ir.model", "messages.three_ways"],
           {"ir.model": ["test:cli:guide_source_units", "test:cli:source_cases", "test:cli:source_units"],
            "ir.lower.recursion": ["test:cli:guide_source_units"]},
           {"messages.three_ways": ["three_ways:compile.rs,arithmetic_cases.txt,table_cases.txt,file_cases.txt"]}, True))
    # matrix
    matrix_path = os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-matrix.tsv")
    if os.path.exists(matrix_path):
        prints = 0
        rows_m = [l.split("\t") for l in open(matrix_path, encoding="utf-8").read().splitlines() if l and not l.startswith("#")]
        for r in rows_m[1:]:
            last = r[-1]
            if last.startswith("none:"):
                ok = True
            else:
                ids = [x for x in re.split(r"[ ,;]+", last) if x.startswith("TSF-")]
                ok = bool(ids) and all(i in PASS or i in FAIL for i in ids) and all(i not in FAIL for i in ids)
            print(("MODEL PASS  " if ok else "MODEL FAIL  ") + "matrix " + " / ".join(r[:-1]) + " -> " + last[:110])
            prints += 1
        print(f"MATRIX rows checked: {prints}")
    print(f"RESULT {'PASS' if not FAIL else 'FAIL'}  ({len(PASS)} MODEL PASS, {len(FAIL)} failing)")
    return 0 if not FAIL else 1


def languages_expect(changed):
    """The rule of precheck.py languages(): a page changed in one language alone is allowed."""
    out = []
    pages = {re.sub(r"^docs/(zh|ja)/", "docs/", p) for p in changed if p.startswith("docs/") and p.endswith(".md")}
    for page in sorted(pages):
        if page.startswith("docs/evidence/"):
            continue
        all_three = [page, page.replace("docs/", "docs/zh/", 1), page.replace("docs/", "docs/ja/", 1)]
        have = [p for p in all_three if p in changed]
        if page in have or len(have) == 2:
            out += [p for p in all_three if p not in changed]
    return out


def precheck_flow(text_faults):
    """The steps precheck.sh runs: with a text fault, only commit, text and notes."""
    return ["commit", "text", "notes"] if text_faults else ["commit", "text", "check", "clippy", "rules", "results", "tests", "notes"]


def precheck_selected_step():
    """TSF-063: a case line with ids writes $out/selected and the selected/not_run step runs after the loop."""
    case_with_ids = precheck_plan([], [("A-1", "cobaltite-cli", "a_cases", "a_cases")], Needed())
    writes = any(p[0] == "case" and p[3] != "-" for p in case_with_ids)
    sh = TREE.read("tools/dev/precheck.sh")
    keeps = "precheck.py\" selected" in sh and "out/selected" in sh
    return writes, keeps


if __name__ == "__main__":
    sys.exit(main())
