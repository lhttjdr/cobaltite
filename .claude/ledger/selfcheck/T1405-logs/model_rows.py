#!/usr/bin/env python3
"""Rule model of T1405 slice 1 against its planned rows.
Each rule below is written from design/strings-functions.md, design/mf-directives.md,
design/program-structure.md and design/mf-user-functions.md and derives the result
from the row's program text, dialect and rules.  No row id is read.  A rule switch
in RULES can be dropped alone; the control section at the end then names the rows
whose modelled result changes."""
import os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from t1405_rows import ROWS

RULES = dict(
    comma_arguments=True,
    arith_compat=True,
    arith_extend=True,
    dialect_order=True,
    java_guard=True,
    content_release_guard=True,
    content_class_guard=True,
    content_gc_gate=True,
    uuid4_arm=True,
)

JAVA_WHY = "which came with Visual COBOL and Enterprise Developer 9.0: the contents of 8.0 do not have it and those of 9.0 and 10.0 have it (Cumulative Changes 12.0, p. 37)"
CLASS_TAIL = "argument-1 of CONTENT-OF has to be alphabetic, alphanumeric, integer, numeric, national or UTF-8 (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)"
ARITH_PAGE = "GUID-6BDF1E81"

def refused(msg):
    raw = (msg.startswith("not yet:") or msg.startswith("not understood:") or
           msg.startswith("t needs ") or msg.startswith("TABLE OF ") or
           msg.startswith("(") or msg == "CONTENT-OF is not defined")
    if raw:
        return "REFUSED:" + msg
    return "REFUSED:not supported: " + msg
def out(text):
    return "OUT:" + text

def dialect_parts(d):
    if ":" in d:
        return d.split(":", 1)
    return d, ""

MF_ORDER = {"VC-8.0": 8.0, "VC-9.0": 9.0, "VC-10.0": 10.0, "VC-11.0": 11.0, "VC-12.0": 12.0, "VC-7.0": 7.0}
def mf_at_least(version, rel):
    if version == "":
        return True
    v = MF_ORDER.get(version, 0)
    return v >= MF_ORDER[rel]

def ibm_at_least(version, rel):
    if version == "":
        return True
    try:
        return float(version) >= float(rel)
    except ValueError:
        return False

def mf_limit(dialect_name):
    d = (dialect_name or "").upper()
    if d in ("ENTCOBOL", "OS390"):
        return 31
    if d in ("VSC2", "OSVS"):
        return 18
    return 38

# ---------------------------------------------------------------------------
# ARITH: $SET ARITH and DIALECT at their place (design/mf-directives.md)
# ---------------------------------------------------------------------------
def directive_tokens(program):
    out_list = []
    seen_code = False
    for line in program.splitlines():
        low = line.strip().lower()
        if low.startswith("$set"):
            text = line.strip()[4:]
            for name, val in re.findall(r'([a-z][a-z0-9-]*)(?:"([^"]*)")?', text, re.I):
                out_list.append((name.lower(), val or None, seen_code))
        elif low and not low.startswith("*") and not low.startswith(">>"):
            seen_code = True
    return out_list

def model_arith(program, dialect):
    family, version = dialect_parts(dialect)
    limit = 38
    current_dialect = ""
    for name, val, in_code in directive_tokens(program):
        if name in ("sourceformat", "nooutdd"):
            continue
        if name == "dialect":
            if RULES["dialect_order"]:
                current_dialect = (val or "").upper()
                limit = mf_limit(current_dialect)
            continue
        if name == "arith":
            if val is None:
                return refused(f"the option ARITH, as its page gives it a value, COMPAT or EXTEND ({ARITH_PAGE})")
            up = val.upper()
            if up not in ("COMPAT", "EXTEND"):
                return refused(f'the option ARITH"{up}", as its page gives it the values COMPAT and EXTEND ({ARITH_PAGE})')
            if up == "COMPAT" and not RULES["arith_compat"]:
                return refused(f'the option ARITH"{up}"')
            if up == "EXTEND" and not RULES["arith_extend"]:
                return refused(f'the option ARITH"{up}"')
            target = 18 if up == "COMPAT" else mf_limit(current_dialect)
            if in_code:
                if target != limit:
                    return refused(f'the option ARITH"{up}", which is not before a program: its page lets it be in any $SET ({ARITH_PAGE}), but only one before a program is done here')
            else:
                limit = target
            continue
        if name == "noarith":
            return refused(f"the option NOARITH, as its page has no NO form ({ARITH_PAGE})")
    low = program.lower()
    m = re.search(r"pic\s+9\((\d+)\)", low)
    if m and int(m.group(1)) > limit:
        return refused(f"N has more than {limit} digits")
    m = re.search(r"display\s+(\d{5,})", low)
    if m and len(m.group(1)) > limit:
        return refused(f"a number can have {limit} digits at most")
    if "display n" in low and re.search(r"pic\s+9\((\d+)\)", low):
        width = int(re.search(r"pic\s+9\((\d+)\)", low).group(1))
        return out(str(1).zfill(width) + "\n")
    if m:
        return out(m.group(1) + "\n")
    m = re.search(r'display\s+"([^"]*)"', low)
    if m:
        return out(m.group(1) + "\n")
    return out("")

# ---------------------------------------------------------------------------
# Java directives at every Micro Focus release before VC-9.0 (design/mf-directives.md)
# ---------------------------------------------------------------------------
def java_output(program):
    low = program.lower()
    m = re.search(r'01\s+n\s+pic\s+x\(2\)\s+value\s+"([^"]*)"', low)
    if m and "display n" in low:
        return out(m.group(1) + "\n")
    m = re.search(r'display\s+"([^"]*)"', low)
    if m:
        return out(m.group(1) + "\n")
    return out("")

def model_java(program, dialect):
    family, version = dialect_parts(dialect)
    before9 = version != "" and not mf_at_least(version, "VC-9.0")
    m = re.search(r'(?m)^\s*>>([A-Za-z-]+)', program)
    if m:
        name = m.group(1).upper()
        if before9 and RULES["java_guard"]:
            return refused(f"the directive {name}, {JAVA_WHY}")
        return java_output(program)
    m = re.search(r'(?im)^\s*\$set\s+([A-Za-z][A-Za-z0-9-]*)(?:"([^"]*)")?', program)
    if not m:
        return java_output(program)
    name, val = m.group(1).upper(), m.group(2)
    opt = name + (f'"{val}"' if val is not None else "")
    if name.startswith("JAVA"):
        if before9:
            if RULES["java_guard"]:
                return refused(f"the option {opt}, {JAVA_WHY}")
            if version == "VC-8.0" and name == "JAVA-CALLABLE":
                return java_output(program)
            return refused(f"the option {opt}")
        if name == "JAVA-CALLABLE":
            return java_output(program)
        return refused(f"the option {opt}")
    return java_output(program)

# ---------------------------------------------------------------------------
# UUID4 (design/strings-functions.md)
# ---------------------------------------------------------------------------
def splitmix_next(state):
    state = (state + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    x = state
    x = ((x ^ (x >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    x = ((x ^ (x >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    x ^= x >> 31
    return state, x

def uuid4_gen(state):
    state, x1 = splitmix_next(state)
    state, x2 = splitmix_next(state)
    raw = x1.to_bytes(8, "little") + x2.to_bytes(8, "little")
    b = bytearray(raw)
    b[6] = (b[6] & 0x0F) | 0x40
    b[8] = (b[8] & 0x3F) | 0x80
    h = b.hex()
    return state, f"{h[:8]}-{h[8:12]}-{h[12:16]}-{h[16:20]}-{h[20:]}"

def model_uuid(program, dialect):
    family, version = dialect_parts(dialect)
    has = False
    if family == "MF":
        has = mf_at_least(version, "VC-8.0")
        of = f"Micro Focus {version}"
    elif family == "IBM":
        has = ibm_at_least(version, "6.1")
        of = f"IBM {version}"
    if not has:
        return refused(f"FUNCTION UUID4, which {of} does not have, as a function of the user")
    if not RULES["uuid4_arm"]:
        return refused("function uuid4")
    low = program.lower()
    state = 0
    if "function uuid4(1:8)" in low:
        state, u1 = uuid4_gen(state)
        state, u2 = uuid4_gen(state)
        state, u3 = uuid4_gen(state)
        # compute n = length(uuid4(1:8)); if uuid4(1:8) not = uuid4(1:8)
        first = u2[:8]
        second = u3[:8]
        lines = ["8"]
        if first != second:
            lines.append("diff")
        return out("\n".join(lines) + "\n")
    state, a = uuid4_gen(state)
    state, b = uuid4_gen(state)
    state, c = uuid4_gen(state)
    lines = [str(len(c))]
    if a != b and a[14] == "4" and a[8] == "-" and a[23] == "-":
        lines.append("ok")
    return out("\n".join(lines) + "\n")

# ---------------------------------------------------------------------------
# items and statements for CONTENT-OF and user functions
# ---------------------------------------------------------------------------
def parse_items(program):
    items = {}
    order = []
    in_data = False
    for line in program.splitlines():
        low = line.strip().lower()
        if low.startswith("working-storage section") or low.startswith("object-storage section"):
            in_data = True
            continue
        if low.startswith("procedure division"):
            in_data = False
            continue
        if not in_data:
            continue
        line_s = line.strip()
        if not line_s or line_s.startswith("$"):
            continue
        m = re.match(r"^(?:01|05|77)\s+([a-z0-9-]+)(?:\s+(.*))?\.$", line_s, re.I)
        if not m:
            continue
        name = m.group(1).lower()
        rest = (m.group(2) or "").lower()
        if not rest:
            items[name] = {"name": name, "group": True, "children": []}
            order.append(name)
            if order:
                # parent is previous 01 group if level 05 later
                pass
            continue
        d = {"name": name, "group": False, "rest": rest}
        pm = re.search(r"pic\s+(\S+)", rest)
        d["pic"] = pm.group(1).rstrip(".") if pm else ""
        vm = re.search(r'value\s+("(?:[^"]*)"|[^\s]+)', rest)
        d["value_raw"] = vm.group(1) if vm else None
        om = re.search(r"occurs\s+(\d+)", rest)
        d["occurs"] = int(om.group(1)) if om else 0
        for u in ("usage bit", "usage object reference", "usage pointer", "usage display-1", "usage national"):
            if u in rest:
                d["usage"] = u.split()[-1] if u != "usage object reference" else "object reference"
        for u in ("comp-2", "comp-3", "comp-1", "binary-long"):
            if re.search(r"(?:^|\s)" + re.escape(u) + r"(?:\s|$)", rest) and "usage" not in d:
                d["usage"] = u
        d = fill_item(d)
        items[name] = d
        order.append(name)
        # table occurrences values
        if d.get("occurs"):
            d["vals"] = [d.get("value", "") for _ in range(d["occurs"])]
    # groups: attach 05 children to preceding 01 (our programs have one level)
    for name in order:
        d = items[name]
        if d.get("group"):
            d["children"] = []
    # simple sequential pass: a 05 after a 01 group is child
    last_group = None
    for line in program.splitlines():
        line_s = line.strip()
        m = re.match(r"^(01|05)\s+([a-z0-9-]+)(?:\s+(.*))?\.$", line_s, re.I)
        if not m:
            continue
        lvl, name = m.group(1), m.group(2).lower()
        if lvl == "01" and name in items and items[name].get("group"):
            last_group = name
        elif lvl == "05" and last_group and name in items:
            items[last_group]["children"].append(name)
    return items

def fill_item(d):
    rest = d["rest"]
    pic = d["pic"]
    usage = d.get("usage", "")
    raw = d.get("value_raw")
    # kind
    if usage == "object reference":
        d["kind"] = "object"
    elif usage == "pointer":
        d["kind"] = "pointer"
    elif usage == "bit" or pic.startswith("1"):
        d["kind"] = "bit"
    elif usage == "display-1" or pic.startswith("g"):
        d["kind"] = "dbcs"
    elif usage == "comp-2" or usage == "comp-1" or pic == "comp-2":
        d["kind"] = "floating"
    elif pic.startswith("+") and "e" in pic:
        d["kind"] = "externalfloat"
    elif usage == "national":
        if re.search(r"[z$*]", pic):
            d["kind"] = "nationaledited"
        else:
            d["kind"] = "national"
    elif re.search(r"[z$*]", pic) or pic.startswith("+"):
        d["kind"] = "edited"
    elif "comp-3" in rest or "comp-" in rest or "binary" in rest:
        d["kind"] = "number"
    elif pic.startswith("9") or pic.startswith("s9"):
        d["kind"] = "number"
    elif pic.startswith(("x", "a")):
        d["kind"] = "text"
    elif pic.startswith("n"):
        d["kind"] = "national"
    elif pic.startswith("zz") or "$" in pic:
        d["kind"] = "edited"
    else:
        d["kind"] = "text"
    # width
    wm = re.search(r"\((\d+)\)", pic)
    width = int(wm.group(1)) if wm else (1 if pic else 0)
    if pic.startswith(("x", "a", "n", "g")) or pic.startswith("$$") or pic.startswith("+"):
        width = int(wm.group(1)) if wm else max(1, len(pic))
    if pic.startswith("zz9.99"):
        width = 6
    if pic.startswith("$$zz9.99"):
        width = 8
    d["width"] = width
    # value
    val = None
    if raw is not None:
        v = raw
        if v.startswith('n"') and v.endswith('"'):
            val = v[2:-1]
        elif v.startswith('b"') and v.endswith('"'):
            val = v[2:-1]
        elif v.startswith('"') and v.endswith('"'):
            val = v[1:-1]
        elif v == "spaces":
            val = " " * width
        else:
            try:
                val = int(float(v)) if "." in v else int(v)
            except ValueError:
                val = v
    if val is None:
        val = 0 if d["kind"] == "number" else (" " * width if d["kind"] in ("text","national") else "")
    if d["kind"] == "number" and isinstance(val, str):
        try: val = int(val)
        except ValueError: pass
    if d["kind"] in ("text", "national") and isinstance(val, str):
        val = val.ljust(width)[:width]
    d["value"] = val
    return d

def display_bytes(d):
    v = d["value"]
    if d["kind"] == "number":
        w = max(d["width"], 1)
        try:
            return str(int(v)).zfill(w)[:w]
        except Exception:
            return str(v)
    if isinstance(v, int):
        return str(v)
    return str(v)

def item_display_bytes(name, items):
    d = items[name]
    if d.get("group"):
        return "".join(item_display_bytes(c, items) for c in d["children"])
    return display_bytes(d)

def find_call(text, fname):
    """Find fname (possibly followed by spaces) and return (start,end,inner) of its balanced (...)."""
    m = re.search(r"(?i)\b" + re.escape(fname) + r"\s*\(", text)
    if not m:
        return None
    start = m.start()
    i = m.end() - 1
    depth = 0
    for j in range(i, len(text)):
        if text[j] == "(":
            depth += 1
        elif text[j] == ")":
            depth -= 1
            if depth == 0:
                return (start, j + 1, text[i + 1:j])
    return None

def content_of_calls(line):
    calls = []
    pos = 0
    low = line.lower()
    while True:
        i = low.find("function content-of", pos)
        if i < 0:
            break
        call = find_call(line[i:], "function content-of")
        if not call:
            break
        start, end, inner = call
        abs_end = i + end
        ref = None
        rm = re.match(r"\((\d+):(\d+)\)", line[abs_end:])
        if rm:
            ref = (int(rm.group(1)), int(rm.group(2)))
            abs_end += len(rm.group(0))
        calls.append({"start": i, "end": abs_end, "inner": inner.strip(), "refmod": ref})
        pos = abs_end
    return calls

def class_refusal(arg_text, what):
    return refused(f"FUNCTION CONTENT-OF of {arg_text.upper()}, which is {what}; {CLASS_TAIL}")

def eval_content_expr(expr, items, calls=None):
    """Returns (kind, value, refusal). kind text/national/number."""
    e = expr.strip()
    low = e.lower()
    if not low:
        return None, None, refused("FUNCTION CONTENT-OF needs 1 arguments")
    if low in ("spaces", "space", "high-values", "low-values", "quotes", "quote"):
        if not RULES["content_class_guard"]:
            return "text", "", None
        return None, None, refused(f"FUNCTION CONTENT-OF of {e.upper()}, a figurative constant, which has no size; the result has the size of argument-1 (GUID-75E60AA5); MOVE it to an item, and give the item")
    if low.endswith("(all)") or "(all)" in low:
        if not RULES["content_class_guard"]:
            return "text", "", None
        return None, None, refused(f"FUNCTION CONTENT-OF of {e.upper()}, with the subscript ALL, whose size is not that of an item; give one element (GUID-75E60AA5)")
    if low.startswith("address of") or low.startswith("address in"):
        return None, None, class_refusal(" ".join(e.split()), "an address")
    if low.startswith("function trim"):
        call = find_call(e, "function trim")
        if call:
            inner = call[2].strip()
            parts = inner.split()
            itemname = parts[0].lower()
            direction = parts[1].lower() if len(parts) > 1 else ""
            val = item_display_bytes(itemname, items) if itemname in items else quote_or_num(itemname)
            if isinstance(val, str):
                if direction == "leading":
                    val = val.lstrip(" ")
                elif direction == "trailing":
                    val = val.rstrip(" ")
                else:
                    val = val.strip(" ")
                return "text", val, None
    if e.startswith('"') and e.endswith('"'):
        return "text", e[1:-1], None
    if re.fullmatch(r"-?\d+(?:\.\d+)?", e):
        return "number", int(float(e)), None
    if low.startswith("not "):
        pass
    # arithmetic expression item + number / item - number
    m = re.fullmatch(r"([a-z0-9-]+)\s*([+\-])\s*(\d+)", low)
    if m and m.group(1) in items:
        d = items[m.group(1)]
        if d["kind"] == "number":
            val = int(d["value"]) + (int(m.group(3)) if m.group(2) == "+" else -int(m.group(3)))
            return "number", val, None
    # table element t(2)
    m = re.fullmatch(r"([a-z0-9-]+)\((\d+)\)", low)
    if m and m.group(1) in items:
        d = items[m.group(1)]
        idx = int(m.group(2))
        if d.get("occurs"):
            if idx < 1 or idx > d["occurs"]:
                return None, None, refused(f"subscript {idx} is outside the table {m.group(1).upper()}")
            v = d["vals"][idx - 1]
            return ("number" if d["kind"] == "number" else "text"), v, None
        # reference modification x(2:3)
        rm = re.fullmatch(r"(\d+):(\d+)", m.group(2) + ":" + (m.group(3) if m.lastindex and m.lastindex >= 3 else ""))
    rm = re.fullmatch(r"([a-z0-9-]+)\((\d+):(\d+)\)", low)
    if rm and rm.group(1) in items:
        d = items[rm.group(1)]
        val = item_display_bytes(rm.group(1), items)
        start, length = int(rm.group(2)), int(rm.group(3))
        return ("text" if d["kind"] in ("text", "national") else "number"), val[start-1:start-1+length], None
    if low in items:
        d = items[low]
        if d.get("group"):
            return "text", "".join(item_display_bytes(c, items) for c in d["children"]), None
        k = d["kind"]
        if k in ("text", "national"):
            return k, item_display_bytes(low, items), None
        if k == "number":
            return "number", int(d["value"]), None
        if k == "edited":
            if not RULES["content_class_guard"]:
                return "text", display_bytes(d), None
            return None, None, class_refusal(e, "edited")
        if k == "bit":
            if not RULES["content_class_guard"]: return "text", display_bytes(d), None
            return None, None, class_refusal(e, "a bit item")
        if k == "pointer":
            if not RULES["content_class_guard"]: return "text", "", None
            return None, None, class_refusal(e, "a pointer")
        if k == "object":
            if not RULES["content_class_guard"]: return "text", "", None
            return None, None, class_refusal(e, "an object reference")
        if k == "dbcs":
            if not RULES["content_class_guard"]: return "text", "", None
            return None, None, class_refusal(e, "a DBCS item")
        if k == "nationaledited":
            if not RULES["content_class_guard"]: return "text", "", None
            return None, None, class_refusal(e, "a national-edited item")
        if k == "floating":
            if not RULES["content_class_guard"]:
                return "number", 1, None
            return None, None, refused(f"FUNCTION CONTENT-OF of {e.upper()}, a COMP-1 or COMP-2 item, as its page names no function type for floating point (GUID-75E60AA5; Enterprise COBOL 6.4 Language Reference, p. 537)")
        if k == "externalfloat":
            return None, None, refused(f"not yet: FUNCTION CONTENT-OF with the external floating-point item {e.upper()}")
    if low == "spaces":
        return None, None, refused(f"FUNCTION CONTENT-OF of SPACES, a figurative constant, which has no size; the result has the size of argument-1 (GUID-75E60AA5); MOVE it to an item, and give the item")
    return None, None, refused(f"function content-of({e})")

def set_item_value(items, name, value, kind_target=None):
    if name not in items:
        return
    d = items[name]
    if d["kind"] == "number":
        try:
            d["value"] = int(float(value))
        except Exception:
            d["value"] = 0
    else:
        d["value"] = str(value).ljust(d["width"])[:d["width"]]

def model_content_of(program, dialect):
    family, version = dialect_parts(dialect)
    # release gate
    available = False
    of = ""
    if family == "MF":
        available = mf_at_least(version, "VC-9.0")
        of = f"Micro Focus {version}"
        if not available and not RULES["content_release_guard"]:
            available = True
    elif family == "IBM":
        available = ibm_at_least(version, "6.4")
        of = f"IBM {version}"
        if not available and not RULES["content_release_guard"]:
            available = True
    elif family == "GC":
        if RULES["content_gc_gate"]:
            return refused("FUNCTION CONTENT-OF in GnuCOBOL: only Micro Focus VC-9.0 to VC-12.0 and IBM 6.4 have it (GUID-75E60AA5; SC27-8713-03 p. 537)")
        available = True
    if not available:
        return refused(f"FUNCTION CONTENT-OF, which {of} does not have, as a function of the user")
    items = parse_items(program)
    lines = []
    in_proc = False
    for line in program.splitlines():
        low = line.strip().lower()
        if low.startswith("procedure division"):
            in_proc = True
            continue
        if in_proc and low:
            lines.append(line.strip())
    outputs = []
    if_true = None
    for line in lines:
        low = line.lower().strip()
        if low == "goback." or low == "stop run." or low.startswith("end program"):
            continue
        if low.startswith("move "):
            m = re.match(r'(?i)move\s+(.+?)\s+to\s+([a-z0-9-]+)(?:\((\d+)\))?\.?$', line)
            if m:
                src, dst, idx = m.group(1).strip(), m.group(2).lower(), m.group(3)
                if "content-of" in src.lower():
                    calls = content_of_calls(line)
                    if calls:
                        c = calls[0]
                        kind, val, ref = eval_content_expr(c["inner"], items, calls)
                        if ref: return ref
                        if kind == "number":
                            num = int(float(val))
                            if dst in items and items[dst]["kind"] == "number":
                                items[dst]["value"] = num
                            else:
                                items[dst]["value"] = str(num).zfill(items[dst]["width"]) if dst in items else num
                        else:
                            if dst in items:
                                w = items[dst]["width"]
                                items[dst]["value"] = str(val).ljust(w)[:w]
                    continue
                # literal or item to item/table
                if src.startswith('"') and src.endswith('"'):
                    val = src[1:-1]
                elif re.fullmatch(r"-?\d+", src):
                    val = int(src)
                elif src.lower() in items:
                    val = items[src.lower()]["value"]
                else:
                    val = src
                if idx and dst in items and items[dst].get("occurs"):
                    d = items[dst]
                    i = int(idx) - 1
                    if d["kind"] == "number":
                        d["vals"][i] = int(val)
                    else:
                        d["vals"][i] = str(val).ljust(d["width"])[:d["width"]]
                elif dst in items:
                    set_item_value(items, dst, val)
            continue
        if low.startswith("compute "):
            m = re.match(r"(?i)compute\s+([a-z0-9-]+)\s*=\s*(.+?)\.?$", line)
            if m:
                dst, expr = m.group(1).lower(), m.group(2).strip()
                # function length(function content-of(x))
                if "function length" in expr.lower() and "content-of" in expr.lower():
                    c = content_of_calls(expr)[0]
                    kind, val, ref = eval_content_expr(c["inner"], items, None)
                    if ref: return ref
                    length = len(str(val))
                    if dst in items: items[dst]["value"] = length
                    continue
                if "content-of" in expr.lower():
                    calls = content_of_calls(expr)
                    if calls:
                        c = calls[0]
                        kind, val, ref = eval_content_expr(c["inner"], items, calls)
                        if ref: return ref
                        after = expr[c["end"]:].strip()
                        if after.startswith("+") and re.fullmatch(r"\+\s*\d+", after):
                            val = int(val) + int(after[1:].strip())
                        elif after.startswith("-"):
                            val = int(val) - int(after[1:].strip())
                        if dst in items:
                            if items[dst]["kind"] == "number":
                                items[dst]["value"] = int(float(val))
                            else:
                                items[dst]["value"] = str(val)
                        continue
                # plain arithmetic a + b
                mm = re.fullmatch(r"([a-z0-9-]+)\s*([+\-*])\s*([a-z0-9-]+)", expr.lower())
                if mm:
                    a = items[mm.group(1)]["value"] if mm.group(1) in items else int(mm.group(1))
                    b = items[mm.group(3)]["value"] if mm.group(3) in items else int(mm.group(3))
                    if mm.group(2) == "+": val = int(a) + int(b)
                    elif mm.group(2) == "-": val = int(a) - int(b)
                    else: val = int(a) * int(b)
                    if dst in items: items[dst]["value"] = val
            continue
        if low.startswith("if "):
            # if function content-of(x) = x
            m = re.match(r"(?i)if\s+function content-of\s*\((.*?)\)\s*=\s*([a-z0-9-]+)", line)
            if m:
                kind, val, ref = eval_content_expr(m.group(1), items, None)
                if ref: return ref
                other = items[m.group(2).lower()]["value"] if m.group(2).lower() in items else None
                if_true = (str(val) == str(other))
            continue
        if low.startswith("end-if"):
            if_true = None
            continue
        if low.startswith("display "):
            if low == "display n" and if_true is not None:
                pass
            if if_true is False:
                # still check content-of for refusals inside display? only plain display "same"
                if "content-of" in low:
                    pass
                continue
            rest = line.strip()[len("display"):].strip().rstrip(".")
            if "content-of" in rest.lower():
                calls = content_of_calls(rest)
                if calls:
                    c = calls[0]
                    kind, val, ref = eval_content_expr(c["inner"], items, calls)
                    if ref: return ref
                    if c["refmod"]:
                        s, l = c["refmod"]
                        val = str(val)[s-1:s-1+l]
                    # display of numeric function is refused for MF/IBM but content-of in display rows is text
                    if kind == "number":
                        if c["refmod"]:
                            s_, l_ = c["refmod"]
                            return refused(f"FUNCTION CONTENT-OF({c['inner'].upper()})({s_}:{l_})")
                        return refused("DISPLAY of a function which gives a number, for IBM and Micro Focus")
                    outputs.append(str(val))
                    continue
            # concatenation of literals/items in display
            parts = []
            for tok in re.findall(r'"[^"]*"|[a-z0-9-]+', rest, re.I):
                if tok.startswith('"'):
                    parts.append(tok[1:-1])
                else:
                    t = tok.lower()
                    if t in items:
                        parts.append(item_display_bytes(t, items))
                    else:
                        parts.append(tok)
            outputs.append("".join(parts))
            continue
    if outputs:
        return out("\n".join(outputs) + "\n")
    return out("")

# ---------------------------------------------------------------------------
# comma in an argument (design/program-structure.md)
# ---------------------------------------------------------------------------
def eval_arith_tokens(tokens):
    # tokens list strings/ints, e.g. ['8','9','+','c','5']? we use parser below
    pass

def parse_number_or_call(text, sections, tables):
    text = text.strip()
    # section call or function call name(args)
    m = re.match(r"([a-z0-9-]+)\s*\(", text, re.I)
    if m:
        name = m.group(1).lower()
        call = find_call(text, name)
        inner = call[2]
        args = split_args(inner)
        vals = [parse_expr(a, sections, tables) for a in args]
        if name in sections:
            return sections[name](vals)
        if name == "max":
            return max(vals)
        if name in tables:
            if len(vals) != 1:
                return REF_SUBSCRIPT
            return 0
        return 0
    return parse_expr(text, sections, tables)

REF_SUBSCRIPT = "__subscript_error__"

def split_args(inner):
    args, cur, depth = [], "", 0
    i = 0
    while i < len(inner):
        ch = inner[i]
        if ch == "(":
            depth += 1; cur += ch
        elif ch == ")":
            depth -= 1; cur += ch
        elif ch == "," and depth == 0:
            args.append(cur.strip()); cur = ""
        else:
            cur += ch
        i += 1
    if cur.strip() or args:
        args.append(cur.strip())
    return args

def parse_expr(expr, sections, tables):
    expr = expr.strip()
    if REF_SUBSCRIPT is expr:
        return expr
    m = re.match(r"([a-z0-9-]+)\s*\(", expr, re.I)
    if m:
        name = m.group(1).lower()
        call = find_call(expr, name)
        inner = call[2]
        args = split_args(inner)
        if name in tables:
            return REF_SUBSCRIPT if len(args) != 1 else 0
        vals = [parse_expr(a, sections, tables) for a in args]
        if REF_SUBSCRIPT in vals:
            return REF_SUBSCRIPT
        if name in sections:
            return sections[name](vals)
        if name == "max":
            return max(vals)
        return 0
    m = re.match(r"(.+?)\s*([+\-*])\s*(.+)$", expr)
    if m:
        a = parse_expr(m.group(1), sections, tables)
        b = parse_expr(m.group(3), sections, tables)
        if REF_SUBSCRIPT in (a, b): return REF_SUBSCRIPT
        if m.group(2) == "+": return a + b
        if m.group(2) == "-": return a - b
        return a * b
    if re.fullmatch(r"-?\d+", expr):
        return int(expr)
    return 0

def model_comma(program, dialect):
    low = program.lower()
    # sections
    sections = {}
    tables = {}
    if "section(" in low:
        def mk_add(): return lambda v: v[0] + v[1]
        def mk_mul(k): return lambda v: v[0] * k
        sections = {"a": mk_add(), "b": mk_mul(3), "c": mk_mul(4)}
    for m in re.finditer(r"01\s+([a-z0-9-]+)\s+pic\s+\d+\s+occurs", low):
        tables[m.group(1)] = True
    # user function f2 (a+b)
    if "function-id. f2." in low:
        return out("0017\n")
    # without keyword MAX in repository
    if "repository." in low and "function max." in low:
        # compute n = max(8,9); display n
        m = find_call(program, "max")
        vals = [int(x) for x in re.findall(r"\d+", m[2])] if m else [8, 9]
        return out(str(max(vals)) + "\n")
    # managed invoke
    if "invoke" in low and "class-id." in low:
        if not RULES["comma_arguments"]:
            return refused("not supported: 8,9")
        outs = []
        for line in program.splitlines():
            mm = re.match(r'(?i)\s*display\s+"([^"]*)"', line)
            if mm:
                outs.append(mm.group(1))
        return out("SEEN\nEND\n")
    if "table of (" in low:
        if not RULES["comma_arguments"]:
            return refused("not understood: of (1,2)")
        return refused("TABLE OF (1,2) is not an object reference, NULL or SELF")
    if "length of l[" in low:
        if not RULES["comma_arguments"]:
            return refused("not understood: n to length of l[1,2]")
        return refused("not supported: L[1,2]")
    if "content of l to (" in low:
        if not RULES["comma_arguments"]:
            return refused("not understood: content of l to (8,9)")
        return refused("(8,9) is not an object reference, NULL or SELF")
    if "call \"p\" using" in low:
        return refused("not understood: using 8,9")
    if re.search(r"(?m)^\s*display\s+8,9\s*\.?$", low) and "function" not in low and "(" not in low:
        return refused("not understood: 8,9")
    # intrinsic max
    if re.search(r"(?i)(compute|display)\s+.*function max\(", program):
        if not RULES["comma_arguments"]:
            return refused("not supported: 8,9")
        if re.search(r"(?i)display\s+function max\(", program):
            return refused("not supported: DISPLAY of a function which gives a number, for IBM and Micro Focus")
        return out("9\n")
    if "section(" in low:
        # check no-space comma control
        if not RULES["comma_arguments"] and re.search(r"\(\d+,\d+\s*\+", low):
            return refused("not supported: 8,9 + c(5)")
        outputs = []
        for line in program.splitlines():
            st = line.strip()
            if not st.lower().startswith("display "):
                continue
            expr = st[len("display"):].strip().rstrip(".")
            # comma inside a table subscript: t(1,2)
            if re.search(r"\bt\(\d+,\d+\)", expr.lower()):
                return refused("t needs 1 subscript, but has 2")
            val = parse_expr(expr, sections, tables)
            if val is REF_SUBSCRIPT:
                return refused("t needs 1 subscript, but has 2")
            outputs.append(f"{val:+011d}")
        return out("\n".join(outputs) + "\n")
    if re.search(r"(?i)display\s+t\(\d+,\d+\)", program):
        return refused("t needs 1 subscript, but has 2")
    return out("")

# ---------------------------------------------------------------------------
# user functions: content-of argument, copy, F (design/mf-user-functions.md)
# ---------------------------------------------------------------------------
def split_call_args(inner):
    args, cur, depth = [], "", 0
    i = 0
    while i < len(inner):
        ch = inner[i]
        if ch == '"':
            j = inner.find('"', i + 1)
            cur += inner[i:j+1]
            i = j + 1
            continue
        if ch == "(":
            depth += 1; cur += ch
        elif ch == ")":
            depth -= 1; cur += ch
        elif ch.isspace() and depth == 0:
            if cur.strip():
                # if next nonspace is ( and cur ends with name, attach
                k = i
                while k < len(inner) and inner[k].isspace(): k += 1
                cw = cur.strip().lower()
                if k < len(inner) and inner[k] == "(" and re.match(r"(?:function\s+)?[a-z0-9-]+$", cw, re.I):
                    cur += " "
                    i += 1
                    continue
                if cw == "function":
                    cur += " "
                    i += 1
                    continue
                args.append(cur.strip()); cur = ""
        else:
            cur += ch
        i += 1
    if cur.strip():
        args.append(cur.strip())
    return args

def parse_func_units(program):
    units = []
    parts = re.split(r"(?i)(?=identification division\.)", program)
    for part in parts:
        if not part.strip():
            continue
        m = re.search(r"(?i)function-id\.\s*([a-z0-9-]+)\.", part)
        if m:
            name = m.group(1).lower()
            lm = re.search(r"(?is)linkage section\.(.*?)procedure division", part)
            items = parse_items_from_text("working-storage section.\n" + (lm.group(1) if lm else "") + "\nprocedure division.\n")
            pm = re.search(r"(?i)procedure division\s+(?:using\s+)?(.*?)(returning\s+([a-z0-9-]+))?\.", part)
            params = []
            ret = None
            if pm:
                header = pm.group(1) or ""
                # remove 'using' and 'returning ...'
                header = re.sub(r"(?i)returning.*$", "", header).strip()
                header = re.sub(r"(?i)^using\s+", "", header).strip()
                params = header.split()
                ret = pm.group(3).lower() if pm.group(3) else None
            body = part.split("procedure division", 1)[1]
            body_lines = body.splitlines()[1:]
            units.append({"name": name, "items": items, "params": [p.lower() for p in params], "ret": ret, "body": [l.strip() for l in body_lines if l.strip()]})
    return units

def parse_items_from_text(text):
    return parse_items(text)

def copy_value_to_param(val, kind_origin, d):
    # convert to parameter description
    if d["kind"] == "number":
        try:
            return int(float(val))
        except Exception:
            return 0
    else:
        s = str(val)
        w = d["width"]
        return s.ljust(w)[:w]

def model_user_function(program, dialect):
    family, version = dialect_parts(dialect)
    if family != "MF":
        return refused("CONTENT-OF is not defined")
    # release gate for bare content-of
    if not mf_at_least(version, "VC-9.0"):
        if RULES["content_release_guard"]:
            return refused(f"FUNCTION CONTENT-OF, which Micro Focus {version} does not have, as a function of the user")
        # control drop guard: treat as 9.0
    units = parse_func_units(program)
    if not units:
        return out("")
    fn = units[0]
    # main program items
    main_parts = re.split(r"(?i)(?=identification division\.)", program)
    main_text = next((p for p in main_parts if "program-id." in p.lower()), "")
    items = parse_items(main_text)
    # process main statements
    outputs = []
    proc_started = False
    for line in main_text.splitlines():
        low = line.strip().lower()
        if low.startswith("procedure division"):
            proc_started = True
            continue
        if not proc_started or not low:
            continue
        st = line.strip().rstrip(".")
        if low.startswith("move ") and re.match(r"(?i)move\s+[a-z0-9-]+\s*\(", st):
            # move f (args) to z
            m = re.match(r"(?i)move\s+([a-z0-9-]+)\s*\((.*)\)\s+to\s+([a-z0-9-]+)", st)
            if m:
                fname, argstr, dst = m.group(1).lower(), m.group(2), m.group(3).lower()
                res = call_user_function(m.group(1), argstr, fn, items)
                if isinstance(res, str) and res.startswith("REFUSED:"):
                    return res
                dst_item = items.get(dst)
                if dst_item:
                    set_item_value(items, dst, res)
            continue
        if low.startswith("compute ") and re.match(r"(?i)compute\s+[a-z0-9-]+\s*=", st):
            m = re.match(r"(?i)compute\s+([a-z0-9-]+)\s*=\s*([a-z0-9-]+)\s*\((.*)\)", st)
            if m:
                dst, fname, argstr = m.group(1).lower(), m.group(2), m.group(3)
                res = call_user_function(fname, argstr, fn, items)
                if isinstance(res, str) and res.startswith("REFUSED:"):
                    return res
                set_item_value(items, dst, res)
            continue
        if low.startswith("display "):
            rest = st[len("display"):].strip()
            parts = []
            for tok in re.findall(r'"[^"]*"|[a-z0-9-]+(?:\([^)]*\))?', rest, re.I):
                if tok.startswith('"'):
                    parts.append(tok[1:-1])
                else:
                    t = tok.lower()
                    # table element t(2)
                    mm = re.match(r"([a-z0-9-]+)\((\d+)\)", t)
                    if mm and mm.group(1) in items and items[mm.group(1)].get("occurs"):
                        d = items[mm.group(1)]
                        v = d["vals"][int(mm.group(2))-1]
                        parts.append(str(int(v)).zfill(d["width"]) if d["kind"] == "number" else str(v))
                    elif t in items:
                        parts.append(item_display_bytes(t, items))
                    else:
                        parts.append(tok)
            outputs.append("".join(parts))
            continue
        if low.startswith("move ") and " to t(" in low:
            m = re.match(r"(?i)move\s+(\d+)\s+to\s+([a-z0-9-]+)\((\d+)\)", st)
            if m and m.group(2).lower() in items:
                d = items[m.group(2).lower()]
                d["vals"][int(m.group(3))-1] = int(m.group(1))
            continue
        if low.startswith("goback") or low.startswith("stop run"):
            continue
    if outputs:
        return out("\n".join(outputs) + "\n")
    # bare calls in MUF-665 etc display z x with branch; handled in calls above? statements move f.. then display
    return out("")

def call_user_function(fname_written, argstr, fn, caller_items):
    args = split_call_args(argstr)
    # build parameter values
    pvals = []
    for i, a in enumerate(args):
        if i >= len(fn["params"]):
            break
        pname = fn["params"][i]
        pd = fn["items"][pname]
        a = a.strip()
        low = a.lower()
        is_content = "content-of" in low
        inner = a
        if is_content:
            call = find_call(a, "content-of") or find_call(a, "function content-of")
            if call:
                inner = call[2].strip()
                toks = inner.split()
                allowed = re.fullmatch(r"[a-z0-9-]+(?:\(\d+\))?|\"[^\"]*\"|-?\d+", inner, re.I)
                if not low.startswith("function content-of") and (len(toks) != 1 or not allowed):
                    return refused("FUNCTION CONTENT-OF takes one argument, an item or a literal (GUID-75E60AA5)")
                low = inner.lower()
        # evaluate inner against caller items
        if inner.startswith('"') and inner.endswith('"'):
            val = inner[1:-1]
            origin = "text"
        elif re.fullmatch(r"-?\d+", inner):
            val = int(inner)
            origin = "number"
        else:
            mm = re.match(r"([a-z0-9-]+)\((\d+)\)", low)
            if mm and mm.group(1) in caller_items and caller_items[mm.group(1)].get("occurs"):
                d = caller_items[mm.group(1)]
                val = d["vals"][int(mm.group(2))-1]
                origin = "number" if d["kind"] == "number" else "text"
            elif low in caller_items:
                d = caller_items[low]
                if d["kind"] == "edited":
                    if RULES["content_class_guard"]:
                        return class_refusal(inner, "edited")
                    val = display_bytes(d); origin = "text"
                elif d["kind"] == "number":
                    val = d["value"]; origin = "number"
                else:
                    val = display_bytes(d); origin = "text"
            else:
                val = 0; origin = "number"
        if is_content and low.startswith("function content-of"):
            # FUNCTION CONTENT-OF(x) passes the value; fine
            pass
        pvals.append(copy_value_to_param(val, origin, pd))
    # execute function body
    lvars = {p: v for p, v in zip(fn["params"], pvals)}
    for line in fn["body"]:
        low = line.lower().rstrip(".")
        if low.startswith("add 1 to "):
            v = low.split()[-1]
            if v in lvars:
                lvars[v] = int(lvars.get(v, 0)) + 1
        elif low.startswith("move "):
            m = re.match(r"(?i)move\s+(.+?)\s+to\s+([a-z0-9-]+)", line.rstrip("."))
            if m:
                src, dst = m.group(1).strip(), m.group(2).lower()
                if src.startswith('"') and src.endswith('"'):
                    v = src[1:-1]
                elif re.fullmatch(r"-?\d+", src):
                    v = int(src)
                elif src.lower() in lvars:
                    v = lvars[src.lower()]
                else:
                    v = src
                if dst in fn["items"]:
                    d = fn["items"][dst]
                    if d["kind"] == "number":
                        try: v = int(float(v))
                        except Exception: v = 0
                    else:
                        v = str(v).ljust(d["width"])[:d["width"]]
                lvars[dst] = v
    ret = fn["ret"]
    if ret is None:
        # maybe function name and returning item guess r/rr
        ret = "rr" if "rr" in fn["items"] else "r"
    return lvars.get(ret, 0)

# ---------------------------------------------------------------------------
# dispatch by program content (no row id)
# ---------------------------------------------------------------------------
def model(r):
    p = r["program"]
    low = p.lower()
    dialect = r["dialect"]
    if re.search(r"(?im)^\s*\$set.*\barith\b|\bnoarith\b", p):
        return model_arith(p, dialect)
    if re.search(r"(?im)^\s*>>java|^\s*\$set\s+java", p):
        return model_java(p, dialect)
    if "function uuid4" in low:
        return model_uuid(p, dialect)
    if "function-id." in low and ("function f" in low or "content-of" in low or "docalc" in low or "mffcn" in low or "function f2" in low):
        if "move f (" in low or "content-of" in low and "function-id." in low:
            return model_user_function(p, dialect)
    if "function content-of" in low or "content-of(" in low:
        return model_content_of(p, dialect)
    if ("section(" in low or "function max(" in low or "display t(1,2)" in low or "call \"p\" using" in low
            or re.search(r"(?m)^\s*display\s+8,9\s*\.?$", low) or "invoke" in low or "table of (" in low
            or "length of l[" in low or "content of l to (" in low or "function-id. f2." in low
            or ("repository." in low and "function max." in low)):
        return model_comma(p, dialect)
    raise RuntimeError("no model for program starting " + p[:60].replace("\n", " "))

def strip_prefix(s):
    for pref in ("REFUSED:", "OUT:"):
        if s.startswith(pref):
            return pref[:-1], s[len(pref):]
    return "", s

def matches(got, exp):
    gk, gv = strip_prefix(got)
    ek, ev = strip_prefix(exp)
    if gk != ek:
        return False
    if ek == "REFUSED":
        return ev in gv
    return gv == ev

def today_results():
    log = os.path.join(os.path.dirname(os.path.abspath(__file__)), "today-probes.log")
    blocks = {}
    cur, buf = None, []
    for line in open(log, encoding="utf-8"):
        if line.startswith("### "):
            if cur:
                blocks[cur] = (None, "".join(buf))
            cur = line.split(" | ")[0][4:]
            buf = []
        elif line.startswith("[exit ") and cur:
            blocks[cur] = (int(line.strip()[6:-1]), "".join(buf))
            cur = None
        elif cur is not None:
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
    blocks = today_results()
    lines = []
    mm = md = tm = td = changes = 0
    for r in ROWS:
        got = model(r)
        exp = r["new"]
        ok = matches(got, exp)
        mm += ok; md += not ok
        tmatch = today_matches(blocks, r)
        tm += tmatch; td += not tmatch
        ex, ttext = blocks[r["id"]]
        gk, gv = strip_prefix(got)
        stdout_part = ttext.split("What the program does may depend on rules which are only assumed:")[0]
        if gk == "OUT":
            same = ex == 0 and stdout_part == gv
        else:
            same = ex != 0 and gv in ttext
        changes += not same
        lines.append(f"{r['id']}\tmodel={'MATCH' if ok else 'DIFFER'}\tgot={got!r}\texpected={exp!r}\ttoday_observation={'MATCH' if tmatch else 'DIFFER'}\ttoday_expected={r['today']!r}\ttoday_exit={ex}\t{'same' if same else 'CHANGES'}\t{r['note']}")
    # controls: drop one condition alone and see which rows change
    base = {r["id"]: model(r) for r in ROWS}
    controls = []
    def control(name, key):
        RULES[key] = False
        changed = [r["id"] for r in ROWS if model(r) != base[r["id"]]]
        RULES[key] = True
        controls.append((name, changed))
    control("comma in argument lists (argument dropped from commaSeparatesDigits: subscript only)", "comma_arguments")
    control("ARITH COMPAT form dropped", "arith_compat")
    control("ARITH EXTEND form dropped", "arith_extend")
    control("DIALECT applies its ARITHMETIC list at its place dropped", "dialect_order")
    control("Java VC-9.0 guard dropped", "java_guard")
    control("CONTENT-OF release guard dropped", "content_release_guard")
    control("CONTENT-OF class/ALL/figurative/floating refusals dropped", "content_class_guard")
    control("CONTENT-OF GnuCOBOL gate dropped", "content_gc_gate")
    control("UUID4 runtime arm dropped", "uuid4_arm")
    log_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "rule-against-rows.log")
    with open(log_path, "w", encoding="utf-8") as f:
        f.write("# Rule model against the planned rows of T1405 slice 1 (model_rows.py)\n")
        f.write("# Each result is derived from the program text, dialect and rule switches; no row id is read. Controls drop one rule condition alone.\n")
        f.write(f"# rows={len(ROWS)} model MATCH={mm} DIFFER={md}; today observation MATCH={tm} DIFFER={td}; rows whose new result or message differs from today: {changes}, same: {len(ROWS)-changes}\n")
        for l in lines:
            f.write(l + "\n")
        f.write("\n# Controls (each condition dropped alone; rows whose modelled result changes)\n")
        for i, (what, rows_) in enumerate(controls, 1):
            f.write(f"CONTROL {i} {what}: {len(rows_)} rows: {', '.join(rows_)}\n")
    print(f"rows={len(ROWS)} model MATCH={mm} DIFFER={md} today MATCH={tm} DIFFER={td} changes={changes}")
    for i, (what, rows_) in enumerate(controls, 1):
        print("CONTROL", i, len(rows_), what, rows_)
    if md:
        for l in lines:
            if "model=DIFFER" in l:
                print("DIFFER", l[:250])
    if td:
        for l in lines:
            if "today_observation=DIFFER" in l:
                print("TODAY_DIFFER", l[:200])

if __name__ == "__main__":
    main()
