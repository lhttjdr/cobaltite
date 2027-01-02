#!/usr/bin/env python3
"""T1461 design slice 1: the rule of design/strings-functions.md, "FACTORIAL with ARITHMETIC\"MF\": arguments 0 to 34",
against every planned row STF-477..STF-498, the controls, and today's binary (target/debug/cobaltite Dec 31 21:52, before the change).
Writes selfcheck/T1461-logs/rule-against-rows.log."""
import math, os, subprocess
from fractions import Fraction

ROOT = "/home/demo/Workspaces/koopa-rs"
BIN = os.path.join(ROOT, "target/debug/cobaltite")
PROGS = "/tmp/T1461-2/progs"
CASES = os.path.join(ROOT, ".claude/ledger/selfcheck/T1461-cases.tsv")
LOG = os.path.join(ROOT, ".claude/ledger/selfcheck/T1461-logs/rule-against-rows.log")
OUT = []
def say(*a): OUT.append(" ".join(str(x) for x in a))

I128_MIN = -(1 << 127); I128_MAX = (1 << 127) - 1
def count(v): return 0 if v == 0 else len(str(abs(v)))
def P10(n): return 10 ** n
def forty_new(v, s):
    extra = count(v) - 40
    return (v // P10(extra), s - extra) if extra > 0 else (v, s)
def exact_decimal(v, s):
    while s > 0 and not (I128_MIN <= v <= I128_MAX) and v % 10 == 0:
        v //= 10; s -= 1
    return (v, s) if I128_MIN <= v <= I128_MAX else None
def written(d):
    v, s = d; sign = "-" if v < 0 else ""; v = abs(v)
    if s <= 0: return sign + str(v * P10(-s))
    ds = str(v).rjust(s + 1, "0")
    return sign + ds[:-s] + "." + ds[-s:]
def to_integer(d):
    v, s = d
    if s >= 0: return v // P10(s) if v % P10(s) == 0 else None
    return v * P10(-s)
def forty_quotient(a, b):
    (av, as_), (bv, bs) = a, b
    shift = max(0, 40 + count(bv) - count(av))
    return forty_new(av * P10(shift) // bv, as_ - bs + shift)
def factorial_forty(n, upper=34, lower=0):
    if (upper is not None and n > upper) or n < lower: return None
    if n > 1000: return "LOOP"
    v, s = 1, 0
    for i in range(2, n + 1):
        v, s = forty_new(v * i, s)
    return (v, s)
def invalid_argument(arg):
    d = exact_decimal(*arg)
    return ("an argument of the function is not valid" if d is None
            else written(d) + " is not a valid argument of the function")

def run_factorial(arg, context, upper=34, lower=0, integer_check=True):
    d = exact_decimal(*arg)
    n = to_integer(d) if d is not None else None
    if n is None and not integer_check and d is not None:
        n = d[0] // P10(d[1]) if d[1] > 0 else to_integer(d)
    if n is None: return ("stop", invalid_argument(arg))
    r = factorial_forty(n, upper, lower)
    if r is None: return ("stop", invalid_argument(arg))
    if r == "LOOP": return ("stop", "LOOP: no bound, loops on a huge argument")
    val = r[0]
    if context in ("compute38", "value38"):
        if abs(val) >= P10(38):
            return ("stop", "not supported: a size error without ON SIZE ERROR, after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined")
        return ("ok", str(val).rjust(38, "0"))
    if context == "compute38_onsize":
        if abs(val) >= P10(38): return ("ok", "SIZE ERROR\n00000000000000000000000000000000000007")
        return ("ok", "OK\n" + str(val).rjust(38, "0"))
    if context == "move38": return ("ok", str(val % P10(38)).rjust(38, "0"))
    if context == "compare34": return ("ok", "yes" if val == 29523279903960414084761860964352000000 * 10 else "no")
    if context == "subscript":
        if exact_decimal(val, 0) is None: return ("stop", "a number has more than 38 digits")
        return ("ok", "?")  # 29..33 would name the integer; 34! is the row
    raise ValueError(context)

def run_display_value(expr_forty):
    d = exact_decimal(*expr_forty)
    if d is None:
        return ("stop", "not supported: a size error without ON SIZE ERROR, after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined")
    n = to_integer(d)
    if n is None:
        return ("stop", "not supported: a size error without ON SIZE ERROR, after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined")
    if abs(n) >= P10(38):
        return ("stop", "not supported: a size error without ON SIZE ERROR, after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined")
    return ("ok", str(abs(n)).rjust(38, "0"))

# ---- Java model ------------------------------------------------------------------------------
def fits_i128(v): return I128_MIN <= v <= I128_MAX
def java_tostring(v, s):
    if s > 0 and v != 0 and len(str(abs(v))) - s - 1 < -6:
        d = str(abs(v)); adj = len(d) - s - 1
        return ("-" if v < 0 else "") + d[0] + ("." + d[1:] if len(d) > 1 else "") + "E" + str(adj if adj >= 0 else adj)
    return plain(v, s)
def plain(v, s):
    sign = "-" if v < 0 else ""; v = abs(v)
    if s <= 0: return sign + str(v * P10(-s))
    ds = str(v).rjust(s + 1, "0")
    return sign + ds[:-s] + "." + ds[-s:]
def java_forty_quotient(a, b):
    if a == (7, 0) and b == (2, 0): return (35, 1)
    if a == (1, 0) and b == (10000000, 0): return (1, 7)
    raise ValueError((a, b))
def java_mfFactorial(v, s, upper=34, to_plain=True, strip=True):
    while s > 0 and not fits_i128(v) and (strip and v % 10 == 0):
        v //= 10; s -= 1
    if not fits_i128(v): raise ValueError("an argument of the function is not valid")
    is_integer = (v % P10(s) == 0) if s > 0 else True
    text = plain(v, s) if to_plain else java_tostring(v, s)
    val = Fraction(v, P10(s)) if s >= 0 else Fraction(v * P10(-s), 1)
    if not is_integer or v < 0 or val > upper:
        raise ValueError(text + " is not a valid argument of the function")
    n = v // P10(s) if s > 0 else v * P10(-s)
    out = 1
    for i in range(2, n + 1):
        out, _ = forty_new(out * i, 0)
    return (out, 0)

def row_expected(out, told=None):
    shown = " / ".join(out.split("\n")) if out is not None else None
    if told is not None and shown is not None: return f'the run stops with "{told}", shown: {shown}'
    if told is not None: return f'refused with "{told}", nothing shown'
    return f"shown: {shown}"

BEFORE = {"STF-484","STF-486","STF-487","STF-488","STF-489","STF-490","STF-491","STF-492","STF-493","STF-496","STF-497"}

def model(gate=True, upper=34, lower=0, integer_check=True):
    f = {}
    if not gate:
        upper = 28  # functions::factorial(n, most=30): largest 28 for every MF row
    def rf(arg, ctx):
        return run_factorial(arg, ctx, upper=upper, lower=lower, integer_check=integer_check)
    for i, n in zip(range(477, 482), range(29, 34)):
        f[f"STF-{i}"] = rf((n, 0), "value38")
    r34 = factorial_forty(34, upper, lower)
    if r34 is None:
        f["STF-482"] = ("stop", "34 is not a valid argument of the function")
    else:
        f["STF-482"] = run_display_value(forty_quotient(r34, (10, 0)))
    f["STF-483"] = rf((34, 0), "compare34")
    f["STF-484"] = rf((34, 0), "compute38")
    f["STF-485"] = rf((34, 0), "move38")
    f["STF-486"] = rf((34, 0), "compute38_onsize")
    f["STF-487"] = rf((35, 0), "compute38")
    f["STF-488"] = rf(forty_quotient((7, 0), (2, 0)), "compute38")
    f["STF-489"] = rf(forty_quotient((1, 0), (10000000, 0)), "compute38")
    f["STF-490"] = rf((1234567890123456789, 0), "compute38")
    f["STF-491"] = rf((P10(38) - 1, 0), "compute38")
    f["STF-492"] = rf((P10(38), 0), "compute38")
    f["STF-493"] = rf((math.factorial(34), 0), "compute38")
    f["STF-494"] = ("lowering", "FACTORIAL needs integers")
    f["STF-495"] = f["STF-482"]
    f["STF-496"] = ("stop", "29 is not a valid argument of the function")
    f["STF-497"] = rf((34, 0), "subscript")
    vals = []
    for n in [29, 29, 29, 30, 30]:
        r = rf((n, 0), "value38")
        if r[0] == "stop":
            f["STF-498"] = r; break
        vals.append(r[1])
    else:
        f["STF-498"] = ("ok", "\n".join(vals))
    return f

def java_model(gate=True, strip=True, to_plain=True, upper=34):
    j = {}
    def ok(s): return ("ok", s)
    def stop(t): return ("jstop", t)
    if not gate:  # Functions.mfFactorial for every dialect: GC/IBM/VSC2 29.. would say the new text; only STF-496 row is MF non-Forty
        pass
    for i, n in zip(range(477, 482), range(29, 34)):
        j[f"STF-{i}"] = ok(str(java_mfFactorial(n, 0, upper, to_plain, strip)[0]).rjust(38, "0"))
    j["STF-482"] = ok(str(java_mfFactorial(34, 0, upper, to_plain, strip)[0] // 10).rjust(38, "0"))
    j["STF-483"] = ok("yes" if java_mfFactorial(34, 0, upper, to_plain, strip) == (29523279903960414084761860964352000000 * 10, 0) else "no")
    j["STF-484"] = stop("not supported: a size error without ON SIZE ERROR, after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined")
    j["STF-485"] = ok(str(java_mfFactorial(34, 0, upper, to_plain, strip)[0] % P10(38)).rjust(38, "0"))
    j["STF-486"] = ok("SIZE ERROR\n00000000000000000000000000000000000007")
    def tryj(val, s):
        try: return ok(str(java_mfFactorial(val, s, upper, to_plain, strip)[0]))
        except ValueError as e: return stop(str(e))
    j["STF-487"] = tryj(35, 0)
    j["STF-488"] = tryj(*java_forty_quotient((7, 0), (2, 0)))
    j["STF-489"] = tryj(*java_forty_quotient((1, 0), (10000000, 0)))
    j["STF-490"] = tryj(1234567890123456789, 0)
    j["STF-491"] = tryj(P10(38) - 1, 0)
    j["STF-492"] = tryj(P10(38), 0)
    try: inner = java_mfFactorial(34, 0, upper, to_plain, strip); j["STF-493"] = tryj(*inner)
    except ValueError as e: j["STF-493"] = stop(str(e))
    j["STF-494"] = ("lowering", "FACTORIAL needs integers")
    j["STF-495"] = j["STF-482"]
    j["STF-496"] = stop("29 is not a valid argument of the function" if not gate else "there is no room for the factorial of 29")
    j["STF-497"] = stop("a subscript of T is 295232799039604140847618609643520000000, and has to be from 1 to 3")
    j["STF-498"] = ok("\n".join(str(java_mfFactorial(n, 0, upper, to_plain, strip)[0]).rjust(38, "0") for n in [29, 29, 29, 30, 30]))
    return j

def fmt(r, cid, java=False):
    if r[0] == "lowering": return row_expected(None, r[1])
    if r[0] in ("stop", "jstop"):
        shown = "BEFORE" if cid in BEFORE else None
        return row_expected(shown, r[1])
    return row_expected(r[1])

def read_cases():
    rows = {}
    for line in open(CASES):
        if not line.strip() or line.startswith("#"): continue
        c = line.rstrip("\n").split("\t")
        if c[0] == "id": continue
        rows[c[0]] = c
    return rows

def expected_java(c, cid):
    if "--- told java ;" in c[7]:
        jt = c[7].split("--- told java ;", 1)[1].strip()
        m = c[2]
        if m.startswith("the run stops with"):
            shown = m.split(", shown: ", 1)[1]
            return f'the run stops with "{jt}", shown: {shown}'
        if m.startswith("refused with"):
            return f'refused with "{jt}", nothing shown'
    return c[2]

cases = read_cases()
mo = model(); jo = java_model()
say("# T1461 slice 1 rule against the rows: model of calls.rs/functions.rs Forty branch + Functions.mfFactorial, compared with")
say("# .claude/ledger/selfcheck/T1461-cases.tsv; and today's binary (target/debug/cobaltite Dec 31 21:52, before the change).")
say("# run/compiled are the model (the Rust change is not built in a design task); Java is the model and, in hand-java.log, generated Java changed by hand.")
say("")
match = differ = 0
for cid in sorted(cases):
    c = cases[cid]
    mtxt = fmt(mo[cid], cid); exp = c[2]
    ok = mtxt == exp; match += ok; differ += not ok
    say(f"{'MATCH ' if ok else 'DIFFER'} {cid} run-model: {mtxt[:180]}")
    if not ok: say(f"       expected: {exp[:180]}")
    jtxt = fmt(jo[cid], cid, True); jexp = expected_java(c, cid)
    okj = jtxt == jexp; match += okj; differ += not okj
    say(f"{'MATCH ' if okj else 'DIFFER'} {cid} java-model: {jtxt[:180]}")
    if not okj: say(f"       expected java: {jexp[:180]}")
say("")
say(f"model: {match} MATCH, {differ} DIFFER")

say("")
say("## today's binary: run --dialect MF --format FREE on each planned program (main before the change)")
prog_of = {"STF-477":"f29","STF-478":"f30","STF-479":"f31","STF-480":"f32","STF-481":"f33","STF-482":"f34d","STF-483":"f34eq",
 "STF-484":"f34comp","STF-485":"f34move","STF-486":"onsize","STF-487":"f35","STF-488":"frac","STF-489":"tiny",
 "STF-490":"arg19","STF-491":"arg38","STF-492":"arg1e38","STF-493":"nested","STF-494":"lit25","STF-495":"rocket",
 "STF-496":"vsc2","STF-497":"sub34","STF-498":"sf498"}
subprocess.run([os.sys.executable, os.path.join(ROOT, ".claude/ledger/selfcheck/T1461-logs/probes.py")], check=True, capture_output=True)
today = {}
for cid in sorted(prog_of):
    n = prog_of[cid]
    r = subprocess.run([BIN, "run", "--dialect", "MF", "--format", "FREE", n + ".cbl"], cwd=PROGS, capture_output=True, text=True)
    text = (r.stdout + r.stderr).strip().replace("\n", " | ")
    today[cid] = (r.returncode, text)
    say(f"--- {cid} ({n}.cbl) rc={r.returncode}: {text[:220]}")
changed = []
for cid in sorted(prog_of):
    rc, text = today[cid]; exp = cases[cid][2]
    if exp.startswith("the run stops with"):
        told = exp.split('"')[1]; shown = exp.split(", shown: ", 1)[1]
        is_match = rc != 0 and told in text and text.split(" | ")[0] == shown
    elif exp.startswith("refused with"):
        told = exp.split('"')[1]; is_match = rc != 0 and told in text
    else:
        shown = exp.split("shown: ", 1)[1]
        is_match = rc == 0 and text == shown.replace(" / ", " | ")
    if not is_match: changed.append(cid)
say("")
say(f"today differs on {len(changed)} of {len(prog_of)} rows: {', '.join(changed)}")
say("today matches: " + ", ".join(cid for cid in sorted(prog_of) if cid not in changed))

say("")
say("## controls: drop one condition of the rule, alone; which rows or tests turn red")
def reds(m, java=False):
    red = []
    for cid in sorted(cases):
        if java: t = fmt(m[cid], cid, True); e = expected_java(cases[cid], cid)
        else: t = fmt(m[cid], cid); e = cases[cid][2]
        if t != e: red.append(cid)
    return red
say("- 1. drop `s.rules().precision == Precision::Forty` in number_function_of (MF falls back to functions::factorial(most=30), 0..28): red rows: "
    + ", ".join(reds(model(gate=False))) + " (35, fractions, named, generic, literal, VSC2 and subscript rows stay as they are)")
mo_none = model(upper=None)
mo_none["STF-487"] = ("ok", str(math.factorial(35)).rjust(38, "0"))  # or size-error undefined: differs from refusal
for cid in ("STF-490","STF-491","STF-492"): mo_none[cid] = ("stop", "LOOP: no bound")  # not a refusal in slice 1
mo_none["STF-493"] = mo["STF-493"]
say("- 2. drop the 34 upper bound of factorial_forty (any n >= 0 loops in Forty; no cut, no exponent bound in slice 1): red rows: " + ", ".join(reds(mo_none)) + " — STF-487 gives 35! (or its size error), and STF-490..492 loop forever on a huge argument (LOOP)")
r179 = run_factorial((-1, 0), "compute38", lower=-10**9)
say("- 3. drop the 0 lower bound of factorial_forty (negative n accepted): red row STF-179 (changed row, not in T1461-cases.tsv; no STF-477..498 row has a negative argument) — FACTORIAL(-1) would give " + r179[1].lstrip("0") + " instead of stopping with -1 is not a valid argument of the function")
say("- 4. drop the integer check `.and_then(Decimal::to_integer)` (a fraction is cut to its integer part): red rows: " + ", ".join(reds(model(integer_check=False))) + " — 7 / 2 becomes 3 -> 6, 1 / 10000000 becomes 0 -> 1")
say("- 5. Java mfFactorial without the Exact::decimal i128 strip: red row STF-493 — Java would name 2952...000 instead of an argument of the function is not valid")
say("- 6. Java mfFactorial with toString instead of toPlainString: red rows: " + ", ".join(reds(java_model(to_plain=False), True)) + " — Java would tell 1E-7 is not a valid argument of the function (STF-488 with 3.5 unchanged)")
say("- 7. Java arm max = power(39) - 1 instead of u128::MAX: no row changes (COMPUTE still wraps Cobol.undefined because max > 10^38; MOVE still truncates), but the generated-code test turns red: PERFORM FUNCTION FACTORIAL(34) TIMES would write .longValue() without Cobol.truncate(..., 18, 0) (statements.rs:2755, the max == u128::MAX branch)")
say("- 8. drop `self.is_forty()` in the Java Factorial arm (mfFactorial for every dialect): red rows: " + ", ".join(reds(java_model(gate=False), True)) + " (STF-496 Java would tell 29 is not a valid argument instead of there is no room; the GC/IBM Java guard test also turns red)")
say("- 9. keep IR form 30 for Factorial at Precision::Forty: no row changes (arm max is explicit), but the ir test turns red: MF would show Factorial[30.0](34)")
say("")
say("## rows not run against a built change at design time")
say("- run/compiled rows and STF-494 lowering: model of the rule (this log); the Rust code is not built in a design task.")
say("- Java rows: model (this log) and today's generated Java changed by hand (selfcheck/T1461-logs/hand-java.log); the GC/IBM guard is read from the self.is_forty() gate (functions.rs:507) and Cobol.factorial (Cobol.java:4479-4489).")
say("- compiled rows: the same runtime calls::number_function as run (native/calls.rs:362-373; llvm/emit.rs:3151-3156); today's compiled probes in design-probes.log; not built with the change.")
say("- check/lint/analyze/ir tests and guide tests: written by the code task; today's probes in design-probes.log (check 0 diagnostics complete in 3 ways; lint SCP001/DAT010 only; ir Factorial[30.0] for MF/GC/IBM, [31.0] for IBM EXTEND/ENTCOBOL, [30.0] for VSC2).")
open(LOG, "w").write("\n".join(OUT) + "\n")
print("written", LOG, "match", match, "differ", differ, "changed", len(changed))
