---
id: T0958
title: Micro Focus - ORGANIZATION RECORD SEQUENTIAL is refused
short: MF ORGANIZATION RECORD SEQUENTIAL
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t0957-mf-small
branch: t0957-mf-small
depends: [T0709]
claims: [file control entry of Cobol.kg]
progress: 100
batch: 294
---

## Brief

GUID-6B4CFA02 and GUID-C343BC7C (VC 11.0 ja) name `ORGANIZATION RECORD SEQUENTIAL`; it is refused. Find since which release and what it means against SEQUENTIAL, then accept it by release in run, compiled and Java. Also: BKFHFHORGSS005, cited for the ends of lines, is in no edition of editions.tsv: add it.

Found by T0709.

## Log

- 2026-12-29 06:33 runtime-engineer: written in the same worktree, uncommitted: RECORD SEQUENTIAL in all releases, FILES-336 to 343, BKFHFHORGSS005 of four editions in reference/ (not in the S3 backup yet). Tested together with T0957.
- 2026-12-29 09:03 runtime-engineer: the three points of review 1 done, not tested yet; the cases are FILES-360 to 368 now, as the joint tree has 336 to 353. Patch t0958.patch, see T0957.
- 2026-12-29 12:48 PM: closed, in main with 7f0b5011c.

## Time

- counted in T0957, both tasks together

## Result

Uncommitted, with T0957; what is left is there.

- ORGANIZATION [IS] RECORD SEQUENTIAL, also without ORGANIZATION, is SEQUENTIAL in every release (Compatibility Guide of COBOL for UNIX 5.0: from 1.2; fhform of Object COBOL 4.1; BKFHFHORGSS004). The directive SEQUENTIAL, which RM sets too, does not change it (fhdfed of Net Express 3.0). GnuCOBOL has it, and BINARY SEQUENTIAL, measured with cobc 3.2.
- Cases FILES-360 to 367 (336 to 343 until review 1) passed in run, compiled and Java; FILES-368, RECORD BINARY SEQUENTIAL of GnuCOBOL, has not run yet. FILES-367, BINARY SEQUENTIAL of Micro Focus, is `defect`: valid and refused, as HRLHLHDRMF01U904 makes it LINE SEQUENTIAL with RM"ANSI".
- BKFHFHORGSS005 is in reference/ (VC 2.3 U2, 8.0, 11.0; ED 2.3 U1), SHA256SUMS, README and editions.tsv; IND-22 and OUT-22 cite it.

Affected: none, main refuses the clause.

## Notes for others

- The four new pages and sources.tsv are not in the S3 backup of reference/ yet.
- RECORD DELIMITER IS LINE-SEQUENTIAL is ignored for MF. HRLHLHPDF209 (VC 11.0 ja) says it makes the file line sequential, GUID-C343BC7C that it counts only with DIALECT"RM": the pages disagree, and nothing is told now. Needs a task.

## Review 1

Pass with three small points; text and the conflicts with join-files-294 in `tasks/T0957-ready-trace-alone.md`, last review.
