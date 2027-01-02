#!/usr/bin/env python3
"""Write selfcheck/T1466-matrix.tsv for T1466-1 (design of T1466), round 2.

Columns: suite, where, host_tz, session_env, day, before, after, way, answer.
Every row is one combination; the last column names the T1466 case row (TZ1..TZ19).
Day is the UTC instant of the run (YYYY-MM-DDTHH:MMZ); for the core tests the
synthetic clock START is used instead. Run from the ledger folder:
python3 selfcheck/T1466-logs/gen_matrix.py
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))  # .claude/ledger
OUT = os.path.join(ROOT, "selfcheck", "T1466-matrix.tsv")

DEV = "devbox UUID 215b6b09-ba77-41d6-92c1-1048233cb3b0"
FIXED = "commands-test-session"

CORE = [
    ("changes.rs", "no_change_is_without_history"),
    ("changes.rs", "a_request_sent_twice_is_done_once"),
    ("charts.rs", "the_history_of_the_old_files_is_kept_once"),
    ("charts.rs", "the_frozen_takeover_point_is_the_same_for_all_and_high"),
    ("chat.rs", "channels_and_their_ids"),
    ("chat.rs", "the_channel_list_orders_filters_and_caps"),
    ("chat.rs", "notice_inputs_and_no_notice"),
    ("chat.rs", "notices_of_every_kind_and_no_notice"),
    ("ledger.rs", "everything_is_taken_over"),
    ("ledger.rs", "while_the_files_rule_only_the_team_and_the_goals_are_changed_here"),
    ("ledger.rs", "a_backup_and_the_way_back_to_it"),
]
ZONES = [
    ("UTC", "fail", "TZ1", "model: host zone UTC fails at START; before probe before-utc-core.log; T1466-2 pin_zone"),
    ("Asia/Tokyo", "pass", "TZ2", "model: host zone JST; before probe before-tokyo-core.log"),
    ("unset (JST)", "pass", "TZ3", "model: devbox /etc/localtime JST; B314 devbox pm-rust-full.log"),
    ("America/Los_Angeles", "fail", "TZ4", "model: host zone LA; after child-process test the_machine_zone_is_not_used (T1466-2)"),
]

rows = []


def add(suite, where, host_tz, session_env, day, before, after, way, answer):
    rows.append((suite, where, host_tz, session_env, day, before, after, way, answer))


# 1. The 11 core zone-dependent tests x 4 host zones.
for f, test in CORE:
    for zone, before, answer, way in ZONES:
        add(f"pm-core {f}::{test}", f"core/tests/{f} + core/tests/support/zone.rs::pin_zone",
            zone, "not read by core tests", "START 1798700000 (synthetic)", before, "pass", way, answer)

# 2. CLI transcript: zone, session env, UTC instant of the run.
cli_where = "cli/tests/commands.rs::World + same_each_time; cli/tests/commands.txt"
cli_cases = [
    ("UTC", "unset", "2027-01-02T04:00Z", "fail", "TZ5", "model derive: session unset (line 901); with devbox session day_of 01-01 (line 916); before probe before-commands-utc.log"),
    ("Asia/Tokyo", "unset", "2027-01-02T04:00Z", "fail", "TZ6", "model derive: session unset (line 901); before probe before-commands-nosession.log"),
    ("unset (JST)", "unset", "2027-01-02T04:00Z", "fail", "TZ6", "model derive: session unset (line 901); host /etc/localtime JST"),
    ("America/Los_Angeles", "unset", "2027-01-02T04:00Z", "fail", "TZ5", "model derive: session unset and day_of 01-01; read"),
    ("Asia/Tokyo", DEV, "2027-01-02T04:00Z", "pass", "TZ7", "model derive: devbox session + day_of 01-02; live devbox probe before fix"),
    ("UTC", DEV, "2027-01-02T04:00Z", "fail", "TZ7", "model derive: day_of 01-01 (line 916); before probe before-commands-utc.log at 04:xx UTC"),
    ("UTC", DEV, "2027-01-02T12:00Z", "pass", "TZ7", "model derive: hour-dependent, UTC hour >= 09 gives day_of 01-02; read"),
    ("America/Los_Angeles", DEV, "2027-01-02T04:00Z", "fail", "TZ7", "model derive: day_of 01-01 (UTC hour < 17); read"),
    ("Asia/Tokyo", DEV, "2027-01-03T04:00Z", "fail", "TZ8", "model derive: day_of 01-03 titles differ; read"),
    ("UTC", FIXED, "2027-01-02T04:00Z", "fail", "TZ9", "model derive: session commands-test-session differs at line 901; read"),
    ("Asia/Tokyo", FIXED, "2027-01-02T04:00Z", "fail", "TZ9", "model derive: session differs at line 901; read"),
    ("unset (JST)", FIXED, "2027-01-02T04:00Z", "fail", "TZ9", "model derive: session differs at line 901; read"),
    ("America/Los_Angeles", FIXED, "2027-01-02T04:00Z", "fail", "TZ9", "model derive: session differs at line 901; read"),
    ("Asia/Tokyo", FIXED, "2027-01-03T04:00Z", "fail", "TZ8", "model derive: session and titles differ; read"),
    ("Asia/Tokyo", FIXED, "2027-01-01T04:00Z", "fail", "TZ8", "model derive: session differs (line 901); after fix today pair 2027-01-01 Sprint 01-01 replaced, stored 2100-01-01 Sprint 01-01 literal"),
    ("UTC", FIXED, "2027-12-31T04:00Z", "fail", "TZ8", "model derive: session and titles differ; read"),
    ("Asia/Tokyo", FIXED, "2028-01-01T04:00Z", "fail", "TZ8", "model derive: session differs, titles day 2028-01-01/02; read"),
    ("America/Los_Angeles", FIXED, "2027-01-03T04:00Z", "fail", "TZ8", "model derive: session differs; day_of 01-02 under LA at 04:00Z; read"),
    ("UTC", "unset", "2027-01-03T04:00Z", "fail", "TZ8", "model derive: day_of 01-02 titles match but session unset (line 901); read"),
    ("Asia/Tokyo", "unset", "2027-01-03T04:00Z", "fail", "TZ8", "model derive: day_of 01-03 and session unset; read"),
    ("UTC", DEV, "2027-01-03T04:00Z", "pass", "TZ8", "model derive: UTC hour < 09 gives day_of 01-02 and devbox session matches; read"),
    ("America/Los_Angeles", DEV, "2027-01-03T04:00Z", "pass", "TZ8", "model derive: LA at 04:00Z is 20:00 previous day, day_of 01-02, session matches; read"),
    ("UTC", "unset", "2027-01-01T04:00Z", "fail", "TZ8", "model derive: session unset and day_of 2026-12-31; read"),
    ("Asia/Tokyo", "unset", "2027-01-01T04:00Z", "fail", "TZ8", "model derive: session unset (line 901); read"),
]
for host, sess, day, before, answer, way in cli_cases:
    add("pm-cli commands a_session_of_each_command", cli_where, host, sess, day, before,
        "pass (pinned TZ+session, today/tomorrow pairs; T1466-2 runs under TZ=UTC and TZ=Asia/Tokyo)", way, answer)

# 3. PM_WRITE_SESSION regeneration: 2 hosts x 2 sessions x 3 days.
# Before fix diff 0 only when session is the baked devbox UUID and day_of is 2027-01-02.
REGEN = {
    ("UTC", FIXED, "2027-01-02T04:00Z"): "diff nonzero",
    ("UTC", FIXED, "2027-01-03T04:00Z"): "diff nonzero",
    ("UTC", FIXED, "2027-01-01T04:00Z"): "diff nonzero",
    ("UTC", DEV, "2027-01-02T04:00Z"): "diff nonzero",
    ("UTC", DEV, "2027-01-03T04:00Z"): "diff 0",
    ("UTC", DEV, "2027-01-01T04:00Z"): "diff nonzero",
    ("Asia/Tokyo", FIXED, "2027-01-02T04:00Z"): "diff nonzero",
    ("Asia/Tokyo", FIXED, "2027-01-03T04:00Z"): "diff nonzero",
    ("Asia/Tokyo", FIXED, "2027-01-01T04:00Z"): "diff nonzero",
    ("Asia/Tokyo", DEV, "2027-01-02T04:00Z"): "diff 0",
    ("Asia/Tokyo", DEV, "2027-01-03T04:00Z"): "diff nonzero",
    ("Asia/Tokyo", DEV, "2027-01-01T04:00Z"): "diff nonzero",
}
for (host, sess, day), before in REGEN.items():
    add("pm-cli commands PM_WRITE_SESSION=1", cli_where, host, sess, day,
        before, "diff 0 (planned updated commands.txt; real PM_WRITE_SESSION=1 run in T1466-2)",
        "model: simulate 7 dynamic lines from host/session/day", "TZ11")

# 4. Git dates (read: pm reads %ct only).
for host in ("UTC", "Asia/Tokyo", "America/Los_Angeles"):
    for day in ("2027-01-02T04:00Z", "2027-12-31T04:00Z"):
        add("pm-cli commands git dates", "cli/tests/commands.rs::git:22, notices.rs::git:28",
            host, FIXED, day,
            "committer date fixed (12-30 literal); author = run day (not printed)",
            "committer and author fixed 2026-12-30T12:00:00Z; 12-30 literal",
            "read: pm git reads use %ct only (search/sources.rs:300, leads/show.rs:209)", "TZ10")

# 5. The other 10 commands.rs tests under UTC and Asia/Tokyo.
OTHER = [
    "chat_inbox_read_marked_and_brief_json",
    "a_check_refuses_what_a_push_would_and_only_that",
    "without_an_answer_it_ends_with_3",
    "wrong_use_ends_with_2",
    "a_lost_answer_is_told_and_nothing_is_done_twice",
    "a_service_which_says_nothing_is_away",
    "few_lines_of_many_hits",
    "template_load_prints_a_roles_drift_and_succeeds_after",
    "person_show_prints_the_agent_type",
    "a_file_there_and_back",
]
for test in OTHER:
    for host in ("UTC", "Asia/Tokyo"):
        add(f"pm-cli commands {test}", "cli/tests/commands.rs", host, "inherited env", "2027-01-02T04:00Z",
            "pass", "pass (World pins TZ and session; base_command for all spawns)",
            "read: B314 pool UTC log commands binary 10 passed 1 failed; devbox 11 passed", "TZ13")

# 6. Lost-answer spawn at commands.rs:789.
for host in ("UTC", "Asia/Tokyo"):
    add("pm-cli LostAnswerSpawn", "cli/tests/commands.rs:789 world.base_command(address, words)",
        host, "unset", "2027-01-02T04:00Z", "pass", "pass (base_command calls zone::fix_env)",
        "read: no zone/session assertion in the lost-answer test; B314 UTC log passed", "TZ12")

# 7. notices.rs World under UTC, Asia/Tokyo and unset host TZ.
for host in ("UTC", "Asia/Tokyo", "unset (JST)"):
    for sess in ("unset", DEV):
        add("pm-cli notices", "cli/tests/notices.rs::World::new:64, World::command:105",
            host, sess, "2027-01-02T04:00Z", "pass",
            "pass (pin_zone before Service::start; fix_env on spawned pm; no output change)",
            "read: notices.rs has no clock/zone/session assertion; B314 UTC log 7 passed", "TZ12")

# 8. Other workspace binaries.
for host in ("UTC", "Asia/Tokyo"):
    if host == "UTC":
        before = "33/38 binaries green; 12 failed in 5 binaries (cli commands; core changes, charts, chat, ledger); 575 passed 12 failed in 36 captured test-result lines"
        way = "read: B314 pool-beside314-utc.log; model"
    else:
        before = "38/38 binaries, 596 passed, 0 failed (devbox Asia/Tokyo)"
        way = "read: B314 pm-rust-full.log; model"
    add("pm-server/api/unit workspace", "tools/pm workspace other binaries", host, "unset", "any",
        before, "expected 38/38 binaries 596/0 under both zones and host TZ unset (T1466-2 runs both; not yet measured)", way, "TZ13")

# 9. Web.
for host in ("UTC", "Asia/Tokyo"):
    add("web vitest", "tools/pm/web", host, "not read", "any",
        "196 passed, cobol.test.ts import error (devbox node_modules)",
        "196 passed, same failure; unchanged",
        "read: live run today under TZ=UTC and TZ=Asia/Tokyo (rule-against-rows.log TZ-WEB-*)", "TZ14")
add("web playwright", "tools/pm/web/e2e", "any", "not read", "any", "pass (B314 44/44)",
    "unchanged (no web code changed)", "read: chat.tsx dayLabel relative to now(), trial.py now()", "TZ15")
add("hooks node --test", "tools/pm/hooks", "any", "not read", "any", "pass (B314 9/9)",
    "unchanged", "read: no localtime assertion", "TZ15")
add("install_test.py", "tools/pm/install_test.py", "any", "not read", "any", "pass (B314 31/31)",
    "unchanged", "read: no localtime assertion", "TZ15")

# 10. Log label, diagnosis, product, refusal, midnight window.
add("B314 log record", ".claude/ledger/it/B314.md:221,225; selfcheck/B314-logs/pool-tz-tools-tests.log:2",
    "UTC label / Asia/Tokyo content", "unset", "2027-01-02T04:00Z", "label mismatch (hand-/shell-written TZ=UTC label; origin not established)",
    "corrected in B314.md; raw log unchanged", "read: pool-tz-tools-tests.log:2; before-commands-nosession.log", "TZ16")
add("B314 log content diagnosis", "cli/tests/commands.txt:901; cli/src/main.rs:614",
    "Asia/Tokyo", "unset", "2027-01-02T04:00Z", "fail line 901",
    "diagnosed: CLAUDE_CODE_SESSION_ID absent; fixed by pinned session",
    "live probe before-commands-nosession.log", "TZ16")
add("product/docs", "tools/pm/DESIGN.md 3.3, 4.4, 12, 12.1; tools/pm/core/src", "any", "not read", "any",
    "no product change", "unchanged; test-only + DESIGN 12.1 + Commands row + B314/B315 corrections",
    "read", "TZ17")
add("refusal", "none (test-only)", "any", "not read", "any", "none", "none", "read", "TZ18")
add("pm-cli MidnightWindow", "cli/tests/commands.rs same_each_time today once at session start",
    "any", FIXED, "crossing 00:00Z", "fail when the ~30 s session straddles 00:00 UTC (09:00 JST)",
    "accepted window: next-day pair after midnight can fail; test stays host-zone independent",
    "read: rule stated in DESIGN 12.1; not modeled", "TZ19")

keys = [(r[0], r[1], r[2], r[3], r[4]) for r in rows]
if len(keys) != len(set(keys)):
    dup = sorted({k for k in keys if keys.count(k) > 1})
    sys.exit("duplicate matrix rows: %s" % dup)

header = [
    "# dimensions: suite (core 11 zone tests, cli commands, cli spawns, cli notices, workspace, web vitest, playwright/hooks/install, log record, product/docs, refusal, midnight window) | where (file) | host_tz (UTC, Asia/Tokyo, unset JST, America/Los_Angeles) | session_env (unset, devbox UUID, commands-test-session, inherited/not read) | day (UTC instant YYYY-MM-DDTHH:MMZ; synthetic START for core tests) | before (before fix) | after (after fix) | way (model derive / read / live probe) | answer (TZ case row)",
    "# run / compiled / Java / check / graph: not applicable (tools/pm tests are cargo test, vitest, node --test, Playwright; no COBOL or product programs; DESIGN 12.1)",
    "\t".join(["suite", "where", "host_tz", "session_env", "day", "before", "after", "way", "answer"]),
]
with open(OUT, "w", encoding="utf-8") as f:
    f.write("\n".join(header) + "\n")
    for r in rows:
        f.write("\t".join(r) + "\n")
print(f"{len(rows)} rows, {len(set(keys))} distinct -> {OUT}")
