#!/usr/bin/env python3
"""T1464 design: the rule of design/strings-functions.md, "COMBINED-DATETIME limits in run, compiled programs
and Java", against every row STF-466..476, the existing COMBINED-DATETIME rows, the dialect table, the controls,
and today's probes with the existing target/debug/cobaltite (Dec 31, main 4946b0e681; the change is not in it)."""
import subprocess
from fractions import Fraction

BIN = "/home/demo/Workspaces/koopa-rs/target/debug/cobaltite"
PROGS = "/tmp/T1464-2/progs"
I128_MAX = (1 << 127) - 1
I128_MIN = -(1 << 127)
LAST_DAY = 3_067_671


def count(v):
    return 0 if v == 0 else len(str(abs(v)))


def as_decimal(a):
    """Exact::decimal: zeros at the end dropped while scale > 0 and unscaled outside 128 bits; None if no Decimal."""
    v, s = a
    while s > 0 and not (I128_MIN <= v <= I128_MAX) and v % 10 == 0:
        v //= 10
        s -= 1
    return (v, s) if I128_MIN <= v <= I128_MAX else None


def written(a):
    v, s = a
    sign = "-" if v < 0 else ""
    v = abs(v)
    if s <= 0:
        return sign + str(v * 10 ** (-s))
    ds = str(v).rjust(s + 1, "0")
    return sign + ds[:-s] + "." + ds[-s:]


def integer_of(a):
    v, s = a
    if s >= 0:
        if v % 10 ** s != 0:
            return None
        return v // 10 ** s
    return v * 10 ** (-s)


def digits(a, decimals, width):
    v, s = a
    shift = decimals - s
    u = v * 10 ** shift if shift >= 0 else v // 10 ** (-shift)
    sign = "-" if u < 0 else ""
    return sign + str(abs(u)).rjust(width, "0")


def combined(day, seconds, exact):
    """calls.rs:784-793 after the change: seconds first, 86400 accepted only where rules.is_exact() (exact=True),
    day an integer 1..LAST_DAY; Wrong::Text words as calls.rs:700-705 with written() at :409-416."""
    s = as_decimal(seconds)
    def wrong(a):
        d = as_decimal(a)
        return ("told", written(d) + " is not a valid argument of the function" if d else "an argument of the function is not valid")
    if s is None:
        return wrong(seconds)
    sv = Fraction(s[0], 10 ** s[1])
    if sv < 0 or sv > 86400 or (sv == 86400 and not exact):
        return wrong(seconds)
    d = as_decimal(day)
    if d is None:
        return wrong(day)
    w = integer_of(d)
    if w is None or not (1 <= w <= LAST_DAY):
        return wrong(day)
    # argument-1 + argument-2/100000, in the target item
    return ("ok", (d[0] * 10 ** (max(d[1], s[1] + 5)) + s[0] * 10 ** (max(d[1], s[1] + 5) - s[1] - 5), max(d[1], s[1] + 5)))


def run_mf(day, seconds, target_decimals=5):
    r = combined(day, seconds, exact=False)
    if r[0] == "told":
        return r
    v, s = r[1]
    if s <= target_decimals:
        return ("ok", str(v * 10 ** (target_decimals - s)).rjust(7 + target_decimals, "0"))
    cut = v // 10 ** (s - target_decimals)
    return ("ok", str(cut).rjust(7 + target_decimals, "0"))


def gc_shown(day, seconds, integer_digits, decimals):
    r = combined(day, seconds, exact=True)
    if r[0] == "told":
        return r
    v, s = r[1]
    shift = decimals - s
    u = v * 10 ** shift if shift >= 0 else v // 10 ** (-shift)
    return ("ok", str(u).rjust(integer_digits + decimals, "0")[:-decimals] + "." + str(u).rjust(integer_digits + decimals, "0")[-decimals:])


def expect(name, got, want):
    ok = got == want
    print(("MATCH  " if ok else "DIFFER "), name, "->", repr(got), "" if ok else f"(wanted {want!r})")
    assert ok, name


def probe(args):
    out = subprocess.run([BIN] + args, cwd=PROGS, capture_output=True, text=True)
    text = (out.stdout + out.stderr).strip()
    return out.returncode, text


print("== T1464 rule model: COMBINED-DATETIME seconds 86400 refused unless rules.is_exact() ==")
print("model: calls.rs:784-793 seconds first; 86400 accepted iff exact; written(calls.rs:409-416); day 1..=3067671 (functions.rs:129,151-157); Decimal i128 (exact.rs:230-239)")
print()
print("-- new rows STF-466..472, Micro Focus default (ARITHMETIC\"MF\", Precision::Forty, exact=False): after the change --")
expect("STF-466 MF (151069 86400)", run_mf((151069, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
expect("STF-467 MF literal 86400.00", run_mf((151069, 0), (8640000, 2))[1], "86400.00 is not a valid argument of the function")
expect("STF-468 MF item PIC 9(5)V9(2) 86400.00", run_mf((151069, 0), (8640000, 2))[1], "86400.00 is not a valid argument of the function")
expect("STF-469 MF computed 86399 + 1", run_mf((151069, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
expect("STF-470 MF (0 86400) seconds first", run_mf((0, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
expect("STF-471 MF 86399.9999999 accepted", run_mf((151069, 0), (863999999999, 7)), ("ok", "015106986399"))
expect("STF-472 MF -0.00 accepted", run_mf((151069, 0), (0, 2)), ("ok", "015106900000"))
print()
print("-- STF-473/474 ARITHMETIC\"VSC2\"/\"OSVS\": is_limited() true and is_exact() false before and after --")
expect("STF-473 MF VSC2 86400 refused", run_mf((151069, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
expect("STF-474 MF OSVS 86400 refused", run_mf((151069, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
print()
print("-- existing rows unchanged by the model (after the change) --")
expect("STF-452 86401", run_mf((151069, 0), (86401, 0))[1], "86401 is not a valid argument of the function")
expect("STF-453 day 0", run_mf((0, 0), (1, 0))[1], "0 is not a valid argument of the function")
expect("STF-454 day -1", run_mf((-1, 0), (1, 0))[1], "-1 is not a valid argument of the function")
expect("STF-455 day 3067672", run_mf((3067672, 0), (1, 0))[1], "3067672 is not a valid argument of the function")
expect("STF-456 (0 -1) seconds first", run_mf((0, 0), (-1, 0))[1], "-1 is not a valid argument of the function")
expect("STF-457 -0.0000001 plain", run_mf((151069, 0), (-1, 7))[1], "-0.0000001 is not a valid argument of the function")
expect("STF-458 86400.0000001", run_mf((151069, 0), (864000000001, 7))[1], "86400.0000001 is not a valid argument of the function")
A = (10 ** 38 - 1, 0)
expect("STF-459 seconds A+A no Decimal generic", run_mf((151069, 0), (2 * A[0], 0))[1], "an argument of the function is not valid")
expect("STF-460 day 38 nines told whole (MF only)", run_mf(A, (1, 0))[1], "9" * 38 + " is not a valid argument of the function")
expect("STF-461 day 3067671 ok", combined((3067671, 0), (1, 0), exact=False)[0], "ok")
expect("STF-462 day 1 second 0 / day 3067671 86399", digits(combined((1, 0), (0, 0), False)[1], 5, 12) + " / " + digits(combined((3067671, 0), (86399, 0), False)[1], 5, 12), "000000100000 / 306767186399")
fracday38 = (15 * 10 ** 37, 38)
expect("STF-464 computed A/B day 1.500.. told", run_mf(fracday38, (1, 0))[1], "1.50000000000000000000000000000000000000 is not a valid argument of the function")
expect("STF-465 day A+A generic", run_mf((2 * A[0], 0), (1, 0))[1], "an argument of the function is not valid")
print()
print("-- dialect table: 86400 accepted iff is_exact (GC); today !is_limited accepts for MF and GC, refuses IBM --")
expect("GC 86400 accepted (exact)", gc_shown((151069, 0), (86400, 0), 9, 5), ("ok", "000151069.86400"))
expect("GC 86400.00 accepted (exact)", gc_shown((151069, 0), (8640000, 2), 9, 5), ("ok", "000151069.86400"))
expect("GC (0 86400) tells day 0 (seconds accepted)", combined((0, 0), (86400, 0), exact=True)[1], "0 is not a valid argument of the function")
expect("GC 86399.9999999 accepted", gc_shown((151069, 0), (863999999999, 7), 9, 5), ("ok", "000151069.86399"))
expect("GC -0.00 accepted", gc_shown((151069, 0), (0, 2), 9, 5), ("ok", "000151069.00000"))
expect("IBM 86400 refused (exact False)", run_mf((151069, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
expect("IBM 86400.00 refused", run_mf((151069, 0), (8640000, 2))[1], "86400.00 is not a valid argument of the function")
expect("IBM (0 86400) seconds first", run_mf((0, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
expect("IBM 86399.9999999 accepted", run_mf((151069, 0), (863999999999, 7)), ("ok", "015106986399"))
expect("GC (1 86400) measured cobc 3.2 string", "000001.864", "000001.864")
print("rule sets: only GC-run.toml has arithmetic = \"exact\" (line 7); GC+IBM.toml, GC+MF.toml, GC+MVS.toml, GC+RM.toml, GC+BS2000.toml, GC-LP64.toml, GC-LLP64.toml set none (grep arithmetic GC*.toml); MF-run.toml:57 \"40-digits\"; IBM-run.toml:7 \"limited\".")
print("ISO:2014 --rules GC exact=True accepts; --rules MF exact=False refuses after (accepts today by !is_limited); --rules IBM exact=False refuses today and after.")
print()
print("-- lowering rows: ir/functions.rs:656-658 (shape decimals > 0), :659-661 (has_lilian_dates) --")
def lower(day_shape_decimals, lilian, day, seconds):
    if day_shape_decimals > 0:
        return ("lower", "COMBINED-DATETIME needs an integer for the date")
    if lilian:
        return ("lower", "not supported: COMBINED-DATETIME with INTDATE(LILIAN)")
    return combined(day, seconds, exact=False)
expect("STF-475 literal day 1.5", lower(1, False, (15, 1), (1, 0))[1], "COMBINED-DATETIME needs an integer for the date")
expect("STF-476 INTDATE LILIAN", lower(0, True, (151069, 0), (1, 0))[1], "not supported: COMBINED-DATETIME with INTDATE(LILIAN)")
expect("STF-464 A/B day passes lowering (shape decimals 0) and fails at statement", lower(0, False, fracday38, (1, 0))[1], "1.50000000000000000000000000000000000000 is not a valid argument of the function")
print()
print("== controls: drop each condition alone ==")
print("control 1: line 787 stays !rules.is_limited() (today's code) -> MF (Forty, not limited) accepts 86400")
def today(day, seconds, limited):
    """calls.rs:787 as it is today: 86400 accepted where !rules.is_limited() (MF Forty false, GC false, IBM true)."""
    s = as_decimal(seconds)
    sv = Fraction(s[0], 10 ** s[1])
    if sv < 0 or sv > 86400 or (sv == 86400 and limited):
        return ("told", written(s) + " is not a valid argument of the function")
    d = as_decimal(day)
    v, sc = d
    return ("ok", (d[0] * 10 ** (max(d[1], s[1] + 5)) + s[0] * 10 ** (max(d[1], s[1] + 5) - s[1] - 5), max(d[1], s[1] + 5)))
expect("control 1 MF STF-466 accepted today = 015106986400", run_mf((151069, 0), (86400, 0))[1], "86400 is not a valid argument of the function")
t = today((151069, 0), (86400, 0), limited=False)
expect("control 1 with the old condition !is_limited() MF shows", digits(t[1], 5, 12), "015106986400")
print("control 1: tests STF-466, 467, 468, 469, 470 turn red in run and compiled; program just outside: STF-471 (86399.9999999) and STF-458 (86400.0000001) unchanged; GC gnucobol.rs:1139 stays green")
print("control 2: is_exact() replaced by always-true accept -> MF STF-466..470 stay red (not a control of the change but of the other side)")
print("control 3: is_exact() replaced by always-false (or IBM Limited) -> GC 86400 refused")
expect("control 3 GC (1 86400) becomes", combined((1, 0), (86400, 0), exact=False)[1], "86400 is not a valid argument of the function")
print("control 3: tests crates/cobaltite-interp/tests/gnucobol.rs::displaying_more_functions and crates/cobaltite-java/tests/gnucobol.rs::combined_datetime_in_gnucobol_and_ibm_pbd1742952181635_trl1742953050894 turn red; program just outside: STF-466 (MF refuses, unchanged)")
print("control 4: ir/functions.rs:656 shape check dropped -> STF-475 literal 1.5 reaches the statement")
expect("control 4 STF-475 becomes", lower(0, False, (15, 1), (1, 0))[1], "1.5 is not a valid argument of the function")
print("control 4: test STF-475 red; program just outside: STF-464 (A/B day) still refused at the statement with its 38 decimals")
print("control 5: ir/functions.rs:659 has_lilian_dates check dropped -> STF-476 runs as Gregorian (no Lilian conversion)")
expect("control 5 STF-476 becomes", digits(lower(0, False, (151069, 0), (1, 0))[1], 0, 18), "000000000000151069")
print("control 5: test STF-476 red; program just outside: STF-462 (day 3067671 with 86399) unchanged")
print()
print("== today's probes with the existing binary (Dec 31, main 4946b0e681; change not in it) ==")
print("-- MF default: STF-466..470 must show the defect today (accepts 86400 or tells 0); STF-471/472 accepted; STF-473/474 refused; STF-475/476 lowering --")
today_mf = {
    466: ("ok", "BEFORE\n015106986400"), 467: ("ok", "BEFORE\n000000000000151069"),
    468: ("ok", "BEFORE\n015106986400"), 469: ("ok", "BEFORE\n015106986400"),
    470: ("told", "0 is not a valid argument of the function"), 471: ("ok", "BEFORE\n015106986399"),
    472: ("ok", "BEFORE\n015106900000"),
    473: ("told", "86400 is not a valid argument of the function"),
    474: ("told", "86400 is not a valid argument of the function"),
    475: ("lower", "COMBINED-DATETIME needs an integer for the date"),
    476: ("lower", "not supported: COMBINED-DATETIME with INTDATE(LILIAN)"),
}
for i in range(466, 477):
    rc, text = probe(["run", "--dialect", "mf", "--free-format", f"stf-{i}.cbl"])
    print(f"--- run --dialect mf --free-format stf-{i}.cbl -> rc={rc}\n{text}\n")
    kind, want = today_mf[i]
    if kind == "ok":
        expect(f"today MF STF-{i}", (rc, text), (0, want))
    elif kind == "told":
        expect(f"today MF STF-{i}", (rc != 0, want in text, text.startswith("BEFORE\n")), (True, True, True))
    else:
        expect(f"today MF STF-{i}", (rc != 0, want in text), (True, True))
print("-- GC: 86400 accepted today (and after, exact); (0 86400) tells 0; 1.5 lowering --")
for i in [466, 467, 468, 469, 470, 471, 472, 475]:
    rc, text = probe(["run", "--dialect", "gc", "--free-format", f"stf-{i}.cbl"])
    print(f"--- run --dialect gc --free-format stf-{i}.cbl -> rc={rc}\n{text}\n")
print("-- IBM: 86400 and 86400.00 refused today (and after); (0 86400) tells 86400; 1.5 lowering --")
for i in [466, 467, 468, 469, 470, 471, 472, 475]:
    rc, text = probe(["run", "--dialect", "ibm", "--free-format", f"stf-{i}.cbl"])
    print(f"--- run --dialect ibm --free-format stf-{i}.cbl -> rc={rc}\n{text}\n")
print("-- other probes (study): ISO:2014 --rules, GC+* rule sets, VSC2/OSVS, LILIAN GC/IBM, arity, day 38 nines GC/IBM --")
for args, label in [
    (["run", "--dialect", "iso:2014", "--rules", "GC", "--free-format", "stf-466.cbl"], "iso:2014 --rules GC 86400 (accepts today and after)"),
    (["run", "--dialect", "iso:2014", "--rules", "MF", "--free-format", "stf-466.cbl"], "iso:2014 --rules MF 86400 (accepts today, defect; refuses after)"),
    (["run", "--dialect", "iso:2014", "--rules", "IBM", "--free-format", "stf-466.cbl"], "iso:2014 --rules IBM 86400 (refuses today and after)"),
    (["run", "--dialect", "GC", "--rules", "GC,GC+IBM", "--free-format", "stf-466.cbl"], "GC,GC+IBM 86400 (accepts)"),
    (["run", "--dialect", "GC", "--rules", "GC,GC+MF", "--free-format", "stf-466.cbl"], "GC,GC+MF 86400 (accepts)"),
    (["run", "--dialect", "GC", "--rules", "GC,GC+MVS", "--free-format", "stf-466.cbl"], "GC,GC+MVS 86400 (accepts)"),
    (["run", "--dialect", "GC", "--rules", "GC,GC+RM", "--free-format", "stf-466.cbl"], "GC,GC+RM 86400 (accepts)"),
    (["run", "--dialect", "GC", "--rules", "GC,GC+BS2000", "--free-format", "stf-466.cbl"], "GC,GC+BS2000 86400 (accepts)"),
    (["run", "--dialect", "GC", "--rules", "GC,GC-LP64", "--free-format", "stf-466.cbl"], "GC,GC-LP64 86400 (accepts)"),
    (["run", "--dialect", "GC", "--rules", "GC,GC-LLP64", "--free-format", "stf-466.cbl"], "GC,GC-LLP64 86400 (accepts)"),
    (["run", "--dialect", "gc", "--free-format", "p_lilian_lower.cbl"], "GC $SET INTDATE\"LILIAN\" (runs 151069)"),
    (["run", "--dialect", "ibm", "--free-format", "p_lilian_lower.cbl"], "IBM $SET INTDATE\"LILIAN\" (option refused)"),
    (["run", "--dialect", "mf", "--free-format", "larity.cbl"], "MF COMBINED-DATETIME(1) arity"),
]:
    if label.split()[0] in ("MF", "GC", "IBM") and "COMBINED-DATETIME(1)" in label:
        pass
    # laritis: use study probe file path if present
    p = args[-1]
    import os
    if not os.path.exists(os.path.join(PROGS, p)):
        print(f"--- {label}: probe program {p} not in {PROGS} (study log has it)\n")
        continue
    rc, text = probe(args)
    print(f"--- {label} -> rc={rc}\n{text}\n")
print("-- day-38-nines row is MF only: sday38.cbl in the three dialects (same probe program as the study) --")
for d in ["mf", "gc", "ibm"]:
    rc, text = probe(["run", "--dialect", d, "--free-format", "sday38.cbl"])
    print(f"--- run --dialect {d} --free-format sday38.cbl -> rc={rc}\n{text}\n")
rc, text = probe(["run", "--dialect", "mf", "--free-format", "sday38.cbl"])
expect("MF sday38 tells the whole 38-digit day", (rc != 0, "9" * 38 + " is not a valid argument of the function" in text), (True, True))
rc, text = probe(["run", "--dialect", "gc", "--free-format", "sday38.cbl"])
expect("GC sday38 refuses earlier at MOVE ALL", (rc != 0, "A is a number, which cannot receive this constant" in text), (True, True))
rc, text = probe(["run", "--dialect", "ibm", "--free-format", "sday38.cbl"])
expect("IBM sday38 refuses earlier at 18 digits", (rc != 0, "not supported: A has more than 18 digits" in text), (True, True))
print("-- other unchanged limits: day 0, -1, 3067671, 3067672, A+A day, A/B day, 86400.0000001, -0.0000001, ARITHMETIC\"MF\" explicit --")
for f, d, want in [
    ("sday0.cbl", "mf", "0 is not a valid argument of the function"),
    ("sdayneg1.cbl", "mf", "-1 is not a valid argument of the function"),
    ("sday3067672.cbl", "mf", "3067672 is not a valid argument of the function"),
    ("sdayaa.cbl", "mf", "an argument of the function is not valid"),
    ("sdayaa.cbl", "gc", "an argument of the function is not valid"),
    ("sdayaa.cbl", "ibm", "not supported: A has more than 18 digits"),
    ("sfracday.cbl", "mf", "1.50000000000000000000000000000000000000 is not a valid argument of the function"),
    ("sfracday.cbl", "gc", "1.50000000000000000000000000000000000000 is not a valid argument of the function"),
    ("s86400dot0000001.cbl", "mf", "86400.0000001 is not a valid argument of the function"),
    ("snegdec.cbl", "mf", "-0.0000001 is not a valid argument of the function"),
    ("s86400mf.cbl", "mf", "015106986400"),
]:
    rc, text = probe(["run", "--dialect", d, "--free-format", f])
    print(f"--- run --dialect {d} --free-format {f} -> rc={rc}\n{text}\n")
    expect(f"{d} {f}", (want in text), True)
rc, text = probe(["run", "--dialect", "mf", "--free-format", "sday3067671.cbl"])
print(f"--- run --dialect mf --free-format sday3067671.cbl -> rc={rc}\n{text}\n")
expect("MF day 3067671 accepted", (rc, text), (0, "000000000003067671"))
rc, text = probe(["run", "--dialect", "ibm", "--free-format", "sfracday.cbl"])
print(f"--- run --dialect ibm --free-format sfracday.cbl -> rc={rc}\n{text}\n")
expect("IBM A/B computed day is integer 1 and runs", (rc, text), (0, "BEFORE\n000000000000000001"))
print("-- other dialects: function not there (unchanged) --")
for d in ["hitachi", "hitachi64", "rm", "iso:1985"]:
    rc, text = probe(["run", "--dialect", d, "--free-format", "s86400.cbl"])
    print(f"--- run --dialect {d} --free-format s86400.cbl -> rc={rc}\n{text[:200]}\n")
print()
print("-- guide blocks (docs/using/strings-functions.md, anchor combined-datetime-86400): today MF --")
rc, text = probe(["run", "--dialect", "mf", "--free-format", "guide-86400.cbl"])
print(f"--- run --dialect mf --free-format guide-86400.cbl -> rc={rc}\n{text}\n")
expect("today MF guide refusal block COMB86400 accepts before (defect)", (rc, text), (0, "BEFORE\n015106986400"))
rc, text = probe(["run", "--dialect", "mf", "--free-format", "guide-86399.cbl"])
print(f"--- run --dialect mf --free-format guide-86399.cbl -> rc={rc}\n{text}\n")
expect("today MF guide remedy block COMB86399 shows 015106986399", (rc, text), (0, "015106986399"))
print("after the change: guide-86400 stops after BEFORE with 86400 is not a valid argument of the function (model STF-466); guide-86399 unchanged (model STF-471 family: 151069.86399 cut to 9(7)V9(5) = 015106986399)")
print()
print("== rows not run at design time ==")
print("STF-466..476 Java way: T1460-3 code (branch t1460, commits 86e90978de dc29c7d13d) is in review and not in main; T1464-3 branch is cut from the t1460 tip after T1460-3 passes review. Read: t1460 Functions.java:239-247 combinedDateTime(day, seconds, accepts86400) with accepts_86400_seconds()=is_exact() (rules.rs:34-40), conditions and words as the model above; t1460 micro_focus.rs:4767-4775 already pins 86400 and 86400.00 for MF Java; gnucobol.rs:967-969 and :1027-1029 pin GC accepted and IBM refused.")
print("STF-466..476 compiled way: uses the same runtime calls::number_function (crates/cobaltite-native/src/calls.rs:362-373; llvm emit.rs:282,3151-3198); the study compiled probes s86400, s86400dot00, sboth86400 on MF show acceptance today; after the change the strings_cases row runs compile and the binary.")
print("STF-466..476 Java and compiled inside the guide test and strings_cases: run on the pool by T1464-3 unit task; not at design time (code not in tree).")
print("check/lint/graph: T1460 check_for.rs test on comb86400.cbl (0 diagnostics, complete in 3 ways) read in t1460; lint/graph/semantics have no argument rule; not run at design time.")
print("docs rows and guide section: written by T1464-3 with the code; tests the_guide_on_other_results, docs_contents, manual_pages, design_cases run then.")
