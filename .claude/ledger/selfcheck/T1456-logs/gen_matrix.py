#!/usr/bin/env python3
"""Writes .claude/ledger/selfcheck/T1456-matrix.tsv: the combinations of the wake watchdog (DESIGN 6.1a) and the
row which answers each. Every WF row is a case of rule_model.py (run by run_rows.py); the none rows say why a
dimension cannot apply and where it was read."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import rule_model  # noqa: E402

DIMENSIONS = (
    "case WF-001..WF-128 | rule (a review | b returned | c doing lost/stale | d blocked | e merge/delivery | "
    "f todo high | g owner/assignee | order | helper/design/skills/cli) | item (issue | task | delivery | flag | "
    "line | design | owner) | condition (per rule) | age (below | at | above | unknown | n/a) | way (rule model | "
    "today probe | read code | none) | answer (WF-id or none: why). Every age rule has its below, at and above "
    "cell (a: 299/300/301, b: 599/600/601, c lost: 599/600/601, c stale: 119 min/120 min/121 min, d task: "
    "59 min/3600/3601, d flag pm/member: 59 min/3600/3601, d flag words: 61 min/3600/3601 (no 59-min cell), e joined: 59 min/3600/3601, BOX: 61 min/"
    "60 min/passed, f: 23 h 59 min/24 h/24 h 1 s). Since: rules 1,2,6,7 state change vs rules 3-5 flag time vs rule (c) LOST/STALE dispatch or last activity (WF-124) vs unknown/null (WF-112..117). "
    "Blocked waits: waits_for links open/over/waived/ended-before-block (WF-023..031), cut parts open (WF-045) / done after block (WF-122) / done before block (WF-126), Over = work::OVER (WF-105), task blocked under a blocked issue no line (WF-123). "
    "Rule 3 target-over: OVER state or issue through by sprint::is_through: doing issue with all tasks passed (WF-127 RESUME) vs merge-queue issue with an open task (WF-128 PAUSED). "
    "Lines: task key in what, issue/delivery/TODO-HIGH key empty (WF-120, WF-103, WF-119). Owner: issue owner, delivery always PM, TODO-HIGH owner from high_todo, MACHINE/GOAL and non-owner-record items empty (WF-100, WF-103, WF-125), release on retire (WF-096..102, WF-118, WF-119), owners() SELECT loads issue.owner and user.role into Owner for Lines::roles. "
    "Remedy: pm unblock (WF-121, WF-038, WF-042/043/088/091/093); rule 6 excluded under blocked issue (WF-123); pm start refusal '{issue} is blocked: ask the PM.' (work.rs:1165-1173). "
    "COBOL dimensions (dialect, level, redefined, LINKAGE, table, group, elementary, run, compiled, Java, check, "
    "graph, lint) are not applicable: this is the Rust PM service and CLI, no COBOL program is read or run (rows at "
    "the end)."
)

# id, rule, item, condition, age
META = [
    ("WF-001", "a review", "task", "in review, no reviewer assigned", "below 299s"),
    ("WF-002", "a review", "task", "in review, no reviewer assigned", "at 300s"),
    ("WF-003", "a review", "task", "in review, no reviewer assigned, free bob", "above 301s"),
    ("WF-004", "a review", "task", "in review, no reviewer, nobody free", "above 301s"),
    ("WF-005", "a review", "task", "in review, reviewer assigned", "above 26 h"),
    ("WF-006", "a review", "task", "reviewer-only task (no author), its turn, since=pass time", "above 301s"),
    ("WF-007", "a review", "task", "reviewer-only task before its turn", "above 301s"),
    ("WF-008", "a review", "task", "in review, no reviewer", "above 26 h"),
    ("WF-009", "b returned", "task", "returned, author assigned", "below 599s"),
    ("WF-010", "b returned", "task", "returned, author assigned", "above 601s"),
    ("WF-011", "b returned", "task", "returned, no author", "above 601s"),
    ("WF-012", "b returned", "task", "returned, author assigned, agent finished", "above 601s"),
    ("WF-013", "b returned", "task", "returned, agent finished", "below 599s"),
    ("WF-014", "b returned", "task", "reopened task (0 returns), no author", "above 601s"),
    ("WF-015", "b returned", "task", "returned, author assigned", "above 2 h 5 min"),
    ("WF-016", "c lost", "task", "doing, no agent linked", "at 600s"),
    ("WF-017", "c lost", "task", "doing, no agent linked", "above 601s"),
    ("WF-018", "c lost", "task", "doing, agent finished without hand-over", "n/a immediate"),
    ("WF-019", "c stale", "task", "doing, agent active quiet 30 min", "below 120 min"),
    ("WF-020", "c stale", "task", "doing, quiet, no test run", "above 121 min"),
    ("WF-021", "c stale", "task", "doing, quiet, test run going on", "above 121 min"),
    ("WF-022", "c nobody", "task", "doing, no author assignment", "n/a"),
    ("WF-023", "d blocked", "issue", "blocked, waits_for target done", "n/a"),
    ("WF-024", "d blocked", "issue", "blocked, waits_for target merge-queue", "n/a"),
    ("WF-025", "d blocked", "issue", "blocked, waits_for delivery pushed", "n/a"),
    ("WF-026", "d blocked", "issue", "blocked, waits_for delivery given up", "n/a"),
    ("WF-027", "d blocked", "issue", "blocked, waits_for target dropped", "n/a"),
    ("WF-028", "d blocked", "issue", "blocked, waits_for target doing", "n/a"),
    ("WF-029", "d blocked", "issue", "blocked, two links one done one open", "n/a"),
    ("WF-030", "d blocked", "issue", "blocked, link waived after block", "n/a"),
    ("WF-031", "d blocked", "issue", "blocked, link ended before block", "n/a"),
    ("WF-032", "d blocked", "issue", "T0003-style flag no target, no link", "unknown 10 d"),
    ("WF-033", "d blocked", "issue", "blocked no flag no link (decision)", "unknown 10 d"),
    ("WF-034", "d blocked", "task", "task blocked, author", "below 59 min"),
    ("WF-035", "d blocked", "task", "task blocked, author", "above 61 min"),
    ("WF-036", "d blocked", "task", "task blocked, no author", "above 61 min"),
    ("WF-037", "d blocked", "flag", "flag on_item open on doing issue", "above 61 min"),
    ("WF-038", "d blocked", "flag", "flag on_item issue state done (OVER, no tasks)", "n/a"),
    ("WF-039", "d blocked", "flag", "flag comment on doing issue", "above 61 min"),
    ("WF-040", "d blocked", "flag", "flag user=human on doing issue", "above 61 min"),
    ("WF-041", "d blocked", "flag", "flag user=pm on doing issue", "below 59 min"),
    ("WF-042", "d blocked", "flag", "flag user=pm on doing issue", "above 61 min"),
    ("WF-043", "d blocked", "flag", "flag words on task, author", "above 61 min"),
    ("WF-044", "d blocked", "flag", "flag no target on doing issue", "n/a"),
    ("WF-045", "d blocked", "issue", "blocked, child issue open", "n/a"),
    ("WF-046", "d blocked", "issue", "T1373 flag no target plus waits_for done: one line", "n/a"),
    ("WF-047", "d blocked", "issue", "blocked, open link and flag comment (precedence)", "n/a"),
    ("WF-048", "e merge", "issue", "merge-queue joined", "below 59 min"),
    ("WF-049", "e merge", "issue", "merge-queue joined, no open delivery", "above 61 min"),
    ("WF-050", "e merge", "issue", "merge-queue joined, open delivery B315", "above 61 min"),
    ("WF-051", "e merge", "issue", "merge-queue not joined", "above 61 min"),
    ("WF-052", "e merge", "issue", "merge-queue taken out (red), not joined", "above 61 min"),
    ("WF-053", "e merge", "delivery", "delivery open, stop_at", "below 61 min"),
    ("WF-054", "e merge", "delivery", "delivery open, stop_at then", "at 60 min"),
    ("WF-055", "e merge", "delivery", "delivery open, stop_at passed", "at 0"),
    ("WF-056", "e merge", "delivery", "delivery open, no stop_at", "n/a"),
    ("WF-057", "f todo", "issue", "high todo, no waits", "below 23 h 59 min"),
    ("WF-058", "f todo", "issue", "high todo, no waits", "at 24 h"),
    ("WF-059", "f todo", "issue", "high todo, no waits", "above 24 h 1 s"),
    ("WF-060", "f todo", "issue", "high todo, no waits", "above 24 h 1 min"),
    ("WF-061", "f todo", "issue", "high todo, waits_for open target", "above 25 h"),
    ("WF-062", "f todo", "issue", "high todo, waits_for done target", "above 25 h"),
    ("WF-063", "f todo", "issue", "high todo, after open target (not a wait)", "above 25 h"),
    ("WF-064", "f todo", "issue", "medium todo", "above 25 h"),
    ("WF-065", "f todo", "issue", "high, state doing (dispatched)", "above 25 h"),
    ("WF-066", "f todo", "issue", "high todo, claims missing", "above 25 h"),
    ("WF-067", "f todo", "issue", "high todo, imported (age from import)", "above 25 h"),
    ("WF-068", "f todo", "issue", "high todo, no next task", "above 25 h"),
    ("WF-069", "f todo", "issue", "high todo, open child issue", "above 25 h"),
    ("WF-070", "f todo", "issue", "high todo, since unknown 0", "unknown"),
    ("WF-071", "order", "design", "KINDS 40 order constraints", "n/a"),
    ("WF-072", "helper", "design", "how_long formatting", "n/a"),
    ("WF-073", "helper", "design", "WATCH table read back from DESIGN 6.1a", "n/a"),
    ("WF-074", "helper", "design", "KINDS list read back from DESIGN 6.1a", "n/a"),
    ("WF-075", "skills", "design", "seven skill blocks and old lines today", "n/a"),
    ("WF-076", "cli", "design", "show::wake kind column 13 (today 9)", "n/a"),
    ("WF-077", "b returned", "task", "returned task under a blocked issue (T1168-2)", "above 27 h"),
    ("WF-078", "a review", "task", "review task under a blocked issue", "above 301s"),
    ("WF-079", "a review", "task", "reviewer-only next task its turn, no reviewer", "below 300s"),
    ("WF-080", "a review", "task", "reviewer-only next task its turn, no reviewer (REVIEW only, not NOBODY)", "above 301s"),
    ("WF-081", "a review", "task", "reviewer-only task with reviewer assigned", "above 301s"),
    ("WF-082", "c nobody", "task", "author-role next task doing, no author (NOBODY only)", "above 301s"),
    ("WF-083", "b returned", "task", "returned, author assigned", "at 600s"),
    ("WF-084", "d blocked", "task", "task blocked, author", "at 3600s"),
    ("WF-085", "d blocked", "task", "task blocked, author", "above 3601s"),
    ("WF-086", "d blocked", "task", "task blocked, no author", "at 3600s"),
    ("WF-087", "d blocked", "flag", "flag user=pm on doing issue", "at 3600s"),
    ("WF-088", "d blocked", "flag", "flag user=pm on doing issue", "above 3601s"),
    ("WF-089", "d blocked", "flag", "flag user=member on doing issue", "below 59 min"),
    ("WF-090", "d blocked", "flag", "flag user=member on doing issue", "at 3600s"),
    ("WF-091", "d blocked", "flag", "flag user=member on doing issue", "above 3601s"),
    ("WF-092", "d blocked", "flag", "flag words on task, author", "at 3600s"),
    ("WF-093", "d blocked", "flag", "flag words on task, author", "above 3601s"),
    ("WF-094", "e merge", "issue", "merge-queue joined", "at 3600s"),
    ("WF-095", "e merge", "issue", "merge-queue joined, no open delivery", "above 3601s"),
    ("WF-096", "g owner", "issue", "blocked waits_for done, owner default PM", "n/a"),
    ("WF-097", "g owner", "issue", "blocked waits_for done, owner wen-ru", "n/a"),
    ("WF-098", "g owner", "task", "returned, author alice, owner PM", "n/a"),
    ("WF-099", "g owner", "task", "task blocked, no author, reviewer bob bound (not in_review) -> assignee -; owner PM", "n/a"),
    ("WF-100", "f todo", "issue", "high todo, owner wen-ru, no assignee", "above 25 h"),
    ("WF-101", "f todo", "issue", "high todo, next task has author assignee", "above 25 h"),
    ("WF-102", "g owner", "design", "owner set pm/member and refusals", "n/a"),
    ("WF-103", "helper", "design", "example of 8 readback", "n/a"),
    ("WF-104", "helper", "design", "order sentence readback", "n/a"),
    ("WF-105", "helper", "design", "two roles readback in DESIGN", "n/a"),
    ("WF-106", "g owner/assignee", "task", "in review, author and reviewer both open, reviewer unlinked", "above 601s"),
    ("WF-107", "g owner/assignee", "task", "in review, only the bound author open, no reviewer", "above 301s"),
    ("WF-108", "c lost", "task", "doing, no agent linked", "below 599s"),
    ("WF-109", "c stale", "task", "doing, quiet, no test run", "below 119 min"),
    ("WF-110", "c stale", "task", "doing, quiet, no test run", "at 120 min"),
    ("WF-111", "g owner/assignee", "task", "blocked task, author and reviewer both bound", "below 59 min"),
    ("WF-112", "d blocked", "flag", "flag user=pm on doing issue: since flag time vs state time", "above 60 min"),
    ("WF-113", "d blocked", "issue", "flag no target on doing issue: since state change vs flag time", "n/a"),
    ("WF-114", "d blocked", "issue", "imported old block no state change: since null", "unknown"),
    ("WF-115", "d blocked", "issue", "blocked waits_for target done: since state change", "n/a"),
    ("WF-116", "d blocked", "issue", "blocked open waits: since state change", "n/a"),
    ("WF-117", "d blocked", "task", "task blocked by pm block: since state change", "above 60 min"),
    ("WF-118", "g owner", "design", "owner release on retire and only_members: open -> PM, closed keep", "n/a"),
    ("WF-119", "g owner", "delivery", "delivery BOX line owner PM assignee -; delivery always PM", "at 0"),
    ("WF-120", "f todo", "issue", "TODO-HIGH item issue key empty both branches", "above 25 h"),
    ("WF-121", "d blocked", "design", "pm unblock ends flag, blocked -> doing, refusal without either", "n/a"),
    ("WF-122", "d blocked", "issue", "blocked, cut part done at or after the block: counting wait in rule 1", "n/a"),
    ("WF-123", "d blocked", "task", "task in state blocked under a blocked issue: no line of its own; issue line stands", "above 61 min"),
    ("WF-124", "c lost/stale", "task", "since of LOST unlinked (dispatch), LOST ended (last activity), STALE (last activity)", "n/a"),
    ("WF-125", "g owner/assignee", "line", "owner source: MACHINE/GOAL/no owner record -/-, TODO-HIGH from high_todo, non-TODO-HIGH todo issue empty", "n/a"),
    ("WF-126", "d blocked", "issue", "blocked, cut part done before the block: not counted -> rule 7 BLOCKED", "n/a"),
    ("WF-127", "d blocked", "flag", "flag on doing issue whose tasks all passed (sprint::is_through true): RESUME", "n/a"),
    ("WF-128", "d blocked", "flag", "flag on merge-queue issue with a task still open (not through): PAUSED", "n/a"),
]

# answer none: why (today probe / read code / no dimension)
EXTRA = [
    ("today probe", "wake", "all", "pm wake --all --json on the live service: no STALE-BLOCK, PUSH-WAIT, TODO-HIGH kind exists; T0918 BLOCKED with waits_for T0889 done; T1139 RESUME; T1406 merge-queue joined with no line; T1454-1 RETURNED immediate; 31 high todo with no open wait and no TODO-HIGH line", "none: today probe in rule-against-rows.log section 1; the change is the rule of 6.1a (answer rows WF-023, WF-046, WF-049, WF-011, WF-059)"),
    ("today probe", "wake", "incident", "pm show T1373 / T1454-1 / T1405-1 / T1338-3 / T1406 and sqlite read-only queries of the live DB", "none: today probe in rule-against-rows.log section 1; grounding only, no new behaviour today"),
    ("read code", "server", "route", "/api/wake passes Reader::wake through (server/src/lib.rs:1385-1398); no server product change", "none: no server change; server tests that assert wake order/lines updated with the code (DESIGN 6.1a Tests)"),
    ("read code", "core", "wake.rs", "one place for the thresholds (WATCH); in_review(task) (wake.rs:174) is shared by waits_for_reviewer (wake.rs:178) and Lines::roles on the same Owner/At of owners() (wake.rs:195-252) plus the high_todo map the TODO-HIGH rule fills (no todo issue loaded in owners(); a line with no owner record — MACHINE, GOAL — has empty owner/assignee); owners() SELECT (wake.rs:203-207 t1456) takes i.* from item only and grows to load issue.owner and the owner's user.role into the Owner record for Lines::roles, Reader::wake keeps the vector it gets at wake.rs:490 (three callers unchanged) — no assignee_of_task SQL copy and no second query; rule 3 target-over is work::OVER.contains(on_state) || on_kind=='issue' && sprint::is_through (main wake.rs:480-481; t1456 wake.rs:762-766): doing issue with all tasks passed RESUME (WF-127), merge-queue issue with an open task PAUSED (WF-128); blocked_lines replaces flag_lines + blocked branches of owner_lines/task_lines, carries the task key in every task line, uses pm state (rule 1), pm unblock (rules 3-5), pm resume/pm dispatch (rule 6), rule 1 counts open links and cut parts over at or after the block (a waived link to a doing target is STALE-BLOCK, WF-030; cut part over before the block does not count, WF-126), Over = work::OVER (eight states), rule 6 silent for a task in state blocked under a blocked issue (WF-123), rule 7 since = state change, rule (c) since = dispatch time for unlinked LOST (read.rs:468-470) or last activity max(heard, run_started, agent.last_write) (read.rs:476-478, wake.rs:1090-1091) for ended LOST and STALE; NOBODY gated by waits_for_reviewer/assignee; rule (f) item=issue, key=\"\" both branches, owner: {owner} — dispatch {task}, skips a task with an assignee", "WF-023..WF-046, WF-079..WF-082, WF-096..WF-101, WF-106, WF-107, WF-111, WF-120, WF-122..WF-128; DESIGN 6.1a; code task changes core/src/wake.rs, requests.rs (Form::Member), show issue owner, a migration at the next free number"),
    ("read code", "core", "work.rs rule 6", "pm dispatch refusal '{issue} is blocked: a task of it cannot be dispatched.' (work.rs:483-485); pm start refusal '{issue} is blocked: ask the PM.' (issue_is_doing, work.rs:1165-1173); DESIGN rule 6 names both and the issue's line rules 1,2,3,4,5,7", "none: refusal words read from work.rs; no new refusal; rule 6 excluded under blocked issue (WF-123); DESIGN 6.1a rule 6"),
    ("read code", "schema", "tables", "a migration at the next free number (0010 after main's 0009, core/migrations/0010.sql) adds issue.owner (TEXT, null = the member of role pm) on issue only; a delivery has no issue row and no owner column: owner always PM; 37 tables stay; wake line JSON gains owner/assignee fields", "WF-096..WF-099, WF-105, WF-106, WF-107, WF-111, WF-102, WF-119; DESIGN 3.3, 6.1a two roles"),
    ("read code", "core", "owner release", "release_owned (people.rs:333-339) is called by only_members (people.rs:295-317, a template load whose people.toml drops the member) and by write (people.rs:342-356, person retire): it sets owner null on the open issues (todo/doing/blocked/merge-queue) the member owns; closed issues keep the owner", "WF-118; DESIGN 6.1a two roles; core/tests/people.rs load/retire tests"),
    ("read code", "refusal", "owner set", "wake adds no refusal; `pm set <issue> owner=` refuses an unknown member (not_found 'There is no member {id}.') and a retired one (user_retired '{id} is retired.'), checked in set_fields before any row changes (requests.rs:524-542); it calls people::the_member(tx, id, None) (people.rs:666, words at people.rs:672; same words at Reader::person, members.rs:139-150) and refuses an agent row with active != 1 with the words of work::named (work.rs:852-862); a delivery keeps today's refusal (bad, requests.rs:478-481: 'B001 is no issue and no task: it has requests of its own.'); a task keeps 'owner of T0001-1 cannot be set here. These can: title, short.'", "WF-102; DESIGN 6.1a two roles and No refusal; code people.rs:404/666/672, members.rs:139-150, work.rs:852-862, requests.rs:461/478-481/524-542"),
    ("read code", "SURFACE", "notices", "SURFACE derivation matches kinds RETURNED/REVIEW/NOBODY unchanged; SURFACE stays right after NOBODY", "none: unchanged; core/tests/notices.rs sn_097 advances the clock 301 s for REVIEW and SURFACE (DESIGN 6.1a Tests)"),
    ("read code", "refusal", "wake", "Reader::wake only reads (no insert/update/set_item); the watchdog adds no refusal and no state change; hints are working commands: pm state, pm resume, pm dispatch exist; pm unblock is added to the CLI this task (Request::TakeFlag, POST /api/items/{id}/unflag, server/src/change.rs:54 route :131, core/src/change.rs:1029-1057 take_flag): ends the open 受阻 flag and a blocked item becomes doing; refused not_found '{item} 没有标记“受阻”。' when neither an open flag nor state blocked, before any change", "WF-121; DESIGN 6.1a Blocked (d) and No refusal from the wake; code change.rs take_flag, cli args/main, commands.txt session"),
    ("read code", "cut", "wake --all", "default cut stays 40 lines; header counts all; tail names pm wake --all; skills say read --all in the same round", "none: DESIGN 6.1a Order and the cut; but the skill lines are WF-075"),
    ("read code", "cli", "show::wake", "show::wake_line in cli/src/show.rs (kind 13, what item+key 18, owner 10, assignee 10, since 11; - for empty) is called by show::wake and show::report, so pm report lines gain the columns and the since time; example of 8 aligned to this format", "WF-076, WF-103, WF-119, WF-120; today show.rs:567 has {:<9} and report:1721 {:<9} without columns; commands.txt regenerated in the code task"),
    ("read code", "cli", "unblock", "args.rs Unblock { id, why } and main.rs post /api/items/{id}/unflag prints '{id} is unblocked'; permission may_flag (the PM always); tests: cli/tests/commands.txt runs it after pm block (T0001-1 is unblocked, state doing, second call refused) and core watchdog WF-121", "WF-121, WF-042/043/088/091/093, WF-038; DESIGN 6.1a hints and Tests"),
    ("read code", "skills", "four skills", "seven quoted blocks: pm-service wake (names pm unblock <id>) + new owner bullet, task-flow item 1 (names $PM unblock) + item 4 + new item 5, daily-scrum new bullet under 约束 (step 2 unchanged, not quoted), schedule wake table (STALE-BLOCK/BLOCKED/RESUME rows name $PM unblock <id>; old rows BLOCKED/RESUME, RETURNED/NOBODY, REVIEW today); old lines exist today", "WF-075; DESIGN 6.1a The skills; daily-scrum SKILL.md 约束; schedule SKILL.md 51-72"),
    ("none: COBOL", "run", "program", "no COBOL program is executed by tools/pm wake", "none: tool task (Rust PM service and CLI); COBOL dimensions do not apply (DESIGN 6.1a)"),
    ("none: COBOL", "compiled", "program", "no native compilation", "none: tool task; not applicable"),
    ("none: COBOL", "Java", "program", "no Java runtime or translation", "none: tool task; not applicable"),
    ("none: COBOL", "check", "analysis", "no cobaltite check/lint/graph; the 'check' here is pm check <delivery>, a PM command, in hints WF-023..WF-069", "none: not applicable to tools/pm; the CLI test of the hint texts is in WF-023..WF-069 and commands.txt"),
    ("none: COBOL", "dialect/level", "program", "no dialect, version or directive", "none: tool task; not applicable"),
    ("none: COBOL", "data kinds", "program", "elementary/group/table/redefined/LINKAGE do not apply; the data kinds here are issue/task/delivery/flag", "none: replaced by the item dimension above (issue/task/delivery/flag/design)"),
]


def main():
    ids = [c[0] for c in rule_model.CASES]
    meta_ids = [m[0] for m in META]
    assert ids == meta_ids, (len(ids), len(meta_ids), set(ids) ^ set(meta_ids))
    out = os.path.join(LEDGER, "selfcheck/T1456-matrix.tsv")
    with open(out, "w", encoding="utf8") as f:
        f.write("# " + DIMENSIONS + "\n")
        f.write("case\trule\titem\tcondition\tage\tway\tanswer\n")
        for cid, desc, _fn, _exp in rule_model.CASES:
            _cid, rule, item, cond, age = next(m for m in META if m[0] == cid)
            f.write(f"{cid}\t{rule}\t{item}\t{cond}\t{age}\trule model\t{cid}\n")
        for rule, item, cond, age, answer in EXTRA:
            f.write(f"-\t{rule}\t{item}\t{cond}\t{age}\t{'read code' if rule == 'read code' else ('today probe' if rule == 'today probe' else 'none')}\t{answer}\n")
    return out


if __name__ == "__main__":
    print(main())
