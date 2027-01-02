#!/usr/bin/env python3
"""Writes .claude/ledger/selfcheck/T1472-matrix.tsv: the combinations of progress, steps and next actor (DESIGN.md 9.16, 7.6,
8.1) and what answers each. Rule cells are tried by rule_model.py; web, API, CLI and layout cells are read from the design and
the named tests (the design task writes no product code)."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))  # .claude/ledger
sys.path.insert(0, HERE)
import rule_model  # noqa: E402

DIMENSIONS = (
    "source (no stand / old stand text / valid Progress first line / invalid first line / later line / another section / "
    "two sections / mirror system change / issue done / trailing spaces after % / 1000% / human by 您) | "
    "timing (report at or after base / before base / at == base / current task todo no assignment / todo with open "
    "assignment since / review by reviewer / review by author / not assignee / system user) | "
    "task & duty (authorful doing/review/todo; review-only verdict task docs review / ops verify with author empty; "
    "unknown template; missing task definition in template; todo + open author / reviewer assignment) | "
    "steps (done/doing/review/todo/out/skipped, out of order, delivery, none) | "
    "template pin (delivery template_version 1 while v2 exists: floor, duty, labels and holders from v1; fallback "
    "newest delivery template; unknown template) | "
    "next (doing author member / member role-only / no assignment; review reviewer / no reviewer; todo with/without "
    "open assignment; todo review-only with/without assignment; blocked multi-target 、 and field precedence "
    "item>words>user>comment; done not pushed queue with/without stop, planned only, carrier not open or ended link, "
    "no delivery; pushed; completed; delivery open with/without stop, push task; carried open; out; no tasks) | "
    "other readers (depends-open refusal hint with floor or counted report; exported task file progress: line with "
    "floor, counted report or done) | "
    "screen (board lane open/folded, board task card, issue page, delivery page, backlog row, task page, home) | "
    "way (model, read code, vitest, e2e, CLI space and = forms, pm-api, HTTP, today) | "
    "answer (PG case id, or none: why)"
)

# what, input, source, where, way, answer
ROWS = []


def row(what, inp, source, where, way, answer):
    ROWS.append((what, inp, source, where, way, answer))


# --- progress percent and source (the first line and who reported it) ---
row("no stand section", "study done, design doing; no Where it stands", "none", "board lane, issue page, backlog row, API", "model", "PG-001")
row("old stand text (no Progress line)", "Where it stands 'Done: design; Next: code'", "old text", "all three screens, API", "model", "PG-002")
row("valid report by current author during doing", "'Progress: 45%\\nDone: half', at 300 >= since 250, assignee author", "first line", "all three screens, API", "model", "PG-003")
row("reported above floor", "floor 10, report 45", "first line", "all three screens", "model", "PG-004")
row("reported below floor", "floor 40, report 30 by code author 周牧", "first line", "all three screens", "model", "PG-005")
row("reported = 0", "report 0 by assignee", "first line", "all three screens", "model", "PG-006")
row("reported = 100", "report 100 by assignee", "first line", "all three screens", "model", "PG-007")
row("report before current step began", "report at 199, cur.since 250", "time", "API", "model", "PG-008")
row("author report before submit; design in review (reviewer assignee)", "report 60 at 200, reviewer qin-yue assigned", "assignee", "API", "model", "PG-009")
row("report by non-assignee (PM) during doing", "report 45 by shen-yan; author liang-si", "assignee", "API", "model", "PG-010")
row("reviewer report during review", "design review since 100; qin-yue assigned reviewer; Progress: 55% at 300", "first line + review", "API", "model", "PG-011")
row("report while current task todo no assignment", "task todo, no open assignment, Progress: 45%", "no assignment", "API", "model", "PG-012")
row("issue done with old report", "all tasks done, file done, old Progress: 45%", "none (done wins)", "issue page, API", "model", "PG-013")
row("mirror import (change user server, system)", "Progress: 45% in imported stand; user server", "system user", "API", "model", "PG-014")
for cid, first in [("PG-015", "Progress: 101%"), ("PG-016", "Progress: -5%"), ("PG-017", "Progress: 45.5%"),
                   ("PG-018", "Progress:45%"), ("PG-019", "Progress: 45 %"), ("PG-020", "progress: 45%"),
                   ("PG-021", "Progress: 45"), ("PG-022", "进度：45%"), ("PG-023", "Progress: 45% done")]:
    row("invalid first line", repr(first), "parse", "API", "model", cid)
row("leading spaces/tab before line", "' \\tProgress: 45%'", "parse (trim)", "API", "model", "PG-024")
row("CRLF first line", "'Progress: 45%\\r\\nx'", "parse (trim CR)", "API", "model", "PG-025")
row("Progress line on a later line only", "'Done: half\\nProgress: 45%'", "first line only", "API", "model", "PG-026")
row("two Progress lines", "first 45, second 70", "first line only", "API", "model", "PG-027")
row("Progress line in another section", "section Result starts 'Progress: 45%'", "Where it stands only", "API", "read", "PG-028")
row("two sections named Where it stands", "first position 45, second 70", "first in position order", "API", "model", "PG-029")
row("same text written again (no change)", "stand time 199 < cur.since 250", "time", "API", "model", "PG-030")
row("unknown template", "no template row; task doing", "floor 0", "API", "model", "PG-031")
row("percent with leading zeros", "'Progress: 045%'", "parse", "API", "model", "PG-032")
row("human assignee report", "assignment user human, change user human kind human -> by 您", "by", "API", "model", "PG-112")
row("human reporter display", "by 您 shown plain, no link/badge", "component", "all three screens", "read", "PG-088")

# --- steps ---
row("skipped/out task not a step", "study out, design done, code doing, unit todo", "steps", "all three screens", "model", "PG-033")
row("delivery steps", "B315 5 tasks: 2 done, it doing, 2 todo", "steps", "delivery page, board lane, API", "model", "PG-034")
row("out-of-order tasks", "task 1 todo, task 2 doing", "current", "all three screens", "model", "PG-035")
row("no tasks, open issue", "tasks []", "steps 0/0, next", "issue page, API", "model", "PG-036")
row("closed old issue without tasks", "file done, tasks []", "percent 100, next", "issue page, API", "model", "PG-037")

# --- next actor ---
row("current task doing, author member", "holder 梁思", "next", "board lane, issue page, backlog row", "model", "PG-038")
row("current task doing, role-only holder (mirror)", "holder user null, role_label 设计师", "next", "board lane, API", "model", "PG-039")
row("current task doing, no open author", "doing without assignment", "next", "all three screens", "model", "PG-040")
row("current task review, reviewer member", "holder 秦岳", "next", "all three screens", "model", "PG-041")
row("current task review, no reviewer", "review without reviewer assignment", "next", "all three screens", "model", "PG-042")
row("current task todo", "study/design done, code todo", "next", "all three screens", "model", "PG-043")
row("issue todo", "all four tasks todo", "next", "board lane, backlog row, API", "model", "PG-044")
row("blocked for item", "flag for.item T1125", "next", "all three screens", "model", "PG-045")
row("blocked for human", "flag for.user human", "next", "all three screens", "model", "PG-046")
row("blocked for member", "flag for.user zhou-mu", "next", "all three screens", "model", "PG-047")
row("blocked for words", "flag for.words 测试机", "next", "all three screens", "model", "PG-048")
row("blocked for comment", "flag for.comment 5120", "next", "all three screens", "model", "PG-049")
row("blocked without for", "flag for []", "next", "all three screens", "model", "PG-050")
row("flag at the issue copied to open task", "issue flag item T1125, design doing", "next", "all three screens", "model", "PG-051")
row("done not pushed, open delivery B315 with stop 18:23", "carrier B315 stop_at 18:23", "next", "完成未推送 lane, issue page, backlog", "model", "PG-052")
row("done not pushed, open delivery B312 without stop", "carrier B312 stop_at null", "next", "完成未推送 lane, issue page, backlog", "model", "PG-053")
row("done not pushed, planned link only", "contains planned=1", "next", "完成未推送 lane", "model", "PG-054")
row("done not pushed, no delivery", "not_pushed, no contains", "next", "完成未推送 lane", "model", "PG-055")
row("done pushed", "pushed set", "next", "board, issue page", "model", "PG-056")
row("done closed without push", "file done, no pushed, no not_pushed", "next", "issue page, API", "model", "PG-057")
row("open delivery B315, it doing, stop 18:23", "B315 it holder 袁满", "next", "delivery lane, issue page", "model", "PG-058")
row("open delivery, first task todo, stop", "B315-1 todo, stop 18:23", "next", "delivery lane, API", "model", "PG-059")
row("open delivery, push task todo, stop", "B315-5 push todo, stop 18:23", "next", "delivery lane, issue page", "model", "PG-060")
row("open delivery without stop", "B312 open, stop_at null, it doing", "next", "delivery lane, API", "model", "PG-061")
row("delivery pushed", "B315 pushed", "next", "board, issue page", "model", "PG-062")
row("open issue carried by open delivery with stop", "reopened issue, carrier B315 stop 18:23", "next + hard stop", "all three screens", "model", "PG-063")
row("open issue with planned link only", "planned contains only", "next (no suffix)", "all three screens", "model", "PG-064")
row("out issue", "dropped", "next", "issue page, API", "model", "PG-065")
row("open issue, every task out", "all tasks out", "next", "issue page, API", "model", "PG-066")
row("blocked + open delivery hard stop", "flag T1125, carrier B315 stop 18:23", "next + stop", "all three screens", "model", "PG-067")
row("delivery review without reviewer + stop", "B315-1 review, no reviewer, stop 18:23", "next + stop", "delivery lane, issue page", "model", "PG-068")

# --- round 2: todo + open assignment, waits, carrier, boundaries, items ---
row("todo review-only task no assignment", "docs review todo, author empty -> PM 派评审", "duty reviewer", "all three screens", "model", "PG-095")
row("todo review-only task open reviewer assignment", "docs review todo, reviewer 白桦 -> 评审 白桦", "duty reviewer + holder", "all three screens", "model", "PG-096")
row("todo review-only task report counts", "reviewer assignment since 250, stand 55% at 300 -> agent 55 by 白桦", "time base assignment.since", "API, all three screens", "model", "PG-097")
row("todo review-only task report before assignment", "stand at 200 < assignment.since 250 -> step", "time base", "API", "model", "PG-098")
row("todo author task with open author assignment", "dispatch before start, author 梁思 -> 作者 梁思", "duty author + holder", "all three screens", "model", "PG-099")
row("todo author task report counts", "author assignment since 250, stand 45% at 300 -> agent 45", "time base assignment.since", "API, all three screens", "model", "PG-100")
row("todo author task report before assignment", "stand at 200 < assignment.since 250 -> step", "time base", "API", "model", "PG-101")
row("todo author task report by other user", "assignment liang-si, stand by shen-yan -> step", "assignee", "API", "model", "PG-102")
row("unknown template todo", "no template row, cur todo -> PM 派工", "duty defaults author", "all three screens", "model", "PG-103")
row("missing task definition todo", "template lacks ghost -> PM 派工", "duty defaults author", "all three screens", "model", "PG-104")
row("waits two targets joined", "flag for [item T1125, user zhou-mu] -> 等 T1125、周牧", "join 、", "all three screens", "model", "PG-105")
row("waits precedence item over words", "one WaitsFor item T1125 + words 测试机 -> 等 T1125", "precedence item", "all three screens", "model", "PG-106")
row("waits precedence words over user", "one WaitsFor words 测试机 + user zhou-mu -> 等 测试机", "precedence words", "all three screens", "model", "PG-107")
row("waits precedence user over comment", "one WaitsFor user zhou-mu + comment 5120 -> 等 周牧", "precedence user", "all three screens", "model", "PG-108")
row("done not pushed carrier not open", "contains link to delivery given_up -> PM 开交付", "carrier open only", "完成未推送 lane", "model", "PG-109")
row("done not pushed ended contains link", "contains link until not null -> PM 开交付", "carrier open only", "完成未推送 lane", "model", "PG-110")
row("report at exactly cur.since", "cur.since 250, stand at 250 -> agent", "boundary >=", "API", "model", "PG-111")
row("invalid first line 1000%", "Progress: 1000% -> step", "parse 1-3 digits", "API", "model", "PG-113")
row("trailing spaces after %", "Progress: 45%   -> 45", "parse trim", "API", "model", "PG-114")
row("GET /api/items issue progress agent", "issue doing stand 45 -> item progress 45", "item progress same as screens", "CLI show/list/brief, API", "model", "PG-115")
row("GET /api/items delivery progress agent", "delivery B315 it doing stand 70 (floor 60) -> item progress 70", "item progress same as screens", "CLI show/list, API", "model", "PG-116")
row("api write! list gains new types", "ProgressSource StepMark Progress Steps added; types.ts regenerated", "types", "pm-api -> web/api/types.ts", "read", "PG-117")
row("delivery template_version pin", "d.template_version else newest delivery template version; delivery() picks the pinned template for labels and holders, same version as progress::of", "Whole.template_version", "core", "read", "PG-118")
row("delivery pinned v1 while v2 exists (pin)", "template_version 1, v2 weights differ (itdesign 40 vs 20), merge todo author_empty -> floor 40 (v1), duty reviewer from v1, PM 派评审", "pin template", "delivery page, API, all three screens", "model", "PG-121")
row("depends-open refusal hint", "floor 10/0 without stand, 45 with a counted report -> same percent as progress::of", "same rule", "core work.rs refusal", "model", "PG-122")
row("exported task file progress: line", "floor 40 after design pass, 45 with counted report, 100 done -> same percent as progress::of", "same rule", "ledger export", "model", "PG-123")
row("backlog grid placement", ".row .progress-cell { grid-column: 3 / -1; grid-row: 2 }; sub-rows untouched; sample at 1798867200", "layout", "backlog, e2e", "read", "PG-119")

# --- CLI pm stands --percent ---
row("pm stands --percent 45 TEXT", "text Done: x", "prepends Progress: 45%", "CLI PUT section", "model", "PG-069")
row("--percent 0, 100, 045", "accepted", "validation", "CLI", "model", "PG-070")
row("--percent 101, -1 (space and = form), 45.5, abc, empty, +45, 1000", "refused exit 2, exact message, before any request; allow_hyphen_values", "validation", "CLI", "model", "PG-071")
row("clap arg percent allow_hyphen_values", "--percent -1 and --percent=-1 reach the arm", "arg", "CLI binary", "read", "PG-120")
row("pm stands TEXT without --percent", "text unchanged (existing commands.txt lines)", "CLI", "CLI", "model", "PG-072")
row("--percent with body that already has a Progress line", "prepend 50 before body's 40; parser reads 50", "CLI + parse", "CLI, API", "model", "PG-073")
row("--percent 50 - (stdin)", "validate before stdin and GET", "CLI", "CLI", "model", "PG-074")
row("skills name --percent and Progress line", "task-work SKILL.md, pm-service SKILL.md", "docs", "skills", "read", "PG-075")

# --- API, types, web, layout ---
row("pm-api types", "Progress, ProgressSource, Steps, StepMark; Card/IssueRow/Issue fields", "types", "pm-api -> web/api/types.ts", "read", "PG-076")
row("GET /api/board show=issues and show=tasks", "cards carry progress/next of the issue", "API", "server, core", "read", "PG-077")
row("GET /api/backlog", "sprints/backlog/not_pushed rows carry progress/next", "API", "server, core", "read", "PG-078")
row("GET /api/issues/{id}", "issue and delivery carry progress/next", "API", "server, core", "read", "PG-079")
row("GET /api/items progress (pm show/list/brief)", "equals Progress.percent: floor 10 without stand, agent 45 with report", "item progress", "CLI, API", "model", "PG-080")
row("charts and points (and hours left from points)", "unchanged; templates::progress kept for floor and points; Place::progress removed", "read code", "charts/points", "read", "PG-081")
row("ProgressBlock DOM (agent report)", "progressbar 进度 aria 0/100/now, 45%, 自评 · 梁思 + when(1798867200), ticks, 2/4, next", "component", "board, issue page, backlog", "read", "PG-082")
row("ProgressBlock DOM (step floor)", "按步骤 with title 按已通过步骤的模板权重", "component", "board, issue page, backlog", "read", "PG-082")
row("board lane head open and folded", "block always visible; 完成 n/N removed from .count", "screen", "board", "read", "PG-083")
row("board task card", "fields unchanged; no duplicate bar", "screen", "board show=tasks", "read", "PG-084")
row("issue page 任务 section", "block above table; heading without 完成 n/N; delivery 2/5", "screen", "issue page", "read", "PG-085")
row("backlog row", "block after title; sub-rows unchanged", "screen", "backlog", "read", "PG-086")
row("no new fetch", "same GETs as today; reporter plain text", "network", "board, issue page, backlog", "read", "PG-087")
row("reporter rendering", "agent name plain, human 您, no link/badge (C6 badge query unchanged)", "component", "all three screens", "read", "PG-088")
row("Playwright layout 1440 and 720", "bar fill proportional; .row progress-cell row 2 cols 3/-1; wrap inside lane/row; 移动 not overlapped; sample at 1798867200", "layout", "e2e", "read", "PG-089")
row("trial.py sample + e2e progress.spec.ts", "sample carries progress/next, T0001 at=1798867200", "fixture", "e2e", "read", "PG-090")
row("existing fixtures and tests", "fixture.ts row/lane/delivery; types.ts; screens/roles tests", "tests", "vitest", "read", "PG-091")
row("live refresh 5 s", "new report appears without reload", "poll", "web", "read", "PG-092")
row("task page", "unchanged (no block)", "screen", "task page", "read", "PG-093")
row("home", "unchanged (deliveries already 完成 n/N)", "screen", "home", "read", "PG-094")


def main():
    cases = {}
    path_cases = os.path.join(LEDGER, "selfcheck/T1472-cases.tsv")
    if os.path.exists(path_cases):
        with open(path_cases, encoding="utf8") as f:
            for line in f:
                if line.strip() and not line.startswith("#"):
                    cases[line.split("\t")[0]] = line
    model_ids = set(rule_model.CASES)
    out = ["# dimensions: " + DIMENSIONS, "what\tinput\tsource\twhere\tway\tanswer"]
    bad = 0
    for r in ROWS:
        answer = r[-1]
        if answer.startswith("PG-") and answer not in model_ids:
            bad += 1
            print(f"no model case {answer} for {r}")
        out.append("\t".join(r))
    path = os.path.join(LEDGER, "selfcheck/T1472-matrix.tsv")
    with open(path, "w", encoding="utf8") as f:
        f.write("\n".join(out) + "\n")
    print(f"matrix rows={len(ROWS)} bad={bad} -> {path}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
