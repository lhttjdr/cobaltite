#!/usr/bin/env python3
"""Today's probes for the T1461 design (slice 1) with the existing target/debug/cobaltite (Dec 31 21:52, main before the change).
Writes selfcheck/T1461-logs/design-probes.log. The change is not in the binary: run/compiled/Java show the state before it."""
import os, subprocess, shutil, sys

BIN = "/home/demo/Workspaces/koopa-rs/target/debug/cobaltite"
ROOT = "/tmp/T1461-2/progs"
LOG = "/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1461-logs/design-probes.log"

PROGS = {
"f29": "01 n pic 9(38).\nprocedure division.\ncompute n = function factorial(29)\ndisplay n\n",
"f30": "01 n pic 9(38).\nprocedure division.\ncompute n = function factorial(30)\ndisplay n\n",
"f31": "01 n pic 9(38).\nprocedure division.\ncompute n = function factorial(31)\ndisplay n\n",
"f32": "01 n pic 9(38).\nprocedure division.\ncompute n = function factorial(32)\ndisplay n\n",
"f33": "01 n pic 9(38).\nprocedure division.\ncompute n = function factorial(33)\ndisplay n\n",
"f34d": "01 n pic 9(38).\nprocedure division.\ncompute n = function factorial(34) / 10\ndisplay n\n",
"f34eq": "01 a pic 9(38) value 29523279903960414084761860964352000000.\nprocedure division.\nif function factorial(34) = a * 10\ndisplay \"yes\"\nelse\ndisplay \"no\"\nend-if\n",
"f34comp": "01 n pic 9(38).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(34)\ndisplay n\n",
"f34move": "01 n pic 9(38).\nprocedure division.\nmove function factorial(34) to n\ndisplay n\n",
"f35": "01 n pic 9(38).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(35)\ndisplay n\n",
"frac": "01 a pic 99 value 7.\n01 b pic 99 value 2.\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(a / b)\ndisplay n\n",
"tiny": "01 a pic 9 value 1.\n01 b pic 9(8) value 10000000.\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(a / b)\ndisplay n\n",
"arg19": "01 a pic 9(19) value 1234567890123456789.\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(a)\ndisplay n\n",
"arg38": "01 a pic 9(38) value 99999999999999999999999999999999999999.\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(a)\ndisplay n\n",
"arg1e38": "01 a pic 9(38) value 10000000000000000000000000000000000000.\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(a * 10)\ndisplay n\n",
"nested": "01 n pic 9(38).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(function factorial(34))\ndisplay n\n",
"lit25": "01 n pic 9(18).\nprocedure division.\ncompute n = function factorial(2.5)\ndisplay n\n",
"rocket": "$set arithmetic\"rocket\"\n01 n pic 9(38).\nprocedure division.\ncompute n = function factorial(34) / 10\ndisplay n\n",
"vsc2": "$set arithmetic\"vsc2\"\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(29)\ndisplay n\n",
"sub34": "01 t pic 9 occurs 3.\nprocedure division.\ndisplay \"BEFORE\"\ndisplay t(function factorial(34))\n",
"onsize": "01 n pic 9(38) value 7.\nprocedure division.\ncompute n = function factorial(34)\non size error display \"SIZE ERROR\"\nnot on size error display \"OK\"\nend-compute\ndisplay n\n",
"sf498": "01 g.\n   05 n pic 9(38) value 29.\n   05 r redefines n pic 9(38).\n01 t.\n   05 v pic 9(38) occurs 2.\n01 k pic 9(38).\nprocedure division.\nmove function factorial(n) to k\ndisplay k\nmove function factorial(n of g) to k\ndisplay k\nmove function factorial(r) to k\ndisplay k\nmove 30 to v(1)\nmove function factorial(v(1)) to k\ndisplay k\ncompute k = function factorial(n + 1)\ndisplay k\n",
"f18": "01 n pic 9(18).\nprocedure division.\ncompute n = function factorial(20)\ndisplay n\n",
"f31x": "01 n pic 9(31).\nprocedure division.\ncompute n = function factorial(29)\ndisplay n\n",
"d_mf": "$set arithmetic\"mf\"\n01 n pic 9(38).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(29)\ndisplay n\n",
"d_iso2002": "$set arithmetic\"iso2002\"\n01 n pic 9(38).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(29)\ndisplay n\n",
"d_ansi": "$set arithmetic\"ansi\"\n01 n pic 9(38).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(29)\ndisplay n\n",
"d_osvs": "$set arithmetic\"osvs\"\n01 n pic 9(18).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(29)\ndisplay n\n",
"d_entcobol": "$set arithmetic\"entcobol\"\n01 n pic 9(31).\nprocedure division.\ndisplay \"BEFORE\"\ncompute n = function factorial(29)\ndisplay n\ncompute n = function factorial(30)\ndisplay n\n",
}

def whole(src):
    if "program-id" in src: return src
    lines = src.split("\n")
    set_line = ""
    if src.startswith("$set"):
        set_line = lines[0] + "\n"; rest = "\n".join(lines[1:])
    else:
        rest = src
    return set_line + "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n" + rest + "goback.\n"

os.makedirs(ROOT, exist_ok=True)
for name, src in PROGS.items():
    open(os.path.join(ROOT, name + ".cbl"), "w").write(whole(src))

out = []
def say(*a):
    out.append(" ".join(str(x) for x in a))

say("# T1461 slice 1 today probes: target/debug/cobaltite Dec 31 21:52 (main before the change); programs in /tmp/T1461-2/progs; 2027-01-02")
say("## run --dialect MF --format FREE, every program")
for name in PROGS:
    r = subprocess.run([BIN, "run", "--dialect", "MF", "--format", "FREE", name + ".cbl"], cwd=ROOT, capture_output=True, text=True)
    say("--- run " + name + " rc=" + str(r.returncode))
    for line in (r.stdout + r.stderr).splitlines():
        say("  " + line)
say("## compiled (LLVM), selected programs")
for name in ["f29", "f34d", "f35", "arg38", "frac", "arg1e38", "nested", "onsize"]:
    d = "/tmp/T1461-2/compiled-" + name
    shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    c = subprocess.run([BIN, "compile", "--dialect", "MF", "--format", "FREE", name + ".cbl", "-o", os.path.join(d, "p")], cwd=ROOT, capture_output=True, text=True)
    say("--- compiled " + name + " compile rc=" + str(c.returncode))
    if c.stdout.strip() or c.stderr.strip():
        for line in (c.stdout + c.stderr).splitlines(): say("  compile: " + line)
    if os.path.exists(os.path.join(d, "p")):
        r = subprocess.run([os.path.join(d, "p")], capture_output=True, text=True)
        say("  run rc=" + str(r.returncode))
        for line in (r.stdout + r.stderr).splitlines(): say("  " + line)
say("## Java, selected programs (generated by today's binary, compiled and run)")
for name in ["f29", "frac", "arg38", "arg1e38", "nested", "sub34", "f34comp", "f35"]:
    d = "/tmp/T1461-2/java-" + name
    shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    g = subprocess.run([BIN, "java", "--dialect", "MF", "--format", "FREE", name + ".cbl", "-o", d], cwd=ROOT, capture_output=True, text=True)
    say("--- java " + name + " gen rc=" + str(g.returncode))
    for line in (g.stdout + g.stderr).splitlines(): say("  gen: " + line)
    jc = subprocess.run(["javac", "-nowarn", "-d", "."] + sorted(f for f in os.listdir(d) if f.endswith(".java")), cwd=d, capture_output=True, text=True)
    if jc.returncode != 0:
        say("  javac failed: " + (jc.stderr.splitlines()[0] if jc.stderr else "")); continue
    r = subprocess.run(["java", "-cp", ".", "M"], cwd=d, capture_output=True, text=True)
    say("  run rc=" + str(r.returncode))
    for line in (r.stdout + r.stderr).splitlines(): say("  " + line)
say("## ir --dialect D --format FREE")
for dialect, name in [("MF", "f34d"), ("GC", "f18"), ("IBM", "f18"), ("MF", "d_entcobol"), ("MF", "vsc2")]:
    r = subprocess.run([BIN, "ir", "--dialect", dialect, "--format", "FREE", name + ".cbl"], cwd=ROOT, capture_output=True, text=True)
    say("--- ir dialect " + dialect + " " + name + " rc=" + str(r.returncode))
    for line in (r.stdout + r.stderr).splitlines():
        if "Factorial" in line or "not supported" in line or "error" in line or "program" in line.lower():
            say("  " + line.strip())
# IBM EXTEND
ext = "000100 CBL ARITH(EXTEND)\n" + """       IDENTIFICATION DIVISION.
       PROGRAM-ID. F31E.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(31).
       PROCEDURE DIVISION.
           COMPUTE N = FUNCTION FACTORIAL(29)
           DISPLAY N
           STOP RUN.
"""
open(os.path.join(ROOT, "f31e.cbl"), "w").write(ext)
r = subprocess.run([BIN, "ir", "--dialect", "IBM", "f31e.cbl"], cwd=ROOT, capture_output=True, text=True)
say("--- ir dialect IBM f31e.cbl (CBL ARITH(EXTEND)) rc=" + str(r.returncode))
for line in (r.stdout + r.stderr).splitlines():
    if "Factorial" in line or "not supported" in line or "error" in line or "PROGRAM" in line:
        say("  " + line.strip())
say("## check --json --dialect MF --for run,compile,java --format FREE")
for name in ["f34d", "f34comp", "sf498", "frac"]:
    r = subprocess.run([BIN, "check", "--json", "--dialect", "MF", "--for", "run,compile,java", "--format", "FREE", name + ".cbl"], cwd=ROOT, capture_output=True, text=True)
    say("--- check " + name + " rc=" + str(r.returncode))
    say("  " + r.stdout.strip()[:500])
say("## lint --dialect MF --format FREE")
for name in ["f34d"]:
    r = subprocess.run([BIN, "lint", "--dialect", "MF", "--format", "FREE", name + ".cbl"], cwd=ROOT, capture_output=True, text=True)
    say("--- lint " + name + " rc=" + str(r.returncode))
    for line in (r.stdout + r.stderr).splitlines(): say("  " + line)
say("## directive forms today (run)")
for name in ["d_mf", "d_iso2002", "d_ansi", "d_osvs", "d_entcobol"]:
    r = subprocess.run([BIN, "run", "--dialect", "MF", "--format", "FREE", name + ".cbl"], cwd=ROOT, capture_output=True, text=True)
    say("--- run " + name + " rc=" + str(r.returncode))
    for line in (r.stdout + r.stderr).splitlines(): say("  " + line)
say("## DISPLAY of a function which gives a number (disp.cbl)")
open(os.path.join(ROOT, "disp.cbl"), "w").write(whole("procedure division.\ndisplay function factorial(28)\n"))
r = subprocess.run([BIN, "run", "--dialect", "MF", "--format", "FREE", "disp.cbl"], cwd=ROOT, capture_output=True, text=True)
say("--- run disp.cbl rc=" + str(r.returncode))
for line in (r.stdout + r.stderr).splitlines(): say("  " + line)
open(LOG, "w").write("\n".join(out) + "\n")
print("written", LOG, len(out), "lines")
