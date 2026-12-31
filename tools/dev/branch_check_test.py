"""python3 tools/dev/branch_check_test.py: which branches branch-check.py merges, and what it says of them."""
import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("branch_check", os.environ.get("BRANCH_CHECK", Path(__file__).resolve().parent / "branch-check.py"))
b = importlib.util.module_from_spec(spec)
spec.loader.exec_module(b)


class Merges(unittest.TestCase):
    def setUp(self):
        self.folder, self.before = tempfile.TemporaryDirectory(), os.getcwd()
        os.chdir(self.folder.name)
        self.git("init", "-q", "-b", "main")
        self.commit("main", {"a.txt": "1\n2\n3\n", "b.txt": "1\n"})
        for name in ("t1-one", "t2-two"):
            self.git("branch", name)

    def tearDown(self):
        os.chdir(self.before)
        self.folder.cleanup()

    def git(self, *args):
        subprocess.run(["git", "-c", "user.name=x", "-c", "user.email=x@example.invalid", *args], check=True, capture_output=True)

    def commit(self, branch, files):
        self.git("symbolic-ref", "HEAD", f"refs/heads/{branch}")
        self.git("reset", "-q", "--hard") if branch != "main" or Path("a.txt").exists() else None
        for name, text in files.items():
            Path(name).write_text(text)
        self.git("add", "-A")
        self.git("commit", "-qm", "x")

    def test_conflict_and_none(self):
        self.commit("t1-one", {"a.txt": "one\n2\n3\n"})
        self.commit("t2-two", {"b.txt": "two\n"})
        self.commit("main", {"a.txt": "main\n2\n3\n"})
        self.assertEqual(b.merged("main", "t1-one")[1], ["a.txt"])
        self.assertEqual(b.merged("main", "t2-two")[1], [])
        with self.assertRaises(RuntimeError):
            b.merged("main", "gone")

    def test_branches_of_the_ledger(self):
        def task(state, branch):
            return f"---\nid: T1\nstate: {state}\nbranch: {branch}\n---\nbranch: t2-two\n"
        tasks = [task("doing", "t1-one (from main)"), task("doing", "t1-one"), task("todo", "t2-two"), task("review", "t9-gone"), task("doing", "")]
        self.assertEqual(b.in_work(tasks, ["doing", "review"]), (["t1-one"], ["t9-gone"]))


class Words(unittest.TestCase):
    def test_crates_of_both(self):
        self.assertEqual(b.together({"crates/a/src/x.rs", "crates/b/src/x.rs", "docs/x.md"}, {"crates/a/tests/y.rs", "crates/b/x.toml", "docs/x.md"}), ["a"])

    def test_the_first_error(self):
        self.assertIsNone(b.first_error("warning: x", 0))
        for output in ("src/a.rs:1:2: error[E0061]: takes 3 arguments\nerror: could not write output: No space left on device (os error 28)\nerror: could not compile `x`",
                       "error: could not compile `x` (lib)\nCaused by: process didn't exit successfully (signal: 9, SIGKILL: kill)",
                       "pool-run: error: only 3 GB free on the machine, 8 are needed", "error: something of rustup", ""):
            self.assertTrue(b.first_error(output, 101).startswith("no result: "), output)
        self.assertTrue(b.first_error("error: the lock file /x/Cargo.lock needs to be updated but --locked was passed", 101).startswith("error: the lock file"))
        self.assertEqual(b.first_error("pool-run: starts from the build of none\nwarning: x\nsrc/a.rs:1:2: error[E0061]: takes 3 arguments\nerror: could not compile `x`", 101), "src/a.rs:1:2: error[E0061]: takes 3 arguments")
        # A machine which went away says nothing of the tree.
        self.assertTrue(b.first_error("pool-run: the machine went away", 75).startswith("no result: exit 75"))


if __name__ == "__main__":
    unittest.main()
