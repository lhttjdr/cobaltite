---
id: T0104
title: "reference/: store the Wayback ED 2.1 images and the managed ED21–ED23 pages used by T0037"
owner: manual-researcher
state: merged
priority: high
size: S
estimate_h: 0.5
actual_min: 51
progress: 100
started: 2026-12-22 02:07
finished: 2026-12-22 03:11
worktree: ../koopa-rs-t0104-wayback-store
branch: t0104-wayback-store
depends: [T0100, T0106]
claims: [reference/README.md, reference/SHA256SUMS]
  - reference/micro-focus/** (ED 2.1 images, managed ED21–ED23 pages)
  - reference/README.md
  - reference/SHA256SUMS
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: [3bddf27af, b8424559e]
updated: 2026-12-22 03:11
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). T0037 used Wayback captures of the ED 2.1 images and the managed reference pages ED21..ED23 without storing them; URL patterns are in docs/evidence.md (T0037 section). Download them into reference/micro-focus with README rows and SHA256SUMS lines (check df -h /c first; stop at 5 GB free). Facts, not text. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

Added 2026-12-22 02:01: also register reference/ibm-mq/ (two Wayback pages q101740_, q101710_ saved by T0114; paths, URLs, SHA-256 under Notes for others of tasks/T0114-mq-export.md).

Added 2026-12-22 02:05: also register reference/ibm/mq-licences/ (9 licence files saved by T0130; list under Notes for others of tasks/T0130-mq-licence-open-points.md).

## Time
- 2026-12-22 02:07 → 02:42 manual-researcher (35 min)
- 2026-12-22 02:55 → 03:11 manual-researcher (16 min)

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from T0106 tip bd721d119 (same files)

- 2026-12-22 02:07 manual-researcher: started; df /c 14 GB free; worktree made from bd721d119
- 2026-12-22 02:15 manual-researcher: 6 Wayback ED 2.1 images re-fetched (hashes equal the T0037 scratch copies); fetching the managed pages of the 85 JVM families (jvm81 list, 42 pages) from ED21..ED23; scope widened by PM: T0131 (VC 12.0 eclux, ED 12.0 rme), T0129 (5 PDFs, 4 APARs). Progress 40% = images done, pages fetching, registration next

- 2026-12-22 02:38 manual-researcher: managed pages fetched (ED21..ED23: 191 pages, 309 pictures; 404 unique 7/7/2/2/1 left out), byte-equal to T0037 scratch copies; copied into reference/micro-focus/enterprise-developer-<v>-ja (no conflicts) with sources.tsv lines; 6 pictures into enterprise-developer-2.1-en with sources.tsv. Hashes of T0114 (2), T0129 (9), T0137 (20) equal their notes; T0130 (11) and T0131 computed
- 2026-12-22 02:42 manual-researcher: commit 3bddf27af (README 36 rows, SHA256SUMS +556 lines, 7 sources.tsv lines replaced; sorted; sha256sum -c of all 563 new/changed lines OK). Progress 100% = all files of the brief and the 4 PM additions registered
- 2026-12-22 02:55 manual-researcher: follow-up from PM: T0101 managed folders (ED 2.1-2.3, VC 3.0); classifying files against registered copies
- 2026-12-22 03:11 manual-researcher: commit b8424559e: 79 ED21 managed pages of T0101 moved into enterprise-developer-2.1-ja (T0101 hashes checked); all other files of the six *-managed folders byte-equal registered files (ED 2.1-2.3 and visual-cobol-3.0-ja), folders deleted; T0141 (7), T0139 (5, moved from its worktree), IANA (1) registered; hashes equal the notes; sha256sum -c on 93 new lines OK. Progress 100%

## Result

Commit 3bddf27af in t0104-wayback-store (on T0106 tip bd721d119): reference/README.md (+36 rows), reference/SHA256SUMS (563 lines new or recomputed; LC_ALL=C sorted; `sha256sum -c` on all 563 in the main checkout: OK). Files themselves are in the main checkout's reference/ (git-ignored).
- ED 2.1 English (Wayback, T0037): DELEGATEID2010IMG, VALUETYPEID2010IMG, GUID-429DB6B2, GUID-A39F9673, GUID-BAE7479C, INTERFACEID2010IMG (-low.png), appended to enterprise-developer-2.1-en/sources.tsv.
- Managed COBOL reference ED21/ED22/ED22U1/ED22U2/ED23 (amc): pages of the 85 JVM families (jvm81 list): 35/35/40/40/41 pages, 56/56/65/65/67 pictures, in enterprise-developer-<v>-ja/ with sources.tsv lines. Fresh downloads byte-equal T0037's copies. The 84 extra ED21 crawl pages of T0037's scratch were not stored (not cited).
- IBM MQ: ibm-mq/ 2 Wayback HTML (T0114), 20 mq-9.4-*.md marked in README as WebFetch extracts (T0137); ibm/mq-licences/ 11 files (T0130, incl. the 2 image notice files).
- IBM (T0129): 5 PDFs, apar-PI95094/PH08300/PH19230/PH60896.
- Rocket 12.0 (T0131): visual-cobol-12.0-eclux-en (toc.json, 5 pages, sources.tsv), enterprise-developer-12.0-en/rme1742952214503.html and its recomputed sources.tsv line.
No code, no tests run (none apply); no docs changed (outside claims).
Follow-up b8424559e: 79 ED21 managed pages (T0101) in enterprise-developer-2.1-ja, T0101 *-managed duplicate folders removed after byte compare; T0141 CICS Internet Guides 5.3/5.2 + 5 CCSID pages; T0139 5 Oracle pages (moved from its worktree into reference/oracle); iana/character-sets.xhtml. 93 lines, sha256sum -c OK.

## Notes for others
- docs owner (T0037 follow-up): docs/{,zh/,ja/}evidence.md, ED 2.1 section, says the six Wayback pictures and the managed pages are "not here"; since 3bddf27af they are in reference/ (enterprise-developer-2.1-en, enterprise-developer-<v>-ja). One line to update; not in my claims.

- 2026-12-22 04:02 pm: follow-up from T0101 (tasks/T0101-mf-2x-jvm-families.md, Notes): register the 79 extra ED21 managed pages cited by before: lines and the VC30 managed pages/images (reference/micro-focus/*-ja-managed from T0101, sources.tsv inside); remove exact duplicate folders (2.2-2.3) after byte compare.
- PM / T0101: the six `*-managed` folders of T0101 are deleted (every file byte-equal to a registered copy; the 79 new ED21 pages now live in enterprise-developer-2.1-ja). If T0101's branch has README rows or SHA256SUMS lines for `*-managed` paths, they must go at merge.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
