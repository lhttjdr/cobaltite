#!/usr/bin/env python3
"""Controls for T1453 process rules: each condition of the rule is dropped
alone (a mutated rule state in memory) and the model verdict turns red;
the unmutated state is green."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import rule_model as M  # noqa: E402

fails = 0


def expect(name: str, got, want) -> None:
    global fails
    ok = got == want
    if not ok:
        fails += 1
    print(f"CONTROL {'PASS' if ok else 'FAIL'}  {name}: got {got!r}, want {want!r}")


# C1 stand-up times: 13:35 alone is not enough; 20:35 must be there too
expect("C1 standup 13:35 only rejected", M.standups_ok("## Daily Scrum 13:35\n"), (False, ["20:35"]))
expect("C1 standup 20:35 only rejected", M.standups_ok("## Daily Scrum 20:35\n"), (False, ["13:35"]))
expect("C1 both headings accepted", M.standups_ok("## Daily Scrum 13:35\n## Daily Scrum 20:35\n"), (True, []))
expect("C1 20:50 heading not counted", M.standup_headings("## Daily Scrum 20:50（晚场）\n"), {"20:50"})

# C2 deadline 60 min: 60 passes, 61 fails
expect("C2 push+60 pass", M.retro_due("11:58", "12:58"), True)
expect("C2 push+61 fail", M.retro_due("11:58", "12:59"), False)
expect("C2 push+0 pass", M.retro_due("07:49", "07:49"), True)
expect("C2 before push pass", M.retro_due("07:49", "07:30"), True)

# C3 two pushes in one hour: each has its own deadline
expect("C3 push1 own retro pass", M.retro_due("11:10", "11:50"), True)
expect("C3 push2 own retro pass", M.retro_due("11:20", "12:10"), True)
expect("C3 one shared retro late for push1", M.retro_due("11:10", "12:30"), False)
expect("C3 one shared retro late for push2", M.retro_due("11:20", "12:30"), False)

# C4 wake due reminder: N>0 due even without warning (warning only >5)
expect("C4 N=0 not due", M.wake_due(0), False)
expect("C4 N=1 due", M.wake_due(1), True)
expect("C4 N=5 due, no warning", (M.wake_due(5), M.wake_open(5)[1]), (True, None))
expect("C4 N=6 due and warning", (M.wake_due(6), M.wake_open(6)[1] is not None), (True, True))
expect("C4 N=13 warning words", M.wake_open(13)[1],
       "13 issues are through and not pushed: no new study or design; open a delivery")

# C5 report first line
expect("C5 current+two times pass", M.report_first_line_ok("当前交付 B314：合并测试，剩 2 项；13:38–14:30"), True)
expect("C5 ASCII dash accepted", M.report_first_line_ok("当前交付 B314：测试；13:38-14:30"), True)
expect("C5 no delivery + next pass", M.report_first_line_ok("当前交付：无；下一批 B315 14:00–15:00"), True)
expect("C5 pushed commit pass", M.report_first_line_ok("当前交付 B314：已推送 33d6257cf7"), True)
expect("C5 one time fail", M.report_first_line_ok("当前交付 B314：测试；14:30"), False)
expect("C5 no times fail", M.report_first_line_ok("当前交付 B314：测试中"), False)
expect("C5 bare none fail", M.report_first_line_ok("当前交付：无"), False)
expect("C5 pushed without commit fail", M.report_first_line_ok("当前交付 B314：已推送"), False)
expect("C5 other lead fail", M.report_first_line_ok("进度：80%"), False)

# C6 daily-scrum check sentence vs valid first-line forms (KPT verdict model)
GOOD = ("最后一个测试绿之前是当前交付与两个时间（`当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>`；"
        "没有在途交付时 `当前交付：无；下一批 <B###> <最早>–<最晚>`），最后一个测试绿之后是已推送的提交"
        "（`当前交付 B###：已推送 <commit>`）或下一批交付（`当前交付：无；下一批 <B###> <最早>–<最晚>`）。")
expect("C6 all three forms named", M.check_sentence_forms(GOOD), {"two_times", "pushed_commit", "no_delivery_next"})
expect("C6 push report not faulted", M.kpt_verdict(GOOD, "当前交付 B314：已推送 33d6257cf7"), "ok")
expect("C6 two-times report ok", M.kpt_verdict(GOOD, "当前交付 B314：合并测试，剩 2 项；13:38–14:30"), "ok")
expect("C6 no-delivery next ok", M.kpt_verdict(GOOD, "当前交付：无；下一批 B315 14:00–15:00"), "ok")
expect("C6 old wording faults push report", M.kpt_verdict(M.OLD_DAILY_CHECK, "当前交付 B314：已推送 33d6257cf7"), "Problem")
expect("C6 missing commit faults", M.kpt_verdict(GOOD, "当前交付 B314：已推送"), "Problem")
expect("C6 two times unscoped after green not permitted",
       M.check_sentence_forms("最后一个测试绿之后是当前交付与两个时间（`当前交付 B###：<状态>；<最早>–<最晚>`）"), set())

# C7 diff scope guard: process rules only, no product code
expect("C7 process rule accepted", M.diff_scope_ok([".claude/skills/daily-scrum/SKILL.md", "tools/pm/DESIGN.md"]), True)
expect("C7 selfcheck accepted", M.diff_scope_ok([".claude/ledger/selfcheck/T1453-matrix.tsv"]), True)
expect("C7 interp product rejected", M.diff_scope_ok(["crates/cobaltite-interp/src/lib.rs"]), False)
expect("C7 tools/pm code rejected", M.diff_scope_ok(["tools/pm/cli/src/show.rs"]), False)
expect("C7 empty rejected", M.diff_scope_ok([]), False)

# C8 cron minutes fire at the stand-up times
expect("C8 35 13 fires 13:35", M.cron_fires("35 13 * * *"), "13:35")
expect("C8 35 20 fires 20:35", M.cron_fires("35 20 * * *"), "20:35")
expect("C8 old 20 13 fires 13:20", M.cron_fires("20 13 * * *"), "13:20")
expect("C8 old 20 20 fires 20:20", M.cron_fires("20 20 * * *"), "20:20")

print(f"RESULT {'PASS' if fails == 0 else 'FAIL'}  (controls failing: {fails})")
sys.exit(0 if fails == 0 else 1)
