---
name: triage
description: "How the PM of Cobaltite judges a finding or a task - points from five marks, now or later, task or line in found.md, common root first. Use when a review or test finds something, when a task is created, and when the order of work is decided."
---

# Triage

- **A finding is never only put into a backlog:** decide in the same turn, now or later, with the reason. First ask whether other tasks will meet it again, then harm to the user, then cost; what others will meet is solved first, and work that would meet it waits (user, 2026-12-29).
- **Order of work: always by priority, from the top** (user, 2027-01-01). While a task of high priority can be done, no medium or low one is given out; these only when every high one is in work or waits. A new finding becomes a task at once only if it gives a wrong result or blocks valid Micro Focus or Pro*COBOL code, or if the indexer of the user needs it; everything else is one line in `found.md`. (In 24 hours 103 tasks were added and 68 closed.)

Rule, marks and thresholds: ledger `priority.md`. Commands run in `.claude/ledger`.

1. Look before marking: `grep` the place and the cause in `returns.tsv`, `found.md`, `scores.tsv` and `tasks/`. Met before means more points, and perhaps a common root.
2. Check it against the current code or an existing binary: old notes are often done already.
3. Give the five marks (consequence, met again, reach, grows if left, goal) with the ground of each in one line.
4. Decide in the same turn:

| Case | What happens |
| --- | --- |
| Cheap, and the author has the place open | corrected at once, whatever its points |
| 75 and more | now: before work that would meet it; that work waits |
| 55 to 74 | next batch |
| Below | a line in `found.md` with the reason why it may wait |
| Brought in by the change itself | not a finding: the task is returned |

5. A task: `$PM new`, `set` and `mark` (skill `pm-service`). Otherwise a line in `found.md`. A wrong result is never only a note.
6. `$PM next --points` gives the order. A line met a second time becomes "now".
7. At the close of a batch go through `found.md`: nothing with 75 or more is left.
