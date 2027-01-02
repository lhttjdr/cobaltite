"""python3 tools/dev/tests_for_test.py: what tests-for.py finds for tables of cases, shared surfaces and which table of tests counts."""
import os
import shlex
import subprocess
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


if __name__ == "__main__":
    unittest.main()
