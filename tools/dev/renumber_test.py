"""python3 tools/dev/renumber_test.py: what renumber.py takes for the same case, and what it changes, on a small repository."""
import contextlib
import io
import os
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
import renumber as r  # noqa: E402

TABLE, CASES = "design/cases/strings.tsv", "apps/cobaltite-cli/tests/strings_cases.txt"
POINTS, PROGRAMS = "crates/cobaltite-rules/unspecified/calls.toml", "apps/cobaltite-cli/tests/graph/cases/mf/src/"
HEAD = "id\tsituation\texpected\n"


def row(name, words, expected="shown: 1"):
    return f"{name}\t{words}\t{expected}\n"


def point(code, name, what):
    return f'[{code}]\nname = "{name}"\nwhat = "{what}"\n\n[{code}.unguaranteed]\nvalue = "kept"\n\n'


class Writing(unittest.TestCase):
    def test_every_form_of_an_id(self):
        w = r.Writer({"PST-350": "PST-401", "PST-351": "PST-402", "PST-383": "PST-353", "UCA042": "UCA045"}, {"PST"})
        for given, to in [
            ("PST-350, 351 and 352", "PST-401, 402 and 352"),
            ("PST-350 to 351", "PST-401 to 402"),
            ("PST-348 to PST-351.", "PST-348, PST-349, PST-401, PST-402."),
            ("`PST-380` to `PST-386` are", "`PST-353`, `PST-380` to `PST-382`, `PST-384` to `PST-386` are"),
            ("PST-348 から PST-351。", "PST-348、PST-349、PST-401、PST-402。"),
            ("PST-380 至 PST-386", "PST-353、PST-380 至 PST-382、PST-384 至 PST-386"),
            ("pst350.args PST350S", "pst401.args PST401S"),
            ("--unspecified UCA042=x", "--unspecified UCA045=x"),
            ("PST-350 has 351 bytes, PST-3500, XPST-350", "PST-401 has 351 bytes, PST-3500, XPST-350"),
        ]:
            self.assertEqual(w.write(given), to)

    def test_a_name_without_hyphen_only_where_programs_have_it(self):
        self.assertEqual(r.Writer({"NUM-123": "NUM-200"}, set()).write("NUM-123 MOVE NUM123"), "NUM-200 MOVE NUM123")


class Alike(unittest.TestCase):
    def near(self, a, b, x="1", y="1", p="", q=""):
        return r.alike(r.Case(a, x, p, False), r.Case(b, y, q, False))[0]

    def test_the_same_case(self):
        self.assertEqual(self.near("MOVE to  an item", "MOVE to an item"), 1.0)
        self.assertEqual(self.near("one", "another", p="stop run.", q="stop run."), 1.0)
        self.assertEqual(self.near("MOVE to an item", "MOVE to an item", "refused", "shown: 5"), r.WORDS)
        self.assertGreaterEqual(self.near("a literal -1, or 5 as the first argument of it", "a literal -1 or 5 as the first argument of it"), r.SAME)

    def test_another_value_is_a_doubt(self):
        for a, b in [('FP-ROUNDING"MVS": a floating receiver, and a floating sender', 'FP-ROUNDING"OSVS": a floating receiver, and a floating sender'), ("the ends of sections at level 12 and before", "the ends of sections at level 13 and before")]:
            self.assertTrue(r.OTHER < self.near(a, b) < r.SAME)
        self.assertTrue(r.OTHER < self.near("the same with UTF-8", "the same with UTF-8", "shown: a", "refused before the run") < r.SAME)

    def test_a_point_is_its_name(self):
        self.assertLess(r.alike(r.Case("a letter", "x.a", "", True), r.Case("a letter", "x.b", "", True))[0], r.SAME)
        self.assertEqual(r.alike(r.Case("a letter", "x.a", "", True), r.Case("told anew", "x.a", "", True))[0], 1.0)


class Merging(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.git("init", "-q", "-b", "main")
        for key, value in (("user.name", "t"), ("user.email", "t@example.org"), ("commit.gpgsign", "false")):
            self.git("config", key, value)
        old = {f"{PROGRAMS}dfl00{n}.cbl": f"program-id. DFL00{n}.\n" for n in range(1, 7)}
        self.commit({TABLE: HEAD + row("STF-001", "old"), CASES: "=== stf-001 old\ngoback.\n", POINTS: point("UCA001", "x.old", "old"), "docs/a.md": "STF-001. An old line with STF-002.\n", **old})

    def git(self, *args):
        return subprocess.run(["git", "-C", self.folder.name, *args], check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, files, branch=None):
        """Adds these texts at the end of the files, on a new branch from main if one is named."""
        if branch:
            self.git("checkout", "-q", "-b", branch, "main")
        for path, text in files.items():
            path = os.path.join(self.folder.name, path)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "a", encoding="utf8") as f:
                f.write(text)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "x")

    def run_it(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = r.main([self.folder.name, "incoming", *args])
        return code, out.getvalue()

    def two(self, base, incoming):
        self.commit(incoming, "incoming")
        self.commit(base, "base")

    def test_another_case_gets_the_next_number_at_every_place(self):
        self.two(
            {TABLE: row("STF-002", "UNSTRING without DELIMITED BY"), CASES: "=== stf-002 unstring\nunstring a.\n", POINTS: point("UCA002", "x.base", "a longer item"), f"{PROGRAMS}dfl007.cbl": "program-id. DFL007. move a.\n", "design/cases/dataflow.tsv": HEAD + row("DFL-007", "MOVE")},
            {TABLE: row("STF-002", "NUMVAL of a comma") + row("STF-003", "TRIM"), CASES: "=== stf-002 numval\nnumval b.\n", POINTS: point("UCA002", "x.incoming", "an odd digit"), "docs/a.md": "New: STF-002, 003 and UCA002.\n",
             f"{PROGRAMS}dfl007.cbl": "program-id. DFL007. call b.\n", "design/cases/dataflow.tsv": HEAD + row("DFL-007", "CALL"), "apps/cobaltite-cli/tests/three_ways/differences.tsv": f"java\t{PROGRAMS}dfl007.cbl#{r.three_ways_id('program-id. DFL007. call b.' + chr(10), 'IBM')}\twhy\n"},
        )
        before = self.git("for-each-ref")
        code, out = self.run_it("--do")
        self.assertEqual(code, 0, out)
        self.assertEqual((before, self.git("status", "--porcelain")), (self.git("for-each-ref"), ""))
        new = out.split()[-1]
        self.assertEqual(self.git("rev-parse", new + "^"), self.git("rev-parse", "incoming"))
        show = lambda path: self.git("show", f"{new}:{path}")
        self.assertIn("STF-004\tNUMVAL", show(TABLE))
        self.assertIn("=== stf-004 numval", show(CASES))
        self.assertIn("[UCA003]\n", show(POINTS) + "\n")
        self.assertIn("[UCA003.unguaranteed]", show(POINTS))
        # The old line speaks of something else.
        self.assertEqual(show("docs/a.md"), "STF-001. An old line with STF-002.\nNew: STF-004, 003 and UCA003.")
        self.assertEqual(show(f"{PROGRAMS}dfl008.cbl"), "program-id. DFL008. call b.")
        self.assertNotIn("dfl007.cbl", self.git("ls-tree", "-r", "--name-only", new))
        self.assertIn(f"dfl008.cbl#{r.three_ways_id('program-id. DFL008. call b.' + chr(10), 'IBM')}", show("apps/cobaltite-cli/tests/three_ways/differences.tsv"))

    def test_the_same_case_keeps_its_id_or_takes_that_of_the_base(self):
        self.two({TABLE: row("STF-002", "TRIM of spaces") + row("STF-003", "NUMVAL of a comma")}, {TABLE: row("STF-002", "NUMVAL of a comma") + row("STF-004", "x"), "docs/a.md": "Now STF-002.\n"})
        code, out = self.run_it()
        self.assertEqual(code, 0)
        self.assertIn("STF-002 -> STF-003 (2 places) is this row in the base", out)

    def test_a_doubt_writes_nothing(self):
        self.two({TABLE: row("STF-002", "the end of a section at level 12")}, {TABLE: row("STF-002", "the end of a section at level 13")})
        code, out = self.run_it("--do")
        self.assertEqual(code, 1)
        self.assertIn("nothing was written", out)
        self.assertIn("nothing to change", self.run_it("--do", "--same", "STF-002")[1])
        self.assertIn("STF-002 -> STF-003", self.run_it("--other", "STF-002")[1])

    def test_a_code_which_users_have_is_never_changed(self):
        # The code of main is that of the base: the incoming one is new, and moves.
        self.commit({POINTS: point("UCA002", "x.incoming", "an odd digit")}, "incoming")
        self.git("checkout", "-q", "main")
        self.commit({POINTS: point("UCA002", "x.main", "a longer item")})
        self.git("checkout", "-q", "-b", "base")
        code, out = self.run_it()
        self.assertEqual(code, 0)
        self.assertIn("UCA002 -> UCA003", out)
        # It is that of the incoming tree: the base has to change.
        self.git("branch", "-f", "main", "incoming")
        code, out = self.run_it()
        self.assertEqual(code, 1)
        self.assertIn("HAND UCA002: users have this code", out)
        self.assertNotIn("NEW", out)

    def test_a_worktree_with_changes(self):
        self.two({TABLE: row("STF-002", "UNSTRING without DELIMITED BY")}, {"docs/a.md": "x\n"})
        self.git("worktree", "add", "-q", os.path.join(self.folder.name, "tree"), "incoming")
        with open(os.path.join(self.folder.name, "tree", TABLE), "a", encoding="utf8") as f:
            f.write(row("STF-002", "NUMVAL of a comma"))
        tree, out = os.path.join(self.folder.name, "tree"), io.StringIO()
        with contextlib.redirect_stdout(out):
            r.main([self.folder.name, tree])
        self.assertIn("STF-002 -> STF-003", out.getvalue())
        with self.assertRaises(r.Wrong):
            r.main([self.folder.name, tree, "--do"])


if __name__ == "__main__":
    unittest.main()
