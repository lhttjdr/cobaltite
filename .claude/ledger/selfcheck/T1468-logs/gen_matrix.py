#!/usr/bin/env python3
"""Writes .claude/ledger/selfcheck/T1468-matrix.tsv: the combinations of the brief format (DESIGN 5.1) and what answers each.
Each cell is read from the design or tried by the model of rule_model.py; 'today' probes are the installed pm binary, read-only."""

import os

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))  # .claude/ledger

DIMENSIONS = (
    "brief_form (valid / missing / empty / twice / out of order / unknown / preamble / raw template / old brief / absent / CRLF / comment-only) | "
    "where (pm template brief, pm new, pm new --json, pm new --template nothing, pm result --section Brief, pm result --section Brief without --item, pm result --append --section Brief without --item, pm brief, pm brief --all, pm brief --json, pm show, pm show --json, human/API write, ledger export/import, pm dispatch, pm template load) | "
    "skill_pointer (task-work ## The brief, pm-service SKILL.md:46, task-flow SKILL.md:16 and :49) | "
    "who (PM, author/specialist, human/no token) | "
    "size (brief <=16 lines, >16 lines; old brief >16 lines) | "
    "way (today probe, rule model, read code) | "
    "answer (BR case id or none: why, with the rule)"
)

# what, where, who, size, way, answer
ROWS = [
    # creation with a good brief
    ("valid six sections", "pm new --brief -", "PM", "<=16 lines", "model BR-001; today read main.rs:531 (no check)", "BR-001"),
    ("valid, 不适用 lines", "pm new --brief -", "PM", "<=16 lines", "model BR-002", "BR-002"),
    ("valid, CRLF + trailing spaces", "pm new --brief -", "PM", "<=16 lines", "model BR-003", "BR-003"),
    ("valid, #### inside content", "pm new --brief -", "PM", "<=16 lines", "model BR-004", "BR-004"),
    ("valid, blank lines before first heading", "pm new --brief -", "PM", "<=16 lines", "model BR-016", "BR-016"),
    ("valid brief", "pm new (JSON answer)", "PM", "<=16 lines", "model exit 0; --json prints the service answer, no refusal", "BR-001"),
    # refusals at pm new, each problem alone
    ("raw template unfilled", "pm new --brief -", "PM", "17 lines", "model BR-005", "BR-005"),
    ("free text (old style)", "pm new --brief a", "PM", "1 line", "today commands.txt:35,646,688 (accepted); model BR-006", "BR-006"),
    ("empty text", "pm new --brief ''", "PM", "0 lines", "model BR-007", "BR-007"),
    ("missing 边界", "pm new --brief -", "PM", "<=16 lines", "model BR-008", "BR-008"),
    ("empty 作业内容", "pm new --brief -", "PM", "<=16 lines", "model BR-009", "BR-009"),
    ("comment-only section", "pm new --brief -", "PM", "<=16 lines", "model BR-010", "BR-010"),
    ("heading twice", "pm new --brief -", "PM", "<=16 lines", "model BR-011", "BR-011"),
    ("out of order (swapped pair)", "pm new --brief -", "PM", "<=16 lines", "model BR-012", "BR-012"),
    ("unknown ### heading", "pm new --brief -", "PM", "<=16 lines", "model BR-013", "BR-013"),
    ("unknown ## heading in content", "pm new --brief -", "PM", "<=16 lines", "model BR-014", "BR-014"),
    ("text before 背景", "pm new --brief -", "PM", "<=16 lines", "model BR-015", "BR-015"),
    ("several problems at once (order)", "pm new --brief -", "PM", "<=16 lines", "model BR-017", "BR-017"),
    ("malformed brief", "pm new (--json)", "PM", "1 line", "model exit 1: refusal JSON stdout, lines stderr, nothing sent", "BR-006"),
    ("malformed brief", "pm new --brief", "specialist", "1 line", "today probe: pm -t <specialist> new --template nothing --brief a -> permission; model: CLI format refusal first", "BR-006"),
    # absence of a brief
    ("no --brief at all", "pm new", "PM", "0 lines", "model BR-018; today commands.txt:37 (no warning line today)", "BR-018"),
    ("no --brief, unknown template", "pm new --template nothing", "PM", "0 lines", "today commands.txt:39 -> There is no template nothing (server refusal, no warning line); model BR-037", "BR-037"),
    # template command
    ("any", "pm template brief", "no token / no server", "17 lines", "today probe: exit 2 unrecognized subcommand; model BR-019", "BR-019"),
    ("any", "pm template brief --json", "no token / no server", "17 lines", "model BR-020", "BR-020"),
    # rewriting via pm result
    ("valid six sections", "pm result --item T#### --section Brief", "PM", "<=16 lines", "model BR-021", "BR-021"),
    ("malformed 'a'", "pm result --item T#### --section Brief", "PM", "1 line", "model BR-022 (nothing sent); today reachable only to server -> permission/conflict", "BR-022"),
    ("malformed 'a', no --item", "pm result --section Brief (no --item)", "PM", "1 line", "model BR-038: read text -> refuse format, no GET /api/me; today main.rs:415 calls my_issue first", "BR-038"),
    ("valid six sections", "pm result --item T#### --section Brief", "author/specialist", "<=16 lines", "today probe: specialist refused by permission; model: CLI passes, server permission refusal stays", "BR-023"),
    ("any", "pm result --append --section Brief", "PM", "any", "model BR-024 exit 2; today code main.rs:420 has no append check", "BR-024"),
    ("any, no --item", "pm result --append --section Brief (no --item)", "PM", "any", "model BR-039: refuse append before text read and my_issue; today main.rs:415 calls my_issue first", "BR-039"),
    ("valid six sections", "pm result --append --section Result", "PM", "any", "read main.rs:415-425: only section Brief is changed; Result append unchanged (old test commands.txt:168)", "none: not the Brief section; unchanged path (DESIGN 5.1: --append on the other sections is unchanged)"),
    # reading and rendering
    ("valid, <=16 lines", "pm brief", "author/specialist", "<=16 lines", "model BR-025", "BR-025"),
    ("valid, >16 lines", "pm brief / pm brief --all", "author/specialist", "18 lines", "model BR-026 whole, no cut", "BR-026"),
    ("valid, internal blank line", "pm brief", "author/specialist", "<=16 lines", "model BR-034", "BR-034"),
    ("valid", "pm brief --json", "author/specialist", "any", "read read.rs:230-314: brief.text raw, unchanged (no renderer)", "none: JSON carries the stored text; no parsing or truncation (DESIGN 5.1 --json unchanged)"),
    ("valid", "pm show / pm show --json", "any", "any", "model BR-031; --json raw sections unchanged (read show.rs:179 item)", "BR-031"),
    ("empty section, written by the page", "pm brief and pm show", "author/specialist", "<=16 lines", "model BR-029, BR-031 flags; human PUT /api/items/T0001/sections/Brief accepted (core requests.rs put_section unchanged)", "BR-029"),
    ("unknown heading, written by the page", "pm brief and pm show", "author/specialist", "<=16 lines", "model BR-030 flags", "BR-030"),
    ("old brief, >16 lines", "pm brief", "author/specialist", "19 lines", "model BR-027 as today; today probe: pm -t <specialist> brief on T1468-1 old brief shows indented text under ## Brief", "BR-027"),
    ("old brief with only ## Notes", "pm brief", "author/specialist", "3 lines", "model BR-028 old format, no flag", "BR-028"),
    ("existing briefs (all issues on main)", "pm brief / pm show", "any", "any", "read: no fixed heading -> old branch, byte-identical output; existing briefs not migrated", "BR-027"),
    ("no Brief section at all", "pm brief / pm show", "author/specialist", "0 lines", "read show.rs:1044-1053 (empty text -> no ## Brief line today and after)", "none: no Brief section stored; part() prints nothing (DESIGN 5.1 old path unchanged)"),
    # service side and other readers
    ("any text", "human/API POST /api/items or PUT section Brief", "human", "any", "read core/src/requests.rs:430-445, 614-710: stores text unchanged; no check in core (claims: CLI only)", "none: the service accepts any text by design (DESIGN 5.1, boundary); flagged on reading only"),
    ("valid fixed brief", "pm dispatch", "PM", "any", "read main.rs:540-560: dispatch prints the token line and notices, not the brief; unchanged", "none: dispatch carries no brief text; the agent reads it with pm brief (BR-025)"),
    ("any", "pm template load", "PM", "any", "read server/src/load.rs:148-158: only *.toml under tools/pm/templates; brief-template.md stays in tools/pm/cli and is embedded, not loaded", "none: template file is not a service template; no load change"),
    # ledger and docs
    ("valid fixed brief", "ledger export then import", "service", "any", "model BR-032: ### headings stay in the Brief body, text unchanged", "BR-032"),
    ("a ## heading in the body", "ledger export then import", "service", "2 lines", "model BR-033: escaped to ### and changed -> why the headings are ###", "BR-033"),
    ("valid fixed brief", "web issue page", "human", "any", "read web/src/issue.tsx:83, markdown.tsx:99: Markdown renders ### under ## Brief; web unchanged", "none: no web change; the stored text is valid Markdown (DESIGN 5.1)"),
    # the skills name the six sections and the template (DESIGN 5.1, The skills)
    ("pointer: six names + pm template brief", "task-work SKILL.md ## The brief", "author/specialist", "section", "model BR-040; today read: task-work SKILL.md lacks the section; test skills_point_at_the_brief_template", "BR-040"),
    ("pointer: six names + pm template brief", "pm-service SKILL.md:46", "PM", "1 row", "model BR-041; today read: line 46 lacks pm template brief; test skills_point_at_the_brief_template", "BR-041"),
    ("pointer: six names + pm template brief", "task-flow SKILL.md:16 and :49", "PM", "1 line each", "model BR-042; today read: lines 16 and 49 lack pm template brief; test skills_point_at_the_brief_template", "BR-042"),
    # valid programmes that look like refused ones: analog for a tool task
    ("valid with 不适用 in 完成·交付条件", "pm new --brief -", "PM", "<=16 lines", "model BR-002 accepted (a line saying why is content)", "BR-002"),
    ("old brief written before the change", "pm brief / pm show", "any", "any", "model BR-027, BR-028: old format not refused, not migrated", "BR-027"),
]


def main():
    cases = set()
    with open(os.path.join(LEDGER, "selfcheck/T1468-cases.tsv"), encoding="utf8") as f:
        for line in f:
            if line.strip() and not line.startswith("#"):
                cases.add(line.split("\t")[0])
    out = ["# dimensions: " + DIMENSIONS]
    out.append("brief_form\twhere\twho\tsize\tway\tanswer")
    bad = 0
    for row in ROWS:
        answer = row[-1]
        if answer.startswith("BR-") and answer not in cases:
            bad += 1
            print(f"no case {answer} for {row}")
        out.append("\t".join(row))
    path = os.path.join(LEDGER, "selfcheck/T1468-matrix.tsv")
    with open(path, "w", encoding="utf8") as f:
        f.write("\n".join(out) + "\n")
    print(f"matrix rows={len(ROWS)} bad={bad} -> {path}")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
