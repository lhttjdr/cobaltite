"""time311.py <old folder> <new folder>: each has cobaltite and libcobaltite_native.a. CPU seconds (user + system) of one process, the versions alternating
in each round, the order turned round from one round to the next, nothing beside it. Medians, and new against old."""
import os, re, resource, shutil, statistics, subprocess, sys, tempfile, time
V = {"310": sys.argv[1], "311": sys.argv[2]}; ROUNDS = int(sys.argv[3]) if len(sys.argv) > 3 else 9
ONLY = sys.argv[4] if len(sys.argv) > 4 else None  # java: the rows of Java alone, which the counts do not have
D = tempfile.mkdtemp(prefix="time311-"); CLANG = shutil.which("clang")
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
# As TURN of docs/using/other-results.md: the last element never gets a value, so bytes are not known all the time.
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
def cpu(cmd, cwd):
    a = resource.getrusage(resource.RUSAGE_CHILDREN)
    p = subprocess.run(cmd, cwd=cwd, stdin=subprocess.DEVNULL, capture_output=True)
    z = resource.getrusage(resource.RUSAGE_CHILDREN)
    return z.ru_utime + z.ru_stime - a.ru_utime - a.ru_stime, p
def made(name, text, way, n, v):
    d = f"{D}/{name}-{way}-{v}"; shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    open(f"{d}/{name}.cbl", "w").write(text.replace("@N@", str(n))); exe = V[v] + "/cobaltite"; o = ["--dialect", "MF", "--format", "FREE"]
    if way == "run": return [exe, "run", *o, f"{name}.cbl"], d
    make = [exe, "compile", *o, "--clang", CLANG, "--native-lib", V[v] + "/libcobaltite_native.a", "-o", "program", f"{name}.cbl"] if way == "compiled" else [exe, "java", "--classes", *o, "-o", "j", f"{name}.cbl"]
    p = subprocess.run(make, cwd=d, capture_output=True, text=True)
    if p.returncode: sys.exit(f"{name} {way} {v}: {p.stdout}{p.stderr}")
    if way == "compiled": return ["./program"], d
    main = next(f[:-6] for f in os.listdir(d + "/j") if f.lower() == name.lower() + ".class")
    return ["java", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", "j", main], d
over = []
def measure(title, cmds, again=True):
    t, out = {v: [] for v in V}, {}
    for v in V: cpu(*cmds[v])                                # one round which does not count
    for r in range(ROUNDS):
        for v in (list(V) if r % 2 == 0 else list(V)[::-1]):
            s, p = cpu(*cmds[v]); t[v].append(s); out.setdefault(v, set()).add((p.returncode, p.stdout[:200]))
    m = {v: statistics.median(t[v]) for v in V}
    print(f"{title}: 310 {m['310']:.3f} s, 311 {m['311']:.3f} s, {100 * (m['311'] / m['310'] - 1):+.1f} %", flush=True)
    for v in V: print(f"    {v}: " + " ".join(f"{x:.3f}" for x in t[v]) + f"   {sorted(out[v]) if title[0] != 'c' else [c for c, _ in out[v]]}", flush=True)
    if out["310"] != out["311"]: print("    DIFFERENT RESULTS"); over.append(title + ": different results")
    if m["311"] > 1.05 * m["310"]:  # one look more, so that a hiccup of the machine is no finding; the second counts
        if again: print("    over 5 %: once more"); measure(title, cmds, False)
        else: print("    OVER 5 %"); over.append(title)
print("load", os.getloadavg(), "clang", CLANG, "rounds", ROUNDS, flush=True)
if not ONLY: measure("check big.cbl (45,505 lines)", {v: ([V[v] + "/cobaltite", "check", D + "/big.cbl", "--dialect", "MF"], D) for v in V})
os.makedirs(D + "/project"); shutil.copy(D + "/big.cbl", D + "/project/big.cbl")
open(D + "/project/cobaltite.toml", "w").write('[project]\nname = "p"\nsources = ["."]\n\n[source]\nformat = "fixed"\ndialect = "mf"\n')
if not ONLY: measure("analyze big.cbl", {v: ([V[v] + "/cobaltite", "analyze", "--project", D + "/project", "--compress", "none", "-o", f"{D}/graph-{v}"], D) for v in V})
for name, text in (("PLAIN", PLAIN), ("NEWMEM", NEW)):
    for way in ("run", "compiled", "java"):
        if ONLY and way != ONLY: continue
        n = 20
        while True:                                          # so many rounds that the old version needs about 3 s
            s, p = cpu(*made(name, text, way, n, "310"))
            if p.returncode: sys.exit(f"{name} {way}: {p.stdout.decode()} {p.stderr.decode()}")
            if s > 2.5 or n >= 80_000_000: break
            n = int(n * min(20, max(1.5, 3.2 / max(s, 0.01))))
        measure(f"{name} {way}, {n * 100:,} rounds", {v: made(name, text, way, n, v) for v in V})
print("load", os.getloadavg()); shutil.rmtree(D)
print("CLOCK:", "within the bound" if not over else "RED: " + "; ".join(over)); sys.exit(1 if over else 0)
