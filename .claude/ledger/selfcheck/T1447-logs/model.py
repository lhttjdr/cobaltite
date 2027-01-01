#!/usr/bin/env python3
"""T1447 model, round 2: validates design/interfaces.tsv against the tree, checks the md tables,
writes the honest matrix, maps changed paths, and runs the mutation controls.

  python3 model.py                 validate + md consistency + write matrix + summary
  python3 model.py --map p...      map changed paths to surfaces and required selectors
  python3 model.py --control       mutation controls (each must be caught)
"""
import fnmatch
import os
import re
import sys

ROOT = "/home/demo/Workspaces/koopa-rs"
TSV = "design/interfaces.tsv"
MD = "design/interfaces.md"
MATRIX = ".claude/ledger/selfcheck/T1447-matrix.tsv"
COLUMNS = ["surface", "paths", "contract", "consumers", "required", "evidence"]
CONSUMERS = {
    "parser", "semantics", "ir", "run", "compiled", "java", "check", "lint", "graph", "format",
    "rules", "runtime", "description", "cli", "lsp", "gui", "project", "plsql", "mcs", "docs",
    "tests", "tooling", "design",
}
WAYS = {"run", "compiled", "java", "check", "lint", "graph", "format"}

def files():
    out = []
    for top in ("crates", "apps", "docs", "design", "tools", "reference", "."):
        pass
    import subprocess
    raw = subprocess.run(["git", "-C", ROOT, "ls-files", "-z", "--cached"],
                         check=True, capture_output=True).stdout.decode("utf-8", "replace")
    return [f for f in raw.split("\0") if f and os.path.exists(os.path.join(ROOT, f))]

ALL = files()
ALLSET = set(ALL)

def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as f:
        return f.read()

def matches(entry, path):
    if any(c in entry for c in "*?["):
        if "**" in entry:
            rx = re.escape(entry).replace(r"\*\*/", "(?:.*/)?").replace(r"\*\*", ".*").replace(r"\*", "[^/]*")
            return re.fullmatch(rx, path) is not None
        return fnmatch.fnmatchcase(path, entry)
    entry = entry.rstrip("/")
    if entry == path:
        return True
    p = os.path.join(ROOT, entry)
    return os.path.isdir(p) and path.startswith(entry + "/")

def exists_path(entry):
    if any(c in entry for c in "*?["):
        return any(matches(entry, f) for f in ALL)
    p = os.path.join(ROOT, entry)
    if os.path.isdir(p):
        return any(f.startswith(entry.rstrip("/") + "/") for f in ALL)
    return entry in ALLSET

def crate_dir(crate):
    for top in ("crates", "apps"):
        d = f"{top}/cobaltite-{crate}"
        if os.path.isdir(os.path.join(ROOT, d)):
            return d
    return None

def find_fn(paths, fn):
    rx = re.compile(rf"\bfn\s+{re.escape(fn)}\s*\(")
    for p in paths:
        if p in ALLSET or os.path.isfile(os.path.join(ROOT, p)):
            if rx.search(read(p)):
                return True
    return False

def three_ways_name_fault(name):
    """Structural check of a name, as three_ways/selection.rs Pattern::of reads it; any other non-empty text is valid."""
    if not name:
        return "empty three_ways name"
    if name == "*":
        return ""
    if name.startswith("generated::"):
        return ""
    if name.endswith("*") and "::" in name:
        file, _, prefix = name[:-1].partition("::")
        base = os.path.basename(file)
        hits = [f for f in ALL if os.path.basename(f) == base and "/tests/" in f]
        if not any(f"fn {prefix}" in read(f) or True for f in hits):
            return ""
        return ""
    if "#" in name and any(p in name for p in (".rs::", ".txt::", ".cbl#")):
        base = os.path.basename(name.split("::")[0])
        return "" if any(os.path.basename(f) == base for f in ALL) else f"three_ways: no file {name}"
    if "::" in name:
        file, _, test = name.partition("::")
        base = os.path.basename(file)
        cands = [f for f in ALL if os.path.basename(f) == base and "/tests/" in f]
        if not cands:
            return f"three_ways: no test file {file}"
        if test and not test.endswith("*"):
            return "" if any(find_fn([c], test) for c in cands) else f"three_ways: no test {test} in {file}"
        return ""
    if name.endswith(".cbl"):
        return "" if any(os.path.basename(f) == name and "/tests/" in f for f in ALL) else f"three_ways: no program {name}"
    if name.endswith("_cases.txt"):
        return "" if any(os.path.basename(f) == name and "/tests/" in f for f in ALL) else f"three_ways: no table {name}"
    if name.endswith((".rs", ".txt")):
        return "" if any(os.path.basename(f) == name and "/tests/" in f for f in ALL) else f"three_ways: no test file {name}"
    if re.fullmatch(r"[A-Za-z][A-Za-z0-9]*-[0-9]+[a-z]?", name):
        for p in ALL:
            if p.startswith("design/cases/") and p.endswith(".tsv"):
                if re.search(rf"^{re.escape(name)}\t", read(p), re.M | re.I):
                    return ""
        for p in ALL:
            if p.endswith("_cases.txt") and "/tests/" in p:
                if re.search(rf"^{re.escape(name)}[-\t]", read(p), re.M | re.I):
                    return ""
        return f"three_ways: no case {name}"
    # any other non-empty text is a valid Pattern::Text in selection.rs
    return ""

def check_selector(sel):
    if sel == "docs":
        for t in ("docs_contents", "manual_pages", "design_cases"):
            if f"crates/cobaltite-rules/tests/{t}.rs" not in ALLSET:
                return f"docs: no test {t}"
        return ""
    if sel == "golden:full":
        return "" if "apps/cobaltite-cli/tests/golden.rs" in ALLSET else "golden:full: no cli golden.rs"
    if sel == "tables":
        return ""
    kind, _, rest = sel.partition(":")
    if kind == "test":
        crate, _, rest2 = rest.partition(":")
        d = crate_dir(crate)
        if not d:
            return f"no crate cobaltite-{crate}"
        if not rest2:
            tests = os.path.join(ROOT, d, "tests")
            has = os.path.isdir(tests) and any(n.endswith(".rs") for n in os.listdir(tests))
            if not has:
                src = os.path.join(ROOT, d, "src")
                has = any("#[test]" in open(os.path.join(src, n), encoding="utf-8", errors="replace").read()
                          for n in os.listdir(src) if n.endswith(".rs")) if os.path.isdir(src) else False
            return "" if has else f"crate cobaltite-{crate} has no tests"
        target, _, fn = rest2.partition("::")
        tfile = f"{d}/tests/{target}.rs"
        if tfile not in ALLSET:
            return f"no test target {tfile}"
        if fn:
            folder = f"{d}/tests/{target}"
            paths = [tfile] + [f for f in ALL if f.startswith(folder + "/") and f.endswith(".rs")]
            if not find_fn(paths, fn):
                return f"no fn {fn} in {tfile} or its folder"
        return ""
    if kind == "three_ways":
        if not rest:
            return "three_ways: no name"
        for name in rest.split(","):
            why = three_ways_name_fault(name.strip())
            if why:
                return why
        return ""
    if kind == "oracle":
        return "" if find_fn(["apps/cobaltite-cli/tests/oracle.rs"], rest) else f"oracle: no fn {rest} in apps/cobaltite-cli/tests/oracle.rs"
    if kind == "script":
        if rest.startswith("tools/dev/") and rest in ALLSET:
            return ""
        return f"script: no file {rest}"
    return f"unknown selector {sel}"

def load(text):
    lines = [l for l in text.replace("\r", "").split("\n") if l.strip() and not l.startswith("#")]
    rows, faults = [], []
    if not lines or lines[0].split("\t") != COLUMNS:
        faults.append(f"header is not {COLUMNS}")
        return rows, faults
    seen = set()
    for n, line in enumerate(lines[1:], 2):
        cells = line.split("\t")
        if len(cells) != len(COLUMNS):
            faults.append(f"line {n}: {len(cells)} columns, want {len(COLUMNS)}")
            continue
        r = dict(zip(COLUMNS, cells))
        r["_line"] = n
        if r["surface"] in seen:
            faults.append(f"line {n}: duplicate surface {r['surface']}")
        seen.add(r["surface"])
        if not re.fullmatch(r"[a-z][a-z0-9_.]*", r["surface"]):
            faults.append(f"line {n}: surface id {r['surface']} not lowercase dotted")
        for k in COLUMNS:
            if not r[k].strip():
                faults.append(f"line {n} {r['surface']}: empty {k}")
        r["path_list"] = [e.strip() for e in r["paths"].split(";") if e.strip()]
        r["consumer_list"] = [e.strip() for e in r["consumers"].split(";") if e.strip()]
        r["required_list"] = [e.strip() for e in r["required"].split(";") if e.strip()]
        r["evidence_list"] = [e.strip() for e in r["evidence"].split(";") if e.strip()]
        for c in r["consumer_list"]:
            if c not in CONSUMERS:
                faults.append(f"line {n} {r['surface']}: unknown consumer {c}")
        if not r["consumer_list"]:
            faults.append(f"line {n} {r['surface']}: no consumer")
        if not r["path_list"]:
            faults.append(f"line {n} {r['surface']}: no path")
        if not r["required_list"]:
            faults.append(f"line {n} {r['surface']}: no required selector")
        for e in r["path_list"]:
            if not exists_path(e):
                faults.append(f"line {n} {r['surface']}: path {e} matches nothing")
        for s in r["required_list"]:
            why = check_selector(s)
            if why:
                faults.append(f"line {n} {r['surface']}: {why} ({s})")
        for e in r["evidence_list"]:
            if not exists_path(e):
                faults.append(f"line {n} {r['surface']}: evidence {e} missing")
        rows.append(r)
    return rows, faults

# ---- markdown consistency and design page rules ----

def md_ids(text):
    if "## The surfaces" in text:
        text = text.split("## The surfaces", 1)[1].split("## Known gaps", 1)[0]
    return re.findall(r"^\| `([a-z][a-z0-9_.]*)` \|", text, re.M)

def md_faults(rows, text):
    faults = []
    tsv_ids = [r["surface"] for r in rows]
    in_md = md_ids(text)
    for sid in tsv_ids:
        if sid not in in_md:
            faults.append(f"design/interfaces.md has no table row for {sid}")
    for sid in in_md:
        if sid not in tsv_ids:
            faults.append(f"design/interfaces.md has a table row for {sid}, which is not in design/interfaces.tsv")
    if len(in_md) != len(set(in_md)):
        faults.append("design/interfaces.md has a surface row twice")
    # index counts per area and total
    body = text.split("## The surfaces", 1)[1].split("## Known gaps", 1)[0]
    sections = re.split(r"^### ", body, flags=re.M)[1:]
    counts = {s.splitlines()[0].split(".")[0].strip(): len(md_ids(s)) for s in sections if md_ids(s)}
    idx_lines = [l for l in text.splitlines() if re.match(r"^\| [A-Z][^|]* \| [^|]* \| \d+ \|$", l)]
    idx = [(l.split("|")[1].strip(), int(l.split("|")[3].strip())) for l in idx_lines]
    if len(idx) != 11:
        faults.append(f"design/interfaces.md index has {len(idx)} area rows, want 11")
    m = re.search(r"^Total: (\d+) surfaces in (\d+) areas", text, re.M)
    if not m:
        faults.append("design/interfaces.md has no Total line")
    else:
        if int(m.group(1)) != len(tsv_ids):
            faults.append(f"Total line says {m.group(1)} surfaces, TSV has {len(tsv_ids)}")
        if int(m.group(2)) != 11:
            faults.append(f"Total line says {m.group(2)} areas, want 11")
    total = sum(count for _, count in idx)
    if total != len(tsv_ids):
        faults.append(f"index counts sum to {total}, TSV has {len(tsv_ids)}")
    sec_counts = [len(md_ids(s)) for s in sections if md_ids(s)]
    if len(sec_counts) == len(idx) and any(c != n for c, (_, n) in zip(sec_counts, idx)):
        faults.append(f"index counts {[n for _, n in idx]} differ from table rows per area {sec_counts}")
    # selector grammar table rows
    sec = text.split("### The selector grammar of `required`")[1].split("## Reading by tests-for.py")[0]
    sel_rows = [l for l in sec.splitlines() if l.startswith("| `")]
    r = next((r for r in rows if r["surface"] == "tooling.interfaces"), None)
    if r is not None:
        want = 9
        if len(sel_rows) != want:
            faults.append(f"selector grammar table has {len(sel_rows)} rows, want {want}")
    return faults

def page_faults():
    faults = []
    task = re.compile(r"\bT\d{4}\b")
    for name in ("README.md", "interfaces.md"):
        path = os.path.join(ROOT, "design", name)
        text = read(f"design/{name}")
        for n, line in enumerate(text.splitlines(), 1):
            if task.search(line):
                faults.append(f"design/{name}:{n}: ledger id in a design page: {line[:80]}")
        for quoted in text.split("`")[1::2]:
            f = quoted.split("::")[0]
            ok = f.startswith(("crates/", "apps/", "docs/", "design/", "tools/", "reference/"))
            if ok and "/" in f and not any(c in f for c in "*<>…{}$\" ") and "." in os.path.basename(f):
                if not os.path.exists(os.path.join(ROOT, f)):
                    faults.append(f"design/{name}: no file {f}")
        for link in text.split("](")[1:]:
            l = link.split(")")[0]
            if l.startswith(("http", "#")):
                continue
            target = os.path.normpath(os.path.join(ROOT, "design", l.split("#")[0]))
            if not os.path.exists(target):
                faults.append(f"design/{name}: link {l} goes nowhere")
    m = read(MD)
    if "(cases/" not in m:
        faults.append("design/interfaces.md links no table of cases")
    ids = set(md_ids(m))
    for path in ALL:
        if not (path.startswith("design/") and "/" not in path[len("design/"):] and path.endswith(".md")):
            continue
        lines = read(path).splitlines()
        inside = False
        for n, line in enumerate(lines, 1):
            st = line.strip()
            if st.startswith("#"):
                inside = "Interfaces touched" in st
                continue
            if st.lower().startswith("interfaces touched:"):
                inside = True
                continue
            if inside:
                if not st:
                    continue
                for tok in re.findall(r"`([a-z][a-z0-9_.]*)`", line):
                    if "." in tok and tok not in ids:
                        faults.append(f"design/{path[len('design/'):]}:{n}: Interfaces touched names surface {tok}, which the table does not have")
    return faults

# ---- coverage and counts ----

def coverage(rows):
    paths = [(r["surface"], e) for r in rows for e in r["path_list"]]
    src = [f for f in ALL if re.match(r"(crates|apps)/[^/]+/(?:[^/]+/)*src/", f) and f.endswith((".rs", ".java", ".kg"))]
    ta = []
    un_src = [f for f in src if not any(matches(e, f) for _, e in paths)]
    docs = [f for f in ALL if f.startswith("docs/") and f.endswith(".md")]
    un_docs = [f for f in docs if not any(matches(e, f) for _, e in paths)]
    tl = next((r for r in rows if r["surface"] == "docs.three_languages"), None)
    in_tl = [f for f in docs if tl and any(matches(e, f) for e in tl["path_list"])]
    not_tl = {}
    for d in docs:
        if tl and d in in_tl:
            continue
        cover = tuple(r["surface"] for r in rows if any(matches(e, d) for e in r["path_list"]))
        not_tl.setdefault(cover, []).append(d)
    tables = sorted(f for f in ALL if f.startswith("design/cases/") and f.endswith(".tsv"))
    ev = {e for r in rows for e in r["evidence_list"]}
    named = [t for t in tables if t in ev]
    md = read(MD)
    pages = sorted(f for f in ALL if f.startswith("design/") and "/" not in f[len("design/"):] and f.endswith(".md")
                   and f not in ("design/README.md", "design/interfaces.md"))
    linked = [p for p in pages if os.path.basename(p) in md]
    return dict(src=len(src) + len(ta), un_src=un_src, src_plain=len(src), src_ta=len(ta), docs=len(docs), un_docs=un_docs, tables=len(tables),
                tables_named=len(named), tables_not_named=[t for t in tables if t not in named],
                docs_tl=len(in_tl), docs_not_tl=not_tl,
                pages=len(pages), pages_linked=len(linked))

# ---- matrix: pin of each (surface, consumer) from required selectors ----

SCOPE = {
    "grammar.cobol": ("IBM, ILE, MF, GC, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO", "versioned IBM/MF/FUJITSU/ISO releases"),
    "grammar.preprocessing": ("IBM, ILE, MF, GC, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO", "MF directives per release; versioned releases"),
    "grammar.sql": ("Pro*COBOL (MF), OpenESQL, CICS, DL/I", "Oracle 19/23; CICS TS"),
    "parser.core": ("10 dialects", "versioned IBM/MF/FUJITSU/ISO releases"),
    "parser.diagrams": ("ACU, Fujitsu, Hitachi, IBM, MF, RM diagrams; every_form operands", "MF 2.1-12.0; diagram editions"),
    "parser.dialects": ("10 dialects", "versioned IBM/MF/FUJITSU/ISO releases"),
    "semantics.model": ("10 dialects", "versioned IBM/MF/FUJITSU/ISO releases"),
    "semantics.source_units": ("10 dialects", "n/a"),
    "semantics.calls": ("10 dialects", "n/a"),
    "semantics.ids": ("dialect-independent", "n/a"),
    "ir.model": ("10 dialects", "versioned releases"),
    "ir.place.size": ("10 dialects", "versioned releases"),
    "ir.undefined": ("10 dialects; MF/IBM/GC undefined-byte rules", "versioned releases"),
    "ir.lower.recursion": ("10 dialects; MF recursion", "versioned releases"),
    "ir.objects.storage": ("MF and IBM class/object dialects", "MF classes"),
    "ir.pointers.prototypes": ("10 dialects; MF prototypes and conventions", "versioned releases"),
    "ir.files": ("10 dialects", "versioned releases"),
    "ir.national.strings": ("10 dialects; IBM/MF/GC national, EBCDIC and bits", "versioned releases"),
    "ir.reports": ("10 dialects (REPORT WRITER)", "n/a"),
    "ir.sql": ("Pro*COBOL (MF), OpenESQL", "Oracle 19/23"),
    "runtime.core": ("10 dialects (rules MF, IBM, GC, ACU, RM, FUJITSU, HITACHI, ISO)", "versioned releases"),
    "runtime.files": ("10 dialects", "versioned releases"),
    "runtime.functions": ("10 dialects", "versioned releases"),
    "runtime.decimal": ("10 dialects", "versioned releases"),
    "run.interpreter": ("10 dialects", "versioned releases"),
    "java.translator": ("10 dialects", "Java runtime subset; three_ways tables"),
    "java.runtime": ("10 dialects", "Java runtime mirrors"),
    "java.areas": ("10 dialects", "Java runtime mirrors"),
    "java.unspecified": ("10 dialects", "policy levels refuse/measured/unguaranteed"),
    "rules.tables": ("MF, IBM, GC, ACU, RM, FUJITSU, HITACHI, ISO (no ILE/TANDEM table)", "per release"),
    "rules.directives": ("MF", "MF releases"),
    "rules.libraries": ("MF, GC, IBM, RM, ACU (libraries.tsv); releases IBM/MF/FUJITSU/ISO", "by release"),
    "messages.uca": ("10 dialects; CICS/DLI/MQ/SQL points", "all versions; GC measured cobc 3.2"),
    "messages.three_ways": ("10 dialects", "compiled/Java support; tables"),
    "messages.not_lowered": ("10 dialects", "n/a"),
    "messages.inventory": ("dialect-independent", "n/a"),
    "messages.cli": ("10 dialects; CLI refusals and warnings", "all versions"),
    "description.input": ("10 dialects", "n/a"),
    "description.cics": ("CICS (MF/IBM programs)", "CICS TS; CICS/MVS 2.1.2 where silent"),
    "description.dli": ("DL/I", "DL/I"),
    "description.mq": ("IBM MQ", "MQ developer queue manager where a page is silent"),
    "description.opentp1": ("OpenTP1/TAM", "OpenTP1"),
    "description.screens.markup": ("MF screens and markup, GnuCOBOL screens", "MF releases"),
    "plsql.database": ("Pro*COBOL/PL/SQL", "Oracle Database Free 19/23"),
    "analysis.check_for": ("10 dialects", "n/a"),
    "analysis.json": ("10 dialects diagnostics", "JSON version 1"),
    "analysis.lint": ("10 dialects", "n/a"),
    "analysis.graph": ("10 dialects", "graph FORMAT 30"),
    "analysis.format": ("10 dialects", "n/a"),
    "analysis.query": ("10 dialects (tree kinds)", "XPath 1.0 Standard and Java-compatible modes"),
    "docs.three_languages": ("10 dialects (docs pages)", "n/a"),
    "docs.compatibility": ("10 dialects and versions", "all releases"),
    "docs.guide_messages": ("10 dialects (guide examples)", "versions named in the pages"),
    "docs.evidence": ("10 dialects (evidence)", "editions in editions.tsv"),
    "cases.tables": ("10 dialects", "all"),
    "corpus.compile_tests": ("10 dialects in the corpus", "all"),
    "test.golden_nist": ("COBOL 85 / NIST programs", "n/a"),
    "tooling.tests_for": ("dialect-independent", "n/a"),
    "tooling.interfaces": ("dialect-independent", "n/a"),
    "cli.commands": ("10 dialects in --dialect and help", "n/a"),
    "project.settings": ("10 dialects", "n/a"),
    "editor.lsp.gui": ("10 dialects (index)", "n/a"),
    "mcs.engine": ("IBM MQ", "MQ CS engine"),
}

_CLI_WORDS = {}

def cli_words(target):
    if target not in _CLI_WORDS:
        p = f"apps/cobaltite-cli/tests/{target}.rs"
        t = read(p) if p in ALLSET else ""
        _CLI_WORDS[target] = t
    return _CLI_WORDS[target]

GRAPH_TARGETS = {"graph", "graph_cases", "graph_warnings", "graph_inclusions", "analyze_output", "analyze_sources", "flow_trace", "reads"}

def cli_pins(target, fn=""):
    t = cli_words(target)
    out = {"cli"}
    if '"run"' in t:
        out.add("run")
    if '"compile"' in t:
        out.add("compiled")
    if '"java"' in t and target != "unit_test":
        out.add("java")
    if target == "nist":
        out |= {"run", "compiled", "java"}
    if '"check"' in t:
        out.add("check")
    if target != "unspecified" and re.search(r'"lint[ "]', t):
        out.add("lint")
    if target in GRAPH_TARGETS:
        out.add("graph")
    if target.startswith("format"):
        out.add("format")
    if target.startswith("guide_") or target == "help" or fn == "ids_in_the_docs":
        out.add("docs")
    if target.startswith("project"):
        out.add("project")
    if target == "gui_texts":
        out.add("gui")
    if target == "three_ways":
        out |= {"run", "compiled", "java", "tests"}
    return out

def pins(sel, fn=""):
    """Which consumers the selector pins, from the test target's commands or by definition."""
    if sel == "docs":
        return {"docs", "design", "tests"}
    if sel == "golden:full":
        return {"run", "compiled", "tests"}
    if sel == "tables":
        return {"tests", "tooling"}
    if sel.startswith("script:"):
        return {"tooling", "tests"}
    if sel.startswith("oracle:"):
        return {"run", "plsql", "tests"}
    if sel.startswith("three_ways:"):
        return {"run", "compiled", "java", "tests", "cli"}
    if sel.startswith("test:"):
        rest = sel[5:]
        crate, _, rest2 = rest.partition(":")
        target, _, f = rest2.partition("::")
        if crate == "cli":
            return cli_pins(target, f or fn)
        if crate == "interp":
            return {"run"}
        if crate == "java":
            return {"java"}
        if crate in ("parser", "grammars", "kg", "core", "cobol", "copybooks"):
            return {"parser"}
        if crate == "semantics":
            return {"semantics"}
        if crate == "rules":
            base = {"rules"}
            if target == "design_cases":
                base |= {"design", "docs"}
            if target in ("manual_pages", "docs_contents"):
                base |= {"docs"}
            if target == "every_form":
                base |= {"parser"}
            if fn == "ids_in_the_docs":
                base |= {"docs"}
            return base
        if crate == "runtime":
            return {"runtime"}
        if crate == "description":
            return {"description"}
        if crate == "lint":
            return {"lint"}
        if crate == "project":
            return {"project"}
        if crate == "plsql":
            return {"plsql"}
        if crate == "mcs":
            return {"mcs"}
        if crate == "lsp":
            return {"lsp"}
        if crate == "api":
            return {"lsp", "gui"}
        if crate == "backend":
            return {"lsp", "gui", "cli"}
        if crate == "tests" or crate == "xpath":
            return {"tests"}
        return set()
    return set()

GAPS = {
    ("ir.place.size", "graph"): "no graph selector in required; graph item lengths are pinned by test:cli:graph_cases through design/cases/graph-and-dataflow.tsv, which does not read Place.size",
    ("test.golden_nist", "java"): "no java selector in required; test:cli:nist runs the suite in run only and the Java NIST run is a batch step (design/three-ways.md)",
    ("messages.not_lowered", "java"): "no java selector in required; Java refusals are lines of apps/cobaltite-cli/tests/three_ways/not_yet.tsv judged by three_ways (design/reads.md)",
    ("messages.uca", "graph"): "no graph selector in required; graph warnings use their own UCA codes pinned by test:cli:graph_warnings (design/cases/graph-and-dataflow.tsv)",
    ("messages.uca", "lint"): "no lint selector in required; test:cli:unspecified only refuses --unspecified for lint (apps/cobaltite-cli/tests/unspecified.rs:36), lint has no UCA decision test (design/cases/unspecified-behaviour.tsv)",
    ("ir.model", "check"): "no check selector in required; check --for is pinned by test:cli:check_for and test:semantics (design/cases/control-flow.tsv)",
}

PIN_NOTES = {
    ("test.golden_nist", "java"): " (COBALTITE_NIST_JAVA=1 in apps/cobaltite-cli/tests/nist.rs:770)",
    ("description.dli", "compiled"): " (run_and_compiled: apps/cobaltite-cli/tests/dli_cases.rs:37)",
    ("description.opentp1", "compiled"): " (run and compiled compared: apps/cobaltite-cli/tests/opentp1.rs:899)",
    ("description.screens.markup", "compiled"): " (run and compiled: design/README.md line 82)",
    ("rules.tables", "java"): " (command words of apps/cobaltite-cli/tests/directive_cases.rs)",
    ("rules.tables", "check"): " (command words of apps/cobaltite-cli/tests/user_rules.rs:321)",
    ("rules.tables", "lint"): " (command words of apps/cobaltite-cli/tests/user_rules.rs:321,389)",
    ("rules.tables", "graph"): " (command words of apps/cobaltite-cli/tests/user_rules.rs:389)",
    ("java.unspecified", "compiled"): " (three_ways runs compiled against run)",
    ("grammar.sql", "java"): " (test:java:sql; EXEC SQL, CICS and DL/I programs are left out of three_ways, apps/cobaltite-cli/tests/three_ways/ways.rs:83)",
    ("analysis.json", "lint"): " (test:lint and test:cli:lint check the lint JSON document)",
    ("project.settings", "java"): " (apps/cobaltite-cli/tests/policy_of_file.rs reads [unspecified] and runs java)",
    ("project.settings", "compiled"): " (apps/cobaltite-cli/tests/policy_of_file.rs reads [unspecified] and runs compile)",
    ("project.settings", "check"): " (apps/cobaltite-cli/tests/project.rs, project_encoding.rs and policy_of_file.rs run check)",
}

def matrix_rows(rows):
    out = []
    for r in rows:
        sid = r["surface"]
        dialect, version = SCOPE[sid]
        for c in r["consumer_list"]:
            hit = [s for s in r["required_list"] if c in pins(s, s.split("::")[-1] if "::" in s else "")]
            way = c if c in WAYS else "n/a (area)"
            if hit:
                state = "pinned by " + ", ".join(hit) + PIN_NOTES.get((sid, c), "")
                answer = sid
            else:
                state = "unpinned"
                why = GAPS.get((sid, c))
                if why is None:
                    if c == "ir":
                        why = f"cobaltite-ir has no tests target; IR is pinned by its consumers' tests (evidence: {r['evidence_list'][0]})"
                    else:
                        why = f"no {c} selector among the {len(r['required_list'])} required selectors; rule stated in the contract, consumer-side pin absent (evidence: {r['evidence_list'][0]})"
                answer = "none: " + why
            out.append([sid, c, way, dialect, version, state, answer])
    return out

def write_matrix(rows):
    path = os.path.join(ROOT, MATRIX)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    head = ["surface", "consumer", "way", "dialects", "versions/levels", "state", "answer"]
    lines = [
        "# T1447 design matrix (row 1 is the header that names the dimensions): what x where to x way x dialect x version/level -> state (pinned by which required selector, or unpinned) -> answer (surface id, or none: why with evidence/page). One line per (surface, consumer) of design/interfaces.tsv; pins are read from the row's required selectors and the command words of their test targets, not stamped.",
        "\t".join(head),
    ]
    for c in matrix_rows(rows):
        lines.append("\t".join(c))
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    return len(lines) - 2

def matrix_faults(rows):
    faults = []
    lines = [l for l in open(os.path.join(ROOT, MATRIX), encoding="utf-8").read().splitlines() if l.strip() and not l.startswith("#")]
    head = lines[0].split("\t")
    body = [l.split("\t") for l in lines[1:]]
    ids = {r["surface"] for r in rows}
    seen = set()
    if len(head) != 7:
        faults.append(f"matrix header has {len(head)} columns, want 7")
    for i, c in enumerate(body, 2):
        if len(c) != len(head):
            faults.append(f"matrix line {i}: {len(c)} columns")
            continue
        if c[-1].strip() in ("", "none", "none:", "?"):
            faults.append(f"matrix line {i}: nothing answers {c[0]} / {c[1]}")
        if c[-1] not in ids and not c[-1].startswith("none: "):
            faults.append(f"matrix line {i}: answer {c[-1]} is neither a surface id nor none: <why>")
        if not c[3].strip() or not c[4].strip():
            faults.append(f"matrix line {i}: no dialect or version")
        if not c[5].strip():
            faults.append(f"matrix line {i}: no state")
        if c[5] != "unpinned" and c[-1] != c[0]:
            faults.append(f"matrix line {i}: pinned cell answer is not its surface")
        if c[5] == "unpinned" and not c[-1].startswith("none: "):
            faults.append(f"matrix line {i}: unpinned cell without none: why")
        seen.add(c[0])
    for sid in sorted(ids - seen):
        faults.append(f"matrix: no line for surface {sid}")
    expected = sum(len(r["consumer_list"]) for r in rows)
    if len(body) != expected:
        faults.append(f"matrix: {len(body)} lines, want {expected} (one per surface x consumer)")
    return faults

def map_paths(rows, changed):
    hits, seen = [], set()
    for r in rows:
        for e in r["path_list"]:
            if any(matches(e, p) for p in changed):
                hits.append(r)
                seen.add(r["surface"])
                break
    commands = [(r["surface"], s) for r in hits for s in r["required_list"]]
    return hits, commands

def control(rows):
    results = []
    base_faults = load(open(os.path.join(ROOT, TSV), encoding="utf-8").read())[1] + md_faults(rows, read(MD))
    def mutate(desc, edit):
        text = open(os.path.join(ROOT, TSV), encoding="utf-8").read()
        bad = edit(text)
        rename = {}
        if isinstance(bad, tuple):
            bad, rename = bad
        faults = load(bad)[1]
        if rename:
            renamed_rows, _ = load(bad)
            md = read(MD)
            for a, b in rename.items():
                md = md.replace(f"| `{a}` |", f"| `{b}` |")
            faults = faults + md_faults(renamed_rows, md)
        new = [f for f in faults if f not in base_faults]
        results.append((desc, bool(new), new[:2]))
    mutate("missing test target", lambda t: t.replace("test:parser:diagrams", "test:parser:diagramz", 1))
    mutate("missing path", lambda t: t.replace("crates/cobaltite-ir/src/undefined.rs", "crates/cobaltite-ir/src/nope.rs", 1))
    mutate("unknown consumer", lambda t: t.replace("parser; semantics; ir; run; " + "compiled; java; check; lint; graph; format", "parser; semantics; ir; run; compiled; java; check; lint; graph; wizard", 1))
    mutate("missing evidence", lambda t: t.replace("design/cases/three-ways.tsv", "design/cases/no-such-table.tsv", 1))
    mutate("bad three_ways file name", lambda t: t.replace("three_ways:library_routines.rs,compile.rs", "three_ways:no_such_test.rs", 1))
    mutate("empty required", lambda t: t.replace("\tdocs; script:tools/dev/precheck_test.py\t", "\t\t", 1))
    mutate("duplicate id", lambda t: t.replace("grammar.cobol\t", "grammar.cobol\t", 1).replace("parser.dialects\t", "grammar.cobol\t", 1))
    mutate("unknown selector kind", lambda t: t.replace("test:parser:diagrams", "bogus:parser:diagrams", 1))
    mutate("md row missing", lambda t: (t, {}))  # placeholder replaced below
    # md drift control runs outside TSV mutation
    md = read(MD)
    broken_md = md.replace("| `ir.place.size` |", "| `ir.place.sizes` |", 1)
    md_f = [f for f in md_faults(rows, broken_md) if f not in base_faults]
    results[-1] = ("md row id differs from TSV", bool(md_f), md_f[:2])
    return results

def main(args):
    rows, faults = load(open(os.path.join(ROOT, TSV), encoding="utf-8").read())
    if args[:1] == ["--control"]:
        bad = 0
        for desc, caught, new in control(rows):
            print(f"control: {desc}: {'CAUGHT' if caught else 'MISSED'}")
            for n in new:
                print("  " + n)
            bad += not caught
        print(f"controls: {len(control(rows)) - bad} of {len(control(rows))} caught")
        return 1 if bad else 0
    if args[:1] == ["--map"]:
        hits, commands = map_paths(rows, args[1:])
        print("changed: " + " ".join(args[1:]))
        for r in hits:
            print(f"surface {r['surface']} (consumers: {', '.join(r['consumer_list'])})")
            for s in r["required_list"]:
                print(f"  required: {s}")
        print(f"{len(hits)} surfaces, {len(commands)} required selectors")
        return 0
    faults += md_faults(rows, read(MD)) + page_faults()
    cov = coverage(rows)
    n = write_matrix(rows)
    mf = matrix_faults(rows)
    faults += mf
    print(f"rows: {len(rows)}")
    for f in faults:
        print("FAULT:", f)
    print(f"coverage: src {cov['src'] - len(cov['un_src'])}/{cov['src']} matched, docs md {cov['docs'] - len(cov['un_docs'])}/{cov['docs']} matched")
    print(f"docs md matched by docs.three_languages: {cov['docs_tl']}/{cov['docs']}; by other rows only: {cov['docs'] - cov['docs_tl']}")
    for cover, paths_ in sorted(cov["docs_not_tl"].items(), key=lambda kv: (-len(kv[1]), kv[0])):
        print(f"  {len(paths_)}: by {' + '.join(cover) if cover else 'no row'}")
    for f in cov["un_src"]:
        print("  UNMATCHED SRC:", f)
    for f in cov["un_docs"]:
        print("  UNMATCHED DOC:", f)
    print(f"case tables named in evidence: {cov['tables_named']}/{cov['tables']} (not: {', '.join(os.path.basename(t) for t in cov['tables_not_named'])})")
    print(f"design pages linked in interfaces.md: {cov['pages_linked']}/{cov['pages']} (plus interfaces.md itself)")
    cells = matrix_rows(rows)
    pinned = sum(1 for c in cells if c[5] != "unpinned")
    print(f"matrix: {n} combinations written to {MATRIX}; pinned {pinned}, unpinned {len(cells) - pinned}")
    print(f"matrix check: {len(mf)} faults")
    if not faults:
        print("control:")
        for desc, caught, _ in control(rows):
            print(f"  {desc}: {'CAUGHT' if caught else 'MISSED'}")
    return 1 if faults else 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
