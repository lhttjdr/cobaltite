"""python3 tools/dev/speed_test.py: which change needs a measurement, against which base, and which log stands for it. The measurement itself is
held against known cases on a machine of the pool: 5bba4c42af is slower than 11a1bf9f16 in check, 97e809d4dc is not."""
import os
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import speed  # noqa: E402

TABLE = "# a\n@area\tcli:a\n=speed\tcrates/a/src/ crates/java/src/ -cics -sql\ncrates/a/src/x.rs\t@area\n"


class Paths(unittest.TestCase):
    def test_what_can_make_something_slower(self):
        files = ["crates/a/src/lib.rs", "crates/a/src/cics.rs", "crates/a/src/cics/more.rs", "crates/a/tests/lib.rs", "crates/java/src/Cobol.java",
                 "crates/java/src/CobolSql.java", "crates/b/src/lib.rs", "docs/a.md"]
        self.assertEqual(speed.touched(files, TABLE), ["crates/a/src/lib.rs", "crates/java/src/Cobol.java"])
        self.assertEqual(speed.touched(files, "@area\tcli:a\n"), [])

    def test_the_line_of_the_table_names_folders_which_are_there(self):
        root = os.path.join(speed.HERE, "..", "..")
        with open(os.path.join(speed.HERE, "tests-for.tsv"), encoding="utf-8") as f:
            folders, without = speed.line_of(f.read())
        self.assertTrue(folders and without)
        self.assertEqual([p for p in folders if not os.path.isdir(os.path.join(root, p))], [])

    def test_the_programs_fit_into_their_lines(self):
        for text in (speed.big(3), speed.mixed(3)):
            self.assertLessEqual(max(len(line) for line in text.split("\n")), 72)


class Functions(unittest.TestCase):
    TEXT = """--------------------------------------------------------------------------------
Ir                     file:function
--------------------------------------------------------------------------------
11,640,647,303 (100.0%)  PROGRAM TOTALS

1,342,000,000 (11.5%)  ???:cobaltite_semantics::uses::Uses::place::h0123456789abcdef [/home/ubuntu/t/speed/bin/new/cobaltite]
    161,500 ( 0.0%)  ???:<alloc::string::String as core::clone::Clone>::clone'2 [/x/cobaltite]
"""

    def test_what_a_profile_says(self):
        found = speed.functions_of(self.TEXT)
        self.assertEqual(found, {"cobaltite_semantics::uses::Uses::place": 1342000000, "<alloc::string::String as core::clone::Clone>::clone": 161500})
        self.assertEqual(speed.grown({"a": 5, "b": 9, "gone": 3}, {"a": 7, "b": 9, "new": 4}), [(4, "new"), (2, "a")])


class Bounds(unittest.TestCase):
    def test_the_bound_of_a_delivery(self):
        before = os.environ.pop("SPEED_BOUND", None)
        try:
            self.assertEqual(speed.bound(), 2.0)
            os.environ["SPEED_BOUND"] = "5"
            self.assertEqual(speed.bound(), 5.0)
        finally:
            os.environ.pop("SPEED_BOUND", None)
            if before is not None:
                os.environ["SPEED_BOUND"] = before


class Commits(unittest.TestCase):
    def setUp(self):
        self.folder, self.before = tempfile.TemporaryDirectory(), os.getcwd()
        os.chdir(self.folder.name)
        self.git("init", "-q", "-b", "main")
        self.main = self.commit("crates/cobaltite-ir/src/a.rs", "main")
        self.git("checkout", "-q", "-b", "batch310")
        self.batch = self.commit("crates/cobaltite-ir/src/b.rs", "a task of the delivery")
        self.git("branch", "batch310-try")
        self.git("checkout", "-q", "-b", "t0001")
        self.tip = self.commit("crates/cobaltite-ir/src/c.rs", "the task")

    def tearDown(self):
        os.chdir(self.before)
        self.folder.cleanup()

    def git(self, *words):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *words], check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, path, text):
        os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
        with open(path, "a", encoding="utf-8") as f:
            f.write(text + "\n")
        self.git("add", "-A")
        self.git("commit", "-qm", text)
        return self.git("rev-parse", "HEAD")

    def test_the_base_is_the_nearest(self):
        self.assertEqual(speed.needed("t0001"), (self.batch, ["crates/cobaltite-ir/src/c.rs"]))
        self.assertEqual(speed.needed("t0001", "main"), (self.main, ["crates/cobaltite-ir/src/b.rs", "crates/cobaltite-ir/src/c.rs"]))
        # Once it is joined the delivery does not tell it any more.
        self.git("branch", "-f", "batch310", "t0001")
        self.assertEqual(speed.needed("t0001")[0], self.main)
        self.assertEqual(speed.needed("nobody"), (None, []))

    def log(self, commit, end):
        with open("speed.log", "w", encoding="utf-8") as f:
            f.write(f"== speed of {commit} against {self.batch}\n{end}")

    def test_which_log_stands(self):
        self.assertIn("is missing", speed.log_says("none.log", "t0001"))
        self.log(self.tip, "built in 3 s\n")
        self.assertIn("did not come to its end", speed.log_says("speed.log", "t0001"))
        self.log(self.tip, "SPEED: within 2 %, 12 rows\n")
        self.assertIsNone(speed.log_says("speed.log", "t0001"))
        # Behind it only what makes nothing slower.
        self.commit("crates/cobaltite-ir/src/sql.rs", "x")
        self.commit("docs/a.md", "x")
        self.assertIsNone(speed.log_says("speed.log", "t0001"))
        self.commit("crates/cobaltite-ir/src/c.rs", "more")
        self.assertIn("crates/cobaltite-ir/src/c.rs changed since", speed.log_says("speed.log", "t0001"))
        self.log(self.git("rev-parse", "HEAD"), "SPEED: over the 2 % of a task: check BIG +5.0 %\n")
        self.assertIn("check BIG +5.0 %", speed.log_says("speed.log", "t0001"))
        self.log("0123456789", "SPEED: within 2 %, 12 rows\n")
        self.assertIn("the commit is not known", speed.log_says("speed.log", "t0001"))


if __name__ == "__main__":
    unittest.main()
