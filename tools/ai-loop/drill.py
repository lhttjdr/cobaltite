#!/usr/bin/env python3
"""The rehearsal of the AI loop for COBOL (docs/ai/ai-loop.md): Harbor Books, the sample project
which gen.py writes, through one round of an AI changing code. Each phase changes the project
(a program, a copybook, a deleted program, an added program, a mistake and its fix), then runs
the tools as the loop does:

    check --json, lint --json, format (--check, then in place), run --json, test --json,
    coverage (COBALTITE_COVERAGE, then coverage report), analyze (the whole project), and,
    when it is there, analyze --base (the upper layer) and ArcadeDB (tools/arcadedb.sh).

Each step records its exit code, the time it took, whether its JSON parses, and what came of the
diagnostics' positions, IDs and COPY chains. The report goes to --report (JSON and Markdown).

    python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --work /tmp/ai-loop
"""

import argparse
import base64
import gzip
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]

SUITES = [
    ("TESTMATH", ["src/common/UTIL001.cbl", "src/common/UTIL002.cbl"]),
    ("TESTFMT", ["src/common/UTIL003.cbl", "src/common/UTIL004.cbl", "src/common/UTIL005.cbl"]),
    ("TESTORD", ["src/batch/ORD002.cbl", "src/batch/ORD003.cbl", "src/batch/ORD007.cbl", "src/batch/ORD009.cbl"]),
]

ID_PATTERN = re.compile(r"^(check|run)\.[a-z0-9-]+\.[a-z0-9-]+$")
CODE_PATTERN = re.compile(r"^[A-Z]{3}[0-9]{3}$")


def now():
    return time.perf_counter()


class Runner:
    def __init__(self, binary, project, out):
        self.binary = str(binary)
        self.project = Path(project)
        self.out = Path(out)
        self.out.mkdir(parents=True, exist_ok=True)

    def run(self, args, env=None, cwd=None, stdin=None):
        full_env = os.environ.copy()
        if env:
            full_env.update(env)
        start = now()
        p = subprocess.run([self.binary] + args, cwd=str(cwd or self.project), env=full_env, capture_output=True, text=True, timeout=1800)
        return {"args": args, "exit": p.returncode, "secs": round(now() - start, 3), "stdout": p.stdout, "stderr": p.stderr}

    def json_of(self, r):
        try:
            return json.loads(r["stdout"])
        except Exception:
            return None


def sources(project):
    return sorted(str(p.relative_to(project)).replace("\\", "/") for p in (project / "src").rglob("*.cbl"))


def check_position(pos, project, issues, where):
    """A position of the JSON output (docs/using/json.md): file relative, line and column from 1, and
    copy: a list, with the COPY statements when the file is a copybook."""
    if not isinstance(pos, dict):
        issues.append(f"{where}: no position")
        return None
    for k in ("file", "line", "column"):
        if k not in pos or pos[k] is None:
            issues.append(f"{where}: position has no {k}")
            return None
    file = pos["file"]
    if not isinstance(file, str) or file.startswith("/") or ":" in file or "\\" in file:
        issues.append(f"{where}: file is not relative with /: {file}")
    if not (project / file).exists():
        issues.append(f"{where}: file {file} is not there")
    if not isinstance(pos["line"], int) or pos["line"] < 1 or not isinstance(pos["column"], int) or pos["column"] < 1:
        issues.append(f"{where}: line or column is not from 1: {pos['line']}:{pos['column']}")
    copy = pos.get("copy")
    if not isinstance(copy, list):
        issues.append(f"{where}: no copy")
        copy = []
    for c in copy:
        if not isinstance(c, dict) or not all(k in c for k in ("file", "line", "column")):
            issues.append(f"{where}: copy entry is incomplete: {c}")
    return copy


# Those which the JSON format gives without a position (docs/using/json.md), with their severity.
NO_POSITION = {
    "run.rules.assumed": "info",
    "run.input.unused": "info",
    "check.dialect.patch-unlisted": "warning",
    "check.dialect.cobcpy-replaced": "warning",
    "check.encoding.environment-disagrees": "warning",
}


def analyze_diagnostics(doc, project):
    out = {"total": 0, "severity": {}, "ids": {}, "positions_ok": 0, "without_position": 0, "copybook": 0, "copybook_with_chain": 0, "issues": []}
    for d in doc.get("diagnostics", []) or []:
        out["total"] += 1
        sev = d.get("severity", "?")
        out["severity"][sev] = out["severity"].get(sev, 0) + 1
        i = d.get("id")
        kind = d.get("kind")
        rule = isinstance(i, str) and ((kind in ("lint", "remark") and CODE_PATTERN.match(i)) or (kind not in ("lint", "remark") and ID_PATTERN.match(i)))
        if not rule:
            out["issues"].append(f"id {i!r} of kind {kind!r} is not check.* or run.* or the code of a rule")
        else:
            out["ids"][i] = out["ids"].get(i, 0) + 1
        pos = d.get("position")
        if pos is None and NO_POSITION.get(i) == sev:
            out["without_position"] += 1
            continue
        text = d.get("text", "")
        where = f"{i} {pos.get('file') if isinstance(pos, dict) else None}: {text[:50]}"
        before = len(out["issues"])
        copy = check_position(pos, project, out["issues"], where)
        if len(out["issues"]) == before:
            out["positions_ok"] += 1
        if isinstance(pos, dict) and isinstance(pos.get("file"), str) and pos["file"].startswith("copy/"):
            out["copybook"] += 1
            if copy:
                out["copybook_with_chain"] += 1
            else:
                out["issues"].append(f"{where}: diagnostic in a copybook has no COPY chain")
    return out


def check_run_doc(doc, project):
    output = doc.get("output") or ""
    out = {"end": doc.get("end"), "return_code": doc.get("return_code"), "exit": doc.get("exit"), "output_len": len(output), "output_sha256": hashlib.sha256(output.encode()).hexdigest()[:16], "issues": []}
    f = doc.get("failure")
    if f is not None:
        out["failure"] = {"text": f.get("text", "")[:120]}
        pos = f.get("position")
        if pos is not None:
            before = len(out["issues"])
            copy = check_position(pos, project, out["issues"], "failure")
            if len(out["issues"]) == before:
                out["failure"]["position"] = f"{pos['file']}:{pos['line']}:{pos['column']}"
                out["failure"]["copy"] = len(copy or [])
                if pos["file"].startswith("copy/") and not copy:
                    out["issues"].append("failure in a copybook has no COPY chain")
    sql = doc.get("sql")
    if sql is not None:
        out["sql"] = {"executed": sql.get("executed"), "codes": sql.get("codes"), "last_error": None if sql.get("last_error") is None else {k: sql["last_error"].get(k) for k in ("sqlcode", "sqlstate", "message", "statement")}}
        le = sql.get("last_error")
        if le is not None:
            out["sql"]["last_error"]["position"] = le.get("position")
    return out


def check_test_doc(doc, project):
    out = {"summary": doc.get("summary"), "exit": doc.get("exit"), "cases": [], "issues": []}
    for c in doc.get("cases", []) or []:
        e = {"name": c.get("name"), "outcome": c.get("outcome"), "return_code": c.get("return_code")}
        if c.get("error"):
            e["error"] = c["error"].get("text", "")[:100]
        out["cases"].append(e)
    for d in doc.get("diagnostics", []) or []:
        out["issues"].append(f"{d.get('severity')} {d.get('id')} {d.get('text','')[:80]}")
        analyze_diag = analyze_diagnostics({"diagnostics": [d]}, project)
        out.setdefault("diagnostics", {"total": 0, "copybook": 0, "copybook_with_chain": 0})
        out["diagnostics"]["total"] += 1
        out["diagnostics"]["copybook"] += analyze_diag["copybook"]
        out["diagnostics"]["copybook_with_chain"] += analyze_diag["copybook_with_chain"]
        out["issues"].extend(analyze_diag["issues"])
    return out


def coverage_analysis(cov, project):
    out = {"programs": len(cov.get("programs", [])), "statements": 0, "branches": 0, "decisions": 0, "procedures": 0, "positions_ok": 0, "positions_total": 0, "copybook_positions": 0, "copybook_with_chain": 0, "issues": []}
    for p in cov.get("programs", []):
        out["statements"] += len(p.get("statements", []))
        out["branches"] += len(p.get("branches", []))
        out["decisions"] += len(p.get("decisions", []))
        out["procedures"] += len(p.get("procedures", []))
        for part in ("procedures", "statements", "branches", "decisions"):
            for e in p.get(part, []):
                pos = e.get("position")
                out["positions_total"] += 1
                before = len(out["issues"])
                copy = check_position(pos, project, out["issues"], f"coverage {part} {e.get('id') or e.get('statement')}")
                if len(out["issues"]) == before:
                    out["positions_ok"] += 1
                if isinstance(pos, dict) and isinstance(pos.get("file"), str) and pos["file"].startswith("copy/"):
                    out["copybook_positions"] += 1
                    if copy:
                        out["copybook_with_chain"] += 1
                    else:
                        out["issues"].append(f"coverage {part} in a copybook has no COPY chain")
    return out


def analyze_graph(out_dir):
    out = {"vertices": {}, "edges": {}, "lines": 0, "bad_json": 0, "position_missing": 0, "copybook_vertices": 0, "copybook_with_chain": 0, "dangling_edges": 0, "ids": set(), "issues": []}
    manifest = json.loads((out_dir / "manifest.json").read_text())
    out["manifest"] = {"format": manifest.get("format"), "layer": manifest.get("layer"), "base": manifest.get("base"), "level": manifest.get("level"), "graph": manifest.get("graph", {}).get("file"), "units": len(manifest.get("units", {}))}
    out["units"] = sorted(manifest.get("units", {}).keys())
    out["unit_errors"] = {u: v.get("errors") for u, v in manifest.get("units", {}).items() if v.get("errors")}
    ids, starts, ends = set(), [], []
    seen_edge = False
    vertex_after_edge = 0
    graph = out_dir / "graph.ndjson"
    if not graph.exists():
        graph = out_dir / "graph.ndjson.gz"
    with (gzip.open(graph, "rt", encoding="utf-8") if graph.suffix == ".gz" else graph.open(encoding="utf-8")) as f:
        graph_lines = f.read().splitlines()
    for line in graph_lines:
        out["lines"] += 1
        try:
            v = json.loads(line)
        except Exception:
            out["bad_json"] += 1
            continue
        if v["type"] == "node":
            if seen_edge:
                vertex_after_edge += 1
            label = v["labels"][0]
            out["vertices"][label] = out["vertices"].get(label, 0) + 1
            ids.add(v["id"])
            props = v.get("properties", {})
            if "file" in props:
                # Format 3 leaves out an empty list, so a position without COPY statements has no copy.
                if not all(k in props for k in ("file", "line", "column")):
                    out["position_missing"] += 1
                elif str(props["file"]).startswith("copy/"):
                    out["copybook_vertices"] += 1
                    if props.get("copy"):
                        out["copybook_with_chain"] += 1
                    else:
                        out["issues"].append(f"{v['id']}: vertex from a copybook has no COPY chain")
        else:
            seen_edge = True
            label = v["label"]
            out["edges"][label] = out["edges"].get(label, 0) + 1
            starts.append(v["start"]["id"])
            ends.append(v["end"]["id"])
    out["dangling_edges"] = sum(1 for s in starts if s not in ids) + sum(1 for e in ends if e not in ids)
    out["vertex_after_edge"] = vertex_after_edge
    if out["bad_json"] or out["position_missing"] or out["dangling_edges"] or vertex_after_edge:
        out["issues"].append(f"bad_json={out['bad_json']} position_missing={out['position_missing']} dangling_edges={out['dangling_edges']} vertex_after_edge={vertex_after_edge}")
    del out["ids"]
    return out


# ---------------------------------------------------------------- ArcadeDB

class Arcade:
    def __init__(self, server, import_dir):
        self.at = server
        p = urllib.parse.urlparse(server)
        self.auth = base64.b64encode(f"{p.username}:{p.password}".encode()).decode()
        self.base = f"{p.scheme}://{p.hostname}:{p.port}"
        self.import_dir = Path(import_dir)

    def post(self, path, payload):
        url = self.base + path
        # ArcadeDB wants the JSON as the body of the request.
        data = json.dumps(payload).encode()
        req = urllib.request.Request(url, data=data, method="POST")
        req.add_header("Content-Type", "application/json")
        req.add_header("Authorization", "Basic " + self.auth)
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            body = e.read().decode()
            raise RuntimeError(f"HTTP {e.code}: {body[:400]}") from None

    def server(self, command):
        return self.post("/api/v1/server", {"command": command})

    def query(self, db, sql):
        return self.post(f"/api/v1/query/{db}", {"language": "sql", "command": sql})

    def command(self, db, sql):
        return self.post(f"/api/v1/command/{db}", {"language": "sql", "command": sql})


def sql_lines(text):
    """The statements of a .sql file, without comments and BEGIN/COMMIT."""
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("--") or line in ("BEGIN;", "COMMIT;"):
            continue
        yield line.rstrip(";")


def start_arcadedb(repo, report):
    """tools/arcadedb.sh starts the container, and gives the variables. The container needs
    `arcadedb.server.restoreImportAllowLocalUrls` for IMPORT DATABASE file:///import/...; an older
    container which runs without it is started again."""
    r = {"issues": []}
    start = now()
    # If a container of the same image runs without the setting, start it again.
    try:
        insp = subprocess.run(["sudo", "docker", "inspect", "-f", "{{.State.Running}} {{.Config.Env}}", "cobaltite-arcadedb"], capture_output=True, text=True, timeout=30)
        if insp.returncode == 0 and insp.stdout.startswith("true") and "restoreImportAllowLocalUrls" not in insp.stdout:
            r["restarted"] = "the container ran without restoreImportAllowLocalUrls"
            subprocess.run(["sudo", "docker", "rm", "-f", "cobaltite-arcadedb"], capture_output=True, text=True, timeout=60)
    except FileNotFoundError:
        r["issues"].append("sudo or docker is not on the PATH")
    p = subprocess.run(["bash", str(repo / "tools/arcadedb.sh")], capture_output=True, text=True, timeout=600)
    r["start_exit"] = p.returncode
    r["start_secs"] = round(now() - start, 3)
    if p.returncode != 0:
        r["issues"].append(f"tools/arcadedb.sh: {p.stderr[-300:]}")
        return None, r
    env = {}
    for line in p.stdout.splitlines():
        m = re.match(r"export (COBALTITE_ARCADEDB\w*)=(\S.*)", line)
        if m:
            env[m.group(1)] = m.group(2)
    r["env"] = env
    return env, r


BASE_QUERIES = [
    ("number of programs", "SELECT count(*) AS n FROM Program"),
    ("programs called by ORD001", "SELECT id FROM (SELECT expand(out('CALLS')) FROM Statement WHERE unit = 'src/batch/ORD001.cbl') ORDER BY id"),
    ("units which call UTIL002", "SELECT DISTINCT unit FROM (SELECT expand(in('CALLS')) FROM Program WHERE id = 'program:UTIL002')"),
    ("statements which read CUSTOMER", "SELECT count(*) AS n FROM (SELECT expand(in('READS')) FROM Table WHERE name = 'CUSTOMER')"),
    ("copybooks of ORD001", "SELECT id FROM (SELECT expand(out('COPIES')) FROM Program WHERE id = 'program:ORD001')"),
    ("READ ... AT END blocks of ORD001", "SELECT count(*) AS n FROM FLOWS_TO WHERE `case` = 'at-end' AND unit = 'src/batch/ORD001.cbl'"),
    ("statements which use LINE-AMOUNT of ORD003", "SELECT id FROM (SELECT expand(in('USES')) FROM DataItem WHERE id = 'data:ORD003/ORD-LINES.ORD-LINE.LINE-AMOUNT')"),
    ("tables", "SELECT name FROM Table ORDER BY name"),
    ("programs without a source", "SELECT id FROM Program WHERE source IS NULL"),
    ("routines of the run-time system", "SELECT id, kind FROM Routine ORDER BY id"),
]

# What the upper layer of each phase should have done to the base in ArcadeDB.
UPPER_CHECKS = {
    "change-program": [("IF of ORD010", "SELECT text FROM Statement WHERE unit = 'src/batch/ORD010.cbl' AND verb = 'IF'")],
    "change-copybook": [("ORD-PRIORITY of ORD001", "SELECT id FROM DataItem WHERE id = 'data:ORD001/ORD-HEADER.ORD-PRIORITY'")],
    "delete-program": [("program ORD009", "SELECT id FROM Program WHERE id = 'program:ORD009'"), ("number of programs", "SELECT count(*) AS n FROM Program")],
    "add-program": [("program ORD012", "SELECT id FROM Program WHERE id = 'program:ORD012'")],
    "mistake-in-copybook": [("number of programs", "SELECT count(*) AS n FROM Program")],
    "fixed": [("program ORD012", "SELECT id FROM Program WHERE id = 'program:ORD012'"), ("number of programs", "SELECT count(*) AS n FROM Program")],
}

DB = "orders_drill"


def arcadedb_base(arc, graph, report):
    """The base layer into a new database, the schema, and the queries."""
    r = {"queries": []}
    try:
        try:
            arc.server(f"drop database {DB}")
        except RuntimeError:
            pass
        start = now()
        import_dir = Path(report["import_dir"])
        source = graph / "graph.ndjson"
        if not source.exists():
            source = graph / "graph.ndjson.gz"
        suffix = ".ndjson.gz" if source.suffix == ".gz" else ".ndjson"
        shutil.copy(source, import_dir / f"{DB}{suffix}")
        res = arc.server(f"IMPORT DATABASE {DB} file:///import/{DB}{suffix}")
        r["import"] = {"exit": 0, "secs": round(now() - start, 3), "result": res.get("result")}
        start = now()
        n = 0
        for sql in sql_lines((graph / "schema.sql").read_text()):
            arc.command(DB, sql)
            n += 1
        r["schema"] = {"exit": 0, "secs": round(now() - start, 3), "statements": n}
        for name, sql in BASE_QUERIES:
            start = now()
            try:
                rows = arc.query(DB, sql).get("result", [])
                r["queries"].append({"name": name, "sql": sql, "secs": round(now() - start, 3), "rows": rows})
            except Exception as e:
                r["queries"].append({"name": name, "sql": sql, "secs": round(now() - start, 3), "error": str(e)})
    except Exception as e:
        r["issues"] = [str(e)]
    return r


def arcadedb_apply(arc, upper, checks, report):
    """The upper layer onto the database with its apply.sql, then the queries which show it."""
    r = {"queries": []}
    try:
        start = now()
        n = 0
        for sql in sql_lines((upper / "apply.sql").read_text()):
            arc.command(DB, sql)
            n += 1
        r["apply"] = {"exit": 0, "secs": round(now() - start, 3), "statements": n, "issues": []}
        for name, sql in checks:
            start = now()
            try:
                rows = arc.query(DB, sql).get("result", [])
                r["queries"].append({"name": name, "sql": sql, "secs": round(now() - start, 3), "rows": rows})
            except Exception as e:
                r["queries"].append({"name": name, "sql": sql, "secs": round(now() - start, 3), "error": str(e)})
    except Exception as e:
        r["issues"] = [str(e)]
    return r


# ---------------------------------------------------------------- steps

JSON_KINDS = {"syntax", "dialect", "preprocessing", "problem", "uncertain", "remark", "lint", "not-executable", "assumed", "unused"}


def position_problems(pos, where, allow_null=False):
    """A position of docs/using/json.md, Positions: file, line and column (both when there is a place in
    the file) and copy; when there is no place, file and copy only."""
    if pos is None:
        return [] if allow_null else [f"{where}: position is null"]
    if not isinstance(pos, dict):
        return [f"{where}: position is not an object"]
    problems = []
    if not isinstance(pos.get("file"), str) or not pos.get("file"):
        problems.append(f"{where}: position without file")
    if "copy" not in pos or not isinstance(pos["copy"], list):
        problems.append(f"{where}: position without copy")
    else:
        for c in pos["copy"]:
            if not isinstance(c, dict) or not all(k in c and c[k] is not None for k in ("file", "line", "column")):
                problems.append(f"{where}: a copy entry without file, line and column")
    if "line" in pos or "column" in pos:
        if not (isinstance(pos.get("line"), int) and pos["line"] >= 1 and isinstance(pos.get("column"), int) and pos["column"] >= 1):
            problems.append(f"{where}: line or column is not from 1")
        for k in ("end_line", "end_column"):
            if k in pos and not isinstance(pos[k], int):
                problems.append(f"{where}: {k} is not a number")
    return problems


def diagnostic_problems(d, project):
    """One diagnostic of docs/using/json.md, Diagnostics."""
    problems = []
    if not isinstance(d, dict):
        return ["a diagnostic is not an object"]
    for k in ("severity", "kind", "id", "text", "position"):
        if k not in d:
            problems.append(f"a diagnostic without {k}")
    sev, kind, i = d.get("severity"), d.get("kind"), d.get("id")
    where = f"{kind} {i}"
    if sev not in ("error", "warning", "info"):
        problems.append(f"{where}: severity {sev!r}")
    if kind not in JSON_KINDS:
        problems.append(f"{where}: kind {kind!r}")
    if kind in ("lint", "remark"):
        # The short code of the rule, with its name, group and source (docs/using/json.md, Diagnostics).
        if not (isinstance(i, str) and CODE_PATTERN.match(i)):
            problems.append(f"{where}: id is not the code of a rule")
        for k in ("name", "group", "source"):
            if not isinstance(d.get(k), str) or not d.get(k):
                problems.append(f"{where}: a finding of a rule without {k}")
    elif not (isinstance(i, str) and ID_PATTERN.match(i)):
        problems.append(f"{where}: id is not of the form tool.group.name")
    if not isinstance(d.get("text"), str) or not d.get("text"):
        problems.append(f"{where}: text")
    pos = d.get("position")
    if pos is None:
        if not (sev == "info" and kind in ("assumed", "unused")):
            problems.append(f"{where}: no position")
    else:
        problems += position_problems(pos, where)
        if isinstance(pos, dict) and isinstance(pos.get("file"), str) and pos["file"].startswith("copy/") and not pos.get("copy"):
            problems.append(f"{where}: in {pos['file']} without a COPY chain")
    return problems


def json_problems(command, doc, project):
    """Whether a document of --json can be parsed and has the fields which docs/using/json.md gives it:
    check, lint, run or test."""
    if not isinstance(doc, dict):
        return ["not a JSON object"]
    problems = []
    for k in ("version", "command", "files", "diagnostics", "exit"):
        if k not in doc:
            problems.append(f"no {k}")
    if doc.get("version") != 1:
        problems.append(f"version {doc.get('version')!r}")
    if doc.get("command") != command:
        problems.append(f"command {doc.get('command')!r}")
    files = doc.get("files")
    if not isinstance(files, list) or not all(isinstance(x, str) and (project / x).exists() for x in files):
        problems.append("files is not a list of the sources")
    if not isinstance(doc.get("exit"), int):
        problems.append("exit is not a number")
    diags = doc.get("diagnostics")
    if not isinstance(diags, list):
        problems.append("diagnostics is not a list")
        diags = []
    for d in diags:
        problems += diagnostic_problems(d, project)[:4]
    severities = {s: sum(1 for d in diags if isinstance(d, dict) and d.get("severity") == s) for s in ("error", "warning", "info")}
    if command in ("check", "lint"):
        s = doc.get("summary")
        if not isinstance(s, dict) or any(s.get(k) != severities[v] for k, v in (("errors", "error"), ("warnings", "warning"), ("infos", "info"))):
            problems.append(f"summary {s!r} is not the counts of the diagnostics {severities}")
    if command == "run":
        for k in ("end", "return_code", "failure", "sql", "output", "errors"):
            if k not in doc:
                problems.append(f"no {k}")
        end = doc.get("end")
        if end not in ("returned", "error", "input", "output", "not-run"):
            problems.append(f"end {end!r}")
        rc = doc.get("return_code")
        if rc is not None and not isinstance(rc, int):
            problems.append("return_code is not a number or null")
        if end == "returned" and not isinstance(rc, int):
            problems.append("returned without return_code")
        f = doc.get("failure")
        if end == "error":
            if not isinstance(f, dict) or not isinstance(f.get("text"), str) or "position" not in f:
                problems.append("failure is not {text, position}")
            elif f.get("position") is None:
                problems.append("failure of an error without a position")
            else:
                problems += position_problems(f.get("position"), "failure")
        elif end in ("input", "output"):
            if not isinstance(f, dict) or not isinstance(f.get("text"), str) or f.get("position") is not None:
                problems.append("failure is not {text, position: null}")
        elif f is not None:
            problems.append(f"failure is not null with end {end}")
        if not isinstance(doc.get("output"), str) and "output_hex" not in doc:
            problems.append("output is neither a text nor hex")
        sql = doc.get("sql")
        if sql is not None:
            if not isinstance(sql, dict) or not all(k in sql for k in ("executed", "codes", "last_error")):
                problems.append("sql is not {executed, codes, last_error}")
            else:
                if not isinstance(sql.get("executed"), int):
                    problems.append("sql.executed")
                codes = sql.get("codes")
                if not isinstance(codes, list) or not all(isinstance(c, dict) and "sqlcode" in c and "sqlstate" in c and isinstance(c.get("count"), int) for c in codes):
                    problems.append("sql.codes")
                elif isinstance(sql.get("executed"), int) and sum(c["count"] for c in codes) != sql["executed"]:
                    problems.append("sql.codes do not add up to sql.executed")
                le = sql.get("last_error")
                if le is not None:
                    if not isinstance(le, dict) or not all(k in le for k in ("sqlcode", "sqlstate", "message", "statement", "position")):
                        problems.append("sql.last_error")
                    else:
                        problems += position_problems(le.get("position"), "sql.last_error")
                        if isinstance(le.get("sqlcode"), int) and le["sqlcode"] >= 0:
                            problems.append("sql.last_error is not an error")
    if command == "test":
        cases = doc.get("cases")
        if not isinstance(cases, list):
            problems.append("cases is not a list")
            cases = []
        outcomes = {"passed": 0, "failed": 0, "errored": 0}
        for c in cases:
            if not isinstance(c, dict):
                problems.append("a case is not an object")
                continue
            for k in ("name", "outcome", "return_code", "messages", "error", "millis", "output", "errors"):
                if k not in c:
                    problems.append(f"a case without {k}")
            name, outcome = c.get("name"), c.get("outcome")
            if not isinstance(name, str) or not name:
                problems.append("case name")
            if outcome not in outcomes:
                problems.append(f"{name}: outcome {outcome!r}")
            else:
                outcomes[outcome] += 1
            if not isinstance(c.get("messages"), list) or not all(isinstance(m, str) for m in c.get("messages", [])):
                problems.append(f"{name}: messages")
            if not isinstance(c.get("millis"), int):
                problems.append(f"{name}: millis")
            if outcome == "errored":
                err = c.get("error")
                if not isinstance(err, dict) or not isinstance(err.get("text"), str) or "position" not in err:
                    problems.append(f"{name}: error is not {text, position}")
                else:
                    problems += position_problems(err.get("position"), f"{name} error", allow_null=True)
            elif c.get("error") is not None:
                problems.append(f"{name}: error is not null")
            if not isinstance(c.get("output", ""), str) and "output_hex" not in c:
                problems.append(f"{name}: output")
        s = doc.get("summary")
        if not isinstance(s, dict) or s.get("run") != len(cases) or any(s.get(k) != outcomes[k] for k in outcomes):
            problems.append(f"summary {s!r} is not the outcomes {outcomes}")
    return problems


def step_check(rn, project, phase):
    files = sources(project)
    r = rn.run(["check", "--json", "--project", ".", *files])
    doc = rn.json_of(r)
    out = {"exit": r["exit"], "secs": r["secs"], "json": doc is not None, "bytes": len(r["stdout"].encode("utf-8"))}
    if doc is not None:
        out["summary"] = doc.get("summary")
        out["exit_field"] = doc.get("exit")
        out["diagnostics"] = analyze_diagnostics(doc, project)
        out["problems"] = json_problems("check", doc, project)
    else:
        out["problems"] = ["the output is not JSON"]
    if r["stderr"].strip():
        out["stderr"] = r["stderr"].strip()[:300]
    return out


def step_lint(rn, project, phase):
    files = sources(project)
    r = rn.run(["lint", "--json", "--project", ".", *files])
    doc = rn.json_of(r)
    out = {"exit": r["exit"], "secs": r["secs"], "json": doc is not None, "bytes": len(r["stdout"].encode("utf-8"))}
    if doc is not None:
        out["command"] = doc.get("command")
        out["summary"] = doc.get("summary")
        out["exit_field"] = doc.get("exit")
        out["diagnostics"] = analyze_diagnostics(doc, project)
        out["problems"] = json_problems("lint", doc, project)
    else:
        out["problems"] = ["the output is not JSON"]
    if r["stderr"].strip():
        out["stderr"] = r["stderr"].strip()[:300]
    return out


def step_format(rn, project, phase):
    files = sources(project)
    opts = ["--project", "."]
    r = rn.run(["format", *opts, "--check", *files])
    out = {"check_exit": r["exit"], "check_secs": r["secs"], "check_stderr": r["stderr"].strip()[-200:]}
    m = re.search(r"(\d+) files, (\d+) would be changed, (\d+) not formatted", r["stderr"])
    out["would_change"] = int(m.group(2)) if m else None
    out["not_formatted"] = int(m.group(3)) if m else None
    if r["exit"] == 1:
        w = rn.run(["format", *opts, *files])
        out["format_exit"] = w["exit"]
        out["format_secs"] = w["secs"]
        out["format_stderr"] = w["stderr"].strip()[-200:]
        m = re.search(r"(\d+) changed, (\d+) not formatted", w["stderr"])
        out["changed"] = int(m.group(1)) if m else None
        again = rn.run(["format", *opts, "--check", *files])
        out["idempotent_exit"] = again["exit"]
    else:
        out["idempotent_exit"] = r["exit"]
    return out


def step_run(rn, project, phase, coverage=False):
    files = sources(project)
    env = None
    cov_path = None
    if coverage:
        cov_path = rn.out / f"cov-{phase}.json"
        if cov_path.exists():
            cov_path.unlink()
        env = {"COBALTITE_COVERAGE": f"destfile={cov_path},append=false,sessionid=drill-{phase}"}
    r = rn.run(["run", "--json", "--project", ".", "--input", "input/ORD001.toml", *files], env=env)
    doc = rn.json_of(r)
    out = {"exit": r["exit"], "secs": r["secs"], "json": doc is not None, "bytes": len(r["stdout"].encode("utf-8"))}
    if doc is not None:
        out.update(check_run_doc(doc, project))
        out["diagnostics"] = analyze_diagnostics(doc, project)
        out["problems"] = json_problems("run", doc, project)
    else:
        out["problems"] = ["the output is not JSON"]
    if r["stderr"].strip():
        out["stderr"] = r["stderr"].strip()[:200]
    if coverage:
        out["coverage_file"] = cov_path.exists()
        if cov_path.exists():
            cov = json.loads(cov_path.read_text())
            out["coverage"] = coverage_analysis(cov, project)
        reports = {}
        rep = cov_path or (project / "cobaltite-coverage.json")
        if os.path.exists(rep):
            for fmt, target in (("text", None), ("lcov", rn.out / f"lcov-{phase}.info"), ("jacoco", rn.out / f"jacoco-{phase}.xml"), ("cobertura", rn.out / f"cobertura-{phase}.xml")):
                args = ["coverage", "report", "--format", fmt]
                if target is not None:
                    args += ["-o", str(target)]
                args += [str(rep)]
                start = now()
                c = subprocess.run([rn.binary] + args, cwd=str(project), capture_output=True, text=True)
                reports[fmt] = {"exit": c.returncode, "secs": round(now() - start, 3), "bytes": len(c.stdout) if target is None else (target.stat().st_size if target.exists() else 0), "stderr": c.stderr.strip()[:200]}
                if fmt == "text":
                    reports[fmt]["head"] = c.stdout.splitlines()[:8]
            out["reports"] = reports
    return out


def step_tests(rn, project, phase):
    out = []
    for suite, deps in SUITES:
        src = f"src/tests/{suite}.cbl"
        if not (project / src).exists():
            continue
        deps = [d for d in deps if (project / d).exists()]
        r = rn.run(["test", "--json", "--project", ".", "-report:noprintfile", src, *deps])
        doc = rn.json_of(r)
        e = {"suite": suite, "exit": r["exit"], "secs": r["secs"], "json": doc is not None, "bytes": len(r["stdout"].encode("utf-8"))}
        if doc is not None:
            e.update(check_test_doc(doc, project))
            e["problems"] = json_problems("test", doc, project)
        else:
            e["problems"] = ["the output is not JSON"]
        if r["stderr"].strip():
            e["stderr"] = r["stderr"].strip()[:200]
        out.append(e)
    return out


def counts_of(cov):
    """The counts of a file of coverage by program id: statements, branches and procedures."""
    out = {}
    for p in cov.get("programs", []):
        out[p["id"]] = {part: sorted((e.get("id") or e.get("statement"), e.get("case"), e["count"]) for e in p.get(part, [])) for part in ("statements", "branches", "procedures")}
    return out


def step_compiled(rn, project, phase, clang, native_lib):
    """compile --coverage, then the program with the input and COBALTITE_COVERAGE (docs/execution/coverage.md,
    Compiled programs): what it writes is compared with what run --coverage wrote for the phase."""
    if not clang or not native_lib or not Path(native_lib).exists():
        return {"skipped": f"no clang ({clang}) or no runtime library ({native_lib})"}
    program = rn.out / f"orders-{phase}"
    r = rn.run(["compile", "--project", ".", "--coverage", "--clang", clang, "--native-lib", native_lib, "-o", str(program), *sources(project)])
    out = {"compile_exit": r["exit"], "compile_secs": r["secs"]}
    if r["exit"] != 0:
        out["stderr"] = r["stderr"].strip().splitlines()[-1:] if r["stderr"].strip() else []
        return out
    cov_path = rn.out / f"compiled-cov-{phase}.json"
    if cov_path.exists():
        cov_path.unlink()
    env = os.environ.copy()
    env.update({"COBALTITE_INPUT": "input/ORD001.toml", "COBALTITE_COVERAGE": f"destfile={cov_path},append=false,sessionid=compiled-{phase}"})
    start = now()
    p = subprocess.run([str(program)], cwd=str(project), env=env, capture_output=True, text=True, timeout=600)
    out.update({"run_exit": p.returncode, "run_secs": round(now() - start, 3), "output_sha256": hashlib.sha256(p.stdout.encode()).hexdigest()[:16]})
    if cov_path.exists():
        cov = json.loads(cov_path.read_text())
        out["coverage"] = coverage_analysis(cov, project)
        interp = rn.out / f"cov-{phase}.json"
        if interp.exists():
            a, b = counts_of(cov), counts_of(json.loads(interp.read_text()))
            out["same_counts_as_run"] = a == b
            if a != b:
                out["differ"] = sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))[:10]
    return out


def step_java_coverage(rn, project, phase, jacoco):
    """test --java of each suite with the agent of JaCoCo, which dumps the classes that ran
    (classdumpdir), and the report of JaCoCo's command line on those classes (docs/execution/coverage.md,
    Java). A suite at a time: the suites share the names of the runtime's classes."""
    if not jacoco:
        return {"skipped": "no --jacoco folder with org.jacoco.agent-*-runtime.jar and org.jacoco.cli-*-nodeps.jar"}
    agent, cli = jacoco
    out = []
    for suite, deps in SUITES:
        src = f"src/tests/{suite}.cbl"
        if not (project / src).exists():
            continue
        deps = [d for d in deps if (project / d).exists()]
        execf, dump, record = rn.out / f"java-{phase}-{suite}.exec", rn.out / f"java-{phase}-{suite}-classes", rn.out / f"java-{phase}-{suite}.record"
        for x in (execf, dump, record):
            if x.is_dir():
                shutil.rmtree(x)
            elif x.exists():
                x.unlink()
        env = {"JAVA_TOOL_OPTIONS": f"-javaagent:{agent}=destfile={execf},append=true,classdumpdir={dump} -Dcobaltite.record={record}"}
        r = rn.run(["test", "--java", "--json", "--project", ".", "-report:noprintfile", src, *deps], env=env)
        doc = rn.json_of(r)
        e = {"suite": suite, "exit": r["exit"], "secs": r["secs"], "summary": doc.get("summary") if doc else None}
        if execf.exists() and dump.exists():
            xml, csv = rn.out / f"java-{phase}-{suite}.xml", rn.out / f"java-{phase}-{suite}.csv"
            start = now()
            p = subprocess.run(["java", "-jar", str(cli), "report", str(execf), "--classfiles", str(dump), "--sourcefiles", ".", "--xml", str(xml), "--csv", str(csv)], cwd=str(project), capture_output=True, text=True, timeout=600)
            e.update({"report_exit": p.returncode, "report_secs": round(now() - start, 3)})
            if p.returncode == 0:
                names = sorted(set(re.findall(r'<sourcefile name="([^"]+)"', xml.read_text())))
                e["source_files"] = names
                e["cobol_files"] = [n for n in names if n.lower().endswith((".cbl", ".cob", ".cpy"))]
                lines = {}
                for row in csv.read_text().splitlines()[1:]:
                    cells = row.split(",")
                    if len(cells) > 8 and re.match(r"^(Test|Util|Ord|Sql)\w*$", cells[2]):
                        lines[cells[2]] = {"line_missed": int(cells[7]), "line_covered": int(cells[8]), "branch_missed": int(cells[5]), "branch_covered": int(cells[6])}
                e["classes"] = lines
                # JaCoCo's report mapped back to the COBOL lines, as the file run --coverage writes.
                mapped = rn.out / f"java-{phase}-{suite}-mapped.json"
                mo = rn.run(["coverage", "jacoco", str(xml), str(dump), "--record", str(record), "-o", str(mapped), "--project", ".", src, *deps])
                me = {"exit": mo["exit"], "secs": mo["secs"], "not_known": not_known(mo["stderr"])}
                if mo["exit"] == 0 and mapped.exists():
                    mp = json.loads(mapped.read_text())
                    me.update({"programs": len(mp.get("programs", [])), "statements": sum(len(x.get("statements", [])) for x in mp.get("programs", [])), "executed": sum(1 for x in mp.get("programs", []) for s in x.get("statements", []) if s.get("count")), "procedures": sum(len(x.get("procedures", [])) for x in mp.get("programs", [])), "branches": sum(len(x.get("branches", [])) for x in mp.get("programs", [])), "positions": coverage_analysis(mp, project)})
                else:
                    me["stderr"] = mo["stderr"].strip()[:200]
                e["mapped"] = me
            else:
                e["report_stderr"] = (p.stderr or p.stdout).strip().splitlines()[-1:]
        out.append(e)
    return out


def layout_rows(text):
    """The rows of `cobaltite layout` by program: (qualified name, level, offset, length). A name is
    qualified as a DataItem id is, outermost first: FILLER is FILLER~n, the n-th FILLER of its group."""
    programs, prog, stack, fillers = {}, None, [], {}
    for line in text.splitlines():
        if line.startswith("PROGRAM "):
            prog = line[len("PROGRAM "):].strip()
            programs[prog] = []
            stack, fillers = [], {}
            continue
        if prog is None or not line.strip() or line.startswith("  offset"):
            continue
        off, length = line[0:8].strip(), line[8:16].strip()
        rest = line[26:]
        lead = len(rest) - len(rest.lstrip(" "))
        depth = lead // 2
        level = rest[lead:lead + 2].strip()
        name = rest[lead + 3:].split(" ", 1)[0]
        stack = stack[:depth]
        if name == "FILLER":
            key = tuple(stack)
            fillers[key] = fillers.get(key, 0) + 1
            own = f"FILLER~{fillers[key]}"
        else:
            own = name
        stack.append(own)
        programs[prog].append((".".join(stack), level, off, length))
    return programs


def step_layout(rn, project, phase, analyze_full):
    """DataItem `offset` and `length` in the graph (format 7, docs/ai/graph-export/README.md) against `cobaltite
    layout`: the same bytes for every item, `~` for offset_varies, `!` for assumed layout, `?` for
    an item whose place is not known. Layout reads the sources as the project says; it has no --project."""
    full_dir = rn.out / f"analyze-{phase}"
    if analyze_full.get("exit") != 0 or not (full_dir / "manifest.json").exists():
        return {"skipped": "analyze did not write the graph"}
    opts = ["--dialect", "MF", "--format", "fixed", "-I", "copy", "--preprocess", "--sql", "oracle"]
    r = rn.run(["layout", *opts, *sources(project)])
    out = {"exit": r["exit"], "secs": r["secs"]}
    if r["exit"] != 0:
        out["stderr"] = r["stderr"].strip()[:300]
        return out
    rows = layout_rows(r["stdout"])
    items = {}
    graph_lines, _ = read_graph(full_dir)
    for line in graph_lines:
        v = json.loads(line)
        if v["type"] == "node" and v["labels"][0] == "DataItem":
            prog, path = v["id"][len("data:"):].split("/", 1)
            items[(prog, path)] = v["properties"]
    matched = mismatch = missing_in_graph = missing_in_layout = 0
    issues = []
    for prog, list_ in rows.items():
        paths = set()
        for path, level, off, length in list_:
            paths.add(path)
            p = items.get((prog, path))
            if p is None:
                missing_in_graph += 1
                if len(issues) < 8:
                    issues.append(f"{prog}/{path}: in layout, not in the graph")
                continue
            g_off = "?" if "offset" not in p else f"{p['offset']}{'~' if p.get('offset_varies') else ''}{'!' if 'layout' in p.get('assumed', []) else ''}"
            g_len = "?" if "length" not in p else str(p["length"])
            if g_off != off or g_len != length:
                mismatch += 1
                if len(issues) < 8:
                    issues.append(f"{prog}/{path}: layout offset {off} length {length}, graph offset {g_off} length {g_len}")
            else:
                matched += 1
        for (gprog, path) in items:
            if gprog == prog and path not in paths:
                missing_in_layout += 1
                if len(issues) < 8:
                    issues.append(f"{gprog}/{path}: in the graph, not in layout")
    for gprog in sorted({g for g, _ in items} - set(rows)):
        missing_in_layout += sum(1 for g, _ in items if g == gprog)
        if len(issues) < 8:
            issues.append(f"{gprog}: a program of the graph without a PROGRAM line of layout")
    out.update({"programs": len(rows), "items": sum(len(x) for x in rows.values()), "graph_items": len(items), "matched": matched, "mismatch": mismatch, "missing_in_graph": missing_in_graph, "missing_in_layout": missing_in_layout, "issues": issues})
    return out


def drop_files_section(text):
    """A description of the input without [files] and with other-files = "environment": what a program
    translated to Java takes (it finds the files by environment variables, DD_<name> of Micro Focus),
    with the answers of SQL."""
    out, skip = [], False
    for line in text.splitlines(True):
        s = line.strip()
        if s == "[files]":
            skip = True
            continue
        if skip:
            if s == "" or s.startswith("["):
                skip = False
            else:
                continue
        out.append(line)
    if not any(l.strip().startswith("other-files") for l in out):
        out.insert(0, 'other-files = "environment"\n')
    return "".join(out)


def not_known(stderr):
    """How many statements, edges, sections and paragraphs `coverage jacoco` does not know, by the reason which it gives."""
    out = {}
    for line in stderr.splitlines():
        m = re.match(r".*?: not known: (.*?)\. (.*)", line)
        if m:
            n = sum(int(c.split(" ")[0]) for c in m[1].split(", "))
            out[m[2]] = out.get(m[2], 0) + n
    return out


def compare_jacoco(mapped, cov, java_sources):
    """The statements, procedures and branches which `cobaltite coverage jacoco` mapped to COBOL against
    those of `run --coverage` (docs/execution/coverage.md, Java): JaCoCo tells whether, so a count of run is
    compared as 1 if it is more than 0. What is in the mapped file must be in the run's with the same
    count. What the run has and the mapped file not is not known, by the reasons which the command gives (`not_known`)."""
    runs = {p["id"]: p for p in cov.get("programs", [])}
    javas = {p["id"]: p for p in mapped.get("programs", [])}
    res = {"programs": len(javas), "matched": {}, "count_differs": {}, "missing_with_java_code": {}, "examples_with_java_code": [], "missing_without_java_code": {}, "missing_procedures": [], "decisions_in_mapped": sum(len(p.get("decisions", []) or []) for p in javas.values()), "issues": []}
    for part in ("statements", "procedures", "branches"):
        res["matched"][part] = 0
        res["count_differs"][part] = 0
        res["missing_with_java_code"][part] = 0
        res["missing_without_java_code"][part] = 0

    def entries(p, part):
        out = {}
        for e in p.get(part, []) or []:
            k = (e["statement"], e["case"]) if part == "branches" else e["id"]
            out[k] = e
        return out

    def has_code(e):
        at = e["position"]
        return f"{at['file']}:{at['line']}:{at['column']}\\n" in java_sources

    for pid, p in javas.items():
        q = runs.get(pid)
        if q is None:
            res["issues"].append(f"{pid}: in the Java coverage, not in the run's")
            continue
        if p.get("hash") != q.get("hash"):
            res["issues"].append(f"{pid}: the hash differs from the run's")
        for part in ("statements", "procedures", "branches"):
            a, b = entries(q, part), entries(p, part)
            for k, e in b.items():
                if k not in a:
                    res["issues"].append(f"{pid}: {part} {k} is in the Java coverage, not in the run's")
                    continue
                if min(a[k]["count"], 1) != min(e["count"], 1):
                    res["count_differs"][part] += 1
                    if len(res["issues"]) < 10:
                        res["issues"].append(f"{pid}: {part} {k}: run {a[k]['count']}, Java {e['count']}")
                else:
                    res["matched"][part] += 1
            for k, e in a.items():
                if k in b:
                    continue
                at = f"{e['position']['file']}:{e['position']['line']}:{e['position']['column']}"
                if part == "procedures":
                    # A procedure ran (count > 0): its probe should be known as its statements are.
                    res["missing_procedures"].append({"program": pid, "id": str(k), "count": e["count"], "position": at})
                elif has_code(e):
                    res["missing_with_java_code"][part] += 1
                    if len(res["examples_with_java_code"]) < 12:
                        res["examples_with_java_code"].append({"program": pid, "part": part, "id": str(k), "count": e["count"], "position": at})
                else:
                    res["missing_without_java_code"][part] += 1
    return res


def step_java_batch(rn, project, phase, jacoco, run_step):
    """The batch in Java: `cobaltite java --classes` translates the programs which are not test suites,
    the program runs with the input description (without [files]) and the agent of JaCoCo, and
    `cobaltite coverage jacoco` maps JaCoCo's report back to the COBOL lines; the counts are compared
    with those which `run --coverage` wrote for the same program and input (docs/execution/coverage.md, Java)."""
    if not jacoco:
        return {"skipped": "no --jacoco folder with org.jacoco.agent-*-runtime.jar and org.jacoco.cli-*-nodeps.jar"}
    agent, cli = jacoco
    batch = [s for s in sources(project) if not s.startswith("src/tests/")]
    sem = rn.out / f"jclasses-{phase}"
    if sem.exists():
        shutil.rmtree(sem)
    r = rn.run(["java", "--project", ".", "--classes", "-o", str(sem), *batch])
    out = {"sources": len(batch), "translate_exit": r["exit"], "translate_secs": r["secs"]}
    if r["exit"] != 0:
        out["stderr"] = r["stderr"].strip().splitlines()[-3:]
        return out
    main = next((p.stem for p in sem.glob("*.class") if p.stem.lower() == "ord001"), None)
    if main is None:
        out["issues"] = ["no class Ord001 in the translated programs"]
        return out
    desc = rn.out / f"ORD001-java-{phase}.toml"
    desc.write_text(drop_files_section((project / "input/ORD001.toml").read_text()))
    execf, record = rn.out / f"jrun-{phase}.exec", rn.out / f"jrun-{phase}.record"
    for x in (execf, record):
        if x.exists():
            x.unlink()
    report_file = rn.out / f"report-java-{phase}.txt"
    env = os.environ.copy()
    env.update({"COBALTITE_INPUT": str(desc), "dd_ORDERIN": str(project / "data/orders.dat"), "dd_REPORTOUT": str(report_file)})
    start = now()
    p = subprocess.run(["java", f"-javaagent:{agent}=destfile={execf},append=true", f"-Dcobaltite.record={record}", "-Xss64m", "-cp", str(sem), main], cwd=str(project), env=env, capture_output=True, text=True, timeout=600)
    out["run"] = {"exit": p.returncode, "secs": round(now() - start, 3), "output_sha256": hashlib.sha256(p.stdout.encode()).hexdigest()[:16], "same_output_as_run": hashlib.sha256(p.stdout.encode()).hexdigest()[:16] == run_step.get("output_sha256")}
    if p.stderr.strip():
        out["run"]["stderr"] = p.stderr.strip().splitlines()[-2:]
    if not execf.exists():
        out["issues"] = ["the agent wrote no exec file"]
        return out
    xml = rn.out / f"jrun-{phase}.xml"
    start = now()
    c = subprocess.run(["java", "-jar", str(cli), "report", str(execf), "--classfiles", str(sem), "--sourcefiles", ".", "--xml", str(xml)], cwd=str(project), capture_output=True, text=True, timeout=600)
    out["jacoco"] = {"exit": c.returncode, "secs": round(now() - start, 3)}
    if c.returncode != 0 or not xml.exists():
        out["jacoco"]["stderr"] = (c.stderr or c.stdout).strip().splitlines()[-2:]
        return out
    mapped = rn.out / f"jacoco-mapped-{phase}.json"
    if mapped.exists():
        mapped.unlink()
    m = rn.run(["coverage", "jacoco", str(xml), str(sem), "--record", str(record), "-o", str(mapped), "--project", ".", *batch])
    out["map"] = {"exit": m["exit"], "secs": m["secs"], "not_known": not_known(m["stderr"])}
    if m["exit"] != 0 or not mapped.exists():
        out["map"]["stderr"] = m["stderr"].strip()[:300]
        return out
    mp = json.loads(mapped.read_text())
    out["map"].update({"programs": len(mp.get("programs", [])), "statements": sum(len(x.get("statements", [])) for x in mp.get("programs", [])), "executed": sum(1 for x in mp.get("programs", []) for e in x.get("statements", []) if e.get("count")), "procedures": sum(len(x.get("procedures", [])) for x in mp.get("programs", [])), "branches": sum(len(x.get("branches", [])) for x in mp.get("programs", [])), "positions": coverage_analysis(mp, project)})
    interp = rn.out / f"cov-{phase}.json"
    if interp.exists():
        src = "".join(f.read_text() for f in sem.glob("*.java"))
        out["compare"] = compare_jacoco(mp, json.loads(interp.read_text()), src)
    return out


SUMMARY_VERTICES = {"Program", "Routine", "Copybook", "File", "FileDescription", "Table", "Column", "Container", "Transaction", "Section", "Paragraph"}
SUMMARY_EDGES = {"COPIES", "ASSIGNED_TO", "STARTS", "CALLS", "RUNS"}


def read_graph(out_dir):
    """The lines of the graph which manifest.json names: graph.ndjson.gz by default (format 8 on)."""
    manifest = json.loads((out_dir / "manifest.json").read_text())
    graph = out_dir / manifest.get("graph", {}).get("file", "graph.ndjson")
    if not graph.exists():
        for alt in ("graph.ndjson.gz", "graph.ndjson"):
            if (out_dir / alt).exists():
                graph = out_dir / alt
                break
    with (gzip.open(graph, "rt", encoding="utf-8") if graph.suffix == ".gz" else graph.open(encoding="utf-8")) as f:
        return [l for l in f.read().splitlines() if l], manifest


def graph_norm(line):
    """A line of the graph as an object, with the id of an edge in `id`: the APOC id ("e1", ...) is
    numbered as the edges are written, so it differs between the levels; the id of an edge is its
    property `id`."""
    v = json.loads(line)
    if v["type"] == "relationship":
        v["id"] = v["properties"]["id"]
    return v


def reaching(v):
    """Whether a line of the graph is of the reaching definitions (format 12): a Definitions vertex,
    a DEFINES_INTO or a REACHES edge."""
    if v["type"] == "node":
        return v["labels"][0] == "Definitions"
    return v["label"] in ("DEFINES_INTO", "REACHES")


def summary_keeps(v, verbs):
    """Whether a line of the full graph is one of the summary level (docs/ai/graph-export/README.md): the
    programs, routines, copybooks, files, file descriptions, tables, columns, containers,
    transactions, sections, paragraphs and CALL and EXEC CICS statements, with CONTAINS, COPIES,
    DEFINES to file descriptions, ASSIGNED_TO, STARTS, CALLS and RUNS."""
    if v["type"] == "node":
        lab = v["labels"][0]
        return lab in SUMMARY_VERTICES or (lab == "Statement" and v["properties"].get("verb") in ("CALL", "EXEC CICS"))
    lab = v["label"]
    if lab in SUMMARY_EDGES:
        return True
    if lab == "DEFINES":
        return v["end"]["labels"][0] == "FileDescription"
    if lab == "CONTAINS":
        end = v["end"]
        return end["labels"][0] != "Statement" or verbs.get(end["id"]) in ("CALL", "EXEC CICS")
    return False


def literal_dynamic_sql(full_dir):
    """A literal SQL string in EXECUTE IMMEDIATE or PREPARE is read as the SQL of an EXEC SQL
    statement (format 9, docs/ai/graph-export/README.md, Between programs, SQL): its tables and columns have
    READS and WRITES edges from the statement, and it is not `unknown: ["sql-dynamic"]`."""
    lines, _ = read_graph(full_dir)
    vertices, edges = {}, {}
    for l in lines:
        v = json.loads(l)
        if v["type"] == "node":
            vertices[v["id"]] = v
        elif v["label"] in ("READS", "WRITES"):
            edges.setdefault(v["start"]["id"], []).append([v["label"], v["end"]["id"]])
    found, issues = [], []
    for id, v in vertices.items():
        if v["labels"][0] == "Statement" and "EXECUTE IMMEDIATE" in v["properties"].get("text", ""):
            e = sorted(edges.get(id, []))
            unknown = v["properties"].get("unknown")
            found.append({"id": id, "unknown": unknown, "edges": e})
            if "sql-dynamic" in (unknown or []):
                issues.append(f"{id}: a literal EXECUTE IMMEDIATE is sql-dynamic")
            if not any(lab == "WRITES" and end.startswith("table:") for lab, end in e):
                issues.append(f"{id}: no WRITES edge to a table from the literal SQL")
            if not any(lab == "READS" and end.startswith("column:") for lab, end in e):
                issues.append(f"{id}: no READS edge to a column of the literal SQL")
    if not found:
        issues.append("no EXECUTE IMMEDIATE of a literal string in the graph")
    return {"statements": found, "issues": issues}


PROGRAM_DRILLS = [("ORD001", "src/batch/ORD001.cbl"), ("TESTMATH", "src/tests/TESTMATH.cbl")]


def step_program_drill(rn, project, phase, full_dir):
    """analyze --program <name>: the full graph of one program's unit (docs/ai/graph-export/units.md, Drill
    down to one program) against the full graph. The lines of the unit are the full graph's own, with
    the shared vertices it uses and the links made within it (CALLS to a program of the same unit or
    to a Routine of the run-time system, with the Routine), and no vertex or edge of another unit.
    The APOC id of an edge (e1, e2, ...) is numbered as it is written, so it is not compared."""
    if not (full_dir / "manifest.json").exists():
        return {"skipped": "analyze did not write the base layer"}
    full_lines, _ = read_graph(full_dir)
    full = [graph_norm(l) for l in full_lines]
    shared_full = {v["id"]: v for v in full if v["type"] == "node" and v["properties"].get("unit") == "shared"}
    routines = {v["id"] for v in full if v["type"] == "node" and v["labels"][0] == "Routine"}
    out = []
    for name, unit in PROGRAM_DRILLS:
        d = rn.out / f"program-{phase}-{name}"
        r = rn.run(["analyze", "--project", ".", "--program", name, "-o", str(d)])
        e = {"program": name, "unit": unit, "exit": r["exit"], "secs": r["secs"], "issues": []}
        out.append(e)
        if r["exit"] != 0:
            e["stderr"] = r["stderr"].strip()[:200]
            continue
        lines, m = read_graph(d)
        got = [graph_norm(l) for l in lines]
        issues = e["issues"]
        e["manifest"] = {"program": m.get("program"), "level": m.get("level"), "layer": m.get("layer"), "analyzed": m.get("analyzed"), "units": sorted(m.get("units", {}).keys())}
        if m.get("program") != name:
            issues.append(f"manifest program {m.get('program')!r}")
        if m.get("level") != "full":
            issues.append(f"manifest level {m.get('level')!r}")
        if sorted(m.get("units", {}).keys()) != [unit]:
            issues.append(f"manifest units {sorted(m.get('units', {}).keys())}")
        if m.get("analyzed") != [unit]:
            issues.append(f"manifest analyzed {m.get('analyzed')}")
        dump = lambda v: json.dumps(v, sort_keys=True)
        own_d = sorted(dump(v) for v in got if v["properties"].get("unit") == unit)
        own_f = sorted(dump(v) for v in full if v["properties"].get("unit") == unit)
        e["unit_lines"] = len(own_d)
        if own_d != own_f:
            issues.append(f"the unit's lines are not those of the full graph: {len(set(own_d) - set(own_f))} extra, {len(set(own_f) - set(own_d))} missing")
        units = sorted({v["properties"].get("unit") for v in got})
        e["units"] = units
        other = [u for u in units if u not in (unit, "shared", "links")]
        if other:
            issues.append(f"lines of other units: {other}")
        own_ids = {v["id"] for v in got if v["properties"].get("unit") == unit}
        shared_d = [v for v in got if v["properties"].get("unit") == "shared"]
        if any(v["id"] not in shared_full or dump(v) != dump(shared_full[v["id"]]) for v in shared_d):
            issues.append("a shared vertex is not the full graph's")
        ref = {v["end"]["id"] for v in full if v["type"] == "relationship" and v["properties"].get("unit") == unit and v["end"]["id"] in shared_full}
        got_shared = {v["id"] for v in shared_d}
        if got_shared != ref:
            issues.append(f"shared vertices are not those the unit uses: {sorted(got_shared - ref)} extra, {sorted(ref - got_shared)} missing")
        links_d = [v for v in got if v["properties"].get("unit") == "links"]
        got_edges = sorted(dump(v) for v in links_d if v["type"] == "relationship")
        want_edges = sorted(dump(v) for v in full if v["type"] == "relationship" and v["properties"].get("unit") == "links" and v["start"]["id"] in own_ids and (v["end"]["id"] in own_ids or v["end"]["id"] in routines))
        e["links"] = len(got_edges)
        if got_edges != want_edges:
            issues.append(f"links are not those within the unit: {len(set(got_edges) - set(want_edges))} extra, {len(set(want_edges) - set(got_edges))} missing")
        got_routines = sorted(dump(v) for v in links_d if v["type"] == "node")
        want_routines = sorted(dump(v) for v in full if v["type"] == "node" and v["labels"][0] == "Routine" and any(json.loads(x)["end"]["id"] == v["id"] for x in want_edges))
        if got_routines != want_routines:
            issues.append("the Routine vertices are not those of the links")
        nodes_d = {v["id"] for v in got if v["type"] == "node"}
        dangling = [v["properties"].get("id") for v in got if v["type"] == "relationship" and (v["start"]["id"] not in nodes_d or v["end"]["id"] not in nodes_d)]
        if dangling:
            issues.append(f"{len(dangling)} edges join vertices not in the drill graph")
        foreign_programs = [v["id"] for v in got if v["type"] == "node" and v["labels"][0] == "Program" and v["id"] not in {x["id"] for x in full if x["type"] == "node" and x["labels"][0] == "Program" and x["properties"].get("unit") == unit}]
        if foreign_programs:
            issues.append(f"Program vertices of other units: {foreign_programs}")
        if any(v["properties"].get("found") is False or v["properties"].get("not_found") for v in got):
            issues.append("a vertex with found: false or not_found")
        e["lines"] = len(got)
        e["shared"] = len(shared_d)
    return out


def step_levels(rn, project, phase, full_dir):
    """--level control and --level summary against the full graph (docs/ai/graph-export/README.md), and the
    literal SQL of EXECUTE IMMEDIATE. Control is the full graph without the reaching definitions
    (Definitions, DEFINES_INTO, REACHES); summary is the full graph cut down to the interface and
    the skeleton of the programs (summary_keeps)."""
    if not (full_dir / "manifest.json").exists():
        return {"skipped": "analyze did not write the base layer"}
    full_lines, full_manifest = read_graph(full_dir)
    full = [graph_norm(l) for l in full_lines]
    verbs = {v["id"]: v["properties"].get("verb") for v in full if v["type"] == "node" and v["labels"][0] == "Statement"}
    out = {"full": {"lines": len(full), "format": full_manifest.get("format"), "level": full_manifest.get("level"), "graph": full_manifest.get("graph", {}).get("file")}}
    ctl_dir = rn.out / f"control-{phase}"
    r = rn.run(["analyze", "--project", ".", "--level", "control", "-o", str(ctl_dir)])
    c = {"exit": r["exit"], "secs": r["secs"]}
    if r["exit"] == 0:
        lines, m = read_graph(ctl_dir)
        got = sorted(json.dumps(graph_norm(l), sort_keys=True) for l in lines)
        want = sorted(json.dumps(v, sort_keys=True) for v in full if not reaching(v))
        c.update({"level": m.get("level"), "lines": len(lines), "reaches_in_full": sum(1 for v in full if reaching(v)), "same_as_full_without_reaches": got == want})
        if got != want:
            c["issues"] = [f"{len(set(got) - set(want))} lines in control which the full graph without the reaching definitions does not have, {len(set(want) - set(got))} missing"]
    else:
        c["stderr"] = r["stderr"].strip()[:200]
    out["control"] = c
    sum_dir = rn.out / f"summary-{phase}"
    r = rn.run(["analyze", "--project", ".", "--level", "summary", "-o", str(sum_dir)])
    sm = {"exit": r["exit"], "secs": r["secs"]}
    if r["exit"] == 0:
        lines, m = read_graph(sum_dir)
        got = sorted(json.dumps(graph_norm(l), sort_keys=True) for l in lines)
        want = sorted(json.dumps(v, sort_keys=True) for v in full if summary_keeps(v, verbs))
        verts, edges = {}, {}
        for l in lines:
            v = json.loads(l)
            if v["type"] == "node":
                verts[v["labels"][0]] = verts.get(v["labels"][0], 0) + 1
            else:
                edges[v["label"]] = edges.get(v["label"], 0) + 1
        sm.update({"level": m.get("level"), "lines": len(lines), "vertices": verts, "edges": edges, "same_as_full_filtered": got == want})
        if got != want:
            sm["issues"] = [f"{len(set(got) - set(want))} lines in summary which the full graph filtered does not have, {len(set(want) - set(got))} missing"]
    else:
        sm["stderr"] = r["stderr"].strip()[:200]
    out["summary"] = sm
    out["dynamic_sql"] = literal_dynamic_sql(full_dir)
    return out


def step_analyze(rn, project, phase, base_dir, base_supported):
    target = rn.out / f"analyze-{phase}"
    r = rn.run(["analyze", "--project", ".", "-o", str(target)])
    out = {"full": {"exit": r["exit"], "secs": r["secs"]}}
    if r["stderr"].strip():
        out["full"]["stderr"] = r["stderr"].strip()[:300]
    if r["exit"] == 0:
        out["full"].update(analyze_graph(target))
    if base_supported:
        if base_dir is None:
            out["incremental"] = {"base": "none: the first layer is the base"}
        else:
            up = rn.out / f"upper-{phase}"
            start = now()
            b = rn.run(["analyze", "--project", ".", "--base", str(base_dir / "manifest.json"), "-o", str(up), "--apply-sql"])
            e = {"exit": b["exit"], "secs": round(now() - start, 3), "base": base_dir.name}
            if b["exit"] == 0:
                m = json.loads((up / "manifest.json").read_text())
                e["layer"] = m.get("layer")
                e["units"] = sorted(m.get("units", {}).keys())
                changes = json.loads((up / "changes.json").read_text())
                e["changes"] = {k: sorted(u["unit"] for u in changes.get(k, [])) for k in ("added", "changed", "removed")}
                e["files"] = sorted(p.name for p in up.iterdir())
                units_dir = up / "units"
                # The unit files: units/<unit>.jsonl, .jsonl.gz (format 3) or .cgu.gz (format 5).
                unit_name = lambda p: re.sub(r"\.(jsonl|jsonl\.gz|cgu\.gz|cgu)$", "", str(p.relative_to(units_dir)).replace("\\", "/"))
                e["written"] = sorted(unit_name(p) for p in units_dir.rglob("*") if p.is_file()) if units_dir.exists() else []
                upsert = up / "upsert.jsonl"
                if not upsert.exists():
                    upsert = up / "upsert.jsonl.gz"
                with (gzip.open(upsert, "rt", encoding="utf-8") if upsert.suffix == ".gz" else upsert.open(encoding="utf-8")) as f:
                    e["lines"] = sum(1 for _ in f) + sum(1 for _ in (up / "delete.jsonl").open())
            else:
                e["stderr"] = b["stderr"].strip()[:300]
            out["incremental"] = e
    else:
        out["incremental"] = {"pending": "analyze --base (the upper layer) is not in this build"}
    return out


# ---------------------------------------------------------------- mutations

def replace_in(path, old, new, count=1):
    text = path.read_text()
    n = text.count(old)
    if n != count:
        raise RuntimeError(f"{path.name}: expected {count} of {old!r}, found {n}")
    path.write_text(text.replace(old, new))


def insert_after(path, pattern, code_lines):
    """Inserts statements after the line which matches pattern, in fixed format at column 12."""
    lines = path.read_text().splitlines()
    for i, line in enumerate(lines):
        if re.search(pattern, line):
            seq = int(line[:6]) if line[:6].strip().isdigit() else 100
            new = []
            for k, code in enumerate(code_lines):
                new.append(f"{seq + 1 + k:06d}     {code}")
            lines[i + 1:i + 1] = new
            path.write_text("\n".join(lines) + "\n")
            return
    raise RuntimeError(f"{path.name}: no line matches {pattern!r}")


ORD012 = """\
000100* ORD012: SURCHARGE: a rush order (priority R) pays 5.00 more.
000110 IDENTIFICATION DIVISION.
000120 PROGRAM-ID. ORD012.
000130 DATA DIVISION.
000140 LINKAGE SECTION.
000150 COPY ORDHEAD.
000160 01 LK-RESULT.
000170     05 LK-SUBTOTAL PIC S9(7)V99 COMP-3.
000180     05 LK-TAX PIC S9(7)V99 COMP-3.
000190     05 LK-FREIGHT PIC S9(7)V99 COMP-3.
000200     05 LK-TOTAL PIC S9(7)V99 COMP-3.
000210 PROCEDURE DIVISION USING ORD-HEADER LK-RESULT.
000220     IF ORD-PRIORITY = "R"
000230         ADD 5.00 TO LK-TOTAL
000240     END-IF
000250     GOBACK.
000260 END PROGRAM ORD012.
"""


def mutate(project, pristine, phase):
    """The change of the AI in this phase."""
    if phase == "change-program":
        # ORD010: free freight from 300.00 on instead of 250.00.
        replace_in(project / "src/batch/ORD010.cbl", "IF LK-SUBTOTAL >= 250.00", "IF LK-SUBTOTAL >= 300.00")
        return "src/batch/ORD010.cbl: free freight from 300.00 on (was 250.00)"
    if phase == "change-copybook":
        # ORDHEAD: a new field, the priority of the order; the programs which copy it all get it.
        p = project / "copy/ORDHEAD.cpy"
        lines = p.read_text().splitlines()
        for i, line in enumerate(lines):
            if re.search(r"05\s+ORD-CLASS\b", line):
                seq = line[:6]
                lines.insert(i + 1, f"{seq}     05 ORD-PRIORITY PIC X(1).")
                break
        else:
            raise RuntimeError("ORDHEAD: no ORD-CLASS")
        p.write_text("\n".join(lines) + "\n")
        return "copy/ORDHEAD.cpy: new field 05 ORD-PRIORITY PIC X(1) after ORD-CLASS"
    if phase == "delete-program":
        # ORD009 (PROMO) is deleted; ORD003 no longer calls it; the test of the promotion goes.
        (project / "src/batch/ORD009.cbl").unlink()
        p = project / "src/batch/ORD003.cbl"
        text = p.read_text()
        new = re.sub(r"(?m)^(?:\d{6} )?.*CALL \"ORD009\".*\n", "", text)
        if new == text:
            raise RuntimeError("ORD003: no CALL ORD009")
        p.write_text(new)
        replace_in(project / "src/tests/TESTORD.cbl", "if line-amount(1) not = 50.00", "if line-amount(1) not = 75.00")
        return "deleted src/batch/ORD009.cbl; ORD003 no longer calls it; TESTORD expects 75.00 for the books"
    if phase == "add-program":
        # ORD012 SURCHARGE: a new program, called by ORD001 for a rush order (priority R).
        (project / "src/batch/ORD012.cbl").write_text(ORD012)
        insert_after(project / "src/batch/ORD001.cbl", r"MOVE ORDER-RAW\(17:1\) TO ORD-CLASS", ["MOVE ORDER-RAW(52:1) TO ORD-PRIORITY"])
        insert_after(project / "src/batch/ORD001.cbl", r'CALL "ORD004" USING', ['CALL "ORD012" USING ORD-HEADER LK-RESULT'])
        data = project / "data/orders.dat"
        lines = data.read_text().splitlines()
        for i, l in enumerate(lines):
            if l.startswith("ORD00002"):
                lines[i] = l[:51] + "R" + l[52:]
        data.write_text("\n".join(lines) + "\n")
        return "new src/batch/ORD012.cbl SURCHARGE (priority R pays 5.00 more); ORD001 reads the priority and calls it; ORD00002 is a rush order"
    if phase == "mistake-in-copybook":
        # The AI breaks a picture in ORDLINE: no period, so the programs which copy it do not parse.
        replace_in(project / "copy/ORDLINE.cpy", "PIC 9(3).", "PIC 9(3")
        return "copy/ORDLINE.cpy: an invalid picture (PIC 9(3 without its period) in LINE-QTY"
    if phase == "fixed":
        shutil.copy(pristine / "copy/ORDLINE.cpy", project / "copy/ORDLINE.cpy")
        return "copy/ORDLINE.cpy: the picture of LINE-QTY is PIC 9(3). again"
    raise RuntimeError(phase)


PHASES = [
    ("initial", "the project as gen.py writes it"),
    ("change-program", "the AI changes a program"),
    ("change-copybook", "the AI changes a copybook"),
    ("delete-program", "the AI deletes a program"),
    ("add-program", "the AI adds a program"),
    ("mistake-in-copybook", "the AI breaks a copybook"),
    ("fixed", "the AI fixes it"),
]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--binary", required=True, help="the cobaltite binary")
    ap.add_argument("--work", default="/tmp/ai-loop-drill", help="the folder of the run")
    ap.add_argument("--report", default=str(HERE / "report"), help="where report.json and report.md go")
    ap.add_argument("--no-arcadedb", action="store_true", help="do not start ArcadeDB")
    ap.add_argument("--clang", default=shutil.which("clang"), help="clang for compile --coverage (default: on the PATH)")
    ap.add_argument("--native-lib", help="the runtime library of compiled programs (default: libcobaltite_native.a beside --binary)")
    ap.add_argument("--jacoco", help="a folder with org.jacoco.agent-*-runtime.jar and org.jacoco.cli-*-nodeps.jar, for Java coverage")
    args = ap.parse_args()

    binary = Path(args.binary).resolve()
    native_lib = args.native_lib or str(binary.parent / ("cobaltite_native.lib" if os.name == "nt" else "libcobaltite_native.a"))
    jacoco = None
    if args.jacoco:
        folder = Path(args.jacoco)
        agents, clis = sorted(folder.glob("org.jacoco.agent-*-runtime.jar")), sorted(folder.glob("org.jacoco.cli-*-nodeps.jar"))
        if agents and clis:
            jacoco = (agents[-1].resolve(), clis[-1].resolve())
    work = Path(args.work)
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    project = work / "orders"
    pristine = work / "pristine"
    gen = subprocess.run([sys.executable, str(HERE / "gen.py"), "--out", str(project)], capture_output=True, text=True)
    if gen.returncode != 0:
        print(gen.stdout + gen.stderr, file=sys.stderr)
        return 1
    shutil.copytree(project, pristine)
    (project / "out").mkdir(exist_ok=True)
    out = work / "out"
    out.mkdir()
    rn = Runner(binary, project, out)

    report = {"version": 1, "date": time.strftime("%Y-%m-%d %H:%M:%S"), "binary": str(binary), "machine": os.uname().nodename if hasattr(os, "uname") else "", "project": {"files": sum(1 for p in project.rglob("*") if p.is_file()), "programs": len(sources(project)), "copybooks": len(list((project / "copy").glob("*.cpy"))), "tests": len(list((project / "src/tests").glob("*.cbl"))), "sql_programs": len(list((project / "src/sql").glob("*.cbl")))}, "probes": [], "phases": []}

    # What the tools of this build do, told once.
    help_run = rn.run(["help"])
    help_text = help_run["stdout"] + help_run["stderr"]
    base_supported = "--base" in help_text
    report["probes"].append({"name": "analyze --base", "in_the_build": base_supported})
    files = sources(project)
    pr = rn.run(["format", "--project", ".", "--check", files[0]])
    report["probes"].append({"name": "format --project .", "exit": pr["exit"], "stderr": pr["stderr"].strip().splitlines()[0] if pr["stderr"].strip() else ""})
    pr = rn.run(["test", "--json", "--project", ".", "-report:noprintfile", "src/tests/TESTMATH.cbl", *[f for f in files if f != "src/tests/TESTMATH.cbl"]])
    report["probes"].append({"name": "test with another suite among the other sources", "exit": pr["exit"], "stderr": pr["stderr"].strip().splitlines()[0] if pr["stderr"].strip() else ""})
    pr = rn.run(["analyze", "--project", ".", "--program", "NOSUCH", "-o", str(out / "program-none")])
    report["probes"].append({"name": "analyze --program of a program not in the project", "exit": pr["exit"], "stderr": pr["stderr"].strip().splitlines()[0] if pr["stderr"].strip() else ""})
    pr = rn.run(["analyze", "--project", ".", "--program", "ORD001", "--level", "summary", "-o", str(out / "program-summary")])
    report["probes"].append({"name": "analyze --program with --level summary", "exit": pr["exit"], "stderr": pr["stderr"].strip().splitlines()[0] if pr["stderr"].strip() else ""})
    report["tools"] = {"clang": args.clang, "native_lib": native_lib, "jacoco": [str(p) for p in jacoco] if jacoco else None}
    # The IDs which check --json gave, for the report: from the code's table.
    report["ids"] = {"source": "cobaltite_semantics::ids and cobaltite_lint rules"}

    arc, arc_report = None, None
    if not args.no_arcadedb:
        env, arc_report = start_arcadedb(REPO, report)
        report["arcadedb_start"] = arc_report
        if env:
            arc = Arcade(env["COBALTITE_ARCADEDB"], env["COBALTITE_ARCADEDB_IMPORT"])
            report["import_dir"] = env["COBALTITE_ARCADEDB_IMPORT"]

    prev_phase = None
    for i, (phase, description) in enumerate(PHASES):
        print(f"== {phase}: {description}", flush=True)
        change = description if phase == "initial" else mutate(project, pristine, phase)
        entry = {"name": phase, "change": change, "steps": {}}
        start = now()
        entry["steps"]["check"] = step_check(rn, project, phase)
        entry["steps"]["lint"] = step_lint(rn, project, phase)
        entry["steps"]["format"] = step_format(rn, project, phase)
        entry["steps"]["run"] = step_run(rn, project, phase, coverage=True)
        entry["steps"]["test"] = step_tests(rn, project, phase)
        entry["steps"]["compiled"] = step_compiled(rn, project, phase, args.clang, native_lib)
        entry["steps"]["java_coverage"] = step_java_coverage(rn, project, phase, jacoco)
        entry["steps"]["java_batch"] = step_java_batch(rn, project, phase, jacoco, entry["steps"]["run"])
        base_dir = out / f"analyze-{prev_phase}" if prev_phase else None
        entry["steps"]["analyze"] = step_analyze(rn, project, phase, base_dir, base_supported)
        entry["steps"]["layout"] = step_layout(rn, project, phase, entry["steps"]["analyze"]["full"])
        entry["steps"]["levels"] = step_levels(rn, project, phase, out / f"analyze-{phase}")
        entry["steps"]["program"] = step_program_drill(rn, project, phase, out / f"analyze-{phase}")
        if arc is not None:
            if i == 0:
                entry["steps"]["arcadedb"] = arcadedb_base(arc, out / f"analyze-{phase}", report)
            elif entry["steps"]["analyze"].get("incremental", {}).get("exit") == 0:
                entry["steps"]["arcadedb"] = arcadedb_apply(arc, out / f"upper-{phase}", UPPER_CHECKS.get(phase, []), report)
            else:
                entry["steps"]["arcadedb"] = {"skipped": "no upper layer"}
        prev_phase = phase
        entry["secs"] = round(now() - start, 3)
        report["phases"].append(entry)
        print(f"   {entry['secs']}s: check {entry['steps']['check']['exit']}, lint {entry['steps']['lint']['exit']}, format {entry['steps']['format']['check_exit']}->{entry['steps']['format'].get('format_exit', '')}, run {entry['steps']['run']['exit']} ({entry['steps']['run'].get('end')}), tests {[t['exit'] for t in entry['steps']['test']]}, compiled {entry['steps']['compiled'].get('compile_exit', 'skipped')}/{entry['steps']['compiled'].get('run_exit', '-')}, java {[x['exit'] for x in entry['steps']['java_coverage']] if isinstance(entry['steps']['java_coverage'], list) else 'skipped'}, analyze {entry['steps']['analyze']['full']['exit']}, layout {entry['steps']['layout'].get('mismatch', 'skipped')}, jacoco {entry['steps']['java_batch'].get('map', {}).get('exit', entry['steps']['java_batch'].get('translate_exit', 'skipped'))}, levels {entry['steps']['levels'].get('control', {}).get('same_as_full_without_reaches', 'skipped')}/{entry['steps']['levels'].get('summary', {}).get('same_as_full_filtered', '-')}/{len(entry['steps']['levels'].get('dynamic_sql', {}).get('issues', []))}, program {[len(x['issues']) for x in entry['steps']['program']] if isinstance(entry['steps']['program'], list) else 'skipped'}, json {sum(len(s.get('problems', [])) for s in (entry['steps']['check'], entry['steps']['lint'], entry['steps']['run']) + tuple(entry['steps']['test']))}", flush=True)

    if arc is not None:
        try:
            arc.server(f"drop database {DB}")
        except Exception:
            pass
    report_dir = Path(args.report)
    report_dir.mkdir(parents=True, exist_ok=True)
    (report_dir / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    (report_dir / "report.md").write_text(markdown(report))
    print(f"report: {report_dir / 'report.json'} and report.md")
    return 0


def markdown(report):
    """A summary of the report, for reading: the times of each operation and what came of it."""
    lines = ["# AI loop rehearsal: Harbor Books", "", f"Run of {report['date']} with `{report['binary']}` on `{report['machine']}`.", "", f"Project: {report['project']['programs']} programs, {report['project']['copybooks']} copybooks, {report['project']['tests']} test suites, {report['project']['sql_programs']} SQL programs.", ""]
    lines += ["## Times (seconds)", "", "| Phase | check | lint | format | run + coverage | test (3 suites) | analyze | analyze --base | phase |", "|---|---|---|---|---|---|---|---|---|"]
    for p in report["phases"]:
        s = p["steps"]
        fmt = s["format"]["check_secs"] + s["format"].get("format_secs", 0) + (0 if s["format"]["check_exit"] != 1 else 0)
        tests = round(sum(t["secs"] for t in s["test"]), 3)
        inc = s["analyze"].get("incremental", {})
        inc_s = inc["secs"] if "secs" in inc else ("-" if "base" in inc else "pending")
        lines.append(f"| {p['name']} | {s['check']['secs']} | {s['lint']['secs']} | {round(fmt, 3)} | {s['run']['secs']} | {tests} | {s['analyze']['full']['secs']} | {inc_s} | {p['secs']} |")
    lines += ["", "## Exits and JSON", "", "| Phase | check | lint | format | run | end | tests | analyze |", "|---|---|---|---|---|---|---|---|"]
    for p in report["phases"]:
        s = p["steps"]
        fmt = f"{s['format']['check_exit']}/{s['format'].get('format_exit', '-')}"
        tests = " ".join(f"{t['suite'][4:]}:{t['exit']}" for t in s["test"])
        lines.append(f"| {p['name']} | {s['check']['exit']} | {s['lint']['exit']} | {fmt} | {s['run']['exit']} | {s['run'].get('end')} | {tests} | {s['analyze']['full']['exit']} |")
    lines += ["", "## Compiled and Java coverage", "", "| Phase | compile | compiled run | same counts as run | Java suites | JaCoCo files of COBOL |", "|---|---|---|---|---|---|"]
    for p in report["phases"]:
        c = p["steps"].get("compiled", {})
        j = p["steps"].get("java_coverage", [])
        comp = c.get("skipped") and "skipped" or f"{c.get('compile_exit')} ({c.get('compile_secs')} s)"
        ran = "-" if "run_exit" not in c else f"{c['run_exit']} ({c['run_secs']} s)"
        js = "skipped" if isinstance(j, dict) else " ".join(f"{x['suite'][4:]}:{x['exit']}" for x in j)
        cobol = "-" if isinstance(j, dict) else sum(len(x.get("cobol_files", [])) for x in j)
        lines.append(f"| {p['name']} | {comp} | {ran} | {c.get('same_counts_as_run', '-')} | {js} | {cobol} |")
    lines += ["", "## Graph offsets and Java coverage mapped to COBOL", "", "| Phase | layout matched/items (differ, missing) | Java batch translate | Java run same output | statements matched / differ / missed (code, no code) | procedures matched / differ / missed | branches matched / differ / missed (code, no code) |", "|---|---|---|---|---|---|---|"]
    for p in report["phases"]:
        s = p["steps"]
        l = s.get("layout", {})
        b = s.get("java_batch", {})
        lay = "skipped" if "skipped" in l else f"{l.get('matched', 0)}/{l.get('items', 0)}: {l.get('mismatch', 0)} differ, {l.get('missing_in_graph', 0) + l.get('missing_in_layout', 0)} missing"
        c = b.get("compare")
        if not c:
            lines.append(f"| {p['name']} | {lay} | {b.get('translate_exit', 'skipped')} | {'-' if 'run' not in b else b['run'].get('same_output_as_run')} | {b.get('skipped', b.get('issues', b.get('map', {}).get('stderr', '-')))} | | |")
            continue
        miss = lambda part: f"{c['missing_with_java_code'][part]}/{c['missing_without_java_code'][part]}"
        lines.append(f"| {p['name']} | {lay} | {b['translate_exit']} | {b['run'].get('same_output_as_run')} | {c['matched']['statements']} / {c['count_differs']['statements']} / {miss('statements')} | {c['matched']['procedures']} / {c['count_differs']['procedures']} / {len(c['missing_procedures'])} | {c['matched']['branches']} / {c['count_differs']['branches']} / {miss('branches')} |")
    lines += ["", "## Graph levels and literal dynamic SQL", "", "| Phase | format | full lines | control lines | full without Definitions, DEFINES_INTO, REACHES = control | summary lines | summary = full filtered | literal EXECUTE IMMEDIATE edges | issues |", "|---|---|---|---|---|---|---|---|---|"]
    for p in report["phases"]:
        lv = p["steps"].get("levels") or {}
        if "skipped" in lv:
            lines.append(f"| {p['name']} | skipped | | | | | | | {lv['skipped']} |")
            continue
        c, sm, d = lv.get("control", {}), lv.get("summary", {}), lv.get("dynamic_sql", {})
        dyn = "; ".join(f"{x['id']}: {' '.join(l + ' ' + e for l, e in x['edges'])}" for x in d.get("statements", [])) or "-"
        issues = (c.get("issues", []) + sm.get("issues", []) + d.get("issues", []))[:4]
        lines.append(f"| {p['name']} | {lv['full'].get('format')} | {lv['full'].get('lines')} | {c.get('lines', '-')} | {c.get('same_as_full_without_reaches')} | {sm.get('lines', '-')} | {sm.get('same_as_full_filtered')} | {dyn} | {'; '.join(issues) or 'none'} |")
    lines += ["", "## JSON documents: bytes and fields", "", "| Phase | check bytes | lint bytes | run bytes | test suites (bytes) | fields checked | problems |", "|---|---|---|---|---|---|---|"]
    for p in report["phases"]:
        s = p["steps"]
        tests = ", ".join(f"{t['suite'][4:]}:{t['bytes']}" for t in s["test"])
        docs = [s["check"], s["lint"], s["run"]] + list(s["test"])
        fields = sum(1 for d in docs if d.get("json")) / len(docs)
        probs = sum(len(d.get("problems", [])) for d in docs)
        lines.append(f"| {p['name']} | {s['check']['bytes']} | {s['lint']['bytes']} | {s['run']['bytes']} | {tests} | {sum(1 for d in docs if d.get('json'))}/{len(docs)} parsed | {probs} |")
    lines += ["", "## Graph drill-down: analyze --program", "", "| Phase | program | unit lines | shared | links | lines | manifest | issues |", "|---|---|---|---|---|---|---|---|"]
    for p in report["phases"]:
        d = p["steps"].get("program")
        if not isinstance(d, list):
            lines.append(f"| {p['name']} | skipped | | | | | | {d.get('skipped', '-') if isinstance(d, dict) else '-'} |")
            continue
        for e in d:
            m = e.get("manifest", {})
            man = f"{m.get('program')}/{m.get('level')}/{len(m.get('units', []))} unit"
            lines.append(f"| {p['name']} | {e['program']} | {e.get('unit_lines', '-')} | {e.get('shared', '-')} | {e.get('links', '-')} | {e.get('lines', '-')} | {man} | {'; '.join(e['issues'][:3]) or 'none'} |")
    lines += ["", "## Diagnostics", "", "| Phase | check total (copybook/with chain) | lint total | issues |", "|---|---|---|---|"]
    for p in report["phases"]:
        c = p["steps"]["check"].get("diagnostics", {})
        l = p["steps"]["lint"].get("diagnostics", {})
        issues = (c.get("issues", []) + l.get("issues", []))[:6]
        lines.append(f"| {p['name']} | {c.get('total', 0)} ({c.get('copybook', 0)}/{c.get('copybook_with_chain', 0)}) | {l.get('total', 0)} | {'; '.join(issues) or 'none'} |")
    lines.append("")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    sys.exit(main())
