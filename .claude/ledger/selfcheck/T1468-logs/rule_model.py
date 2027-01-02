#!/usr/bin/env python3
"""The rule of DESIGN.md 5.1 (the six fixed sections of a task brief), as a model, against every case of
selfcheck/T1468-cases.tsv and every row of selfcheck/T1468-matrix.tsv. Prints PASS/FAIL lines and a summary.
Nothing here is product code; the code task writes the same rule in tools/pm/cli/src/brief.rs."""

import os
import re
import sys

TEMPLATE = """### 背景
<!-- 为什么做：用户的话，或发现的缺陷（页面 ID、现象） -->

### 作业内容
<!-- 做什么：分片（slice），每片能单独交付 -->

### 参考资料·输入
<!-- 路径、页面 ID、已查过的证据、已经排除的做法 -->

### 完成·交付条件
<!-- 完成的清单：每行的测试名写页面 ID；设计页与用例行；docs en/zh/ja；兼容表；无新警告；precheck；commit trailer；不适用的写“不适用：原因” -->

### 成果物·输出
<!-- 文件与路径、Result 与日志、selfcheck -->

### 边界
<!-- 不做什么、留作后续的点 -->
"""

MESSAGE = "The brief must have the six sections, in this order: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界."
REMEDY = "Write it like this: pm template brief"
APPEND_WRONG = "The brief is written whole: pm result --item <issue> --section Brief -"
UNKNOWN_TEMPLATE = "There is no template {template}. There are: audit, delivery, docs, ops, software, sprint, tool."
NO_BRIEF = "  ! no brief: pm result --item {id} --section Brief - (pm template brief)"
PERMISSION = "a member (internal-designer) may not create issues or change their fields, dependencies, claims or brief: the PM does. Write what is needed: pm comment \"…\"."


def names():
    """The six section names, in order, from the template's `### ` lines."""
    return [l[4:] for l in TEMPLATE.splitlines() if l.startswith("### ")]


def heading_of(line):
    """(kind, name): ('fixed', name) for one of the six; ('unknown', line) for any other `## `/`### ` at col 0; None."""
    bare = line.rstrip(" \t\r")
    for name in names():
        if bare == "### " + name:
            return ("fixed", name)
    if line.startswith("## ") or line.startswith("### "):
        return ("unknown", bare)
    return None


def problems(text):
    """The problems of a new brief, in the order of DESIGN 5.1: preamble, unknown, twice, out of order, empty/missing."""
    lines = text.split("\n")
    order = names()
    out = []
    # (1) text before the first fixed heading: first non-blank line, once.
    # heading_of returns ('fixed', name) or ('unknown', ...) or None
    for i, l in enumerate(lines):
        h = heading_of(l)
        if h and h[0] == "fixed":
            first_fixed = i
            break
    else:
        first_fixed = None
    if first_fixed is None:
        for i, l in enumerate(lines):
            if l.strip():
                out.append(f"text before 背景: line {i + 1}")
                break
    else:
        for i in range(first_fixed):
            if lines[i].strip():
                out.append(f"text before 背景: line {i + 1}")
                break
    # (2) unknown headings, in order.
    for l in lines:
        h = heading_of(l)
        if h and h[0] == "unknown":
            out.append(f"unknown heading {h[1]}")
    # (3) twice: a fixed heading after its first occurrence, once per name.
    seen = {}
    for i, l in enumerate(lines):
        h = heading_of(l)
        if h and h[0] == "fixed":
            name = h[1]
            if name in seen and seen[name] == 1:
                out.append(f"twice {name}")
            seen[name] = seen.get(name, 0) + 1
    # (4) out of order: first occurrence after a first occurrence of a higher index, once per name.
    first = {}
    for i, l in enumerate(lines):
        h = heading_of(l)
        if h and h[0] == "fixed" and h[1] not in first:
            first[h[1]] = i
    reported = set()
    max_index = -1
    for i, l in enumerate(lines):
        h = heading_of(l)
        if h and h[0] == "fixed" and first[h[1]] == i:
            idx = order.index(h[1])
            if idx < max_index and h[1] not in reported:
                out.append(f"out of order {h[1]}")
                reported.add(h[1])
            max_index = max(max_index, idx)
    # (5) empty / missing in template order.
    headings = [(i, heading_of(l)[1]) for i, l in enumerate(lines) if heading_of(l) and heading_of(l)[0] == "fixed"]
    for name in order:
        at = [i for i, n in headings if n == name]
        if not at:
            out.append(f"missing {name}")
            continue
        start = at[0] + 1
        end = len(lines)
        for i in range(start, len(lines)):
            if heading_of(lines[i]) is not None:
                end = i
                break
        content = [l for l in lines[start:end] if l.strip() and not l.lstrip().startswith("<!--")]
        if not content:
            out.append(f"empty {name}")
    return out


def check(text):
    return problems(text)


def refusal(text):
    """Details of the refusal of a malformed new brief."""
    return problems(text) + [REMEDY]


def is_fixed(text):
    return any(heading_of(l) and heading_of(l)[0] == "fixed" for l in text.split("\n"))


def inside(lines):
    while lines and not lines[0].strip():
        lines = lines[1:]
    while lines and not lines[-1].strip():
        lines = lines[:-1]
    return ["  " + l for l in lines]


def render(text):
    """The rendered lines of a brief below `## Brief (version N)` (pm brief and pm show)."""
    if not is_fixed(text):
        return inside(text.split("\n")), False  # False: old brief, pm brief keeps its 16-line cut
    out = [f"  ! brief: {p}" for p in problems(text)]
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        h = heading_of(lines[i])
        if h is not None and (lines[i].startswith("## ") or lines[i].startswith("### ")):
            out.append(lines[i].rstrip(" \t\r"))
            j = i + 1
            while j < len(lines) and not (lines[j].startswith("## ") or lines[j].startswith("### ")):
                j += 1
            out.extend(inside(lines[i + 1:j]))
            i = j
        else:
            i += 1
    return out, True


def brief_command(text):
    """What pm brief prints for the Brief section."""
    lines, fixed = render(text)
    if fixed:
        return lines, 0
    if len(lines) > 16:
        return lines[:16] + [f"  … {len(lines) - 16} more lines"], len(lines) - 16
    return lines, 0


def new_command(brief, issue="T0009", template="software"):
    """(exit, lines, created). CLI checks the brief first, then the service answers the template."""
    if brief is not None:
        p = check(brief)
        if p:
            return 1, [MESSAGE] + refusal(brief), False
    if template != "software":
        return 1, [UNKNOWN_TEMPLATE.format(template=template)], False
    if brief is None:
        return 0, [f"{issue} Title", NO_BRIEF.format(id=issue)], True
    return 0, [f"{issue} Title"], True


def result_brief_brief(issue, actor, append, text, item_named=True):
    """(exit, lines, changed, steps). The order of DESIGN 5.1: append check, read text, brief check,
    then my_issue (GET /api/me only when --item is absent), then the PUT."""
    if append:
        return 2, [APPEND_WRONG], False, ["refuse append"]
    steps = ["read text"]
    p = check(text)
    if p:
        steps.append("refuse format")
        return 1, [MESSAGE] + refusal(text), False, steps
    if not item_named:
        steps.append("GET /api/me")
    steps.append("PUT")
    if actor != "pm":
        return 1, [PERMISSION], False, steps
    return 0, [f"Brief of {issue}: version 2"], True, steps


# --- the skill pointer lines (DESIGN 5.1, The skills) ---

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))))


def design_skill_blocks():
    """The four fenced markdown blocks between **The skills** and **Tests** in tools/pm/DESIGN.md."""
    with open(os.path.join(REPO, "tools/pm/DESIGN.md"), encoding="utf8") as f:
        design = f.read()
    part = design.split("**The skills**", 1)[1].split("**Tests**", 1)[0]
    return re.findall(r"```markdown\n(.*?)\n```", part, re.S)


def names_in_order(text):
    """The six names appear as a subsequence, in template order."""
    at = 0
    for name in names():
        i = text.find(name, at)
        if i < 0:
            return False
        at = i + len(name)
    return True


def skill_text(rel):
    with open(os.path.join(REPO, rel), encoding="utf8") as f:
        return f.read()


def skill_task_work():
    """(blocks, first line, six names in order, template named, present in the skill today)."""
    blocks = design_skill_blocks()
    b = blocks[0]
    skill = skill_text(".claude/skills/task-work/SKILL.md")
    return (len(blocks), b.splitlines()[0], names_in_order(b), "pm template brief" in b, b in skill)


def skill_pm_service():
    """(blocks, one table row, --brief -, six names, template named, skill row equals it today, today names template)."""
    blocks = design_skill_blocks()
    b = blocks[1]
    skill = skill_text(".claude/skills/pm-service/SKILL.md")
    today = [l for l in skill.splitlines() if l.startswith("| An issue |")]
    return (len(blocks), b.startswith("| An issue |") and b.endswith("|") and "\n" not in b, "--brief -" in b, names_in_order(b), "pm template brief" in b, today == [b], any("pm template brief" in l for l in today))


def skill_task_flow():
    """(blocks, prefixes, six names on both, template named on both, skill lines equal them today, today names template)."""
    blocks = design_skill_blocks()
    b16, b49 = blocks[2], blocks[3]
    skill = skill_text(".claude/skills/task-flow/SKILL.md")
    lines = skill.splitlines()
    today16 = [l for l in lines if l.startswith("4. `$PM dispatch")]
    today49 = [l for l in lines if l.startswith("- Before dispatching code")]
    return (len(blocks), b16.startswith("4. `$PM dispatch"), b49.startswith("- Before dispatching code"), names_in_order(b16), names_in_order(b49), "pm template brief" in b16 and "pm template brief" in b49, today16 == [b16], today49 == [b49], any("pm template brief" in l for l in today16 + today49))


def template_command(json_mode=False):
    if json_mode:
        return '{"sections":' + str([f'"{n}"' for n in names()]) + ',"template":...}'
    return TEMPLATE.splitlines()


# --- the ledger export/import model (core/src/ledger/export.rs:142, parse.rs:86) ---


def export_body(text):
    out = []
    fence = None
    for line in text.split("\n"):
        mark = next((m for m in ("```", "~~~") if line.lstrip().startswith(m)), None)
        if fence is None and mark:
            fence = mark
            out.append(line)
            continue
        if fence is not None and mark == fence:
            fence = None
            out.append(line)
            continue
        out.append(("#" + line) if (line.startswith("## ") and fence is None) else line)
    return "\n".join(out)


def import_sections(file_body):
    """Sections whose heading is `## ` at col 0 outside a closed code fence (a simplified parse.rs:86)."""
    sections, cur, fence = [], None, None
    for line in file_body.split("\n"):
        mark = next((m for m in ("```", "~~~") if line.lstrip().startswith(m)), None)
        if line.startswith("## ") and fence is None:
            if cur:
                sections.append(cur)
            cur = (line[3:], [])
            continue
        if cur:
            cur[1].append(line)
        if fence is None and mark:
            fence = mark
        elif fence is not None and mark == fence:
            fence = None
    if cur:
        sections.append(cur)
    return {n: "\n".join(b) for n, b in sections}


# --- cases ---

VALID = """### 背景
why
### 作业内容
work
### 参考资料·输入
refs
### 完成·交付条件
done
### 成果物·输出
out
### 边界
edge
"""

NOT_APPLICABLE = """### 背景
why
### 作业内容
work
### 参考资料·输入
不适用：无 COBOL 页面
### 完成·交付条件
不适用：工具任务
### 成果物·输出
files
### 边界
无
"""

CRLF = VALID.replace("\n", "\r\n")

HEADINGS = ["背景", "作业内容", "参考资料·输入", "完成·交付条件", "成果物·输出", "边界"]
MISSING = "\n".join(f"### {n}\nx" for n in HEADINGS) + "\n"


def without(*drop):
    return "\n".join(f"### {n}\nx" for n in HEADINGS if n not in drop) + "\n"


CASES = [
    # id, description, call, expected
    ("BR-001", "valid six sections", lambda: new_command(VALID), (0, ["T0009 Title"], True)),
    ("BR-002", "valid brief, one section says 不适用", lambda: new_command(NOT_APPLICABLE), (0, ["T0009 Title"], True)),
    ("BR-003", "valid brief with CRLF and trailing spaces on a heading", lambda: new_command(VALID.replace("\r\n", "\n").replace("### 背景\n", "### 背景  \r\n")), (0, ["T0009 Title"], True)),
    ("BR-004", "valid with a ###-deeper content heading", lambda: new_command(VALID.replace("work\n", "work\n#### note\n")), (0, ["T0009 Title"], True)),
    ("BR-005", "raw template, comments unfilled", lambda: new_command(TEMPLATE), (1, [MESSAGE] + [f"empty {n}" for n in HEADINGS] + [REMEDY], False)),
    ("BR-006", "free text 'a' (no heading at all)", lambda: new_command("a"), (1, [MESSAGE, "text before 背景: line 1"] + [f"missing {n}" for n in HEADINGS] + [REMEDY], False)),
    ("BR-007", "empty text", lambda: new_command(""), (1, [MESSAGE] + [f"missing {n}" for n in HEADINGS] + [REMEDY], False)),
    ("BR-008", "one section missing (边界)", lambda: new_command(without("边界")), (1, [MESSAGE, "missing 边界", REMEDY], False)),
    ("BR-009", "one section empty (作业内容)", lambda: new_command(VALID.replace("work\n", "\n")), (1, [MESSAGE, "empty 作业内容", REMEDY], False)),
    ("BR-010", "section with only a comment is empty", lambda: new_command(VALID.replace("work\n", "<!-- todo -->\n")), (1, [MESSAGE, "empty 作业内容", REMEDY], False)),
    ("BR-011", "one heading twice", lambda: new_command(VALID.replace("### 作业内容\nwork\n", "### 作业内容\nwork\n### 作业内容\nmore\n")), (1, [MESSAGE, "twice 作业内容", REMEDY], False)),
    ("BR-012", "two headings swapped (作业内容 before 背景)", lambda: new_command("### 作业内容\nwork\n### 背景\nwhy\n" + "\n".join(f"### {n}\nx" for n in HEADINGS[2:]) + "\n"), (1, [MESSAGE, "out of order 背景", REMEDY], False)),
    ("BR-013", "unknown ### heading", lambda: new_command(VALID + "### 计划\nx\n"), (1, [MESSAGE, "unknown heading ### 计划", REMEDY], False)),
    ("BR-014", "unknown ## heading inside content", lambda: new_command(VALID.replace("work\n", "work\n## 备注\n")), (1, [MESSAGE, "unknown heading ## 备注", REMEDY], False)),
    ("BR-015", "文字 before the first heading", lambda: new_command("前言\n" + VALID), (1, [MESSAGE, "text before 背景: line 1", REMEDY], False)),
    ("BR-016", "blank lines before the first heading are fine", lambda: new_command("\n\n" + VALID), (0, ["T0009 Title"], True)),
    ("BR-017", "text before + missing + unknown together", lambda: new_command("note\n### 背景\nwhy\n## x\ny\n"), (1, [MESSAGE, "text before 背景: line 1", "unknown heading ## x"] + [f"missing {n}" for n in HEADINGS[1:]] + [REMEDY], False)),
    ("BR-018", "pm new without --brief: made, with the warning line", lambda: new_command(None), (0, ["T0009 Title", "  ! no brief: pm result --item T0009 --section Brief - (pm template brief)"], True)),
    ("BR-019", "pm template brief plain prints the template", lambda: template_command(False), TEMPLATE.splitlines()),
    ("BR-020", "pm template brief --json names the six in order", lambda: [n for n in names()], HEADINGS),
    ("BR-021", "pm result --section Brief valid by PM (no --item: GET /api/me after the check)", lambda: result_brief_brief("T0001", "pm", False, VALID, item_named=False), (0, ["Brief of T0001: version 2"], True, ["read text", "GET /api/me", "PUT"])),
    ("BR-022", "pm result --section Brief malformed by PM: refused, nothing sent", lambda: result_brief_brief("T0001", "pm", False, "a"), (1, [MESSAGE, "text before 背景: line 1"] + [f"missing {n}" for n in HEADINGS] + [REMEDY], False, ["read text", "refuse format"])),
    ("BR-023", "pm result --section Brief valid by an author: CLI passes, service refuses by permission", lambda: result_brief_brief("T0001", "designer-a", False, VALID), (1, [PERMISSION], False, ["read text", "PUT"])),
    ("BR-024", "pm result --append --section Brief: wrong use, nothing read or sent", lambda: result_brief_brief("T0001", "pm", True, "x"), (2, ["The brief is written whole: pm result --item <issue> --section Brief -"], False, ["refuse append"])),
    ("BR-025", "pm brief of a fixed brief shows headings at col 0 and content indented", lambda: brief_command("### 背景\nwhy\n### 作业内容\nwork\n" + "\n".join(f"### {n}\nx" for n in HEADINGS[2:]) + "\n"), (["### 背景", "  why", "### 作业内容", "  work"] + sum(([f"### {n}", "  x"] for n in HEADINGS[2:]), []), 0)),
    ("BR-026", "pm brief of a fixed brief longer than 16 lines is whole", lambda: brief_command(MISSING.replace("x", "line one\nline two\nline three\n")), (sum(([f"### {n}", "  line one", "  line two", "  line three"] for n in HEADINGS), []), 0)),
    ("BR-027", "pm brief of an old brief: unchanged, cut at 16 with the more line", lambda: brief_command("\n".join(f"line {i}" for i in range(1, 20))), ([f"  line {i}" for i in range(1, 17)] + ["  … 3 more lines"], 3)),
    ("BR-028", "pm brief of an old brief that has a ## Notes heading only: old, unchanged, no flag", lambda: brief_command("x\n## Notes\ny"), (["  x", "  ## Notes", "  y"], 0)),
    ("BR-029", "pm brief flags a fixed brief with an empty section (written by the page)", lambda: brief_command(VALID.replace("work\n", "\n")), (["  ! brief: empty 作业内容", "### 背景", "  why", "### 作业内容", "### 参考资料·输入", "  refs", "### 完成·交付条件", "  done", "### 成果物·输出", "  out", "### 边界", "  edge"], 0)),
    ("BR-030", "pm brief flags and shows an unknown heading of a fixed brief", lambda: brief_command(VALID.replace("work\n", "work\n### 计划\nx\n")), (["  ! brief: unknown heading ### 计划", "### 背景", "  why", "### 作业内容", "  work", "### 计划", "  x", "### 参考资料·输入", "  refs", "### 完成·交付条件", "  done", "### 成果物·输出", "  out", "### 边界", "  edge"], 0)),
    ("BR-031", "pm show renders the same lines as pm brief (whole)", lambda: render(VALID.replace("work\n", "\n"))[0], ["  ! brief: empty 作业内容", "### 背景", "  why", "### 作业内容", "### 参考资料·输入", "  refs", "### 完成·交付条件", "  done", "### 成果物·输出", "  out", "### 边界", "  edge"]),
    ("BR-032", "export/import: a ### heading stays inside the Brief body, text unchanged", lambda: import_sections("## Brief\n\n" + export_body(VALID) + "\n## Result\n\nr\n")["Brief"].strip("\n") == VALID.strip("\n"), True),
    ("BR-033", "export/import: a ## heading inside a body would be escaped and changed (why level 3)", lambda: import_sections("## Brief\n\n" + export_body("## 背景\nwhy") + "\n## Result\n\nr\n")["Brief"].strip("\n") == "## 背景\nwhy", False),
    ("BR-034", "a valid brief keeps an internal blank line as two spaces; edge blanks trimmed", lambda: brief_command("### 背景\nwhy\n\nmore\n### 作业内容\nwork\n" + "\n".join(f"### {n}\nx" for n in HEADINGS[2:]) + "\n")[0][:4], ["### 背景", "  why", "  ", "  more"]),
    ("BR-035", "a column-0 ## line inside a code fence is still refused (unknown heading)", lambda: new_command(VALID.replace("work\n", "work\n```\n## 备注\n```\n")), (1, [MESSAGE, "unknown heading ## 备注", REMEDY], False)),
    ("BR-036", "an indented ## line is content, not a heading", lambda: new_command(VALID.replace("work\n", "work\n  ## indented\n")), (0, ["T0009 Title"], True)),
    ("BR-037", "pm new without --brief, unknown template: server refusal, no warning line, nothing made", lambda: new_command(None, template="nothing"), (1, ["There is no template nothing. There are: audit, delivery, docs, ops, software, sprint, tool."], False)),
    ("BR-038", "pm result --section Brief malformed without --item: no GET /api/me before the refusal", lambda: result_brief_brief("", "pm", False, "a", item_named=False), (1, [MESSAGE, "text before 背景: line 1"] + [f"missing {n}" for n in HEADINGS] + [REMEDY], False, ["read text", "refuse format"])),
    ("BR-039", "pm result --append --section Brief without --item: refused before text and my_issue", lambda: result_brief_brief("", "pm", True, "x", item_named=False), (2, ["The brief is written whole: pm result --item <issue> --section Brief -"], False, ["refuse append"])),
    ("BR-040", "task-work block of DESIGN 5.1 names the six sections and pm template brief; today's skill lacks it", skill_task_work, (4, "## The brief", True, True, False)),
    ("BR-041", "pm-service row of DESIGN 5.1 names the six sections and pm template brief; today's skill row lacks it", skill_pm_service, (4, True, True, True, True, False, False)),
    ("BR-042", "task-flow lines 16 and 49 of DESIGN 5.1 name the six sections and pm template brief; today's lines lack it", skill_task_flow, (4, True, True, True, True, True, False, False, False)),
]


def main():
    failed = 0
    for cid, desc, call, expected in CASES:
        got = call()
        ok = got == expected
        print(f"{'PASS' if ok else 'FAIL'} {cid} {desc}")
        if not ok:
            failed += 1
            print(f"  expected: {expected!r}")
            print(f"  got:      {got!r}")
    print(f"MODEL RESULT cases={len(CASES)} failed={failed}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
