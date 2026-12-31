"""python3 tools/dev/ways_test.py: the rows which say `yes` for a way that no test goes, and those which are left alone."""
import sys
import unittest

sys.dont_write_bytecode = True
import ways as w  # noqa: E402

CLI = "apps/cobaltite-cli/tests/"
FILES = {
    CLI + "a.rs": """
mod helper;

struct Folder;

impl Folder {
    fn both(&self) {
        self.command(&["run", "m.cbl"]);
        self.command(&[&["compile", "--dialect"][..]].concat());
    }
}

// "java" in a comment is no call.
#[test]
fn runs_only() {
    helper::told("run");
}

#[test]
fn two_ways() {
    Folder.both();
}

#[test]
fn all_ways() {
    Folder.both();
    helper::translated();
}

#[test]
fn in_java() {
    helper::translated();
}

#[test]
fn command_of_a_page() {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words);
}

#[test]
fn a_cases() {
    each(include_str!("a_cases.txt"), &["run", "compile", "java"]);
}

#[test]
fn without_txt() {
    each(cases("a_cases"), &["run", "compile", "java"]);
}
""",
    CLI + "helper/mod.rs": 'pub fn told(way: &str) {}\npub fn translated() {\n    start(&["java", "-o"]);\n}\n',
    CLI + "a_cases.txt": """head
=== x-001 a program
--- status 0 dialect MF compiled yes java no
--- not yet not supported in Java: this
display "check yes"
=== x-002-one a program
--- status 0 run yes compiled yes java yes
=== x-002-two a program
--- status 0 run yes compiled yes java no
=== x-0021 of another row
--- status 0 run yes compiled no java no
=== x-003 refused in every way
--- status stops compiled no java refused
""",
    CLI + "source_cases.rs": '#[test]\nfn source_cases() {\n    start(&["run"]);\n}\n',
    "apps/cobaltite-cli/src/index.rs": '#[test]\nfn key_of_a_file() {\n    key("run");\n}\n',
    "crates/cobaltite-interp/tests/b.rs": "#[test]\nfn interpreted() {\n    execute();\n}\n",
    "crates/cobaltite-interp/tests/c.rs": '#[path = "shared/mod.rs"]\nmod shared;\n',
    "crates/cobaltite-interp/tests/shared/mod.rs": "#[test]\nfn of_both() {\n    execute();\n}\n",
    "crates/cobaltite-java/tests/c.rs": '#[path = "../../cobaltite-interp/tests/shared/mod.rs"]\nmod shared;\n',
    "crates/cobaltite-parser/tests/d.rs": "#[test]\nfn parsed() {\n    parse();\n}\n",
}
HEADER = ["id", "run", "compiled", "java", "test", "state", "forms", "check", "graph"]


class Fake(w.tests_for.Tree):
    def __init__(self):
        self.commit, self.rust, self.known, self.files = None, {}, dict(FILES), set(FILES)
        self.roots = sorted(f for f in FILES if f.endswith(".rs") and f.count("/") == 3 and "/tests/" in f)


class Rows(unittest.TestCase):
    def found(self, tests, yes, id="Y-1", state="ok"):
        row = dict.fromkeys(HEADER, "read") | {"id": id, "test": tests, "state": state} | dict.fromkeys(yes.split(), "yes")
        errors, notes = w.look(Fake(), [("design/cases/x.tsv", HEADER, [row[h] for h in HEADER])])
        return " ".join(errors), " ".join(notes)

    def test_a_way_which_no_test_goes(self):
        errors, notes = self.found(CLI + "a.rs::runs_only", "run java")
        self.assertTrue(errors.startswith("x.tsv Y-1: `yes` for java, but runs_only does not go it"), errors)
        self.assertEqual(notes, "")
        self.assertIn("compiled, java", self.found("crates/cobaltite-interp/tests/b.rs::interpreted", "run compiled java")[0])

    def test_helpers_are_followed(self):
        for test, yes in (("runs_only", "run"), ("two_ways", "run compiled"), ("all_ways", "run compiled java"), ("in_java", "java")):
            self.assertEqual(self.found(CLI + f"a.rs::{test}", yes), ("", ""), test)
        self.assertIn("for java", self.found(CLI + "a.rs::two_ways", "run java")[0])
        self.assertEqual(self.found(CLI + "a.rs::two_ways; " + CLI + "a.rs::in_java", "run compiled java"), ("", ""))

    def test_a_file_of_two_crates(self):
        self.assertEqual(self.found("crates/cobaltite-interp/tests/shared/mod.rs::of_both", "run java"), ("", ""))

    def test_the_program_of_a_row_tells_its_ways(self):
        cases = CLI + "a.rs::a_cases"
        self.assertIn("for java", self.found(cases, "run compiled java", "X-001")[0])
        self.assertEqual(self.found(cases, "run compiled", "X-001"), ("", ""))
        self.assertIn("for java", self.found(CLI + "a.rs::without_txt", "run compiled java", "X-001")[0])
        errors, notes = self.found(cases, "run compiled java", "X-002")
        self.assertEqual((errors, notes), ("", "x.tsv X-002: some of its programs say `no` for java"))
        # `compile` refuses it too, which that table calls `no`.
        self.assertEqual(self.found(cases, "run compiled java", "X-003", "refused"), ("", ""))

    def test_code_before_the_ways_part(self):
        self.assertEqual(self.found("crates/cobaltite-parser/tests/d.rs::parsed", "run compiled java"), ("", ""))
        self.assertEqual(self.found(CLI + "source_cases.rs::source_cases", "run compiled java"), ("", ""))

    def test_what_cannot_be_told_is_a_note(self):
        for test in (CLI + "a.rs::command_of_a_page", "apps/cobaltite-cli/src/index.rs::key_of_a_file", CLI + "a.rs::gone", "tools/x.sh::text"):
            errors, notes = self.found(test, "run")
            self.assertEqual(errors, "")
            self.assertIn("does not tell", notes)
        errors, notes = self.found("crates/cobaltite-interp/tests/b.rs::interpreted", "run compiled", state="refused")
        self.assertEqual(errors, "")
        self.assertIn("for compiled", notes)

    def test_a_part_which_only_one_test_has(self):
        errors, notes = self.found(CLI + "a.rs::all_ways; " + CLI + "a.rs::runs_only (windows)", "run compiled java")
        self.assertEqual(errors, "")
        self.assertIn("runs_only goes only run: is what the row has from it tested for compiled, java?", notes)

    def test_nothing_is_asked_of_other_rows(self):
        self.assertEqual(self.found("", "run java", state="defect"), ("", ""))
        self.assertEqual(self.found(CLI + "a.rs::runs_only", "run"), ("", ""))


class Confirm(unittest.TestCase):
    def test_each_yes_with_its_test(self):
        row = dict.fromkeys(HEADER, "read") | {"id": "Y-1", "run": "yes", "compiled": "yes", "java": "yes", "state": "ok",
                                               "test": CLI + "a.rs::two_ways; " + CLI + "a.rs::runs_only"}
        found = list(w.confirmed(Fake(), [("x.tsv", HEADER, [row[h] for h in HEADER])]))
        self.assertEqual(found, [("Y-1", "run", CLI + "a.rs::two_ways", "goes it"), ("Y-1", "run", CLI + "a.rs::runs_only", "goes it"),
                                 ("Y-1", "compiled", CLI + "a.rs::two_ways", "goes it"), ("Y-1", "java", "-", "NO TEST GOES IT")])


class Tables(unittest.TestCase):
    def test_the_tests_named_here_are_there(self):
        root = w.os.path.join(w.os.path.dirname(w.os.path.abspath(__file__)), "../..")
        for test in w.SHARED:
            path, name = test.split("::")
            with open(w.os.path.join(root, path), encoding="utf-8") as f:
                self.assertIn(f"fn {name}(", f.read())
        for path in w.SHARED_FILES:
            self.assertTrue(w.os.path.exists(w.os.path.join(root, path)), path)


if __name__ == "__main__":
    unittest.main()
