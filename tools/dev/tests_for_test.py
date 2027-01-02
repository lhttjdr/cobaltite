"""python3 tools/dev/tests_for_test.py: what tests-for.py finds for tables of cases, shared surfaces and which table of tests counts."""
import os
import re
import shlex
import subprocess
import sys
import unittest
import unittest.mock

sys.dont_write_bytecode = True
import join_check as j  # noqa: E402
from ways import tests_for as t  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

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


SHEADER = "surface\tpaths\tcontract\tconsumers\trequired\tevidence\n"
SURFACE_FILES = {
    "crates/cobaltite-x/Cargo.toml": "",
    "crates/cobaltite-x/src/lib.rs": "pub fn a() {}\n",
    "crates/cobaltite-x/tests/y.rs": "#[test]\nfn one() {}\n#[test]\nfn two() {}\nfn helper() {}\n",
    "crates/cobaltite-x/tests/y/extra.rs": "#[test]\nfn three() {}\n",
    "crates/cobaltite-x/tests/m/main.rs": "#[test]\nfn main_test() {}\n",
    "crates/cobaltite-x/tests/a_cases.txt": "=== x-001 one\nX\n",
    "crates/cobaltite-x/tests/p.cbl": "       IDENTIFICATION DIVISION.\n",
    "crates/cobaltite-rules/tests/docs_contents.rs": "#[test]\nfn a() {}\n",
    "crates/cobaltite-rules/tests/manual_pages.rs": "#[test]\nfn b() {}\n",
    "crates/cobaltite-rules/tests/design_cases.rs": "#[test]\nfn c() {}\n",
    "apps/cobaltite-cli/Cargo.toml": "",
    "apps/cobaltite-cli/tests/golden.rs": "#[test]\nfn golden() {}\n",
    "apps/cobaltite-cli/tests/oracle.rs": "#[test]\nfn statements_of_pro_cobol() {}\n",
    "tools/dev/s_test.py": "",
    "docs/using/a.md": "",
    "docs/guide.md": "",
    "design/cases/a.tsv": "id\ttest\nA-1\tx\n",
}


def srow(surface="x.y", paths="docs/using/a.md", contract="one rule", consumers="parser; ir",
         required="test:x:y", evidence="docs/using/a.md"):
    return "\t".join((surface, paths, contract, consumers, required, evidence)) + "\n"


def surface_faults(table, extra=None, drop=()):
    files = {k: v for k, v in SURFACE_FILES.items() if k not in drop}
    if table is not None:
        files["design/interfaces.tsv"] = table
    files.update(extra or {})
    return t.Surfaces(Fake(files)).faults


def surface_needed(paths, table, extra=None):
    files = dict(SURFACE_FILES)
    files["design/interfaces.tsv"] = SHEADER + table
    files.update(extra or {})
    needed = t.Needed("HEAD", "HEAD")
    needed.tree, needed.files = Fake(files), list(paths)
    needed.surfaces()
    return needed


class Surfaces(unittest.TestCase):
    def test_a_valid_table_and_a_missing_one(self):
        self.assertEqual(surface_faults(SHEADER + srow()), [])
        self.assertEqual(surface_faults(SHEADER + "# comment\n\n" + srow("a.b", required="test:x")), [])
        self.assertEqual(surface_faults(None), [])
        # A directory entry, and a glob matching a file.
        self.assertEqual(surface_faults(SHEADER + srow(paths="crates/cobaltite-x/src", required="test:x")), [])
        self.assertEqual(surface_faults(SHEADER + srow(paths="apps/cobaltite-cli/tests/*.rs", required="test:x")), [])
        self.assertEqual(surface_faults(SHEADER + srow(paths="apps/cobaltite-cli/tests/x_*.rs", required="test:x")),
                         ["design/interfaces.tsv:2: surface x.y: path apps/cobaltite-cli/tests/x_*.rs matches no file of the tree"])

    def test_header_columns_and_row_faults(self):
        self.assertEqual(surface_faults("surface\tpaths\tcontract\n" + srow()),
                         ["design/interfaces.tsv:1: the header is not surface<TAB>paths<TAB>contract<TAB>consumers<TAB>required<TAB>evidence"])
        self.assertEqual(surface_faults(SHEADER + "a.b\tc\td\n"), ["design/interfaces.tsv:2: 3 columns, not 6"])
        self.assertEqual(surface_faults(SHEADER + srow() + srow()), ["design/interfaces.tsv:3: surface x.y is there twice"])
        for bad in ("Bad.Y", "nodot", "a..b", ".a"):
            self.assertIn(f"design/interfaces.tsv:2: surface {bad} is not lowercase dotted", surface_faults(SHEADER + srow(bad)))
        for args, what in ((dict(contract=""), "no contract"), (dict(consumers=""), "no consumer"), (dict(paths=""), "no path"),
                           (dict(required=""), "no required selector"), (dict(evidence=""), "no evidence")):
            self.assertIn(f"design/interfaces.tsv:2: surface x.y: {what}", surface_faults(SHEADER + srow(**args)))
        self.assertIn("design/interfaces.tsv:2: surface x.y: consumer nope is not one of the consumers of design/interfaces.md",
                      surface_faults(SHEADER + srow(consumers="parser; nope")))
        self.assertIn("design/interfaces.tsv:2: surface x.y: path docs/none.rs matches no file of the tree",
                      surface_faults(SHEADER + srow(paths="docs/none.rs")))
        self.assertIn("design/interfaces.tsv:2: surface x.y: evidence docs/none.md is not a file or a non-empty directory in the tree",
                      surface_faults(SHEADER + srow(evidence="docs/none.md")))
        # Evidence is a directory with files, or a file.
        self.assertEqual(surface_faults(SHEADER + srow(evidence="docs/using; crates/cobaltite-x/src/lib.rs")), [])

    def selectors(self, *selectors, extra=None):
        return surface_faults(SHEADER + srow(required="; ".join(selectors)), extra)

    def test_valid_selectors(self):
        for s in ("test:x", "test:x:y", "test:x:y::one", "test:x:y::three", "test:x:m::main_test",
                  "three_ways:*", "three_ways:y.rs", "three_ways:y.rs::one", "three_ways:y.rs::one#deadbeef",
                  "three_ways:y.rs::o*", "three_ways:y.rs::*",
                  "three_ways:p.cbl", "three_ways:p.cbl#deadbeef", "three_ways:a_cases.txt",
                  "three_ways:a_cases.txt::x-001#deadbeef", "three_ways:generated::MF accept*",
                  "three_ways:A-1", "three_ways:some other text", "three_ways:p.cbl#deadbeef,y.rs::two",
                  "docs", "golden:full", "tables", "script:tools/dev/s_test.py", "oracle:statements_of_pro_cobol"):
            self.assertEqual(self.selectors(s), [], s)

    def test_invalid_selectors(self):
        for s, what in (
                ("bogus:1", "required bogus:1 is not a selector: bogus:1"),
                ("test:", "required test: is not a selector: test:"),
                ("test:x:y:z", "required test:x:y:z is not a selector: test:x:y:z"),
                ("test:x::one", "required test:x::one is not a selector: test:x::one"),
                ("test:nope", "required test:nope names no crate cobaltite-nope"),
                ("test:x:nope", "required test:x:nope names no test target nope in cobaltite-x"),
                ("test:x:y::helper", "required test:x:y::helper names no test helper in crates/cobaltite-x/tests/y.rs"),
                ("test:x:y::one[x]", "required test:x:y::one[x] names no test one[x] in crates/cobaltite-x/tests/y.rs"),
                ("test:x:y::", "required test:x:y:: names no test  in crates/cobaltite-x/tests/y.rs"),
                ("three_ways:", "required three_ways: names no three_ways name (empty)"),
                ("three_ways:y.rs,", "required three_ways:y.rs, names no three_ways name (empty)"),
                ("three_ways:no_such.rs", "required three_ways:no_such.rs names no three_ways name no_such.rs"),
                ("three_ways:y.rs::nope", "required three_ways:y.rs::nope names no three_ways name y.rs::nope"),
                ("three_ways:y.rs::nope#deadbeef", "required three_ways:y.rs::nope#deadbeef names no three_ways name y.rs::nope#deadbeef"),
                ("three_ways:y.rs::one#deadbee", "required three_ways:y.rs::one#deadbee names no three_ways name y.rs::one#deadbee"),
                ("three_ways:y.rs::one#DEADBEEF", "required three_ways:y.rs::one#DEADBEEF names no three_ways name y.rs::one#DEADBEEF"),
                ("three_ways:y.rs::nothing*", "required three_ways:y.rs::nothing* names no three_ways name y.rs::nothing*"),
                ("three_ways:gone*", "required three_ways:gone* names no three_ways name gone*"),
                ("three_ways:gone.cbl", "required three_ways:gone.cbl names no three_ways name gone.cbl"),
                ("three_ways:gone.txt", "required three_ways:gone.txt names no three_ways name gone.txt"),
                ("three_ways:go*", "required three_ways:go* names no three_ways name go*"),
                ("three_ways:generated::", "required three_ways:generated:: names no three_ways name generated::"),
                ("three_ways:a_cases.txt::nope#deadbeef", "required three_ways:a_cases.txt::nope#deadbeef names no three_ways name a_cases.txt::nope#deadbeef"),
                ("three_ways:a_cases.txt::#deadbeef", "required three_ways:a_cases.txt::#deadbeef names no three_ways name a_cases.txt::#deadbeef"),
                ("three_ways:a_cases.txt::X-001#deadbeef", "required three_ways:a_cases.txt::X-001#deadbeef names no three_ways name a_cases.txt::X-001#deadbeef"),
                ("three_ways:*,y.rs", "required three_ways:*,y.rs names no three_ways name *"),
                ("three_ways:y.rs,*", "required three_ways:y.rs,* names no three_ways name *"),
                ("three_ways:gone.txt::x-001#deadbeef", "required three_ways:gone.txt::x-001#deadbeef names no three_ways name gone.txt::x-001#deadbeef"),
                ("three_ways:p.cbl::x#deadbeef", "required three_ways:p.cbl::x#deadbeef names no three_ways name p.cbl::x#deadbeef"),
                ("script:tools/dev/none.py", "required script:tools/dev/none.py names no script tools/dev/none.py"),
                ("script:other/s_test.py", "required script:other/s_test.py names no script other/s_test.py"),
                ("oracle:nope", "required oracle:nope names no oracle test nope")):
            self.assertIn(f"design/interfaces.tsv:2: surface x.y: {what}", self.selectors(s), s)

    def test_docs_golden_and_a_crate_without_tests(self):
        drop = {k for k in SURFACE_FILES if k.endswith(("design_cases.rs", "golden.rs"))}
        self.assertIn("design/interfaces.tsv:2: surface x.y: required docs names no docs test design_cases",
                      surface_faults(SHEADER + srow(required="docs"), drop=drop))
        self.assertIn("design/interfaces.tsv:2: surface x.y: required golden:full names no golden test",
                      surface_faults(SHEADER + srow(required="golden:full"), drop=drop))
        bare = {**SURFACE_FILES, "crates/cobaltite-n/Cargo.toml": ""}
        self.assertIn("design/interfaces.tsv:2: surface x.y: required test:n names no tests in cobaltite-n", self.selectors("test:n", extra=bare))
        sourced = {**SURFACE_FILES, "crates/cobaltite-s/Cargo.toml": "", "crates/cobaltite-s/src/lib.rs": "#[test]\nfn t() {}\n"}
        self.assertEqual(self.selectors("test:s", extra=sourced), [])

    def test_the_md_tables_and_tsv_ids_agree(self):
        md = "## The surfaces\n\n| Surface | Paths |\n| --- | --- |\n| `x.y` | p |\n\n## Known gaps\n\n| `other.surface` | p |\n"
        self.assertEqual(surface_faults(SHEADER + srow(), extra={"design/interfaces.md": md}), [])
        md_missing = "## The surfaces\n\n| `x.z` | p |\n"
        self.assertEqual(surface_faults(SHEADER + srow(), extra={"design/interfaces.md": md_missing}),
                         ["design/interfaces.tsv:2: surface x.y has no row in the tables of design/interfaces.md",
                          "design/interfaces.md:3: the table has surface x.z, which design/interfaces.tsv does not have"])
        # Another table outside "The surfaces" is not compared.
        self.assertEqual(surface_faults(SHEADER + srow(), extra={"design/interfaces.md": "| `a.b` | x |\n" + md}), [])

    def test_interfaces_touched(self):
        page = "design/page.md"
        text = "# Page\n\n## Interfaces touched\n\n- `x.y`\n- `no.such`\n\n## Next\n\n- `also.gone`\n"
        found = surface_faults(SHEADER + srow(), extra={page: text})
        self.assertEqual(found, ["design/page.md:6: Interfaces touched names surface no.such, which the table does not have"])
        inline = "design/inline.md"
        found = surface_faults(SHEADER + srow(), extra={inline: "# P\n\nInterfaces touched: `x.y`, `bad.id`.\n"})
        self.assertEqual(found, ["design/inline.md:3: Interfaces touched names surface bad.id, which the table does not have"])
        # Only top-level design/*.md are read.
        nested = {"design/sub/page.md": text}
        self.assertEqual(surface_faults(SHEADER + srow(), extra=nested), [])
        # Without the table the check is skipped.
        self.assertEqual(surface_faults(None, extra={page: text}), [])


class SurfacesNeeded(unittest.TestCase):
    def test_path_matching(self):
        self.assertTrue(t.path_matches("docs/using/a.md", "docs/using/a.md"))
        self.assertTrue(t.path_matches("docs/using", "docs/using/a.md"))
        self.assertFalse(t.path_matches("docs/using", "docs/usingx/a.md"))
        self.assertTrue(t.path_matches("docs/*.md", "docs/a.md"))
        self.assertFalse(t.path_matches("docs/*.md", "docs/x/a.md"))
        self.assertTrue(t.path_matches("docs/**", "docs/x/a.md"))
        self.assertTrue(t.path_matches("docs/**/a.md", "docs/a.md"))
        self.assertTrue(t.path_matches("docs/**/a.md", "docs/x/y/a.md"))
        self.assertFalse(t.path_matches("docs/**/a.md", "docs/x/y/b.md"))

    def test_all_matched_rows_are_collected(self):
        table = srow("a.one", paths="docs", required="test:x:y::one") + srow("b.two", paths="docs/using/a.md", required="test:x:y::two")
        needed = surface_needed(["docs/using/a.md"], table)
        self.assertEqual([(s, p) for s, p, _ in needed.surface_lines], [("a.one", "docs/using/a.md"), ("b.two", "docs/using/a.md")])
        self.assertEqual(list(needed.some["cobaltite-x", "y"]), ["one", "two"])
        self.assertEqual(needed.some["cobaltite-x", "y"]["one"], ["surface a.one: docs/using/a.md"])
        self.assertEqual(needed.some["cobaltite-x", "y"]["two"], ["surface b.two: docs/using/a.md"])

    def test_selectors_add_to_needed_and_the_commands(self):
        path = "apps/cobaltite-cli/tests/golden.rs"
        selectors = ("test:x; test:x:m; test:x:y::one; three_ways:y.rs,y.rs::two; three_ways:*; docs; golden:full; tables; "
                     "script:tools/dev/s_test.py; oracle:statements_of_pro_cobol")
        table = srow("a.one", paths=path, consumers="parser; ir", required=selectors)
        needed = surface_needed([path], table)
        why = f"surface a.one: {path}"
        self.assertEqual(needed.crates["cobaltite-x"], [why])
        self.assertEqual(needed.whole["cobaltite-x", "m"], [why])
        self.assertEqual(needed.some["cobaltite-x", "y"], {"one": [why]})
        self.assertEqual(needed.ways, {"y.rs": why, "y.rs::two": why})
        self.assertEqual(needed.whole["cobaltite-cli", "three_ways"], [why])
        self.assertEqual(needed.others[f"{t.CARGO} {t.DOCUMENTS}"], [why])
        self.assertEqual(needed.others[t.GOLDEN], [why])
        self.assertEqual(needed.others[t.TABLES], [why])
        self.assertEqual(needed.others["python3 tools/dev/s_test.py"], [why])
        self.assertEqual(needed.databases["statements_of_pro_cobol"], [why])
        lines = needed.told().splitlines()
        self.assertEqual(lines[1], f"surface a.one (parser; ir): {path}")
        command = next(i for i, l in enumerate(lines) if l.startswith(("cargo test", "COBALTITE_", "python3")))
        self.assertLess(1, command)
        self.assertTrue(any(l.startswith("COBALTITE_THREE_WAYS=") for l in lines))
        self.assertTrue(any("--test three_ways" in l and "three_ways -- three_ways" in l for l in lines))
        plan, left = needed.plan()
        self.assertIn(("cobaltite-x", "*", "-", ""), plan)
        self.assertNotIn(("cobaltite-cli", "three_ways", "-", ""), plan)
        self.assertIn("three_ways: left to the full test", left)
        self.assertIn(f"{t.GOLDEN}: left to the full test", left)
        self.assertFalse(any("precheck.py tables" in l for l in left))
        self.assertFalse(any("precheck.py tables" in "\t".join(r) for r in plan))

    def test_a_whole_target_drops_its_function(self):
        table = srow("a.one", paths="docs/using/a.md", required="test:x:y; test:x:y::one")
        needed = surface_needed(["docs/using/a.md"], table)
        told = needed.told()
        self.assertIn("--test y", told)
        self.assertNotIn("-- one", told)

    def test_a_faulty_row_is_a_note_and_the_rest_maps(self):
        table = srow("a.one", paths="docs/using/a.md", required="test:x:y::one") + srow("b.two", paths="docs", required="test:nope")
        needed = surface_needed(["docs/using/a.md"], table)
        self.assertEqual([s for s, _, _ in needed.surface_lines], ["a.one"])
        self.assertIn("design/interfaces.tsv:3: surface b.two: required test:nope names no crate cobaltite-nope", needed.notes)

    def test_check_on_the_tree(self):
        root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        done = subprocess.run([sys.executable, os.path.join(root, "tools/dev/tests-for.py"), "--check"], cwd=root, capture_output=True, text=True)
        self.assertEqual((done.returncode, done.stdout.strip()), (0, "every source file has its tests"))
        # A pool machine withholds reference/ from the working tree; its tracked files still count.
        with unittest.mock.patch.object(t, "git", return_value="reference/README.md\0"), unittest.mock.patch("os.path.exists", return_value=False):
            self.assertIn("reference/README.md", t.Tree().files)


class Mixed(t.Tree):
    """The real tree with some files' text replaced."""

    def __init__(self, base, texts):
        self.base, self.texts = base, dict(texts)
        self.commit, self.rust, self.known, self.files, self.roots = None, {}, {}, base.files, base.roots

    def read(self, path):
        return self.texts[path] if path in self.texts else self.base.read(path)

    def rust_of(self, path):
        return self.base.rust_of(path) if path not in self.texts else t.Rust(path, self.texts[path])


TRANSLATOR_WAYS = ["compile.rs", "programs.rs", "micro_focus.rs", "library_routines_java.rs",
                   "arithmetic_cases.txt", "strings_cases.txt", "control_cases.txt", "table_cases.txt"]
GUIDE_TESTS = ["guide_assign", "guide_chains", "guide_copybooks", "guide_directives", "guide_exhibit", "guide_program_names",
               "guide_replace", "guide_shells", "guide_source_units", "guide_sqlerrd", "guide_strict", "guide_versions"]


class RealTable(unittest.TestCase):
    """The mapping on the real tree: design/interfaces.tsv, tests-for.tsv, the docs, the three-way tables and the skill."""

    def setUp(self):
        self.before = os.getcwd()
        self.addCleanup(os.chdir, self.before)
        os.chdir(ROOT)
        if not hasattr(RealTable, "tree"):
            RealTable.tree = t.Tree()
        self.tree = RealTable.tree

    def needed(self, *paths, old=None, tree=None):
        """A real Needed.look() over `paths`; `old(path)` is the file before the change, empty by default so every line counts."""
        needed = t.Needed("HEAD", "HEAD")
        needed.tree = tree or self.tree
        needed.files = list(paths)
        needed.old = old if old is not None else (lambda _: "")
        needed.sources = t.Sources(t.newest_table(needed.tree, None) or needed.tree.read(t.TABLE))
        return needed.look()

    @staticmethod
    def short(crate):
        return crate[len("cobaltite-"):] if crate.startswith("cobaltite-") else crate

    def whole(self, needed):
        return {f"{self.short(c)}/{target}" for c, target in needed.whole}

    @staticmethod
    def surfaces(needed):
        return [s for s, _, _ in needed.surface_lines]

    @staticmethod
    def reading_tests(needed):
        return {f for tests in needed.some.values() for f in tests}

    def test_the_real_table_and_page_read_clean(self):
        surfaces = t.Surfaces(self.tree)
        self.assertEqual((len(surfaces.all), len(surfaces.rows), surfaces.faults), (63, 63, []))
        by = {r["surface"]: r for r in surfaces.rows}
        md = self.tree.read("design/interfaces.md")
        tables_md = md.split("\n## The surfaces\n", 1)[1].split("\n## ", 1)[0]
        self.assertEqual(len(re.findall(r"^### \d+\. ", tables_md, re.M)), 11)
        # A glob row of the real table matches one segment only.
        self.assertIn("apps/cobaltite-cli/tests/*_cases.txt", by["cases.tables"]["paths"])
        self.assertTrue(t.path_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/arithmetic_cases.txt"))
        self.assertFalse(t.path_matches("apps/cobaltite-cli/tests/*_cases.txt", "apps/cobaltite-cli/tests/sub/x_cases.txt"))
        # The rows the mapping needs are in the table.
        self.assertTrue({"test:cli:source_units", "test:cli:source_cases", "test:cli:guide_source_units"} <= set(by["ir.model"]["required"]))
        self.assertIn("test:cli:guide_source_units", by["ir.lower.recursion"]["required"])
        self.assertIn("three_ways:*", by["messages.three_ways"]["required"])
        self.assertIn("tables", by["messages.three_ways"]["required"])
        for name in ("messages.uca", "messages.three_ways", "messages.not_lowered", "messages.cli"):
            self.assertIn("tables", by[name]["required"], name)
        # The md page says the same numbers, has the selector tables row, and one reading definition with the tip rules.
        self.assertIn("Total: 63 surfaces in 11 areas", md)
        self.assertIn("| 8 |", next(l for l in md.splitlines() if l.startswith("| Rules, UCA codes and messages |")))
        self.assertEqual(next(n for n, l in enumerate(md.splitlines(), 1) if l.startswith("| `tables` |")), 59)
        self.assertIn("defines that reading from the code as it stands", md)
        reading = md.split("\n## Reading by tests-for.py\n", 1)[1].split("\n## ", 1)[0]
        self.assertIn("is a `#[test]` function", reading)
        self.assertIn("tests/<target>/main.rs", reading)
        self.assertIn("matched exactly as `selection.rs` `Pattern::Program` matches it", reading)
        self.assertIn("`three_ways:*` alone is valid as the whole-binary form", reading)
        self.assertIn("faults a missing table file (`{path}: the table file is missing`", reading)

    def test_grammar_and_parser_changes(self):
        kg = self.needed("crates/cobaltite-grammars/kg/Cobol.kg")
        self.assertEqual(self.surfaces(kg), ["grammar.cobol", "semantics.source_units"])
        self.assertTrue({"cobaltite-grammars", "cobaltite-parser", "cobaltite-kg", "cobaltite-semantics", "cobaltite-interp"} <= set(kg.crates))
        self.assertTrue({"cli/graph_warnings", "cli/guide_source_units", "cli/source_cases", "cli/source_units", "rules/every_form"} <= self.whole(kg))
        self.assertEqual(list(kg.ways), ["compile.rs", "arithmetic_cases.txt", "strings_cases.txt", "control_cases.txt", "table_cases.txt",
                                         "call_cases.txt", "data_cases.txt", "file_cases.txt", "directive_cases.txt"])
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", kg.others)
        self.assertIn(t.GOLDEN, kg.others)
        # Both matched surfaces give their reasons with the surface and the changed path.
        self.assertIn("surface grammar.cobol: crates/cobaltite-grammars/kg/Cobol.kg", kg.crates["cobaltite-parser"])
        self.assertIn("surface semantics.source_units: crates/cobaltite-grammars/kg/Cobol.kg", kg.crates["cobaltite-semantics"])
        self.assertIn("surface semantics.source_units: crates/cobaltite-grammars/kg/Cobol.kg",
                      kg.whole["cobaltite-cli", "source_units"])

        dialects = self.needed("crates/cobaltite-grammars/src/dialects.rs")
        self.assertEqual(self.surfaces(dialects), ["grammar.cobol"])
        self.assertIn("dialects::", dialects.some["cobaltite-grammars", "--lib"])
        self.assertEqual(list(dialects.ways), list(kg.ways))
        self.assertIn(t.GOLDEN, dialects.others)

        parser = self.needed("crates/cobaltite-parser/src/parser.rs")
        self.assertEqual(self.surfaces(parser), ["parser.core"])
        self.assertTrue({"cobaltite-core", "cobaltite-parser", "cobaltite-backend", "cobaltite-semantics"} <= set(parser.crates))
        self.assertTrue({("cobaltite-cli", "semantics"), ("cobaltite-cli", "check_for")} <= set(parser.whole))
        self.assertIn("parser::", parser.some["cobaltite-parser", "--lib"])
        self.assertEqual(list(parser.ways), ["compile.rs"])
        self.assertIn(t.GOLDEN, parser.others)

    def test_undefined_and_lowering_changes(self):
        undefined = self.needed("crates/cobaltite-ir/src/undefined.rs")
        self.assertEqual(self.surfaces(undefined), ["ir.model", "ir.undefined", "java.areas"])
        self.assertEqual(list(undefined.crates), ["cobaltite-java"])
        self.assertEqual(self.whole(undefined), {
            f"{crate}/{target}" for crate, target in (
                ("cli", "compile"), ("cli", "coverage"), ("cli", "file_cases"), ("cli", "flow_trace"), ("cli", "graph_cases"),
                ("cli", "guide_source_units"), ("cli", "jacoco"), ("cli", "reads"), ("cli", "source_cases"), ("cli", "source_units"),
                ("cli", "with_data"), ("interp", "mf_hostfd"), ("interp", "mf_organization"), ("interp", "micro_focus_bits"),
                ("interp", "programs"), ("interp", "sql"), ("java", "files_and_calls"), ("java", "mf_hostfd"), ("java", "programs"),
                ("java", "starting_values"))})
        self.assertEqual(list(undefined.ways), ["compile.rs", "programs.rs", "graph_cases.rs", "with_data.rs", "file_cases.txt",
                                                "arithmetic_cases.txt", "data_cases.txt", "table_cases.txt", "call_cases.txt",
                                                "pointers.rs", "files_and_calls.rs", "starting_values.rs"])
        self.assertIn(t.GOLDEN, undefined.others)

        lower = self.needed("crates/cobaltite-ir/src/lower.rs")
        self.assertEqual(self.surfaces(lower), ["ir.model", "ir.lower.recursion"])
        self.assertTrue({
            "cli/compile", "cli/graph_cases", "cli/guide_source_units", "cli/reads", "cli/source_cases", "cli/source_units",
            "cli/table_cases", "interp/gnucobol", "interp/micro_focus", "interp/objects", "interp/pcw", "interp/programs",
            "java/gnucobol", "java/keyed_and_sorted", "java/micro_focus", "java/objects", "java/programs", "java/recursion",
            "semantics/forbidden", "semantics/model"} <= self.whole(lower))
        self.assertEqual(list(lower.ways), ["compile.rs", "programs.rs", "graph_cases.rs", "objects.rs"])
        self.assertIn(t.GOLDEN, lower.others)

    def test_java_translator_changes(self):
        areas = self.needed("crates/cobaltite-java/src/areas.rs")
        self.assertEqual(self.surfaces(areas), ["ir.place.size", "java.translator", "java.areas"])
        self.assertEqual(list(areas.crates), ["cobaltite-java"])
        self.assertEqual(list(areas.ways), ["compile.rs", "programs.rs", "files_and_calls.rs", "starting_values.rs", "with_data.rs",
                                            "micro_focus.rs", "library_routines_java.rs", "arithmetic_cases.txt", "strings_cases.txt",
                                            "control_cases.txt", "table_cases.txt", "pointers.rs"])
        self.assertNotIn(("cobaltite-cli", "three_ways"), areas.whole)
        self.assertFalse(any("*" in name for name in areas.ways))
        self.assertTrue({("cobaltite-java", "files_and_calls"), ("cobaltite-java", "pointers"), ("cobaltite-java", "starting_values"),
                         ("cobaltite-cli", "library_routines_java")} <= set(areas.whole))
        self.assertIn("areas::", areas.some["cobaltite-java", "--lib"])
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", areas.others)

        cobol = self.needed("crates/cobaltite-java/src/Cobol.java")
        self.assertEqual(self.surfaces(cobol), ["runtime.core", "runtime.decimal", "java.translator", "java.runtime"])
        self.assertTrue({"cobaltite-runtime", "cobaltite-java"} <= set(cobol.crates))
        self.assertIn(t.GOLDEN, cobol.others)
        executed = self.needed("crates/cobaltite-java/src/executed.rs")
        self.assertEqual(self.surfaces(executed), ["java.translator", "java.areas"])
        self.assertFalse(any("*" in name for name in executed.ways))

    def test_rules_and_cli_message_changes(self):
        calls = self.needed("crates/cobaltite-rules/unspecified/calls.toml")
        self.assertEqual(self.surfaces(calls), ["java.unspecified", "messages.uca"])
        self.assertEqual(list(calls.crates), ["cobaltite-rules"])
        self.assertTrue({("cobaltite-rules", "unspecified"), ("cobaltite-cli", "unspecified"), ("cobaltite-cli", "policy_of_file"),
                         ("cobaltite-java", "unspecified")} <= set(calls.whole))
        self.assertEqual(set(calls.ways), {"compile.rs", "arithmetic_cases.txt", "table_cases.txt", "file_cases.txt", "unspecified.rs",
                                           "policy_of_file.rs", "input.rs"})
        self.assertIn(t.TABLES, calls.others)
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", calls.others)
        self.assertIn("python3 tools/dev/precheck_test.py", calls.others)

        cli = self.needed("apps/cobaltite-cli/src/unspecified.rs")
        self.assertEqual(self.surfaces(cli), ["messages.uca", "messages.cli", "cli.commands"])
        self.assertTrue({("cobaltite-cli", t_) for t_ in ("input", "settings", "unspecified", "policy_of_file", "help", "scan", "terminal")} <= set(cli.whole))
        self.assertIn("unspecified::", cli.some["cobaltite-cli", "--lib"])
        self.assertEqual(set(cli.ways), {"unspecified.rs", "policy_of_file.rs", "input.rs", "compile.rs", "with_data.rs"})
        self.assertIn(t.TABLES, cli.others)
        self.assertIn("python3 tools/dev/precheck_test.py", cli.others)
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", cli.others)

        run = self.needed("apps/cobaltite-cli/src/run.rs")
        self.assertEqual(self.surfaces(run), ["messages.cli", "analysis.check_for", "cli.commands"])
        self.assertTrue({"cli/check_for", "cli/unspecified", "cli/with_data"} <= self.whole(run))
        self.assertIn("usage_of_for", run.some["cobaltite-cli", "check_for"])
        self.assertIn(t.TABLES, run.others)

    def test_docs_pages_map_reading_tests_and_all_languages(self):
        en = self.needed("docs/using/other-results.md")
        zh = self.needed("docs/zh/using/other-results.md")
        gui = self.needed("docs/using/gui-features.md")
        self.assertEqual(len(self.reading_tests(en)), 37)
        self.assertEqual(self.reading_tests(zh), self.reading_tests(en))
        self.assertEqual(self.surfaces(en), ["docs.three_languages"])
        self.assertEqual(self.surfaces(zh), ["docs.three_languages"])
        self.assertTrue(all(("cobaltite-cli", name) in en.whole for name in GUIDE_TESTS))
        self.assertEqual(list(zh.whole), list(en.whole))
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", en.others)
        self.assertIn("python3 tools/dev/precheck_test.py", en.others)
        # A page with no reading test still gets the twelve guide tests and docs of the three languages.
        self.assertEqual(self.reading_tests(gui), set())
        self.assertEqual(self.surfaces(gui), ["docs.three_languages"])
        self.assertTrue(all(("cobaltite-cli", name) in gui.whole for name in GUIDE_TESTS))
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", gui.others)

    def test_three_way_and_reads_tables(self):
        tree = self.tree
        diff = "apps/cobaltite-cli/tests/three_ways/differences.tsv"
        real = tree.read(diff)
        lines = real.splitlines()
        last_program = lines[-1].split("\t")[1]
        added = self.needed(diff, tree=tree, old=lambda _: "\n".join(lines[:-1]) + "\n")
        self.assertEqual(self.surfaces(added), ["java.translator", "messages.three_ways", "corpus.compile_tests"])
        self.assertTrue(set(TRANSLATOR_WAYS) <= set(added.ways))
        self.assertIn(last_program, added.ways)
        self.assertIn(("cobaltite-cli", "three_ways"), added.whole)
        self.assertIn(t.TABLES, added.others)
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", added.others)
        self.assertIn("python3 tools/dev/precheck_test.py", added.others)
        # A changed row selects its old and its new program.
        idx = next(i for i, line in enumerate(lines) if line and not line.startswith("#") and "\t" in line and line.split("\t")[1] != "program")
        old_program = lines[idx].split("\t")[1]
        changed_line = "\t".join([lines[idx].split("\t")[0], "generated::changed program"] + lines[idx].split("\t")[2:])
        changed = self.needed(diff, tree=tree, old=lambda _: "\n".join(lines[:idx] + [changed_line] + lines[idx + 1:]) + "\n")
        self.assertIn(old_program, changed.ways)
        self.assertIn("generated::changed program", changed.ways)
        # A comma parts the names of the variable; a comment line selects nothing.
        comma = self.needed(diff, tree=Mixed(tree, {diff: real + "\njava status+out\tgenerated::a,generated::b\tx\n"}), old=lambda _: real)
        self.assertEqual(sorted(name for name in comma.ways if name not in TRANSLATOR_WAYS), ["generated::a*"])
        comment = self.needed(diff, tree=Mixed(tree, {diff: real + "\n# a comment only\n"}), old=lambda _: real)
        self.assertEqual(set(comment.ways), set(TRANSLATOR_WAYS))

        for path in ("apps/cobaltite-cli/tests/three_ways/messages.tsv", "apps/cobaltite-cli/tests/three_ways/not_yet.tsv"):
            table = self.needed(path, tree=tree, old=lambda _: "an old line\n")
            self.assertEqual(self.surfaces(table), ["java.translator", "messages.three_ways", "corpus.compile_tests"])
            self.assertEqual(list(table.crates), ["cobaltite-java"])
            self.assertEqual(self.whole(table), {"cli/compile", "cli/flow_trace", "cli/golden", "cli/graph_cases", "cli/library_routines_java",
                                                 "cli/reads", "cli/three_ways"})
            self.assertEqual(set(table.some["cobaltite-cli", "three_ways"]),
                             {"a_class_which_cannot_start_is_not_yet", "differences_need_a_line", "results_of_run"})
            self.assertEqual(set(table.ways), set(TRANSLATOR_WAYS))
            self.assertIn(("cobaltite-cli", "three_ways"), table.whole)
            self.assertIn(t.TABLES, table.others)
            self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", table.others)
            self.assertIn("python3 tools/dev/precheck_test.py", table.others)
            self.assertTrue(any("name the ones they are for in COBALTITE_THREE_WAYS" in note for note in table.notes))

        lowered = self.needed("apps/cobaltite-cli/tests/reads/not-lowered.tsv", tree=tree, old=lambda _: "an old line\n")
        self.assertEqual(self.surfaces(lowered), ["messages.not_lowered", "corpus.compile_tests"])
        self.assertEqual(self.whole(lowered), {"cli/compile", "cli/flow_trace", "cli/golden", "cli/graph_cases", "cli/reads"})
        self.assertEqual(list(lowered.ways), ["compile.rs"])
        self.assertIn(t.TABLES, lowered.others)
        self.assertIn(t.GOLDEN, lowered.others)

    def test_vendor_oracle_has_no_surface(self):
        aq = self.needed("vendor/oracle/src/aq.rs")
        self.assertEqual(aq.surface_lines, [])
        self.assertEqual(list(aq.crates), ["cobaltite-description"])
        self.assertEqual(list(aq.databases), ["statements_of_pro_cobol"])
        self.assertEqual(aq.others, {})

    def test_three_ways_names_on_the_real_tree(self):
        tree = self.tree
        fn = sorted(t.test_functions(tree, "apps/cobaltite-cli/tests/compile.rs"))[0]
        case_file = "apps/cobaltite-cli/tests/arithmetic_cases.txt"
        case = next(i for i in t.blocks(tree.read(case_file)) if i)
        wrong = case.lower() if case.lower() != case else case.upper()
        accepted = ["generated::MF accept x", f"compile.rs::{fn}", f"compile.rs::{fn}#deadbeef", f"compile.rs::{fn[:4]}*",
                    "compile.rs::*", "giving-mf.cbl", "giving-mf.cbl#deadbeef", "apps/cobaltite-cli/tests/compile/giving-mf.cbl#deadbeef",
                    "arithmetic_cases.txt", f"arithmetic_cases.txt::{case}#deadbeef", f"{case_file}::{case}#deadbeef", case,
                    "TSF-001", "compile.rs", "any other text"]
        for name in accepted:
            self.assertIsNone(t.three_ways_fault(name, tree), name)
            self.assertIsNone(t.selector_fault("three_ways:" + name, tree), name)
        rejected = ["", "generated::", "nosuch.rs", "compile.rs::no_such_test", "nosuch.cbl", "nosuch.txt",
                    "compile.rs::nosuchprefix*", "compile.rs::no_such_test#deadbeef", "apps/nope.cbl#deadbeef",
                    f"compile.rs::{fn}#NOTHEX", f"compile.rs::{fn}#deadbee", "arithmetic_cases.txt::NO-SUCH#deadbeef",
                    "nosuch.txt::x#deadbeef", f"{case_file}::#deadbeef", f"{case_file}::{wrong}#deadbeef", "*"]
        for name in rejected:
            self.assertTrue(t.three_ways_fault(name, tree), name)
        self.assertIsNone(t.selector_fault("three_ways:*", tree))
        self.assertIsNone(t.selector_fault("three_ways:*", tree))
        self.assertEqual(t.selector_fault("three_ways:*,compile.rs", tree), "names no three_ways name *")
        self.assertEqual(t.selector_fault("three_ways:compile.rs,*", tree), "names no three_ways name *")

    def test_plan_and_join_check_read_the_real_mapping(self):
        needed = self.needed("apps/cobaltite-cli/tests/three_ways/messages.tsv")
        rows, left = needed.plan()
        text = "\n".join(["\t".join(r) for r in rows] + [f"# {line}" for line in left])
        self.assertTrue(all(len(r) == 4 for r in rows))
        self.assertIn("three_ways: left to the full test", left)
        self.assertNotIn(t.TABLES, text)
        self.assertNotIn("python3 tools/dev/precheck_test.py", text)
        parsed, dropped = j.planned(text)
        self.assertEqual(parsed, [(c, target, tuple(f.split()), "" if ids == "-" else ids) for c, target, ids, f in rows])
        self.assertEqual(dropped, left)
        # golden:full is another left line of the plan.
        gold = self.needed("crates/cobaltite-grammars/kg/Cobol.kg")
        rows, left = gold.plan()
        self.assertTrue(all(len(r) == 4 for r in rows))
        self.assertIn(f"{t.GOLDEN}: left to the full test", left)
        self.assertNotIn(t.GOLDEN, "\n".join("\t".join(r) for r in rows))
        parsed, dropped = j.planned("\n".join(["\t".join(r) for r in rows] + [f"# {line}" for line in left]))
        self.assertEqual((parsed, dropped), ([(c, target, tuple(f.split()), "" if ids == "-" else ids) for c, target, ids, f in rows], left))
        # The commands `told()` prints name the docs and tables commands which `--plan` leaves out.
        told = needed.told()
        self.assertIn(t.TABLES, told)
        self.assertIn(f"{t.CARGO} {t.DOCUMENTS}", told)

    def skill_section(self):
        with open("tools/pm/DESIGN.md", encoding="utf-8") as f:
            design = f.read()
        block = re.search(r"### 18\.7 .*?\n.*?\n```\n(.*?)\n```", design, re.S)
        with open(".claude/skills/task-work/SKILL.md", encoding="utf-8") as f:
            skill = f.read()
        section = re.search(r"(## Public surface: read before coding, and write in your Result\n.*?)(?=\n## )", skill, re.S)
        self.assertIsNotNone(block)
        self.assertIsNotNone(section)
        return block.group(1), section.group(1).strip()

    def test_skill_public_surface_section_matches_design(self):
        block, section = self.skill_section()
        self.assertEqual(section, block)

    def test_skill_result_block_has_the_five_fields(self):
        _, section = self.skill_section()
        self.assertIn("Public surface: none", section)
        self.assertIn("- surface: <id> | files: <path or glob>, … | codes: … | fronts: … | dialects: …", section)
        self.assertIn("`surface` and `files` at least one, `fronts` and `dialects` required", section)
        self.assertNotIn(" | consumers:", section)
        self.assertNotIn(" | changed:", section)
        before_the_block = section.split("for each changed surface")[0].replace("changed surface", "")
        self.assertNotIn("changed", before_the_block)


class ExecutableCaseFile(unittest.TestCase):
    """PCK-041: executable_case_file is every file under tests/ except *.rs and *.md."""

    TRUE = [
        "apps/cobaltite-cli/tests/compile/a.cbl", "apps/cobaltite-cli/tests/flow/controls/a.cbl",
        "apps/cobaltite-cli/tests/flow/programs/a.cbl", "apps/cobaltite-cli/tests/graph/calls/src/a.cbl",
        "apps/cobaltite-cli/tests/graph/cases/mf/src/a.cbl", "apps/cobaltite-cli/tests/graph/text/src/a.cbl",
        "apps/cobaltite-cli/tests/inline/a.cbl", "apps/cobaltite-cli/tests/usage-bytes/a.cbl",
        "apps/cobaltite-cli/tests/settings/ITEMIN", "apps/cobaltite-cli/tests/settings/cobaltite.toml",
        "apps/cobaltite-cli/tests/oracle/a.cbl", "apps/cobaltite-cli/tests/oracle-sjis/a.cbl",
        "apps/cobaltite-cli/tests/oracle-refused/a.cbl", "apps/cobaltite-cli/tests/oracle-statements/a.cbl",
        "apps/cobaltite-cli/tests/strings_cases.txt", "apps/cobaltite-cli/tests/source_cases.json",
        "apps/cobaltite-cli/tests/floating_moves.txt", "apps/cobaltite-cli/tests/mq/client.c",
        "crates/cobaltite-interp/tests/pcw/a.cbl", "crates/cobaltite-parser/tests/micro_focus/a.cbl",
        "crates/cobaltite-cobol/tests/data/a.cbl", "crates/cobaltite-semantics/tests/understood/a.cob",
    ]
    FALSE = [
        "apps/cobaltite-cli/tests/compile.rs", "apps/cobaltite-cli/tests/three_ways/corpus.rs",
        "crates/cobaltite-interp/tests/pcw.rs", "apps/cobaltite-cli/src/run.rs", "design/precheck.md",
        "tools/dev/precheck.py", "docs/using/a.md",
        "apps/cobaltite-cli/tests/oracle-defects/README.md", "crates/cobaltite-parser/tests/diagrams/README.md",
    ]

    def test_executable_case_files_survey_the_test_folders(self):
        self.assertEqual(len(self.TRUE), 22)
        self.assertEqual(len(self.FALSE), 9)
        self.assertEqual([path for path in self.TRUE if not t.executable_case_file(path)], [])
        self.assertEqual([path for path in self.FALSE if t.executable_case_file(path)], [])


if __name__ == "__main__":
    unittest.main()
