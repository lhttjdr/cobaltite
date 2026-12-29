"""python3 tools/dev/precheck_test.py: the checks of precheck.py, each with what it finds and what it leaves alone."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
import precheck as p  # noqa: E402


class OpenForms(unittest.TestCase):
    def test_a_list_only_gets_shorter(self):
        before = ["mf/A", "mf/A:X", "mf/A:Y", "mf/B:Z"]
        self.assertEqual(p.reopened(before, ["mf/A", "mf/B:Z"]), [])
        self.assertEqual(p.reopened(before, before), [])
        # The first commit with lists has nothing to be compared with.
        self.assertEqual(p.reopened([], before), [])
        # One taken away does not pay for another.
        found = p.reopened(before, ["mf/A", "mf/A:X", "mf/A:W", "mf/B:Z"])
        self.assertEqual(len(found), 1)
        self.assertIn("mf/A:W is open now", found[0])

    def test_a_diagram_drawn_anew(self):
        before = ["mf/A", "mf/A:X"]
        self.assertEqual(p.reopened(before, ["mf/A", "mf/A:W"], {"mf/A"}), [])
        self.assertEqual(len(p.reopened(before, ["mf/A", "mf/A:X", "mf/A:W"], {"mf/A"})), 1)
        self.assertEqual(len(p.reopened(before, ["mf/A", "mf/A:W"], {"mf/AB"})), 1)
        self.assertEqual(len(p.reopened(before, [*before, "mf/C"], {"mf/C"})), 1)

    def test_a_renamed_diagram(self):
        before = ["mf/A", "mf/A:X", "mf/B"]
        self.assertEqual(p.reopened(before, ["mf/C", "mf/C:X", "mf/B"], (), {"mf/C": "mf/A"}), [])
        self.assertEqual(p.under_new_names(before, {"mf/C": "mf/A"}), {"mf/C", "mf/C:X", "mf/B"})
        self.assertEqual(len(p.reopened(before, ["mf/C", "mf/C:Y", "mf/B"], (), {"mf/C": "mf/A"})), 1)

    def test_which_diagrams_are_drawn_anew(self):
        file = f"{p.DIAGRAMS}/mf/".__add__
        texts = {"A": "id: A\nplace: source\n---\nX  [ Y ]\n", "note": "id: A\n# more\nplace: source\n---\nX [ Y ]\n",
                 "place": "id: A\nplace: procedure\n---\nX [ Y ]\n", "body": "id: A\nplace: source\n---\nX [ Z ]\n"}
        def of(new, state="M", before="A.ebnf", now="A.ebnf", kept=("mf/A",)):
            return p.redrawn([(state, file(before), file(now))], lambda _: texts["A"], lambda _: texts[new], kept)
        self.assertEqual(of("note"), (set(), {}))
        self.assertEqual(of("place"), ({"mf/A"}, {}))
        self.assertEqual(of("body"), ({"mf/A"}, {}))
        self.assertEqual(of("A", "A", "A@3.0.ebnf", "A@3.0.ebnf"), ({"mf/A"}, {}))
        self.assertEqual(of("A", "R", now="B.ebnf", kept=("mf/B",)), (set(), {"mf/B": "mf/A"}))
        self.assertEqual(of("body", "R", now="B.ebnf", kept=("mf/B",)), ({"mf/B"}, {"mf/B": "mf/A"}))
        # Another file of the diagram is still there, or only its versions were renamed.
        self.assertEqual(of("A", "R", now="B.ebnf", kept=("mf/A", "mf/B")), (set(), {}))
        self.assertEqual(of("A", "R", now="A@2.1.ebnf"), (set(), {}))
        self.assertEqual(p.redrawn([("M", f"{p.DIAGRAMS}/lists/a.tsv", f"{p.DIAGRAMS}/lists/a.tsv")], None, None, ()), (set(), {}))

    def test_a_merge_keeps_what_a_parent_answers(self):
        ours, theirs = ("aaaaaaaaaa", ["mf/A", "mf/A:X"], {}), ("bbbbbbbbbb", ["mf/A"], {"mf/A:X": ["a.tsv A-1"]})
        self.assertEqual(p.lost(["mf/A"], [ours, theirs], ["mf/A"]), [])
        found = p.lost(["mf/A", "mf/A:X"], [ours, theirs], ["mf/A", "mf/A:X"])
        self.assertEqual(len(found), 1)
        self.assertIn("mf/A:X has its rows in bbbbbbbbb,", found[0])
        # Written again after the merge; a row which leaves a way open; a form which is new to the parent.
        self.assertEqual(p.lost(["mf/A", "mf/A:X"], [ours, theirs], ["mf/A"]), [])
        self.assertEqual(p.lost(["mf/A"], [("c", ["mf/A"], {"mf/A": ["a.tsv A-1"]})], ["mf/A"]), [])
        self.assertEqual(p.lost(["mf/C"], [ours, theirs], ["mf/C"]), [])

    def test_the_rows_of_forms(self):
        tables = [("design/cases/a.tsv", "id\tforms\tcheck\nA-1\tmf/A; mf/A:X\tyes\nA-2\t\tyes\nA-3\tmf/A:X\tyes\n"),
                  ("design/cases/b.tsv", "id\tstate\nB-1\tok\n"), ("design/cases/c.tsv", "")]
        self.assertEqual(p.forms_of_rows(tables), {"mf/A": ["a.tsv A-1"], "mf/A:X": ["a.tsv A-1", "a.tsv A-3"]})

    def test_what_to_look_at_again(self):
        rows = {"mf/A": ["a.tsv A-1"], "mf/A:X~2": ["a.tsv A-1", "a.tsv A-3"], "mf/AB": ["a.tsv A-4"]}
        self.assertEqual(p.form_notes(set(), rows, ["mf/A", "mf/B"], ["mf/B"]), [])
        found = p.form_notes({"mf/A"}, rows, ["mf/B", "mf/B:Y"], ["mf/B"])
        self.assertEqual([n.split(":")[0] for n in found], ["a.tsv A-1", "a.tsv A-3", "mf/B"])
        self.assertIn("mf/A; mf/A:X~2 changed", found[0])
        self.assertIn("mf/B:Y left the list", found[2])


class Docs(unittest.TestCase):
    def text(self, path, old, new):
        return p.docs_text(path, old, new, {n for n, line in enumerate(new.splitlines(), 1) if line not in old.splitlines()})

    def test_ledger_ids_and_dates(self):
        found = self.text("docs/x.md", "Old (T0001).\n", "Old (T0001), more.\nNew (T0002), since 2026-12-28.\n")
        self.assertEqual([f.split(" (")[0] for f in found],
                         ["docs/x.md:2: id of a ledger task in the docs: T0002", "docs/x.md:2: date in the docs: 2026-12-28"])
        # A record of a search has its date.
        self.assertEqual(self.text("docs/evidence/README.md", "", "Searched 2026-12-28.\n"), [])

    def test_spacing(self):
        self.assertEqual(len(self.text("docs/ja/x.md", "", "画面はCOBOL です。\n")), 1)
        self.assertEqual(len(self.text("docs/ja/x.md", "", "`two_runs.rs` 、実行\n")), 1)
        right = "| `x`（UNIX） | 画面の `READ` は 9/068 です。 |\n- 「開く」・`x`・終わり\n[読む](a読b.md)\n```\n画面COBOL\n```\n"
        self.assertEqual(self.text("docs/ja/x.md", "", right), [])
        self.assertEqual(self.text("docs/x.md", "", "The word 画面x.\n"), [])

    def test_languages(self):
        class Change:
            files = {f: f for f in ("docs/a.md", "docs/zh/a.md", "docs/zh/b.md", "docs/zh/c.md", "docs/ja/c.md", "docs/d.tsv",
                                    "docs/e.md", "docs/zh/e.md", "docs/ja/e.md")}
        # b is a correction of one translation.
        self.assertEqual([f.split(":")[0] for f in p.languages(Change)], ["docs/ja/a.md", "docs/c.md"])

    def test_evidence_is_english_only(self):
        class English:
            files = {"docs/evidence/sql.md": "docs/evidence/sql.md"}

        class Translated:
            files = {f: f for f in ("docs/evidence/sql.md", "docs/zh/evidence/sql.md")}
        self.assertEqual(p.languages(English), [])
        self.assertEqual([f.split(":")[0] for f in p.languages(Translated)], ["docs/zh/evidence/sql.md"])


class Inventory(unittest.TestCase):
    rows = p.inventory_rows("code\tclass\nUFI001\tunknown\tnone\tregistered\ta.rs:2\tx\nUFI002\tundefined\tnone\tregistered\ta.rs:1\tx\n")

    def test_totals(self):
        def page(n, unknown):
            return f"[unspecified-inventory.tsv](unspecified-inventory.tsv) has {n} rows: x\n\n- Classes: 1 `undefined`, {unknown} `unknown`.\n"
        self.assertEqual(p.totals(self.rows, "p", page(2, 1)), [])
        self.assertEqual(len(p.totals(self.rows, "p", page(1, 1))), 1)
        self.assertEqual(len(p.totals(self.rows, "p", page(2, 11))), 1)
        zh = "[unspecified-inventory.tsv](../unspecified-inventory.tsv) 有 3 行：x\n- 分类：1 个 `undefined`，1 个 `unknown`。\n"
        ja = "[unspecified-inventory.tsv](../unspecified-inventory.tsv) は 2 行です\n- 分類：`undefined` 1、`unknown` 2。\n"
        self.assertEqual(len(p.totals(self.rows, "zh", zh)), 1)
        self.assertEqual(len(p.totals(self.rows, "ja", ja)), 1)

    def test_sites_of_new_rows(self):
        file = 'fn f() {\n    decide("UFI001");\n    decide("UFI002");\n}\n'
        self.assertEqual(p.sites([], self.rows, lambda _: file), [f"{p.INVENTORY}:3: UFI002 is at a.rs:3, not :1"])
        self.assertEqual(p.sites(self.rows, self.rows, lambda _: file), [])


class Refusals(unittest.TestCase):
    def test_strings_of_rust(self):
        source = "// \"no\"\nlet a = 'x'; let q = '\"';\nf(\"one \\\n    two \\\"q\\\"\", r#\"raw \"r\"\"#); /* \"no\" */ fn g<'a>(x: &'a str) {}\n"
        self.assertEqual(p.strings(source), [(3, 4, 'one two "q"'), (4, 4, 'raw "r"')])

    def test_words_no_test_has(self):
        cut = "not supported: OPEN of the file {name}: the changes in {} cannot be cut: {e}"
        locked = "not supported: OPEN of the file {name}: another run has locked it"
        new = [("a.rs:1", cut), ("a.rs:2", locked)]
        tests = ['assert!(e.contains("another run has locked it"));', 'contains("not supported: OPEN of the file F")']
        others = [f"not supported: OPEN of the file {{name}}: reason {n} of the disk" for n in range(3)]
        self.assertEqual(p.untested(new, [cut, locked, *others], tests), [("a.rs:1", cut)])

    def test_words_around_what_a_message_fills_in(self):
        screen = "not supported: {statement} with {}, whose area is there only while {} is open, which is not followed; {tail}"
        into = "not supported: UNSTRING into {}, whose area is there only while {} is open, which fills only part of it"
        others = [f"{n} with {{}}, whose area is there only while {{}} is open, which is not followed" for n in "abc"]
        # The end is left out by the test, and what is only of this message is there.
        tests = ['contains("not supported: a statement for the screen with FA, whose area is there only while F is open")']
        self.assertEqual(p.untested([("a", screen)], [screen, *others], tests), [])
        self.assertEqual(p.untested([("a", into)], [into, *others], ['contains("UNSTRING into FA, whose")']), [])
        self.assertEqual(len(p.untested([("a", into)], [into, *others], tests)), 1)

    def test_of_a_repository(self):
        with tempfile.TemporaryDirectory() as folder:
            before = os.getcwd()
            os.chdir(folder)
            try:
                def commit(files):
                    for path, text in files.items():
                        os.makedirs(os.path.dirname(path), exist_ok=True)
                        with open(path, "w", encoding="utf-8") as f:
                            f.write(text)
                    subprocess.run(["git", "add", "-A"], check=True)
                    subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "x"], check=True)

                subprocess.run(["git", "init", "-q", "-b", "main"], check=True)
                commit({"crates/c/Cargo.toml": "", "crates/c/src/lib.rs": 'fn a() { f("an old refusal which is not supported") }\n'})
                commit({"crates/c/src/lib.rs": 'fn a() { f("an old refusal which is not supported") }\n'
                                               'fn b() { f("READ of a tape is not supported"); decide("UFI001") }\n'
                                               'fn c() { f("WRITE to a drum is not supported"); f("internal error: this cannot happen here") }\n',
                        "crates/c/tests/t.rs": '#[test]\nfn t() { assert!(run("READ of a tape is not supported")) }\n',
                        "crates/c/tests/more/x.rs": ""})
                change = p.Change("HEAD^")
                self.assertEqual(p.refusals(change), [
                    "crates/c/src/lib.rs:2: UFI001 is named by no test",
                    "crates/c/src/lib.rs:3: no test has the words of this refusal: WRITE to a drum is not supported"])
                tracked = set(p.git("ls-files").splitlines())
                self.assertEqual([(c, sorted(o)) for c, o in p.crates(change, tracked)], [("c", ["--lib", "--test t"])])
            finally:
                os.chdir(before)


class Guide(unittest.TestCase):
    def test_new_points_which_the_guide_does_not_name(self):
        points = "crates/cobaltite-rules/unspecified/a.toml"
        with tempfile.TemporaryDirectory() as folder:
            before = os.getcwd()
            os.chdir(folder)
            try:
                def commit(files):
                    for path, text in files.items():
                        os.makedirs(os.path.dirname(path), exist_ok=True)
                        with open(path, "w") as f:
                            f.write(text)
                    p.git("add", "-A")
                    p.git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "c")

                p.git("init", "-q")
                commit({points: "[UAA001]\n", "docs/using/a.md": "x\n"})
                commit({points: "[UAA001]\n[UAA002]\n[UAA003]\n", "docs/using/a.md": "Set `UAA003`.\n"})
                self.assertEqual([n.split()[0] for n in p.not_in_guide(p.Change("HEAD^"))], ["UAA002"])
            finally:
                os.chdir(before)


class LineEnds(unittest.TestCase):
    source = ('const PAGE: &str = include_str!("../../../docs/using/a.md");\n'
              'fn blocks(page: &str) -> Vec<&str> {\n    page.split(&format!("```{language}\\n")).collect()\n}\n')

    def found(self, source, path="apps/a/tests/a.rs", added=frozenset(range(1, 9))):
        return [n.split(": ")[0] for n in p.line_ends(path, source, added)]

    def test_a_file_of_the_repository_searched_for_lf(self):
        self.assertEqual(self.found(self.source), ["apps/a/tests/a.rs:1"])
        read = 'let t = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("a.txt")).unwrap();\nt.split_once(\'\\n\');\n'
        self.assertEqual(self.found(read), ["apps/a/tests/a.rs:1"])
        self.assertEqual(self.found(self.source, added={2, 3}), [])
        self.assertEqual(self.found(self.source, "apps/a/src/a.rs"), [])

    def test_line_ends_taken_into_account(self):
        for taken in ('.replace("\\r\\n", "\\n")', ".replace('\\r', \"\")"):
            self.assertEqual(self.found(self.source.replace('a.md")', 'a.md")' + taken)), [])
        self.assertEqual(self.found(self.source.replace('a.md")', 'a.md").lines()')), [])
        # A file which the test wrote itself has the line ends of the test.
        self.assertEqual(self.found('let t = fs::read_to_string(folder.join("out")).unwrap();\nt.contains("a\\n");\n'), [])
        self.assertEqual(self.found(self.source.replace("\\n", "")), [])


class OnWindows(unittest.TestCase):
    path = 'let place = 1;\nrefused(given("OWN"), &["not supported:", "s/OWN.cpy"]);\n'

    def found(self, source, path="apps/a/tests/a.rs", added=frozenset(range(1, 9))):
        return [n.split(": ")[0] for n in p.on_windows(path, source, added)]

    def test_a_path_in_a_message(self):
        self.assertEqual(self.found(self.path), ["apps/a/tests/a.rs:2"])
        self.assertEqual(self.found('assert!(messages.contains("d1/BOOK.cpy"));\n'), ["apps/a/tests/a.rs:1"])
        self.assertEqual(self.found(self.path, added={1}), [])
        self.assertEqual(self.found(self.path, "apps/a/src/a.rs"), [])
        self.assertEqual(self.found(self.path + "let m = m.replace('\\\\', \"/\");\n"), [])
        self.assertEqual(self.found('f.write("s/OWN.cpy", "x");\n'), [])

    def test_a_status_of_8_bits(self):
        self.assertEqual(self.found("assert_eq!(o.status.code(), Some(255));\n"), ["apps/a/tests/a.rs:1"])
        self.assertEqual(self.found("assert_eq!(o.status.code(), Some(38));\n"), [])
        cases = "apps/a/tests/call_cases.txt"
        self.assertEqual(self.found("--- status 255 dialect MF\n", cases), [cases + ":1"])
        self.assertEqual(self.found("--- status 255 windows -1 dialect MF\n", cases), [])


class Results(unittest.TestCase):
    def line(self, program, dialect="MF"):
        return f"changed\t{program}\t{dialect}\toutput\t0 aa - -\t0 bb - -\n"

    def test_a_changed_result_is_told_in_a_commit(self):
        lines = [self.line("crates/a/tests/a.rs::one#01"), self.line("crates/a/tests/a.rs::one#02"), self.line("crates/b/tests/b.rs::two#03", "GC"), "run results: 3 programs\n"]
        wrong, told = p.results(lines, "A change\n\nIt is one.\n")
        self.assertEqual(wrong[0], "crates/a/tests/a.rs::one#01 (MF) and 1 more of it: output changed: 0 aa - - -> 0 bb - -")
        self.assertEqual((len(wrong), told), (3, []))
        self.assertIn("for 3 programs", wrong[2])
        # By a dialect, a test, and a file without its folders.
        for names in ("MF, GC", "a.rs::one, crates/b/tests/b.rs::two", "a.rs,GC"):
            wrong, told = p.results(lines, f"A change\n\nChanged-results: {names}: docs/using/calls.md\n")
            self.assertEqual((wrong, len(told)), ([], 2), names)
        # Another dialect which nobody thought of.
        self.assertEqual(len(p.results(lines, "Changed-results: MF: why\n")[0]), 2)
        self.assertEqual(p.results([], "Changed-results: MF\n")[0], ["Changed-results: MF: the reason is missing"])
        self.assertEqual(p.results(lines[3:], "")[0], [])

    def test_what_a_program_does_depends_on_code(self):
        for path in ("crates/a/src/a.rs", "crates/a/kg/Cobol.kg", "crates/a/directives/MF.toml", "apps/a/build.rs", "Cargo.lock"):
            self.assertTrue(p.is_code(path), path)
        for path in ("crates/a/tests/a.rs", "docs/a.md", "design/a.md", "tools/dev/a.py", "crates/a/README.md"):
            self.assertFalse(p.is_code(path), path)


class Clippy(unittest.TestCase):
    source = ("fn f(o: &Operation) {\n    match o {\n        Operation::A | Operation::B | Operation::C => 1,\n"
              "        Operation::D => 2,\n        Operation::E => 3,\n        _ => 0,\n    }\n}\n")

    def message(self, instead, line=6, code=p.WILDCARD):
        span = {"is_primary": True, "file_name": "a.rs", "line_start": line, "line_end": line, "suggested_replacement": instead}
        return json.dumps({"reason": "compiler-message", "message": {
            "message": "wildcard", "code": {"code": code}, "spans": [span], "children": [{"spans": [span]}]}})

    def found(self, message, added, source=None):
        return p.clippy(["not json", message], {"a.rs": added}, lambda _: source or self.source)

    def test_wildcard_where_the_match_is_touched(self):
        gone = self.message("Operation::F { .. } | Operation::G(_) | Operation::H")
        self.assertEqual(self.found(gone, {4}), [f"a.rs:6: `_` in a match which names 5 variants of Operation hides: F, G, H ({p.WILDCARD})"])
        self.assertEqual(self.found(gone, {1, 8}), [])
        # Another enum, and a match which picks one variant out.
        self.assertEqual(self.found(self.message("Kind::F"), {4}), [])
        self.assertEqual(self.found(gone, {4}, self.source.replace("Operation::A | Operation::B |", "")), [])

    def test_other_lints_only_on_added_lines(self):
        other = self.message("", 3, "clippy::eq_op")
        self.assertEqual(len(self.found(other, {3})), 1)
        self.assertEqual(self.found(other, {4}), [])


if __name__ == "__main__":
    unittest.main()
