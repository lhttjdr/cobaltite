#!/usr/bin/env python3
"""tests-for.py [<base> [<commit>]]   the test commands which the changes of a worktree need, and why
tests-for.py --plan [<base>]        the same for a script (join_check.py): crate, file of tests (* all, --lib), ids of cases or -, functions; what needs
                                    a database, and golden and three_ways, are in lines which begin with #
tests-for.py --check                checks tests-for.tsv: every source file has a line, every test in it exists; that each table of
                                    cases (tests/*_cases.txt) is read by a test which is found by its name; and design/interfaces.tsv:
                                    its rows, selectors, the ids of design/interfaces.md and the Interfaces touched blocks

Where main has a newer tests-for.tsv than the branch, its lines count too.

Run in a worktree. Compares the files as they are now, committed or not, with the merge base with <base> (main); with
<commit> what that commit has. Only what the change itself needs is told: the changed cases, the changed test functions and
those which use a changed helper, and for a source file the tests of its line in tests-for.tsv. It narrows the work on a
task; the full test of a batch runs everything, without a selection.
"""
import functools
import json
import os
import re
import shlex
import subprocess
import sys
from collections import OrderedDict, defaultdict

CARGO = "cargo test --locked --no-fail-fast"
TABLE = "tools/dev/tests-for.tsv"
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True
import speed  # noqa: E402

SOURCE = re.compile(r"(crates|apps)/[^/]+/(?!tests/|examples/).*\.(rs|java|kg|toml|tsv|txt|cbl|cpy)$|vendor/oracle/.*\.rs$")
DOCUMENTS = "-p cobaltite-rules --test docs_contents --test manual_pages --test design_cases"
INTERFACES = "design/interfaces.tsv"
INTERFACES_MD = "design/interfaces.md"
INTERFACE_HEADER = ["surface", "paths", "contract", "consumers", "required", "evidence"]
CONSUMERS = {"parser", "semantics", "ir", "run", "compiled", "java", "check", "lint", "graph", "format", "rules", "runtime",
             "description", "cli", "lsp", "gui", "project", "plsql", "mcs", "docs", "tests", "tooling", "design"}
GOLDEN = "COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden"
TABLES = "python3 tools/dev/precheck.py tables"


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True).stdout.decode("utf-8", "replace")


# ---- Rust ----

SKIPPED = re.compile(r"""(?P<comment>//[^\n]*|/\*.*?\*/)|(?<!\w)b?r(?P<h>\#*)".*?"(?P=h)|(?<!\w)b?"(?:\\.|[^"\\])*"|b?'(?:\\[^\n']+|\\'|[^\\'\n])'""", re.S | re.X)
ITEM = re.compile(r"\b(fn|struct|enum|trait|type|const|static|macro_rules!)\s+(?!fn\b|unsafe\b|async\b)(?:mut\s+)?(\w+)")


class Item:
    def __init__(self, name, start, end, attributes, uses, text, path):
        self.name, self.start, self.end, self.uses, self.text, self.path = name, start, end, uses, text, path
        self.is_test = "#[test]" in attributes
        self.is_ignored = "#[ignore" in attributes
        self.is_method = False


class Rust:
    """The items of a file, and its text without comments (`code`), and without strings too (`bare`); all have the same places."""

    def __init__(self, path, text):
        self.path = path
        code, bare, at = [], [], 0
        for m in SKIPPED.finditer(text):
            blank = "\n".join(" " * len(line) for line in m[0].split("\n"))
            code += text[at:m.start()], blank if m["comment"] else m[0]
            bare += text[at:m.start()], blank
            at = m.end()
        self.code, self.bare = "".join(code) + text[at:], "".join(bare) + text[at:]
        self.lines = [0] + [m.end() for m in re.finditer("\n", text)]
        pairs, stack = {}, []
        for m in re.finditer(r"[{}()\[\]]", self.bare):
            if m[0] in "{([":
                stack.append(m.start())
            elif stack:
                pairs[stack.pop()] = m.start()
        self.pairs, self.items, end = pairs, [], 0
        for m in ITEM.finditer(self.bare):
            if m.start() < end:  # within a function
                continue
            # From its attributes on, which are the lines before it; comments are blank here.
            start = self.bare.rfind("\n", 0, m.start()) + 1
            attributes = ""
            while (before := self.bare.rfind("\n", 0, max(start - 1, 0)) + 1) < start:
                line = self.bare[before:start].strip()
                if line and not line.startswith("#["):
                    break
                start, attributes = before, attributes + line
            last = self.end_of(m.end(), m[1] in ("const", "static", "type"))
            uses = set(re.findall(r"[A-Za-z_]\w*", self.bare[m.end():last])) | set(re.findall(r"\{([A-Za-z_]\w*)[:}]", self.code[m.end():last]))
            self.items.append(Item(m[2], start, last, attributes, uses, self.code[start:last], path))
            if m[1] != "trait":
                end = last

        for m in re.finditer(r"^[ \t]*(?:unsafe )?impl\b[^{;]*\{", self.bare, re.M):
            for i in self.items:
                i.is_method |= m.end() <= i.start < self.pairs.get(m.end() - 1, 0)

    def end_of(self, at, by_semicolon):
        while m := re.compile(r"[{(\[;]").search(self.bare, at):
            if m[0] == ";":
                return m.end()
            at = self.pairs.get(m.start(), len(self.bare) - 1) + 1
            if m[0] == "{" and not by_semicolon:
                return at
        return len(self.bare)

    def reached(self, lines):
        """The names of the items with these lines (from 0), and whether some other code is in them. Comments do not count."""
        names, is_outside = set(), False
        for n in lines:
            if n >= len(self.lines):
                continue
            start, end = self.lines[n], self.lines[n + 1] if n + 1 < len(self.lines) else len(self.code)
            words = self.code[start:end].strip()
            at = start + len(self.code[start:end]) - len(self.code[start:end].lstrip())
            if not words:
                continue
            within = [i for i in self.items if i.start <= at < i.end]
            if within:
                names.add(within[-1].name)
            elif impl := re.match(r"impl\b.*?(\w+)(?:<[^{]*>)?\s*\{", words):
                names.add(impl[1])
            elif not re.match(r"(pub )?(use|mod|extern crate)\b|[{}()\];,]+$|#\[", words):
                is_outside = True
        return names, is_outside


def parts(path, text):
    """The Rust files which belong to a file, by `mod` and `include!`, as paths where they can be."""
    folder, stem = os.path.split(path)
    stem = stem[:-3]
    within = folder if stem == "mod" or folder.endswith("/tests") else f"{folder}/{stem}"
    for m in re.finditer(r'(?:^[ \t]*#\[path = "([^"]+)"\]\s*)?^[ \t]*(?:pub(?:\(\w+\))? )?mod (\w+);', text, re.M):
        yield from [f"{folder}/{m[1]}"] if m[1] else [f"{within}/{m[2]}.rs", f"{within}/{m[2]}/mod.rs"]
    for m in re.finditer(r'\binclude!\(\s*"([^"]+\.rs)"', text):
        yield f"{folder}/{m[1]}"


# ---- the tree ----


class Tree:
    """The files as they are now, or as a commit has them."""

    def __init__(self, commit=None):
        self.commit, self.rust, self.known = commit, {}, {}
        names = git("ls-tree", "-r", "-z", "--name-only", commit) if commit else git("ls-files", "-z", "--cached", "--others", "--exclude-standard")
        # A pool machine withholds `reference/` from the working tree (skip-worktree): a tracked file there still counts.
        self.files = {f for f in names.split("\0") if f and (commit or os.path.exists(f) or f.startswith("reference/"))}
        self.roots = sorted(f for f in self.files if re.fullmatch(r"(crates|apps)/[^/]+/tests/\w+\.rs", f))
        if commit:  # one call for all files of tests
            self.load([f for f in self.files if re.match(r"(crates|apps)/[^/]+/tests/.*(\.rs|_cases\.txt)$", f)])

    def load(self, paths):
        out = subprocess.run(["git", "cat-file", "--batch"], input="".join(f"{self.commit}:{p}\n" for p in paths).encode(), check=True, capture_output=True).stdout
        at = 0
        for p in paths:
            end = out.index(b"\n", at)
            size = int(out[at:end].split()[-1])
            self.known[p] = out[end + 1:end + 1 + size].decode("utf-8", "replace")
            at = end + size + 2

    def read(self, path):
        if path not in self.files:
            return ""
        if path not in self.known:
            if self.commit:
                self.known[path] = git("show", f"{self.commit}:{path}")
            else:
                with open(path, encoding="utf-8", errors="replace", newline="") as f:
                    self.known[path] = f.read()
        return self.known[path]

    def rust_of(self, path):
        if path not in self.rust:
            self.rust[path] = Rust(path, self.read(path))
        return self.rust[path]

    def files_of(self, root):
        """The Rust files of a test binary."""
        found, todo = [], [root]
        while todo:
            f = todo.pop()
            if f not in found:
                found.append(f)
                todo += [p for p in map(os.path.normpath, parts(f, self.read(f))) if p in self.files]
        return found

    def binaries(self):
        if not hasattr(self, "all"):
            self.all = {root: self.files_of(root) for root in self.roots}
        return self.all

    def tests_using(self, root, start, text=""):
        """The tests of a binary which are among the items `start`, or use one of them, directly or by others. None without `text`."""
        if not any(text in self.read(f) for f in self.binaries()[root]):
            return []
        items = [i for f in self.binaries()[root] for i in self.rust_of(f).items]
        reached = {id(i) for i in items if start(i)}
        names = {i.name for i in items if id(i) in reached and not i.is_test}
        while names:
            more = [i for i in items if id(i) not in reached and i.uses & names]
            reached |= {id(i) for i in more}
            names = {i.name for i in more if not i.is_test}
        return [i for i in items if id(i) in reached and i.is_test]

    def tests(self, root):
        return [i for f in self.binaries()[root] for i in self.rust_of(f).items if i.is_test]


# ---- cases ----

# An executable case file (design/precheck.md, "The gate"): every file under a crate's or app's tests/ which a test
# runs as a case, program, fixture or expectation, except the test code (*.rs) and the Markdown pages (*.md).
TEST_FOLDER = re.compile(r"(?:crates|apps)/[^/]+/tests/")


def executable_case_file(path):
    return bool(TEST_FOLDER.match(path)) and not path.endswith((".rs", ".md"))


def blocks(text):
    """The programs of a *_cases.txt by their ids: each begins with `=== <id> `. What is before the first is under ''."""
    parts = re.split(r"^=== ", text.replace("\r", ""), flags=re.M)
    return {"": parts[0], **{p.split(None, 1)[0]: p.rstrip() for p in parts[1:]}}


def blocks_of_json(text):
    """The same of a *_cases.json, a list of rows with an `id`; none if it is something else."""
    try:
        return {row["id"]: row for row in json.loads(text or "[]")}
    except (ValueError, TypeError, KeyError):
        return {}


def rows(text):
    """The rows of a table of design/cases by their ids: the line, and the tests which it names."""
    lines = [l.split("\t") for l in text.replace("\r", "").split("\n") if l]
    if not lines or "test" not in lines[0]:
        return {}
    at = lines[0].index("test")
    # `; ` can be in the name of a case, in brackets.
    return {l[0]: ("\t".join(l), re.split(r"; (?![^\[\]]*\])", l[at]) if len(l) > at and l[at] else []) for l in lines[1:]}


def package(path):
    top, name = path.split("/")[:2]
    return "cobaltite-oracle" if top == "vendor" else name


# ---- the table of the sources ----


class Sources:
    def __init__(self, text):
        self.areas, self.lines = {}, {}
        # `=speed` is for speed.py.
        for line in text.replace("\r", "").split("\n"):
            if line and line[0] not in "#=":
                key, tests = line.split("\t")
                (self.areas if key.startswith("@") else self.lines)[key] = tests.split(" ")

    def tests(self, path):
        """The tests of a source file, or none if no line is for it."""
        keys = [k for k in self.lines if path.startswith(k)]
        out = []
        for t in self.lines[max(keys, key=len)] if keys else []:
            out += self.areas[t] if t.startswith("@") else [t]
        return list(OrderedDict.fromkeys(out)) if keys else None

    def wrong(self, tree, newest=None):
        """`newest`: the table with the lines of main; a source which has its line there is not missing."""
        sources = [f for f in tree.files if SOURCE.fullmatch(f) and f.rsplit("/", 1)[1] != "Cargo.toml"]
        for f in sorted(sources):
            if (newest or self).tests(f) is None:
                yield f"{f} has no line"
        for k in self.lines:
            if not any(f.startswith(k) for f in sources):
                yield f"{k}: there is no such file"
        for key, tests in {**self.areas, **self.lines}.items():
            for t in tests:
                crate, _, name = t.partition(":")
                if t.startswith("@"):
                    is_there = t in self.areas
                elif crate == "oracle":
                    is_there = f"fn {name}" in tree.read("apps/cobaltite-cli/tests/oracle.rs")
                else:
                    folders = [f"{top}/cobaltite-{crate}/" for top in ("crates", "apps")]
                    is_there = any(f.startswith(d) if not name else f == f"{d}tests/{name}.rs" for d in folders for f in tree.files)
                if not is_there:
                    yield f"{key}: there is no {t}"


# ---- the shared surfaces (design/interfaces.md, Reading by tests-for.py) ----


@functools.lru_cache(maxsize=None)
def glob_pattern(entry):
    """A path entry as a regex: `*` any characters in one segment, `**` across segments, `**/` zero or more folders."""
    out, at = [], 0
    for m in re.finditer(r"\*\*/|\*\*|\*", entry):
        out.append(re.escape(entry[at:m.start()]))
        out.append({"**/": r"(?:.*/)?", "**": r".*", "*": r"[^/]*"}[m[0]])
        at = m.end()
    out.append(re.escape(entry[at:]))
    return re.compile("".join(out) + r"\Z")


def path_matches(entry, path):
    """Whether a changed path matches an entry of `paths`: equal, inside a directory entry, or the glob."""
    entry = entry.rstrip("/")
    if "*" in entry:
        return glob_pattern(entry).fullmatch(path) is not None
    return path == entry or path.startswith(entry + "/")


def test_index(tree):
    """The test binaries of the tree: ([(root, target)], {folder -> [files under it]}, {root -> test function names})."""
    if not hasattr(tree, "_test_index"):
        roots, under = [], defaultdict(list)
        for f in sorted(tree.files):
            m = re.fullmatch(r"((?:crates|apps)/[^/]+)/tests/(?:([^/]+)/main\.rs|([^/]+)\.rs)", f)
            if m:
                roots.append((f, m[3] or m[2]))
                continue
            m = re.match(r"((?:crates|apps)/[^/]+)/tests/([^/]+)/", f)
            if m:
                under[f"{m[1]}/tests/{m[2]}"].append(f)
        tree._test_index = (roots, under, {})
    return tree._test_index


def file_dirs(tree):
    """The directory prefixes which have a file under them in the tree."""
    if not hasattr(tree, "_dirs"):
        dirs = set()
        for f in tree.files:
            at = f.find("/")
            while at >= 0:
                dirs.add(f[:at])
                at = f.find("/", at + 1)
        tree._dirs = dirs
    return tree._dirs


def path_exists(entry, tree):
    """Whether a `paths` or `evidence` entry is a file of the tree, a directory with files, or a glob matching one."""
    entry = entry.rstrip("/")
    if "*" in entry:
        rx = glob_pattern(entry)
        return any(rx.fullmatch(f) for f in tree.files)
    return entry in tree.files or entry in file_dirs(tree)


def test_binaries(tree, name):
    """The test binaries named by `name` (a path, `compile.rs` or `compile`): [(root, target)]."""
    roots = test_index(tree)[0]
    return [(f, target) for f, target in roots if name in (f, target, target + ".rs") or f.endswith("/" + name)]


def test_functions(tree, root):
    """The names of the #[test] functions of the root file of a test binary and of the files under its folder."""
    _, under, cache = test_index(tree)
    if root not in cache:
        folder = root[:-len("/main.rs")] if root.endswith("/main.rs") else root[:-3]
        files = [root] + [f for f in under.get(folder, []) if f.endswith(".rs")]
        names = set()
        for f in files:
            names |= {i.name for i in tree.rust_of(f).items if i.is_test}
        cache[root] = names
    return cache[root]


def crate_dir(crate, tree):
    for top in ("crates", "apps"):
        if f"{top}/{crate}/Cargo.toml" in tree.files:
            return f"{top}/{crate}"
    return None


def crate_has_tests(crate, tree):
    folder = crate_dir(crate, tree)
    if folder is None:
        return False
    if any(package(f) == crate for f, _ in test_index(tree)[0]):
        return True
    return any(f.startswith(folder + "/src/") and f.endswith(".rs") and any(i.is_test for i in tree.rust_of(f).items) for f in tree.files)


def test_roots(crate, target, tree):
    return sorted(f for f, t in test_index(tree)[0] if t == target and package(f) == crate)


def three_ways_fault(name, tree):
    """Why a name of `three_ways:<names>` is no selection name of `selection.rs`, or None."""
    if not name:
        return "names no three_ways name (empty)"
    bad = f"names no three_ways name {name}"
    if name.startswith("generated::"):
        return None if name[len("generated::"):] else bad
    if name.endswith("*"):
        start = name[:-1]
        if "::" not in start:
            return bad
        file, _, prefix = start.partition("::")
        bins = test_binaries(tree, file)
        if not bins:
            return bad
        fns = set().union(*(test_functions(tree, root) for root, _ in bins))
        if not prefix:
            return None if fns else bad
        return None if any(fn.startswith(prefix) for fn in fns) else bad
    if "#" in name:
        place, _, digest = name.rpartition("#")
        if not re.fullmatch(r"[0-9a-f]{8}", digest):
            return bad
        if ".txt::" in place:
            cases, _, case = place.partition(".txt::")
            file = cases + ".txt"
            tables = [t for t in tree.files if "/tests/" in t and (t == file or t.endswith("/" + file))]
            if not tables:
                return bad
            in_table = lambda t: case in {i for i in blocks(tree.read(t)) if i}
            return None if any(in_table(t) for t in tables) else bad
        if place.endswith(".cbl"):
            return None if any("/tests/" in t and (t == place or t.endswith("/" + place)) for t in tree.files) else bad
        if "::" in place:
            file, _, test = place.partition("::")
            bins = test_binaries(tree, file)
            if not bins:
                return bad
            fns = set().union(*(test_functions(tree, root) for root, _ in bins))
            return None if test in fns else bad
        return bad
    if "::" in name:
        file, _, test = name.partition("::")
        bins = test_binaries(tree, file)
        if not bins:
            return bad
        fns = set().union(*(test_functions(tree, root) for root, _ in bins))
        return None if test in fns else bad
    if name.endswith(".rs"):
        return None if test_binaries(tree, name) else bad
    if name.endswith((".cbl", ".txt")):
        return None if any("/tests/" in t and t.rsplit("/", 1)[1] == name for t in tree.files) else bad
    return None  # a case id or row of design/cases, or another text which selection.rs takes as Pattern::Text


def selector_fault(selector, tree):
    """Why a required selector of design/interfaces.tsv is not one of the forms of design/interfaces.md, or None."""
    if selector == "docs":
        for t in ("docs_contents", "manual_pages", "design_cases"):
            if not any(f in tree.files for f in (f"apps/cobaltite-rules/tests/{t}.rs", f"crates/cobaltite-rules/tests/{t}.rs")):
                return f"names no docs test {t}"
        return None
    if selector == "golden:full":
        return None if "apps/cobaltite-cli/tests/golden.rs" in tree.files else "names no golden test"
    if selector == "tables":
        return None
    if selector.startswith("test:"):
        left, sep, fn = selector[5:].partition("::")
        parts = left.split(":")
        if not parts[0] or len(parts) > 2 or (sep and len(parts) == 1):
            return f"is not a selector: {selector}"
        crate = "cobaltite-" + parts[0]
        if crate_dir(crate, tree) is None:
            return f"names no crate {crate}"
        if len(parts) == 1:
            return None if crate_has_tests(crate, tree) else f"names no tests in {crate}"
        target = parts[1]
        roots = test_roots(crate, target, tree)
        if not roots:
            return f"names no test target {target} in {crate}"
        if not sep:
            return None
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", fn) or fn not in test_functions(tree, roots[0]):
            return f"names no test {fn} in {roots[0]}"
        return None
    if selector.startswith("three_ways:"):
        names = selector[len("three_ways:"):]
        if not names:
            return "names no three_ways name (empty)"
        if names.strip() == "*":
            return None
        for name in names.split(","):
            why = three_ways_fault(name.strip(), tree)
            if why:
                return why
        return None
    if selector.startswith("script:"):
        path = selector[len("script:"):]
        return None if path.startswith("tools/dev/") and path in tree.files else f"names no script {path}"
    if selector.startswith("oracle:"):
        fn = selector[len("oracle:"):]
        return None if f"fn {fn}(" in tree.read("apps/cobaltite-cli/tests/oracle.rs") else f"names no oracle test {fn}"
    return f"is not a selector: {selector}"


class Surfaces:
    """design/interfaces.tsv: the rows of shared surfaces, their faults, and the rows a changed path matches."""

    def __init__(self, tree):
        self.tree, self.all, self.rows, self.faults = tree, [], [], []
        self.present = INTERFACES in tree.files
        if not self.present:
            return
        lines = tree.read(INTERFACES).replace("\r", "").split("\n")
        if lines[0].split("\t") != INTERFACE_HEADER:
            self.faults.append(f"{INTERFACES}:1: the header is not " + "<TAB>".join(INTERFACE_HEADER))
            return
        seen = {}
        for n, line in enumerate(lines[1:], 2):
            if not line or line.startswith("#"):
                continue
            cells = line.split("\t")
            if len(cells) != 6:
                self.faults.append(f"{INTERFACES}:{n}: {len(cells)} columns, not 6")
                continue
            surface, paths, contract, consumers, required, evidence = cells
            faults = []
            if surface in seen:
                faults.append(f"surface {surface} is there twice")
            seen.setdefault(surface, n)
            if not re.fullmatch(r"[a-z][a-z0-9_]*(\.[a-z0-9_]+)+", surface):
                faults.append(f"surface {surface} is not lowercase dotted")
            if not contract.strip():
                faults.append(f"surface {surface}: no contract")
            cons = [c.strip() for c in consumers.split(";") if c.strip()]
            if not cons:
                faults.append(f"surface {surface}: no consumer")
            for c in cons:
                if c not in CONSUMERS:
                    faults.append(f"surface {surface}: consumer {c} is not one of the consumers of {INTERFACES_MD}")
            plist = [p.strip() for p in paths.split(";") if p.strip()]
            if not plist:
                faults.append(f"surface {surface}: no path")
            for p in plist:
                if not path_exists(p, tree):
                    faults.append(f"surface {surface}: path {p} matches no file of the tree")
            selist = [s.strip() for s in required.split(";") if s.strip()]
            if not selist:
                faults.append(f"surface {surface}: no required selector")
            for s in selist:
                why = selector_fault(s, tree)
                if why:
                    faults.append(f"surface {surface}: required {s} {why}")
            elist = [e.strip() for e in evidence.split(";") if e.strip()]
            if not elist:
                faults.append(f"surface {surface}: no evidence")
            for e in elist:
                bare = e.rstrip("/")
                if not (bare in tree.files or bare in file_dirs(tree)):
                    faults.append(f"surface {surface}: evidence {e} is not a file or a non-empty directory in the tree")
            self.faults += [f"{INTERFACES}:{n}: {w}" for w in faults]
            row = {"surface": surface, "line": n, "paths": plist, "consumers": cons, "required": selist}
            self.all.append(row)
            if not faults:
                self.rows.append(row)
        self.md_faults()
        self.touched_faults()

    def md_faults(self):
        """The ids of the surface tables of design/interfaces.md against this table, both ways."""
        if INTERFACES_MD not in self.tree.files:
            return
        in_md, inside = {}, False
        for n, line in enumerate(self.tree.read(INTERFACES_MD).replace("\r", "").splitlines(), 1):
            if re.match(r"^##\s+The surfaces\b", line):
                inside = True
                continue
            if inside and re.match(r"^##\s", line):
                break
            if not inside:
                continue
            m = re.match(r"^\|\s*`([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)`\s*\|", line)
            if m:
                in_md.setdefault(m[1], n)
        have = {r["surface"]: r["line"] for r in self.all}
        for r in self.all:
            if r["surface"] not in in_md:
                self.faults.append(f"{INTERFACES}:{r['line']}: surface {r['surface']} has no row in the tables of {INTERFACES_MD}")
        for sid, n in in_md.items():
            if sid not in have:
                self.faults.append(f"{INTERFACES_MD}:{n}: the table has surface {sid}, which {INTERFACES} does not have")

    def touched_faults(self):
        """The ids in the Interfaces touched block of each top-level design/*.md which the table does not have."""
        known = {r["surface"] for r in self.all}
        pattern = re.compile(r"`([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)`")
        for path in sorted(f for f in self.tree.files if re.fullmatch(r"design/[^/]+\.md", f)):
            inside = False
            for n, line in enumerate(self.tree.read(path).replace("\r", "").splitlines(), 1):
                if re.match(r"^#+\s.*Interfaces touched", line) or line.strip().startswith("Interfaces touched:"):
                    inside = True
                    rest = line.split("Interfaces touched:", 1)[1] if "Interfaces touched:" in line else ""
                    for m in pattern.finditer(rest):
                        if m[1] not in known:
                            self.faults.append(f"{path}:{n}: Interfaces touched names surface {m[1]}, which the table does not have")
                    continue
                if not inside:
                    continue
                if line.startswith("#"):
                    inside = False
                    continue
                for m in pattern.finditer(line):
                    if m[1] not in known:
                        self.faults.append(f"{path}:{n}: Interfaces touched names surface {m[1]}, which the table does not have")


def faults(tree, commit=None):
    """What `--check` tells: tests-for.tsv, the tables of cases, design/interfaces.tsv, design/interfaces.md and Interfaces touched."""
    own = Sources(tree.read(TABLE))
    newest = Sources(newest_table(tree, commit))
    return list(own.wrong(tree, newest)) + list(unread_tables(tree)) + Surfaces(tree).faults


def newest_table(tree, commit=None):
    """The table of the tree, with what main changed in its own since the branch was cut: a line comes from main unless the branch changed it."""
    def show(at):
        r = subprocess.run(["git", "show", f"{at}:{TABLE}"], capture_output=True)
        return r.stdout.decode("utf-8", "replace").replace("\r", "") if r.returncode == 0 else ""

    def lines(text):
        return dict(line.split("\t", 1) for line in text.split("\n") if line and not line.startswith("#"))

    own = tree.read(TABLE).replace("\r", "")
    r = subprocess.run(["git", "merge-base", "main", commit or "HEAD"], capture_output=True, text=True)
    if r.returncode or not own:
        return own
    main, base = show("main"), show(r.stdout.strip())
    return own if main in ("", base) else as_text(joined(lines(base), lines(own), lines(main)))


def joined(base, own, main):
    """A merge of three tables by their keys, in which the branch wins."""
    out = {**main, **{k: v for k, v in own.items() if base.get(k) != v}}
    return {k: v for k, v in out.items() if k in own or k not in base}


def as_text(table):
    return "".join(f"{k}\t{v}\n" for k, v in table.items())


# ---- what is needed ----


def short(why):
    why = list(OrderedDict.fromkeys(why))
    return "; ".join(why[:3]) + (f" and {len(why) - 3} more" if len(why) > 3 else "")


class Needed:
    def __init__(self, base, commit):
        self.base = git("merge-base", base, commit or "HEAD").strip()
        self.tree = Tree(commit)
        self.old = lambda p: subprocess.run(["git", "show", f"{self.base}:{p}"], capture_output=True).stdout.decode("utf-8", "replace")
        self.range = [self.base] + ([commit] if commit else [])
        changed = set(git("diff", "--name-only", "--no-renames", "-z", *self.range).split("\0"))
        if not commit:
            changed |= set(git("ls-files", "-z", "--others", "--exclude-standard").split("\0"))
        self.files = sorted(filter(None, changed))
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "tests-for.tsv"), encoding="utf-8") as f:
            own = f.read()
        table = newest_table(self.tree, commit) or own
        self.sources = Sources(table)
        self.speed = table if "=speed\t" in table else own
        self.crates = defaultdict(list)     # crate -> reasons: all its tests
        self.whole = defaultdict(list)      # (crate, target) -> reasons: all tests of a file
        self.some = defaultdict(dict)       # (crate, target) -> test -> reasons
        self.cases = defaultdict(dict)      # (crate, target, test) -> id -> reasons
        self.databases = defaultdict(list)  # test at a database -> reasons
        self.others = OrderedDict()         # command -> reasons
        self.statements, self.ways, self.selecting = set(), {}, {}
        self.notes, self.unknown = [], []
        self.surface_lines = []             # (surface, changed path, consumers) of the shared surfaces it matches

    def lines(self, path):
        """The lines (from 0) of the file which are new or changed; where some were only taken away, those around."""
        if not self.old(path):
            return range(self.tree.read(path).count("\n") + 1)
        out = []
        for start, count in re.findall(r"^@@ -\S+ \+(\d+)(?:,(\d+))? @@", git("diff", "-U0", *self.range, "--", path), re.M):
            start, count = int(start), int(count or 1)
            out += range(start - 1, start - 1 + count) if count else [max(start - 1, 0), start]
        return out

    # -- tests by name

    def takes_cases(self, root, test):
        """Whether a test can be told which cases to run: it reads COBALTITE_CASES itself or by the helper `selected`, also through others."""
        if root not in self.selecting:
            here = any("COBALTITE_CASES" in self.tree.read(f) for f in self.tree.binaries()[root])
            self.selecting[root] = {id(i) for i in self.tree.tests_using(root, lambda i: "COBALTITE_CASES" in i.text or "selected" in i.uses, "COBALTITE_CASES")} if here else set()
        return id(test) in self.selecting[root]

    def of_its_tables(self, root, test, ids):
        """The ids without those which only tables have that the test does not name, while it names one itself: its helper reads such a
        table beside that of the test (`all_ways("a_cases.txt")`), and the selection fails for an id which is not in the test's own."""
        folder = root.rsplit("/", 1)[0]
        own = {f"{folder}/{name}.txt" for name in re.findall(r'\b(\w+_cases)(?:\.txt\b|")', test.text)} & self.tree.files
        if not own:
            return ids
        having = lambda files: {i.lower() for f in files for i in blocks(self.tree.read(f))}
        others = having({f for f in self.tree.files if f.endswith("_cases.txt")} - own) - having(own)
        return [i for i in ids if i.lower() not in others]

    def test(self, root, test, why, ids=()):
        crate, target = package(root), root.rsplit("/", 1)[1][:-3]
        if ids and not test.is_ignored and self.takes_cases(root, test):
            ids = self.of_its_tables(root, test, ids)
            if not ids:
                return
        if test.is_ignored:
            if target.startswith("oracle"):
                self.databases[test.name].append(why)
                if "statements" in test.uses:
                    self.statements |= {i.replace("-", "") for i in ids}
            else:
                self.notes.append(f"{target}::{test.name} is ignored without what it needs ({why})")
        elif ids and self.takes_cases(root, test):
            for i in ids:
                self.cases[crate, target, test.name].setdefault(i, []).append(why)
        else:
            self.some[crate, target].setdefault(test.name, []).append(why)

    def named(self, cell, row, why):
        """A test as a table of design/cases names it: `file::function`, a case in brackets or a mark behind it."""
        path, _, name = re.sub(r" \((ignored|windows)\)$", "", cell).partition("::")
        name, _, case = name.partition("[")
        if cell.endswith("(windows)"):
            return self.notes.append(f"{name} runs on Windows only, on GitHub ({why})")
        if "/src/" in path:
            self.some[package(path), "--lib"].setdefault(name, []).append(why)
            return None
        for root, files in self.tree.binaries().items():
            for test in self.tree.rust_of(path).items if path in files else []:
                if test.is_test and test.name == name:
                    # `compile.rs::…[x.cbl]`: the case is the program, not the row.
                    self.test(root, test, why, [case[:-5]] if case.endswith(".cbl]") else self.programs_of(row, root))
                    return None
        if path.endswith(".sh"):
            return self.others.setdefault(f"bash {path}", []).append(why)
        return self.unknown.append(f"{cell} ({why})")

    def programs_of(self, row, root):
        """The programs of a row: those with its id, also with more behind it (`mlt-072-parameter`), or the id itself."""
        if not hasattr(self, "all_programs"):
            self.all_programs = [i for f in self.tree.files if f.endswith("_cases.txt") for i in blocks(self.tree.read(f)) if i]
        row = row.lower()
        return [i for i in self.all_programs if i.lower() == row or i.lower().startswith(row + "-")] or [row.upper()]

    # -- files

    def surfaces(self):
        """The shared surfaces whose paths the changed files match: the lines of told(), and their required tests.
        On a faulty table only the valid rows are used, and each fault is a note."""
        table = Surfaces(self.tree)
        self.notes += table.faults
        for path in self.files:
            for row in table.rows:
                if any(path_matches(p, path) for p in row["paths"]):
                    self.surface_lines.append((row["surface"], path, row["consumers"]))
                    why = f"surface {row['surface']}: {path}"
                    for selector in row["required"]:
                        self.surface_selector(selector, why)

    def surface_selector(self, selector, why):
        """The tests which a required selector of a shared surface adds to this Needed."""
        if selector.startswith("test:"):
            left, _, fn = selector[5:].partition("::")
            parts = left.split(":")
            crate = "cobaltite-" + parts[0]
            if len(parts) == 1:
                self.crates[crate].append(why)
            elif fn:
                self.some[crate, parts[1]].setdefault(fn, []).append(why)
            else:
                self.whole[crate, parts[1]].append(why)
        elif selector.startswith("three_ways:"):
            names = selector[len("three_ways:"):]
            if names.strip() == "*":
                self.whole["cobaltite-cli", "three_ways"].append(why)
            else:
                for name in names.split(","):
                    self.ways[name.strip()] = why
        elif selector == "docs":
            self.others.setdefault(f"{CARGO} {DOCUMENTS}", []).append(why)
        elif selector == "golden:full":
            self.others.setdefault(GOLDEN, []).append(why)
        elif selector == "tables":
            self.others.setdefault(TABLES, []).append(why)
        elif selector.startswith("script:"):
            self.others.setdefault(f"python3 {selector[len('script:'):]}", []).append(why)
        elif selector.startswith("oracle:"):
            self.databases[selector[len("oracle:"):]].append(why)

    def look(self):
        self.surfaces()
        for path in self.files:
            if path.startswith(("reference/", ".claude/", ".github/")) or path not in self.tree.files and not path.endswith(".rs"):
                if path not in self.tree.files:
                    self.notes.append(f"{path} is gone: nothing is told of it")
            elif path in (TABLE, "tools/dev/tests-for.py"):
                for command in ("tests-for.py --check", "tests_for_test.py"):
                    self.others.setdefault(f"python3 tools/dev/{command}", []).append(path)
            elif re.fullmatch(r"design/cases/.*\.tsv", path):
                self.table(path)
            elif path.startswith(("docs/", "design/")) or path.endswith(".md"):
                self.page(path)
            elif re.match(r"(crates|apps)/[^/]+/tests/", path):
                self.rust_test(path) if path.endswith(".rs") else self.data(path)
                # Tests which look at all tests: every start of a JVM, and the record of each program which can be compiled.
                if path.endswith(".rs") and re.search(r'\bjavac?"', self.tree.read(path)):
                    self.others.setdefault(f"{CARGO} -p cobaltite-cli --test unit_test every_jvm", []).append(path)
                if path.startswith("apps/cobaltite-cli/tests/compile/"):
                    self.whole["cobaltite-cli", "flow_trace"].append(path)
            elif re.search(r"(^|/)Cargo\.(toml|lock)$", path):
                self.others.setdefault("cargo check --locked --workspace --tests", []).append(path)
            elif SOURCE.fullmatch(path):
                self.source(path)
            elif path.startswith("tools/dev/") and (tests := self.of_script(path)):
                for t in tests:
                    self.others.setdefault(f"python3 {t}", []).append(path)
            else:
                self.unknown.append(path)
        return self

    def of_script(self, path):
        """The tests of a script: `<name>_test.py`, and that of precheck.py, which uses the others."""
        stem = path[:-3].removesuffix("_test") if path.endswith(".py") else ""
        return [t for t in dict.fromkeys((f"{stem}_test.py", "tools/dev/precheck_test.py" if stem.endswith(("precheck", "ways")) else "")) if t in self.tree.files]

    def table(self, path):
        self.whole["cobaltite-rules", "design_cases"].append(path)
        before, now = rows(self.old(path)), rows(self.tree.read(path))
        for i, (line, tests) in now.items():
            if before.get(i, ("",))[0] != line:
                for t in tests:
                    self.named(t, i, i)
        # Those which compare the table with its programs. Those which run the programs are named by the rows.
        name = path.rsplit("/", 1)[1][:-4]
        whole = re.compile(rf'["/]{re.escape(name)}{"(?:.tsv)?" if "-" in name else ".tsv"}"')
        run = {t.split("::")[-1].split("[")[0].split(" ")[0] for _, tests in now.values() for t in tests}
        for root in self.tree.roots:
            for test in self.tree.tests_using(root, lambda i: whole.search(i.text), name):
                if test.name not in run:
                    self.test(root, test, path)

    def page(self, path):
        self.others.setdefault(f"{CARGO} {DOCUMENTS}", []).append(path)
        # The tests which read this page: they run its examples.
        name = re.sub(r"^docs/(zh/|ja/)?", "", path)
        if path.startswith("docs/") and "/" in name:
            self.reading(lambda i: name in i.text, path, name)

    def reading(self, start, why, text):
        found = 0
        for root in self.tree.roots:
            for test in self.tree.tests_using(root, start, text):
                self.test(root, test, why)
                found += 1
        return found

    def rust_test(self, path):
        if path not in self.tree.files:
            return
        names, is_outside = self.tree.rust_of(path).reached(self.lines(path))
        roots = [root for root, files in self.tree.binaries().items() if path in files]
        for root in roots:
            tests = self.tree.tests_using(root, lambda i: i.path == path and i.name in names)
            if is_outside:
                self.whole[package(root), root.rsplit("/", 1)[1][:-3]].append(f"{path}, outside of its functions")
            for test in tests:
                self.test(root, test, path)
            if path == root:
                ways = [t.name for t in tests if t.path == path and self.has_program(root, t)]
                self.ways.update({f"{path}::{t}": path for t in ways})
        if not roots:
            self.unknown.append(path)

    def has_program(self, root, test):
        """Whether three_ways finds a program in the test: it does not follow the methods of an `impl` (three_ways/corpus.rs), and a
        selection for which it finds nothing fails."""
        items, seen, todo = defaultdict(list), set(), [test]
        for f in self.tree.binaries()[root]:
            for i in self.tree.rust_of(f).items:
                if not i.is_method:
                    items[i.name].append(i)
        while todo:
            i = todo.pop()
            if id(i) not in seen:
                seen.add(id(i))
                if "PROGRAM-ID" in i.text.upper():
                    return True
                todo += [u for name in i.uses for u in items[name] if not u.is_test]
        return False

    def data(self, path):
        folder, name = path.rsplit("/", 1)
        stem = name.split(".")[0]
        if folder.endswith("/tests/three_ways"):
            return self.list_of_three_ways(path, name)
        if name.endswith("_cases.txt"):
            before, now = blocks(self.old(path)), blocks(self.tree.read(path))
            ids = [i for i in now if i and before.get(i) != now[i]]
            if before.get("", "") == now[""] or not before[""]:
                return self.of_file(path, name, ids)
            return self.of_file(path, name, ())  # the head is of all cases
        if name.endswith("_cases.json"):
            before, now = blocks_of_json(self.old(path)), blocks_of_json(self.tree.read(path))
            ids = [i for i in now if before.get(i) != now[i]]
            # Only the test of the table knows its ids; others take programs of it for something else.
            return None if self.of_file(path, name, lambda root: ids if root.endswith(f"/{stem}.rs") else ()) else self.unknown.append(path)
        if name.endswith(".cbl") and self.is_compared(path):
            self.ways[path] = path
        if folder.endswith("/tests/oracle-statements") and self.statement(folder, stem.removesuffix("-after"), path):
            return None
        if self.of_file(path, name, [stem]) or stem != name and self.of_file(path, stem, [stem]):
            return None
        return self.unknown.append(path)

    def statement(self, folder, name, why):
        """A program of design/cases/procobol-statements.tsv, which the tests find by its row; whether there is one."""
        if f"{folder}/{name}.cbl" not in self.tree.files:
            return False
        if f"{folder}/{name}.why" in self.tree.files:
            of = {"every_row_has_its_program_and_expectation": (), "programs_which_are_refused": [name]}
        else:
            of = {"every_row_has_its_program_and_expectation": (), "check_flow_and_uses_take_the_programs_which_run": [name], "statements_of_pro_cobol": [name]}
        found = 0
        for root in self.tree.roots:
            if root.endswith(("/procobol_statements.rs", "/oracle.rs")):
                for test in self.tree.tests(root):
                    if test.name in of:
                        self.test(root, test, why, of[test.name])
                        found += 1
        return found == len(of)

    def of_file(self, path, name, ids):
        """The tests which name a file, and those which read the folder it is in; whether there is one. `ids`: the changed cases, or what
        gives those for a file of tests."""
        ids_of = ids if callable(ids) else lambda _: ids
        quoted = re.compile(rf'["/]{re.escape(name)}(?=["/\\.#])')
        if name.endswith("_cases.txt"):  # some tests name it without `.txt`
            name = name[:-4]
            quoted = re.compile(rf'["/]{name}(?:\.txt)?(?=["/\\#])')
        found, folder = 0, path
        for root in self.tree.roots:
            for test in self.tree.tests_using(root, lambda i: quoted.search(i.text), name) if package(root) in (package(path), "cobaltite-java") else []:
                self.test(root, test, path, ids_of(root))
                found += 1
        if name.endswith("_cases"):
            return found
        # Nearest folder first: tests which take all that is in it.
        while not (folder := folder.rsplit("/", 1)[0]).endswith("/tests"):
            of = folder.rsplit("/", 1)[1]
            # As a part of a path which ends there or goes on with a name put in: `"compile"` alone is the command.
            last = re.compile(rf'(?:/|join\(")({re.escape(of)})(?="|/"|/\{{)|"{re.escape(of)}/(?="|\{{)')
            here = 0
            for root in self.tree.roots:
                if package(root) != package(path) or not any(of in self.tree.read(f) for f in self.tree.binaries()[root]):
                    continue
                items = [i for f in self.tree.binaries()[root] for i in self.tree.rust_of(f).items]
                constants = {i.name for i in items if last.search(i.text) and "(" not in i.text.split("=")[0]}
                walks = lambda i: "read_dir" in i.uses and (last.search(i.text) or i.uses & constants)
                for test in self.tree.tests_using(root, walks) or (self.tree.tests_using(root, lambda i: last.search(i.text)) if not found else []):
                    self.test(root, test, path, ids_of(root))
                    here += 1
            if here:
                return found + here
        return found

    def list_of_three_ways(self, path, name):
        """The programs of the lines which came, went or changed. The lines of the other lists are for messages, not for programs."""
        if name != "differences.tsv":
            return self.notes.append(f"{path}: its lines name no programs, so name the ones they are for in COBALTITE_THREE_WAYS; the run of all programs judges the list")
        before, now = (set(text.splitlines()) for text in (self.old(path), self.tree.read(path)))
        for line in sorted(before ^ now):
            program = "" if line.startswith("#") else (line.split("\t") + [""])[1]
            if program:
                # A comma parts the names in the variable.
                self.ways[program if "," not in program else program.split(",")[0] + "*"] = path
        return None

    def is_compared(self, path):
        """Whether three_ways takes the program, as `in_files` there: no more files, no options but the dialect."""
        stem = path[:-4]
        beside = [f for f in self.tree.files if f.startswith(stem + ".") and f != path]
        options = self.tree.read(stem + ".args").split()
        return all(f.endswith((".args", ".shows", ".in")) for f in beside) and (not options or len(options) == 2 and options[0] == "--dialect")

    def source(self, path):
        crate, tests = package(path), self.sources.tests(path)
        if path.endswith(".rs") and path in self.tree.files:
            rust, lines = self.tree.rust_of(path), self.lines(path)
            code = [n for n in lines if n < len(rust.lines) and rust.code[rust.lines[n]:].split("\n", 1)[0].strip()]
            if not code:
                return self.notes.append(f"{path}: only comments changed, no test")
            units = [i for i in rust.items if i.is_test]
            module = "::".join(p for p in re.sub(r"^[^/]+/[^/]+/(src-tauri/)?src/", "", path)[:-3].split("/") if p not in ("lib", "mod", "main"))
            if units:
                self.some[crate, "--lib"].setdefault(module + "::" if module else "tests::", []).append(path)
                begin = min(i.start for i in units)
                inner = max((m.start() for m in re.finditer(r"#\[cfg\(test\)\]", rust.bare[:begin])), default=begin)
                if all(rust.lines[n] >= inner for n in code):
                    return None
        if path.endswith(".kg") or crate == "cobaltite-core":
            why = f"{path}: grammar or core"
            self.crates["cobaltite-semantics"].append(why)
            self.crates["cobaltite-interp"].append(why)
            self.others.setdefault(GOLDEN, []).append(why)
        if tests is None:
            return self.unknown.append(f"{path} has no line in {TABLE}: add one")
        for t in tests:
            of, _, name = t.partition(":")
            if of == "oracle":
                self.databases[name].append(path)
            elif name:
                self.whole[f"cobaltite-{of}", name].append(path)
            else:
                self.crates[f"cobaltite-{of}"].append(path)
        return None

    # -- told

    def commands(self):
        for crate, why in self.crates.items():
            yield f"{CARGO} -p {crate}", short(why)
        targets = defaultdict(list)
        documents = ["docs_contents", "manual_pages", "design_cases"] if any(DOCUMENTS in c for c in self.others) else []
        whole = {k: list(w) for k, w in self.whole.items()}
        for root in self.tree.roots:  # all tests of a file, named one by one
            key = package(root), root.rsplit("/", 1)[1][:-3]
            if key in self.some and len(self.some[key]) == len({t.name for t in self.tree.tests(root)}) > 1:
                whole.setdefault(key, []).extend(w for why in self.some[key].values() for w in why)
        for (crate, target), why in whole.items():
            if crate not in self.crates and not (crate == "cobaltite-rules" and target in documents):
                targets[crate].append((target, why))
        for crate, all_ in targets.items():
            by_features = defaultdict(list)
            for target, why in all_:
                by_features[self.features(crate, target)].append((target, why))
            for features, some in by_features.items():
                yield f"{CARGO} -p {crate}{features} " + " ".join(f"--test {t}" for t, _ in some), short([w for _, why in some for w in why])
        is_whole = lambda crate, target: crate in self.crates or (crate, target) in whole or crate == "cobaltite-rules" and target in documents
        for (crate, target), tests in self.some.items():
            if not is_whole(crate, target):
                where = target if target == "--lib" else f"--test {target}"
                yield f"{CARGO} -p {crate}{self.features(crate, target)} {where} -- {' '.join(tests)}", short([w for why in tests.values() for w in why])
        for (crate, target, test), ids in self.cases.items():
            if not is_whole(crate, target) and test not in self.some.get((crate, target), {}):
                yield f"COBALTITE_CASES={','.join(ids)} {CARGO} -p {crate}{self.features(crate, target)} --test {target} -- {test}", f"{len(ids)} changed cases"
        for command, why in self.others.items():
            yield command, short(why)
        if self.ways:
            yield f"COBALTITE_THREE_WAYS={shlex.quote(','.join(self.ways))} {CARGO} -p cobaltite-cli --test three_ways -- three_ways", "the programs which changed, or whose lines did"
        for test, why in self.databases.items():
            only = f"COBALTITE_STATEMENTS={os.path.commonprefix(sorted(self.statements))} " if self.statements and test == "statements_of_pro_cobol" else ""
            yield f"{only}COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh {test}", f"needs a database: {short(why)}"

    def plan(self):
        """(crate, target or *, ids or -, functions) of all which cargo test runs without a database, and what is left out."""
        out = [(crate, "*", "-", "") for crate in self.crates] + [(crate, target, "-", "") for crate, target in self.whole]
        is_whole = lambda crate, target: crate in self.crates or (crate, target) in self.whole
        out += [(c, t, "-", " ".join(tests)) for (c, t), tests in self.some.items() if not is_whole(c, t)]
        out += [(c, t, ",".join(ids), test) for (c, t, test), ids in self.cases.items() if not is_whole(c, t) and test not in self.some.get((c, t), {})]
        left = [f"{name}: needs a database" for name in self.databases] + [f"{c}: left to the full test" for c in self.others if "golden" in c]
        left += ["three_ways: left to the full test"] if self.ways or any(o[1] == "three_ways" for o in out) else []
        return sorted(o for o in out if o[1] != "three_ways"), left

    def features(self, crate, target):
        """The option for a file of tests which is empty without a feature: cargo runs none of its tests then, and says ok."""
        for root in self.tree.roots:
            if (package(root), root.rsplit("/", 1)[1][:-3]) == (crate, target):
                found = re.search(r'^#!\[cfg\(feature = "([\w-]+)"\)\]', self.tree.read(root), re.M)
                return f" --features {found[1]}" if found else ""
        return ""

    def told(self):
        out = [f"{len(self.files)} files differ from {self.base[:9]}"]
        out += [f"surface {sid} ({'; '.join(consumers)}): {path}" for sid, path, consumers in self.surface_lines]
        commands = list(self.commands())
        slower = speed.touched(self.files, self.speed)
        if slower:
            commands.append((f"tools/dev/speed.sh {shlex.quote(os.getcwd())}", f"{short(slower)}: the last commit, on a machine of the pool"))
        out += [line for command, why in commands for line in ("", command, f"    # {why}")] or ([] if self.unknown else ["", "Nothing to run."])
        for title, all_ in (("Notes:", self.notes), ("No rule for these, decide yourself:", self.unknown)):
            if all_:
                out += ["", title, *(f"    {n}" for n in OrderedDict.fromkeys(all_))]
        return "\n".join(out)


def unread_tables(tree):
    """The files of cases which no test function names, in full or without `.txt`: a change of one would name no test."""
    texts = {root: "\n".join(tree.read(f) for f in files) for root, files in tree.binaries().items()}
    for path in sorted(f for f in tree.files if re.fullmatch(r"(crates|apps)/[^/]+/tests/\w+_cases\.txt", f)):
        name = path.rsplit("/", 1)[1][:-4]
        roots = [r for r, text in texts.items() if name in text and package(r) == package(path)]
        found = re.compile(rf'["/]{name}(?:\.txt)?"')
        if not any(tree.tests_using(r, lambda i: found.search(i.text), name) for r in roots):
            yield f"{path}: no test names it, so a change of its cases names no test"


def main(args):
    if args[:1] in (["-h"], ["--help"]) or len(args) > 2:
        sys.exit(__doc__)
    os.chdir(git("rev-parse", "--show-toplevel").strip())
    if args == ["--check"]:
        wrong = faults(Tree())
        print("\n".join(wrong) or "every source file has its tests")
        sys.exit(bool(wrong))
    if args[:1] == ["--plan"]:
        plan, left = Needed(args[1] if len(args) > 1 else "main", None).look().plan()
        print(*("\t".join(p) for p in plan), *(f"# {line}" for line in left), sep="\n")
        return
    needed = Needed(args[0] if args else "main", args[1] if len(args) > 1 else None).look()
    print(needed.told())
    sys.exit(1 if needed.unknown else 0)


if __name__ == "__main__":
    main(sys.argv[1:])
