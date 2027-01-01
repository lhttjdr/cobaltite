"""python3 tools/dev/speed_test.py: the rows speed.py measures, the bounds, the base, the output and the log, and the checks of speed.sh.
The measurement itself is held against known cases on a machine of the pool: 5bba4c42af is slower than 11a1bf9f16 in check, 97e809d4dc is not.
The rows and the speed.sh runs here use a fake valgrind, callgrind_annotate and cobaltite (old and new) and a stub pool-run.sh."""
import contextlib
import io
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from fractions import Fraction

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import speed  # noqa: E402

REAL = os.path.dirname(os.path.abspath(__file__))
TABLE = "# a\n@area\tcli:a\n=speed\tcrates/a/src/ crates/java/src/ -cics -sql\ncrates/a/src/x.rs\t@area\n"


def write_exec(path, text):
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


VALGRIND = """#!/bin/sh
allargs=$*
profile=/dev/null
while [ $# -gt 0 ]; do
  case "$1" in
    --callgrind-out-file=*) profile=${1#*=}; shift ;;
    --*) shift ;;
    *) break ;;
  esac
done
here=$(pwd)
if [ -n "${SPEEDTEST_VG_LOG:-}" ]; then
  printf '%s|%s|%s|%s\\n' "$profile" "$here" "$allargs" "$(readlink /proc/self/fd/0 2>/dev/null)" >> "$SPEEDTEST_VG_LOG"
fi
[ "$profile" = /dev/null ] || printf 'profile %s %s\\n' "$here" "$profile" > "$profile"
rc=0
"$@" || rc=$?
side=old
case "$here" in */new/*) side=new ;; esac
if [ -n "${SPEEDTEST_VG_NOCOUNT:-}" ]; then
  oldifs=$IFS; IFS=,
  for pat in $SPEEDTEST_VG_NOCOUNT; do
    case "$here" in *"$pat"*)
      IFS=$oldifs
      if [ -n "${SPEEDTEST_VG_NOCOUNT_TEXT:-}" ]; then
        printf '%s' "$SPEEDTEST_VG_NOCOUNT_TEXT" >&2
      else
        printf 'no count: %s\\n' "$pat" >&2
        i=0; while [ $i -lt 40 ]; do printf 'xxxxxxxxxx' >&2; i=$((i+1)); done
        printf 'TAIL\\n' >&2
      fi
      exit 0 ;;
    esac
  done
  IFS=$oldifs
fi
if [ "$side" = new ]; then n=${SPEEDTEST_VG_NEW:-10000}; else n=${SPEEDTEST_VG_OLD:-10000}; fi
echo "Collected : $n" >&2
exit "$rc"
"""

COBALTITE = """#!/bin/sh
here=$(pwd)
side=old
case "$0" in */new/*) side=new ;; esac
if [ -n "${SPEEDTEST_CO_LOG:-}" ]; then printf '%s %s\\n' "$side" "$*" >> "$SPEEDTEST_CO_LOG"; fi
case "$1" in
  compile)
    if [ "${SPEEDTEST_FAIL:-}" = compile ]; then
      printf 'compile failed: boom'; i=0; while [ $i -lt 40 ]; do printf 'yyyyyyyyyy'; i=$((i+1)); done; printf 'COMPILE-END\\n'; exit 1
    fi
    if [ "${SPEEDTEST_DIFF:-}" = 1 ]; then printf '#!/bin/sh\\necho "prog %s"\\n' "$side" > program; else printf '#!/bin/sh\\necho "same output"\\n' > program; fi
    chmod +x program
    exit 0 ;;
  java)
    if [ "${SPEEDTEST_FAIL:-}" = java ]; then
      printf 'java failed: boom'; i=0; while [ $i -lt 40 ]; do printf 'zzzzzzzzzz'; i=$((i+1)); done; printf 'JAVA-END\\n'; exit 1
    fi
    prog=$(sed -n 's/^[Pp][Rr][Oo][Gg][Rr][Aa][Mm]-[Ii][Dd]\\. *\\([A-Za-z0-9_-]*\\).*/\\1/p' p.cbl | head -1)
    mkdir -p j
    : > "j/$(printf '%s' "$prog" | tr 'A-Z' 'a-z').class"
    exit 0 ;;
esac
if [ "${SPEEDTEST_DIFF:-}" = 1 ]; then printf 'out %s\\n' "$side"; else printf 'same output\\n'; fi
if [ -n "${SPEEDTEST_PRINT_PWD:-}" ]; then pwd; fi
exit "${SPEEDTEST_CO_EXIT:-0}"
"""

JAVA = """#!/bin/sh
here=$(pwd)
side=old
case "$here" in */new/*) side=new ;; esac
if [ "${SPEEDTEST_DIFF:-}" = 1 ]; then printf 'java %s\\n' "$side"; else printf 'same output\\n'; fi
"""

ANNOTATE = """#!/usr/bin/env python3
import re, sys
profile = sys.argv[-1]
try:
    with open(profile, encoding="utf-8", errors="replace") as f:
        text = f.read()
except OSError:
    text = ""
m = re.search(r"profile (\\S+) ", text)
side = "new" if m and "/new/" in m.group(1) else "old"
old = {f"F{i:02d}": 1_000_000 for i in range(12)}
new = {f"F{i:02d}": 1_000_000 + (12 - i) * 1_000_000 for i in range(12)}
old["Shrunk"] = 5_000_000
new["Shrunk"] = 1_000_000
table = new if side == "new" else old
for name, count in table.items():
    print(f"{count:,} (100.0%) ???:{name} [/x/cobaltite]")
"""

STUB_POOL = """#!/usr/bin/env bash
{
  echo "machine=$1"
  echo "tree=$2"
  echo "command=$3"
  echo "POOL_THIS=${POOL_THIS-<unset>}"
  echo "TMPDIR=${TMPDIR-<unset>}"
  echo "---"
} >> "$STUB_LOG"
[ -n "${STUB_SCCACHE:-}" ] && echo "pool-run: sccache: Compile requests 1"
[ -n "${STUB_OUT:-}" ] && printf '%s\\n' "$STUB_OUT"
[ -n "${STUB_ERR:-}" ] && printf '%s\\n' "$STUB_ERR" >&2
exit "${STUB_CODE:-0}"
"""


class Fake:
    """A machine with fake valgrind, callgrind_annotate, java, clang and cobaltite (old and new), without a pool."""

    def __init__(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self.bin, self.old, self.new = (os.path.join(self.root, d) for d in ("bin", "old", "new"))
        for d in (self.bin, self.old, self.new):
            os.mkdir(d)
        write_exec(os.path.join(self.bin, "valgrind"), VALGRIND)
        write_exec(os.path.join(self.bin, "callgrind_annotate"), ANNOTATE)
        write_exec(os.path.join(self.bin, "java"), JAVA)
        write_exec(os.path.join(self.bin, "clang"), "#!/bin/sh\nexit 0\n")
        for d in (self.old, self.new):
            write_exec(os.path.join(d, "cobaltite"), COBALTITE)
        self.vglog = os.path.join(self.root, "vg.log")
        self.colog = os.path.join(self.root, "co.log")

    @contextlib.contextmanager
    def use(self, **values):
        """The environment of the fake machine; OLD, NEW, NOCOUNT, DIFF, FAIL ... set the fakes, SPEED_BOUND the bound."""
        keys = {"OLD": "SPEEDTEST_VG_OLD", "NEW": "SPEEDTEST_VG_NEW", "NOCOUNT": "SPEEDTEST_VG_NOCOUNT",
                "NOCOUNT_TEXT": "SPEEDTEST_VG_NOCOUNT_TEXT", "DIFF": "SPEEDTEST_DIFF", "FAIL": "SPEEDTEST_FAIL",
                "PRINT_PWD": "SPEEDTEST_PRINT_PWD", "CO_EXIT": "SPEEDTEST_CO_EXIT", "SPEED_BOUND": "SPEED_BOUND"}
        settings = {"PATH": self.bin + os.pathsep + os.environ.get("PATH", ""), "HOME": self.root,
                    "TMPDIR": self.root, "SPEEDTEST_VG_LOG": self.vglog, "SPEEDTEST_CO_LOG": self.colog,
                    "SPEEDTEST_VG_OLD": "10000", "SPEEDTEST_VG_NEW": "10000"}
        old = os.environ.copy()
        before_tempdir = tempfile.tempdir
        try:
            for name in ("SPEED_BOUND", "SPEEDTEST_VG_NOCOUNT", "SPEEDTEST_VG_NOCOUNT_TEXT", "SPEEDTEST_DIFF",
                         "SPEEDTEST_FAIL", "SPEEDTEST_PRINT_PWD", "SPEEDTEST_CO_EXIT"):
                os.environ.pop(name, None)
            os.environ.update(settings)
            for k, v in values.items():
                name = keys.get(k, k)
                if v is None:
                    os.environ.pop(name, None)
                else:
                    os.environ[name] = str(v)
            tempfile.tempdir = None
            yield self
        finally:
            tempfile.tempdir = before_tempdir
            os.environ.clear()
            os.environ.update(old)

    def measured(self):
        return speed.Measured(self.old, self.new)

    def calls(self):
        """The calls of the fake valgrind: (profile, folder, arguments, stdin)."""
        if not os.path.exists(self.vglog):
            return []
        with open(self.vglog, encoding="utf-8") as f:
            return [tuple(line.rstrip("\n").split("|", 3)) for line in f]

    def close(self):
        self.tmp.cleanup()


class Kit:
    """speed.sh and speed.py with a stub pool-run.sh and a scratch git repository."""

    def __init__(self, folder="repo", branch="t1407", tip_on_main=False, subject="tip"):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self.kit = os.path.join(self.root, "kit")
        os.mkdir(self.kit)
        for name in ("speed.sh", "speed.py", "tests-for.tsv"):
            shutil.copy2(os.path.join(REAL, name), os.path.join(self.kit, name))
        write_exec(os.path.join(self.kit, "pool-run.sh"), STUB_POOL)
        self.calls = os.path.join(self.root, "pool.log")
        self.repo = os.path.join(self.root, folder)
        os.mkdir(self.repo)
        self.git("init", "-q", "-b", "main")
        self.commit("a.txt", "base")
        self.base = self.git("rev-parse", "HEAD")
        if not tip_on_main:
            self.git("checkout", "-q", "-b", branch)
        self.commit("b.txt", subject)
        self.tip = self.git("rev-parse", "HEAD")
        self.log = os.path.join(self.repo, ".claude", "ledger", "selfcheck", "T1407-logs", "speed.log")

    def git(self, *args, cwd=None):
        p = subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@e", *args], cwd=cwd or self.repo, capture_output=True, text=True)
        if p.returncode:
            raise AssertionError(p.stderr)
        return p.stdout.strip()

    def commit(self, path, text, cwd=None):
        base = cwd or self.repo
        full = os.path.join(base, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as f:
            f.write(text + "\n")
        self.git("add", "-A", cwd=base)
        self.git("commit", "-qm", text, cwd=base)
        return self.git("rev-parse", "HEAD", cwd=base)

    def run(self, *args, env=None, cwd=None):
        e = {k: v for k, v in os.environ.items()
             if k not in ("SPEED_BOUND", "SPEED_MACHINE", "SPEED_ROWS", "SPEED_LOG", "POOL_THIS", "TMPDIR", "STUB_OUT",
                          "STUB_ERR", "STUB_CODE", "STUB_SCCACHE", "STUB_LOG")}
        e["TMPDIR"] = os.path.join(self.root, "tmpdir")
        os.makedirs(e["TMPDIR"], exist_ok=True)
        e["STUB_LOG"] = self.calls
        e["STUB_OUT"] = "SPEED: within 2 %, 12 rows"
        for k, v in (env or {}).items():
            if v is None:
                e.pop(k, None)
            else:
                e[k] = str(v)
        return subprocess.run(["bash", os.path.join(self.kit, "speed.sh"), *args], cwd=cwd or self.repo, env=e, capture_output=True, text=True)

    def called(self):
        """Each call of the stub pool-run.sh: machine, tree, command, POOL_THIS and TMPDIR."""
        if not os.path.exists(self.calls):
            return []
        out, cur = [], {}
        with open(self.calls, encoding="utf-8") as f:
            lines = f.read().splitlines()
        for line in lines:
            if line == "---":
                out.append(cur)
                cur = {}
            elif "=" in line:
                key, _, value = line.partition("=")
                cur[key] = value
        if cur:
            out.append(cur)
        return out

    def close(self):
        self.tmp.cleanup()


def usage_lines():
    """The header of speed.sh, lines 2 to 13, as the script prints them."""
    with open(os.path.join(REAL, "speed.sh"), encoding="utf-8") as f:
        return [re.sub(r"^# ?", "", line) for line in f.read().split("\n")[1:13]]


def script_of(command):
    """The remote script which the command sent to pool-run.sh runs under timeout."""
    tail = command.split(" timeout --kill-after=30 600 bash -c ", 1)[1]
    p = subprocess.run(["bash", "-c", f"printf '%s' {tail}"], capture_output=True, text=True)
    if p.returncode:
        raise AssertionError(p.stderr)
    return p.stdout


class Paths(unittest.TestCase):
    def test_what_can_make_something_slower(self):
        files = ["crates/a/src/lib.rs", "crates/a/src/cics.rs", "crates/a/src/cics/more.rs", "crates/a/tests/lib.rs", "crates/java/src/Cobol.java",
                 "crates/java/src/CobolSql.java", "crates/b/src/lib.rs", "docs/a.md"]
        self.assertEqual(speed.touched(files, TABLE), ["crates/a/src/lib.rs", "crates/java/src/Cobol.java"])
        self.assertEqual(speed.touched(files, "@area\tcli:a\n"), [])

    def test_the_line_of_the_table_names_folders_which_are_there(self):
        root = os.path.join(speed.HERE, "..", "..")
        with open(os.path.join(speed.HERE, "tests-for.tsv"), encoding="utf-8") as f:
            folders, without = speed.line_of(f.read())
        self.assertTrue(folders and without)
        self.assertEqual([p for p in folders if not os.path.isdir(os.path.join(root, p))], [])

    def test_the_programs_fit_into_their_lines(self):
        for text in (speed.big(1200), speed.mixed(60), speed.big(300), speed.mixed(25)):
            self.assertLessEqual(max(len(line) for line in text.split("\n")), 72)


class Functions(unittest.TestCase):
    TEXT = """--------------------------------------------------------------------------------
Ir                     file:function
--------------------------------------------------------------------------------
11,640,647,303 (100.0%)  PROGRAM TOTALS

1,342,000,000 (11.5%)  ???:cobaltite_semantics::uses::Uses::place::h0123456789abcdef [/home/ubuntu/t/speed/bin/new/cobaltite]
    161,500 ( 0.0%)  ???:<alloc::string::String as core::clone::Clone>::clone'2 [/x/cobaltite]
"""

    def test_what_a_profile_says(self):
        found = speed.functions_of(self.TEXT)
        self.assertEqual(found, {"cobaltite_semantics::uses::Uses::place": 1342000000, "<alloc::string::String as core::clone::Clone>::clone": 161500})
        self.assertEqual(speed.grown({"a": 5, "b": 9, "gone": 3}, {"a": 7, "b": 9, "new": 4}), [(4, "new"), (2, "a")])


class Bounds(unittest.TestCase):
    def measured(self, fake, old, new, only=("check",), bound=None):
        out = io.StringIO()
        with fake.use(OLD=old, NEW=new, SPEED_BOUND=bound), contextlib.redirect_stdout(out):
            words, code = fake.measured().told(list(only))
        return words, code, out.getvalue().splitlines()

    def test_the_bound_of_a_task(self):
        fake = Fake()
        self.addCleanup(fake.close)
        for bound in (None, ""):
            with fake.use(SPEED_BOUND=bound):
                self.assertEqual(speed.bound(), 2.0)
        words, code, lines = self.measured(fake, 10000, 10201)
        self.assertEqual((words, code), ("over the 2 % bound: check BIG +2.0 %, check MIXED +2.0 %", 1))
        self.assertEqual(lines[0], "check BIG          old          10,000  new          10,201   +2.01 %  OVER")
        words, code, lines = self.measured(fake, 10000, 9799)
        self.assertEqual((words, code), ("within 2 %, 2 rows", 0))
        self.assertTrue(lines[0].endswith("-2.01 %  less"))
        words, code, lines = self.measured(fake, 10000, 10199)
        self.assertEqual((words, code), ("within 2 %, 2 rows", 0))
        self.assertTrue(lines[0].endswith("+1.99 %"))
        self.assertNotIn("OVER", lines[0])

    def test_the_bound_of_a_delivery(self):
        before = os.environ.pop("SPEED_BOUND", None)
        try:
            self.assertEqual(speed.bound(), 2.0)
            os.environ["SPEED_BOUND"] = "5"
            self.assertEqual(speed.bound(), 5.0)
            os.environ["SPEED_BOUND"] = ""
            self.assertEqual(speed.bound(), 2.0)
        finally:
            os.environ.pop("SPEED_BOUND", None)
            if before is not None:
                os.environ["SPEED_BOUND"] = before
        fake = Fake()
        self.addCleanup(fake.close)
        # +4.90 % is within the 5 % of a delivery and OVER for a task.
        words, code, lines = self.measured(fake, 10000, 10490, bound="5")
        self.assertEqual((words, code), ("within 5 %, 2 rows", 0))
        self.assertNotIn("OVER", lines[0])
        self.assertTrue(lines[0].endswith("+4.90 %"))
        words, code, lines = self.measured(fake, 10000, 10490, bound=None)
        self.assertEqual(code, 1)
        self.assertTrue(lines[0].endswith("OVER"))
        words, code, lines = self.measured(fake, 10000, 10501, bound="5")
        self.assertEqual((words, code), ("over the 5 % bound: check BIG +5.0 %, check MIXED +5.0 %", 1))
        words, code, lines = self.measured(fake, 10000, 10499, bound="5")
        self.assertEqual((words, code), ("within 5 %, 2 rows", 0))

    def test_both_sides_of_the_bound(self):
        fake = Fake()
        self.addCleanup(fake.close)
        cases = [
            (10000, 10199, "2", "within 2 %, 2 rows", 0, None),
            (10000, 10200, "2", "within 2 %, 2 rows", 0, None),
            (10000, 10201, "2", "over the 2 % bound: check BIG +2.0 %, check MIXED +2.0 %", 1, "OVER"),
            (10000, 9800, "2", "within 2 %, 2 rows", 0, None),
            (10000, 9799, "2", "within 2 %, 2 rows", 0, "less"),
            (10000, 10499, "5", "within 5 %, 2 rows", 0, None),
            (10000, 10500, "5", "within 5 %, 2 rows", 0, None),
            (10000, 10501, "5", "over the 5 % bound: check BIG +5.0 %, check MIXED +5.0 %", 1, "OVER"),
            # Any accepted decimal bound is compared exactly from its text: 2.01 * 10000 is 20100, not a float.
            (10000, 10201, "2.01", "within 2.01 %, 2 rows", 0, None),
            (10000, 10202, "2.01", "over the 2.01 % bound: check BIG +2.0 %, check MIXED +2.0 %", 1, "OVER"),
            (1000000000, 1020100000, "2.01", "within 2.01 %, 2 rows", 0, None),
            (10000, 9799, "2.01", "within 2.01 %, 2 rows", 0, None),
            (10000, 9798, "2.01", "within 2.01 %, 2 rows", 0, "less"),
        ]
        for old, new, limit, words, code, word in cases:
            got_words, got_code, lines = self.measured(fake, old, new, bound=limit)
            self.assertEqual((got_words, got_code), (words, code), (old, new, limit))
            line = lines[0]
            self.assertEqual(line.endswith("  OVER"), word == "OVER", line)
            self.assertEqual(line.endswith("  less"), word == "less", line)

    def test_a_bound_which_is_not_a_number(self):
        fake = Fake()
        self.addCleanup(fake.close)
        with fake.use():
            self.assertEqual(speed.bound(), 2.0)
        with fake.use(SPEED_BOUND=""):
            self.assertEqual(speed.bound(), 2.0)
        for value, expected in (("0", 0.0), ("2", 2.0), ("2.5", 2.5), ("5", 5.0)):
            self.assertEqual(speed.number(value), expected)
            with fake.use(SPEED_BOUND=value):
                self.assertEqual(speed.bound(), expected)
        # The value is kept exactly as its text says, not as the nearest binary float.
        self.assertEqual(speed.number("2.01"), Fraction(201, 100))
        with fake.use(SPEED_BOUND="2.01"):
            self.assertEqual(speed.bound(), Fraction(201, 100))
        for value in ("abc", "nan", "inf", "-inf", "-5"):
            words = f"SPEED: not measured, SPEED_BOUND {value} is no finite number >= 0"
            self.assertIsNone(speed.number(value))
            with fake.use(SPEED_BOUND=value):
                with self.assertRaises(speed.Refused) as caught:
                    speed.bound()
                self.assertEqual(str(caught.exception), words)
                err, out = io.StringIO(), io.StringIO()
                with contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
                    self.assertEqual(speed.main(["--bound"]), 2)
                self.assertEqual((err.getvalue(), out.getvalue()), (words + "\n", ""))
                # A direct measurement refuses with the same words, before any row is measured.
                err, out = io.StringIO(), io.StringIO()
                with contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
                    self.assertEqual(speed.main([fake.old, fake.new, "check"]), 2)
                self.assertEqual((err.getvalue(), out.getvalue()), (words + "\n", ""))
                self.assertEqual(fake.calls(), [])
        for value in (None, "", "0", "2", "2.5", "2.01", "5"):
            err, out = io.StringIO(), io.StringIO()
            with fake.use(SPEED_BOUND=value), contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
                self.assertEqual(speed.main(["--bound"]), 0)
            self.assertEqual((err.getvalue(), out.getvalue()), ("", ""))
        # 0 keeps every growth OVER and no growth within; 2.5 and 5 accept +2.01 %.
        for old, new, limit, expected, code in ((10000, 10001, "0", "over the 0 % bound: check BIG +0.0 %, check MIXED +0.0 %", 1),
                                                (10000, 10000, "0", "within 0 %, 2 rows", 0),
                                                (10000, 10201, "2.5", "within 2.5 %, 2 rows", 0),
                                                (10000, 10201, "5", "within 5 %, 2 rows", 0)):
            words, got, lines = self.measured(fake, old, new, bound=limit)
            self.assertEqual((words, got), (expected, code), limit)
        # Through speed.sh: refused before the log folder and the pool call; the remedies accepted.
        kit = Kit()
        self.addCleanup(kit.close)
        for value in ("abc", "nan", "inf", "-inf", "-5"):
            p = kit.run(kit.repo, env={"SPEED_BOUND": value})
            self.assertEqual(p.returncode, 2, value)
            self.assertEqual(p.stderr, f"SPEED: not measured, SPEED_BOUND {value} is no finite number >= 0\n")
            self.assertEqual(p.stdout, "")
            self.assertEqual(kit.called(), [])
            self.assertFalse(os.path.exists(os.path.join(kit.repo, ".claude")))
        for value in (None, "", "0", "2", "2.5", "2.01", "5"):
            shutil.rmtree(os.path.join(kit.repo, ".claude"), ignore_errors=True)
            p = kit.run(kit.repo, env={"SPEED_BOUND": value})
            self.assertEqual(p.returncode, 0, (value, p.stderr))
            self.assertTrue(os.path.exists(kit.log))


class Commits(unittest.TestCase):
    def setUp(self):
        self.folder, self.before = tempfile.TemporaryDirectory(), os.getcwd()
        os.chdir(self.folder.name)
        self.git("init", "-q", "-b", "main")
        self.main = self.commit("crates/cobaltite-ir/src/a.rs", "main")
        self.git("checkout", "-q", "-b", "batch310")
        self.batch = self.commit("crates/cobaltite-ir/src/b.rs", "a task of the delivery")
        self.git("branch", "batch310-try")
        self.git("checkout", "-q", "-b", "t0001")
        self.tip = self.commit("crates/cobaltite-ir/src/c.rs", "the task")

    def tearDown(self):
        os.chdir(self.before)
        self.folder.cleanup()

    def git(self, *words):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *words], check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, path, text):
        os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
        with open(path, "a", encoding="utf-8") as f:
            f.write(text + "\n")
        self.git("add", "-A")
        self.git("commit", "-qm", text)
        return self.git("rev-parse", "HEAD")

    def says(self, *args):
        p = subprocess.run([sys.executable, os.path.join(speed.HERE, "speed.py"), *args], cwd=self.folder.name, capture_output=True, text=True)
        return p.returncode, p.stdout, p.stderr

    def test_the_base_is_the_nearest(self):
        self.assertEqual(speed.needed("t0001"), (self.batch, ["crates/cobaltite-ir/src/c.rs"]))
        self.assertEqual(speed.needed("t0001", "main"), (self.main, ["crates/cobaltite-ir/src/b.rs", "crates/cobaltite-ir/src/c.rs"]))
        # Once it is joined the delivery does not tell it any more.
        self.git("branch", "-f", "batch310", "t0001")
        self.assertEqual(speed.needed("t0001")[0], self.main)
        self.assertEqual(speed.needed("nobody"), (None, []))

    def log(self, commit, end):
        with open("speed.log", "w", encoding="utf-8") as f:
            f.write(f"== speed of {commit} against {self.batch}\n{end}")

    def test_which_log_stands(self):
        self.assertEqual(speed.log_says("none.log", "t0001"), "none.log is missing")
        self.log(self.tip, "built in 3 s\n")
        self.assertEqual(speed.log_says("speed.log", "t0001"), "speed.log has no result: the measurement did not come to its end")
        self.log(self.tip, "SPEED: within 2 %, 12 rows\n")
        self.assertIsNone(speed.log_says("speed.log", "t0001"))
        # Behind it only what makes nothing slower.
        self.commit("crates/cobaltite-ir/src/sql.rs", "x")
        self.commit("docs/a.md", "x")
        self.assertIsNone(speed.log_says("speed.log", "t0001"))
        # The commit asked about must be a known commit, whatever the SPEED line says.
        self.assertEqual(speed.log_says("speed.log", "nobody"), "speed.log: the commit nobody is not known")
        # A log of an unknown header commit says that first.
        self.log("0123456789", "SPEED: within 2 %, 12 rows\n")
        self.assertEqual(speed.log_says("speed.log", "t0001"), "speed.log is of 0123456789, and the commit is not known changed since")
        self.assertEqual(speed.log_says("speed.log", "nobody"), "speed.log is of 0123456789, and the commit is not known changed since")
        # 0 rows, or a limit which is not a finite number >= 0, does not stand.
        for end in ("within 2 %, 0 rows", "within nan %, 12 rows", "within inf %, 12 rows", "within -inf %, 12 rows", "within -5 %, 12 rows"):
            self.log(self.tip, f"SPEED: {end}\n")
            self.assertEqual(speed.log_says("speed.log", "t0001"), f"speed.log: {end}")
        for end in ("within 2 %, 12 rows", "within 0 %, 12 rows", "within 2.5 %, 2 rows", "within 0 %, 1 rows"):
            self.log(self.tip, f"SPEED: {end}\n")
            self.assertIsNone(speed.log_says("speed.log", "t0001"))
        # A touched file changed since: it is named, the first in git diff order.
        self.commit("crates/cobaltite-ir/src/c.rs", "more")
        self.log(self.tip, "SPEED: within 2 %, 12 rows\n")
        self.assertEqual(speed.log_says("speed.log", "t0001"), "speed.log is of " + self.tip[:10] + ", and crates/cobaltite-ir/src/c.rs changed since")
        self.log(self.git("rev-parse", "HEAD"), "SPEED: over the 2 % bound: check BIG +5.0 %\n")
        self.assertEqual(speed.log_says("speed.log", "t0001"), "speed.log: over the 2 % bound: check BIG +5.0 %")

    def test_needed_from_the_command_line(self):
        self.assertEqual(self.says("--needed", "t0001"), (0, f"{self.batch}\ncrates/cobaltite-ir/src/c.rs\n", ""))
        code, out, err = self.says("--needed", "t0001", "main")
        self.assertEqual((code, err), (0, ""))
        self.assertEqual(out.split(), [self.main, "crates/cobaltite-ir/src/b.rs", "crates/cobaltite-ir/src/c.rs"])
        self.commit("crates/cobaltite-ir/src/sql.rs", "x")
        self.commit("docs/a.md", "x")
        self.commit("crates/cobaltite-semantics/src/new.rs", "x")
        code, out, err = self.says("--needed", "t0001")
        self.assertEqual((code, err), (0, ""))
        self.assertEqual(out.split(), [self.batch, "crates/cobaltite-ir/src/c.rs", "crates/cobaltite-semantics/src/new.rs"])
        self.assertEqual(self.says("--needed", "nobody"), (2, "", "speed.py: no base is known for nobody: name it\n"))
        self.git("checkout", "-q", "main")
        self.assertEqual(self.says("--needed", "HEAD"), (2, "", "speed.py: no base is known for HEAD: name it\n"))

    def test_log_check_from_the_command_line(self):
        path = "speed.log"
        self.log(self.tip, "SPEED: within 2 %, 12 rows\n")
        self.assertEqual(self.says("--log", path, "t0001"), (0, "the log stands for it\n", ""))
        self.assertEqual(self.says("--log", path, "nobody"), (1, f"{path}: the commit nobody is not known\n", ""))
        self.log("0123456789", "SPEED: within 2 %, 12 rows\n")
        self.assertEqual(self.says("--log", path, "t0001"), (1, f"{path} is of 0123456789, and the commit is not known changed since\n", ""))
        self.assertEqual(self.says("--log", path, "nobody"), (1, f"{path} is of 0123456789, and the commit is not known changed since\n", ""))
        for end in ("over the 2 % bound: check BIG +5.0 %", "not measured: check BIG", "within 2 %, 0 rows", "within nan %, 12 rows"):
            self.log(self.tip, f"SPEED: {end}\n")
            self.assertEqual(self.says("--log", path, "t0001"), (1, f"{path}: {end}\n", ""))
        self.assertEqual(self.says("--log", "none.log", "t0001"), (1, "none.log is missing\n", ""))
        with open(path, "w", encoding="utf-8") as f:
            f.write(f"== speed of {self.tip} against {self.batch}\nbuilt in 1 s\n")
        self.assertEqual(self.says("--log", path, "t0001"), (1, f"{path} has no result: the measurement did not come to its end\n", ""))
        self.log(self.tip, "SPEED: within 2 %, 12 rows\n")
        self.commit("docs/a.md", "docs")
        self.assertEqual(self.says("--log", path, "t0001"), (0, "the log stands for it\n", ""))
        self.commit("crates/cobaltite-interp/src/x.rs", "slow")
        self.assertEqual(self.says("--log", path, "t0001"), (1, f"{path} is of {self.tip[:10]}, and crates/cobaltite-interp/src/x.rs changed since\n", ""))


class Measurement(unittest.TestCase):
    def fake(self):
        f = Fake()
        self.addCleanup(f.close)
        return f

    def rows(self, fake, only=(), **values):
        out = io.StringIO()
        with fake.use(**values), contextlib.redirect_stdout(out):
            m = fake.measured()
            words, code = m.told(list(only))
        return words, code, out.getvalue().splitlines(), m

    def test_the_rows_and_their_selectors(self):
        fake = self.fake()
        with fake.use():
            self.assertEqual(fake.measured().rows(), [
                ("check", "BIG"), ("check", "MIXED"), ("analyze", "both"),
                ("run", "MOVES"), ("compiled", "MOVES"), ("java", "MOVES"),
                ("run", "MEMORY"), ("compiled", "MEMORY"), ("java", "MEMORY"),
                ("run", "WORK"), ("compiled", "WORK"), ("java", "WORK")])
        for words, count in ((("check",), 2), (("MOVES",), 3), (("check", "MOVES"), 5), (("analyze",), 1)):
            got, code, lines, m = self.rows(fake, words, OLD=10000, NEW=10000)
            self.assertEqual((got, code), (f"within 2 %, {count} rows", 0), words)
            row_lines = [line for line in lines if not line.startswith(("SPEED: ", "where "))]
            self.assertEqual(len(row_lines), count, words)
        # No row selection measures every row, old and new: 12 rows and 24 Callgrind runs.
        before = len(fake.calls())
        got, code, lines, m = self.rows(fake, (), OLD=10000, NEW=10000)
        self.assertEqual((got, code), ("within 2 %, 12 rows", 0))
        self.assertEqual(len([line for line in lines if not line.startswith(("SPEED: ", "where "))]), 12)
        self.assertEqual(len(fake.calls()) - before, 24)
        # A selection of no row measures nothing and is not measured.
        before = len(fake.calls())
        got, code, lines, m = self.rows(fake, ("bogus",), OLD=10000, NEW=10201)
        self.assertEqual((got, code), ("not measured: no row matches bogus", 2))
        self.assertEqual(lines, [])
        self.assertEqual(len(fake.calls()), before)

    def test_what_check_and_analyze_measure(self):
        fake = self.fake()
        big, mixed = speed.big(1200), speed.mixed(60)
        self.assertEqual(big.count("\n       01 N"), 500)
        self.assertEqual(big.count("MOVE "), 1200)
        self.assertEqual(big.count("IF N"), 1200)
        self.assertEqual(mixed.count("\n       01 G"), 60)
        for token in ("REDEFINES", "PIC S9(5)V99 COMP-3", " COMP.", "OCCURS 5", "EVALUATE", "INSPECT", "STRING ", "PERFORM "):
            self.assertIn(token, mixed)
        with fake.use():
            m = fake.measured()
            for name, text in (("BIG", big), ("MIXED", mixed)):
                d = os.path.join(fake.root, "work", "check-" + name)
                self.assertEqual(m.command("check", name, "old", d),
                                 [fake.old + "/cobaltite", "check", "--dialect", "MF", "--format", "FIXED", "p.cbl"])
                with open(os.path.join(d, "p.cbl"), encoding="utf-8") as f:
                    self.assertEqual(f.read(), text)
            d = os.path.join(fake.root, "work", "analyze")
            self.assertEqual(m.command("analyze", "both", "new", d),
                             [fake.new + "/cobaltite", "analyze", "--compress", "none", "--project", ".", "-o", "out"])
            for path, text in (("src/big.cbl", speed.big(300)), ("src/mixed.cbl", speed.mixed(25))):
                with open(os.path.join(d, path), encoding="utf-8") as f:
                    self.assertEqual(f.read(), text)
            with open(os.path.join(d, "cobaltite.toml"), encoding="utf-8") as f:
                self.assertEqual(f.read(), '[project]\nname = "p"\nsources = ["src"]\n[source]\nformat = "fixed"\ndialect = "mf"\n')

    def test_what_the_loops_measure(self):
        self.assertEqual({name: (rounds, java) for name, (_, rounds, java) in speed.LOOPS.items()},
                         {"MOVES": (150, 150), "MEMORY": (150, 30), "WORK": (2000, 2000)})
        fake = self.fake()
        with fake.use():
            m = fake.measured()
            for name, (source, rounds, java_rounds) in speed.LOOPS.items():
                for way, count in (("run", rounds), ("compiled", rounds), ("java", java_rounds)):
                    d = os.path.join(fake.root, "work", f"{way}-{name}")
                    cmd = m.command(way, name, "old", d)
                    with open(os.path.join(d, "p.cbl"), encoding="utf-8") as f:
                        wrote = f.read()
                    self.assertEqual(wrote, source.replace("@N@", str(count)), (name, way))
                    self.assertNotIn("@N@", wrote)
                    if way == "run":
                        self.assertEqual(cmd, [fake.old + "/cobaltite", "run", "--dialect", "MF", "--format", "FREE", "p.cbl"])
                    elif way == "compiled":
                        self.assertEqual(cmd, ["./program"])
                    else:
                        self.assertEqual(cmd, ["java", "-Xint", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-Xshare:auto", "-cp", "j", name.lower()])
                        self.assertTrue(os.path.exists(os.path.join(d, "j", name.lower() + ".class")))
            with open(fake.colog, encoding="utf-8") as f:
                calls = f.read().splitlines()
        clang = os.path.join(fake.bin, "clang")
        self.assertIn(f"old compile --dialect MF --format FREE --clang {clang} --native-lib {fake.old}/libcobaltite_native.a -o program p.cbl", calls)
        self.assertIn("old java --classes --dialect MF --format FREE -o j p.cbl", calls)

    def test_how_a_row_is_counted(self):
        fake = self.fake()
        with fake.use(OLD=12345, NEW=12345):
            m = fake.measured()
            count, result = m.one("check", "BIG", "old")
            self.assertEqual((count, result), (12345, (0, "same output\n")))
            call = fake.calls()[0]
            self.assertEqual(call[0], "/dev/null")
            self.assertIn("--tool=callgrind --callgrind-out-file=/dev/null ", call[2])
            self.assertTrue(call[2].endswith(f"{fake.old}/cobaltite check --dialect MF --format FIXED p.cbl"))
            self.assertIn("/dev/null", call[3])
            self.assertNotIn("--smc-check=all-non-file", call[2])
            # The folder of the row is fresh for each counting.
            row = os.path.join(m.folder, "old", "check-BIG")
            with open(os.path.join(row, "stray"), "w", encoding="utf-8") as f:
                f.write("x")
            m.one("check", "BIG", "old")
            self.assertFalse(os.path.exists(os.path.join(row, "stray")))
        with fake.use(PRINT_PWD="1"):
            m = fake.measured()
            count, result = m.one("check", "BIG", "old")
            self.assertEqual(result, (0, "same output\n\n"))
            self.assertNotIn(m.folder, result[1])
        with fake.use(CO_EXIT="3"):
            self.assertEqual(fake.measured().one("check", "BIG", "old"), (10000, (3, "same output\n")))
        # No count line: no count, and the last 300 characters of stderr.
        with fake.use(NOCOUNT="old/check-BIG"):
            count, why = fake.measured().one("check", "BIG", "old")
            self.assertIsNone(count)
            self.assertEqual(len(why), 300)
            self.assertTrue(why.endswith("TAIL\n"))
        # A failed compile or Java translation: no count and the last 300 characters of its output.
        for way, fail, end in (("compiled", "compile", "COMPILE-END\n"), ("java", "java", "JAVA-END\n")):
            with fake.use(FAIL=fail):
                count, why = fake.measured().one(way, "MOVES", "old")
                self.assertIsNone(count)
                self.assertEqual(len(why), 300)
                self.assertTrue(why.endswith(end))
        # Java gets --smc-check=all-non-file, and the class of the program run by name in any case.
        with fake.use():
            count, result = fake.measured().one("java", "MOVES", "old")
            self.assertEqual(count, 10000)
            call = fake.calls()[-1]
            self.assertIn("--smc-check=all-non-file", call[2])
            self.assertIn("java -Xint -XX:+UseSerialGC -XX:-UsePerfData -Xshare:auto -cp j moves", call[2])
        # The temporary folder is removed after the measurement.
        with fake.use(), contextlib.redirect_stdout(io.StringIO()):
            m = fake.measured()
            folder = m.folder
            self.assertTrue(os.path.isdir(folder))
            m.told(["check"])
            self.assertFalse(os.path.exists(folder))

    def test_the_output_of_a_row(self):
        fake = self.fake()
        words, code, lines, m = self.rows(fake, ["check"], OLD=10000, NEW=10201, DIFF="1")
        self.assertEqual(lines[0], "check BIG          old          10,000  new          10,201   +2.01 %  OVER  (another output)")
        words, code, lines, m = self.rows(fake, ["check"], OLD=10000, NEW=10201)
        self.assertEqual(lines[0], "check BIG          old          10,000  new          10,201   +2.01 %  OVER")
        words, code, lines, m = self.rows(fake, ["check"], OLD=10000, NEW=9700)
        self.assertEqual(lines[0], "check BIG          old          10,000  new           9,700   -3.00 %  less")
        # The old side has no count and the new side has one: the base does not do it.
        words, code, lines, m = self.rows(fake, ["check"], OLD=10000, NEW=10100, NOCOUNT="old/check-BIG", NOCOUNT_TEXT="old cannot count")
        self.assertEqual(lines[0], "check BIG          new          10,100   the base does not do it: 'old cannot count'")
        self.assertEqual(lines[1], "check MIXED        old          10,000  new          10,100   +1.00 %")
        self.assertEqual((words, code), ("within 2 %, 2 rows", 0))

    def test_a_row_not_measured(self):
        fake = self.fake()
        words, code, lines, m = self.rows(fake, ["check"], OLD=10000, NEW=10201, NOCOUNT="new/check-BIG", NOCOUNT_TEXT="new cannot count")
        self.assertEqual(lines[0], "check BIG          NOT MEASURED: new cannot count")
        self.assertEqual(lines[1], "check MIXED        old          10,000  new          10,201   +2.01 %  OVER")
        # A missing row wins over OVER.
        self.assertEqual((words, code), ("not measured: check BIG", 2))

    def test_the_end_of_the_measurement(self):
        fake = self.fake()

        def main(*args, **values):
            out, err = io.StringIO(), io.StringIO()
            with fake.use(**values), contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                code = speed.main([fake.old, fake.new, *args])
            return code, out.getvalue().splitlines(), err.getvalue()

        code, lines, err = main("check", OLD=10000, NEW=10000)
        self.assertEqual((code, err), (0, ""))
        self.assertRegex(lines[-2], r"^measured in \d+ s$")
        self.assertEqual(lines[-1], "SPEED: within 2 %, 2 rows")
        code, lines, err = main("check", OLD=10000, NEW=10201)
        self.assertEqual((code, err), (1, ""))
        self.assertRegex(lines[-2], r"^measured in \d+ s$")
        self.assertEqual(lines[-1], "SPEED: over the 2 % bound: check BIG +2.0 %, check MIXED +2.0 %")
        code, lines, err = main("check", OLD=10000, NEW=10201, SPEED_BOUND="2.5")
        self.assertEqual((code, lines[-1]), (0, "SPEED: within 2.5 %, 2 rows"))
        code, lines, err = main("check", OLD=10000, NEW=10201, NOCOUNT="new/check-BIG", NOCOUNT_TEXT="gone")
        self.assertEqual((code, err), (2, ""))
        self.assertRegex(lines[-2], r"^measured in \d+ s$")
        self.assertEqual(lines[-1], "SPEED: not measured: check BIG")
        # No row selection: every row is measured.
        before = len(fake.calls())
        code, lines, err = main(OLD=10000, NEW=10000)
        self.assertEqual((code, err), (0, ""))
        self.assertEqual(lines[-1], "SPEED: within 2 %, 12 rows")
        self.assertEqual(len(fake.calls()) - before, 24)
        before = len(fake.calls())
        code, lines, err = main("bogus")
        self.assertEqual((code, lines, err), (2, ["measured in 0 s", "SPEED: not measured: no row matches bogus"], ""))
        self.assertEqual(len(fake.calls()), before)

    def test_where_an_over_row_grew(self):
        fake = self.fake()
        words, code, lines, m = self.rows(fake, ["check", "MOVES"], OLD=10000, NEW=10201)
        self.assertEqual(code, 1)
        self.assertEqual(words, "over the 2 % bound: " + ", ".join(f"{title} +2.0 %" for title in
                         ("check BIG", "check MIXED", "run MOVES", "compiled MOVES", "java MOVES")))
        headers = [line for line in lines if line.startswith("where ")]
        self.assertEqual(headers, [
            "where check BIG has them, in millions of its own, old and new:",
            "where check MIXED has them, in millions of its own, old and new:",
            "where run MOVES has them, in millions of its own, old and new:"])
        at = lines.index(headers[0])
        self.assertEqual(lines[at + 1], "      +12.0        1.0      13.0  F00")
        self.assertEqual(lines[at + 10], "       +3.0        1.0       4.0  F09")
        self.assertEqual(len([line for line in lines if re.match(r"^\s*[+-]\d+\.\d", line)]), 30)
        self.assertFalse(any("Shrunk" in line for line in lines))
        self.assertFalse(any("F10" in line or "F11" in line for line in lines))
        # Each of the three rows is counted again on both sides with a profile; none is Java.
        profiles = [call for call in fake.calls() if call[0] != "/dev/null"]
        self.assertEqual(len(profiles), 6)
        self.assertEqual(len({call[1] for call in profiles}), 6)
        self.assertTrue(all(call[0].endswith(".profile") for call in profiles))
        self.assertFalse(any("java-MOVES" in call[1] or "compiled-MOVES" in call[1] for call in profiles))

    def test_a_missing_valgrind_is_not_measured(self):
        with tempfile.TemporaryDirectory() as empty:
            old = os.environ.copy()
            try:
                os.environ["PATH"] = empty
                os.environ["HOME"] = empty
                os.environ.pop("SPEED_BOUND", None)
                args = [os.path.join(empty, "old"), os.path.join(empty, "new"), "check"]
                for extra in ({}, {"SPEED_BOUND": "abc"}):
                    os.environ.pop("SPEED_BOUND", None)
                    os.environ.update(extra)
                    out, err = io.StringIO(), io.StringIO()
                    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                        code = speed.main(args)
                    self.assertEqual((code, out.getvalue(), err.getvalue()),
                                     (2, "", "SPEED: not measured, there is no valgrind on this machine\n"))
            finally:
                os.environ.clear()
                os.environ.update(old)


class SpeedSh(unittest.TestCase):
    def test_speed_sh_sends_the_pool_the_measurement(self):
        kit = Kit()
        self.addCleanup(kit.close)
        p = kit.run(kit.repo)
        self.assertEqual(p.returncode, 0, p.stderr)
        calls = kit.called()
        self.assertEqual(len(calls), 1)
        call = calls[0]
        self.assertEqual(call["machine"], "any")
        self.assertEqual(call["tree"], os.path.realpath(kit.repo))
        self.assertEqual(call["POOL_THIS"], "<unset>")
        self.assertEqual(call["TMPDIR"], "<unset>")
        command = call["command"]
        self.assertTrue(command.startswith(f"BASE={kit.base} TIP={kit.tip} ROWS='' SPEED_BOUND='' timeout --kill-after=30 600 bash -c "),
                        command[:160])
        script = script_of(command)
        self.assertEqual(subprocess.run(["bash", "-n", "-c", script], capture_output=True).returncode, 0)
        for text in ('trap clean EXIT', "W=$HOME/t/speed", "D=$W/bin",
                     'git worktree add -q --detach "$W/$1" "$2"',
                     "CARGO_TARGET_DIR=$W/out-$1 cargo build --locked -p cobaltite-cli -p cobaltite-native",
                     'cp "$W/out-$1/debug/cobaltite" "$D/$1/"', "libcobaltite_native.a",
                     "SPEED: not measured, $1 ($2) does not build:",
                     "grep -E '^error' -A5 \"$W/$1.log\" | head -30", "wait $a && wait $b || exit 2",
                     "command -v valgrind >/dev/null || [ -x ~/vg/usr/bin/valgrind ]",
                     'python3 -B - "$D/old" "$D/new" $ROWS'):
            self.assertIn(text, script)
        self.assertIn('build old "$BASE"', script)
        self.assertIn('build new "$TIP"', script)
        # The delivery bound and the rows travel in the command sent to the pool.
        shutil.rmtree(os.path.join(kit.repo, ".claude"), ignore_errors=True)
        p = kit.run(kit.repo, env={"SPEED_BOUND": "5", "SPEED_ROWS": "check MOVES"})
        self.assertEqual(p.returncode, 0, p.stderr)
        command = kit.called()[-1]["command"]
        self.assertIn("SPEED_BOUND='5'", command)
        self.assertIn("ROWS=check\\ MOVES", command)
        # SPEED_MACHINE insists on one machine; TMPDIR is removed from the environment of pool-run.sh.
        shutil.rmtree(os.path.join(kit.repo, ".claude"), ignore_errors=True)
        p = kit.run(kit.repo, env={"SPEED_MACHINE": "i-0123456789abcdef0"})
        self.assertEqual(p.returncode, 0, p.stderr)
        call = kit.called()[-1]
        self.assertEqual(call["machine"], "i-0123456789abcdef0")
        self.assertEqual(call["POOL_THIS"], "1")
        self.assertEqual(call["TMPDIR"], "<unset>")

    def test_speed_sh_writes_the_log(self):
        subject = "the subject " + "x" * 150
        kit = Kit(folder="koopa-rs-t1407", branch="work", subject=subject)
        self.addCleanup(kit.close)
        self.assertEqual(kit.log, os.path.join(kit.repo, ".claude", "ledger", "selfcheck", "T1407-logs", "speed.log"))
        p = kit.run(kit.repo, env={"STUB_OUT": "check BIG old 10,000 new 10,201 +2.01 % OVER\nSPEED: within 2 %, 12 rows",
                                   "STUB_ERR": "pool-run: hint", "STUB_SCCACHE": "1"})
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertTrue(os.path.exists(kit.log))
        self.assertFalse(os.path.exists(kit.log + ".new"))
        with open(kit.log, encoding="utf-8") as f:
            text = f.read()
        lines = text.splitlines()
        self.assertEqual(lines[0], f"== speed of {kit.tip} against {kit.base}")
        self.assertRegex(lines[1], r"^# \d{4}-\d{2}-\d{2} \d{2}:\d{2}, " + re.escape(subject[:120]) + "$")
        self.assertIn("check BIG old 10,000 new 10,201 +2.01 % OVER", text)
        self.assertIn("SPEED: within 2 %, 12 rows", text)
        self.assertIn("pool-run: sccache: Compile requests 1", text)
        self.assertIn("pool-run: hint", p.stderr)
        self.assertRegex(lines[-1], r"^# \d+ s with the wait for a place, exit 0$")
        # stdout shows the log without the sccache lines, then the place of the log.
        self.assertNotIn("pool-run: sccache", p.stdout)
        self.assertIn("SPEED: within 2 %, 12 rows", p.stdout)
        self.assertEqual(p.stdout.splitlines()[-1], f"log: {kit.log}")
        # A branch with the task number names the default log too.
        other = Kit(folder="work", branch="t1407")
        self.addCleanup(other.close)
        p = other.run(other.repo)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertTrue(os.path.exists(other.log))
        # SPEED_LOG overrides the place; its folder is made there.
        target = os.path.join(kit.root, "elsewhere", "speed.log")
        shutil.rmtree(os.path.join(kit.repo, ".claude"), ignore_errors=True)
        p = kit.run(kit.repo, env={"SPEED_LOG": target})
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertTrue(os.path.exists(target))
        self.assertFalse(os.path.exists(os.path.join(kit.repo, ".claude")))
        self.assertEqual(p.stdout.splitlines()[-1], f"log: {target}")
        # 1 when a row is OVER; 2 for not measured, no SPEED line, a status above 2, or a build which failed.
        for code, out, expected in (
                ("1", "SPEED: over the 2 % bound: check BIG +5.0 %", 1),
                ("2", "SPEED: not measured: check BIG", 2),
                ("0", "check BIG old 10,000 new 10,201", 2),
                ("75", "SPEED: within 2 %, 12 rows", 2),
                ("2", "SPEED: not measured, old (abc) does not build:", 2)):
            p = kit.run(kit.repo, env={"STUB_CODE": code, "STUB_OUT": out})
            self.assertEqual(p.returncode, expected, (code, out, p.stderr))
            with open(kit.log, encoding="utf-8") as f:
                self.assertIn(out.splitlines()[0], f.read())

    def test_speed_sh_stops_before_a_run(self):
        kit = Kit()
        self.addCleanup(kit.close)
        usage = "\n".join(usage_lines()) + "\n"
        self.assertEqual(len(usage_lines()), 12)

        def refusal(kit, stderr, *args, env=None):
            shutil.rmtree(os.path.join(kit.repo, ".claude"), ignore_errors=True)
            if os.path.exists(kit.calls):
                os.remove(kit.calls)
            p = kit.run(*args, env=env)
            self.assertEqual((p.returncode, p.stdout, p.stderr), (2, "", stderr), (args, p.stderr))
            self.assertEqual(kit.called(), [])
            self.assertFalse(os.path.exists(os.path.join(kit.repo, ".claude")))
            return p

        for args in ((), ("a", "b", "c")):
            refusal(kit, usage, *args)
        # A path which is not a folder inside a git worktree, before git status and before the log folder.
        outside = os.path.join(kit.root, "outside")
        os.mkdir(outside)
        guard = os.path.join(kit.root, "nolog", "speed.log")
        os.makedirs(os.path.join(kit.repo, "crates"), exist_ok=True)
        with open(os.path.join(kit.repo, "crates", "x.rs"), "w", encoding="utf-8") as f:
            f.write("x\n")
        for path in ("/no/such/path", outside):
            p = kit.run(path, env={"SPEED_LOG": guard})
            self.assertEqual((p.returncode, p.stdout, p.stderr), (2, "", f"speed: {path} is no worktree of git\n"))
            self.assertEqual(kit.called(), [])
            self.assertFalse(os.path.exists(os.path.dirname(guard)))
        # Uncommitted changes in the measured paths stop; elsewhere they do not.
        refusal(kit, "speed: the last commit is measured, and these are not in it: commit first\n?? crates/\n", kit.repo)
        os.remove(os.path.join(kit.repo, "crates", "x.rs"))
        with open(os.path.join(kit.repo, "Cargo.toml"), "w", encoding="utf-8") as f:
            f.write("x\n")
        refusal(kit, "speed: the last commit is measured, and these are not in it: commit first\n?? Cargo.toml\n", kit.repo)
        os.remove(os.path.join(kit.repo, "Cargo.toml"))
        # Base refusals: not a commit, not an ancestor, the tip itself.
        tip10 = kit.tip[:10]
        refusal(kit, f"speed: the base notacommit is no commit before {tip10}\n", kit.repo, "notacommit")
        kit.git("checkout", "-q", "-b", "other")
        other = kit.commit("c.txt", "other")
        kit.git("checkout", "-q", "t1407")
        refusal(kit, f"speed: the base {other} is no commit before {tip10}\n", kit.repo, other)
        refusal(kit, "speed: the base is the commit itself: name the one on which the work began\n", kit.repo, "HEAD")
        # No base can be found for HEAD: it is main itself.
        nobase = Kit(folder="koopa-rs-t1407", tip_on_main=True)
        self.addCleanup(nobase.close)
        refusal(nobase, f"speed: no base is known for {nobase.tip[:10]}: name it\n", nobase.repo)
        # No task number in the worktree name or branch, and no SPEED_LOG.
        notask = Kit(folder="work", branch="work")
        self.addCleanup(notask.close)
        refusal(notask, "speed: no task in the name of work: SPEED_LOG=<file>\n", notask.repo)
        # SPEED_LOG lets such a worktree write its log; docs/ outside the measured paths does not stop.
        target = os.path.join(notask.root, "myspeed.log")
        os.makedirs(os.path.join(notask.repo, "docs"), exist_ok=True)
        with open(os.path.join(notask.repo, "docs", "a.md"), "w", encoding="utf-8") as f:
            f.write("x\n")
        p = notask.run(notask.repo, env={"SPEED_LOG": target})
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertTrue(os.path.exists(target))
        # The root of a worktree and a subfolder inside it run in the root.
        os.makedirs(os.path.join(notask.repo, "sub"), exist_ok=True)
        for arg in (notask.repo, os.path.join(notask.repo, "sub")):
            before = len(notask.called())
            p = notask.run(arg, env={"SPEED_LOG": target})
            self.assertEqual(p.returncode, 0, p.stderr)
            self.assertEqual(len(notask.called()), before + 1)
            self.assertEqual(notask.called()[-1]["tree"], os.path.realpath(notask.repo))

    def test_a_failure_of_needed_is_not_a_missing_base(self):
        kit = Kit()
        self.addCleanup(kit.close)
        os.remove(os.path.join(kit.kit, "tests-for.tsv"))
        p = kit.run(kit.repo)
        self.assertEqual(p.returncode, 2)
        self.assertEqual(p.stdout, "")
        self.assertIn("FileNotFoundError", p.stderr)
        self.assertIn("tests-for.tsv", p.stderr)
        self.assertEqual(p.stderr.splitlines()[-1], "speed: not measured: speed.py --needed failed, status 1")
        self.assertNotIn("no base is known", p.stderr)
        self.assertEqual(kit.called(), [])
        self.assertFalse(os.path.exists(os.path.join(kit.repo, ".claude")))

    def test_the_measurement_is_cut_at_ten_minutes(self):
        kit = Kit()
        self.addCleanup(kit.close)
        p = kit.run(kit.repo)
        self.assertEqual(p.returncode, 0, p.stderr)
        command = kit.called()[0]["command"]
        self.assertEqual(command.count("timeout --kill-after=30 600 bash -c "), 1)
        self.assertIn(" timeout --kill-after=30 600 bash -c ", command)
        self.assertIn("trap clean EXIT", script_of(command))
        for code in ("124", "137"):
            shutil.rmtree(os.path.join(kit.repo, ".claude"), ignore_errors=True)
            if os.path.exists(kit.calls):
                os.remove(kit.calls)
            p = kit.run(kit.repo, env={"STUB_CODE": code, "STUB_OUT": "check BIG old 10,000 new 10,201 +2.01 % OVER"})
            self.assertEqual(p.returncode, 2)
            self.assertIn("speed: not measured: the measurement did not end within 600 s", p.stderr.splitlines())
            with open(kit.log, encoding="utf-8") as f:
                text = f.read()
            self.assertIn("check BIG old 10,000 new 10,201 +2.01 % OVER", text)
            self.assertNotIn("SPEED: ", text)
            self.assertRegex(text.splitlines()[-1], rf"^# \d+ s with the wait for a place, exit {code}$")
        # A cut wins over a SPEED line which was already printed.
        shutil.rmtree(os.path.join(kit.repo, ".claude"), ignore_errors=True)
        p = kit.run(kit.repo, env={"STUB_CODE": "124", "STUB_OUT": "SPEED: within 2 %, 12 rows"})
        self.assertEqual(p.returncode, 2)
        self.assertIn("speed: not measured: the measurement did not end within 600 s", p.stderr.splitlines())
        # Remedy: re-measure alone with SPEED_ROWS.
        p = kit.run(kit.repo, env={"SPEED_ROWS": "check", "STUB_OUT": "SPEED: within 2 %, 2 rows"})
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("ROWS=check ", kit.called()[-1]["command"])


if __name__ == "__main__":
    unittest.main()
