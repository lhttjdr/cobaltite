#!/usr/bin/env python3
"""python3 -B dev/files_test.py: what a word of a text leads to, and what is never shown, on a small repository with worktrees."""
import os, subprocess, sys, tempfile, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import files
from files import Files, Tree
from knowledge import HIDDEN, Knowledge

KEY = "AKIA" + "ABCDEFGHIJKLMNOP"


def issue(title, brief="", tasks=()):
    return dict(title=title, state="doing", category="doing", tasks=[dict(id=i, kind=dict(id="code", label="实装"), state="review") for i in tasks], extra=dict(title_en="", sections=[dict(name="Brief", text=brief)], T={}))


ISSUES = {"T0001": issue("锁", "see b1-full.log and pm-1/m4/raw/a.log", ["T0001-1", "T0001-2"]), "T0002": issue("Other"), "B308": issue("交付 308")}


class Links(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(); self.addCleanup(tmp.cleanup)
        self.root = os.path.realpath(tmp.name); self.repo = self.root + "/koopa-rs"; os.mkdir(self.repo); self.git("init", "-q", "-b", "main")
        w = self.write
        w("crates/cobaltite-ir/src/lib.rs", "one\ntwo\n"); w("crates/cobaltite-llvm/src/lib.rs", "x\n"); w("crates/cobaltite-llvm/src/emit.rs", "\n".join(f"line {n}" for n in range(1, 5001)))
        w("docs/a.md", "# A\n\n## The `lock` rule\ntext\n```\n## no\n```\n## The lock rule\nmore\n"); w("design/cases/f.tsv", "id\tx\nCHK-143\ta\nCHK-143a\tb\n")
        w("tools/pm/private-words.txt", "bunny hill\n"); w("tools/secret.txt", f"the Bunny Hill\n{KEY}\n"); w(".env", "A=1\n"); w("certs/a.pem", "x"); w("a.bin", "a\0b"); w(".gitignore", "reference/*\n!reference/README.md\n*.hid\n")
        w("reference/README.md", "# ours\n"); w("sjis.cbl", b"\x93\xfa\x96\x7b\n"); os.symlink("tools/secret.txt", self.repo + "/link.txt")
        w(".claude/ledger/tasks/T0001-locks-of-files.md", "---\nid: T0001\nbranch: t0001\nworktree: ../koopa-rs-t0001\n---\n"); w(".claude/ledger/studies/T0001.md", "# S\n"); w(".claude/ledger/gone.md", "old\n")
        self.git("add", "-A", "-f"); self.git("rm", "-q", "--cached", "reference/README.md"); self.git("add", "-f", "reference/README.md"); self.git("commit", "-qm", "words of the Bunny Hill")
        w("reference/mf/manual.pdf", "the text of a vendor")
        w(".claude/ledger/selfcheck/T0001-logs/tests.log", "41 passed\n"); w(".claude/ledger/x.hid", "no")
        os.remove(self.repo + "/.claude/ledger/gone.md"); os.symlink("/etc/passwd", self.repo + "/.claude/ledger/studies/T0009.md")
        self.other = self.root + "/koopa-rs-t0001"; self.git("worktree", "add", "-q", "-b", "t0001", self.other)
        w("crates/new/src/fresh.rs", "in the branch\n", self.other); w("design/cases/g.tsv", "id\tx\nNEW-001\ta\n", self.other); self.git("add", "-A", at=self.other); self.git("commit", "-qm", "b", at=self.other)
        w("crates/new/src/later.rs", "not committed\n", self.other); w("a.hid", "no", self.other)
        self.logs = self.root + "/logs"
        for name in ("b1-full.log", "other.log", "pm-1/m4/raw/a.log"): w(name, f"log {KEY}\n", self.logs)
        w("secret.log", "x", self.root); os.symlink("../secret.log", self.logs + "/b2-link.log")
        pm = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        self.f = Files(Knowledge(self.repo + "/.claude/ledger", pm, lambda: ISSUES, lambda i: None), self.logs)
        home = files.MAIN, files.OTHER; self.addCleanup(lambda: (setattr(files, "MAIN", home[0]), setattr(files, "OTHER", home[1])))
        import re; files.MAIN = re.compile(re.escape(self.root) + r"/koopa-rs/"); files.OTHER = re.compile(rf"^(?:{re.escape(self.root)}/|(?:\.\./)+)(koopa-rs-[\w.-]+)/")

    def git(self, *w, at=None): return subprocess.run(["git", "-C", at or self.repo, "-c", "user.name=t", "-c", "user.email=t@example.com", *w], check=True, capture_output=True, text=True).stdout.strip()

    def write(self, path, text, at=None):
        path = f"{at or self.repo}/{path}"; os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f: f.write(text if isinstance(text, bytes) else text.encode())

    def to(self, word, of=None): return [t["to"] for t in self.f.resolve([word], of)["words"][word]]
    def get(self, **q): return self.f.answer("/api/file", {k: [str(v)] for k, v in q.items()})

    def test_words(self):
        head, tip = self.git("rev-parse", "HEAD"), self.git("rev-parse", "t0001")
        for word, to in [
            ("emit.rs:120", ["/file?path=crates/cobaltite-llvm/src/emit.rs&line=120"]), ("emit.rs:120-135", ["/file?path=crates/cobaltite-llvm/src/emit.rs&line=120"]), ("emit.rs:24,25", ["/file?path=crates/cobaltite-llvm/src/emit.rs&line=24"]),
            ("lib.rs", ["/file?path=crates/cobaltite-ir/src/lib.rs", "/file?path=crates/cobaltite-llvm/src/lib.rs"]), ("crates/…/lib.rs:2", ["/file?path=crates/cobaltite-ir/src/lib.rs&line=2", "/file?path=crates/cobaltite-llvm/src/lib.rs&line=2"]),
            ("ir/lib.rs", ["/file?path=crates/cobaltite-ir/src/lib.rs"]), ("cobaltite-ir/src/lib.rs", ["/file?path=crates/cobaltite-ir/src/lib.rs"]), ("java/lib.rs", []), (f"{self.repo}/crates/cobaltite-ir/src/lib.rs", ["/file?path=crates/cobaltite-ir/src/lib.rs"]),
            ("docs/a.md", ["/pages/docs/a.md"]), ("docs/a.md:4", ["/pages/docs/a.md#the-lock-rule"]), ("docs/a.md:9", ["/pages/docs/a.md#the-lock-rule-1"]), ("(`docs/a.md`),", ["/pages/docs/a.md"]), ("design/cases/f.tsv:3", ["/pages/design/cases/f.tsv#CHK-143a"]),
            ("CHK-143", ["/pages/design/cases/f.tsv#CHK-143"]), ("CHK-143a", ["/pages/design/cases/f.tsv#CHK-143a"]), ("CHK-999", []), ("NEW-001", []),
            ("studies/T0001.md", ["/pages/.claude/ledger/studies/T0001.md"]), ("tasks/T0001-…md", ["/issue/T0001"]), ("tasks/T0001-locks-of-files.md", ["/issue/T0001"]), ("selfcheck/T0001-logs/tests.log", ["/file?path=.claude/ledger/selfcheck/T0001-logs/tests.log"]), ("gone.md", ["/file?path=.claude/ledger/gone.md"]),
            ("T0001", ["/issue/T0001"]), ("T0001-2", ["/task/T0001-2"]), ("T0001.2", ["/task/T0001-2"]), ("T0001-9", []), ("T9999", []), ("B308", ["/issue/B308"]), ("B999", []),
            (head, [f"/commit/{head}"]), (head[:9], [f"/commit/{head}"]), (tip[:10], [f"/commit/{tip}"]), ("0000000", []), (self.git("rev-parse", "HEAD:docs/a.md"), []),
            ("fresh.rs", []), ("reference/mf/manual.pdf", ["/file?path=reference/mf/manual.pdf"]), ("reference/none.pdf", []), ("b1-full.log", ["/file?path=logs/b1-full.log"]), ("~/.cobaltite/logs/pm-1/m4/raw/a.log:5", ["/file?path=logs/pm-1/m4/raw/a.log&line=5"]), ("other.log", []), ("b2-link.log", []),
            (".env", []), ("certs/a.pem", []), ("link.txt", []), ("x.hid", []), ("T0009.md", []), ("/etc/passwd", []), ("../../etc/passwd", []), ("~/.ssh/id_rsa", []), ("https://a.b/docs/a.md", []), ("private-words.txt", []), ("", []), ("a b", []), ("…md", []), ("e.g.", []),
        ]: self.assertEqual(self.to(word), to, word)
        self.assertEqual(self.f.answer("/api/resolve", dict(w=["T0001"] * 201))[0], 400)
        [t] = self.f.resolve(["emit.rs:120-135"], None)["words"]["emit.rs:120-135"]
        self.assertEqual(t, dict(kind="file", to=t["to"], label="crates/cobaltite-llvm/src/emit.rs:120", path="crates/cobaltite-llvm/src/emit.rs", line=120, last_line=135, rev=None, where="main"))
        [c] = self.f.resolve([head[:9]], None)["words"][head[:9]]; self.assertEqual((c["kind"], c["id"], c["subject"]), ("commit", head, f"words of the {HIDDEN}"))

    def test_file_place(self):
        # tree= serves the disk content of every file of the place, not only uncommitted ones (DESIGN.md 7.8, C13-C21).
        s, f = self.get(path="docs/a.md", tree="main")
        self.assertEqual((s, f["where"], f["masked"], f["page"]), (200, "working", False, "/pages/docs/a.md"))
        self.assertTrue(f["text"].startswith("# A"))
        # A knowledge page in a worktree is not a page place: main/disk/working only (show.rs:107).
        s, f = self.get(path="docs/a.md", tree="koopa-rs-t0001")
        self.assertEqual((s, f["where"], f["page"]), (200, "worktree", None))
        s, f = self.get(path="crates/cobaltite-ir/src/lib.rs", tree="koopa-rs")
        self.assertEqual((s, f["where"], f["text"]), (200, "working", "one\ntwo"))
        s, f = self.get(path="crates/cobaltite-ir/src/lib.rs", tree="koopa-rs-t0001")
        self.assertEqual((s, f["where"], f["text"]), (200, "worktree", "one\ntwo"))
        s, f = self.get(path="crates/new/src/later.rs", tree="koopa-rs-t0001")
        self.assertEqual((s, f["where"], f["text"]), (200, "worktree", "not committed"))
        s, f = self.get(path="docs/a.md", tree="nope")
        self.assertEqual((s, f["message"]), (404, "没有这个位置：nope。"))
        s, f = self.get(path="crates/new/src/later.rs", tree="main")
        self.assertEqual((s, f["message"]), (404, "没有这个文件。"))
        s, f = self.get(path="tools/secret.txt", tree="main")
        self.assertEqual((s, f["masked"]), (200, True))
        self.assertNotIn("Bunny", f["text"])
        self.assertEqual(self.get(path="a.bin", tree="main")[1]["masked"], False)
        s, f = self.get(path="reference/README.md", tree="main")
        self.assertEqual((s, f["masked"]), (200, False))
        self.assertEqual(self.get(path="reference/mf/manual.pdf", tree="main")[0], 404)
        self.assertEqual(self.get(path=".env", tree="koopa-rs-t0001")[0], 404)
        # The old worktree-only rule and its words are gone.
        self.assertNotIn("工作树里没有这个文件", str(self.get(path="gone.rs", tree="nope")))

    def test_what_only_the_branch_of_the_issue_has(self):
        tip = self.git("rev-parse", "t0001")[:10]
        for of in ("T0001", "T0001-2"):
            self.assertEqual(self.to("fresh.rs:1", of), [f"/file?path=crates/new/src/fresh.rs&rev={tip}&of={of}&line=1"])
            self.assertEqual(self.to("new/later.rs", of), [f"/file?path=crates/new/src/later.rs&tree=koopa-rs-t0001&of={of}"])
        self.assertEqual(self.to("NEW-001", "T0001"), [f"/file?path=design/cases/g.tsv&rev={tip}&line=2"])
        self.assertEqual(self.to("fresh.rs", "T0002"), []); self.assertEqual(self.to("a.hid", "T0001"), [])
        self.assertEqual(self.to(f"{self.other}/crates/new/src/fresh.rs"), [f"/file?path=crates/new/src/fresh.rs&rev={tip}"]); self.assertEqual(self.to("../koopa-rs-t0001/crates/new/src/fresh.rs"), [f"/file?path=crates/new/src/fresh.rs&rev={tip}"])
        # A worktree which is gone: what main has.
        self.assertEqual(self.to(f"{self.root}/koopa-rs-gone/docs/a.md"), ["/pages/docs/a.md"])
        self.assertEqual((self.get(path="crates/new/src/fresh.rs", of="T0001")[1]["where"], self.get(path="crates/new/src/fresh.rs", rev=tip)[1]["text"]), ("branch", "in the branch"))
        self.assertEqual(self.get(path="crates/new/src/later.rs", tree="koopa-rs-t0001")[1]["text"], "not committed"); self.assertEqual(self.get(path="crates/new/src/later.rs", of="T0001")[1]["where"], "worktree")

    def test_files(self):
        s, f = self.get(path="crates/cobaltite-llvm/src/emit.rs"); self.assertEqual((s, f["lines"], f["from"], f["to"], f["more"], f["where"], f["rev"], f["page"], f["change"]["subject"]), (200, 5000, 1, 2000, True, "main", None, None, f"words of the {HIDDEN}"))
        f = self.get(path="crates/cobaltite-llvm/src/emit.rs", **{"from": 4001})[1]; self.assertEqual((f["from"], f["to"], f["more"], f["text"].split("\n")[0]), (4001, 5000, False, "line 4001"))
        self.write(".claude/ledger/big.txt", "a" * 300_000 + "\n" + "b" * 300_000 + "\n"); self.f.looked.clear()
        f = self.get(path=".claude/ledger/big.txt")[1]; self.assertEqual((f["to"], f["more"], f["where"], f["change"]), (1, True, "disk", None))
        self.assertEqual(self.get(path="docs/a.md")[1]["page"], "/pages/docs/a.md")
        f = self.get(path="tools/secret.txt")[1]; self.assertEqual(f["text"], f"the {HIDDEN}\n{HIDDEN}"); self.assertEqual(self.get(path="logs/b1-full.log")[1]["text"], f"log {HIDDEN}")
        f = self.get(path="a.bin")[1]; self.assertEqual((f["text"], f["binary"]), (None, True)); f = self.get(path="sjis.cbl")[1]; self.assertEqual(f["text"], "日本"); self.assertIn("Shift_JIS", f["note"])
        f = self.get(path="reference/mf/manual.pdf")[1]; self.assertEqual((f["text"], f["where"]), (None, "reference")); self.assertNotIn("vendor", str(f)); self.assertEqual(self.get(path="reference/README.md")[1]["text"], "# ours")
        for path in [".env", "certs/a.pem", "tools/pm/private-words.txt", "link.txt", "../secret.log", "docs/../.env", "./.env", "/etc/passwd", "docs", "docs/", "", "none.rs", "logs/other.log", "logs/b2-link.log", "logs/../secret.log", ".claude/ledger/x.hid", ".claude/ledger/studies/T0009.md", "reference/../.env", ".git/config", "docs/a.md\0"]:
            self.assertEqual(self.get(path=path)[0], 404, path)
        for q in [dict(rev="main"), dict(rev="--all"), dict(**{"from": "x"})]: self.assertEqual(self.get(path="docs/a.md", **q)[0], 400, q)
        self.assertEqual(self.get(path="docs/a.md", rev="0000000")[0], 404); self.assertEqual(self.get(path="docs/a.md", tree="../koopa-rs")[0], 404); self.assertEqual(self.get(path=".env", rev=self.git("rev-parse", "HEAD"))[0], 404)

    def test_commits(self):
        self.git("mv", "docs/a.md", "docs/b.md"); self.write("tools/secret.txt", "now the Bunny Hill\n"); self.write(".env", "A=2\n"); self.write("a.bin", "a\0c"); self.git("add", "-u"); self.git("commit", "-qm", "Moved\n\nfor the bunny hill")
        id = self.git("rev-parse", "HEAD"); s, c = self.f.answer(f"/api/commit/{id[:8]}", {})
        self.assertEqual((s, c["id"], c["subject"], c["message"], c["on_main"], len(c["parents"]), c["more"]), (200, id, "Moved", f"Moved\n\nfor the {HIDDEN}", True, 1, False))
        self.assertEqual([(f["path"], f["was"], f["change"], f["added"], f["deleted"]) for f in c["files"]], [(".claude/ledger/gone.md", None, "deleted", 0, 1), (".env", None, "changed", 1, 1), ("a.bin", None, "changed", None, None), ("docs/b.md", "docs/a.md", "renamed", 0, 0), ("tools/secret.txt", None, "changed", 1, 2)])
        self.assertIn(f"+now the {HIDDEN}", c["diff"]); self.assertNotIn("A=2", c["diff"]); self.assertNotIn(KEY, c["diff"])
        one = self.f.answer(f"/api/commit/{id}", dict(path=["docs/b.md"]))[1]["diff"]; self.assertIn("rename to docs/b.md", one); self.assertNotIn("secret.txt", one)
        self.assertEqual(self.f.answer(f"/api/commit/{id}", dict(path=[".env"]))[1]["diff"], ""); self.assertEqual(self.f.answer(f"/api/commit/{id}", dict(path=["none"]))[0], 404)
        first = self.f.answer("/api/commit/" + self.git("rev-list", "--max-parents=0", "HEAD"), {})[1]; self.assertEqual(first["parents"], []); self.assertTrue(first["files"]); self.assertFalse(self.f.answer("/api/commit/" + self.git("rev-parse", "t0001"), {})[1]["on_main"])
        self.write("big.txt", "line\n" * 200_000); self.git("add", "big.txt"); self.git("commit", "-qm", "big"); big = self.f.answer("/api/commit/" + self.git("rev-parse", "HEAD"), {})[1]; self.assertTrue(big["more"] and len(big["diff"]) <= files.BYTES)
        for id in ["0000000", "main", "--all", "zz", self.git("rev-parse", "HEAD:big.txt"), ""]: self.assertEqual(self.f.answer(f"/api/commit/{id}", {})[0], 404, id)

    def test_nearest(self):
        t = Tree(["a/x-ir/src/m.rs", "a/x-ir/tests/m.rs", "b/ir/m.rs", "tasks/T1-a.md", "tasks/T1-b[1].md"])
        for word, found in [("ir/m.rs", ["b/ir/m.rs"]), ("x-ir/m.rs", ["a/x-ir/src/m.rs", "a/x-ir/tests/m.rs"]), ("src/ir/m.rs", []), ("tasks/T1-*.md", ["tasks/T1-a.md", "tasks/T1-b[1].md"]), ("T1-b[1]….md", ["tasks/T1-b[1].md"]), ("a/**/m.rs", ["a/x-ir/src/m.rs", "a/x-ir/tests/m.rs"])]: self.assertEqual(t.fit(word), found, word)


if __name__ == "__main__": unittest.main()
