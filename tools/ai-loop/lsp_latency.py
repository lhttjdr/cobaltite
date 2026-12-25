#!/usr/bin/env python3
"""The latency of the language server per edit, on programs of 1,000, 3,000, 10,000 and 30,000 lines
(docs/execution/performance.md, "Language server: latency per edit").

For each size it writes a made-up Pro*COBOL repository for Micro Focus with
`parse_speed write-corpus` (as `measure.py` does), starts `cobaltite-lsp` on it, and talks to it
on standard input and output as an editor does:

- `didOpen` of the first program, then the time until its `publishDiagnostics`;
- once the server is idle (the rest of the project read in the background): `documentSymbol`,
  `definition` on a data name, `hover` and `completion`, each answered or refused;
- small edits at the start (a data item after WORKING-STORAGE SECTION), the middle (a
  statement after the sentence nearest the middle of the file) and the end (a statement after
  the last sentence), each sent as `didChange` with the whole text, as the server asks for;
  the time until `publishDiagnostics` of that version. The server waits until nothing has come
  from the editor for as long as the last analysis of the document took, between 50 and 250 ms
  (`pause_for` in apps/cobaltite-lsp/src/lib.rs), before it analyzes, so that much of each
  latency is the wait;
- typing: edits in the middle, `--gap` ms apart (eight at a time, `--rounds` times), and the
  time from the last of them to its `publishDiagnostics`; also how many of the edits before it
  were analyzed (and published) although another edit followed;
- an edit followed at once by `definition`, which makes the server analyze without waiting;
- the peak memory (VmHWM) of the server.

Then `lsp_phases` (an example of cobaltite-lsp) takes the same versions of the text, in the same
order, through the same calls of the backend as the server, each timed: dropping the version
before, parsing with what was kept, the semantic model, the names, the index entry of the file
and the check of its calls. What the server's latency has beyond these and the wait is "other".

It writes `lsp-latency.json` and `lsp-latency.md` to `--report`.

    python3 tools/ai-loop/lsp_latency.py --lsp target/release/cobaltite-lsp \
      --phases target/release/examples/lsp_phases \
      --parse-speed target/release/examples/parse_speed --work /tmp/lsp-latency --report tools/ai-loop/report
"""

import argparse
import json
import os
import queue
import re
import shutil
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

TOML = """[project]
name = "corpus"
sources = ["."]

[source]
format = "fixed"
dialect = "mf"
sql = "oracle"

[copybooks]
paths = ["copy"]
expand = true
"""

# (name, programs, lines a program): fewer programs than measure.py, as only one is edited; the
# others are only read in the background.
CORPORA = [("1k", 8, 1000), ("3k", 8, 3000), ("10k", 4, 10000), ("30k", 2, 30000)]
TYPED = 8  # edits in one burst of typing


class Server:
    """cobaltite-lsp on pipes, with a thread which reads what it sends."""

    def __init__(self, binary, log):
        self.p = subprocess.Popen([binary, "--stdio"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(log, "w"))
        self.messages = queue.Queue()
        self.id = 0
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        out = self.p.stdout
        while True:
            length = None
            while True:
                line = out.readline()
                if not line:
                    self.messages.put((time.monotonic(), None))
                    return
                line = line.strip()
                if not line:
                    break
                if line.lower().startswith(b"content-length:"):
                    length = int(line.split(b":")[1])
            body = out.read(length)
            self.messages.put((time.monotonic(), json.loads(body)))

    def send(self, message):
        body = json.dumps(message).encode()
        self.p.stdin.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
        self.p.stdin.flush()

    def tell(self, method, params):
        self.send({"jsonrpc": "2.0", "method": method, "params": params})

    def ask(self, method, params):
        self.id += 1
        self.send({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params})
        return self.id

    def wait(self, test, timeout=3600):
        """The time and message of the first which passes `test`; requests of the server are
        answered with null."""
        end = time.monotonic() + timeout
        while True:
            t, m = self.messages.get(timeout=max(0.1, end - time.monotonic()))
            if m is None:
                raise RuntimeError("the server stopped")
            if "method" in m and "id" in m:
                self.send({"jsonrpc": "2.0", "id": m["id"], "result": None})
                continue
            if test(m):
                return t, m

    def response(self, id, timeout=3600):
        return self.wait(lambda m: m.get("id") == id and "method" not in m, timeout)

    def diagnostics(self, uri, version, timeout=3600):
        def test(m):
            if m.get("method") != "textDocument/publishDiagnostics":
                return False
            p = m["params"]
            return p["uri"] == uri and p.get("version") == version
        return self.wait(test, timeout)

    def cpu(self):
        """User and system time of the server so far, in clock ticks."""
        fields = Path(f"/proc/{self.p.pid}/stat").read_text().rsplit(")", 1)[1].split()
        return int(fields[11]) + int(fields[12])

    def idle(self, quiet=1.0, timeout=1800):
        """Waits until the server has used no CPU for `quiet` seconds; the seconds waited."""
        start = time.monotonic()
        last, since = self.cpu(), time.monotonic()
        while time.monotonic() - start < timeout:
            time.sleep(0.05)
            now = self.cpu()
            if now != last:
                last, since = now, time.monotonic()
            elif time.monotonic() - since >= quiet:
                break
        return round(time.monotonic() - start - quiet, 3)

    def memory(self):
        text = Path(f"/proc/{self.p.pid}/status").read_text()
        field = lambda name: int(re.search(rf"^{name}:\s+(\d+)", text, re.M).group(1))
        return field("VmRSS"), field("VmHWM")

    def stop(self):
        try:
            id = self.ask("shutdown", None)
            self.response(id, 60)
            self.tell("exit", None)
            self.p.wait(30)
        except Exception:
            self.p.kill()


def is_header(line):
    return len(line) > 8 and "*" not in line[:7] and line[7] != " " and line.rstrip().endswith(".") and " " not in line[7:].strip()


def is_statement_end(line):
    body = line[7:72].strip() if len(line) > 7 else ""
    up = body.upper()
    return (len(line) > 7 and line[6] not in "*/" and body.endswith(".") and not is_header(line)
            and not up.startswith(("END PROGRAM", "PROCEDURE DIVISION", "EXIT PROGRAM", "GOBACK", "STOP RUN")))


def procedure_line(lines):
    return next((i for i, l in enumerate(lines) if "PROCEDURE DIVISION" in l.upper()), 0)


def edit(text, where, n):
    """The text after a small edit; the line where it was made."""
    lines = text.split("\n")
    procedure = procedure_line(lines)
    if where == "start":
        i = next(i for i, l in enumerate(lines) if "WORKING-STORAGE SECTION" in l.upper())
        lines.insert(i + 1, f"       01  WS-ADDED-{n:04}               PIC X(10) VALUE SPACES.")
        return "\n".join(lines), i + 1
    if where == "middle":
        start = max(len(lines) // 2, procedure + 1)
        i = next(i for i in range(start, len(lines)) if is_statement_end(lines[i]))
    else:
        i = next(i for i in range(len(lines) - 1, procedure, -1) if is_statement_end(lines[i]))
    lines.insert(i + 1, f"           DISPLAY 'EDIT {where.upper()} {n}'.")
    return "\n".join(lines), i + 1


def data_name_use(text):
    """The line and column of a data name in the procedure division which the file defines."""
    lines = text.split("\n")
    procedure = procedure_line(lines)
    names = set()
    for l in lines[:procedure]:
        m = re.match(r"^.{6} +(01|05|10|77) +([A-Z0-9-]+)", l.upper())
        if m and m.group(2) != "FILLER":
            names.add(m.group(2))
    for i in range(procedure + 1, len(lines)):
        for m in re.finditer(r"[A-Z0-9][A-Z0-9-]*", lines[i].upper()):
            if m.group(0) in names and m.start() >= 7:
                return i, m.start() + 1
    return procedure + 1, 12


# The file which marks a folder made by this script as --work (see main).
MARK = ".lsp-latency-work"


def ms(a, b):
    return round((b - a) * 1000, 3)


def measure(a, name, programs, lines):
    root = Path(a.work) / name
    subprocess.run([a.parse_speed, "write-corpus", str(root), str(programs), str(lines)], check=True, capture_output=True)
    (root / "cobaltite.toml").write_text(TOML)
    root = root.resolve()
    files = sorted(p for p in root.glob("*.cbl"))
    if not files:
        files = sorted(p for p in root.rglob("*") if p.suffix.lower() in (".cbl", ".cob", ".pco") and "copy" not in p.parts)
    path = files[0]
    uri = path.as_uri()
    text = path.read_text()
    texts = root / "texts"
    texts.mkdir(exist_ok=True)
    sent = []  # the versions of the text, in the order sent

    def keep(t):
        f = texts / f"{len(sent):03}.cbl"
        f.write_text(t)
        sent.append(str(f))

    out = {"name": name, "file": path.name, "lines": len(text.splitlines()), "programs": len(files), "edits": [], "requests": [], "forced": [], "typing": []}
    server = Server(a.lsp, root / "server.log")
    try:
        id = server.ask("initialize", {"processId": os.getpid(), "rootUri": root.as_uri(), "capabilities": {},
                                       "workspaceFolders": [{"uri": root.as_uri(), "name": name}]})
        server.response(id, 60)
        server.tell("initialized", {})
        version = 1
        keep(text)
        t0 = time.monotonic()
        server.tell("textDocument/didOpen", {"textDocument": {"uri": uri, "languageId": "cobol", "version": version, "text": text}})
        t1, m = server.diagnostics(uri, version)
        out["open_ms"] = ms(t0, t1)
        out["open_diagnostics"] = len(m["params"]["diagnostics"])
        out["open_rss_kb"] = server.memory()[0]
        out["index_wait_s"] = server.idle(quiet=2.0)

        line, column = data_name_use(text)
        out["position"] = {"line": line, "character": column}
        at = {"textDocument": {"uri": uri}, "position": {"line": line, "character": column}}
        for method, params in [("textDocument/documentSymbol", {"textDocument": {"uri": uri}}), ("textDocument/definition", at),
                               ("textDocument/hover", at), ("textDocument/completion", at)]:
            times, answer = [], None
            for _ in range(3):
                t0 = time.monotonic()
                t1, r = server.response(server.ask(method, params))
                times.append(ms(t0, t1))
                answer = r
            result = answer.get("result")
            out["requests"].append({
                "method": method, "median_ms": statistics.median(times),
                "answer": "error " + str(answer["error"]["code"]) + ": " + answer["error"]["message"] if "error" in answer
                else ("null" if result is None else f"{len(result) if isinstance(result, list) else 1} item(s)"),
            })

        for where in ("start", "middle", "end"):
            for n in range(1, a.rounds + 1):
                text, at_line = edit(text, where, n + 100 * version)
                version += 1
                keep(text)
                t0 = time.monotonic()
                server.tell("textDocument/didChange", {"textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": text}]})
                t1, m = server.diagnostics(uri, version)
                tail = server.idle(quiet=0.3)
                out["edits"].append({"where": where, "round": n, "version": version, "line": at_line, "latency_ms": ms(t0, t1),
                                     "diagnostics": len(m["params"]["diagnostics"]), "busy_after_s": tail})
            # An edit, and at once a question which needs the analysis: no wait.
            text, at_line = edit(text, where, 900 + version)
            version += 1
            keep(text)
            t0 = time.monotonic()
            server.tell("textDocument/didChange", {"textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": text}]})
            p = {"textDocument": {"uri": uri}, "position": {"line": line, "character": column}}
            t1, r = server.response(server.ask("textDocument/definition", p))
            server.idle(quiet=0.3)
            out["forced"].append({"where": where, "version": version, "line": at_line, "definition_ms": ms(t0, t1),
                                  "answer": "error" if "error" in r else f"{len(r.get('result') or [])} location(s)"})
        # Typing: edits `--gap` ms apart; the analyses begun before the last edit are wasted.
        for n in range(1, a.rounds + 1):
            first = version + 1
            for k in range(TYPED):
                text, at_line = edit(text, "middle", 5000 + 100 * n + k)
                version += 1
                keep(text)
                t0 = time.monotonic()
                server.tell("textDocument/didChange", {"textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": text}]})
                if k + 1 < TYPED:
                    time.sleep(a.gap / 1000)
            published = set()

            def last(m):
                if m.get("method") != "textDocument/publishDiagnostics" or m["params"]["uri"] != uri:
                    return False
                published.add(m["params"].get("version"))
                return m["params"].get("version") == version
            t1, m = server.wait(last)
            server.idle(quiet=0.3)
            out["typing"].append({"round": n, "versions": [first, version], "gap_ms": a.gap, "latency_ms": ms(t0, t1),
                                  "wasted": len([v for v in published if v is not None and first <= v < version])})
        out["rss_kb"], out["hwm_kb"] = server.memory()
    finally:
        server.stop()

    # The same versions through the same calls of the backend, phase by phase.
    p = subprocess.run([a.phases, str(path)] + sent, capture_output=True, text=True, check=True)
    rows = [json.loads(l) for l in p.stdout.splitlines() if l.startswith("{")]
    phases = {r["version"]: r for r in rows if r["kind"] == "version"}
    out["phases_hwm_kb"] = next((r["hwm_kb"] for r in rows if r["kind"] == "memory"), None)
    out["phases_open"] = phases.get(0)
    # Version numbers of the server start at 1; those of lsp_phases at 0.
    for e in out["edits"]:
        e["phases"] = phases.get(e["version"] - 1)
    for e in out["forced"]:
        e["phases"] = phases.get(e["version"] - 1)
    shutil.rmtree(texts, ignore_errors=True)
    return out


def split(e):
    """The latency of an edit taken apart: parse, model, names, index entry, call check, and the
    wait with the rest. The wait depends on the analysis before (`pause_for`), which the server
    does not report, so it is not taken apart from the rest."""
    ph = e["phases"] or {}
    parts = {k: ph.get(f"{k}_ms", 0) for k in ("drop", "parse", "model", "names", "index", "link")}
    total = e.get("latency_ms", e.get("definition_ms"))
    work = sum(v for k, v in parts.items() if k != "drop")
    return {"total": total, **parts, "wait": round(total - work, 3)}


def med(values):
    values = [v for v in values if v is not None]
    return round(statistics.median(values), 1) if values else None


def markdown(report):
    out = [f"# Language server: latency per edit. Measurements\n",
           f"Made {report['when']} with `{report['lsp']}` (`tools/ai-loop/lsp_latency.py`).\n",
           "## Latency of an edit until publishDiagnostics, medians in ms\n",
           "The server waits after the last message, as long as the last analysis of the document took (50 to 250 ms), before it analyzes. `drop` (the version before released) happens during that wait. "
           "`parse`, `model`, `names`, `index` (the index entry: programs, calls, copies, tables, messages, call summaries) and `calls` (the call check) are of `lsp_phases` on the same versions; `wait and other` is what the server's latency has beyond them.\n",
           "| Size | Where | Line | Latency | Parse (kept) | Model | Names | Index | Calls | Wait and other | Drop | Diagnostics |",
           "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in report["corpora"]:
        for where in ("start", "middle", "end"):
            es = [e for e in c["edits"] if e["where"] == where]
            parts = [split(e) for e in es]
            row = [c["name"], where, str(es[0]["line"] + 1) if es else ""]
            row += [str(med([p[k] for p in parts])) for k in ("total", "parse", "model", "names", "index", "link", "wait", "drop")]
            row.append(str(es[-1]["diagnostics"]) if es else "")
            out.append("| " + " | ".join(row) + " |")
    out += ["", f"## Typing: {TYPED} edits in the middle, a gap apart\n",
            "Latency: from the last edit to its publishDiagnostics (lowest to highest of the rounds). Wasted: the edits before the last which were analyzed and published anyway (of " + str(TYPED - 1) + ").\n",
            "| Size | Gap (ms) | Latency (ms) | Wasted |", "|---|---|---|---|"]
    for c in report["corpora"]:
        ts = c.get("typing") or []
        if ts:
            lat = sorted(t["latency_ms"] for t in ts)
            out.append(f"| {c['name']} | {ts[0]['gap_ms']} | {round(lat[0])}–{round(lat[-1])} | {', '.join(str(t['wasted']) for t in ts)} |")
    out += ["", "## Open, requests, memory\n",
            "| Size | Lines | Programs | Open (ms) | Background read (s) | documentSymbol | definition | hover | completion | Edit + definition at once (median ms) | RSS after open | Peak RSS (server) | Peak RSS (lsp_phases) |",
            "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in report["corpora"]:
        req = {r["method"].split("/")[1]: r for r in c["requests"]}
        cell = lambda k: f"{req[k]['median_ms']} ms ({req[k]['answer']})" if k in req else ""
        out.append("| " + " | ".join([c["name"], str(c["lines"]), str(c["programs"]), str(c["open_ms"]), str(c["index_wait_s"]),
                                      cell("documentSymbol"), cell("definition"), cell("hover"), cell("completion"),
                                      str(med([f["definition_ms"] for f in c["forced"]])),
                                      f"{c['open_rss_kb']} KB", f"{c['hwm_kb']} KB", f"{c['phases_hwm_kb']} KB"]) + " |")
    return "\n".join(out) + "\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--lsp", required=True)
    ap.add_argument("--phases", required=True)
    ap.add_argument("--parse-speed", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--report", required=True)
    ap.add_argument("--rounds", type=int, default=3, help="edits at each place")
    ap.add_argument("--only", help="one size: 1k, 3k, 10k or 30k")
    ap.add_argument("--gap", type=int, default=150, help="ms between the edits of typing")
    a = ap.parse_args()
    a.lsp, a.phases, a.parse_speed = (str(Path(x).resolve()) for x in (a.lsp, a.phases, a.parse_speed))
    # Only a folder which this script made (it has MARK), or an empty one, is removed.
    work = Path(a.work)
    if work.exists() and any(work.iterdir()) and not (work / MARK).is_file():
        sys.exit(f"{work}: not empty and not a work folder of lsp_latency.py (no {MARK}); give another --work")
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    (work / MARK).write_text("made by tools/ai-loop/lsp_latency.py; removed by its next run\n")
    # Relative, so that the report does not carry the folders of the machine it was made on.
    report = {"when": time.strftime("%Y-%m-%d %H:%M"), "lsp": os.path.relpath(a.lsp), "pause_ms": "50-250 (pause_for)", "gap_ms": a.gap, "corpora": []}
    for name, programs, lines in CORPORA:
        if a.only and name != a.only:
            continue
        report["corpora"].append(measure(a, name, programs, lines))
        print(f"{name} done", file=sys.stderr)
    out = Path(a.report)
    out.mkdir(parents=True, exist_ok=True)
    suffix = f"-{a.only}" if a.only else ""
    (out / f"lsp-latency{suffix}.json").write_text(json.dumps(report, indent=1) + "\n")
    (out / f"lsp-latency{suffix}.md").write_text(markdown(report))
    print(markdown(report))


if __name__ == "__main__":
    main()
