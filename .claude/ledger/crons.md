# Cron jobs of the PM session (session-only — re-arm after a restart)

Claude Code cron jobs live in the memory of the PM session only: a new session has none. At the start of a session, re-create these four with the CronCreate tool (same cron lines):

| Cron (local JST) | What | Skill | Prompt (short) |
| --- | --- | --- | --- |
| `*/15 * * * *` | Wake patrol (internal): `tools/pm/pm -t <token from /tmp/.pmtok> wake --all`, handle BLOCKED/STALE/LOST/NOBODY/REVIEW/MACHINE per the line; report nothing unless a decision for the user is needed (then one line) | pm-service | — |
| `35 13 * * *` | Daily Scrum, mid-sprint (13:35) | `.claude/skills/daily-scrum/SKILL.md` | ask each member at work three lines, resolve blockers on the spot, write `## Daily Scrum 13:35` into `sprints/<date>.md` and the knowledge page, report with the first line of skill `schedule` + progress |
| `35 20 * * *` | Daily Scrum, evening (20:35) | `.claude/skills/daily-scrum/SKILL.md` | same, write `## Daily Scrum 20:35`, after the last scrum of the day |
| `20 8 * * *` | KPT retrospective at sprint close (~08:35, before 09:00) — dispatches process-coach (高远) | `.claude/skills/daily-kpt/SKILL.md` | check yesterday's Trys, read today's numbers, Keep/Problem/Try ≤3 each with owner, task, measurable check |

The two stand-up crons fire at 13:35 and 20:35, the exact times of the mandatory stand-ups (`.claude/skills/daily-scrum/SKILL.md`): the PM holds the stand-up in that turn and writes the heading `## Daily Scrum 13:35` or `## Daily Scrum 20:35`.

Removed by the user's decision (2027-01-01): the 30-minute progress report — progress is reported with the Scrum events and at each delivery push (rule `.claude/rules/workflow.md`).
