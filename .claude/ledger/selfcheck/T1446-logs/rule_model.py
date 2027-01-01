#!/usr/bin/env python3
"""T1446-1 rule model (round 4): the rules of design/tests-for.md and "Reading by tests-for.py" of
design/interfaces.md, run against every TSF row, at branch t1447 tip 231fd2fffd.

Imported from the tip's real files (git show 231fd2fffd:tools/dev/...) and called directly:
  tests-for.py : Tree, Surfaces (md_faults, touched_faults), faults, three_ways_fault, selector_fault,
                 test_functions, blocks, Sources, Needed (look, surfaces, surface_selector, list_of_three_ways,
                 commands, plan, told), path_matches
  precheck.py  : table_checks, program_fault, not_lowered_fault, table_rows, languages
  join_check.py: planned
Not in the tip, modelled from design/tests-for.md (the code slice T1446-2 writes):
  precheck.py mapped (the six-field plan lines: cargo/cargo-env/case/python/skip), precheck.sh gating of
  text and the mapped tests loop.
The design text, cases, skill and ledger logs are read from the main checkout's working tree; the tables,
interfaces.tsv/interfaces.md, tools/dev/*.py, precheck.sh and the tree of checks are the files at 231fd2fffd.
"""
import importlib.util
import os
import re
import shlex
import subprocess
import sys
import tempfile
from collections import OrderedDict
from types import SimpleNamespace

ROOT = "/home/demo/Workspaces/koopa-rs"
os.chdir(ROOT)
sys.dont_write_bytecode = True
TIP = "231fd2fffd"                                # branch t1447 tip, T1447-2 passed here
WORKTREE = "/home/demo/Workspaces/koopa-rs-t1447"  # the branch's worktree at TIP


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True).stdout.decode("utf-8", "replace")


def show(commit, path):
    return subprocess.run(["git", "show", f"{commit}:{path}"], capture_output=True, text=True, check=True).stdout


# the tip's real tool modules, extracted to a private folder and imported
_TIPDIR = tempfile.mkdtemp(prefix="t1446d4-tip-")
for _name in ("tests-for.py", "ways.py", "precheck.py", "join_check.py"):
    with open(os.path.join(_TIPDIR, _name), "w", encoding="utf-8") as _f:
        _f.write(show(TIP, "tools/dev/" + _name))
sys.path.insert(0, _TIPDIR)
import precheck as PC  # noqa: E402  (tip's precheck.py; its `ways` loads tip's tests-for.py)
TF = PC.ways.tests_for
_spec = importlib.util.spec_from_file_location("join_check_tip", os.path.join(_TIPDIR, "join_check.py"))
JC = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(JC)

TREE = TF.Tree(TIP)              # the tree at the branch tip 231fd2fffd
FILES = set(TREE.files)
WT = TF.Tree()                   # the main checkout's working tree (design page, cases, skill, logs)
CARGO = TF.CARGO
DOCUMENTS = f"{CARGO} {TF.DOCUMENTS}"
GOLDEN = TF.GOLDEN
TABLES = TF.TABLES
RULES_PY = {"python3 tools/dev/precheck_test.py", "python3 tools/dev/ways_test.py", "python3 tools/dev/tests_for_test.py",
            "python3 tools/dev/join_check_test.py", "python3 tools/dev/branch_check_test.py", TABLES}
RULES_WHOLE = {("cobaltite-rules", t) for t in ("dialect_questions", "docs_contents", "manual_pages", "unspecified",
                                                "old_names", "design_cases", "every_form")}
GUIDE_TESTS = ["guide_assign", "guide_chains", "guide_copybooks", "guide_directives", "guide_exhibit", "guide_program_names",
               "guide_replace", "guide_shells", "guide_source_units", "guide_sqlerrd", "guide_strict", "guide_versions"]
HEADER = TF.INTERFACE_HEADER
PASS, FAIL = [], []


def check(cid, name, got, want, ok=None):
    good = (got == want) if ok is None else ok
    (PASS if good else FAIL).append(cid)
    print(("MODEL PASS  " if good else "MODEL FAIL  ") + f"{cid} {name}" + ("" if good else f"  got={got!r} want={want!r}"))


# ---------- tree wrappers: the tip tree with edited/dropped/added files ----------

class Mixed:
    """The tip tree with some files' text replaced, dropped or added (quacks like TF.Tree)."""

    def __init__(self, base, texts=None, drop=(), extra=()):
        self.base = base
        self.texts = dict(texts or {})
        self.files = (set(base.files) | set(extra)) - set(drop)
        self.roots = list(base.roots)

    def read(self, path):
        if path in self.texts:
            return self.texts[path]
        if path not in self.files:
            return ""
        return self.base.read(path)

    def rust_of(self, path):
        if path in self.texts:
            return TF.Rust(path, self.texts[path])
        return self.base.rust_of(path)

    def __getattr__(self, name):
        return getattr(self.base, name)


class Fake(TF.Tree):
    """A small tree of test files (as tip's tests_for_test.py uses)."""

    def __init__(self, files):
        self.commit, self.rust, self.known, self.files = None, {}, dict(files), set(files)
        self.roots = [f for f in files if re.fullmatch(r"(crates|apps)/[^/]+/tests/\w+\.rs", f)]


def design_mixed(extra=None, drop=()):
    """The tip tree with the working tree's design/*.md (not design/interfaces.md) and any extra texts."""
    texts = {f: WT.read(f) for f in TREE.files
             if re.fullmatch(r"design/[^/]+\.md", f) and f != "design/interfaces.md" and f in WT.files}
    texts.update(extra or {})
    return Mixed(TREE, texts, drop=drop)


MUT = design_mixed()


# ---------- the tip's surface reader on the real table ----------

SURF = TF.Surfaces(TREE)
TIP_ROWS, TIP_ALL, TIP_FAULTS = SURF.rows, SURF.all, SURF.faults
BY = {r["surface"]: r for r in TIP_ROWS}


def needed(paths, old=None, tree=None):
    """A real tip Needed.look() over the changed paths on the tip tree; `old(path)` is the file before the change."""
    n = TF.Needed("HEAD", "HEAD")
    n.tree = tree or TREE
    n.files = list(paths)
    n.old = old if old is not None else (lambda p: "")
    n.sources = TF.Sources(TF.newest_table(n.tree, None) or n.tree.read(TF.TABLE))
    n.look()
    return n


def empty_needed():
    n = TF.Needed("HEAD", "HEAD")
    n.files = []
    return n


def reasons(n):
    out = []
    for attr in ("crates", "whole", "others", "databases"):
        for v in getattr(n, attr).values():
            out += list(v)
    for d in n.some.values():
        for v in d.values():
            out += list(v)
    out += list(n.ways.values())
    return out


# ---------- the new precheck.py mapped plan (modelled from design/tests-for.md) ----------

def precheck_plan(crates_plan, cases_plan, need):
    """Lines (kind, env, crate, a, b, c) as precheck.py mapped prints them (design/tests-for.md, The mapped plan)."""
    out = []
    whole = OrderedDict((k, v) for k, v in need.whole.items() if k[0] not in need.crates)
    for crate, opts in crates_plan:
        if crate in need.crates:
            continue  # mapped whole crate supersedes its narrower options
        out.append(("cargo", "-", crate, " ".join(opts) or "-", "-", "-"))
    for crate in need.crates:
        out.append(("cargo", "-", crate, "-", "-", "-"))
    for crate, target in whole:
        if (crate, target) in RULES_WHOLE or (crate, target) == ("cobaltite-cli", "three_ways"):
            continue  # rules step runs the first; the whole three_ways run is a skip line
        if any(c == crate and ("--test " + target) in " ".join(o) for c, o in crates_plan):
            continue
        out.append(("cargo", "-", crate, f"--test {target}", "-", "-"))
    for ids, c, t, names in cases_plan:
        if (c, t) in RULES_WHOLE or c in need.crates or (c, t) in whole:
            continue
        out.append(("case", "-", c, ids, t, names))
    for (crate, target), fns in need.some.items():
        if crate in need.crates or (crate, target) in whole or (crate, target) in RULES_WHOLE:
            continue
        already = {n for ids, c, t, names in cases_plan if c == crate and t == target for n in names.split()}
        left = [f for f in fns if f not in already]
        if left:
            out.append(("cargo", "-", crate, f"--test {target} -- {' '.join(left)}", "-", "-"))
    for cmd in need.others:
        if cmd == DOCUMENTS or cmd == TABLES or cmd in RULES_PY or cmd == "cargo check --locked --workspace --tests":
            continue  # rules step runs docs, the tool tests and tables; the check step runs the workspace check
        if cmd == GOLDEN or "golden" in cmd:
            out.append(("skip", "-", "-", "golden:full left to the full test of the batch", "-", "-"))
            continue
        if cmd.startswith(("python3 ", "bash ")):
            out.append(("python", "-", "-", cmd, "-", "-"))
            continue
        env = cmd.split(" ", 1)[0] if "=" in cmd.split(" ", 1)[0] else "-"
        rest = cmd.split(" ", 1)[1] if env != "-" else cmd
        out.append(("cargo-env", env, "-", rest, "-", "-"))
    if need.ways:
        out.append(("cargo-env", "COBALTITE_THREE_WAYS=" + ",".join(need.ways), "cobaltite-cli", "--test three_ways -- three_ways", "-", "-"))
    if ("cobaltite-cli", "three_ways") in need.whole and "cobaltite-cli" not in need.crates:
        out.append(("skip", "-", "-", "three_ways: whole run left to the full test of the batch", "-", "-"))
    for test in need.databases:
        out.append(("skip", "-", "-", f"oracle {test}: needs a database", "-", "-"))
    return out


def precheck_flow(text_faults):
    """The steps precheck.sh runs after T1446-2: with a text fault, only commit, text and notes."""
    return ["commit", "text", "notes"] if text_faults else ["commit", "text", "check", "clippy", "rules", "results", "tests", "notes"]


def precheck_step_order():
    sh = TREE.read("tools/dev/precheck.sh")
    markers = [("commit", "step commit"), ("text", "step text"), ("check", "step check"), ("clippy", "step clippy"),
               ("rules", "step rules"), ("results", "step results"), ("tests", "step tests")]
    found = {name: sh.find(marker) for name, marker in markers}
    if any(v < 0 for v in found.values()):
        return []
    return [k for k, _ in sorted(found.items(), key=lambda kv: kv[1])]


def precheck_selected_step():
    """TSF-063: a case line with ids writes $out/selected and the selected/not_run step runs after the loop."""
    case_with_ids = precheck_plan([], [("A-1", "cobaltite-cli", "a_cases", "a_cases")], empty_needed())
    writes = any(p[0] == "case" and p[3] != "-" for p in case_with_ids)
    sh = TREE.read("tools/dev/precheck.sh")
    keeps = "precheck.py\" selected" in sh and "out/selected" in sh
    return writes, keeps


# ---------- synthetic surface tests (as tip's tests_for_test.py makes them) ----------

SHEADER = "surface\tpaths\tcontract\tconsumers\trequired\tevidence\n"
SURFACE_FILES = {
    "crates/cobaltite-x/Cargo.toml": "",
    "crates/cobaltite-x/src/lib.rs": "pub fn a() {}\n",
    "crates/cobaltite-x/tests/y.rs": "#[test]\nfn one() {}\n#[test]\nfn two() {}\nfn helper() {}\n",
    "crates/cobaltite-x/tests/y/extra.rs": "#[test]\nfn three() {}\n",
    "crates/cobaltite-x/tests/m/main.rs": "#[test]\nfn main_test() {}\n",
    "crates/cobaltite-x/tests/a_cases.txt": "=== x-001 one\nX\n",
    "crates/cobaltite-x/tests/p.cbl": "       IDENTIFICATION DIVISION.\n",
    "crates/cobaltite-rules/tests/docs_contents.rs": "#[test]\nfn a() {}\n",
    "crates/cobaltite-rules/tests/manual_pages.rs": "#[test]\nfn b() {}\n",
    "crates/cobaltite-rules/tests/design_cases.rs": "#[test]\nfn c() {}\n",
    "apps/cobaltite-cli/Cargo.toml": "",
    "apps/cobaltite-cli/tests/golden.rs": "#[test]\nfn golden() {}\n",
    "apps/cobaltite-cli/tests/oracle.rs": "#[test]\nfn statements_of_pro_cobol() {}\n",
    "tools/dev/s_test.py": "",
    "docs/using/a.md": "",
    "docs/guide.md": "",
    "design/cases/a.tsv": "id\ttest\nA-1\tx\n",
}


def srow(surface="x.y", paths="docs/using/a.md", contract="one rule", consumers="parser; ir",
         required="test:x:y", evidence="docs/using/a.md"):
    return "\t".join((surface, paths, contract, consumers, required, evidence)) + "\n"


def surface_faults(table, extra=None, drop=()):
    files = {k: v for k, v in SURFACE_FILES.items() if k not in drop}
    if table is not None:
        files["design/interfaces.tsv"] = table
    files.update(extra or {})
    return TF.Surfaces(Fake(files)).faults


def needed_fake(paths, table, extra=None):
    files = dict(SURFACE_FILES)
    files["design/interfaces.tsv"] = SHEADER + table
    files.update(extra or {})
    n = TF.Needed("HEAD", "HEAD")
    n.tree, n.files = Fake(files), list(paths)
    n.surfaces()
    return n


def md_faults_of(md_text):
    """Faults of the real table's md comparison with design/interfaces.md replaced by md_text."""
    tree = Mixed(TREE, {"design/interfaces.md": md_text})
    return TF.Surfaces(tree).faults


# ---------- main checks ----------

MAIN_SNAPSHOT = "231fd2fffd"  # the only commit read: branch t1447 tip (T1447-2 passed)


def main():
    print(f"TIP {TIP}: tests-for.py/precheck.py/join_check.py/precheck.sh/design/interfaces.tsv/md read with git show {TIP}:...; "
          f"real Surfaces(Tree({TIP})): {len(TIP_ALL)} surfaces, {len(TIP_ROWS)} valid, {len(TIP_FAULTS)} faults")
    design = WT.read("design/tests-for.md")

    # --- TSF-001..006 the reading on the real tip table ---
    blines = TREE.read("design/interfaces.tsv").rstrip("\n").split("\n")
    with_blank = "\n".join([blines[0], "# comment", ""] + blines[1:]) + "\n"
    S2 = TF.Surfaces(Mixed(TREE, {"design/interfaces.tsv": with_blank}))
    check("TSF-001", "header read, # and blank lines skipped, 63 real surfaces at the tip, no fault",
          (len(SURF.all), len(SURF.rows), len(S2.all), S2.faults), (63, 63, 63, []))
    check("TSF-002", "exact path dialects.rs matches only grammar.cobol on the tip table",
          [r["surface"] for r in TIP_ROWS if any(TF.path_matches(p, "crates/cobaltite-grammars/src/dialects.rs") for p in r["paths"])],
          ["grammar.cobol"])
    check("TSF-003", "directory prefix matches inside, not same-named sibling",
          (TF.path_matches("crates/cobaltite-grammars/src", "crates/cobaltite-grammars/src/base.rs"),
           TF.path_matches("crates/cobaltite-grammars/src", "crates/cobaltite-grammars/srcX/a.rs")), (True, False))
    check("TSF-004", "one * is one segment (real cases.tables glob)",
          (TF.path_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/arithmetic_cases.txt"),
           TF.path_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/sub/x_cases.txt")), (True, False))
    check("TSF-005", "** is across segments and **/ zero or more folders",
          (TF.path_matches("crates/**/x.rs", "crates/a/b/x.rs"), TF.path_matches("crates/**/x.rs", "crates/x.rs"),
           TF.path_matches("crates/**/x.rs", "crates/a/b/y.rs")), (True, True, False))
    need = needed(["crates/cobaltite-ir/src/undefined.rs", "crates/cobaltite-ir/src/lower.rs"])
    rs = reasons(need)
    check("TSF-006", "two changes collect the union; reasons name surface and path",
          ({"ir.model", "ir.undefined", "java.areas", "ir.lower.recursion"} <= {s for s, _, _ in need.surface_lines},
           "surface ir.model: crates/cobaltite-ir/src/undefined.rs" in rs,
           "surface ir.lower.recursion: crates/cobaltite-ir/src/lower.rs" in rs), (True, True, True))

    # --- TSF-007..016 selectors through the real Needed.surface_selector ---
    n = empty_needed(); n.surface_selector("test:grammars", "x")
    check("TSF-007", "test:<crate> is the whole crate", list(n.crates), ["cobaltite-grammars"])
    n = empty_needed(); n.surface_selector("test:parser:diagrams", "x")
    check("TSF-008", "test:<crate>:<target> is the whole test binary", list(n.whole), [("cobaltite-parser", "diagrams")])
    n = empty_needed(); n.surface_selector("test:cli:json::ids_in_the_docs", "x")
    check("TSF-009", "test:<crate>:<target>::<fn> is the named #[test] function", {k: {f: v for f, v in d.items()} for k, d in n.some.items()},
          {("cobaltite-cli", "json"): {"ids_in_the_docs": ["x"]}})
    n = empty_needed(); n.surface_selector("three_ways:compile.rs,with_data.rs", "x"); n.surface_selector("three_ways:file_cases.txt", "x")
    check("TSF-010", "three_ways names merge into one command", (list(n.ways), len(n.others)),
          (["compile.rs", "with_data.rs", "file_cases.txt"], 0))
    star_sel = [s for s in BY["messages.three_ways"]["required"] if s.startswith("three_ways:")]
    n = empty_needed(); n.surface_selector("three_ways:*", "x")
    check("TSF-011", "three_ways:* is the whole three_ways target, no COBALTITE_THREE_WAYS name (tip messages.three_ways)",
          (star_sel, list(n.whole), list(n.ways)), (["three_ways:*"], [("cobaltite-cli", "three_ways")], []))
    n = empty_needed(); n.surface_selector("docs", "x")
    check("TSF-012", "docs adds the DOCUMENTS command", list(n.others), [DOCUMENTS])
    n = empty_needed(); n.surface_selector("golden:full", "x")
    check("TSF-013", "golden:full adds the golden command", list(n.others), [GOLDEN])
    n = empty_needed(); n.surface_selector("script:tools/dev/precheck_test.py", "x")
    check("TSF-014", "script adds python3", list(n.others), ["python3 tools/dev/precheck_test.py"])
    n = empty_needed(); n.surface_selector("oracle:statements_of_pro_cobol", "x")
    check("TSF-015", "oracle adds a database test", list(n.databases), ["statements_of_pro_cobol"])
    n = empty_needed(); n.surface_selector("tables", "x")
    check("TSF-016", "tables adds the consistency check", (list(n.others), "tables" in BY["messages.cli"]["required"]), ([TABLES], True))

    # --- TSF-017..024, 056..058, 064 faults through the real Surfaces/selector_fault ---
    absent = TF.Surfaces(Mixed(TREE, drop=("design/interfaces.tsv", "design/interfaces.md")))
    check("TSF-017", "no interfaces.tsv: no surfaces and no fault", (absent.all, absent.faults), ([], []))
    need18 = needed(["vendor/oracle/src/aq.rs"])
    check("TSF-018", "vendor/oracle/src/aq.rs matches no surface at the tip; tests-for.tsv row only",
          (need18.surface_lines, list(need18.ways), list(need18.crates), list(need18.databases)),
          ([], [], ["cobaltite-description"], ["statements_of_pro_cobol"]))
    NEXT = len(blines) + 1
    def appended(row):
        text = TREE.read("design/interfaces.tsv").rstrip("\n") + "\n" + row + "\n"
        faults = TF.Surfaces(Mixed(TREE, {"design/interfaces.tsv": text})).faults
        pref = f"design/interfaces.tsv:{NEXT}: "
        return [f[len(pref):] for f in faults
                if f.startswith(pref) and not f.endswith("has no row in the tables of design/interfaces.md")]
    path_ok, ev_ok = "crates/cobaltite-ir/src/undefined.rs", "docs/using/"
    a = appended(f"Bad.surface\t{path_ok}\tc\tparser\tdocs\t{ev_ok}")
    dup_text = TREE.read("design/interfaces.tsv").rstrip("\n") + f"\na.b\t{path_ok}\tc\tparser\tdocs\t{ev_ok}\na.b\t{path_ok}\tc\tparser\tdocs\t{ev_ok}\n"
    dup = TF.Surfaces(Mixed(TREE, {"design/interfaces.tsv": dup_text})).faults
    check("TSF-019", "bad surface id and duplicate",
          ("surface Bad.surface is not lowercase dotted" in a,
           any(f.startswith(f"design/interfaces.tsv:{NEXT + 1}: ") and "surface a.b is there twice" in f for f in dup)), (True, True))
    check("TSF-020", "bad consumer named",
          any("consumer frobnicator is not one of the consumers of design/interfaces.md" in f
              for f in appended(f"a.b\t{path_ok}\tc\tfrobnicator\tdocs\t{ev_ok}")), True)
    check("TSF-021", "dead path named",
          any("path crates/nope/ matches no file of the tree" in f for f in appended(f"a.b\tcrates/nope/\tc\tparser\tdocs\t{ev_ok}")), True)
    check("TSF-022", "missing evidence named",
          (any("evidence docs/nope.md is not a file or a non-empty directory in the tree" in f for f in appended(f"a.b\t{path_ok}\tc\tparser\tdocs\tdocs/nope.md")),
           any("evidence crates/nope is not a file or a non-empty directory in the tree" in f for f in appended(f"a.b\t{path_ok}\tc\tparser\tdocs\tcrates/nope"))), (True, True))
    bad = appended(f"a.b\t{path_ok}\tc\tparser\tnosuch:cli; test:nosuch:cli; test:cli:nosuch; test:cli:json::no_such_test; script:tools/dev/nope.py; oracle:no_such; three_ways:nosuch.rs\tdocs/using/")
    check("TSF-023", "bad selectors each named",
          [any(w in f for f in bad) for w in ("is not a selector", "names no crate", "names no test target", "names no test",
                                              "names no script", "names no oracle test", "names no three_ways name")], [True] * 7)
    page = "design/page.md"
    tf = surface_faults(SHEADER + srow(), extra={page: "# Page\n\n## Interfaces touched\n\n- `x.y`\n- `no.such`\n\n## Next\n\n- `also.gone`\n"})
    check("TSF-024", "Interfaces touched names an id not in the table",
          tf, ["design/page.md:6: Interfaces touched names surface no.such, which the table does not have"])
    check("TSF-056", "empty contract and empty evidence fault",
          (any("surface a.b: no contract" in f for f in appended(f"a.b\t{path_ok}\t\tparser\tdocs\t{ev_ok}")),
           any("surface a.b: no evidence" in f for f in appended(f"a.b\t{path_ok}\tc\tparser\tdocs\t"))), (True, True))
    all_fn = set(re.findall(r"\bfn\s+(\w+)\s*\(", TREE.read("apps/cobaltite-cli/tests/json.rs")))
    not_tests = sorted(all_fn - TF.test_functions(TREE, "apps/cobaltite-cli/tests/json.rs"))
    helper = not_tests[0] if not_tests else None
    check("TSF-057", "function without #[test] or with [case] faults; a real #[test] fn accepted",
          (TF.selector_fault("test:cli:json::ids_in_the_docs", TREE),
           TF.selector_fault("test:cli:json::ids_in_the_docs[case]", TREE) == "names no test ids_in_the_docs[case] in apps/cobaltite-cli/tests/json.rs",
           (TF.selector_fault(f"test:cli:json::{helper}", TREE) == f"names no test {helper} in apps/cobaltite-cli/tests/json.rs") if helper else True),
          (None, True, True))
    no_table_faults = TF.faults(Mixed(MUT, drop=("design/interfaces.tsv",)), TIP)
    nested_n = "design/sub/page.md"
    nested_faults = TF.faults(Mixed(MUT, {nested_n: "## Interfaces touched\n- `no.such`\n"}, extra=(nested_n,)), TIP)
    top_page = "design/page.md"
    top_faults = TF.faults(Mixed(MUT, {top_page: "## Interfaces touched\n- `no.such`\n"}, extra=(top_page,)), TIP)
    design_pages = sorted(f for f in FILES if re.fullmatch(r"design/[^/]+\.md", f))
    check("TSF-058", "missing interfaces.tsv: no fault, Interfaces touched skipped; top-level design/*.md only",
          (no_table_faults, nested_faults, top_faults,
           all("/" not in p[len("design/"):] for p in design_pages), "design/tests-for.md" in design_pages,
           not any(p.startswith("design/cases/") for p in design_pages)),
          ([], [], ["design/page.md:2: Interfaces touched names surface no.such, which the table does not have"], True, True, True))
    md_lines = [l for l in TREE.read("design/interfaces.md").splitlines() if not l.startswith("| `grammar.cobol` |")]
    out_md = []
    for l in md_lines:
        out_md.append(l)
        if l.strip() == "## The surfaces":
            out_md.append("")
            out_md.append("| `nosuch.surface` | x |")
    f64 = md_faults_of("\n".join(out_md) + "\n")
    g_line = next((n for n, l in enumerate(TREE.read("design/interfaces.tsv").splitlines(), 1) if l.startswith("grammar.cobol\t")), -1)
    check("TSF-064", "md table ids: missing in md and extra in md both fault with file and line",
          (any(f.startswith(f"design/interfaces.tsv:{g_line}: surface grammar.cobol has no row in the tables of design/interfaces.md") for f in f64),
           any(re.fullmatch(r"design/interfaces.md:\d+: the table has surface nosuch\.surface, which design/interfaces.tsv does not have", f) for f in f64)),
          (True, True))

    # --- TSF-025 told/--plan/join_check from the real tip Needed and join_check.planned ---
    msg_path = "apps/cobaltite-cli/tests/three_ways/messages.tsv"
    need25 = needed([msg_path])
    tl = need25.told().splitlines()
    rows25, left25 = need25.plan()
    plan25 = "\n".join(["\t".join(r) for r in rows25] + [f"# {l}" for l in left25])
    pr25, pl25 = JC.planned(plan25)
    want_pr25 = [(c, t, tuple(f.split()), "" if ids == "-" else ids) for c, t, ids, f in rows25]
    check("TSF-025", "surface lines before commands; told shows others; --plan 4-field rows and # left lines only; planned() reads both",
          (any(l.startswith("surface java.translator (") for l in tl), any(l.startswith("cargo test") for l in tl),
           any(l.startswith("python3 tools/dev/precheck.py tables") for l in tl),
           all(len(r) == 4 for r in rows25), not any("precheck.py" in "\t".join(r) for r in rows25),
           "three_ways: left to the full test" in left25, pr25 == want_pr25, pl25 == left25),
          (True, True, True, True, True, True, True, True))

    # --- TSF-026..036 families through the real Needed.look() on the tip tree and table ---
    need = needed(["crates/cobaltite-grammars/kg/Cobol.kg"])
    check("TSF-026", "Cobol.kg: surfaces grammar.cobol + semantics.source_units; crates grammars, parser, kg, semantics, interp; whole 5; ways 9; docs; golden",
          ([s for s, _, _ in need.surface_lines] == ["grammar.cobol", "semantics.source_units"],
           set(need.crates) >= {"cobaltite-grammars", "cobaltite-parser", "cobaltite-kg", "cobaltite-semantics", "cobaltite-interp"},
           all(("cobaltite-cli", t) in need.whole for t in ("source_units", "source_cases", "guide_source_units", "graph_warnings")),
           ("cobaltite-rules", "every_form") in need.whole, DOCUMENTS in need.others, GOLDEN in need.others, len(need.ways) == 9),
          (True, True, True, True, True, True, True))
    check("TSF-027", "cases.tables glob matches arithmetic_cases.txt, not a subfolder file, and the entry exists",
          (TF.path_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/arithmetic_cases.txt"),
           TF.path_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/sub/x_cases.txt"),
           "apps/cobaltite-cli/tests/*_cases.txt" in BY["cases.tables"]["paths"]), (True, False, True))
    need = needed(["crates/cobaltite-parser/src/parser.rs"])
    check("TSF-028", "parser.rs: surfaces parser.core only; crates core, parser, backend, semantics; whole cli semantics, check_for; some parser --lib parser::; ways compile.rs; golden",
          ([s for s, _, _ in need.surface_lines], set(need.crates) >= {"cobaltite-parser", "cobaltite-core", "cobaltite-backend", "cobaltite-semantics"},
           ("cobaltite-cli", "semantics") in need.whole, ("cobaltite-cli", "check_for") in need.whole,
           "parser::" in need.some.get(("cobaltite-parser", "--lib"), {}),
           list(need.ways) == ["compile.rs"], GOLDEN in need.others),
          (["parser.core"], True, True, True, True, True, True))
    need = needed(["crates/cobaltite-ir/src/undefined.rs"])
    want_whole29 = {"cli/compile", "cli/coverage", "cli/file_cases", "cli/flow_trace", "cli/graph_cases", "cli/guide_source_units",
                    "cli/jacoco", "cli/reads", "cli/source_cases", "cli/source_units", "cli/with_data", "interp/mf_hostfd",
                    "interp/mf_organization", "interp/micro_focus_bits", "interp/programs", "interp/sql", "java/files_and_calls",
                    "java/mf_hostfd", "java/programs", "java/starting_values"}
    got_whole29 = {f"{c[len('cobaltite-'):]}/{t}" for c, t in need.whole}
    want_ways29 = ["compile.rs", "programs.rs", "graph_cases.rs", "with_data.rs", "file_cases.txt", "arithmetic_cases.txt",
                   "data_cases.txt", "table_cases.txt", "call_cases.txt", "pointers.rs", "files_and_calls.rs", "starting_values.rs"]
    check("TSF-029", "undefined.rs: surfaces ir.model, ir.undefined, java.areas; cobaltite-java crate; whole 20; ways 12; golden",
          ([s for s, _, _ in need.surface_lines], list(need.crates), got_whole29, list(need.ways), GOLDEN in need.others),
          (["ir.model", "ir.undefined", "java.areas"], ["cobaltite-java"], want_whole29, want_ways29, True))
    need = needed(["crates/cobaltite-java/src/areas.rs"])
    want_ways30 = ["compile.rs", "programs.rs", "files_and_calls.rs", "starting_values.rs", "with_data.rs", "micro_focus.rs",
                   "library_routines_java.rs", "arithmetic_cases.txt", "strings_cases.txt", "control_cases.txt", "table_cases.txt", "pointers.rs"]
    check("TSF-030", "areas.rs: ir.place.size, java.translator, java.areas; ways 12 without *; whole 9; some java --lib areas::; docs",
          ([s for s, _, _ in need.surface_lines], list(need.ways), ("cobaltite-cli", "three_ways") not in need.whole,
           ("cobaltite-java", "files_and_calls") in need.whole, ("cobaltite-java", "pointers") in need.whole,
           "areas::" in need.some.get(("cobaltite-java", "--lib"), {}), DOCUMENTS in need.others),
          (["ir.place.size", "java.translator", "java.areas"], want_ways30, True, True, True, True, True))
    need = needed(["crates/cobaltite-ir/src/lower.rs"])
    check("TSF-031", "lower.rs at the tip: ir.model + ir.lower.recursion; guide_source_units in whole; whole 15; ways 4; golden",
          ([s for s, _, _ in need.surface_lines], ("cobaltite-semantics", "forbidden") in need.whole,
           all(("cobaltite-cli", t) in need.whole for t in ("reads", "source_units", "source_cases", "guide_source_units", "table_cases", "compile", "graph_cases")),
           all(("cobaltite-interp", t) in need.whole for t in ("micro_focus", "gnucobol", "pcw", "objects", "programs")),
           all(("cobaltite-java", t) in need.whole for t in ("micro_focus", "gnucobol", "keyed_and_sorted", "objects", "recursion", "programs")),
           list(need.ways) == ["compile.rs", "programs.rs", "graph_cases.rs", "objects.rs"], GOLDEN in need.others),
          (["ir.model", "ir.lower.recursion"], True, True, True, True, True, True))
    need = needed(["crates/cobaltite-rules/unspecified/calls.toml"])
    want_ways32 = {"compile.rs", "arithmetic_cases.txt", "table_cases.txt", "file_cases.txt", "unspecified.rs", "policy_of_file.rs", "input.rs"}
    check("TSF-032", "calls.toml: java.unspecified + messages.uca; cobaltite-rules crate; tests; tables; docs; precheck_test; ways 7",
          ([s for s, _, _ in need.surface_lines], list(need.crates), ("cobaltite-rules", "unspecified") in need.whole,
           ("cobaltite-java", "unspecified") in need.whole, ("cobaltite-cli", "unspecified") in need.whole,
           ("cobaltite-cli", "policy_of_file") in need.whole, TABLES in need.others, DOCUMENTS in need.others,
           "python3 tools/dev/precheck_test.py" in need.others, set(need.ways) == want_ways32),
          (["java.unspecified", "messages.uca"], ["cobaltite-rules"], True, True, True, True, True, True, True, True))
    need = needed(["apps/cobaltite-cli/src/unspecified.rs"])
    want_ways33 = {"unspecified.rs", "policy_of_file.rs", "input.rs", "compile.rs", "with_data.rs"}
    check("TSF-033", "cli/unspecified.rs: messages.uca, messages.cli, cli.commands; tables; docs; precheck_test; some --lib unspecified::; ways 5",
          ([s for s, _, _ in need.surface_lines], TABLES in need.others,
           all(("cobaltite-cli", t) in need.whole for t in ("input", "settings", "unspecified", "policy_of_file", "help", "scan", "terminal")),
           "unspecified::" in need.some.get(("cobaltite-cli", "--lib"), {}), set(need.ways) == want_ways33),
          (["messages.uca", "messages.cli", "cli.commands"], True, True, True, True))
    need_en = needed(["docs/using/other-results.md"])
    need_zh = needed(["docs/zh/using/other-results.md"])
    need_gui = needed(["docs/using/gui-features.md"])
    en_some = {f for d in need_en.some.values() for f in d}
    check("TSF-034", "docs en: 33 reading tests (some) + docs.three_languages 12 guide tests + docs + precheck_test",
          (len(en_some) == 33, [s for s, _, _ in need_en.surface_lines] == ["docs.three_languages"],
           all(("cobaltite-cli", g) in need_en.whole for g in GUIDE_TESTS), DOCUMENTS in need_en.others,
           "python3 tools/dev/precheck_test.py" in need_en.others), (True, True, True, True, True))
    zh_some = {f for d in need_zh.some.values() for f in d}
    check("TSF-035", "docs zh alone: same 33 reading tests, same union, real precheck.languages allows one translation",
          (zh_some == en_some, list(need_zh.whole) == list(need_en.whole), [s for s, _, _ in need_zh.surface_lines] == ["docs.three_languages"],
           PC.languages(SimpleNamespace(files=["docs/zh/using/other-results.md"])) == [],
           len(PC.languages(SimpleNamespace(files=["docs/using/other-results.md"]))) == 2), (True, True, True, True, True))
    gui_some = {f for d in need_gui.some.values() for f in d}
    check("TSF-036", "gui-features.md: no reading test; union is docs.three_languages (12 guide tests + docs + precheck_test)",
          (gui_some == set(), [s for s, _, _ in need_gui.surface_lines] == ["docs.three_languages"],
           all(("cobaltite-cli", g) in need_gui.whole for g in GUIDE_TESTS), DOCUMENTS in need_gui.others,
           "python3 tools/dev/precheck_test.py" in need_gui.others), (True, True, True, True, True))

    # --- TSF-037 changed row of differences.tsv through the real Needed.look -> Needed.list_of_three_ways ---
    THREE_WAYS_TRANSLATOR = {"compile.rs", "programs.rs", "micro_focus.rs", "library_routines_java.rs",
                             "arithmetic_cases.txt", "strings_cases.txt", "control_cases.txt", "table_cases.txt"}
    diff_path = "apps/cobaltite-cli/tests/three_ways/differences.tsv"
    real_diff = TREE.read(diff_path)
    diff_lines = real_diff.splitlines()
    last_program = diff_lines[-1].split("\t")[1]
    old_add = "\n".join(diff_lines[:-1]) + "\n"
    need_add = needed([diff_path], old=lambda p: old_add)
    idx = next(i for i, l in enumerate(diff_lines) if l and not l.startswith("#") and "\t" in l and l.split("\t")[1] != "program")
    old_prog = diff_lines[idx].split("\t")[1]
    changed_line = "\t".join([diff_lines[idx].split("\t")[0], "generated::changed program"] + diff_lines[idx].split("\t")[2:])
    old_ch = "\n".join(diff_lines[:idx] + [changed_line] + diff_lines[idx + 1:]) + "\n"
    need_ch = needed([diff_path], old=lambda p: old_ch)
    need_com = TF.Needed("HEAD", "HEAD")
    need_com.tree = Mixed(TREE, {diff_path: real_diff + "\njava status+out\tgenerated::a,generated::b\tx\n"})
    need_com.files = [diff_path]
    need_com.old = lambda p: real_diff
    need_com.sources = TF.Sources(TF.newest_table(TREE, None) or TREE.read(TF.TABLE))
    need_com.look()
    need_hash = TF.Needed("HEAD", "HEAD")
    need_hash.tree = Mixed(TREE, {diff_path: real_diff + "\n# a comment only\n"})
    need_hash.files = [diff_path]
    need_hash.old = lambda p: real_diff
    need_hash.sources = TF.Sources(TF.newest_table(TREE, None) or TREE.read(TF.TABLE))
    need_hash.look()
    real_msg = TREE.read(msg_path)
    need_msg = needed([msg_path], old=lambda p: real_msg)
    check("TSF-037", "differences.tsv changed row: real list_of_three_ways selects changed/added programs; surfaces; three_ways:* whole target; tables; docs",
          (("cobaltite-cli", "three_ways") in need_add.whole,
           last_program in need_add.ways, old_prog in need_ch.ways and "generated::changed program" in need_ch.ways,
           sorted(w for w in need_com.ways if w not in THREE_WAYS_TRANSLATOR) == ["generated::a*"],
           set(need_hash.ways) == THREE_WAYS_TRANSLATOR,
           [s for s, _, _ in need_add.surface_lines] == ["java.translator", "messages.three_ways", "corpus.compile_tests"],
           THREE_WAYS_TRANSLATOR <= set(need_add.ways), TABLES in need_add.others and DOCUMENTS in need_add.others
           and "python3 tools/dev/precheck_test.py" in need_add.others,
           set(need_msg.ways) == THREE_WAYS_TRANSLATOR and any("name the ones they are for in COBALTITE_THREE_WAYS" in x for x in need_msg.notes)),
          (True, True, True, True, True, True, True, True, True))

    # --- TSF-038 messages.tsv, not_yet.tsv, not-lowered.tsv ---
    for name, surfaces, crates, whole, some, ways, others, has_note in (
            (msg_path, ["java.translator", "messages.three_ways", "corpus.compile_tests"], ["cobaltite-java"],
             {"cli/compile", "cli/flow_trace", "cli/golden", "cli/graph_cases", "cli/library_routines_java", "cli/reads", "cli/three_ways"},
             {"three_ways::a_class_which_cannot_start_is_not_yet", "three_ways::differences_need_a_line", "three_ways::results_of_run"},
             THREE_WAYS_TRANSLATOR, {DOCUMENTS, "python3 tools/dev/precheck_test.py", TABLES}, True),
            ("apps/cobaltite-cli/tests/three_ways/not_yet.tsv", ["java.translator", "messages.three_ways", "corpus.compile_tests"],
             ["cobaltite-java"],
             {"cli/compile", "cli/flow_trace", "cli/golden", "cli/graph_cases", "cli/library_routines_java", "cli/reads", "cli/three_ways"},
             {"three_ways::a_class_which_cannot_start_is_not_yet", "three_ways::differences_need_a_line", "three_ways::results_of_run"},
             THREE_WAYS_TRANSLATOR, {DOCUMENTS, "python3 tools/dev/precheck_test.py", TABLES}, True),
            ("apps/cobaltite-cli/tests/reads/not-lowered.tsv", ["messages.not_lowered", "corpus.compile_tests"], [],
             {"cli/compile", "cli/flow_trace", "cli/golden", "cli/graph_cases", "cli/reads"}, set(),
             {"compile.rs"}, {GOLDEN, TABLES}, False)):
        n = needed([name])
        label = name.rsplit("/", 1)[1]
        got_whole = {f"{c[len('cobaltite-'):]}/{t}" for c, t in n.whole}
        got_some = {f"{t}::{f}" for (c, t), d in n.some.items() for f in d}
        check("TSF-038", f"{label}: real mapping at the tip: surfaces, crate, whole, some, ways, others, notes",
              ([s for s, _, _ in n.surface_lines], list(n.crates), got_whole, got_some, set(n.ways), set(n.others),
               any("name the ones they are for in COBALTITE_THREE_WAYS" in x for x in n.notes)),
              (surfaces, crates, whole, some, ways, others, has_note))

    # --- TSF-039..045 mapped plan (modelled precheck.py mapped) ---
    need = needed(["crates/cobaltite-parser/src/parser.rs"])
    plan = precheck_plan([("cobaltite-parser", ["--lib"])], [("-", "cobaltite-rules", "every_form", "some_fn")], need)
    cargos = [p for p in plan if p[0] == "cargo"]
    check("TSF-039", "mapped plan: whole crate supersedes --lib; every_form (rules step) dropped; mapped whole crates added; some dropped under whole crate",
          (("cargo", "-", "cobaltite-parser", "-", "-", "-") in cargos,
           not any(p[2] == "cobaltite-parser" and p[3] == "--lib" for p in cargos),
           not any(p[0] == "case" and p[4] == "every_form" for p in plan),
           not any(p[0] == "cargo" and "every_form" in p[3] for p in plan),
           ("cargo", "-", "cobaltite-semantics", "-", "-", "-") in cargos,
           not any(p[0] == "cargo" and "--lib" in p[3] and p[2] == "cobaltite-parser" for p in plan)),
          (True, True, True, True, True, True))
    table40 = srow("a.one", paths="docs/using/a.md", required="test:cli:json::one; test:cli:json::two")
    extra40 = {"apps/cobaltite-cli/tests/json.rs": "#[test]\nfn one() {}\n#[test]\nfn two() {}\n#[test]\nfn three() {}\n"}
    n40 = needed_fake(["docs/using/a.md"], table40, extra40)
    plan40 = precheck_plan([], [("-", "cobaltite-cli", "json", "one three")], n40)
    case40 = [p for p in plan40 if p[0] == "case"]
    cargo40 = [p for p in plan40 if p[0] == "cargo"]
    check("TSF-040", "mapped plan: case line with ids - keeps space-separated names in c; function already in case line dropped; other function stays",
          (any(p[4] == "json" and p[5] == "one three" for p in case40),
           any(p[3] == "--test json -- two" for p in cargo40),
           not any("three" in p[3] for p in cargo40)), (True, True, True))
    need41 = needed([msg_path])
    need41.databases["statements_of_pro_cobol"] = ["x"]
    need41.others[GOLDEN] = ["x"]
    plan41 = precheck_plan([], [], need41)
    skips = [p[3] for p in plan41 if p[0] == "skip"]
    check("TSF-041", "mapped plan: golden:full, three_ways:* whole run and oracle are skip lines; selection is one cargo-env line",
          (any("golden:full" in s for s in skips), any("three_ways: whole run" in s for s in skips), any("needs a database" in s for s in skips),
           sum(1 for p in plan41 if p[0] == "cargo-env" and "COBALTITE_THREE_WAYS=" in p[1]) == 1,
           not any(p[0] == "cargo" and ("three_ways" in p[3]) for p in plan41)),
          (True, True, True, True, True))
    need42 = needed(["docs/using/other-results.md"])
    plan42 = precheck_plan([], [], need42)
    check("TSF-042", "mapped plan: docs and precheck_test.py are run by the rules step, not repeated; guide tests are cargo rows",
          (DOCUMENTS in need42.others, not any(p[0] == "python" and "docs_contents" in p[3] for p in plan42),
           not any(p[0] == "python" and "precheck_test.py" in p[3] for p in plan42),
           any(p[0] == "cargo" and p[3] == "--test guide_assign" for p in plan42),
           len([1 for (c, t) in need42.whole if c == "cobaltite-cli" and t.startswith("guide_")]) == 12),
          (True, True, True, True, True))
    bad_text = TREE.read("design/interfaces.tsv").rstrip("\n") + f"\na.b\t{path_ok}\tc\tparser\tnosuch\t{ev_ok}\n"
    bf = TF.faults(Mixed(MUT, {"design/interfaces.tsv": bad_text}), TIP)
    check("TSF-043", "a bad surface row is a text-step fault and stops before cargo steps; step order stays commit,text,check,clippy,rules,results,tests",
          (any("is not a selector" in f for f in bf), precheck_flow(bool(bf)) == ["commit", "text", "notes"],
           precheck_step_order() == ["commit", "text", "check", "clippy", "rules", "results", "tests"]),
          (True, True, True))
    plan44 = precheck_plan([("cobaltite-cli", ["--test", "a_cases"])], [("A-1", "cobaltite-cli", "a_cases", "a_cases")], empty_needed())
    check("TSF-044", "changed test file and case keep the existing crates/cases plan", (plan44[0][0], plan44[1][0]), ("cargo", "case"))
    need45 = needed(["vendor/oracle/src/aq.rs"])
    plan45 = precheck_plan([], [], need45)
    check("TSF-045", "vendor/oracle/src/aq.rs: no surface; mapped plan is tests-for.tsv only: cobaltite-description whole crate + oracle skip",
          (need45.surface_lines, list(need45.crates), list(need45.databases),
           ("cargo", "-", "cobaltite-description", "-", "-", "-") in plan45,
           any(p[0] == "skip" and "oracle statements_of_pro_cobol: needs a database" == p[3] for p in plan45)),
          ([], ["cobaltite-description"], ["statements_of_pro_cobol"], True, True))

    # --- TSF-046..050, 061, 066 tables check through the real precheck.table_checks/program_fault/not_lowered_fault ---
    NOT_YET, MESSAGES, DIFFERENCES, NOT_LOWERED = PC.NOT_YET, PC.MESSAGES, PC.DIFFERENCES, PC.NOT_LOWERED
    TABLE_NAMES = (NOT_YET, MESSAGES, DIFFERENCES, NOT_LOWERED)
    real_tables = {n: TREE.read(n) for n in TABLE_NAMES}
    cli = subprocess.run([sys.executable, os.path.join(_TIPDIR, "precheck.py"), "tables"], cwd=ROOT, capture_output=True, text=True)
    check("TSF-046", "four committed real tables at the tip: table_checks [] and the CLI prints the consistent line, exit 0",
          (PC.table_checks(TREE), cli.returncode, cli.stdout.strip()),
          ([], 0, "the three-way and reads tables are consistent"))
    bad = dict(real_tables)
    bad[NOT_YET] = real_tables[NOT_YET] + "compiled\tx\ty\njava\t\tz\nweird\ta\tb\ncompiled\tc\td\t0\ncompiled\tc\td\t0\ncompiled\ta\tb\tc\td\n"
    f = PC.table_checks(Mixed(TREE, bad))
    check("TSF-047", "not_yet faults on a mutated real table: columns, empty, way, count, duplicate",
          (sum("columns, not 3 or 4" in x for x in f) == 1, sum("a cell is empty" in x for x in f) >= 1,
           sum("way 'weird' is not compiled or java" in x for x in f) == 1, sum("not a positive whole number" in x for x in f) == 2,
           sum("the row is there twice" in x for x in f) == 1), (True, True, True, True, True))
    bad = dict(real_tables)
    bad[MESSAGES] = real_tables[MESSAGES] + "java\tx\ty\njava\t\ty\tz\nweird\ta\tb\tc\njava (not MF)\ta\tb\tc\njava (not MF)\ta\tb\tc\n"
    f = PC.table_checks(Mixed(TREE, bad))
    check("TSF-048", "messages faults on a mutated real table: 4 columns, empty, way, duplicate",
          (sum("3 columns, not 4" in x for x in f) == 1, sum("a cell is empty" in x for x in f) == 1,
           sum("way 'weird' is not compiled or java (with (not MF))" in x for x in f) == 1,
           sum("the row is there twice" in x for x in f) == 1), (True, True, True, True))
    bad = dict(real_tables)
    bad[DIFFERENCES] = real_tables[DIFFERENCES] + (
        "java out\tnoHash\ta\njava out\tapps/nope.rs::x#deadbeef\ta\n"
        "java out\tapps/cobaltite-cli/tests/input.rs::no_such_test#deadbeef\ta\n"
        "java out\tapps/cobaltite-cli/tests/input.rs::zzz_*\ta\n")
    f = PC.table_checks(Mixed(TREE, bad))
    forms = {"generated": 0, "wild": 0, "cbl": 0, "rs": 0, "other": 0}
    prog_rows = PC.table_rows(real_tables[DIFFERENCES])
    for n_line, c in prog_rows:
        p = c[1].strip()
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
    case_file = "apps/cobaltite-cli/tests/arithmetic_cases.txt"
    arith_id = next(i for i in TF.blocks(TREE.read(case_file)) if i)
    wrong_id = arith_id.lower() if arith_id.lower() != arith_id else arith_id.upper()
    cases_ok = PC.program_fault(f"{case_file}::{arith_id}#00000007", TREE) is None
    cases_wrong = PC.program_fault(f"{case_file}::{wrong_id}#00000007", TREE)
    cases_empty = PC.program_fault(f"{case_file}::#00000007", TREE)
    all_real_ok = all(PC.program_fault(c[1].strip(), TREE) is None for _, c in prog_rows)
    all_three_ok = all(TF.three_ways_fault(c[1].strip(), TREE) is None for _, c in prog_rows)
    check("TSF-049", "differences real table: all 234 rows accepted; bad forms fault; cases.txt::id#hash exact non-empty id (wrong case and empty fault)",
          (forms, all_real_ok, all_three_ok, cases_ok,
           cases_wrong is not None and "is no cases table" in cases_wrong,
           cases_empty is not None and "is no cases table" in cases_empty,
           sum("is not generated::…, path::test#hash, path::test* or path.cbl#hash" in x for x in f) == 1,
           sum("apps/nope.rs does not exist" in x for x in f) == 1,
           sum("has no test no_such_test" in x for x in f) == 1,
           sum("has no test beginning zzz_" in x for x in f) == 1),
          ({"generated": 61, "wild": 6, "cbl": 8, "rs": 159, "other": 0}, True, True, True, True, True, True, True, True, True))
    real_nl = next(l.split("\t")[0] for l in real_tables[NOT_LOWERED].splitlines()[1:] if l)
    plain_compile = next(f.rsplit("/", 1)[1][:-4] for f in FILES if f.startswith("apps/cobaltite-cli/tests/compile/") and f.endswith(".cbl"))
    plain_flow = next(f.rsplit("/", 1)[1][:-4] for f in FILES if f.startswith("apps/cobaltite-cli/tests/flow/programs/") and f.endswith(".cbl"))
    bad = dict(real_tables)
    bad[NOT_LOWERED] = real_tables[NOT_LOWERED] + "gc/nosuch\twhy\ndb2/dfl000\twhy\n"
    f = PC.table_checks(Mixed(TREE, bad))
    check("TSF-050", "not-lowered fault on a mutated real table; real graph and plain compile/flow ids accepted",
          (sum("is in no tests/compile, tests/flow/programs or tests/graph/cases folder" in x for x in f) == 2,
           PC.not_lowered_fault(real_nl, TREE) is None, PC.not_lowered_fault(plain_compile, TREE) is None,
           PC.not_lowered_fault(plain_flow, TREE) is None,
           PC.not_lowered_fault("db2/dfl325", TREE) == "the program db2/dfl325 is in no tests/compile, tests/flow/programs or tests/graph/cases folder"),
          (True, True, True, True, True))
    check("TSF-061", "not-lowered lookup forms: graph folder/name and plain compile/flow ids",
          (real_nl, plain_compile, plain_flow, PC.not_lowered_fault("gc/nosuch", TREE)),
          (real_nl, plain_compile, plain_flow, "the program gc/nosuch is in no tests/compile, tests/flow/programs or tests/graph/cases folder"))
    missing_ok = all(PC.table_checks(Mixed(TREE, drop=(name,))) == [f"{name}: the table file is missing"] for name in TABLE_NAMES)
    empty_ok = all(PC.table_checks(Mixed(TREE, {name: ""})) == [] for name in TABLE_NAMES)
    header_ok = (PC.table_checks(Mixed(TREE, {NOT_YET: "way\tprogram\twhat differs\n"})) == []
                 and PC.table_checks(Mixed(TREE, {DIFFERENCES: "program\tway\twhat differs\n"})) == []
                 and PC.table_checks(Mixed(TREE, {NOT_LOWERED: "program\tmessage\n"})) == [])
    check("TSF-066", "missing table file faults '{path}: the table file is missing' (one fault, no other of that file); empty or header-only table passes",
          (missing_ok, empty_ok, header_ok, PC.table_checks(TREE) == []), (True, True, True, True))

    # --- TSF-051 three_ways itself ---
    check("TSF-051", "differences_need_a_line exists in three_ways.rs",
          "fn differences_need_a_line(" in TREE.read("apps/cobaltite-cli/tests/three_ways.rs"), True)

    # --- TSF-052, 053 skill text against DESIGN 18.7 (working tree, real files) ---
    design_187 = WT.read("tools/pm/DESIGN.md")
    m187 = re.search(r"### 18\.7 .*?\n.*?\n```\n(.*?)\n```", design_187, re.S)
    block = m187.group(1) if m187 else None
    skill = WT.read(".claude/skills/task-work/SKILL.md")
    mskill = re.search(r"(## Public surface: read before coding, and write in your Result\n.*?)(?=\n## )", skill, re.S)
    section = mskill.group(1).strip() if mskill else None
    check("TSF-052", "SKILL.md Public surface section equals DESIGN 18.7 fenced block", (block is not None, section == block), (True, True))
    check("TSF-053", "skill Result block has the five fields of 18.1 and no consumers/changed field",
          (section is not None and "Public surface: none" in section
           and "- surface: <id> | files: <path or glob>, … | codes: … | fronts: … | dialects: …" in section
           and "consumers" in section and "changed" not in section.split("for each changed surface")[0].replace("changed surface", "")),
          True)

    # --- TSF-054 three_ways name forms through the real tip three_ways_fault/selector_fault ---
    compile_root = "apps/cobaltite-cli/tests/compile.rs"
    compile_tests = TF.test_functions(TREE, compile_root)
    sample_test = sorted(compile_tests)[0]
    sample_prefix = sample_test[:4]
    sample_case = next(i for i in TF.blocks(TREE.read(case_file)) if i)
    wrong_case = sample_case.lower() if sample_case.lower() != sample_case else sample_case.upper()
    accepted = ["generated::MF accept x", f"compile.rs::{sample_test}", f"compile.rs::{sample_test}#deadbeef",
                f"compile.rs::{sample_prefix}*", "compile.rs::*", "giving-mf.cbl", "giving-mf.cbl#deadbeef",
                "apps/cobaltite-cli/tests/compile/giving-mf.cbl#deadbeef", "arithmetic_cases.txt",
                f"arithmetic_cases.txt::{sample_case}#deadbeef", f"{case_file}::{sample_case}#deadbeef",
                sample_case, "TSF-001", "compile.rs", "any other text"]
    rejected = ["", "generated::", "nosuch.rs", "compile.rs::no_such_test", "nosuch.cbl", "nosuch.txt",
                "compile.rs::nosuchprefix*", "compile.rs::no_such_test#deadbeef", "apps/nope.cbl#deadbeef",
                f"compile.rs::{sample_test}#NOTHEX", f"compile.rs::{sample_test}#deadbee",
                "arithmetic_cases.txt::NO-SUCH#deadbeef", "nosuch.txt::x#deadbeef",
                f"{case_file}::#deadbeef", f"{case_file}::{wrong_case}#deadbeef", "*"]
    mixed = [TF.selector_fault("three_ways:*,compile.rs", TREE), TF.selector_fault("three_ways:compile.rs,*", TREE)]
    rejected_sel = [n for n in rejected if n != "*"]  # * alone is the valid whole form; a rejected name is three_ways_fault("*")
    check("TSF-054", "three_ways names: lone three_ways:* valid; * in a comma list faults 'names no three_ways name *'; exact cases.txt ids; all accepted pass, all rejected fault, 234 real rows pass",
          ([TF.three_ways_fault(n, TREE) for n in accepted], [TF.selector_fault("three_ways:" + n, TREE) for n in accepted],
           [bool(TF.three_ways_fault(n, TREE)) for n in rejected], [bool(TF.selector_fault("three_ways:" + n, TREE)) for n in rejected_sel],
           TF.selector_fault("three_ways:*", TREE), mixed, all_three_ok),
          ([None] * len(accepted), [None] * len(accepted), [True] * len(rejected), [True] * len(rejected_sel),
           None, ["names no three_ways name *", "names no three_ways name *"], True))
    need55 = needed(["crates/cobaltite-grammars/kg/Cobol.kg"])
    rs55 = reasons(need55)
    check("TSF-055", "reasons name surface and changed path",
          ("surface grammar.cobol: crates/cobaltite-grammars/kg/Cobol.kg" in rs55
           and "surface semantics.source_units: crates/cobaltite-grammars/kg/Cobol.kg" in rs55), True)

    # --- TSF-059, 060, 063 --plan/join_check and selected step ---
    need59 = needed([msg_path])
    rows59, left59 = need59.plan()
    ptxt59 = "\n".join(["\t".join(str(x) for x in r) for r in rows59] + [f"# {l}" for l in left59])
    pr, pl = JC.planned(ptxt59)
    check("TSF-059", "--plan from the real tip plan(): 4-field cargo rows and # left lines; no others command; planned() reads rows and left lines",
          (all(len(r) == 4 for r in rows59), not any(r[0] == "cobaltite-rules" for r in rows59),
           not any(c in ptxt59 for c in (TABLES, "python3 tools/dev/precheck_test.py")),
           any("three_ways: left to the full test" in l for l in left59),
           pr == [(c, t, tuple(f.split()), "" if ids == "-" else ids) for c, t, ids, f in rows59], pl == left59),
          (True, True, True, True, True, True))
    need60 = needed([msg_path])
    plan60 = precheck_plan([], [], need60)
    check("TSF-060", "tables on messages.three_ways: rules step runs tables/docs/precheck_test; mapped drops them; three_ways:* is a skip line; eight translator names",
          (TABLES in need60.others, not any(p[0] == "python" for p in plan60),
           any(p[0] == "skip" and "three_ways: whole run" in p[3] for p in plan60),
           set(need60.ways) == THREE_WAYS_TRANSLATOR,
           any(p[0] == "cargo-env" and p[1] == "COBALTITE_THREE_WAYS=" + ",".join(need60.ways) for p in plan60),
           not any(p[0] == "cargo" and p[2] == "cobaltite-cli" and p[3] == "--test three_ways" for p in plan60)),
          (True, True, True, True, True, True))
    check("TSF-063", "mapped loop keeps the selected/not_run step for case lines with ids",
          precheck_selected_step() == (True, True), True)

    # --- TSF-065 inventory page at the tip and the design page's claim ---
    page_md = TREE.read("design/interfaces.md")
    tables_line = next((n for n, l in enumerate(page_md.splitlines(), 1) if l.startswith("| `tables` |")), -1)
    rules_line = next((l for l in page_md.splitlines() if l.startswith("| Rules, UCA codes and messages |")), "")
    check("TSF-065", "tip interfaces.md: 63/8, tables row line 59, 0 faults, Reading single definition with the tip rules; design has no stale text and no pending Reading edit",
          ("Total: 63 surfaces in 11 areas" in page_md, "| 8 |" in rules_line, tables_line == 59, TIP_FAULTS == [],
           "does not read `design/interfaces.tsv` yet" not in page_md,
           "this section defines that reading from the code as it stands, and `design/tests-for.md` refers to it" in page_md,
           "which begins with the prefix" in page_md and "is a `#[test]` function" in page_md,
           "tests/<target>/main.rs" in page_md, "a `.cbl` file of that path equal to it or ending with `/` plus it" in page_md,
           "matched exactly as `selection.rs` `Pattern::Program` matches it" in page_md,
           "faults a missing table file (`{path}: the table file is missing`" in page_md and "and passes an empty one" in page_md,
           "`three_ways:*` alone is valid as the whole-binary form; `*` in a comma list is invalid and gives `names no three_ways name *`" in page_md,
           "single definition" in design and "the table file is missing" in design and "empty" in design and "passes" in design,
           "231fd2fffd" in design,
           all(x not in design for x in ("60 surfaces", "59-surface", "keep `three_ways:*`", "already agrees",
                                         "Replace in step 4", "cb29464a7e", "c0808c9c73", "6a70ec6129", "Edits to `design/interfaces.md`",
                                         "# run: <command>"))),
          (True,) * 15)
    # TSF-062 tip tests and checks (run in the t1447 worktree at the tip)
    head = subprocess.run(["git", "-C", WORKTREE, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    def wrun(args):
        return subprocess.run(args, cwd=WORKTREE, capture_output=True, text=True)
    tft = wrun(["python3", "tools/dev/tests_for_test.py"])
    pct = wrun(["python3", "tools/dev/precheck_test.py"])
    chk = wrun(["python3", "tools/dev/tests-for.py", "--check"])
    tbl = wrun(["python3", "tools/dev/precheck.py", "tables"])
    docs_path = os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-logs/docs-tests.log")
    docs_log = open(docs_path, encoding="utf-8").read() if os.path.exists(docs_path) else ""
    passed_docs = sum(int(m) for m in re.findall(r"test result: ok\. (\d+) passed; 0 failed", docs_log))
    check("TSF-062", "at the tip worktree: tests_for_test 21/21, precheck_test 50/50, --check green, tables consistent, docs 11/11, guide binaries 12, 63 surfaces 0 faults",
          (head.startswith(TIP), re.search(r"Ran 21 tests", tft.stderr) is not None and "OK" in tft.stderr,
           re.search(r"Ran 50 tests", pct.stderr) is not None and "OK" in pct.stderr,
           chk.returncode == 0 and "every source file has its tests" in chk.stdout,
           tbl.returncode == 0 and "the three-way and reads tables are consistent" in tbl.stdout,
           passed_docs == 11, len([f for f in FILES if re.match(r"apps/cobaltite-cli/tests/guide_\w+\.rs$", f)]) == 12,
           len(TIP_ROWS) == 63 and TIP_FAULTS == []),
          (True, True, True, True, True, True, True, True))
    # P5-tip: the tip table carries the T1447-2 row edits
    want_im = {"test:grammars", "test:parser:diagrams"}
    check("P5-tip", "tip table rows: ir.model adds 3 source tests; ir.lower.recursion adds guide_source_units; messages.three_ways has three_ways:* and tables",
          ({"test:cli:source_units", "test:cli:source_cases", "test:cli:guide_source_units"} <= set(BY["ir.model"]["required"]),
           "test:cli:guide_source_units" in BY["ir.lower.recursion"]["required"],
           "three_ways:*" in BY["messages.three_ways"]["required"], "tables" in BY["messages.three_ways"]["required"],
           "three_ways:compile.rs" not in BY["messages.three_ways"]["required"]),
          (True, True, True, True, True))
    print(f"working-tree design/interfaces.tsv lines: {len(WT.read('design/interfaces.tsv').splitlines())}; "
          f"tip design/interfaces.tsv lines: {len(blines)}")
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


if __name__ == "__main__":
    sys.exit(main())
