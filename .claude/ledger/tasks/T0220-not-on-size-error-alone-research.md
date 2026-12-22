---
id: T0220
title: Research - NOT ON SIZE ERROR without ON SIZE ERROR: which rule applies (COBOL 85, MF, IBM, NIST)
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.5
actual_min: 0
progress: 5
state: running
worktree: none (docs/evidence.md edits in main checkout only if no running task claims it; else record in Result)
branch: none
depends: []
claims: []
evidence: [ANSI X3.23-1985 VI-68, MF yaGIFm~isanvDJYFRzN45g, IBM LR 6.4 p.296, NIST NC170A MPY-TEST-F2-23, NC106A, NC171A-NC177A, NC202A, NC253A]
commits: []
updated: 2026-12-22
---

## Brief
T0211 (tasks/T0211-mf-size-error-refuse-undefined.md) treats a statement with NOT ON SIZE ERROR but without ON SIZE ERROR as if no size-error phrase were written (MF/IBM/RM refuse or cut; ISO1985 provisionally "keep"). NIST's ISO1985 programs (NC170A MPY-TEST-F2-23 and 9 others) expect the targets to stay unchanged in that case, which suggests that "the ON SIZE ERROR phrase is specified" covers either SIZE ERROR phrase. Read the exact text: COBOL 85 (VI-68, the general rules of the SIZE ERROR phrases and of each arithmetic statement), COBOL 2002/2014 if available, the MF page yaGIFm~isanvDJYFRzN45g and the MF Language Reference for "SIZE ERROR phrases", IBM Enterprise COBOL LR 6.4 (p.296 and "SIZE ERROR phrases"), RM LRM. Conclude per dialect: does NOT ON SIZE ERROR alone keep the targets unchanged? Give quotes and page IDs; the search record goes to docs/evidence.md (or the Result if the file is claimed). No vendor compilers.

## Time
- 2026-12-22 17:42 → (open) manual-researcher

## Log
- 2026-12-22 17:42 manual-researcher: started; reading reference/ for SIZE ERROR rules

## Result

## Notes for others
