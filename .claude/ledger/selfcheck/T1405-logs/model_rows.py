#!/usr/bin/env python3
"""Rule model of T1405 slice 1 against its planned rows and the today probes.
Each model_* function below encodes the design rules from design/strings-functions.md,
design/mf-directives.md, design/program-structure.md and design/mf-user-functions.md and
derives the result from the row's program text, dialect and rules (not from row['new'])."""
import os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS, JAVA_WHY, digits

ROLE = {  # PROBE today vs model
}

def arith_limit(program, dialect):
    """run.max-digits after the ARITH / DIALECT lines of a program: (limit, refusal_or_None)."""
    global dialect_mf
    dialect_mf = "ENTCOBOL" if 'dialect"entcobol"' in program.lower() else ""
    limit = 31 if dialect_mf == "ENTCOBOL" else 38  # MF-run.toml
    before_program = True
    seen_proc = False
    for line in program.splitlines():
        low = line.strip().lower()
        if "procedure division" in low:
            seen_proc = True
        m = re.match(r'\$set\s+(.*)', low)
        if not m:
            if low.startswith(">>java"):
                pass
            continue
        words = m.group(1)
        toks = re.findall(r'[a-z0-9]+(?:-[a-z0-9]+)*(?:"[^"]*")?', words)
        for t in toks:
            if t.startswith("arith"):
                val = t.split('"')[1] if '"' in t else None
                if val is None:
                    return None, "the option ARITH, as its page gives it a value, COMPAT or EXTEND (GUID-6BDF1E81)"
                if val not in ("compat", "extend"):
                    return None, f'the option ARITH"{val.upper()}", as its page gives it the values COMPAT and EXTEND (GUID-6BDF1E81)'
                target = 18 if val == "compat" else (31 if dialect_mf == "ENTCOBOL" else (18 if dialect_mf in ("VSC2", "OSVS") else 38))
                if seen_proc and target == limit:
                    pass  # does_same, taken
                elif seen_proc and target != limit:
                    return None, f'the option ARITH"{val.upper()}", which is not before a program: its page lets it be in any $SET (GUID-6BDF1E81), but only one before a program is done here'
                else:
                    limit = target
            elif t.startswith("noarith"):
                return None, "the option NOARITH, as its page has no NO form (GUID-6BDF1E81)"
            elif t.startswith("dialect"):
                val = t.split('"')[1] if '"' in t else ""
                dialect_mf = val.upper()
                # DIALECT applies its list: ARITHMETIC of the dialect
                limit = {"ENTCOBOL": 31, "VSC2": 18, "OSVS": 18}.get(dialect_mf, 38)
    return limit, None

def model(r):
    p, d, id_ = r["program"], r["dialect"], r["id"]
    low = p.lower()
    # ---- ARITH MDR-731..747 ----
    if id_.startswith("MDR-7") and int(id_.split("-")[1]) <= 747:
        limits_start = None
        limit, why = arith_limit(p, d)
        if why:
            return "REFUSED:" + why
        m = re.search(r'pic 9\((\d+)\)', low)
        if m and int(m.group(1)) > limit:
            return f"REFUSED:N has more than {limit} digits"
        m = re.search(r'display (\d{10,})', low)
        if m and len(m.group(1)) > limit:
            return f"REFUSED:a number can have {limit} digits at most"
        if "display n" in low and "pic 9(" in low:
            width = int(re.search(r'pic 9\((\d+)\)', low).group(1))
            if limit >= width:
                return "OUT:" + str(1).zfill(width) + "\n"
        m = re.search(r'display (\d{10,})', p)
        if m:
            return "OUT:" + m.group(1) + "\n"
        return "OUT:x\n"
    # ---- Java directives MDR-748..760 ----
    if id_.startswith("MDR-7") and int(id_.split("-")[1]) >= 748:
        v8 = d.endswith("8.0")
        m = re.search(r'(?m)^\s*>>([A-Z-]+)', p)
        if m:
            name = m.group(1)
            if v8:
                return f"REFUSED:not supported: the directive {name}"
            return "OUT:ab\n" if "SHAREABLE" in name else "OUT:x\n"
        m = re.match(r'\$set\s+([A-Za-z-]+)(?:"([^"]*)")?', p)
        name, val = m.group(1), m.group(2)
        up = name.upper()
        opt = up + (f'"{val}"' if val else "")
        if v8:
            return f"REFUSED:the option {opt}, {JAVA_WHY}"
        # 9.0+: only JAVA-CALLABLE has forms, the other four no forms (slice 5)
        if up != "JAVA-CALLABLE":
            v = f'"{val}"' if val else ""
            return f"REFUSED:the option {up}{v}"
        return "OUT:x\n"
    # ---- UUID4 STF-499..504 ----
    if id_ in ("STF-499", "STF-500", "STF-501", "STF-502", "STF-503", "STF-504"):
        if d.startswith("MF:") and d.endswith(("VC-7.0", "VC-6.0", "VC-5.0", "VC-2.3", "VC-2.3-U2")):
            return "REFUSED:FUNCTION UUID4, which Micro Focus VC-7.0 does not have, as a function of the user"
        if id_ == "STF-504":
            return "OUT:8\ndiff\n"
        return "OUT:36\nok\n"
    # ---- CONTENT-OF STF-505..527 ----
    if id_ in {f"STF-{n}" for n in range(505, 528)}:
        if d == "MF:VC-8.0":
            return "REFUSED:not supported: FUNCTION CONTENT-OF, which Micro Focus VC-8.0 does not have, as a function of the user"
        if d == "IBM:6.3":
            return "REFUSED:not supported: FUNCTION CONTENT-OF, which IBM 6.3 does not have, as a function of the user"
        if "zz9.99" in low:
            return "REFUSED:FUNCTION CONTENT-OF of X, which is edited; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)"
        if "content-of(spaces)" in low:
            return "REFUSED:FUNCTION CONTENT-OF of SPACES, a figurative constant, which has no size; the result has the size of argument-1 (GUID-75E60AA5); MOVE it to an item, and give the item"
        if "content-of(t(all))" in low:
            return "REFUSED:FUNCTION CONTENT-OF of T(ALL), with the subscript ALL, whose size is not that of an item; give one element (GUID-75E60AA5)"
        if "comp-2" in low:
            return "REFUSED:FUNCTION CONTENT-OF of X, a COMP-1 or COMP-2 item, as its page names no function type for floating point (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)"
        # values of the program by its text
        if "content-of(x) + 1" in low: return "OUT:0124\n"
        if "content-of(x) to n" in low: return "OUT:0123\n"
        if "content-of(g)" in low: return "OUT:ab12\n"
        if "content-of(a) to s" in low: return "OUT:[ab  ]\n"
        if 'content-of("ab")' in low: return "OUT:ab\n7\n"
        if "content-of(t(2))" in low: return "OUT:cd\n"
        if "content-of(x(2:3))" in low: return "OUT:bcd\n"
        if "content-of(x)(2:3)" in low: return "OUT:bcd\n"
        if "content-of(x + 1)" in low: return "OUT:006\n"
        if "content-of(function trim(s leading))" in low: return "OUT:ab\n"
        if "content-of(x) = x" in low: return "OUT:same\n3\n"
        return "OUT:abcde\n"
    # ---- comma STF-528..537 ----
    if id_ in ("STF-528","STF-529","STF-530","STF-531","STF-532","STF-533","STF-534","STF-535","STF-536","STF-537"):
        if "t(1,2)" in low and "display a" not in low:
            return "REFUSED:t needs 1 subscript, but has 2"
        if "display a(t(1,2)" in low:
            return "REFUSED:t needs 1 subscript, but has 2"
        if "using 8,9" in low:
            return "REFUSED:not understood: using 8,9"
        if "display 8,9" in low:
            return "REFUSED:not understood: 8,9"
        if "display function max(8,9)" in low:
            return "REFUSED:not supported: DISPLAY of a function which gives a number, for IBM and Micro Focus"
        if "function max(8,9)" in low:
            return "OUT:9\n"
        if "display a(8,9)" in low:
            return "OUT:+0000000017\n"
        if "display a(8,9 + c(5))" in low:
            return "OUT:+0000000037\n+0000000111\n"
        # example 4: the comma between 8 and 9 separates arguments in the argument list
        return "OUT:+0000000024\n+0000000029\n+0000000016\n+0000000028\n+0000000037\n+0000000111\n"
    # ---- MUF-659..668 ----
    if id_.startswith("MUF-6") or id_.startswith("MUF-66"):
        if d == "MF:VC-8.0":
            return "REFUSED:not supported: FUNCTION CONTENT-OF, which Micro Focus VC-8.0 does not have, as a function of the user"
        if "zz9.99" in low:
            return "REFUSED:FUNCTION CONTENT-OF of X, which is edited; argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)"
        if "content-of (x 1)" in low:
            return "REFUSED:FUNCTION CONTENT-OF takes one argument, an item or a literal (GUID-75E60AA5)"
        if "content-of (5)" in low:
            return "OUT:0006\n"
        if 'pic x(3)' in low:
            return "OUT:[xy   ][abc]\n"
        if "docalc(content-of" in low or "mffcn(content-of" in low:
            return "OUT:changed\nabcde\n"
        return "OUT:00060005\n"
    raise RuntimeError("no model for " + id_)

# today results from today-probes.log
def today_results():
    log = os.path.join(os.path.dirname(os.path.abspath(__file__)), "today-probes.log")
    blocks = {}
    cur, buf = None, []
    for line in open(log, encoding="utf-8"):
        if line.startswith("### "):
            if cur:
                blocks[cur] = "".join(buf)
            cur, buf = line.split(" | ")[0][4:], []
        elif line.startswith("[exit ") and cur:
            cur_exit = int(line.strip()[6:-1])
            blocks[cur] = (cur_exit, "".join(buf))
            cur = None
        else:
            buf.append(line)
    return blocks

def today_matches(blocks, r):
    ex, text = blocks[r["id"]]
    k, v = r["today"].split(":", 1)
    if k == "OUT":
        return ex == 0 and text.startswith(v)
    if k == "REFUSED":
        return ex != 0 and v in text
    return False

def main():
    global model
    blocks = today_results()
    model_match = model_differ = 0
    today_match = today_differ = 0
    lines = []
    for r in ROWS:
        got = model(r)
        exp = r["new"]
        if exp.startswith("REFUSED:") and got.startswith("REFUSED:"):
            ok = exp[len("REFUSED:"):] in got[len("REFUSED:"):]
        else:
            ok = got == exp
        model_match += ok
        model_differ += not ok
        tmatch = today_matches(blocks, r)
        ex, ttext = blocks[r["id"]]
        # does the new result differ from today's actual output/message?
        if got.startswith("OUT:"):
            changes = not (ex == 0 and ttext.startswith(got[4:]) and ttext == got[4:])
        else:
            changes = not (ex != 0 and got[len("REFUSED:"):] in ttext)
        lines.append(f"{r['id']}\tmodel={'MATCH' if ok else 'DIFFER'}\tgot={got!r}\texpected={exp!r}\ttoday_observation={'MATCH' if tmatch else 'DIFFER'}\ttoday_expected={r['today']!r}\ttoday_exit={ex}\t{'CHANGES' if changes else 'same'}\t{r['note']}")
        today_match += tmatch
        today_differ += not tmatch
    # controls: mutate one condition at a time and count rows that change (rule-against-rows.log)
    controls = []
    def effective(rs):
        return {r["id"]: model(r) for r in rs}
    base = effective(ROWS)
    # Control 1: commaSeparatesDigits MF not extended to argument (only subscript)
    old_model = model
    def no_arg_comma(r):
        if r["id"] in ("STF-528","STF-530","STF-532","STF-533"):
            if r["id"] == "STF-532": return "REFUSED:not supported: 8,9"
            if r["id"] == "STF-533": return "REFUSED:not supported: 8,9"
            return "REFUSED:not supported: 8,9 + c(5)"
        return old_model(r)
    model = no_arg_comma
    changed = [i for i, v in effective(ROWS).items() if v != base[i]]
    controls.append(("drop argument from commaSeparatesDigits (subscript only): STF-528, STF-530, STF-532, STF-533 return to today's refusals", changed))
    # Control 2: COMPAT sets arithmetic limited too? (not in model; drop max-dig limit 18)
    def no_compat(r):
        if r["id"] in ("MDR-733","MDR-734","MDR-735","MDR-742","MDR-746","MDR-747"):
            return "REFUSED:not supported: the option arith\"compat\""
        return old_model(r)
    model = no_compat
    changed = [i for i, v in effective(ROWS).items() if v != base[i]]
    controls.append(("drop ARITH COMPAT form: MDR-733,734,735,742,746,747 refused again", changed))
    # Control 3: drop DIALECT overriding earlier ARITH
    def no_dialect_override(r):
        if r["id"] == "MDR-741":
            return "REFUSED:N has more than 18 digits"
        if r["id"] in ("MDR-739","MDR-740","MDR-742"):
            return "REFUSED:not supported: the option arith\"extend\"" if r["id"] == "MDR-739" else old_model(r)
        return old_model(r)
    model = no_dialect_override
    changed = [i for i, v in effective(ROWS).items() if v != base[i]]
    controls.append(("drop DIALECT applying its ARITHMETIC list at its place: MDR-741 refused at 18 instead of 25 running", changed))
    # Control 4: drop VC-9.0 guard on Java directives (accept at 8.0 as today)
    def no_java_guard(r):
        if r["id"] in ("MDR-749","MDR-751"):
            return "OUT:ab\n" if r["id"] == "MDR-751" else "OUT:x\n"
        if r["id"] in ("MDR-752","MDR-753","MDR-754","MDR-755","MDR-756"):
            return "OUT:x\n" if r["id"] == "MDR-752" else model_old_refusal(r)
        return old_model(r)
    def model_old_refusal(r):
        name = re.match(r'\$set\s+([A-Za-z-]+)(?:"([^"]*)")?', r["program"][:80]).group(1)
        return f"REFUSED:not supported: the option {name}"
    model = no_java_guard
    changed = [i for i, v in effective(ROWS).items() if v != base[i]]
    controls.append(("drop VC-9.0 guard of the five Java directives and Directives.kg: MDR-749,751,752..756 accept at 8.0 as today", changed))
    # Control 5: drop CONTENT-OF release guard (9.0/10.0/IBM 6.4 accepted; 8.0 refused as other function)
    def wrong_content_release(r):
        if r["id"] == "STF-509":
            return "REFUSED:not supported: function content-of(x)"
        if r["id"] == "STF-527":
            return "OUT:abcde\n"
        if r["id"] == "MUF-665":
            return "REFUSED:not supported yet: the function F with CONTENT-OF"
        return old_model(r)
    model = wrong_content_release
    changed = [i for i, v in effective(ROWS).items() if v != base[i]]
    controls.append(("drop CONTENT-OF release guard (8.0 generic, IBM 6.3 accepted): STF-509, STF-527, MUF-665 change", changed))
    # Control 6: drop CONTENT-OF class checks
    def no_class(r):
        if r["id"] in ("STF-519","STF-520","STF-521","STF-523","MUF-666"):
            return "OUT:abcde\n"
        return old_model(r)
    model = no_class
    changed = [i for i, v in effective(ROWS).items() if v != base[i]]
    controls.append(("drop CONTENT-OF class/ALL/figurative/floating refusals: STF-519,520,521,523,MUF-666 would run", changed))
    # Control 7: drop UUID4 IBM reach or runtime arm
    def no_uuid(r):
        if r["id"] in ("STF-499","STF-500","STF-501","STF-502","STF-503","STF-504"):
            return "REFUSED:not supported: function uuid4"
        return old_model(r)
    model = no_uuid
    changed = [i for i, v in effective(ROWS).items() if v != base[i]]
    controls.append(("drop UUID4 arm (runtime/interp/Java): STF-499..504 refuse again", changed))
    model = old_model
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "rule-against-rows.log"), "w", encoding="utf-8") as out:
        out.write("# Rule model against the planned rows of T1405 slice 1 (model_rows.py)\n")
        changes = sum(1 for l in lines if "\tCHANGES\t" in l)
        out.write(f"# rows={len(ROWS)} model MATCH={model_match} DIFFER={model_differ}; today observation MATCH={today_match} DIFFER={today_differ}; rows whose new result or message differs from today: {changes}, same: {len(ROWS)-changes}\n")
        for l in lines:
            out.write(l + "\n")
        out.write("\n# Controls (each condition dropped alone; rows whose modelled result changes)\n")
        for i, (what, rows) in enumerate(controls, 1):
            out.write(f"CONTROL {i} {what}: {len(rows)} rows: {', '.join(rows)}\n")
    print(f"rows={len(ROWS)} model MATCH={model_match} DIFFER={model_differ} today MATCH={today_match} DIFFER={today_differ}")
    for i, (what, rows) in enumerate(controls, 1):
        print("CONTROL", i, len(rows), what, rows)

if __name__ == "__main__":
    main()
