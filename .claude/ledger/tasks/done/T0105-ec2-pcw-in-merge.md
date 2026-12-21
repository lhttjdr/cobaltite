---
id: T0105
title: "EC2: run the PCW 1.1 tests in merge batches (sources on the box, COBALTITE_PCW)"
owner: ec2-runner
state: dropped
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - C:/Users/lhttjdr/.cobaltite/ec2/box.sh (sync step)
  - C:/Users/lhttjdr/.cobaltite/ec2/full-merge3.sh
evidence: []
commits: []
updated: 2026-12-22 01:43
---

## Brief

From the T0006 review (tasks/T0006-pcw-classlib-run.md, finding 1): box.sh:75 does not sync reference/, and full-merge3.sh does not set COBALTITE_PCW, so the PCW tests (class_library_classes_run_pcw, class_library_refusals_pcw) print "Skipped" and pass at every merge. Copy reference/micro-focus/personal-cobol-1.1 to the box in the sync step (only that folder, not all of reference/), set COBALTITE_PCW in full-merge3.sh, and make the merge script grep for "Skipped" in the PCW tests and fail if they skip. Do it only when no merge-tester run is active (check ec2.md "In use"). Verify with one run of the pcw tests on main after T0006 is merged. Scripts are outside the repo: no commit; log the change in this file. EC2 start approved by the user for the round of 2026-12-21. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:03 pm: created from the T0006 review; waits for batch 188 to finish

- 2026-12-22 01:43 pm: dropped — batch 189 merge test ran the pcw binary 4/4 (class_library_refusals_pcw, class_library_classes_run_pcw), none skipped: PCW already runs at merge

## Result

## Notes for others
