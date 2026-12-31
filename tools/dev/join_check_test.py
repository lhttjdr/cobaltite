"""python3 tools/dev/join_check_test.py: what join_check.py runs, and how it reads a test binary."""
import sys
import unittest

sys.dont_write_bytecode = True
import join_check as j  # noqa: E402

BINARIES = {("cobaltite-cli", n): "" for n in ("help", "guide_a", "guide_b", "call_cases", "data_cases")} | {("cobaltite-rules", "--lib"): "", ("cobaltite-rules", "x"): ""}


class Chosen(unittest.TestCase):
    def test_names_and_functions(self):
        run, missing = j.chosen([("cobaltite-rules", "*", ()), ("cobaltite-cli", "guide_*", ()), ("cobaltite-cli", "data_cases", ("rows",)),
                                 ("cobaltite-cli", "data_cases", ("table", "rows")), ("cobaltite-cli", "gone", ())], BINARIES)
        self.assertEqual(run, {("cobaltite-rules", "--lib", ""): (), ("cobaltite-rules", "x", ""): (), ("cobaltite-cli", "guide_a", ""): (),
                               ("cobaltite-cli", "guide_b", ""): (), ("cobaltite-cli", "data_cases", ""): ("rows", "table")})
        self.assertEqual(missing, ["cobaltite-cli gone"])

    def test_whole_has_its_parts(self):
        for order in (1, -1):
            run, _ = j.chosen([("cobaltite-cli", "call_cases", ()), ("cobaltite-cli", "call_cases", ("rows",)), ("cobaltite-cli", "call_cases", ("call_cases",), "calls-1")][::order], BINARIES)
            self.assertEqual(run, {("cobaltite-cli", "call_cases", ""): ()})
        run, _ = j.chosen([("cobaltite-cli", "call_cases", ("rows",)), ("cobaltite-cli", "call_cases", ("call_cases",), "calls-1")], BINARIES)
        self.assertEqual(len(run), 2)

    def test_a_plan(self):
        rows, left = j.planned("cobaltite-cli\tcall_cases\tcalls-1\tcall_cases\ncobaltite-ir\t*\t-\t\n# x: needs a database\n")
        self.assertEqual(rows, [("cobaltite-cli", "call_cases", ("call_cases",), "calls-1"), ("cobaltite-ir", "*", (), "")])
        self.assertEqual(left, ["x: needs a database"])


class Told(unittest.TestCase):
    def test_results(self):
        self.assertEqual(j.told("test a ... ok\ntest result: ok. 3 passed; 0 failed; 0 ignored\n", 0), (3, [], []))
        self.assertEqual(j.told("test a::b ... FAILED\ntest c - should panic ... FAILED\ntest result: FAILED. 1 passed; 2 failed; 0 ignored\n", 101), (1, ["a::b", "c"], ["exit 101"]))
        # A crash tells no FAILED, and a test which calls exit(0) no result.
        self.assertEqual(j.told("thread 'x' has overflowed its stack\n", -6), (0, [], ["exit -6, no result"]))
        self.assertEqual(j.told("test a ... ok\n", 0), (0, [], ["exit 0, no result"]))

    def test_nothing_ran(self):
        ran = {("cobaltite-cli", "help", ""): 0} | {("cobaltite-cli", f"t{n}", ""): 1 for n in range(15)}
        self.assertEqual(j.without_a_test(ran), ["cobaltite-cli help"])
        self.assertIn("the comparisons of the tables", j.without_a_test({("cobaltite-cli", "help", ""): 4})[0])


if __name__ == "__main__":
    unittest.main()
