"""python3 tools/dev/tests_for_test.py: what tests-for.py finds for tables of cases, and which table of tests counts."""
import os
import shlex
import sys
import unittest
import unittest.mock

sys.dont_write_bytecode = True
from ways import tests_for as t  # noqa: E402

FOLDER = "apps/cobaltite-cli/tests/"
FILES = {
    FOLDER + "a_cases.rs": """
mod selection;

fn all_ways(file: &str) {
    for c in selection::selected(cases(file), |c| c.id) {}
}

#[test]
fn a_cases() {
    all_ways("a_cases.txt");
}

#[test]
fn b_cases() {
    all_ways("b_cases");
}

#[test]
fn rows_and_programs() {
    compare("a-table", "a_cases");
    compare("files.tsv", "b_cases");
}

#[test]
fn files() {
    let folder = "files";
}
""",
    FOLDER + "selection/mod.rs": 'pub fn selected() {\n    std::env::var("COBALTITE_CASES");\n}\n',
    FOLDER + "a_cases.txt": "=== a-001 one\nX\n=== a-002 two\nY\n",
    FOLDER + "b_cases.txt": "=== b-001 one\nX\n",
    "design/cases/a-table.tsv": f"id\ttest\nA-001\t{FOLDER}a_cases.rs::a_cases\nA-002\t{FOLDER}a_cases.rs::a_cases\n",
    "design/cases/files.tsv": f"id\ttest\nB-001\t{FOLDER}a_cases.rs::b_cases\n",
}


class Fake(t.Tree):
    def __init__(self, files):
        self.commit, self.rust, self.known, self.files = None, {}, dict(files), set(files)
        self.roots = [f for f in files if f in (FOLDER + "a_cases.rs", FOLDER + "s_cases.rs")]


class Changed(t.Needed):
    """One changed file of the tree above; `old` has what it was."""

    def __init__(self, path, old="", more=()):
        super().__init__("HEAD", "HEAD")
        self.tree, self.files, self.old = Fake(FILES | dict(more)), [path], lambda _: old
        self.look()


class Cases(unittest.TestCase):
    def test_a_changed_program_names_its_test(self):
        needed = Changed(FOLDER + "a_cases.txt", FILES[FOLDER + "a_cases.txt"].replace("Y", "Z"))
        self.assertEqual(list(needed.cases["cobaltite-cli", "a_cases", "a_cases"]), ["a-002"])
        # Named without `.txt`, and by a helper which takes the selection.
        needed = Changed(FOLDER + "b_cases.txt")
        self.assertEqual(list(needed.cases["cobaltite-cli", "a_cases", "b_cases"]), ["b-001"])

    def test_a_table_which_a_helper_reads_too(self):
        # As `all_ways` of call_cases.rs, which takes a program of call_cases.txt for the tests of the other tables.
        rust = FILES[FOLDER + "a_cases.rs"].replace("    for c in", '    let more = cases("a_cases.txt");\n    for c in')
        with unittest.mock.patch.dict(FILES, {FOLDER + "a_cases.rs": rust}):
            for path in (FOLDER + "a_cases.txt", "design/cases/a-table.tsv"):
                needed = Changed(path)
                self.assertEqual({test: list(ids) for (_, _, test), ids in needed.cases.items()}, {"a_cases": ["a-001", "a-002"]})
            needed = Changed(FOLDER + "b_cases.txt")
            self.assertEqual({test: list(ids) for (_, _, test), ids in needed.cases.items()}, {"b_cases": ["b-001"]})

    def test_a_changed_row_of_a_table_in_json(self):
        # As source_cases.json: its name is no id, and a test of another table which reads a program of it does not know its ids.
        path, rows = FOLDER + "s_cases.json", '[{"id": "S-1", "a": 1}, {"id": "S-2", "a": %d}]'
        tests = {
            path: rows % 2,
            FOLDER + "s_cases.rs": 'mod selection;\n\n#[test]\nfn programs() {\n    selection::selected(read("tests/s_cases.json"));\n}\n',
            FOLDER + "a_cases.rs": FILES[FOLDER + "a_cases.rs"].replace("fn files() {", 'fn files() {\n    selection::selected(include_str!("s_cases.json"));'),
        }
        with unittest.mock.patch.dict(FILES, tests):
            needed = Changed(path, rows % 1)
            self.assertEqual({(target, test): list(ids) for (_, target, test), ids in needed.cases.items()}, {("s_cases", "programs"): ["S-2"]})
            self.assertEqual(list(needed.some["cobaltite-cli", "a_cases"]), ["files"])
            self.assertEqual(needed.unknown, [])
            # A row which went changes none: all of them.
            needed = Changed(path, (rows % 2).replace("]", ', {"id": "S-3"}]'))
            self.assertEqual((dict(needed.cases), list(needed.some["cobaltite-cli", "s_cases"])), ({}, ["programs"]))
            # A file which does not read as rows gives no ids: every test naming it runs all its programs.
            for bad in ("{not json", '{"id": "S-1"}', '[{"x": 1}]'):
                with unittest.mock.patch.dict(FILES, tests | {path: bad}):
                    needed = Changed(path, rows % 1)
                    self.assertEqual(dict(needed.cases), {}, bad)
                    self.assertEqual(list(needed.some["cobaltite-cli", "s_cases"]), ["programs"], bad)
                    self.assertEqual(needed.unknown, [], bad)
                # Only when no test names it is the path unknown.
                with unittest.mock.patch.dict(FILES, {path: bad}, clear=True):
                    self.assertEqual(Changed(path, rows % 1).unknown, [path])

    def test_a_change_that_can_make_it_slower_asks_for_speed(self):
        needed = Changed("crates/cobaltite-semantics/src/lib.rs")
        told = needed.told()
        self.assertIn(f"tools/dev/speed.sh {shlex.quote(os.getcwd())}", told)
        self.assertIn("crates/cobaltite-semantics/src/lib.rs: the last commit, on a machine of the pool", told)
        # Up to three touched files are named, then how many more.
        four = ["crates/cobaltite-ir/src/a.rs", "crates/cobaltite-interp/src/b.rs",
                "crates/cobaltite-llvm/src/c.rs", "crates/cobaltite-native/src/d.rs"]
        needed = Changed(four[0], more={path: "" for path in four[1:]})
        needed.files = four
        told = needed.told()
        self.assertIn("; ".join(four[:3]) + " and 1 more: the last commit, on a machine of the pool", told)
        # The =speed line of the table names no test; excluded and unrelated paths ask for no speed.
        self.assertNotIn("=speed", t.Sources("=speed\tcrates/a/src/ -sql\n@area\tcli:a\n").lines)
        for path in ("crates/cobaltite-ir/src/sql.rs", "crates/cobaltite-java/src/CobolSql.java",
                     "docs/a.md", "crates/cobaltite-ir/tests/x.rs"):
            self.assertNotIn("speed.sh", Changed(path).told(), path)

    def test_a_changed_head_is_of_all_cases(self):
        needed = Changed(FOLDER + "a_cases.txt", "another head\n" + FILES[FOLDER + "a_cases.txt"])
        self.assertIn("a_cases", needed.some["cobaltite-cli", "a_cases"])
        self.assertFalse(needed.cases)

    def test_a_changed_row_names_the_comparison_too(self):
        needed = Changed("design/cases/a-table.tsv", FILES["design/cases/a-table.tsv"].replace("A-002", "A-009"))
        self.assertEqual(list(needed.cases["cobaltite-cli", "a_cases", "a_cases"]), ["a-002"])
        self.assertEqual(list(needed.some["cobaltite-cli", "a_cases"]), ["rows_and_programs"])
        # `files` alone is a word like others.
        needed = Changed("design/cases/files.tsv")
        self.assertEqual(list(needed.some["cobaltite-cli", "a_cases"]), ["rows_and_programs"])

    def test_a_program_in_brackets_is_the_case(self):
        # The row has the id of the row; the test runs the program which the cell names.
        path, test = "design/cases/a-table.tsv", f"{FOLDER}a_cases.rs::a_cases"
        needed = Changed(path, "", {path: f"id\ttest\nA-007\t{test}[call-address-mf.cbl]; {test}\n"})
        self.assertEqual(list(needed.cases["cobaltite-cli", "a_cases", "a_cases"]), ["call-address-mf", "A-007"])

    def test_a_table_which_no_test_names(self):
        self.assertEqual(list(t.unread_tables(Fake(FILES))), [])
        found = list(t.unread_tables(Fake(FILES | {FOLDER + "c_cases.txt": "=== c-1\n"})))
        self.assertEqual(found, [f"{FOLDER}c_cases.txt: no test names it, so a change of its cases names no test"])


class Newest(unittest.TestCase):
    def test_main_and_branch(self):
        base = {"a": "1", "b": "1", "c": "1", "d": "1", "e": "1"}
        own = {"a": "1", "b": "own", "c": "own", "e": "1", "new": "own"}
        main = {"a": "main", "b": "1", "c": "main", "d": "main", "more": "main"}
        self.assertEqual(t.joined(base, own, main), {"a": "main", "b": "own", "c": "own", "new": "own", "more": "main"})

    def test_a_line_of_main_counts_for_a_source_only(self):
        tree = Fake({"crates/cobaltite-x/src/new.rs": "", "crates/cobaltite-x/tests/y.rs": ""})
        own, newest = t.Sources(""), t.Sources("crates/cobaltite-x/src/new.rs\tx:y\ncrates/cobaltite-x/src/of_main.rs\tx:z\n")
        self.assertEqual(list(own.wrong(tree)), ["crates/cobaltite-x/src/new.rs has no line"])
        # What only main has is no fault of the branch.
        self.assertEqual(list(own.wrong(tree, newest)), [])


if __name__ == "__main__":
    unittest.main()
