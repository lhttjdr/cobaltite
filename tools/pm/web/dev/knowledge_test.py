#!/usr/bin/env python3
"""python3 -B dev/knowledge_test.py: what knowledge.py shows, and what it does not, on a small repository of its own."""
import os, subprocess, sys, tempfile, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from knowledge import HIDDEN, Knowledge, headline

ISSUES = {"T0001": dict(title="文件", state="done", category="done"), "B308": dict(title="交付 308", state="doing", category="doing")}


class Shown(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(); self.addCleanup(self.tmp.cleanup)
        self.repo = os.path.realpath(self.tmp.name) + "/repo"; os.mkdir(self.repo)
        self.git("init", "-q", "-b", "main")
        self.write("docs/a.md", "# A\nsee T0001, T9999 and design/cases/f.tsv\n```\nB308\n```\n")
        self.write("docs/zh/a.md", "# 甲\n[乙](using/b.md) FILES-001\n")
        self.write("docs/using/b.md", "# B\nIn Production it runs. The  user’s site. reproduction\n")
        self.write("docs/.env", "KEY=1\n"); self.write("crates/a.md", "# no\n"); self.write("secret.md", "# no\n")
        self.write("design/cases/f.tsv", "id\tsituation\nFILES-001\tx\n")
        self.write("tools/pm/private-words.txt", "# words\nproduction\nthe user's site\n")
        self.write(".claude/ledger/studies/T0001.md", "# Files\nold\n")
        os.symlink("../secret.md", self.repo + "/docs/link.md")
        self.commit()
        pm = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        self.k = Knowledge(self.repo + "/.claude/ledger", pm, lambda: ISSUES, lambda i: "Java" if i == "T0001" else None)

    def git(self, *w): subprocess.run(["git", "-C", self.repo, "-c", "user.name=t", "-c", "user.email=t@example.com", *w], check=True, capture_output=True)
    def commit(self): self.git("add", "-A", "-f"); self.git("commit", "-qm", "words of the production")

    def write(self, path, text):
        os.makedirs(os.path.dirname(f"{self.repo}/{path}"), exist_ok=True)
        with open(f"{self.repo}/{path}", "w", encoding="utf8") as f: f.write(text)

    def page(self, path): self.k.looked = 0; return self.k.answer("/api/docs/" + path, {})

    def test_nothing_else_is_read(self):
        os.symlink("../../../secret.md", self.repo + "/.claude/ledger/studies/T0002.md")
        self.write(".claude/ledger/usage.md", "# no\n")
        for path in ["secret.md", "crates/a.md", "docs/.env", "docs/link.md", "docs/../secret.md", "../repo/docs/a.md", "/etc/passwd", self.repo + "/docs/a.md", "docs", "", ".claude/ledger/studies/T0002.md",
                     ".claude/ledger/usage.md", ".claude/ledger/studies/../../../secret.md", "tools/pm/private-words.txt"]:
            self.assertIsNone(self.page(path), path)

    def test_private_words_and_keys_are_hidden(self):
        p = self.page("docs/using/b.md")
        self.assertEqual(p["text"], f"# B\nIn {HIDDEN} it runs. {HIDDEN}. reproduction\n"); self.assertEqual(p["change"]["subject"], f"words of the {HIDDEN}")
        key = "AKIA" + "ABCDEFGHIJKLMNOP"
        self.write(".claude/ledger/studies/T0001.md", f"# F\n{key} and ghp_{'a1' * 18}\n-----BEGIN RSA PRIVATE KEY-----\nabc\n-----END RSA PRIVATE KEY-----\nend\n")
        self.assertEqual(self.page("studies/T0001.md")["text"], f"# F\n{HIDDEN} and {HIDDEN}\n{HIDDEN}\nend\n")

    def test_names_and_languages(self):
        p = self.page("docs/a.md")
        self.assertEqual([i["id"] for i in p["issues"]], ["T0001"]); self.assertEqual(p["pages"], ["design/cases/f.tsv"])
        self.assertEqual(p["languages"], [dict(lang="zh", path="docs/zh/a.md")]); self.assertEqual(p["place"], ["手册"])
        z = self.page("docs/zh/a.md")
        self.assertEqual((z["title"], z["rows"]), ("甲", {"FILES-001": "design/cases/f.tsv"}))
        self.assertEqual([o["path"] for o in self.page("docs/a.md")["named"]], [])
        self.write("design/x.md", "[a](../docs/a.md)\n"); self.commit()
        self.assertEqual([o["path"] for o in self.page("docs/zh/a.md")["named"]], ["design/x.md"])  # by its English path

    def test_disk_and_main(self):
        p = self.page("studies/T0001.md"); self.assertEqual((p["dirty"], p["title"]), (False, "T0001 文件"))
        self.write(".claude/ledger/studies/T0001.md", "# Files\nnewer\n"); self.write("docs/a.md", "# A\nnot committed\n")
        p = self.page("studies/T0001.md"); self.assertTrue(p["dirty"] and "newer" in p["text"])
        self.assertIn("T9999", self.page("docs/a.md")["text"])
        self.commit(); self.assertIn("not committed", self.page("docs/a.md")["text"])
        self.git("mv", "docs/a.md", "docs/c.md"); self.commit()
        self.assertIsNone(self.page("docs/a.md")); self.assertIsNotNone(self.page("docs/c.md"))
        self.write(".claude/ledger/studies/T0003.md", "# New\n"); self.assertIsNone(self.page("studies/T0003.md")["change"])

    def test_titles(self):
        for line, title in [("# Pro\\*COBOL and `**`", "Pro*COBOL and "), ("# **Bold** Pro*COBOL #", "Bold Pro*COBOL"), ("```\n# no\n```\n# Yes", "Yes"), ("none", "a.md")]: self.assertEqual(headline("docs/a.md", line), title)

    def test_tree(self):
        s = {x["id"]: x["children"] for x in self.k.answer("/api/spaces", {})["spaces"]}
        self.assertEqual(s["research"][0]["children"], [dict(label="Java", children=[dict(label="T0001 文件", path=".claude/ledger/studies/T0001.md")])])
        self.assertEqual([n.get("path") or [c["path"] for c in n["children"]] for n in s["manual"]], ["docs/zh/a.md", ["docs/using/b.md"]])


if __name__ == "__main__": unittest.main()
