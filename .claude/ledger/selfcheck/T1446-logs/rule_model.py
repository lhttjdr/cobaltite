#!/usr/bin/env python3
"""T1446-1 rule model: the mapping rules of design/tests-for.md, run against every TSF case and every matrix row.

Rules modelled (all from design/tests-for.md):
  A. reading design/interfaces.tsv (the contract of design/interfaces.md, 'Reading by tests-for.py' 1-5)
  B. selectors -> commands (test:, three_ways:, docs, golden:full, script:, oracle:, tables)
  C. a change is the union of tools/dev/tests-for.tsv rows and every matched surface row
  D. precheck plan: existing crates/cases + mapped extras, deduped, skips named not run
  E. the three-way/reads tables check (precheck.py tables)
  F. docs pages -> the tests which read the page (the zh/ja block-parity tests) + docs
"""
import fnmatch
import os
import re
import subprocess
import sys

ROOT = "/home/demo/Workspaces/koopa-rs"
FILES = set(subprocess.run(["git", "-C", ROOT, "ls-files"], capture_output=True, text=True, check=True).stdout.split())
CONSUMERS = {"parser", "semantics", "ir", "run", "compiled", "java", "check", "lint", "graph", "format", "rules",
             "runtime", "description", "cli", "lsp", "gui", "project", "plsql", "mcs", "docs", "tests", "tooling", "design"}
DOCUMENTS = "cargo test --locked --no-fail-fast -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases"
GOLDEN = "COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden"
FULL_THREE_WAYS = "COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- three_ways"
TABLES = "python3 tools/dev/precheck.py tables"
RULES_PY = {"tools/dev/tests_for_test.py", "tools/dev/precheck_test.py", "tools/dev/ways_test.py",
            "tools/dev/join_check_test.py", "tools/dev/branch_check_test.py", TABLES}
RULES_TESTS = {("cobaltite-rules", t) for t in ("dialect_questions", "docs_contents", "manual_pages", "unspecified",
                                                "old_names", "design_cases", "every_form")}

# ---------- A. paths and the table of surfaces ----------


def entry_matches(entry, path):
    if "*" in entry or "?" in entry:
        rx, at = [], 0
        for m in re.finditer(r"\*\*/|\*\*|\*|\?", entry):
            rx.append(re.escape(entry[at:m.start()]))
            rx.append({ "**/": r"(?:.*/)?", "**": r".*", "*": r"[^/]*", "?": r"[^/]" }[m[0]])
            at = m.end()
        rx.append(re.escape(entry[at:]))
        return re.fullmatch("".join(rx), path) is not None
    return path == entry or path.startswith(entry + "/")


def path_matches(entry, path):
    return entry_matches(entry.rstrip("/"), path)


def case_ids(files):
    ids = set()
    for f in files:
        if f.endswith("_cases.txt"):
            text = open(os.path.join(ROOT, f), encoding="utf-8", errors="replace").read() if os.path.exists(os.path.join(ROOT, f)) else ""
            ids |= {m.group(1).lower() for m in re.finditer(r"^=== (\S+)", text, re.M)}
    return ids


CASEIDS = None


def test_file_of(name, files):
    """A test file whose basename is `name` (`.rs`): crates/*/tests/<name> or apps/*/tests/<name>."""
    return [f for f in files if re.fullmatch(r"(crates|apps)/[^/]+/tests/(?:.+/)?%s" % re.escape(name), f)]


def has_fn(path, fn, files, text_of=None):
    if not fn:
        return True
    if fn.endswith("*"):
        fn = fn[:-1]
        return any(m.group(1).startswith(fn) for m in re.finditer(r"\bfn\s+(\w+)", text_of(path) if text_of else open(os.path.join(ROOT, path), encoding="utf-8", errors="replace").read()))
    text = text_of(path) if text_of else open(os.path.join(ROOT, path), encoding="utf-8", errors="replace").read()
    return f"fn {fn}(" in text


def check_selector(s, files, text_of=None):
    """(fault or None) of one required selector."""
    global CASEIDS
    if s in ("docs", "golden:full", "tables"):
        return None
    if s.startswith("test:"):
        rest = s[5:]
        left, _, fn = rest.partition("::")
        parts = left.split(":")
        crate = "cobaltite-" + parts[0]
        if not any(f in files for f in (f"crates/{crate}/Cargo.toml", f"apps/{crate}/Cargo.toml")):
            return f"names no crate {crate}"
        if len(parts) == 1:
            return None
        target = parts[1]
        roots = [f for f in files if re.fullmatch(r"(crates|apps)/%s/tests/%s(?:\.rs|/main\.rs)" % (re.escape(crate), re.escape(target)), f)]
        if not roots:
            return f"names no test target {target} in {crate}"
        if not fn:
            return None
        if not has_fn(roots[0], fn.split("[")[0], files, text_of):
            return f"names no test {fn} in {roots[0]}"
        return None
    if s.startswith("three_ways:"):
        names = s[len("three_ways:"):]
        if not names:
            return "names no three_ways name (empty)"
        for name in names.split(","):
            if name == "*":
                continue
            if name.startswith("generated::"):
                continue
            if name.endswith(".rs") or ".rs::" in name:
                base, _, test = name.partition("::")
                found = test_file_of(base, files)
                if not found:
                    return f"names no three_ways name {name}: no test file {base}"
                if test and not has_fn(found[0], test.split("#")[0], files, text_of):
                    return f"names no three_ways name {name}: no test {test}"
                continue
            if name.endswith(".cbl"):
                if not any(f.endswith("/" + name) for f in files):
                    return f"names no three_ways name {name}: no file"
                continue
            if name.endswith(".txt"):
                if not any(f.endswith("/tests/" + name) for f in files):
                    return f"names no three_ways name {name}: no cases file"
                continue
            if CASEIDS is None:
                CASEIDS = case_ids(files)
            if name.lower() in CASEIDS or any(f.startswith("design/cases/") and name.upper() in open(os.path.join(ROOT, f), encoding="utf-8", errors="replace").read().upper() for f in files if f.endswith(".tsv")):
                continue
            # any other text is a valid selection name (three_ways 1.0: Text)
        return None
    if s.startswith("script:"):
        p = s[len("script:"):]
        if p in files:
            return None
        return f"names no script {p}"
    if s.startswith("oracle:"):
        fn = s[len("oracle:"):]
        text = text_of("apps/cobaltite-cli/tests/oracle.rs") if text_of else open(os.path.join(ROOT, "apps/cobaltite-cli/tests/oracle.rs"), encoding="utf-8", errors="replace").read()
        return None if f"fn {fn}(" in text else f"names no oracle test {fn}"
    return f"is not a selector: {s}"


def parse_surfaces(text, files, text_of=None):
    """(rows, faults) of design/interfaces.tsv (T1447 columns: surface, paths, contract, consumers, required, evidence)."""
    if text is None:
        return [], []
    rows, faults, seen = [], [], {}
    lines = text.replace("\r", "").split("\n")
    if not lines or lines[0].split("\t") != ["surface", "paths", "contract", "consumers", "required", "evidence"]:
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
        if not re.fullmatch(r"[a-z0-9_]+(\.[a-z0-9_]+)+", surface):
            faults.append(f"design/interfaces.tsv:{n}: surface {surface} is not lowercase dotted")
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
            why = check_selector(s, files, text_of)
            if why:
                faults.append(f"design/interfaces.tsv:{n}: surface {surface}: required {s} {why}")
        elist = [e.strip() for e in evidence.split(";") if e.strip()]
        for e in elist:
            e = e.rstrip("/")
            if not (e in files or any(f.startswith(e + "/") for f in files)):
                faults.append(f"design/interfaces.tsv:{n}: surface {surface}: evidence {e} is not a file or a non-empty directory in the tree")
        rows.append({"surface": surface, "paths": plist, "consumers": [c.strip() for c in consumers.split(";") if c.strip()],
                     "required": selist, "evidence": elist, "line": n})
    return rows, faults


def touched_faults(design_pages, rows):
    """design/*.md 'Interfaces touched' blocks naming a surface id not in the table."""
    known = {r["surface"] for r in rows}
    out = []
    for name, text in sorted(design_pages.items()):
        inside = False
        for n, line in enumerate(text.splitlines(), 1):
            if re.match(r"^#+\s.*Interfaces touched", line) or line.strip().startswith("Interfaces touched:"):
                inside = True
                rest = line.split("Interfaces touched:", 1)[1] if "Interfaces touched:" in line else ""
                for m in re.finditer(r"`([a-z0-9_]+(?:\.[a-z0-9_]+)+)`", rest):
                    if m.group(1) not in known:
                        out.append(f"design/{name}:{n}: Interfaces touched names surface {m.group(1)}, which the table does not have")
                continue
            if inside:
                if not line.strip() or line.startswith("#"):
                    if line.startswith("#"):
                        inside = False
                    continue
                for m in re.finditer(r"`([a-z0-9_]+(?:\.[a-z0-9_]+)+)`", line):
                    if m.group(1) not in known:
                        out.append(f"design/{name}:{n}: Interfaces touched names surface {m.group(1)}, which the table does not have")
    return list(dict.fromkeys(out))


# ---------- B. selectors -> commands ----------


class Needed:
    def __init__(self):
        self.crates, self.whole, self.some, self.others, self.ways, self.databases, self.cases = {}, {}, {}, {}, {}, {}, {}
        self.notes = []
        self.surfaces = []  # (surface, path, consumers)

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
            need.add("others", None, FULL_THREE_WAYS, why)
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
    """All matched surfaces for the changed paths, unioned."""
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


# ---------- C. precheck plan (crates/cases + mapped extra, deduped, skips) ----------


def precheck_plan(crates_plan, cases_plan, need):
    """Lines (kind, env, crate, a, b, c) as precheck.py mapped prints them (design/tests-for.md, 'The mapped plan'):
    cargo: a = cargo options after `-p <crate>` (`-` none); case: a = ids, b = target, c = test function; python: a = command;
    skip: a = the reason it is not run. cargo-env carries env = VAR=value."""
    out = []
    crates_whole = {c for c in need.crates}
    for crate, opts in crates_plan:
        if crate in crates_whole:
            continue  # the whole crate below runs these
        out.append(("cargo", "-", crate, " ".join(opts) or "-", "-", "-"))
    for crate in need.crates:
        out.append(("cargo", "-", crate, "-", "-", "-"))  # whole crate: no options
    whole = {k for k in need.whole if k[0] not in crates_whole}
    for crate, target in sorted(whole):
        if (crate, target) in RULES_TESTS:
            continue
        if any(c == crate and target in o for c, o in crates_plan if isinstance(o, str) and ("--test " + target) in o):
            continue
        if any(c == crate and t == target and ids == "-" for ids, c, t, names in cases_plan):
            continue
        out.append(("cargo", "-", crate, f"--test {target}", "-", "-"))
    case_keys = {(c, t) for _, c, t, _ in cases_plan}
    for ids, c, t, n in cases_plan:
        out.append(("case", "-", c, ids, t, n))
    for (crate, target), fns in need.some.items():
        if (crate, target) in whole or crate in crates_whole or (crate, target) in RULES_TESTS:
            continue
        if ((crate, target) in case_keys and any(n == "-" for ids, c, t, n in cases_plan if (c, t) == (crate, target))):
            continue
        already = {n for ids, c, t, n in cases_plan if c == crate and t == target for n in n.split()}
        left = [f for f in fns if f not in already]
        if not left:
            continue
        out.append(("cargo", "-", crate, f"--test {target} -- {' '.join(left)}", "-", "-"))
    for cmd in need.others:
        if cmd == DOCUMENTS:
            continue  # rules step runs docs_contents, manual_pages, design_cases
        if cmd == GOLDEN or "golden" in cmd:
            out.append(("skip", "-", "-", "golden:full left to the full test of the batch", "-", "-"))
            continue
        if cmd == FULL_THREE_WAYS:
            out.append(("skip", "-", "-", "three_ways: whole run left to the full test of the batch", "-", "-"))
            continue
        if cmd.startswith("python3 "):
            if cmd == TABLES or cmd in ("python3 tools/dev/tests_for_test.py",) or cmd in {f"python3 {p}" for p in RULES_PY}:
                continue  # rules step runs it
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


# ---------- E. tables check (precheck.py tables) ----------


def tables_faults(tables):
    """tables: name -> text for the three_ways tables and reads/not-lowered.tsv."""
    out = []
    def rows(name):
        text = tables.get(name, "")
        res = []
        for n, line in enumerate(text.replace("\r", "").split("\n"), 1):
            if not line or line.startswith("#"):
                continue
            if n == 1 and line.split("\t")[0] in ("program", "way", "what differs"):
                continue
            res.append((n, line.split("\t")))
        return res
    seen = {}
    for name, ways, cols, count_col in (("apps/cobaltite-cli/tests/three_ways/not_yet.tsv", ("compiled", "java"), (3, 4), True),
                                        ("apps/cobaltite-cli/tests/three_ways/messages.tsv", ("compiled", "java"), (4,), False)):
        for n, c in rows(name):
            if len(c) not in cols:
                out.append(f"{name}:{n}: {len(c)} columns, not {' or '.join(map(str, cols))}")
                continue
            if any(not x for x in c):
                out.append(f"{name}:{n}: a cell is empty")
            way = re.sub(r" \(not MF\)$", "", c[0]) if name.endswith("messages.tsv") else c[0]
            if way not in ways or (name.endswith("messages.tsv") and c[0] != way and not c[0].endswith(" (not MF)")):
                out.append(f"{name}:{n}: way {c[0]!r} is not compiled or java" + (" (with (not MF))" if name.endswith("messages.tsv") else ""))
            if count_col and len(c) == 4 and not re.fullmatch(r"[1-9][0-9]*", c[3]):
                out.append(f"{name}:{n}: the count {c[3]!r} is not a positive whole number")
            key = (name, tuple(c))
            if key in seen:
                out.append(f"{name}:{n}: the row is there twice (at {seen[key]})")
            seen[key] = n
    import_cases = CASEIDS if CASEIDS is not None else set()
    for n, c in rows("apps/cobaltite-cli/tests/three_ways/differences.tsv"):
        if len(c) != 3:
            out.append(f"apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: {len(c)} columns, not 3")
            continue
        if any(not x for x in c):
            out.append(f"apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: a cell is empty")
            continue
        prog = c[1]
        if prog.startswith("generated::"):
            pass
        else:
            if "#" not in prog or not re.fullmatch(r"[0-9a-f]{8}", prog.rsplit("#", 1)[1]):
                out.append(f"apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: the program {prog} is not generated::… or path::test#hash")
            else:
                place = prog.rsplit("#", 1)[0]
                path, _, test = place.partition("::")
                if path not in FILES:
                    out.append(f"apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: the program {prog} is in no test: {path} does not exist")
                elif test and not has_fn(path, test, FILES):
                    out.append(f"apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: the program {prog} is in no test: {path} has no test {test}")
        key = ("apps/cobaltite-cli/tests/three_ways/differences.tsv", tuple(c))
        if key in seen:
            out.append(f"apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: the row is there twice (at {seen[key]})")
        seen[key] = n
    for n, c in rows("apps/cobaltite-cli/tests/reads/not-lowered.tsv"):
        if len(c) != 2:
            out.append(f"apps/cobaltite-cli/tests/reads/not-lowered.tsv:{n}: {len(c)} columns, not 2")
            continue
        if any(not x for x in c):
            out.append(f"apps/cobaltite-cli/tests/reads/not-lowered.tsv:{n}: a cell is empty")
        kind, _, name = c[0].partition("/")
        if "/" not in c[0] or not (
            (kind in ("gc", "ibm", "mf", "mf-inside", "rm") and any(f.startswith(f"apps/cobaltite-cli/tests/graph/cases/{kind}/src/{name}") for f in FILES))
            or any(f.endswith(f"/tests/compile/{c[0]}.cbl") or f.endswith(f"/tests/flow/programs/{c[0]}.cbl") for f in FILES)):
            out.append(f"apps/cobaltite-cli/tests/reads/not-lowered.tsv:{n}: the program {c[0]} is in no tests/compile, tests/flow/programs or tests/graph/cases folder")
    return out


# ---------- F. docs pages ----------


def page_mapping(path, test_sources):
    """(tests which read the page: [(crate, target, fn)], docs command) -- as page() of tests-for.py does today."""
    out = []
    name = re.sub(r"^docs/(zh/|ja/)?", "", path)
    if path.startswith("docs/") and "/" in name:
        for (crate, target, fn), text in sorted(test_sources.items()):
            if name in text:
                out.append((crate, target, fn))
    return out, DOCUMENTS


# ---------- fixtures ----------

def real_rows_with_overrides():
    """The committed design/interfaces.tsv, with the row edits T1446 requires of T1447-2 (design/tests-for.md, 'Rows the mapping needs')."""
    text = open(os.path.join(ROOT, "design/interfaces.tsv"), encoding="utf-8").read()
    rows, faults = parse_surfaces(text, FILES)
    assert not faults, faults[:3]
    by = {r["surface"]: r for r in rows}
    over = {
        "java.translator": "three_ways:compile.rs,programs.rs,micro_focus.rs,library_routines_java.rs,arithmetic_cases.txt,strings_cases.txt,control_cases.txt,table_cases.txt",
        "java.runtime": "three_ways:compile.rs,arithmetic_cases.txt,strings_cases.txt,table_cases.txt,directive_cases.txt,java_names.rs",
        "java.areas": "three_ways:compile.rs,pointers.rs,files_and_calls.rs,starting_values.rs",
        "ir.model": "three_ways:compile.rs,programs.rs,graph_cases.rs",
        "ir.place.size": "three_ways:compile.rs,programs.rs,files_and_calls.rs,starting_values.rs,with_data.rs",
    }
    for sid, three in over.items():
        by[sid]["required"] = [three if s.startswith("three_ways:") else s for s in by[sid]["required"]]
    for sid in ("ir.model", "ir.lower.recursion"):
        if "test:cli:reads" not in by[sid]["required"]:
            by[sid]["required"].append("test:cli:reads")
    by["messages.uca"]["required"] += ["three_ways:unspecified.rs,policy_of_file.rs,input.rs,compile.rs", "tables"]
    by["messages.three_ways"]["required"].append("tables")
    by["messages.not_lowered"]["required"].append("tables")
    by["messages.cli"] = {
        "surface": "messages.cli", "consumers": ["cli", "run", "compiled", "java", "docs", "tests"],
        "paths": ["apps/cobaltite-cli/src/run.rs", "apps/cobaltite-cli/src/compile.rs", "apps/cobaltite-cli/src/java.rs",
                  "apps/cobaltite-cli/src/refusals.rs", "apps/cobaltite-cli/src/unspecified.rs", "apps/cobaltite-cli/src/lint.rs",
                  "apps/cobaltite-cli/src/lib.rs", "apps/cobaltite-cli/src/main.rs"],
        "required": ["test:cli:input", "test:cli:with_data", "test:cli:settings", "test:cli:unspecified", "test:cli:policy_of_file",
                     "tables", "three_ways:compile.rs,with_data.rs,unspecified.rs,policy_of_file.rs,input.rs", "docs"],
        "evidence": ["docs/using/"],
    }
    return list(by.values())


def text_of_map(paths):
    out = {}
    for p in paths:
        full = os.path.join(ROOT, p)
        if os.path.exists(full):
            out[p] = open(full, encoding="utf-8", errors="replace").read()
    return out


# ---------- scenarios / checks ----------

PASS, FAIL = [], []


def check(cid, name, got, want, ok=None):
    good = (got == want) if ok is None else ok
    (PASS if good else FAIL).append(cid)
    print(("MODEL PASS  " if good else "MODEL FAIL  ") + f"{cid} {name}" + ("" if good else f"  got={got!r} want={want!r}"))


def main(models=None):
    rows = real_rows_with_overrides()
    by = {r["surface"]: r for r in rows}
    # TSF-001..006: loading and matching
    text = "surface\tpaths\tcontract\tconsumers\trequired\tevidence\n" + "\n".join(f"{r['surface']}\t{'; '.join(r['paths'])}\tcontract\t{'; '.join(r['consumers'])}\t{'; '.join(r['required'])}\t{'; '.join(r['evidence'])}" for r in rows) + "\n"
    rr, ff = parse_surfaces(text, FILES)
    check("TSF-001", "loads header, skips # and blank lines", (len(rr), ff), (len(rows), []))
    check("TSF-002", "exact path matches its row", [r["surface"] for r in rows if any(path_matches(p, "crates/cobaltite-ir/src/undefined.rs") for p in r["paths"])], ["ir.undefined"])
    check("TSF-003", "directory prefix matches inside, not the same-named sibling", (any(path_matches("crates/cobaltite-grammars/src", "crates/cobaltite-grammars/src/base.rs") for r in rows),
          any(path_matches("crates/cobaltite-grammars/src", "crates/cobaltite-grammars/srcX/a.rs") for r in rows)), (True, False))
    check("TSF-004", "one * is one segment", (entry_matches("crates/*/src/*.rs", "crates/a/src/x.rs"), entry_matches("crates/*/src/*.rs", "crates/a/b/src/x.rs")), (True, False))
    check("TSF-005", "** is across segments", (entry_matches("crates/**/x.rs", "crates/a/b/x.rs"), entry_matches("crates/**/x.rs", "crates/x.rs")), (True, True))
    need = map_change(["crates/cobaltite-ir/src/undefined.rs", "crates/cobaltite-ir/src/lower.rs"], rows)
    check("TSF-006", "two surfaces match; reasons name each surface and path",
          ({"ir.undefined", "ir.model", "ir.lower.recursion"} <= {s for s, _, _ in need.surfaces},
           all(any(s.startswith("surface ir.model:") for s in v) for v in need.whole.values() if any("ir.model" in x for x in v))),
          (True, True))
    # TSF-007..017 selectors
    n = Needed(); add_selector(n, by["grammar.cobol"], "x", "test:grammars")
    check("TSF-007", "test:<crate> is the whole crate", (list(n.crates), n.whole), (["cobaltite-grammars"], {}))
    n = Needed(); add_selector(n, by["parser.diagrams"], "x", "test:parser:diagrams")
    check("TSF-008", "test:<crate>:<target> is the whole test file", list(n.whole), [("cobaltite-parser", "diagrams")])
    n = Needed(); add_selector(n, by["semantics.ids"], "x", "test:cli:json::ids_in_the_docs")
    check("TSF-009", "test:<crate>:<target>::<fn> is the named test", {k: list(v) for k, v in n.some.items()}, {("cobaltite-cli", "json"): ["ids_in_the_docs"]})
    n = Needed(); add_selector(n, by["ir.undefined"], "x", "three_ways:compile.rs,with_data.rs")
    add_selector(n, by["ir.undefined"], "x", "three_ways:file_cases.txt")
    check("TSF-010", "three_ways names merge into one command", (list(n.ways), len(n.others)), (["compile.rs", "with_data.rs", "file_cases.txt"], 0))
    n = Needed(); add_selector(n, by["ir.model"], "x", "three_ways:*")
    check("TSF-011", "three_ways:* is the whole run, left to the batch", (list(n.others), list(n.ways)), ([FULL_THREE_WAYS], []))
    n = Needed(); add_selector(n, by["parser.diagrams"], "x", "docs")
    check("TSF-012", "docs adds the document command", list(n.others), [DOCUMENTS])
    n = Needed(); add_selector(n, by["grammar.cobol"], "x", "golden:full")
    check("TSF-013", "golden:full adds the golden command", list(n.others), [GOLDEN])
    n = Needed(); add_selector(n, by["parser.diagrams"], "x", "script:tools/dev/precheck_test.py")
    check("TSF-014", "script adds python3", list(n.others), ["python3 tools/dev/precheck_test.py"])
    n = Needed(); add_selector(n, by["messages.uca"], "x", "oracle:statements_of_pro_cobol")
    check("TSF-015", "oracle adds a database test", list(n.databases), ["statements_of_pro_cobol"])
    oracle_text = open(os.path.join(ROOT, "apps/cobaltite-cli/tests/oracle.rs"), encoding="utf-8").read()
    real_fn = re.search(r"fn (\w+)\(", oracle_text).group(1)
    n = Needed(); add_selector(n, by["messages.cli"], "x", "tables")
    check("TSF-016", "tables adds the consistency check", list(n.others), [TABLES])
    check("TSF-017", "no interfaces.tsv: no surfaces, no fault", parse_surfaces(None, FILES), ([], []))
    # TSF-018..024: faults
    base = "surface\tpaths\tcontract\tconsumers\trequired\tevidence\n"
    def faults(one):
        return parse_surfaces(base + one + "\n", FILES)[1]
    check("TSF-019", "bad surface id and duplicate", (bool(faults("Bad\tcrates/x/a.rs\tc\tparser\tdocs\tdocs/using/")), any("is not lowercase dotted" in f for f in faults("Bad\tcrates/x/a.rs\tc\tparser\tdocs\tdocs/using/")),
          any("is there twice" in f for f in parse_surfaces(base + "a.b\tcrates/cobaltite-ir/src/undefined.rs\tc\tparser\tdocs\tdocs/using/\na.b\tcrates/cobaltite-ir/src/unknown.rs\tc\tparser\tdocs\tdocs/using/\n", FILES)[1])), (True, True, True))
    check("TSF-020", "bad consumer", any("consumer frobnicator is not one of the consumers" in f for f in faults("a.b\tcrates/cobaltite-ir/src/undefined.rs\tc\tfrobnicator\tdocs\tdocs/using/")), True)
    check("TSF-021", "path matches no file", any("path crates/nope/\u0020matches no file" in f or "path crates/nope/ matches no file" in f for f in faults("a.b\tcrates/nope/\tc\tparser\tdocs\tdocs/using/")), True)
    check("TSF-022", "evidence missing / empty directory", (any("evidence docs/nope.md is not a file" in f for f in faults("a.b\tcrates/cobaltite-ir/src/undefined.rs\tc\tparser\tdocs\tdocs/nope.md")),
          any("evidence crates/nope is not a file" in f for f in faults("a.b\tcrates/cobaltite-ir/src/undefined.rs\tc\tparser\tdocs\tcrates/nope"))), (True, True))
    bad = faults("a.b\tcrates/cobaltite-ir/src/undefined.rs\tc\tparser\tnosuch:cli; test:nosuch:cli; test:cli:nosuch; test:cli:json::no_such_test; script:tools/dev/nope.py; oracle:no_such; three_ways:nosuch.rs\tdocs/using/")
    check("TSF-023", "bad selectors are each named", [len([f for f in bad if w in f]) > 0 for w in ("is not a selector", "names no crate", "names no test target", "names no test", "names no script", "names no oracle test", "names no three_ways name")], [True] * 7)
    tf = touched_faults({"tests-for.md": "## Interfaces touched\n- `tooling.tests_for` (tooling, tests)\n- `nosuch.surface`\n"}, rows)
    check("TSF-024", "Interfaces touched names an id not in the table", tf, ["design/tests-for.md:3: Interfaces touched names surface nosuch.surface, which the table does not have"])
    # TSF-025: told and plan lines
    need2 = map_change(["crates/cobaltite-grammars/kg/Cobol.kg"], rows)
    check("TSF-025", "surface line before commands; plan leaves golden and three_ways to the full test",
          (surface_lines(need2)[0].startswith("surface grammar.cobol (") and len(need2.ways) >= 8,
           any("golden" in c for c in need2.others)), (True, True))
    # TSF-026..038 families against the real rows (with required row edits)
    need = map_change(["crates/cobaltite-grammars/kg/Cobol.kg"], rows)
    check("TSF-026", "Cobol.kg: parser tests, every_form, docs, three_ways selection, golden full",
          (("cobaltite-parser" in need.crates, ("cobaltite-rules", "every_form") in need.whole, DOCUMENTS in need.others, GOLDEN in need.others, len(need.ways) >= 8)), (True, True, True, True, True))
    check("TSF-027", "a *.kg glob row matches any .kg", entry_matches("crates/cobaltite-grammars/kg/*.kg", "crates/cobaltite-grammars/kg/SQL.kg"), True)
    need = map_change(["crates/cobaltite-parser/src/parser.rs"], rows)
    check("TSF-028", "parser source: parser tests incl diagrams, three_ways selection", ("cobaltite-parser" in need.crates, "compile.rs" in need.ways), (True, True))
    need = map_change(["crates/cobaltite-ir/src/undefined.rs"], rows)
    check("TSF-029", "undefined.rs: interp/java tests and concrete three_ways selection", (("cobaltite-interp", "mf_hostfd") in need.whole, "compile.rs" in need.ways, "with_data.rs" in need.ways), (True, True, True))
    need = map_change(["crates/cobaltite-ir/src/playground.rs"], rows)
    check("TSF-018", "a path no suffix row matches adds nothing", (need.surfaces, need.crates, need.ways), ([], {}, {}))
    need = map_change(["crates/cobaltite-java/src/areas.rs"], rows)
    check("TSF-030", "areas.rs: java tests and concrete three_ways selection (no * left)", ("cobaltite-java" in need.crates, "compile.rs" in need.ways, FULL_THREE_WAYS not in need.others), (True, True, True))
    need = map_change(["crates/cobaltite-ir/src/lower.rs"], rows)
    check("TSF-031", "lower.rs: semantics tests, reads, three_ways selection", (("cobaltite-semantics", "forbidden") in need.whole, ("cobaltite-cli", "reads") in need.whole, "compile.rs" in need.ways), (True, True, True))
    need = map_change(["crates/cobaltite-rules/unspecified/calls.toml"], rows)
    check("TSF-032", "rules/unspecified toml: messages.uca tests, tables, three_ways selection", (("cobaltite-java", "unspecified") in need.whole, TABLES in need.others, len(need.ways) > 0), (True, True, True))
    need = map_change(["apps/cobaltite-cli/src/unspecified.rs"], rows)
    check("TSF-033", "cli message source: tests, tables, three_ways selection", (TABLES in need.others, len(need.ways) > 0, ("cobaltite-cli", "unspecified") in need.whole), (True, True, True))
    ts = {("cobaltite-cli", "data_cases", "the_guide_on_other_results"): "docs/using/other-results.md; docs/zh/using/other-results.md; docs/ja/using/other-results.md",
          ("cobaltite-cli", "arithmetic_cases", "the_guide_on_unknown_parameters"): "docs/using/other-results.md"}
    tests, docs = page_mapping("docs/using/other-results.md", ts)
    check("TSF-034", "docs en: reading tests (zh/ja parity) and docs", (tests, docs), ([("cobaltite-cli", "arithmetic_cases", "the_guide_on_unknown_parameters"), ("cobaltite-cli", "data_cases", "the_guide_on_other_results")], DOCUMENTS))
    tests, docs = page_mapping("docs/zh/using/other-results.md", ts)
    check("TSF-035", "docs zh alone: the same reading tests", (tests, docs), (page_mapping("docs/using/other-results.md", ts)[0], DOCUMENTS))
    tests, docs = page_mapping("docs/using/gui-features.md", ts)
    check("TSF-036", "docs page with no reading test: docs only", (tests, docs), ([], DOCUMENTS))
    # TSF-037/038: three_ways tables changes via tests-for list_of_three_ways and the tables selector
    need = map_change(["apps/cobaltite-cli/tests/three_ways/differences.tsv"], rows)
    check("TSF-037", "differences.tsv row: program selected, tables checked", (TABLES in need.others,), (True,))
    need = map_change(["apps/cobaltite-cli/tests/three_ways/messages.tsv"], rows)
    check("TSF-038", "messages.tsv change: tables check from its surface", (TABLES in need.others,), (True,))
    # TSF-039..045: precheck plan
    need = map_change(["crates/cobaltite-parser/src/parser.rs"], rows)
    plan = precheck_plan([("cobaltite-parser", ["--lib"])], [], need)
    cargos = [p for p in plan if p[0] == "cargo"]
    check("TSF-039", "mapped plan: whole parser crate supersedes --lib; every_form/docs skipped as rules step runs them",
          (("cargo", "-", "cobaltite-parser", "-", "-", "-") in cargos, not any(p[2] == "cobaltite-parser" and p[3] == "--lib" for p in cargos),
           not any("every_form" in p[3] or "docs_contents" in p[3] for p in cargos)), (True, True, True))
    need = map_change(["crates/cobaltite-ir/src/lower.rs"], rows)
    plan = precheck_plan([("cobaltite-ir", ["--lib"])], [("-", "cobaltite-cli", "table_cases", "some_fn")], need)
    check("TSF-040", "mapped plan: functions already in cases are not repeated",
          (any(p[0] == "case" and p[2] == "cobaltite-cli" for p in plan), not any(p[0] == "cargo" and "table_cases" in p[3] for p in plan)), (True, True))
    need = map_change(["crates/cobaltite-grammars/kg/Cobol.kg"], rows)
    need.add("databases", "statements_of_pro_cobol", "x", "x")
    plan = precheck_plan([], [], need)
    skips = [p[3] for p in plan if p[0] == "skip"]
    check("TSF-041", "mapped plan: golden, whole three_ways and oracle are skip lines (if present); selection is a cargo-env line",
          (any(p[0] == "cargo-env" and "COBALTITE_THREE_WAYS=" in p[1] for p in plan), any("needs a database" in s for s in skips)), (True, True))
    need = map_change(["docs/using/other-results.md"], rows)
    check("TSF-042", "docs command is run by rules step, not repeated in the mapped plan",
          (DOCUMENTS in need.others, all(p[0] != "cargo" or "docs_contents" not in str(p) for p in precheck_plan([], [], need))), (True, True))
    bad_table = base + "a.b\tcrates/cobaltite-ir/src/undefined.rs\tc\tparser\tnosuch\t docs/using/\n"
    _, bf = parse_surfaces(bad_table, FILES)
    check("TSF-043", "a bad surface row is a text-step fault (nothing in the mapped tests starts before it)", any("is not a selector" in f for f in bf), True)
    plan = precheck_plan([("cobaltite-cli", ["--test", "a_cases"])], [("A-1", "cobaltite-cli", "a_cases", "a_cases")], Needed())
    check("TSF-044", "changed test file and case keep the existing crates/cases plan", plan[0][0] == "cargo" and plan[1][0] == "case", True)
    plan = precheck_plan([("cobaltite-ir", ["--lib"])], [], Needed())
    check("TSF-045", "no surfaces matched: same plan as today", plan, [("cargo", "-", "cobaltite-ir", "--lib", "-", "-")])
    # TSF-046..050 tables
    good = {"apps/cobaltite-cli/tests/three_ways/not_yet.tsv": "# way\tpart\twhy\ncompiled\thas USAGE BIT\tbit items are not compiled\n",
            "apps/cobaltite-cli/tests/three_ways/messages.tsv": "# way\trun\tway\twhy\njava\t(position)\t(position)\tno position\njava (not MF)\ta\tb\twhy\n",
            "apps/cobaltite-cli/tests/three_ways/differences.tsv": "# what\tprogram\tcause\njava out\tapps/cobaltite-cli/tests/input.rs::compiled_for_the_jvm_or_natively#b07462b5\tnot a defect\njava out\tgenerated::MF accept x\tknown\n",
            "apps/cobaltite-cli/tests/reads/not-lowered.tsv": "program\tmessage\ngc/dfl325\tnot supported: START F1 FIRST\n"}
    check("TSF-046", "good tables: no fault", tables_faults(good), [])
    bad = dict(good); bad["apps/cobaltite-cli/tests/three_ways/not_yet.tsv"] = "compiled\tx\ty\njava\t\tz\nweird\ta\tb\ncompiled\tc\td\t0\ncompiled\tc\td\t0\ncompiled\ta\tb\tc\td\n"
    f = tables_faults(bad)
    check("TSF-047", "not_yet faults: columns, empty, way, count, duplicate", [len(f[i:i+1]) for i in range(len(f))] and sum("columns, not 3 or 4" in x for x in f) == 1 and sum("a cell is empty" in x for x in f) >= 1 and sum("way 'weird' is not compiled or java" in x for x in f) == 1 and sum("not a positive whole number" in x for x in f) == 2 and sum("there twice" in x for x in f) == 1, True)
    bad = dict(good); bad["apps/cobaltite-cli/tests/three_ways/messages.tsv"] = "java\tx\ty\njava\t\ty\tz\nweird\ta\tb\tc\njava (not MF)\ta\tb\tc\njava (not MF)\ta\tb\tc\n"
    f = tables_faults(bad)
    check("TSF-048", "messages faults: 4 columns, empty, way, duplicate", (sum("3 columns, not 4" in x for x in f) == 1, sum("a cell is empty" in x for x in f) == 1, sum("way 'weird' is not compiled or java" in x for x in f) == 1, sum("there twice" in x for x in f) == 1), (True, True, True, True))
    bad = dict(good); bad["apps/cobaltite-cli/tests/three_ways/differences.tsv"] = "java out\tnoHash\ta\njava out\tapps/nope.rs::x#deadbeef\ta\njava out\tapps/cobaltite-cli/tests/input.rs::no_such_test#deadbeef\ta\njava out\tgenerated::X\ta\n"
    f = tables_faults(bad)
    check("TSF-049", "differences faults: format, dead path, missing test; generated accepted", (sum("is not generated::… or path::test#hash" in x for x in f) == 1, sum("does not exist" in x for x in f) == 1, sum("has no test no_such_test" in x for x in f) == 1, len(f) == 3), (True, True, True, True))
    bad = dict(good); bad["apps/cobaltite-cli/tests/reads/not-lowered.tsv"] = "program\tmessage\ngc/nosuch\twhy\n"
    f = tables_faults(bad)
    check("TSF-050", "not-lowered dead program fault", len(f) == 1 and "is in no tests/compile" in f[0], True)
    # TSF-051: the table judgement is three_ways.rs itself (existing test); mapping only selects and checks shape
    check("TSF-051", "a difference without a row, or a row whose program ran with no difference, fails three_ways (differences_need_a_line)",
          "fn differences_need_a_line(" in open(os.path.join(ROOT, "apps/cobaltite-cli/tests/three_ways.rs"), encoding="utf-8").read(), True)
    # TSF-052..055: skill, validation, output
    page = open(os.path.join(ROOT, "design/tests-for.md"), encoding="utf-8").read()
    words = ["Public surface", "shared files", "grammar", "lowering", "Java mirror", "messages"]
    check("TSF-052", "design page carries the Public surface checklist text", [w for w in words if w.lower() in page.lower()], words)
    check("TSF-053", "design page carries the Result public surface block", ("Public surface:" in page and "consumers:" in page), True)
    names = ["compile.rs", "arithmetic_cases.txt", "calls-001", "generated::IBM*", "libraries.tsv", "any text"]
    check("TSF-054", "three_ways name forms accepted by check", [check_selector("three_ways:" + n, FILES) for n in names], [None] * len(names))
    check("TSF-055", "reasons name surface and changed path", all("surface " in w and ": " in w for w in [x for v in need2.crates.values() for x in v] + [x for v in need2.some.values() for w in v for x in w]), True)

    # matrix
    matrix_path = os.path.join(ROOT, ".claude/ledger/selfcheck/T1446-matrix.tsv")
    if os.path.exists(matrix_path):
        prints = 0
        rows_m = [l.split("\t") for l in open(matrix_path, encoding="utf-8").read().splitlines() if l and not l.startswith("#")]
        header, body = rows_m[0], rows_m[1:]
        for r in body:
            last = r[-1]
            if last.startswith("none:"):
                continue
            ids = [x for x in re.split(r"[ ,;]+", last) if x.startswith("TSF-")]
            ok = bool(ids) and all(i in PASS or i in FAIL for i in ids) and all(i not in FAIL for i in ids)
            print(("MODEL PASS  " if ok else "MODEL FAIL  ") + "matrix " + " / ".join(r[:-1]) + " -> " + last[:120])
            prints += 1
        print(f"MATRIX rows checked: {prints}")
    print(f"RESULT {'PASS' if not FAIL else 'FAIL'}  ({len(PASS)} MODEL PASS, {len(FAIL)} failing)")
    return 0 if not FAIL else 1


if __name__ == "__main__":
    sys.exit(main())
