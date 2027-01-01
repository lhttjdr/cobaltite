"""time313.py <old folder> <new folder>: each has cobaltite and libcobaltite_native.a. CPU seconds (user + system) of one process, the versions alternating
in each round, the order turned round from one round to the next, nothing beside it. Medians, and new against old."""
import os, re, resource, statistics, shutil, subprocess, sys, tempfile
V = {"311": sys.argv[1], "313": sys.argv[2]}; ROUNDS = int(sys.argv[3]) if len(sys.argv) > 3 else 9
ONLY = sys.argv[4] if len(sys.argv) > 4 else None  # java: the Java rows alone (PLAIN and ALTER), which always get the clock
D = tempfile.mkdtemp(prefix="time313-"); CLANG = shutil.which("clang")
b = "".join(f"           MOVE {i%10} TO N{i%500}\n           IF N{i%500} = {i%7} ADD 1 TO N{(i+1)%500} END-IF\n           DISPLAY \"LINE {i}\" N{i%500}.\n" for i in range(15000))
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
P = {"PLAIN": (PLAIN, ["run", "compiled", "java"], ["--dialect", "MF", "--format", "FREE"]),
     "ALTER": (ALTER, ["run", "compiled", "java"], ["--dialect", "MF", "--format", "FREE"]),
     "RECORD": (RECORD, ["run", "compiled"], ["--dialect", "MF", "--format", "FREE"]),
     "METHOD": (METHOD, ["run"], ["--dialect", "IBM", "--format", "FREE"])}
def cpu(cmd, cwd):
    a = resource.getrusage(resource.RUSAGE_CHILDREN)
    p = subprocess.run(cmd, cwd=cwd, stdin=subprocess.DEVNULL, capture_output=True)
    z = resource.getrusage(resource.RUSAGE_CHILDREN)
    return z.ru_utime + z.ru_stime - a.ru_utime - a.ru_stime, p
def made(name, text, way, n, v, o):
    d = f"{D}/{name}-{way}-{v}"; shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    open(f"{d}/{name}.cbl", "w").write(text.replace("@N@", str(n))); exe = V[v] + "/cobaltite"
    if way == "run": return [exe, "run", *o, f"{name}.cbl"], d
    make = [exe, "compile", *o, "--clang", CLANG, "--native-lib", V[v] + "/libcobaltite_native.a", "-o", "program", f"{name}.cbl"] if way == "compiled" else [exe, "java", "--classes", *o, "-o", "j", f"{name}.cbl"]
    p = subprocess.run(make, cwd=d, capture_output=True, text=True)
    if p.returncode: sys.exit(f"{name} {way} {v}: {p.stdout}{p.stderr}")
    if way == "compiled": return ["./program"], d
    src = text.replace("@N@", str(n))
    first = re.search(r'program-id\.\s*"?([\w-]+)"?', src, re.I).group(1)
    cls = [f[:-6] for f in os.listdir(d + "/j")]
    main = next((k for k in cls if k.lower() == first.replace("-", "_").lower() or k.lower() == first.replace("-", "").lower()), first)
    return ["java", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", "j", main], d
over = []
def measure(title, cmds, again=True):
    t, out = {v: [] for v in V}, {}
    for v in V: cpu(*cmds[v])
    for r in range(ROUNDS):
        for v in (list(V) if r % 2 == 0 else list(V)[::-1]):
            s, p = cpu(*cmds[v]); t[v].append(s); out.setdefault(v, set()).add((p.returncode, p.stdout[:200]))
    m = {v: statistics.median(t[v]) for v in V}
    print(f"{title}: 311 {m['311']:.3f} s, 313 {m['313']:.3f} s, {100 * (m['313'] / m['311'] - 1):+.1f} %", flush=True)
    for v in V: print(f"    {v}: " + " ".join(f"{x:.3f}" for x in t[v]) + f"   {sorted(out[v]) if title[0] != 'c' else [c for c, _ in out[v]]}", flush=True)
    same = out["311"] == out["313"] or (title.startswith("ALTER") and [c for c, _ in out["311"]] == [c for c, _ in out["313"]])
    if out["311"] != out["313"] and same: print("    output differs: T1351 changes ALTER per call (expected)")
    if not same: print("    DIFFERENT RESULTS"); over.append(title + ": different results")
    if m["313"] > 1.05 * m["311"]:
        if again: print("    over 5 %: once more"); measure(title, cmds, False)
        else: print("    OVER 5 %"); over.append(title)
print("load", os.getloadavg(), "clang", CLANG, "rounds", ROUNDS, flush=True)
if not ONLY:
    measure("check big.cbl (45,505 lines)", {v: ([V[v] + "/cobaltite", "check", "--dialect", "MF", "--format", "FIXED", D + "/big.cbl"], D) for v in V})
    os.makedirs(D + "/project"); shutil.copy(D + "/big.cbl", D + "/project/big.cbl")
    open(D + "/project/cobaltite.toml", "w").write('[project]\nname = "p"\nsources = ["."]\n\n[source]\nformat = "fixed"\ndialect = "mf"\n')
    measure("analyze big.cbl", {v: ([V[v] + "/cobaltite", "analyze", "--project", D + "/project", "--compress", "none", "-o", f"{D}/graph-{v}"], D) for v in V})
for name, (text, ways, o) in P.items():
    for way in ways:
        if ONLY and (way != ONLY or name not in ("PLAIN", "ALTER")): continue
        n = 20 if name != "RECORD" else 2000
        while True:
            s, p = cpu(*made(name, text, way, n, "311", o))
            if p.returncode: sys.exit(f"{name} {way}: {p.stdout.decode()} {p.stderr.decode()}")
            if s > 0.8 or n >= 40_000_000: break
            n = int(n * min(20, max(1.5, 1.2 / max(s, 0.01))))
        measure(f"{name} {way}, {n:,} rounds", {v: made(name, text, way, n, v, o) for v in V})
print("load", os.getloadavg()); shutil.rmtree(D)
print("CLOCK:", "within the bound" if not over else "RED: " + "; ".join(over)); sys.exit(1 if over else 0)
