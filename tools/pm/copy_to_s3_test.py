"""python3 copy_to_s3_test.py: copy-to-s3.sh with an aws which keeps the files in a folder. Nothing is sent anywhere."""
import os
import sqlite3
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "copy-to-s3.sh"
AWS = r"""#!/bin/sh
echo "$*" >> "$FAKE/said"
[ ! -e "$FAKE/fails" ] || { echo "AccessDenied" >&2; exit 1; }
place() { echo "$FAKE/s3/${1#s3://}"; }
case "$2" in
  cp) shift 3; case $1 in s3://*) cp "$(place "$1")" "$2" ;; *) mkdir -p "$(dirname "$(place "$2")")"; if [ -e "$FAKE/half" ]; then head -c 20 "$1"; else cat "$1"; fi > "$(place "$2")" ;; esac ;;
  ls) p=$(place "$3"); if [ "$4" = --recursive ]; then cd "$FAKE/s3/a-private-bucket" 2>/dev/null && find pm/files -type f -printf '2026-12-31 21:00:00 %10s %p\n' 2>/dev/null; elif [ -d "$p" ]; then ls "$p"; else [ -e "$p" ] && echo "2026-12-31 21:00:00 $(stat -c %s "$p") x"; fi ;;
esac
"""


class Copies(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name)
        for name in ("bin", ".cobaltite", "tmp"):
            (self.top / name).mkdir()
        (self.top / "bin/aws").write_text(AWS)
        (self.top / "bin/aws").chmod(0o755)
        (self.top / ".cobaltite/reference-bucket").write_text("a-private-bucket\n")
        self.database = self.top / "pm-2026-12-31-2100.db"
        self.write("one")

    def write(self, words):
        with sqlite3.connect(self.database) as db:
            db.execute("CREATE TABLE IF NOT EXISTS t (a TEXT)")
            db.execute("INSERT INTO t VALUES (?)", (words,))
        db.close()
        at = 1798718400  # 2026-12-31 12:00 UTC
        os.utime(self.database, (at, at))

    def script(self, *words):
        env = {**os.environ, "HOME": str(self.top), "FAKE": str(self.top), "TMPDIR": str(self.top / "tmp"), "PATH": f"{self.top / 'bin'}:{os.environ['PATH']}"}
        env.pop("PM_BUCKET_FILE", None)
        done = subprocess.run([SCRIPT, *map(str, words)], env=env, capture_output=True, text=True, timeout=60)
        self.assertEqual(list((self.top / "tmp").iterdir()), [], "nothing is left")
        return done.returncode, done.stdout + done.stderr

    def test_there_and_back(self):
        self.assertEqual(self.script(self.database, self.top / "spool")[0], 0)
        self.write("two")
        self.assertEqual(self.script(self.database)[0], 0)  # the same day: in the place of the first
        kept = [str(p.relative_to(self.top / "s3")) for p in (self.top / "s3").rglob("*") if p.is_file()]
        self.assertEqual(kept, ["a-private-bucket/pm/pm-2026-12-31.db.gz"])
        back = self.top / "back.db"
        code, said = self.script("--get", "2026-12-31", back)
        self.assertEqual(code, 0, said)
        self.assertEqual(sqlite3.connect(back).execute("SELECT a FROM t").fetchall(), [("one",), ("two",)])
        self.assertEqual(self.script("--get", "2026-12-31", back)[0], 2, "never over a file")
        self.assertIn("pm-2026-12-31.db.gz", self.script("--list")[1])
        for line in (self.top / "said").read_text().splitlines():
            self.assertRegex(line, r"^s3 (cp|ls) ")  # it deletes and makes nothing else
            self.assertIn("s3://a-private-bucket/pm/", line)

    def test_the_contents_of_the_files(self):
        files = self.top / "files"
        for name, words in (("ab/ab01", "one"), ("cd/cd02", "two of them"), ("cd/.new-x", "half written")):
            (files / name).parent.mkdir(parents=True, exist_ok=True)
            (files / name).write_text(words)
        sent = lambda: [line.split()[-1] for line in (self.top / "said").read_text().splitlines() if line.startswith("s3 cp")]
        there = "s3://a-private-bucket/pm/files/"
        self.assertEqual(self.script("--files", files), (0, "files: 2 new of 2\n"))
        self.assertEqual(sorted(sent()), [there + "ab/ab01", there + "cd/cd02"])
        self.assertEqual((self.top / "s3/a-private-bucket/pm/files/cd/cd02").read_text(), "two of them")
        # Only the new one, and one which arrived with another size.
        (files / "ab/ab03").write_text("three")
        (self.top / "s3/a-private-bucket/pm/files/ab/ab01").write_text("o")
        self.assertEqual(self.script("--files", files), (0, "files: 2 new of 3\n"))
        self.assertEqual(sorted(sent()[2:]), [there + "ab/ab01", there + "ab/ab03"])
        self.assertEqual(self.script("--files", files), (0, "files: 0 new of 3\n"))
        (files / "ab/ab04").write_text("more than twenty letters of a file")
        (self.top / "half").touch()
        code, said = self.script("--files", files)
        self.assertEqual((code, "1 files are not there or have another size" in said), (1, True), said)
        (self.top / "fails").touch()
        self.assertNotEqual(self.script("--files", files)[0], 0)
        self.assertEqual(self.script("--files", self.top / "nothing")[0], 2)

    def test_what_fails_is_told(self):
        (self.top / "fails").touch()
        code, said = self.script(self.database)
        self.assertNotEqual(code, 0)
        self.assertIn("AccessDenied", said)
        (self.top / "fails").unlink()
        (self.top / "half").touch()
        code, said = self.script(self.database)
        self.assertEqual(code, 1)
        self.assertIn("has 20 bytes", said)
        self.assertNotEqual(self.script("--get", "2026-12-31", self.top / "back.db")[0], 0, "a broken copy is no database")
        self.assertFalse((self.top / "back.db").exists())

    def test_a_broken_database_is_not_sent(self):
        self.database.write_bytes(b"no database " * 100)
        self.assertNotEqual(self.script(self.database)[0], 0)
        self.assertFalse((self.top / "said").exists())

    def test_without_a_bucket(self):
        (self.top / ".cobaltite/reference-bucket").write_text("")
        code, said = self.script(self.database)
        self.assertEqual(code, 1)
        self.assertIn("no name of a bucket", said)


if __name__ == "__main__":
    sys.exit(unittest.main())
