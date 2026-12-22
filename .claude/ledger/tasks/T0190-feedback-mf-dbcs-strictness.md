---
id: T0190
title: Feedback: MF DBCS strictness (PIC N VALUE alnum, MOVE to shorter alnum, comparisons)
owner: manual-researcher
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: none (research; records go to docs/evidence.md via a later docs commit)
branch: none
depends: []
claims: []
evidence: user feedback 2026-12-22 (screenshot of downstream report: 263 programs, 217 accepted, ~40 refused on purpose; run with --sql oracle:19 --directives "DBCS 3" NOEOF-1A --precompiler-option IRECLEN=200 ORECLEN=200)
commits: []
updated: 2026-12-22
---
## Brief
~15 downstream programs refused, compiled with MF directive DBCS(3):
- 'an item of class DBCS needs a DBCS literal or SPACE as its VALUE' (8 programs): PIC N(n) with alphanumeric literal VALUE.
- 'moving X to Y, which would be padded with DBCS spaces as the page says, which an alphanumeric item does not have' (5): MOVE between DBCS and a shorter alphanumeric item.
- 'an item of class DBCS can only be compared with another, a group, a DBCS literal or SPACE' (1).
Search MF manuals (Visual COBOL / Server Express / Net Express, DBCS and NCHAR directives, DBCS(3), Japanese manuals at amc.rocketsoftware.co.jp, older MF manuals in reference/micro-focus) for what MF does with each of these under DBCS(1/2/3). User asks for a lenient mode; only a documented behaviour may be executed.
Research only: find what the manuals say (page IDs), what was searched, and propose the exact behaviour Cobaltite could implement (or a user-declared option, if manuals are silent). No code. Write findings in Result; search records as a draft for docs/evidence.md in Notes.
## Time
- 2026-12-22 12:31 → (open) manual-researcher
## Log
- 2026-12-22 12:31 manual-researcher: started; reading refusal sites and reference/micro-focus
## Result
## Notes for others
