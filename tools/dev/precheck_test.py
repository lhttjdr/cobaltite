"""python3 tools/dev/precheck_test.py: the checks of precheck.py, each with what it finds and what it leaves alone."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
import precheck as p  # noqa: E402
import ways  # noqa: E402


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


class Uncommitted(unittest.TestCase):
    def test_changes_and_new_files_which_are_not_committed_are_checked(self):
        before = os.getcwd()
        with tempfile.TemporaryDirectory() as folder:
            os.chdir(folder)
            try:
                git = lambda *a: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], check=True, capture_output=True)
                git("init", "-q")
                git("config", "user.name", "t")
                git("config", "user.email", "t@t")
                with open("a.md", "w") as f:
                    f.write("one\n")
                git("add", "a.md")
                git("commit", "-qm", "a")
                self.assertEqual(p.with_uncommitted(), "HEAD")
                with open("a.md", "a") as f:
                    f.write("two\n")
                with open("new.md", "w") as f:
                    f.write("three\n")
                change = p.Change("HEAD", p.with_uncommitted())
                self.assertEqual(sorted(change.files), ["a.md", "new.md"])
                self.assertEqual(change.added["a.md"], {2})
                self.assertEqual(p.git("diff", "--cached", "--name-only"), "")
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

    def test_a_name_which_windows_does_not_take(self):
        wrong = ["design/con.cbl", "a/AUX/b.txt", "nul", "a/com1.tar.gz", "a/b?.txt", "a/b.", "a /b"]
        right = ["design/content.cbl", "a/console.cbl", "a/.gitignore", "com/a.java", "a/com10.txt", "auxiliary/x"]
        self.assertEqual([n.split(": ")[0] for n in p.names_for_windows(wrong + right + [""])], wrong)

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

    end = "run results: 3 programs, 3 of them in the list, 3 changed, 0 vary by the list, in 9 s\n"

    def judged(self, lines, *messages, of_base=None):
        """Each message is that of a commit of the branch, or (message,) of one before it; the newest first."""
        commits = [(f"{n}" * 40, m if isinstance(m, str) else m[0], isinstance(m, str)) for n, m in enumerate(messages, 1)]
        return p.results([*lines, self.end], commits, of_base=of_base)

    def test_a_changed_result_is_told_in_a_commit(self):
        lines = [self.line("crates/a/tests/a.rs::one#01"), self.line("crates/a/tests/a.rs::one#02"), self.line("crates/b/tests/b.rs::two#03", "GC")]
        wrong, told = self.judged(lines, "A change\n\nIt is one.\n")
        self.assertEqual(wrong[0], "crates/a/tests/a.rs::one#01 (MF) and 1 more of it: output changed: 0 aa - - -> 0 bb - -")
        self.assertEqual((len(wrong), told), (3, []))
        self.assertIn("for 3 programs", wrong[2])
        # By a dialect, a test, and a file without its folders.
        for names in ("MF, GC", "a.rs::one, crates/b/tests/b.rs::two", "a.rs,GC", "a.rs::one#01, a.rs::one#02, tests/b.rs"):
            self.assertEqual(self.judged(lines, f"A change\n\nChanged-results: {names}: docs/using/calls.md\n")[0], [], names)
        # Another dialect which nobody thought of.
        self.assertEqual(len(self.judged(lines, "Changed-results: MF: why\n")[0]), 2)
        self.assertEqual(self.judged([])[0], [])

    def test_a_name_is_whole(self):
        for name in ("a.rs::one", "crates/a/tests/a.rs", "tests/a.rs::one", "a.rs::one#01", "MF", "MF:VC-2.3"):
            self.assertTrue(p.is_named(name, "crates/a/tests/a.rs::one#01", "MF:VC-2.3"), name)
        for name in ("c", "crates", "crates/a", "a.rs::on", "s::one", "one", "ba.rs", "a.rs::one#0", "M", "MF:VC-2", "GC"):
            self.assertFalse(p.is_named(name, "crates/a/tests/a.rs::one#01", "MF:VC-2.3"), name)
        self.assertFalse(p.is_named("a.rs::one", "crates/a/tests/a.rs::one_more#01", "MF"))
        self.assertFalse(p.is_named("a.rs", "crates/a/tests/aa.rs::one#01", "MF"))

    def test_who_told_it(self):
        lines = [self.line("crates/a/tests/a.rs::one#01"), self.line("crates/a/tests/a.rs::one#02"), self.line("crates/b/tests/b.rs::two#03")]
        # A dialect names its commit and the programs, also one of the branch.
        self.assertEqual(self.judged(lines, "Changed-results: MF: why")[1], [
            "run gives another result, as told: 3 programs of MF (111111111)", "  crates/a/tests/a.rs::one (MF), 2 programs", "  crates/b/tests/b.rs::two (MF)"])
        self.assertEqual(self.judged(lines[2:], "Changed-results: b.rs::two: why")[1], ["run gives another result, as told: 1 programs of b.rs::two (111111111)"])
        # What an earlier commit told is not taken for that of the branch.
        known = self.judged(lines, "Changed-results: b.rs: why", ("Changed-results: MF: why",), of_base=lines)[1]
        self.assertEqual(known[0], "run gives another result, as told: 2 programs of MF (222222222, before this branch)")
        self.assertEqual(known[1:], ["  crates/a/tests/a.rs::one (MF), 2 programs", "run gives another result, as told: 1 programs of b.rs (111111111)"])

    def test_a_reason_is_asked_of_the_branch_only(self):
        lines = [self.line("crates/a/tests/a.rs::one#01")]
        wrong = self.judged(lines, "Changed-results: MF\n")[0]
        self.assertEqual(wrong, ["Changed-results: MF: the reason is missing (111111111)"])
        self.assertEqual(self.judged(lines, "Changed-results: MF:\n")[0], wrong)
        # A merged commit cannot be corrected any more.
        self.assertEqual(self.judged(lines, ("Changed-results: a.rs\n",))[0], [])

    def test_a_dialect_of_an_earlier_commit_covers_no_change_of_the_branch(self):
        # T1282, T1328: the base told `MF` once, and every later change of a program of Micro Focus passed.
        lines, earlier = [self.line("crates/a/tests/a.rs::one#01"), self.line("crates/b/tests/b.rs::two#03")], ("Changed-results: MF: why",)
        wrong, told = self.judged(lines, "A change", earlier)
        self.assertEqual((wrong[0], len(wrong), told), ("crates/a/tests/a.rs::one#01 (MF): output changed: 0 aa - - -> 0 bb - -", 4, []))
        self.assertIn("2 of them are told by an earlier commit for their whole dialect only, and the results of the base are not known", wrong[2])
        # The base had one of them, the other it had with another result, or not at all.
        for of_base in ([lines[0]], [lines[0], lines[1].replace("bb", "cc")]):
            wrong, told = self.judged(lines, "A change", earlier, of_base=of_base)
            self.assertEqual((wrong[0].split(" (")[0], len(wrong)), ("crates/b/tests/b.rs::two#03", 2))
            self.assertEqual(told[0], "run gives another result, as told: 1 programs of MF (222222222, before this branch)")
        # A commit of the branch tells it, or an earlier one by its file.
        self.assertEqual(self.judged(lines, "Changed-results: b.rs::two: why", earlier, of_base=[lines[0]])[0], [])
        self.assertEqual(self.judged(lines, "Changed-results: MF: why", earlier)[0], [])
        self.assertEqual(self.judged(lines, "A change", earlier, ("Changed-results: a.rs, b.rs: why",))[0], [])
        # A version has a point in its name, and is no file.
        line = [self.line("a.rs::one#01", "MF:VC-2.3")]
        self.assertEqual(len(self.judged(line, "A change", ("Changed-results: MF:VC-2.3: why",))[0]), 3)

    def test_a_program_which_does_not_run_any_more_is_told(self):
        gone = ["changed\ta.rs::one#01\tGC\twhether it runs\t0 aa - -\tleft out: its rules do not load\n"]
        self.assertIn("a.rs::one#01 (GC): whether it runs changed: 0 aa - - -> left out: its rules do not load", self.judged(gone)[0])
        self.assertEqual(self.judged(gone, "Changed-results: GC: why")[0], [])

    def test_nothing_compared_is_not_nothing_changed(self):
        self.assertIn("did not come to its end", p.results([], [])[0][0])
        self.assertIn("only a part", p.results([self.end.replace("9 s", "9 s, not a whole run")], [])[0][0])

    def test_old_branches_are_forgiven_untold_changes_only(self):
        lines, commits = [self.line("crates/a/tests/a.rs::one#01")], [("1" * 40, "x", True)]
        wrong, known = p.results([*lines, self.end], commits, True)
        self.assertEqual(wrong, [])
        self.assertEqual(known[0], "crates/a/tests/a.rs::one#01 (MF): output changed: 0 aa - - -> 0 bb - -")
        self.assertIn("did not come to its end", p.results(lines, commits, True)[0][0])
        self.assertIn("only a part", p.results([self.end.replace("9 s", "9 s, not a whole run")], commits, True)[0][0])
        self.assertIn("the reason is missing", p.results([self.end], [("1" * 40, "Changed-results: MF", True)], True)[0][0])

    def in_a_repository(self, test):
        """`test` gets commit(message, text, path), which gives the hash; the list has two programs in `main`."""
        with tempfile.TemporaryDirectory() as folder:
            before = os.getcwd()
            os.chdir(folder)
            try:
                def commit(message, text=None, path=p.RESULTS):
                    if text is not None:
                        os.makedirs(os.path.dirname(path), exist_ok=True)
                        with open(path, "w", encoding="utf-8") as f:
                            f.write(text)
                        p.git("add", "-A")
                    p.git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "--allow-empty", "-qm", message)
                    return p.git("rev-parse", "HEAD").strip()

                p.git("init", "-q", "-b", "main")
                test(commit)
            finally:
                os.chdir(before)

    LIST = "# a comment\n01\t0 aa - -\n02\t0 aa - -\n"
    BY_HAND = "# a comment\n01\tvaries - - - a pipe\n02\t0 aa - -\n"
    ANEW = "# a comment\n01\t0 cc - -\n"

    def test_the_commits_since_the_list(self):
        def test(commit):
            commit("before the list")
            p.git("checkout", "-qb", "old")
            commit("an old branch", "x", "crates/a/src/a.rs")
            p.git("checkout", "-q", "main")
            made = commit("the first list", self.LIST)
            on_main = commit("on main")
            # A branch from before the list counts after its merge.
            p.git("-c", "user.name=t", "-c", "user.email=t@t", "merge", "-q", "--no-ff", "-m", "merged", "old")
            self.assertEqual(p.list_commit("HEAD", on_main), made)
            since = [(m.split("\n")[0], own) for _, m, own in p.commits_since(made, "HEAD", on_main)]
            self.assertEqual(sorted(since), [("an old branch", True), ("merged", True), ("on main", False)])
        self.in_a_repository(test)

    def test_a_line_by_hand_is_told_and_shown(self):
        def test(commit):
            made = commit("the first list", self.LIST)
            # Neither the subject, nor another key, nor a line without a reason tells it.
            commit("01 varies\n\nChanged-results: 02: a pipe\nChanged-results: 01:", self.BY_HAND)
            self.assertEqual(p.list_commit("HEAD", made), made)
            wrong, known = p.list_checks(p.Change(made))
            self.assertEqual((len(wrong), known), (1, []))
            self.assertIn("01 is not compared any more, as a line by hand says that it varies: a pipe. Tell it", wrong[0])
            sha = commit("told\n\nChanged-results: 01: a pipe")
            wrong, known = p.list_checks(p.Change(made))
            self.assertEqual(wrong, [])
            self.assertEqual(len(known), 1)
            self.assertIn(f"varies: a pipe (told by {sha[:9]})", known[0])
            # One of the base is no concern of the branch, nor does the base tell a line of the branch.
            self.assertEqual(p.list_checks(p.Change(sha)), ([], []))
            commit("another", self.BY_HAND.replace("02\t0 aa - -", "02\tvaries - - - a clock"))
            self.assertEqual(len(p.list_checks(p.Change(sha))[0]), 1)
        self.in_a_repository(test)

    def test_only_a_batch_makes_the_list(self):
        for text in ("01\tvaries - - -\n02\t0 bb - -\n", "02\t0 bb - -\n"):
            self.assertTrue(p.replaces_list("01\t0 aa - -\n02\t0 bb - -\n", text), text)

        def test(commit):
            base = commit("the first list", self.LIST)

            def judged(message, *more):
                p.git("checkout", "-q", "--detach", base)
                sha = commit(message, self.ANEW)
                for text in more:
                    commit("more", text)
                return sha, p.list_checks(p.Change(base)), p.list_checks(p.Change(base), True)

            sha, alone, batch = judged("x\n\nResults-of-batch: 7")
            self.assertEqual((len(alone[0]), alone[1], batch[0]), (1, [], []))
            self.assertIn(sha[:9], alone[0][0])
            self.assertIn(f"{sha[:9]} makes this list anew, as that of a batch: x", batch[1][0])
            # Also with a line by hand after it, which is judged by itself.
            self.assertEqual(len(judged("x", self.ANEW + "03\tvaries - - - a pipe\n")[2][0]), 2)
            for message in ("x", "x\n\nno Results-of-batch: here", "x\n\nResults-of-batch:"):
                self.assertEqual(len(judged(message)[2][0]), 1, message)
            # A commit which changes more than the list is none of a batch.
            p.git("checkout", "-q", "--detach", base)
            os.makedirs("crates/a/src")
            with open("crates/a/src/a.rs", "w", encoding="utf-8") as f:
                f.write("x")
            commit("x\n\nResults-of-batch: 7", self.ANEW)
            self.assertEqual(len(p.list_checks(p.Change(base), True)[0]), 1)
        self.in_a_repository(test)

    def test_a_list_taken_back_hides_nothing(self):
        def test(commit):
            base = commit("the first list", self.LIST)
            commit("a change\n\nChanged-results: a.rs::one: why")
            commit("a list of its own", self.ANEW)
            self.assertEqual(len(p.list_checks(p.Change(base))[0]), 1)
            p.git("checkout", base, "--", p.RESULTS)
            commit("taken back")
            self.assertEqual(p.list_checks(p.Change(base)), ([], []))
            for more in (None, self.BY_HAND):
                commit("Changed-results: 01: a pipe", more)
                since = p.commits_since(p.list_commit("HEAD", base), "HEAD", base)
                self.assertEqual(p.results([self.line("crates/a/tests/a.rs::one#01"), self.end], since)[0], [])
        self.in_a_repository(test)

    def test_what_a_program_does_depends_on_code(self):
        for path in ("crates/a/src/a.rs", "crates/a/kg/Cobol.kg", "crates/a/directives/MF.toml", "apps/a/build.rs", "Cargo.lock"):
            self.assertTrue(p.is_code(path), path)
        for path in ("crates/cobaltite-java/src/a.rs", "crates/cobaltite-llvm/src/a.rs", "crates/cobaltite-native/build.rs", "crates/cobaltite-lint/src/a.rs",
                     "crates/cobaltite-graph/src/a.rs", "apps/cobaltite-gui/src/a.ts", "apps/cobaltite-lsp/src/a.rs", "apps/cobaltite-vscode/a.json"):
            self.assertFalse(p.is_code(path), path)
        for path in ("crates/a/tests/a.rs", "docs/a.md", "design/a.md", "tools/dev/a.py", "crates/a/README.md"):
            self.assertFalse(p.is_code(path), path)


class Selected(unittest.TestCase):
    """What the tables say of the ids which they were given."""
    GIVEN = "given calls-001,adr-001 call_cases::"

    def test_each_table_has_some(self):
        lines = [self.GIVEN + "call_cases", "1 of 90 cases (COBALTITE_CASES), not in this table: adr-001\n",
                 self.GIVEN + "address_cases", "test x ... 1 of 60 cases (COBALTITE_CASES), not in this table: calls-001\n"]
        self.assertEqual(p.not_run(lines), ([], []))
        # Two tables in one run, as the name of a test is the end of another's.
        self.assertEqual(p.not_run([lines[0], lines[1], lines[3]]), ([], []))

    def test_a_table_without_any_is_no_failure(self):
        lines = [self.GIVEN + "call_cases", "2 of 90 cases (COBALTITE_CASES)\n",
                 self.GIVEN + "address_cases", "0 of 60 cases (COBALTITE_CASES), this table has none of: calls-001, adr-001\n"]
        self.assertEqual(p.not_run(lines), ([], []))

    def test_a_case_which_no_table_ran(self):
        lines = [self.GIVEN + "call_cases", "1 of 90 cases (COBALTITE_CASES), not in this table: adr-001\n",
                 self.GIVEN + "own_part_cases", "0 of 60 cases (COBALTITE_CASES), this table has none of: calls-001, adr-001\n"]
        self.assertEqual(p.not_run(lines), (["adr-001: no table which was asked has this case: call_cases::call_cases, call_cases::own_part_cases"], []))

    def test_an_id_of_which_no_test_says_anything(self):
        # compile.rs without clang is skipped before its selection, and green.
        silent = "compile::x: said no number of cases, so it ran whole or was skipped, for the changed ids: a-1"
        self.assertEqual(p.not_run(["given a-1 compile::x"]), ([], [silent]))
        # Another table ran it.
        self.assertEqual(p.not_run(["given a-1 compile::x", "given a-1 a_cases::a", "1 of 9 cases (COBALTITE_CASES)\n"]), ([], []))
        # That of another run does not count for it.
        self.assertEqual(p.not_run(["given b-1 a_cases::a", "1 of 9 cases (COBALTITE_CASES)\n", "given a-1 compile::x"]), ([], [silent]))

    def test_the_parts_of_a_row_are_its_programs(self):
        asked = {"a": ["CHK-046", "hit003", "CALLS-1160", "num-024", "sort"], "b": ["CHK-046"], "c": ["x-1"]}
        programs = {"a": {"CHK-046a", "HIT-003c", "calls-1160-as-1122", "NUM-0241", "NUM-024B", "sorts"}, "b": {"CHK-047a"}, "c": None}
        out, left = p.asked_of(asked, programs)
        self.assertEqual(out, {"a": ["CHK-046", "hit003", "CALLS-1160"], "b": [], "c": ["x-1"]})
        # What is run nowhere is told: a longer number, a capital behind it and another name are no parts.
        self.assertEqual(left, {"num-024": ["a"], "sort": ["a"]})

    def test_a_row_without_a_program_of_its_id_is_told(self):
        self.assertEqual(p.without_program({"SHS-146": ["call_cases::s"], "SHS-147": ["call_cases::s"], "MFL-1": ["x::y"]}),
                         ["call_cases::s: not run there, as its files have no program of these changed ids: SHS-146, SHS-147",
                          "x::y: not run there, as its files have no program of these changed ids: MFL-1"])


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


class TableTree:
    def __init__(self, files):
        self.files, self.known = dict(files), dict(files)

    def read(self, path):
        return self.known.get(path, "")

    def rust_of(self, path):
        return ways.tests_for.Rust(path, self.read(path))


TABLE_FILES = {
    p.NOT_YET: "",
    p.MESSAGES: "",
    p.DIFFERENCES: "",
    p.NOT_LOWERED: "",
    "crates/cobaltite-x/tests/t.rs": "#[test]\nfn t() {}\n#[test]\nfn t_two() {}\n",
    "crates/cobaltite-x/tests/a_cases.txt": "=== x-001 one\nX\n",
    "crates/cobaltite-x/tests/p.cbl": "x\n",
    "apps/cobaltite-cli/tests/compile/p.cbl": "x\n",
    "apps/cobaltite-cli/tests/flow/programs/q.cbl": "x\n",
    "apps/cobaltite-cli/tests/graph/cases/gc/src/g.cbl": "x\n",
}


def table_faults(name, text):
    texts = {**TABLE_FILES, name: text}
    return p.table_checks(TableTree(texts), read=lambda path: texts.get(path, ""))


class Tables(unittest.TestCase):
    def test_the_four_committed_tables(self):
        root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(p.__file__))))
        before = os.getcwd()
        os.chdir(root)
        try:
            self.assertEqual(p.table_checks(ways.tests_for.Tree()), [])
            done = subprocess.run([sys.executable, os.path.join(root, "tools/dev/precheck.py"), "tables"],
                                  cwd=root, capture_output=True, text=True)
            self.assertEqual((done.returncode, done.stdout.strip()), (0, "the three-way and reads tables are consistent"))
        finally:
            os.chdir(before)

    def test_a_missing_table_is_a_fault_and_an_empty_one_passes(self):
        for path in (p.NOT_YET, p.MESSAGES, p.DIFFERENCES, p.NOT_LOWERED):
            files = {k: v for k, v in {**TABLE_FILES, path: ""}.items() if k != path}
            self.assertEqual(p.table_checks(TableTree({**TABLE_FILES, path: ""})), [], path)
            self.assertEqual(p.table_checks(TableTree(files)), [f"{path}: the table file is missing"], path)

    def test_not_yet_rows(self):
        self.assertEqual(table_faults(p.NOT_YET, "compiled\tpart\twhy\n"), [])
        self.assertEqual(table_faults(p.NOT_YET, "compiled\tpart\twhy\t3\n"), [])
        self.assertEqual(table_faults(p.NOT_YET, "compiled\tpart\n"), [f"{p.NOT_YET}:1: 2 columns, not 3 or 4"])
        self.assertEqual(table_faults(p.NOT_YET, "compiled\t\twhy\n"), [f"{p.NOT_YET}:1: a cell is empty"])
        self.assertEqual(table_faults(p.NOT_YET, "run\tpart\twhy\n"), [f"{p.NOT_YET}:1: way 'run' is not compiled or java"])
        self.assertEqual(table_faults(p.NOT_YET, "compiled\tpart\twhy\t0\n"),
                         [f"{p.NOT_YET}:1: the count '0' is not a positive whole number"])
        self.assertEqual(table_faults(p.NOT_YET, "compiled\tpart\twhy\tx\n"),
                         [f"{p.NOT_YET}:1: the count 'x' is not a positive whole number"])
        self.assertEqual(table_faults(p.NOT_YET, "compiled\tpart\twhy\ncompiled\tpart\twhy\n"),
                         [f"{p.NOT_YET}:2: the row is there twice (at 1)"])

    def test_messages_rows(self):
        self.assertEqual(table_faults(p.MESSAGES, "java\ta\tb\twhy\njava (not MF)\ta\tb\tc\n"), [])
        self.assertEqual(table_faults(p.MESSAGES, "java\ta\tb\n"), [f"{p.MESSAGES}:1: 3 columns, not 4"])
        self.assertEqual(table_faults(p.MESSAGES, "java\t\ta\tb\n"), [f"{p.MESSAGES}:1: a cell is empty"])
        self.assertEqual(table_faults(p.MESSAGES, "run\ta\tb\twhy\n"),
                         [f"{p.MESSAGES}:1: way 'run' is not compiled or java (with (not MF))"])
        self.assertEqual(table_faults(p.MESSAGES, "java (other)\ta\tb\twhy\n"),
                         [f"{p.MESSAGES}:1: way 'java (other)' is not compiled or java (with (not MF))"])
        self.assertEqual(table_faults(p.MESSAGES, "java\ta\tb\twhy\njava\ta\tb\twhy\n"),
                         [f"{p.MESSAGES}:2: the row is there twice (at 1)"])

    def test_differences_rows(self):
        good = ["generated::MF accept*", "crates/cobaltite-x/tests/t.rs::t#deadbeef",
                "crates/cobaltite-x/tests/t.rs::t_*", "crates/cobaltite-x/tests/t.rs::*",
                "apps/cobaltite-cli/tests/compile/p.cbl#deadbeef",
                "crates/cobaltite-x/tests/a_cases.txt::x-001#deadbeef"]
        self.assertEqual(table_faults(p.DIFFERENCES, "".join(f"java out\t{g}\twhy\n" for g in good)), [])
        for prog, why in (
                ("crates/cobaltite-x/tests/gone.rs::t#deadbeef", "is in no test: crates/cobaltite-x/tests/gone.rs does not exist"),
                ("crates/cobaltite-x/tests/gone.rs::*", "is in no test: crates/cobaltite-x/tests/gone.rs does not exist"),
                ("crates/cobaltite-x/tests/t.rs::nope#deadbeef", "is in no test: crates/cobaltite-x/tests/t.rs has no test nope"),
                ("crates/cobaltite-x/tests/t.rs::zzz*", "is in no test: crates/cobaltite-x/tests/t.rs has no test beginning zzz"),
                ("crates/cobaltite-x/tests/a_cases.txt::nope#deadbeef", "is in no test: crates/cobaltite-x/tests/a_cases.txt is no cases table"),
                ("crates/cobaltite-x/tests/a_cases.txt::#deadbeef", "is in no test: crates/cobaltite-x/tests/a_cases.txt is no cases table"),
                ("crates/cobaltite-x/tests/a_cases.txt::X-001#deadbeef", "is in no test: crates/cobaltite-x/tests/a_cases.txt is no cases table"),
                ("crates/cobaltite-x/tests/gone.txt::x-001#deadbeef", "is in no test: crates/cobaltite-x/tests/gone.txt does not exist"),
                ("compile/does-not-exist.cbl#deadbeef", "is in no test: compile/does-not-exist.cbl does not exist"),
                ("deadbeef", "is not generated::…, path::test#hash, path::test* or path.cbl#hash"),
                ("crates/cobaltite-x/tests/t.rs::t#xyz", "is not generated::…, path::test#hash, path::test* or path.cbl#hash"),
                ("foo*", "is not generated::…, path::test#hash, path::test* or path.cbl#hash")):
            self.assertEqual(table_faults(p.DIFFERENCES, f"java out\t{prog}\twhy\n"),
                             [f"{p.DIFFERENCES}:1: the program {prog} {why}"], prog)
        self.assertEqual(table_faults(p.DIFFERENCES, "java out\tprog\n"), [f"{p.DIFFERENCES}:1: 2 columns, not 3"])
        self.assertEqual(table_faults(p.DIFFERENCES, "java\t\twhy\n"), [f"{p.DIFFERENCES}:1: a cell is empty"])
        self.assertEqual(table_faults(p.DIFFERENCES, "java out\tgenerated::a\twhy\njava out\tgenerated::a\twhy\n"),
                         [f"{p.DIFFERENCES}:2: the row is there twice (at 1)"])

    def test_not_lowered_rows(self):
        good = "program\tmessage\ngc/g\tnot supported: X\np\tnot supported: Y\nq\tnot supported: Z\n"
        self.assertEqual(table_faults(p.NOT_LOWERED, good), [])
        for prog in ("gc/nope", "other/g", "nope"):
            self.assertEqual(table_faults(p.NOT_LOWERED, f"{prog}\tmsg\n"),
                             [f"{p.NOT_LOWERED}:1: the program {prog} is in no tests/compile, tests/flow/programs or tests/graph/cases folder"], prog)
        self.assertEqual(table_faults(p.NOT_LOWERED, "p\n"), [f"{p.NOT_LOWERED}:1: 1 columns, not 2"])
        self.assertEqual(table_faults(p.NOT_LOWERED, "p\t\n"), [f"{p.NOT_LOWERED}:1: a cell is empty"])


if __name__ == "__main__":
    unittest.main()
