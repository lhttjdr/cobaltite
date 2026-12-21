#!/usr/bin/env python3
"""Where the time of the AI edit loop goes on programs of real size, and whether reparsing is
the bottleneck (docs/ai-loop.md, "Is reparsing the bottleneck?").

Two kinds of measurement, on made-up Pro*COBOL repositories for Micro Focus written by
`parse_speed write-corpus` (3,000, 10,000 and 30,000 lines a program, shared copybooks with
REPLACING) and on the Harbor Books sample of this folder:

- the commands as an agent runs them, each a process of its own: `check`, `lint`, `analyze`
  and `analyze --base` after one change, `run` and `test` (sample only), with the wall time and
  the peak RSS of `/usr/bin/time`; also several agents running `check` at once;
- `loop_phases` (an example of cobaltite-backend), which splits one cycle of a process that
  stays up into lexing with the copybooks, parsing with what `cobaltite_core::kept` kept, the
  semantic model, its diagnostics and the graph unit, after each kind of edit.

It writes `measure.json` and `measure.md` to `--report`.

    python3 tools/ai-loop/measure.py --binary target/release/cobaltite \
      --parse-speed target/release/examples/parse_speed \
      --phases target/release/examples/loop_phases --work /tmp/ai-loop-measure --report tools/ai-loop/report
"""

import argparse
import json
import os
import shutil
import signal
import statistics
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent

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

# (name, programs, lines a program)
CORPORA = [("3k", 64, 3000), ("10k", 8, 10000), ("30k", 2, 30000)]


def timed(cmd, cwd, env=None, timeout=3600):
    """Runs a command under /usr/bin/time: exit, wall seconds, peak RSS in KB, stdout. A command
    which runs longer than `timeout` seconds is stopped: its exit is "timeout"."""
    out = Path(cwd) / ".time"
    full = ["/usr/bin/time", "-f", "%e %M", "-o", str(out)] + cmd
    start = time.monotonic()
    # A session of its own, so that a command stopped at its timeout goes with /usr/bin/time.
    p = subprocess.Popen(full, cwd=str(cwd), env={**os.environ, **(env or {})}, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, start_new_session=True)
    try:
        stdout, stderr = p.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        p.communicate()
        return {"exit": "timeout", "secs": timeout, "rss_kb": None, "stdout": "", "stderr": ""}
    wall = time.monotonic() - start
    rss = None
    try:
        rss = int(out.read_text().split()[-1])
    except (OSError, ValueError, IndexError):
        pass
    return {"exit": p.returncode, "secs": round(wall, 3), "rss_kb": rss, "stdout": stdout, "stderr": stderr[-400:]}


def best(cmd, cwd, n=3, env=None, timeout=3600):
    """The shortest of n runs, with its peak RSS."""
    runs = [timed(cmd, cwd, env, timeout) for _ in range(n)]
    r = min(runs, key=lambda r: r["secs"])
    return {"exit": r["exit"], "secs": r["secs"], "rss_kb": max((x["rss_kb"] or 0) for x in runs), "stderr": r["stderr"] if r["exit"] else ""}


def insert_statement(path, n):
    lines = path.read_text().splitlines()
    proc = next(i for i, l in enumerate(lines) if "PROCEDURE DIVISION" in l.upper())
    at = proc + (len(lines) - proc) * 2 // 3
    while not lines[at].rstrip().endswith("."):
        at += 1
    lines.insert(at + 1, f"           DISPLAY 'STEP {n}'.")
    path.write_text("\n".join(lines) + "\n")


def lines_of(path):
    return sum(1 for _ in path.open(errors="replace"))


def cli_corpus(binary, root, name):
    """The commands of one cycle on a corpus, each a process."""
    programs = sorted(p.name for p in root.glob("PGM*.pco"))
    one = programs[0]
    r = {"corpus": name, "programs": len(programs), "lines_a_program": lines_of(root / one)}
    # The same file by the options of the command line, without the project.
    r["check_one_options"] = best([binary, "check", "--json", "--dialect", "MF", "--format", "fixed", "-I", "copy", "--preprocess", "--sql", "oracle", one], root)
    r["check_one"] = best([binary, "check", "--json", "--project", ".", one], root)
    r["lint_one"] = best([binary, "lint", "--json", "--project", ".", one], root)
    r["check_all"] = best([binary, "check", "--json", "--project", ".", *programs], root, n=1)
    r["check_one_jobs1"] = best([binary, "check", "--json", "--jobs", "1", "--project", ".", one], root)
    base = root / ".base"
    up = root / ".up"
    # The graph of the largest programs takes minutes: stopped after ten.
    r["analyze"] = best([binary, "analyze", "--project", ".", "-o", str(base)], root, n=1, timeout=600)
    saved = (root / one).read_text()
    insert_statement(root / one, 1)
    r["analyze_base"] = best([binary, "analyze", "--project", ".", "--base", str(base / "manifest.json"), "-o", str(up)], root, n=1, timeout=600)
    try:
        ch = json.loads((up / "changes.json").read_text())
        r["analyze_base"]["changes"] = {k: len(v) for k, v in ch.items() if isinstance(v, list)}
    except (OSError, ValueError):
        pass
    (root / one).write_text(saved)
    shutil.rmtree(base, ignore_errors=True)
    shutil.rmtree(up, ignore_errors=True)
    # Several agents, each checking a file of its own at the same time.
    for agents in (1, 8, 32):
        files = [programs[i % len(programs)] for i in range(agents)]
        start = time.monotonic()
        with ThreadPoolExecutor(agents) as pool:
            runs = list(pool.map(lambda f: timed([binary, "check", "--json", "--project", ".", f], root), files))
        r[f"check_parallel_{agents}"] = {
            "wall": round(time.monotonic() - start, 3),
            "slowest": max(x["secs"] for x in runs),
            "median": statistics.median(x["secs"] for x in runs),
            "exits": sorted(set(x["exit"] for x in runs)),
        }
    return r


def cli_sample(binary, root):
    """run and test of the Harbor Books sample, which have answers for their SQL."""
    files = sorted(str(p.relative_to(root)) for p in (root / "src").rglob("*.cbl"))
    r = {"corpus": "sample", "programs": len(files), "lines": sum(lines_of(root / f) for f in files)}
    r["check_all"] = best([binary, "check", "--json", "--project", ".", *files], root)
    r["check_one"] = best([binary, "check", "--json", "--project", ".", "src/batch/ORD001.cbl"], root)
    r["run"] = best([binary, "run", "--json", "--project", ".", "--input", "input/ORD001.toml", *files], root)
    r["test"] = best([binary, "test", "--json", "--project", ".", "-report:noprintfile", "src/tests/TESTMATH.cbl", "src/common/UTIL001.cbl", "src/common/UTIL002.cbl"], root)
    return r


def phases(binary, root, files, threads, rounds, graph_once=False):
    extra = ["--graph-once"] if graph_once else []
    p = subprocess.run([binary, str(root), "--files", str(files), "--threads", str(threads), "--rounds", str(rounds), *extra], capture_output=True, text=True, timeout=7200)
    if p.returncode != 0:
        raise SystemExit(f"loop_phases failed on {root}: {p.stderr[-2000:]}")
    return [json.loads(l) for l in p.stdout.splitlines() if l.startswith("{")]


def median(xs):
    xs = [x for x in xs if x is not None]
    return round(statistics.median(xs), 2) if xs else None


def summarize(rows):
    """Medians by edit."""
    out = {}
    cycles = [r for r in rows if r["kind"] == "cycle"]
    for edit in ["open", "statement", "paragraph", "data", "copybook"]:
        rs = [r for r in cycles if r["edit"] == edit]
        if not rs:
            continue
        out[edit] = {
            "n": len(rs),
            "lines": median(r["lines"] for r in rs),
            "tokens": median(r["tokens"] for r in rs),
            "lex_ms": median(r["lex_ms"] for r in rs),
            "parse_ms": median(r["parse_ms"] for r in rs),
            "cold_ms": median(r["cold_ms"] for r in rs),
            "reused_pct": median(100.0 * r["reused"] / r["units"] if r["units"] else 0 for r in rs),
            "model_ms": median(r["model_ms"] for r in rs),
            "messages_ms": median(r["messages_ms"] for r in rs),
            "graph_ms": median(r["graph_ms"] for r in rs),
            "valid": all(r["valid"] for r in rs),
        }
    for r in rows:
        if r["kind"] != "cycle":
            out[r["kind"]] = {k: v for k, v in r.items() if k != "kind"}
    return out


def markdown(report):
    md = ["# Is reparsing the bottleneck? Measurements", "", f"Made {report['when']} with `{report['binary']}`.", ""]
    md += ["## One cycle in a process that stays up (`loop_phases`), medians in ms", "",
           "| Corpus | Edit | Lines | Lex+COPY | Parse with kept | Cold parse | Reused | Model | Diagnostics | Graph unit |",
           "|---|---|---|---|---|---|---|---|---|---|"]
    for run in report["phases"]:
        for edit in ["open", "statement", "paragraph", "data", "copybook"]:
            s = run["summary"].get(edit)
            if s:
                md.append(f"| {run['name']} | {edit} | {s['lines']} | {s['lex_ms']} | {s['parse_ms']} | {s['cold_ms'] if s['cold_ms'] is not None else ''} | {s['reused_pct']}% | {s['model_ms']} | {s['messages_ms']} | {s['graph_ms']} |")
    md += ["", "| Run | Start-up (grammars) | Threads | Files | Cycles | Wall | RSS after | Peak RSS |", "|---|---|---|---|---|---|---|---|"]
    for run in report["phases"]:
        s, e = run["summary"].get("startup", {}), run["summary"].get("edits", {})
        md.append(f"| {run['name']} | {s.get('grammars_ms')} ms | {e.get('threads')} | {e.get('files')} | {e.get('cycles')} | {e.get('wall_ms')} ms | {e.get('rss_kb_kept')} KB | {e.get('hwm_kb')} KB |")
    md += ["", "## Commands, each a process (shortest of 3; peak RSS in KB)", "",
           "| Corpus | Command | Seconds | Peak RSS | Exit |", "|---|---|---|---|---|"]
    for c in report["cli"]:
        for k, v in c.items():
            if isinstance(v, dict) and "secs" in v:
                md.append(f"| {c['corpus']} | {k} | {v['secs']} | {v['rss_kb']} | {v['exit']} |")
            elif isinstance(v, dict) and "wall" in v:
                md.append(f"| {c['corpus']} | {k} | wall {v['wall']}, slowest {v['slowest']}, median {v['median']} | | {v['exits']} |")
    return "\n".join(md) + "\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", required=True)
    ap.add_argument("--parse-speed", required=True)
    ap.add_argument("--phases", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--report", required=True)
    ap.add_argument("--quick", action="store_true", help="smaller corpora and fewer rounds")
    a = ap.parse_args()
    binary = str(Path(a.binary).resolve())
    work = Path(a.work)
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    corpora = [("3k", 8, 3000)] if a.quick else CORPORA
    report = {"when": time.strftime("%Y-%m-%d %H:%M"), "binary": a.binary, "cli": [], "phases": []}

    sample = work / "sample"
    shutil.copytree(HERE / "sample", sample)
    (sample / "out").mkdir(exist_ok=True)
    report["cli"].append(cli_sample(binary, sample))
    rows = phases(a.phases, sample, 24, 1, 3)
    report["phases"].append({"name": "sample", "summary": summarize(rows)})

    for name, programs, lines in corpora:
        root = work / name
        subprocess.run([a.parse_speed, "write-corpus", str(root), str(programs), str(lines)], check=True, capture_output=True)
        (root / "cobaltite.toml").write_text(TOML)
        report["cli"].append(cli_corpus(binary, root, name))
        # The graph export grows faster than the lines (the REACHES of the data flow), so the
        # largest programs get fewer cycles: (files, rounds).
        files, rounds = {"3k": (16, 5), "10k": (4, 5), "30k": (1, 2)}[name] if not a.quick else (4, 2)
        rows = phases(a.phases, root, files, 1, rounds, graph_once=name == "30k")
        report["phases"].append({"name": name, "summary": summarize(rows)})
        if name == "3k" and not a.quick:
            # As many agents at once: 16 threads, each with files of its own.
            rows = phases(a.phases, root, 64, 16, 3)
            report["phases"].append({"name": "3k, 16 threads", "summary": summarize(rows)})
        print(f"{name} done", file=sys.stderr)

    out = Path(a.report)
    out.mkdir(parents=True, exist_ok=True)
    (out / "measure.json").write_text(json.dumps(report, indent=1) + "\n")
    (out / "measure.md").write_text(markdown(report))
    print(markdown(report))


if __name__ == "__main__":
    main()
