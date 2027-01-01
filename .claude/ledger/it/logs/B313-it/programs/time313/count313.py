"""count313.py <old folder> <new folder> [names]: each has cobaltite and libcobaltite_native.a of one build, at paths of one length.
The instructions of one process, by valgrind --tool=callgrind: the same number each time, whatever runs beside it. Bound: 2 % more (ours).
Prints OVER for a row beyond it, and SMALLER below -2 %; ends with 1 for an OVER, for another output of the two, and for a row which was not measured."""
import os, re, shutil, subprocess, sys, tempfile
V = {"311": os.path.abspath(sys.argv[1]), "313": os.path.abspath(sys.argv[2])}; ONLY = sys.argv[3:]; D = tempfile.mkdtemp(prefix="count313-")
VG = os.path.expanduser("~/vg/usr/bin/valgrind"); VG = VG if os.access(VG, os.X_OK) else shutil.which("valgrind"); CLANG = shutil.which("clang")
if not VG: sys.exit("no valgrind on this machine: nothing was measured")
if "/vg/" in VG: os.environ["VALGRIND_LIB"] = os.path.expanduser("~/vg/usr/libexec/valgrind")  # only for that one: the one of the system has its own
b = "".join(f"           MOVE {i%10} TO N{i%500}\n           IF N{i%500} = {i%7} ADD 1 TO N{(i+1)%500} END-IF\n           DISPLAY \"LINE {i}\" N{i%500}.\n" for i in range(2500))
w = "".join(f"       01 N{i} PIC 9.\n" for i in range(500))
open(D + "/big.cbl", "w").write("       PROGRAM-ID. BIG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n" + w + "       PROCEDURE DIVISION.\n" + b + "           STOP RUN.\n")
PLAIN = """identification division.
program-id. PLAIN.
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
NEW = """identification division.
program-id. NEWMEM.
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
# T1228, T1232: a file whose records are shorter than its area, a statement which keeps the marks, and a CALL with a part of the record
SHORTS = """identification division.
program-id. SHORTS.
environment division.
input-output section.
file-control.
    select f assign to 'f.dat'.
data division.
file section.
fd f record varying from 3 to 12 depending on l.
01 r.
   05 k pic x(3).
   05 n pic x(9).
working-storage section.
01 l pic 99.
01 i pic 9(9) comp-5.
01 s pic 9(9) comp-5 value 0.
01 w pic x(3).
procedure division.
open output f
perform varying i from 1 by 1 until i > @N@
  move 'ABC123456789' to r
  move 3 to l
  write r
end-perform
close f
open input f
perform varying i from 1 by 1 until i > @N@
  read f
  call 'SUBKEY' using k
  move k to w
  add l to s
end-perform
close f
display s ' ' w
goback.
end program SHORTS.
identification division.
program-id. SUBKEY.
data division.
linkage section.
01 a pic x(3).
procedure division using a.
goback.
end program SUBKEY.
"""
# T1339: functions which only compute, beside operands and each other
FUNCS = """identification division.
function-id. ADDUP.
data division.
linkage section.
01 a pic 9(4).
01 b pic 9(4).
01 r pic 9(5).
procedure division using a b returning r.
    compute r = a + b.
    goback.
end function ADDUP.
identification division.
program-id. FUNCS.
environment division.
configuration section.
repository.
    function ADDUP.
data division.
working-storage section.
01 x pic 9(4) value 12.
01 y pic 9(4) value 30.
01 z pic 9(9) value 0.
01 i pic 9(9) comp-5.
procedure division.
perform varying i from 1 by 1 until i > @N@
  compute z = addup (x y)
  if addup (y x) = 42 add 1 to z end-if
end-perform
display z
goback.
end program FUNCS.
"""
MF, IBM = ["--dialect", "MF", "--format", "FREE"], ["--dialect", "IBM", "--format", "FREE"]
ALTER = """identification division.
program-id. M.
data division.
working-storage section.
01 i pic 9(9) comp-5.
procedure division.
perform varying i from 1 by 1 until i > @N@
  call "R"
end-perform
stop run.
end program M.
identification division.
program-id. R.
data division.
working-storage section.
01 d pic 9 value 0.
local-storage section.
01 n pic 9 value 0.
procedure division.
s0 section 0.
a1.
if d >= 3 move 0 to d end-if
add 1 to d move d to n
perform j thru px if n = 1 or n > 3 alter j to proceed to p2
else if n = 2 alter j to proceed to p3 end-if end-if
if n < 3 call "R" end-if
perform j thru px
goback.
j.
go to p1.
p1.
display n " P1" go to px.
p2.
display n " P2" go to px.
p3.
display n " P3".
px.
exit.
end program R.
"""
RECORD = """identification division.
program-id. REC.
environment division.
input-output section.
file-control.
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd f record contains kk.
    01 r pic x(4).
working-storage section.
78 kk value 4.
01 i pic 9(9) comp-5.
01 s pic 9(9) comp-5 value 0.
procedure division.
open output f
perform varying i from 1 by 1 until i > @N@
  move "ABCD" to r
  write r
  add 1 to s
end-perform
close f
display s
goback.
end program REC.
"""
METHOD = """identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
data division.
working-storage section.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
01 f pic s9(9) binary value 1.
01 i pic 9(9) comp-5.
procedure division.
invoke K new returning o
perform varying i from 1 by 1 until i > @N@
  invoke o "m1" using by value v f
end-perform
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 z pic s9(9) binary value 55.
01 w pic s9(9) binary value 42.
linkage section.
01 a pic s9(9) binary.
01 f pic s9(9) binary.
procedure division using by value a f.
if f = 1 set address of a to address of w end-if
if a = 0 display "zero" end-if
add 0 to z
goback.
end method "m1".
end object.
end class K.
"""
P = {"PLAIN": (PLAIN, 300, MF), "ALTER": (ALTER, 40, MF), "RECORD": (RECORD, 3000, MF), "METHOD": (METHOD, 40, IBM)}
ROWS = [("check", None), ("analyze", None)] + [(w, n) for n in P for w in (("run",) if n == "METHOD" else ("run", "compiled"))]
def one(way, name, v):
    d = f"{D}/{way}-{name}-{v}"; os.makedirs(d); exe = V[v] + "/cobaltite"
    if way in ("check", "analyze"):
        shutil.copy(D + "/big.cbl", d + "/big.cbl"); cmd = [exe, "check", "--dialect", "MF", "--format", "FIXED", "big.cbl"]
        if way == "analyze": os.makedirs(d + "/src"); shutil.move(d + "/big.cbl", d + "/src/big.cbl"); open(d + "/cobaltite.toml", "w").write('[project]\nname = "p"\nsources = ["src"]\n[source]\nformat = "fixed"\ndialect = "mf"\n'); cmd = [exe, "analyze", "--compress", "none", "--project", ".", "-o", "out"]
    else:
        text, n, o = P[name]; open(d + "/p.cbl", "w").write(text.replace("@N@", str(n))); cmd = [exe, "run", *o, "p.cbl"]
        if way == "compiled":
            p = subprocess.run([exe, "compile", *o, "--clang", CLANG, "--native-lib", V[v] + "/libcobaltite_native.a", "-o", "program", "p.cbl"], cwd=d, capture_output=True, text=True)
            if p.returncode: return None, p.stderr[-300:]
            cmd = ["./program"]
    p = subprocess.run([VG, "--tool=callgrind", "--callgrind-out-file=/dev/null", *cmd], cwd=d, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    m = re.search(r"Collected : (\d+)", p.stderr)
    if not m: return None, p.stderr[-400:]
    return (int(m[1])), (p.returncode, p.stdout.replace(d, "")[-200:] if way not in ("analyze",) else "")
red = more = 0  # red: not measured, or another output; more: over 2 %, which the clock decides
for way, name in ROWS:
    if ONLY and way not in ONLY and name not in ONLY: continue
    (a, x), (b, y) = one(way, name or "big", "311"), one(way, name or "big", "313"); title = f"{way} {name or 'big.cbl'}"
    if not a or not b: print(f"{title}: NOT MEASURED {x!r} {y!r}"); red += 1; continue
    p = 100 * (b / a - 1); word = "OVER" if p > 2 else "SMALLER" if p < -2 else "equal"
    print(f"{title}: 311 {a:,}, 313 {b:,}, {p:+.2f} % {word}" + ("" if x == y else f"  ANOTHER OUTPUT {x!r} {y!r}"), flush=True); red += x != y; more += p > 2
shutil.rmtree(D); print("COUNTS:", f"RED: {red} not measured or with another output" if red else f"{more} over 2 %: the clock decides" if more else "within the bound"); sys.exit(1 if red else 2 if more else 0)
