#!/usr/bin/env python3
"""speed.py --bound                              checks SPEED_BOUND: a finite number >= 0, unset or empty is 2
speed.py --needed <commit or branch> [<base>]   does this change need a measurement, and the base it is measured against
speed.py --log <speed.log> <commit or branch>   does this log stand for it: of a commit behind which nothing of these paths changed
speed.py <old folder> <new folder> [<rows>]     the measurement itself; speed.sh runs it on a machine of the pool

What makes a program slow is found in the task which brings it, by counting instructions: valgrind tells the same number each time, whatever runs
beside it. Each folder has cobaltite and libcobaltite_native.a of one build, made at paths of one length. Rows: check and analyze of large
sources, and loops with run, compiled and Java. A row of more than 2 % is OVER for a task, and 5 % for a delivery
(SPEED_BOUND=5; ours, no page); a bound is a finite number >= 0, compared exactly from its text (Fraction). Java runs without its compilers (-Xint), so its count is that of the code
which was written and not of what the JVM makes of it. The remote run is cut at 600 s. Without valgrind nothing is measured (exit 2).

The paths which need it are in the line `=speed` of tests-for.tsv: beginnings, and with `-` names of parts which no row reaches.
"""
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
BOUND = Fraction(2)


class Refused(Exception):
    """speed.py refuses before measuring: the message on stderr, exit status 2."""


def number(text):
    """A textual bound: its exact value (Fraction of the text) when float(text) is finite and at least 0, else None."""
    try:
        value = float(text)
    except (TypeError, ValueError):
        return None
    if not (math.isfinite(value) and value >= 0):
        return None
    try:
        return Fraction(text)
    except ValueError:
        return Fraction(value)


def bound():
    """The bound in percent: 2 for a task; a delivery sets SPEED_BOUND=5. Not a finite number >= 0: Refused."""
    text = os.environ.get("SPEED_BOUND", "")
    if not text:
        return BOUND
    limit = number(text)
    if limit is None:
        raise Refused(f"SPEED: not measured, SPEED_BOUND {text} is no finite number >= 0")
    return limit


def git(*args):
    r = subprocess.run(["git", *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    return r.stdout.strip() if r.returncode == 0 else None


# ---- which change needs it ----

def line_of(table):
    for line in table.replace("\r", "").split("\n"):
        if line.startswith("=speed\t"):
            words = line.split("\t", 1)[1].split()
            return [w for w in words if not w.startswith("-")], [w[1:] for w in words if w.startswith("-")]
    return [], []


def touched(files, table):
    """Those of the files whose change can make check, analyze, run, compiled or Java slower."""
    beginnings, without = line_of(table)

    def is_one(path):
        begin = next((b for b in beginnings if path.startswith(b)), None)
        name = path[len(begin):].lower().removeprefix("cobol") if begin else ""
        return begin is not None and not any(name.startswith(w) for w in without)
    return [f for f in files if is_one(f)]


def base_of(tip):
    """Where the work began: the nearest commit which main or a delivery (batch310) had before it."""
    tip = git("rev-parse", "--verify", "-q", f"{tip}^{{commit}}")
    names = (git("for-each-ref", "--format=%(refname:short)", "refs/heads/main", "refs/heads/batch*") or "").split()
    names = [n for n in names if re.fullmatch(r"main|batch\d+", n)]
    found = []
    for name in names if tip else []:
        at = git("merge-base", name, tip)
        if at and at != tip:
            found.append((int(git("rev-list", "--count", f"{at}..{tip}")), at))
    return min(found)[1] if found else None


def changed(base, tip, table):
    return touched((git("diff", "--name-only", "--no-renames", base, tip) or "").split("\n"), table)


def needed(tip, base=None):
    with open(os.path.join(HERE, "tests-for.tsv"), encoding="utf-8") as f:
        table = f.read()
    base = git("rev-parse", "--verify", "-q", f"{base}^{{commit}}") if base else base_of(tip)
    return base, changed(base, tip, table) if base else []


def log_says(path, tip):
    """None when the log stands for this commit; else why not."""
    if not os.path.exists(path):
        return f"{path} is missing"
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read()
    head = re.search(r"^== speed of (\w+) against (\w+)", text, re.M)
    end = re.search(r"^SPEED: (.*)$", text, re.M)
    if not head or not end:
        return f"{path} has no result: the measurement did not come to its end"
    if git("cat-file", "-e", f"{head[1]}^{{commit}}") is None:
        return f"{path} is of {head[1][:10]}, and the commit is not known changed since"
    if git("cat-file", "-e", f"{tip}^{{commit}}") is None:
        return f"{path}: the commit {tip} is not known"
    with open(os.path.join(HERE, "tests-for.tsv"), encoding="utf-8") as f:
        later = changed(head[1], tip, f.read())
    if later:
        return f"{path} is of {head[1][:10]}, and {later[0]} changed since"
    result = re.fullmatch(r"within (\S+) %, (\d+) rows", end[1])
    if not result or number(result[1]) is None or int(result[2]) < 1:
        return f"{path}: {end[1]}"
    return None


# ---- the measurement ----

def big(n):
    """A long program with 500 names: what check costs for each use of a name."""
    return ("       PROGRAM-ID. BIG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n" + "".join(f"       01 N{i} PIC 9.\n" for i in range(500))
            + "       PROCEDURE DIVISION.\n" + "".join(
                f"           MOVE {i % 10} TO N{i % 500}\n           IF N{i % 500} = {i % 7} ADD 1 TO N{(i + 1) % 500} END-IF\n           DISPLAY \"LINE {i}\" N{i % 500}.\n"
                for i in range(n)) + "           STOP RUN.\n")


def mixed(n):
    """Many kinds of statements, groups, tables and paragraphs: what check costs besides simple names."""
    data = "".join(f"""       01 G{i}.
          05 A{i} PIC X(10).
          05 R{i} REDEFINES A{i} PIC 9(10).
          05 B{i} PIC S9(5)V99 COMP-3.
          05 C{i} PIC 9(4) COMP.
          05 T{i} OCCURS 5.
             10 K{i} PIC 9(3).
             10 L{i} PIC X(5).
""" for i in range(n))
    code = "".join(f"""       P{i}.
           MOVE "ABC" TO A{i}
           MOVE {i % 5 + 1} TO C{i}
           COMPUTE B{i} ROUNDED = C{i} * 2 + 1
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 5
             MOVE IX TO K{i}(IX)
             MOVE A{i}(2:3) TO L{i}(IX)
           END-PERFORM
           EVALUATE TRUE
             WHEN C{i} > 3 AND A{i} NOT = SPACES
               ADD C{i} TO TOTAL
             WHEN OTHER
               SUBTRACT 1 FROM TOTAL
           END-EVALUATE
           STRING A{i} DELIMITED BY SPACE "X" DELIMITED BY SIZE
             INTO LINE1
           INSPECT LINE1 REPLACING ALL "A" BY "B"
           IF B{i} NUMERIC MOVE G{i} TO LINE1 ELSE INITIALIZE G{i} END-IF
           PERFORM P{(i + 1) % n if i + 1 < n else 0}-X.
       P{i}-X.
           DISPLAY LINE1(1:10) K{i}(C{i}).
""" for i in range(n))
    return f"""       IDENTIFICATION DIVISION.
       PROGRAM-ID. MIXED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 IX PIC 9(4) COMP.
       01 TOTAL PIC S9(9) COMP VALUE 0.
       01 LINE1 PIC X(80).
{data}       PROCEDURE DIVISION.
{code}           STOP RUN.
"""


MOVES = """identification division.
program-id. MOVES.
data division.
working-storage section.
01 n pic 9(9) comp-5.
01 i pic 9(4) comp-5.
01 s pic 9(9) comp-5 value 0.
01 a-table.
   02 a pic x(8) occurs 100.
01 b-table.
   02 b pic x(8) occurs 100.
01 d pic 9(5) value 0.
01 e pic 9(5)v99 comp-3 value 0.
procedure division.
move all "abcdefgh" to a-table
perform varying n from 1 by 1 until n > @N@
  perform varying i from 1 by 1 until i > 100
    move a(i) to b(i)
    move i to d
    move d to e
    move b(i)(1:4) to a(i)(5:4)
    add i to s
  end-perform
end-perform
display s " " b(100) " " e
goback.
"""
# Bytes which are not known all the time: the last element never gets a value.
MEMORY = """identification division.
program-id. MEMORY.
data division.
working-storage section.
01 p pointer.
01 rc pic 9(9) comp-5.
01 n pic 9(9) comp-5.
01 i pic 9(4) comp-5.
01 s pic 9(9) comp-5 value 0.
01 b-table.
   02 b pic 9(4) comp-5 occurs 101 value 0.
01 d pic 9(5) value 0.
linkage section.
01 t.
   02 tn pic 9(4) comp-5 occurs 101.
procedure division.
call "CBL_ALLOC_MEM" using p by value 202 0 returning rc
set address of t to p
perform varying n from 1 by 1 until n > @N@
  perform varying i from 1 by 1 until i > 100
    move i to tn(i)
    move tn(i) to b(i)
    move b(i) to d
    move d to tn(i)
    add i to s
  end-perform
end-perform
display s " " b(100) " " d
goback.
"""
# Arithmetic, conditions, strings, a table which is searched, a paragraph, and a program which is called.
WORK = """identification division.
program-id. WORK.
data division.
working-storage section.
01 n pic 9(9) comp-5.
01 a pic s9(7)v99 comp-3 value 1.25.
01 b pic s9(7)v99 value 3.5.
01 c pic s9(9)v99 comp-3 value 0.
01 line-a pic x(40).
01 k pic 99.
01 codes value "AABBCCDDEEFFGGHHIIJJ".
   02 code-of occurs 10 indexed by x.
      03 key-of pic xx.
01 found-at pic 99 value 0.
procedure division.
main-part.
  perform one-round varying n from 1 by 1 until n > @N@
  display c " " line-a " " found-at
  goback.
one-round.
  compute c rounded = (a * b + n) / 7
  if c > 100 and a not = b or line-a = spaces
    subtract 1 from a
  else
    add 0.5 to a
  end-if
  move spaces to line-a
  string "item " delimited by size key-of(3) delimited by space into line-a
  inspect line-a replacing all "C" by "D"
  set x to 1
  search code-of at end move 0 to found-at
    when key-of(x) = "HH" set found-at to x
  end-search
  evaluate found-at when 8 move 1 to k when other move 2 to k end-evaluate
  call "ADDS" using k found-at.
end program WORK.
identification division.
program-id. ADDS.
data division.
linkage section.
01 k pic 99.
01 f pic 99.
procedure division using k f.
  add k to f
  goback.
end program ADDS.
"""
# The rounds of each, and those with Java, which needs more instructions for one.
LOOPS = {"MOVES": (MOVES, 150, 150), "MEMORY": (MEMORY, 150, 30), "WORK": (WORK, 2000, 2000)}
OPTIONS = ["--dialect", "MF", "--format", "FREE"]


def functions_of(annotated):
    """Of what callgrind_annotate prints: function -> instructions. A name has the hash of its build behind it, which both versions differ in."""
    out = {}
    for line in annotated.split("\n"):
        if m := re.match(r" *([\d,]+) \( *[\d.]+%\) +\S*?:(.+?)(?: \[[^\]]*\])?$", line):
            name = re.sub(r"::h[0-9a-f]{16}|'\d+$", "", m[2]).strip()
            out[name] = out.get(name, 0) + int(m[1].replace(",", ""))
    return out


def grown(old, new, most=10):
    """The functions which take most of what is more."""
    more = sorted(((new.get(f, 0) - old.get(f, 0), f) for f in {*old, *new}), reverse=True)
    return [(n, f) for n, f in more[:most] if n > 0]


class Measured:
    def __init__(self, old, new):
        self.of = {"old": os.path.abspath(old), "new": os.path.abspath(new)}
        own = os.path.expanduser("~/vg/usr")
        self.valgrind = shutil.which("valgrind") or (f"{own}/bin/valgrind" if os.access(f"{own}/bin/valgrind", os.X_OK) else None)
        if not self.valgrind:
            raise Refused("SPEED: not measured, there is no valgrind on this machine")
        self.environment = dict(os.environ, **({"VALGRIND_LIB": f"{own}/libexec/valgrind"} if self.valgrind.startswith(own) else {}))
        self.folder = tempfile.mkdtemp(prefix="speed-")

    def command(self, way, name, which, d):
        """What is measured, in a folder with its files; or the words of what failed before it."""
        exe, clang = self.of[which] + "/cobaltite", shutil.which("clang")

        def write(path, text):
            os.makedirs(os.path.dirname(f"{d}/{path}"), exist_ok=True)
            with open(f"{d}/{path}", "w", encoding="utf-8") as f:
                f.write(text)
        fixed = {"BIG": big, "MIXED": mixed}
        if way == "check":
            write("p.cbl", fixed[name]({"BIG": 1200, "MIXED": 60}[name]))
            return [exe, "check", "--dialect", "MF", "--format", "FIXED", "p.cbl"]
        if way == "analyze":
            write("src/big.cbl", big(300)), write("src/mixed.cbl", mixed(25))
            write("cobaltite.toml", '[project]\nname = "p"\nsources = ["src"]\n[source]\nformat = "fixed"\ndialect = "mf"\n')
            return [exe, "analyze", "--compress", "none", "--project", ".", "-o", "out"]
        text, rounds, with_java = LOOPS[name]
        write("p.cbl", text.replace("@N@", str(with_java if way == "java" else rounds)))
        if way == "run":
            return [exe, "run", *OPTIONS, "p.cbl"]
        make = {"compiled": [exe, "compile", *OPTIONS, "--clang", clang or "clang", "--native-lib", self.of[which] + "/libcobaltite_native.a", "-o", "program", "p.cbl"],
                "java": [exe, "java", "--classes", *OPTIONS, "-o", "j", "p.cbl"]}[way]
        p = subprocess.run(make, cwd=d, capture_output=True, text=True)
        if p.returncode:
            return (p.stdout + p.stderr)[-300:]
        if way == "compiled":
            return ["./program"]
        main = next(f[:-6] for f in os.listdir(d + "/j") if f.lower() == name.lower() + ".class")
        return ["java", "-Xint", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-Xshare:auto", "-cp", "j", main]

    def one(self, way, name, which, profile="/dev/null"):
        """(instructions or None, exit code and output or what failed). `profile`: where the count of each function goes."""
        d = f"{self.folder}/{which}/{way}-{name}"
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
        command = self.command(way, name, which, d)
        if isinstance(command, str):
            return None, command
        options = ["--tool=callgrind", f"--callgrind-out-file={profile}"] + (["--smc-check=all-non-file"] if way == "java" else [])
        p = subprocess.run([self.valgrind, *options, *command], cwd=d, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace", env=self.environment)
        count = re.search(r"Collected : (\d+)", p.stderr)
        return (int(count[1]), (p.returncode, p.stdout.replace(d, ""))) if count else (None, p.stderr[-300:])

    def functions(self, way, name, which):
        """Function -> its own instructions. Java has none: the program is data of the JVM."""
        profile = f"{self.folder}/{which}.profile"
        self.one(way, name, which, profile)
        tool = os.path.join(os.path.dirname(self.valgrind), "callgrind_annotate")
        p = subprocess.run([tool, "--threshold=100", profile], capture_output=True, text=True, errors="replace", env=self.environment)
        return functions_of(p.stdout)

    def rows(self):
        return [("check", "BIG"), ("check", "MIXED"), ("analyze", "both")] + [(way, name) for name in LOOPS for way in ("run", "compiled", "java")]

    def told(self, only=()):
        try:
            limit = bound()
        except Refused:
            shutil.rmtree(self.folder, ignore_errors=True)
            raise
        rows = [r for r in self.rows() if not only or set(only) & set(r)]
        if not rows:
            shutil.rmtree(self.folder, ignore_errors=True)
            return f"not measured: no row matches {' '.join(only)}", 2
        over, missing = [], []
        with ThreadPoolExecutor(max(2, (os.cpu_count() or 4) // 3)) as pool:
            jobs = {(*r, w): pool.submit(self.one, *r, w) for r in rows for w in self.of}
            for way, name in rows:
                (a, x), (b, y) = (jobs[way, name, w].result() for w in ("old", "new"))
                title = f"{way} {name}"
                if b is None:
                    missing.append(title)
                    print(f"{title:18} NOT MEASURED: {y}", flush=True)
                    continue
                if a is None:
                    print(f"{title:18} new {b:>15,}   the base does not do it: {x!r}", flush=True)
                    continue
                percent = 100 * (b / a - 1)
                more = 100 * (b - a)
                word = "OVER" if more > limit * a else "less" if more < -(limit * a) else ""
                if word == "OVER":
                    over.append(f"{title} {percent:+.1f} %")
                print(f"{title:18} old {a:>15,}  new {b:>15,}  {percent:+6.2f} %  {word}{'' if x == y else '  (another output)'}".rstrip(), flush=True)
        for way, name in [r for r in rows if r[0] != "java" and any(o.startswith(f"{r[0]} {r[1]} ") for o in over)][:3]:
            with ThreadPoolExecutor(2) as pool:
                old, new = pool.map(lambda w: self.functions(way, name, w), self.of)
            print(f"where {way} {name} has them, in millions of its own, old and new:")
            for more, function in grown(old, new):
                print(f"  {more / 1e6:+9.1f}  {old.get(function, 0) / 1e6:9.1f} {new.get(function, 0) / 1e6:9.1f}  {function}", flush=True)
        shutil.rmtree(self.folder, ignore_errors=True)
        if missing:
            return f"not measured: {', '.join(missing)}", 2
        return (f"over the {limit:g} % bound: {', '.join(over)}", 1) if over else (f"within {limit:g} %, {len(rows)} rows", 0)


def main(args):
    if args[:1] == ["--bound"] and len(args) == 1:
        try:
            bound()
        except Refused as why:
            print(why, file=sys.stderr)
            return 2
        return 0
    if args[:1] == ["--needed"] and len(args) in (2, 3):
        base, files = needed(*args[1:])
        if not base:
            print(f"speed.py: no base is known for {args[1]}: name it", file=sys.stderr)
            return 2
        print(base, *files, sep="\n")
        return 0
    if args[:1] == ["--log"] and len(args) == 3:
        why = log_says(*args[1:])
        print(why or "the log stands for it")
        return bool(why)
    if len(args) < 2 or args[0].startswith("-"):
        sys.exit(__doc__)
    begun = time.time()
    try:
        words, code = Measured(*args[:2]).told(args[2:])
    except Refused as why:
        print(why, file=sys.stderr)
        return 2
    print(f"measured in {time.time() - begun:.0f} s")
    print(f"SPEED: {words}")
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
