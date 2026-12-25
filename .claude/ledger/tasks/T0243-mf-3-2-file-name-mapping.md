---
id: T0243
title: "MF 3.2 file-name mapping: MappingVersion::of(\"3.2\") falls back to Object COBOL 4.1's mapping"
owner: manual-researcher
priority: high
size: S
estimate_h: 0.5
actual_min: 6
progress: 40
state: running
worktree: ../koopa-rs-t0243-mf32-file-mapping
branch: t0243-mf32-file-mapping
depends: [T0240]
claims: crates/cobaltite-runtime/src/files.rs (MappingVersion), its tests, docs files mapping en/zh/ja
evidence: [3kranger BB243390044.15145/51 (System Reference Vol 1, Issue 2 Apr 1994, Ch 11 Operation); /59 (Ch 13); BB243390051.15068/7; BB243390049.15066/24; OC 4.1 fhname 2.3]
commits: []
updated: 2026-12-25 11:45
---

## Brief

From T0240: `MappingVersion::of("3.2")` (cobaltite-runtime/src/files.rs) falls back to level 10 = Object COBOL 4.1's file-name mapping, which no 3.2 page documents. Research the 3.2 User Guide / release notes for file-name mapping (dd_ and other environment variables, COBDIR, ASSIGN handling, extensions); then either implement 3.2's mapping, confirm it equals 4.1's with the page, or refuse what is unsettled with a message naming what was searched. Record the search in evidence.md; tests naming the pages; docs en/zh/ja. Research may hand the code part to runtime-engineer.

## Time
- 2026-12-23 02:50 → 02:56 manual-researcher (6 min)
- 2026-12-25 11:45 → (open) manual-researcher

## Log

- 2026-12-23 pm: created from T0240 Needs.
- 2026-12-23 02:50 manual-researcher: started; reading files.rs MappingVersion and 3.2 manuals
- 2026-12-23 02:55 manual-researcher: found the 3.2 System Reference Vol 1 (3kranger BB243390044.15145, Issue 2 Apr 1994); Ch 11 p.51 = fhname 2.3 of OC 4.1; progress 40% (research done, no code/docs)
- 2026-12-23 02:56 manual-researcher: stopped by the PM; Result written, nothing committed
- 2026-12-25 11:45 manual-researcher: resumed (research step only, no product code per brief)
- 2026-12-25 11:58 manual-researcher: re-fetched BB243390044.15145 pages 1-94 (scratchpad lost); p.51 + p.59 confirm the earlier reading; main.1 of 3.2.20 lists "COBOL System Reference (Issue 2, April 1994)" = this book. Now checking 2.3 U2 ja mapping pages (level 18 also borrows ED 3.0+ BKFHFHNAMEU002)

## Result

The PM stopped this task at 2026-12-23 02:56 (reprioritised by the user). Nothing was committed and the worktree is untouched. Progress is 40%: the research step is done, but there is no code, test, docs or evidence.md entry yet.

Conclusion from the research: 3.2 maps file names the same way as Object COBOL 4.1 (fhname 2.3), so the level-10 fallback is right in substance.
- Source: Micro Focus COBOL System Reference, Volume 1, HP part B2433-90044, "Edition Issue 2 April 1994". This is the "COBOL System Reference (Issue 2, April 1994)" that 3.2's main.1 lists. It is on 3kranger.com doc3k as BB243390044.15145 (94 pages); T0238 had probed BB243390044 with the wrong suffix. Ch 11 External File-name Mapping is pages 49-51; Ch 13 File Handling is pages 57-60 (assignment on 59).
- p.51 "Operation": "the system prefixes "DD_" to that file's name. "dd_" is also recognized. The system then extracts the first element". Names starting with /, - or 0-9 are not mapped. "." is written "_" (dd_file_PNT). The DYNAMIC and EXTERNAL search orders match fhname 2.3.2. The text on $, &, %NLS%, pipes and COBDATA ("must begin with a colon") matches fhname 2.3.5-2.3.7.
- How it differs from fhname 2.3:
  - On UNIX, 3.2 path lists use ':' (dd_dir="/a/b:/c/d"); OC 4.1 shows ';'.
  - 3.2 creates a file in the first directory for I/O or OUTPUT; OC 4.1 also does this for EXTEND.
  - p.59 marks the hyphen rule of ASSIGN EXTERNAL "(DOS, Windows and OS/2)"; p.51 states it for all systems.
- Other 3.2 pages: Compatibility Guide BB243390051.15068/7 (ut-s-infile -> set infile); User Guide BB243390049.15066/24 (call "$MYLIB/a").

Defects in files.rs object_cobol_mapped. They apply to OC 4.1 too and are not fixed:
1. An empty dd_ value gives the path "". Both pages say an unset value means the unmapped name is used.
2. A ':' path list on UNIX is not refused; only ';' is.
3. A leading '&' (index and data in separate directories) and "%NLS%" are not refused.
4. with_cobdata follows the newer manuals: it makes an exception for sub-paths and refuses names starting with '-'. 3.2 and OC 4.1 leave names starting with '-' or '/' as they are, and make no sub-path exception.
5. The comment on refusing $ says the page "tells nothing", but fhname 2.3.5 and p.51 describe it. One point is still unclear: "dd_file1 then $file1".

To resume:
1. Copy the scratchpad pages C:/Users/lhttjdr/AppData/Local/Temp/claude/s/088245996656/scratchpad/sr/v1-<n>.htm to reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/system-reference-1-<n>.htm. Add a README row, the SHA256SUMS lines and a sources tsv.
2. Map "3.2" to ObjectCobol explicitly in MappingVersion::of, with a test that names BB243390044.15145/51.
3. Fix defects 1-3.
4. Record the search in docs/evidence.md (en/zh/ja).
No EC2 run was done.

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted). T0242 and T0243 may both touch crates/cobaltite-runtime/src/files.rs: T0242 only line endings / COBOPT, T0243 only MappingVersion.
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
