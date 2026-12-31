"""python3 compare_test.py: when compare.py --day says that the mirror held for a day."""
import sqlite3
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare  # noqa: E402

NOW, HOUR = 1_798_800_000, 3600


class Day(unittest.TestCase):
    def day(self, *rows):
        """rows: (hours before now, unexplained)"""
        with tempfile.TemporaryDirectory() as folder:
            if rows:
                lines = [f"{NOW - int(ago * HOUR)}\t{bad}\t3\t1300\t{'gate T1' if bad else ''}\n" for ago, bad in rows]
                Path(folder, "compare.tsv").write_text("".join(lines))
            return compare.day(folder, NOW)

    def hourly(self, begin, end=0, bad=0):
        return [(ago, bad) for ago in range(begin, end - 1, -1)]

    def test_a_whole_day(self):
        good, said = self.day(*self.hourly(24))
        self.assertTrue(good, said)
        self.assertIn("25 comparisons", said)

    def test_an_hour_too_few(self):
        good, said = self.day(*self.hourly(23))
        self.assertFalse(good)
        self.assertIn("23.0 of 24 hours", said)
        self.assertIn("nothing was compared before", said)

    def test_one_which_was_unexplained_begins_the_day_again(self):
        good, said = self.day(*self.hourly(40, 11), (10, 1), *self.hourly(9))
        self.assertFalse(good)
        self.assertRegex(said, r"9.0 of 24 hours .*unexplained at .*: gate T1")
        self.assertTrue(self.day((26, 1), *self.hourly(25))[0], "before the day it is no matter")

    def test_a_gap_is_no_proof(self):
        self.assertTrue(self.day(*self.hourly(24, 6), *self.hourly(4))[0], "two hours")
        good, said = self.day(*self.hourly(24, 6), *self.hourly(3))
        self.assertFalse(good)
        self.assertIn("no comparison between", said)
        self.assertFalse(self.day(*self.hourly(30, 3))[0], "nothing since 3 hours")

    def test_nothing_yet(self):
        self.assertEqual(self.day(), (False, "nothing was compared yet"))


class Database(unittest.TestCase):
    def test_what_is_asked_of_a_real_one(self):
        """The tables are those of the service, so a name which changes there fails here."""
        db = sqlite3.connect(":memory:")
        for form in sorted((Path(__file__).resolve().parent / "core/migrations").glob("*.sql")):
            db.executescript(form.read_text())
        db.executescript("""
            INSERT INTO item (id, kind, parent, position, title, state) VALUES ('T0001', 'issue', NULL, 1, 'A', 'doing'), ('T0001-1', 'task', 'T0001', 1, 'a', 'done'),
                ('T0001-2', 'task', 'T0001', 2, 'b', 'returned');
            INSERT INTO issue (item, priority, template) VALUES ('T0001', 'high', 'software');
            INSERT INTO task (item, key) VALUES ('T0001-1', 'study'), ('T0001-2', 'design');
            INSERT INTO review (number, item, round, verdict, text, at) VALUES (1, 'T0001-1', 1, 'pass', 'x', 5), (2, 'T0001-2', 1, 'return', 'x', 6), (3, 'T0001-2', 2, 'return', 'x', 7);
        """)
        rows, tasks, returns = compare.of_the_service(db)
        self.assertEqual(rows, {"T0001": ("doing", "high", "software")})
        self.assertEqual(tasks["T0001"], {"study": compare.GATE_WORDS.get("done", "done"), "design": compare.GATE_WORDS.get("returned", "returned")})
        self.assertEqual(returns, {("T0001", "design"): 2})


class Live(unittest.TestCase):
    """What a comparison comes to, from what each look shows; the looks themselves are given."""

    def live(self, *looks):
        looks, seen = list(looks), []

        def compare_(*_):
            now = looks[min(len(seen), len(looks) - 1)]
            seen.append(now)
            for of in now:
                compare.differ("gate", of, 1, 2)
            compare.differ("points", "T9", 1, 2, "a cause")
            return {"state": ({"doing": 3}, {})}

        with tempfile.TemporaryDirectory() as folder:
            sqlite3.connect(f"{folder}/pm.db").close()
            figures = mock.Mock(stdout="{}")
            with mock.patch.object(compare, "compare", compare_), mock.patch.object(compare.subprocess, "run", return_value=figures):
                unexplained = compare.live("x", "y", folder, tries=5, pause=0)[1]
            words = Path(folder, "compare.tsv").read_text().rstrip("\n").split("\t")
        self.assertEqual((words[1], words[2], words[3]), (str(unexplained), "1", "3"))
        return unexplained, words[4], len(seen)

    def test_one_good_look_is_enough(self):
        self.assertEqual(self.live(()), (0, "", 1))
        self.assertEqual(self.live(("T1",), ()), (0, "", 2), "it was on its way")

    def test_what_stays_counts(self):
        self.assertEqual(self.live(("T1", "T2"), ("T2",)), (1, "gate T2", 2))
        self.assertEqual(self.live(("T1",), ("T2",), ("T2", "T3")), (1, "gate T2", 3), "another one in between hides nothing")

    def test_always_others_prove_nothing(self):
        self.assertEqual(self.live(("T1",), ("T2",), ("T3",), ("T4",), ("T5",)), (1, "gate T5", 5))


if __name__ == "__main__":
    sys.exit(unittest.main())
