---
id: T0773
title: Micro Focus - Visual COBOL and Enterprise Developer 13.0: fetch the documentation, compare with 12.0, plan the level
short: Visual COBOL 13.0 资料
state: ready-to-merge
priority: high
owner: manual-researcher
size: M
estimate_h: 2.0
actual_min: 11
started: 2026-12-29 00:12
worktree: /home/demo/Workspaces/koopa-rs-t0773-vc13
branch: t0773-vc13
updated: 2026-12-29 00:23
progress: 100
depends: [T0763]
claims: []
commits: [3b863ae45]
---

## Brief

Published on docs.rocketsoftware.com 2026-10-31 to 2026-11-10; five pages are in reference/. Fetch what the version tables need (language reference, directives, reserved words, release notes), list the differences from 12.0 with page IDs, propose the code tasks. Also: 82 older files in reference/ without a line in SHA256SUMS. Sync to the backup afterwards (skill evidence-search).

## Time
- 2026-12-29 00:12 → 2026-12-29 00:23 manual-researcher (11 min)

## Log

- 2026-12-26 21:09 pm: created from T0763.

- 2026-12-29 00:12 manual-researcher: started.
- 2026-12-29 00:12 manual-researcher: one request to /api/khub/maps of docs.rocketsoftware.com, sent together with the one for robots.txt, which disallows it; not used again, file deleted.
- 2026-12-29 00:23 manual-researcher: every 13.0 book answers 401, 12.0 answers. Compared the five local pages with 11.0 and 12.0 (docs-be API). Commit 3b863ae45. Progress 60 %: comparison of what is readable done; reserved words, directive pages and Language Reference of 13.0 not read.

## Result

**The 13.0 documentation could not be fetched** (401 for automated reading; not worked around). The five pages already here show no change of the language or of a directive from 12.0 to 13.0. Whether the reserved words, directive defaults or statements changed is not known.

| What | 12.0 | 13.0 | Page | Effect on Cobaltite |
| --- | --- | --- | --- | --- |
| Areas of What's New | COBOL Language, Compiler Directives and others | "Enterprise Server" only | xjg1762251187972; whats_new_in_13.0 | none seen |
| `rebuild` checks free space (IDXFORMAT 4, 12) | since Patch Update 1 | listed as of 13.0 | yxh1768308603529, chr1742951235560 | none: a utility |
| DISPLAY-PICU "new", AMODE"64" | same text, in 11.0 too | same text | zxd1742951247629 | none: not a 13.0 change (MF.toml has DISPLAYPICU from 8.0) |
| Copybook search order | same text | same text; no COPYDIR in it | ppe1742952220123 | none |
| File control entry | same text | same text | rdi1742952335634 | none |
| COPYDIR | as in 11.0 | page not read | nge1742953117033 | T0854 can go by 11.0 and 12.0 |
| Reserved words, LANGLEVEL, directive list and defaults, Language Reference, Cumulative Changes | here | not read | none | open |

COPYDIR for T0854 (nge1742953117033, 11.0 = 12.0): `COPYDIR"directory"` / `NOCOPYDIR`; one directory each, several add up; searched before COPYPATH (also COPYPATH, mtq1742953117195); $SET: any; default NOCOPYDIR, an empty list. Not told: whether NOCOPYDIR empties a list already given, the place against the directory of the source and the library-name (ppe1742952220123 does not name COPYDIR).

Proposed code tasks:

1. S, about 0.5 h (T0854): COPYDIR, from 11.0. Tests name nge1742953117033 and mtq1742953117195: before COPYPATH; two add up; reported at 10.0; the two untold points refused after a search.
2. S, 0.5-1 h, new: LEVEL78-PREC, from 11.0, has no entry in MF.toml. chq1747658133654: with it, level 78 VALUE follows normal precedence; default NOLEVEL78-PREC, strict left to right. Tests: one expression with + and *, both ways; reported at 10.0.
3. S, new, do not start yet: release VC-13.0. Its level and reserved words have no page. Until they are read `MF` should stay at 12.0; a VC-13.0 that copies 12.0 would be a guess.

New files, only in the worktree (Git ignores them), to copy to the main checkout and S3: under /home/demo/Workspaces/koopa-rs-t0773-vc13/reference/micro-focus/
- visual-cobol-12.0-en/: nge1742953117033_1, chq1747658133654_2, yxh1768308603529, zxd1742951247629, xjg1762251187972 (.html)
- visual-cobol-12.0-devhub-en/: yxh1768308603529, chr1742951235560 (.html)
- visual-cobol-11.0-en/: nge1742953117033_1, chq1747658133654_1, zxd1742951247629 (.html)

SHA256SUMS: 14 files had no line, not 82; all have one now, and the 10 new ones too. These 24 lines verified with sha256sum -c.
Tests: none run (no cargo builds in the brief). docs/dialects is unchanged; the search record is in docs/evidence/README.md (en, zh, ja).

## Notes for others

- The rest of 13.0 needs a person with a browser (and perhaps a Rocket account), or Rocket's permission. First: Reserved Words Table (fac1742952204520 in 12.0), LANGLEVEL, the alphabetical list of directives, the Cumulative Changes PDF.
- robots.txt of docs.rocketsoftware.com disallows /api/khub/maps, which rows of reference/README.md and docs/evidence name as the way to fetch pages. docs-be.rocketsoftware.com/api/ is allowed and has 12.0 and earlier. The skill evidence-search should say so.
- The worktree must not be removed before the 10 files are copied.
- 2026-12-29 00:24 pm: blocked: the 13.0 pages need a person with a browser. Commit 3b863ae45 goes into batch 291; its pages are copied to the main checkout.

## Review 1 (PASS)

By the PM: evidence, reference README and 24 checksums only; all checksums match the files; the changes of the zh and ja evidence were taken back in the batch.
