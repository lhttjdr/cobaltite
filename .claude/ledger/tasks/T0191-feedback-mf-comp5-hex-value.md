---
id: T0191
title: Feedback: VALUE h'8AE9' on PIC 9(4) COMP-5 (MF)
owner: manual-researcher
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 1
actual_min: 0
progress: 10
state: running
worktree: none (research; records go to docs/evidence.md via a later docs commit)
branch: none
depends: []
claims: []
evidence: user feedback 2026-12-22 (screenshot of downstream report: 263 programs, 217 accepted, ~40 refused on purpose; run with --sql oracle:19 --directives "DBCS 3" NOEOF-1A --precompiler-option IRECLEN=200 ORECLEN=200)
commits: []
updated: 2026-12-22 12:31
---
## Brief
1 program, four items: VALUE h'8AE9' on PIC 9(4) COMP-5. Cobaltite refuses 'the VALUE does not fit the PICTURE. A COMP-5 item is not truncated to its picture under the MF default; the value is 35561.' Find what MF manuals say about hexadecimal (H'..', X'..') literals in VALUE of numeric/COMP-5 items, whether the VALUE is a byte image, TRUNC/NOTRUNC and COMP-5 picture limits for VALUE, and the default directives. Check the existing Cobaltite rule source (grep the message in crates/) and its page.
Research only: find what the manuals say (page IDs), what was searched, and propose the exact behaviour Cobaltite could implement (or a user-declared option, if manuals are silent). No code. Write findings in Result; search records as a draft for docs/evidence.md in Notes.
## Time
- 2026-12-22 12:31 → (open) manual-researcher
## Log
- 2026-12-22 12:31 manual-researcher: started; grep refusal in crates/, then reference/ for hex VALUE rules
## Result
## Notes for others
