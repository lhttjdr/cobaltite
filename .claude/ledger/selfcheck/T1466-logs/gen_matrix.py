#!/usr/bin/env python3
"""Write selfcheck/T1466-matrix.tsv for T1466-1 (design of T1466).

Columns: suite, where, host_tz, session_env, day, before, after, way, answer.
Every row is one combination; the last column names the T1466 case row (TZ1..TZ18).
Run from the ledger folder: python3 selfcheck/T1466-logs/gen_matrix.py
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))  # .claude/ledger
OUT = os.path.join(ROOT, "selfcheck", "T1466-matrix.tsv")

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
    ("UTC", "fail", "TZ1", "model; before fix live probe (baked 702ca0e3a6)"),
    ("Asia/Tokyo", "pass", "TZ2", "model; before fix live probe (baked 702ca0e3a6)"),
    ("unset (JST)", "pass", "TZ3", "model (devbox /etc/localtime is JST); before fix live probe by B314"),
    ("America/Los_Angeles", "fail", "TZ4", "read: day_of uses the host zone before pin"),
]

rows = []


def add(suite, where, host_tz, session_env, day, before, after, way, answer):
    rows.append((suite, where, host_tz, session_env, day, before, after, way, answer))


# 1. The 11 core tests x 4 host zones.
for f, test in CORE:
    for zone, before, answer, way in ZONES:
        add(f"pm-core {f}::{test}", f"core/tests/{f} + core/tests/support/mod.rs::pin_zone",
            zone, "not read by core tests", "2027-01-02 (START 1798700000)", before, "pass", way, answer)

# 2. CLI transcript: zone, session env, day.
cli_where = "cli/tests/commands.rs::World + same_each_time; cli/tests/commands.txt"
cli_cases = [
    ("UTC", "unset", "2027-01-02", "fail", "TZ5", "model; before fix live probe (line 916 when session is set, line 901 when unset)"),
    ("Asia/Tokyo", "unset", "2027-01-02", "fail", "TZ6", "model; before fix live probe"),
    ("Asia/Tokyo", "devbox UUID 215b6b09-ba77-41d6-92c1-1048233cb3b0", "2027-01-02", "pass", "TZ7", "model; live probe devbox before fix"),
    ("UTC", "devbox UUID 215b6b09-ba77-41d6-92c1-1048233cb3b0", "2027-01-02", "fail", "TZ7", "model (before fix)"),
    ("UTC", "unset", "2027-01-03", "fail", "TZ8", "model"),
    ("Asia/Tokyo", "unset", "2027-01-03", "fail", "TZ8", "model"),
    ("unset (JST)", "unset", "2027-01-03", "fail", "TZ8", "model"),
    ("Asia/Tokyo", "commands-test-session", "2027-01-01", "fail", "TZ8", "model; TZ-COLLIDE-01 (stored Sprint 01-01 vs today)"),
    ("UTC", "commands-test-session", "2027-12-31", "fail", "TZ8", "model"),
    ("Asia/Tokyo", "commands-test-session", "2028-01-01", "fail", "TZ8", "model"),
    ("America/Los_Angeles", "commands-test-session", "2027-01-03", "fail", "TZ8", "model"),
    ("UTC", "commands-test-session", "2027-01-02", "fail", "TZ9", "model after fix (pinned TZ and fixed session)"),
    ("Asia/Tokyo", "commands-test-session", "2027-01-02", "fail", "TZ9", "model after fix (pinned TZ and fixed session)"),
]
for host, sess, day, before, answer, way in cli_cases:
    add("pm-cli commands a_session_of_each_command", cli_where, host, sess, day, before, "pass", way, answer)

# 3. PM_WRITE_SESSION regeneration.
for host in ("UTC", "Asia/Tokyo"):
    for day in ("2027-01-02", "2027-01-03", "2027-01-01"):
        add("pm-cli commands PM_WRITE_SESSION=1", cli_where, host, "commands-test-session", day,
            "diff 0 after update", "writes the same normalized transcript (7 changed lines once)", "model", "TZ11")

# 4. Git author/committer dates in commands.rs World::new.
for host in ("UTC", "Asia/Tokyo", "America/Los_Angeles"):
    for day in ("2027-01-02", "2027-12-31"):
        add("pm-cli commands git dates", "cli/tests/commands.rs::git (GIT_COMMITTER_DATE + GIT_AUTHOR_DATE)",
            host, "commands-test-session", day, "committer fixed; author = run day", "both fixed to 2026-12-30T12:00:00Z; (doc, 12-30) literal", "model", "TZ10")

# 5. notices.rs and other CLI worlds.
for host in ("UTC", "Asia/Tokyo"):
    for sess in ("unset", "devbox UUID"):
        add("pm-cli notices", "cli/tests/notices.rs::World::command", host, sess, "2027-01-02",
            "pass (no session assertion)", "pass; fixed TZ and session", "model; UTC log green today", "TZ12")

# 6. Other tools/pm workspace tests and web.
for host in ("UTC", "Asia/Tokyo"):
    add("pm-server/api/unit workspace", "tools/pm workspace other binaries", host, "unset", "any",
        "pass (B314 UTC log: 12 failures all in the 4 listed binaries)", "pass 596/0 38 binaries", "read B314 logs + model", "TZ13")
    add("web vitest", "tools/pm/web", host, "unset", "2027-01-02",
        "196 passed, cobol.test.ts import error", "196 passed, same failure; unchanged", "live run today both zones", "TZ14")
add("web playwright", "tools/pm/web/e2e", "any", "unset", "any", "pass (B314)", "unchanged (no web code changed)", "read code: dayLabel relative to now(), trial.py now()", "TZ15")
add("hooks node --test", "tools/pm/hooks", "any", "unset", "any", "pass (B314)", "unchanged", "read: no localtime assertion", "TZ15")
add("install_test.py", "tools/pm/install_test.py", "any", "unset", "any", "pass (B314)", "unchanged", "read: no localtime assertion", "TZ15")

# 7. Log label and docs/product.
add("B314 log record", ".claude/ledger/it/B314.md; selfcheck/B314-logs/pool-tz-tools-tests.log",
    "UTC header / Asia/Tokyo content", "unset", "2027-01-02", "label mismatch", "corrected in B314.md; raw log unchanged", "read log + before-commands-nosession.log", "TZ16")
add("B314 log content diagnosis", "cli/tests/commands.txt:901; cli/src/main.rs:614",
    "Asia/Tokyo", "unset", "2027-01-02", "fail", "diagnosed: CLAUDE_CODE_SESSION_ID absent on pool; fixed in TZ7/TZ12", "live probe before fix", "TZ16")
add("product/docs", "tools/pm/DESIGN.md 3.3, 4.4, 12, 12.1; tools/pm/core/src", "any", "unset", "any",
    "no product change", "unchanged; test-only + DESIGN 12.1 + B314.md", "read", "TZ17")
add("refusal", "none (test-only)", "any", "unset", "any", "none", "none", "read", "TZ18")

# uniqueness of combination + answer validity.
keys = [(r[0], r[1], r[2], r[3], r[4]) for r in rows]
if len(keys) != len(set(keys)):
    dup = sorted({k for k in keys if keys.count(k) > 1})
    sys.exit("duplicate matrix rows: %s" % dup)

header = [
    "# dimensions: suite (core 11 zone tests, cli commands, cli notices, server/unit, web vitest, playwright/hooks/install, log record, product/docs, refusal) | where (file) | host_tz (UTC, Asia/Tokyo, unset JST, America/Los_Angeles) | session_env (unset, devbox UUID, commands-test-session, not read) | day (2027-01-02, 2027-01-03, 2027-01-01, 2027-12-31, 2028-01-01) | before (before fix) | after (after fix) | way | answer (TZ case row)",
    "# run / compiled / Java / check / graph: not applicable (tools/pm tests are cargo test, vitest, node --test, Playwright; no COBOL or product programs; DESIGN 12.1)",
    "\t".join(["suite", "where", "host_tz", "session_env", "day", "before", "after", "way", "answer"]),
]
with open(OUT, "w", encoding="utf-8") as f:
    f.write("\n".join(header) + "\n")
    for r in rows:
        f.write("\t".join(r) + "\n")
print(f"{len(rows)} rows, {len(set(keys))} distinct -> {OUT}")
