"""python3 tools/dev/join_check_test.py: what join_check.py runs, and how it reads a test binary."""
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
if "JOIN_CHECK" in os.environ:  # the folder of another join_check.py to be tested
    sys.path.insert(0, os.environ["JOIN_CHECK"])
import join_check as j  # noqa: E402

BINARIES = {("cobaltite-cli", n): "" for n in ("help", "guide_a", "guide_b", "call_cases", "data_cases")} | {("cobaltite-rules", "--lib"): "", ("cobaltite-rules", "x"): ""}


class Chosen(unittest.TestCase):
    def test_names_and_functions(self):
        run, missing = j.chosen([("cobaltite-rules", "*", ()), ("cobaltite-cli", "guide_*", ()), ("cobaltite-cli", "data_cases", ("rows",)),
                                 ("cobaltite-cli", "data_cases", ("table", "rows")), ("cobaltite-cli", "gone", ())], BINARIES)
        self.assertEqual(run, {("cobaltite-rules", "--lib", ""): (), ("cobaltite-rules", "x", ""): (), ("cobaltite-cli", "guide_a", ""): (),
                               ("cobaltite-cli", "guide_b", ""): (), ("cobaltite-cli", "data_cases", ""): ("rows", "table")})
        self.assertEqual(missing, ["cobaltite-cli gone"])

    def test_whole_has_its_parts(self):
        for order in (1, -1):
            run, _ = j.chosen([("cobaltite-cli", "call_cases", ()), ("cobaltite-cli", "call_cases", ("rows",)), ("cobaltite-cli", "call_cases", ("call_cases",), "calls-1")][::order], BINARIES)
            self.assertEqual(run, {("cobaltite-cli", "call_cases", ""): ()})
        run, _ = j.chosen([("cobaltite-cli", "call_cases", ("rows",)), ("cobaltite-cli", "call_cases", ("call_cases",), "calls-1")], BINARIES)
        self.assertEqual(len(run), 2)

    def test_a_plan(self):
        rows, left = j.planned("cobaltite-cli\tcall_cases\tcalls-1\tcall_cases\ncobaltite-ir\t*\t-\t\n# x: needs a database\n")
        self.assertEqual(rows, [("cobaltite-cli", "call_cases", ("call_cases",), "calls-1"), ("cobaltite-ir", "*", (), "")])
        self.assertEqual(left, ["x: needs a database"])


class Told(unittest.TestCase):
    def test_results(self):
        self.assertEqual(j.told("test a ... ok\ntest result: ok. 3 passed; 0 failed; 0 ignored\n", 0), (3, [], []))
        self.assertEqual(j.told("test a::b ... FAILED\ntest c - should panic ... FAILED\ntest result: FAILED. 1 passed; 2 failed; 0 ignored\n", 101), (1, ["a::b", "c"], ["exit 101"]))
        # A crash tells no FAILED, and a test which calls exit(0) no result.
        self.assertEqual(j.told("thread 'x' has overflowed its stack\n", -6), (0, [], ["exit -6, no result"]))
        self.assertEqual(j.told("test a ... ok\n", 0), (0, [], ["exit 0, no result"]))

    def test_a_selection_of_which_nothing_ran(self):
        wanted = [("cobaltite-cli", "help", ("dialects",)), ("cobaltite-cli", "*", ("rows_",)), ("cobaltite-ir", "--lib", ("when::",)), ("cobaltite-cli", "json", ())]
        ran = {("cobaltite-cli", "help"): ["other"], ("cobaltite-cli", "json"): [], ("cobaltite-ir", "--lib"): [], ("cobaltite-ir", "--bin ir"): ["when::a"]}
        self.assertEqual(j.nothing_ran(wanted, ran), ["cobaltite-cli help: dialects"])
        # What was not started is told elsewhere.
        self.assertEqual(j.nothing_ran(wanted, {}), [])
        self.assertEqual(j.nothing_ran(wanted, ran, [("cobaltite-cli", "help", "")]), [])
        self.assertEqual(j.names_of("test a::b ... ok\ntest c - should panic ... FAILED\ntest d ... ignored\n"), ["a::b", "c"])

    def test_nothing_ran(self):
        ran = {("cobaltite-cli", "help", ""): 0} | {("cobaltite-cli", f"t{n}", ""): 1 for n in range(15)}
        self.assertEqual(j.without_a_test(ran), ["cobaltite-cli help"])
        self.assertIn("the comparisons of the tables", j.without_a_test({("cobaltite-cli", "help", ""): 4})[0])


CARGO = """#!/usr/bin/env python3
import json, os, sys, time
what = sys.argv[1]
if os.environ.get("HANGS") == what:
    time.sleep(60)
if what == "test":
    for kind, name in (("lib", "cobaltite_cli"), ("bin", "cobaltite"), *(("test", n) for n in os.environ["FILES"].split())):
        print(json.dumps({"reason": "compiler-artifact", "manifest_path": os.environ["TOP"] + "/apps/cobaltite-cli/Cargo.toml", "executable": f"{os.environ['TOP']}/run-{kind}-{name}",
                          "profile": {"test": True}, "target": {"kind": [kind], "name": name}}))
"""
TEST = """#!/bin/bash
echo "${0##*/} $*" >> $TOP/started
for t in "${@:-all}"; do echo "test $t ... ok"; done; echo "test result: ok. 1 passed; 0 failed"
"""


class Whole(unittest.TestCase):
    """join_check.py with a cargo and test binaries which only pretend."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name)
        (self.top / "bin").mkdir()
        (self.top / "apps/cobaltite-cli").mkdir(parents=True)
        self.files = [f"t{n}" for n in range(16)]
        for path, text in [("bin/cargo", CARGO), *((f"run-{n}", TEST) for n in ("lib-cobaltite_cli", "bin-cobaltite", *(f"test-{f}" for f in self.files)))]:
            (self.top / path).write_text(text)
            (self.top / path).chmod(0o755)

    def run_it(self, plan="", quick='[("cobaltite-cli", "*", ("rows",))]', options=(), limits="{}", **more):
        code = ("import sys, join_check as j\n" f"j.QUICK, j.SUITES = {quick}, []\n" "j.FREE_GB = {'build': 0, 'tests': 0}\n" f"getattr(j, 'STEP_LIMIT', {{}}).update({limits})\n"
                f"real = j.subprocess.run\nj.subprocess.run = lambda c, **o: type('R', (), {{'stdout': {plan!r}}}) if '--plan' in c else real(c, **o)\n"
                f"sys.argv = ['x', *{list(options)!r}]\nj.main()")
        env = {**os.environ, "TOP": str(self.top), "FILES": " ".join(self.files), "PATH": f"{self.top}/bin:{os.environ['PATH']}", "HOME": str(self.top),
               "PYTHONPATH": os.environ.get("JOIN_CHECK", str(Path(__file__).resolve().parent)), **more}
        done = subprocess.run([sys.executable, "-c", code], env=env, capture_output=True, text=True, timeout=50)
        return done.returncode, done.stdout.splitlines()[-1] if done.stdout else done.stderr, done.stdout

    def test_library_and_program_of_a_crate_both_run(self):
        code, last, _ = self.run_it("cobaltite-cli\t--lib\t-\tanalyze::\n", options=["--base", "x"])
        self.assertEqual((code, last), (0, "join_check=ok"))
        started = (self.top / "started").read_text()
        self.assertIn("run-lib-cobaltite_cli", started)
        self.assertIn("run-bin-cobaltite", started)

    def test_what_is_left_to_the_full_test_is_told(self):
        self.files.append("nist")
        (self.top / "run-test-nist").write_text(TEST)
        (self.top / "run-test-nist").chmod(0o755)
        self.assertIn("not run here: cobaltite-cli nist: left to the full test", self.run_it("cobaltite-cli\tnist\t-\t\n", options=["--base", "x"])[2])

    def test_a_part_is_not_ok(self):
        code, last, _ = self.run_it("cobaltite-cli\tt3\tX-1\tcases\n", options=["--base", "x", "--minutes", "0"])
        self.assertEqual((code, last), (4, "join_check=part (1 test binaries not started)"))

    def test_each_task_has_its_folder(self):
        (self.top / "task").mkdir()
        self.run_it(POOL_TASK=str(self.top / "task"))
        self.assertTrue((self.top / "task/join-check/check.log").exists())
        self.assertFalse((self.top / "join-check").exists())

    def test_a_step_without_an_end(self):
        for what, step in (("check", "check"), ("test", "build"), ("clippy", "clippy")):
            began = time.time()
            code, last, out = self.run_it(options=["--gate"], limits=f"{{{step!r}: 1}}", HANGS=what)
            self.assertEqual((code, last), (1, f"join_check=red ({step})"), out)
            self.assertIn(f"{step}: did not end in 1 s", out)
            self.assertLess(time.time() - began, 20)

    def test_a_fault_of_the_check_itself_has_a_verdict(self):
        code, last, _ = self.run_it("no plan", options=["--base", "x"])
        self.assertEqual((code, last), (1, "join_check=red (join_check.py itself failed)"))


class Command(unittest.TestCase):
    """join-check.sh with a pool-run.sh which only pretends; it writes a line behind the verdict of the machine, as the real one."""

    def test_the_verdict_is_the_last_line_and_the_exit_code(self):
        script = Path(os.environ.get("JOIN_CHECK", Path(__file__).resolve().parent)) / "join-check.sh"
        with tempfile.TemporaryDirectory() as folder:
            top = Path(folder)
            (top / "tree/tools/dev").mkdir(parents=True)
            for name in ("join_check.py", "precheck.py"):
                (top / "tree/tools/dev" / name).write_text("")
            for words in (["init", "-q", "-b", "main"], ["add", "."], ["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "a"]):
                subprocess.run(["git", *words], cwd=top / "tree", check=True)
            (top / "join-check.sh").write_text(script.read_text())
            (top / "pool-run.sh").write_text("#!/bin/sh\necho 'pool-run: sccache: 3 hits'\nexit $CODE\n")
            (top / "pool-run.sh").chmod(0o755)
            for code, ends, words in ((0, 0, "join_check=ok"), (1, 1, "join_check=red (see above)"), (4, 4, "join_check=part (not all test binaries were started, see above)"),
                                      (75, 1, "join_check=red (no result: pool-run.sh ended with 75)")):
                done = subprocess.run(["bash", top / "join-check.sh", top / "tree"], env={**os.environ, "CODE": str(code)}, capture_output=True, text=True)
                self.assertEqual((done.returncode, done.stdout.splitlines()[-1]), (ends, words), done.stderr)


if __name__ == "__main__":
    unittest.main()
