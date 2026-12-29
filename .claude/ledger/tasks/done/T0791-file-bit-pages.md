---
id: T0791
title: File the manual pages found for USAGE BIT in reference/ (README, SHA256SUMS, S3)
state: merged
priority: medium
owner: manual-researcher
size: S
estimate_h: 0.3
progress: 100
actual_min: 0
depends: [T0774]
claims: [reference/]
commits: []
---

## Brief

The pages are in `C:/Users/lhttjdr/.cobaltite/found-pages/T0774`. File what is a vendor manual page beside its edition, with README, SHA256SUMS and the version tables, then sync to S3 (skill evidence-search). Drop what is no manual page. The evidence entry is docs/evidence/micro-focus.md, mf-bit-items.

## Time

- 2026-12-27 04:14 → 04:20 manual-researcher (about 6 min, within the time line of T0396)

## Log

- 2026-12-27 03:34 pm: created from the report of T0774 and T0786.
- 2026-12-27 04:21 manual-researcher: pages filed, S3 sync ended with 0. Checksums of the new pages verified.
- 2026-12-29 12:48 PM: closed, in main with 97bf0ce09.

## Result

28 pages filed in `reference/` of the main checkout, each with a line in `sources.tsv`:
- GUID-653C3E8B (Boolean Data Items) of Enterprise Developer 2.1 to 11.0 and Visual COBOL 5.0, 8.0, 11.0 in Japanese (5.0 to 10.0 fetched now); xyt1742952328168 of Enterprise Developer 11.0 and 12.0 and hyh1743705792303 of Visual COBOL 9.0 in English.
- GUID-874F9C72 (CHECKREFMOD) of 2.2 and 3.0 to 10.0, for T0396.
- Dropped: a redirect page; the copies of 3.0 and 4.0 for Visual Studio, with the same text as those for Eclipse.
README (3 rows) and SHA256SUMS (28 added, 19 changed) are in the worktree of T0396, not committed: `patches/T0791.patch`. No new edition, so no change to the version tables.

## Notes for others

- 2026-12-27 04:20 for the PM: T0774.patch says in evidence/micro-focus.md#mf-bit-items (en, zh, ja) that GUID-653C3E8B was read in 2.1 to 4.0 and 11.0; 5.0 to 10.0 have it too.
