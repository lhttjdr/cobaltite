#!/usr/bin/env python3
"""join_check.py [--gate] [--base <commit>] [--minutes <n>] [--out <folder>]   the join check, on the machine which builds (join-check.sh starts it)

What a merge breaks is found here in minutes, and the full test only confirms it. In this order; each step starts only if the one before
is green, and within a step everything runs, so that all failures are known at once:

  check   cargo check --workspace --tests, without warnings
  build   all test binaries, as the full test builds them (so they are built once)
  tests   QUICK: the lists and texts which must follow a change, and every comparison of a case table with its programs
          without --gate also SUITES, and with --base what tests-for.py names for all that is on the branch since that commit

What tests-for.py names comes last, and no binary of it starts after <n> minutes (15) from the beginning: for a branch with many changes it is
nearly everything, which the full test has. What did not start is told by name, and the last line says how many.

--gate: only QUICK, with the messages of clippy in <folder>/clippy.json: what pool-merge.sh asks for before it starts its other machines.
The last line is `join_check=ok` (exit 0), `join_check=red (<steps>)` (1), or `join_check=part (<n> test binaries not started)` (4): what ran is
green, but it was not all. Logs: <folder>; without --out join-check in the folder of the task on that machine ($POOL_TASK).
"""
import argparse
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import time
import traceback
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
# crate, file of tests (a name can end with *; `*` alone is all of the crate), functions (parts of their names; none for all).
QUICK = [
    ("cobaltite-rules", "*", ()),
    ("cobaltite-cli", "help", ()),
    ("cobaltite-cli", "json", ()),
    ("cobaltite-cli", "unspecified", ()),
    ("cobaltite-cli", "copy_left", ()),
    ("cobaltite-cli", "coverage", ()),
    ("cobaltite-cli", "flow_trace", ()),
    # The examples of the guide; they also compile the Java which is made.
    ("cobaltite-cli", "guide_*", ()),
    # Every table of cases with its programs, whatever its test is called.
    ("cobaltite-cli", "*", ("rows_and_programs", "rows_and_lines", "rows_of_", "every_row_has", "the_table_has_the_cases", "table_and_cases",
                            "graph_has_items", "rows_have_the_marks", "programs_of_the_case_tables", "every_jvm")),
]
SUITES = [
    ("cobaltite-cli", "call_cases", ()),
    ("cobaltite-interp", "micro_focus", ()),
    ("cobaltite-interp", "sql", ()),
    ("cobaltite-java", "micro_focus", ()),
    ("cobaltite-java", "sql", ()),
]
# Named by tests-for.py for much of the code, but whole suites: the full test has them.
FULL_TEST = {("cobaltite-cli", "nist"), ("cobaltite-cli", "golden")}
LIMIT = 900
# Below this a full disk fails tests at random. A build takes some GB.
FREE_GB = {"build": 8, "tests": 2}
CARGO = ["--locked", "--workspace", "--exclude", "cobaltite-gui"]


# Seconds for each step of cargo.
STEP_LIMIT = {"check": 900, "build": 1500, "clippy": 900}
NOT_ALL = 4  # an exit code which pool-run.sh does not have


def matches(name, target):
    # `--lib` of tests-for.py is the unit tests of a crate, wherever they are: cobaltite-cli has a library and a program.
    return name == "*" or name == "--lib" and target.startswith("--bin ") or name == target or name.endswith("*") and target.startswith(name[:-1])


def chosen(wanted, binaries):
    """Of the binaries {(crate, target): path} those to run: {(crate, target, ids): functions, or () for all}, and the names for which there is none."""
    out, missing = {}, []
    for crate, name, functions, *ids in wanted:
        found = [b for b in binaries if b[0] == crate and matches(name, b[1])]
        if not found:
            missing.append(f"{crate} {name}")
        for _, target in found:
            key = (crate, target, ids[0] if ids else "")
            known = out.get(key)
            out[key] = () if not functions or known == () else tuple(dict.fromkeys((known or ()) + tuple(functions)))
    # What runs whole has its selected parts in it.
    whole = {k[:2] for k, functions in out.items() if functions == () and not k[2]}
    return {k: f for k, f in out.items() if not k[2] or k[:2] not in whole}, missing


def without_a_test(ran):
    """What passed no test though it has to have some: the files named whole above, and the comparisons of the tables, which are in several.
    `ran`: {(crate, target, ids): passed}."""
    whole = {(c, n): sum(k for (crate, target, _), k in ran.items() if (crate, target) == (c, n)) for c, n, f in QUICK + SUITES if not f and "*" not in n}
    out = [f"{crate} {target}" for (crate, target), k in whole.items() if not k and any((c, t) == (crate, target) for c, t, _ in ran)]
    tables = sum(1 for (crate, _, _), k in ran.items() if crate == "cobaltite-cli" and k)
    return out + ([] if tables >= 15 else [f"the comparisons of the tables ({tables} files)"])


def nothing_ran(wanted, tests, not_started=()):
    """The selections by name of which no test ran: a name which nothing has ends with 0. `tests`: {(crate, target): names of the tests which ran};
    `not_started`: (crate, target, ids), which are told elsewhere. Those for all files of a crate are patterns."""
    out = []
    for crate, name, functions, *ids in wanted:
        def is_of(c, t):
            return c == crate and matches(name, t)
        waits = any(is_of(c, t) and i == (ids[0] if ids else "") for c, t, i in not_started)
        files = [names for (c, t), names in tests.items() if is_of(c, t)]
        if functions and "*" not in name and files and not waits and not any(f in n for names in files for n in names for f in functions):
            out.append(f"{crate} {name}: {' '.join(functions)}")
    return list(dict.fromkeys(out))


def planned(text):
    """The lines of `tests-for.py --plan`: (crate, target, functions, ids), and what it leaves out."""
    rows = [line.split("\t") for line in text.splitlines() if line and not line.startswith("#")]
    return [(c, t, tuple(f.split()), "" if ids == "-" else ids) for c, t, ids, f in rows], [line[2:] for line in text.splitlines() if line.startswith("#")]


def names_of(log):
    """The tests which ran, in the output of a test binary."""
    return re.findall(r"^test (\S+)(?: - .*)? \.\.\. (?:ok|FAILED)$", log, re.M)


def unit(target):
    """The name of a test binary: its file, `--lib`, or `--bin <name>`."""
    kind = target["kind"][0]
    return target["name"] if kind == "test" else f"--bin {target['name']}" if kind == "bin" else "--lib"


def run_for(seconds, command, **options):
    """The exit code of a command, or None if it did not end in time: then all which it started is ended too."""
    process = subprocess.Popen(command, start_new_session=True, **options)
    try:
        return process.wait(seconds)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.wait()
        return None


def told(log, code):
    """(passed, failed names, what is wrong) of the output of a test binary. A crashed one prints no FAILED, and no result."""
    results = re.findall(r"^test result: \S+ (\d+) passed; (\d+) failed", log, re.M)
    failed = re.findall(r"^test (\S+)(?: - .*)? \.\.\. FAILED$", log, re.M)
    wrong = [] if code == 0 and results else [f"exit {code}" + ("" if results else ", no result")]
    return sum(int(p) for p, _ in results), failed, wrong


class Check:
    def __init__(self, options):
        self.not_started = []
        self.options, self.start, self.out = options, time.time(), Path(options.out).expanduser()
        self.out.mkdir(parents=True, exist_ok=True)
        # A selection of the shell would test a part and call it green.
        self.env = {k: v for k, v in os.environ.items() if k not in ("COBALTITE_CASES", "COBALTITE_THREE_WAYS", "COBALTITE_NIST")}

    def say(self, text):
        print(f"[{time.time() - self.start:.0f}] {text}", flush=True)

    def has_room(self, step):
        free = shutil.disk_usage(self.out).free / 1e9
        if free < FREE_GB[step]:
            self.say(f"disk: red, {free:.1f} GB free, {FREE_GB[step]} are needed: this says nothing of the tree")
        return free >= FREE_GB[step]

    def cargo(self, name, *arguments, stdout=None):
        """The exit code; None, and a line which says so, if the step did not end in its time."""
        with open(self.out / f"{name}.log", "wb") as log:
            code = run_for(STEP_LIMIT[name], ["cargo", *arguments], stdout=stdout or log, stderr=log, env=self.env)
        if code is None:
            self.say(f"{name}: did not end in {STEP_LIMIT[name]} s")
        return code

    def check(self):
        code = self.cargo("check", "check", "--locked", "--workspace", "--tests", "--message-format=short")
        lines = (self.out / "check.log").read_text(errors="replace").splitlines()
        wrong = [line for line in lines if re.search(r"(: |^)(warning|error)(\[|:)", line)]
        for line in wrong[:40] or (lines[-10:] if code != 0 else []):
            print("  " + line)
        self.say(f"check: {'ok' if code == 0 and not wrong else 'red'}")
        return code == 0 and not wrong

    def build(self):
        with open(self.out / "build.json", "wb") as f:
            code = self.cargo("build", "test", *CARGO, "--no-run", "--message-format=json", stdout=f)
        self.binaries = {}
        for line in (self.out / "build.json").read_text(errors="replace").splitlines():
            m = json.loads(line) if line.startswith("{") else {}
            if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
                folder = Path(m["manifest_path"]).parent
                self.binaries[folder.name, unit(m["target"])] = (m["executable"], folder)
        self.say(f"build: {'ok' if code == 0 else 'red'}, {len(self.binaries)} test binaries")
        if code != 0:
            print(*(self.out / "build.log").read_text(errors="replace").splitlines()[-30:], sep="\n")
        return code == 0

    def run(self, item):
        (crate, target, ids), functions = item
        if (crate, target, ids) not in self.first and time.time() - self.start > self.options.minutes * 60:
            return None
        path, folder = self.binaries[crate, target]
        began, name = time.time(), f"{crate}-{target.strip('-').replace(' ', '-')}" + (f"-{functions[0]}" if ids else "")
        env = {**self.env, "CARGO_MANIFEST_DIR": str(folder), "RUST_TEST_THREADS": "8", **({"COBALTITE_CASES": ids} if ids else {})}
        if ids:
            env.pop("COBALTITE_GOLDEN", None)
        log = self.out / f"{name}.log"
        with open(log, "wb") as f:
            code = run_for(LIMIT, [path, *functions], cwd=folder, env=env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT)
        text = log.read_text(errors="replace")
        return name, told(text, f"none after {LIMIT} s" if code is None else code), time.time() - began, log, names_of(text)

    def tests(self):
        wanted = list(QUICK) + ([] if self.options.gate else SUITES)
        if self.options.base:
            plan = subprocess.run([sys.executable, HERE / "tests-for.py", "--plan", self.options.base], stdout=subprocess.PIPE, text=True, check=True).stdout
            more, left = planned(plan)
            wanted += [m for m in more if m[:2] not in FULL_TEST]
            left += [f"{c} {t}: left to the full test" for c, t in sorted({m[:2] for m in more} & FULL_TEST)]
            for line in left:
                self.say(f"not run here: {line}")
        run, missing = chosen(wanted, self.binaries)
        self.first = set(chosen(list(QUICK) + SUITES, self.binaries)[0])
        for name in missing:
            print(f"  there is no test binary for {name}")
        ran, tests, red = {}, {}, bool(missing)
        # The gate has its machine alone; the join check shares it with other tasks.
        with ThreadPoolExecutor(max(4, (os.cpu_count() or 4) // (2 if self.options.gate else 4))) as pool:
            for key, result in zip(run, pool.map(self.run, run.items())):
                if result is None:
                    self.not_started.append(key)
                    continue
                name, (ok, failed, wrong), secs, log, names = result
                tests.setdefault(key[:2], []).extend(names)
                ran[key] = ok
                if failed or wrong:
                    red = True
                    print(f"  {name}: {', '.join([*failed[:20], *wrong])} ({secs:.0f} s, {log})")
        if self.not_started:
            self.say(f"not started, as the time was over: {' '.join(f'{c}:{t}' for c, t, _ in self.not_started)}")
        for name in without_a_test(ran) + nothing_ran(wanted, tests, self.not_started):
            red = True
            print(f"  no test ran of {name}")
        passed = sum(ran.values())
        self.say(f"tests: {'red' if red else 'ok'}, {passed} passed in {len(ran)} binaries")
        return not red

    def clippy(self):
        with open(self.out / "clippy.json", "wb") as f:
            code = self.cargo("clippy", "clippy", "--locked", "--workspace", "--message-format=json", "--", "-A", "clippy::all", "-W", "clippy::correctness",
                              "-W", "clippy::suspicious", "-W", "clippy::wildcard_enum_match_arm", stdout=f)
        self.say(f"clippy: {'ended; precheck.py clippy judges it' if code == 0 else 'red'}")
        return code == 0

    def all(self):
        if not self.check():
            return ["check"]
        if not self.has_room("build"):
            return ["disk"]
        if not self.build():
            return ["build"]
        with ThreadPoolExecutor(1) as beside:
            clippy = beside.submit(self.clippy) if self.options.gate else None
            red = [] if self.tests() else ["tests"]
        red += [] if self.has_room("tests") else ["disk"]
        return red + (["clippy"] if clippy and not clippy.result() else [])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--gate", action="store_true")
    parser.add_argument("--base")
    parser.add_argument("--minutes", type=float, default=15)
    parser.add_argument("--out", default=f"{os.environ.get('POOL_TASK') or '~'}/join-check")
    check = Check(parser.parse_args())
    os.chdir(HERE.parent.parent)
    try:
        red = check.all()
    except Exception:  # whoever reads the last line has to find one
        traceback.print_exc(file=sys.stdout)
        red = ["join_check.py itself failed"]
    check.say("ended")
    if red:
        print(f"join_check=red ({', '.join(red)})")
    else:
        print(f"join_check=part ({len(check.not_started)} test binaries not started)" if check.not_started else "join_check=ok")
    sys.exit(1 if red else NOT_ALL if check.not_started else 0)


if __name__ == "__main__":
    main()
