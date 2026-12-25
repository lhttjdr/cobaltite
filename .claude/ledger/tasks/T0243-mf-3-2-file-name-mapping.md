---
id: T0243
title: "MF 3.2 file-name mapping: MappingVersion::of(\"3.2\") falls back to Object COBOL 4.1's mapping"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 16
progress: 50
state: running
worktree: ../koopa-rs-t0243-mf32-file-mapping
branch: t0243-mf32-file-mapping
depends: [T0240]
claims: crates/cobaltite-runtime/src/files.rs (MappingVersion), its tests, docs files mapping en/zh/ja
evidence: [3kranger BB243390044.15145/51 (System Reference Vol 1, Issue 2 Apr 1994, Ch 11 Operation); /59 (Ch 13); BB243390051.15068/7; BB243390049.15066/24; OC 4.1 fhname 2.3]
commits: [f9d8a5cd8]
updated: 2026-12-25 11:55
---

## Brief

From T0240: `MappingVersion::of("3.2")` (cobaltite-runtime/src/files.rs) falls back to level 10 = Object COBOL 4.1's file-name mapping, which no 3.2 page documents. Research the 3.2 User Guide / release notes for file-name mapping (dd_ and other environment variables, COBDIR, ASSIGN handling, extensions); then either implement 3.2's mapping, confirm it equals 4.1's with the page, or refuse what is unsettled with a message naming what was searched. Record the search in evidence.md; tests naming the pages; docs en/zh/ja. Research may hand the code part to runtime-engineer.

## Time
- 2026-12-23 02:50 → 02:56 manual-researcher (6 min)
- 2026-12-25 11:45 → 11:55 manual-researcher (10 min)
- 2026-12-25 11:55 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0240 Needs.
- 2026-12-23 02:50 manual-researcher: started; reading files.rs MappingVersion and 3.2 manuals
- 2026-12-23 02:55 manual-researcher: found the 3.2 System Reference Vol 1 (3kranger BB243390044.15145, Issue 2 Apr 1994); Ch 11 p.51 = fhname 2.3 of OC 4.1; progress 40% (research done, no code/docs)
- 2026-12-23 02:56 manual-researcher: stopped by the PM; Result written, nothing committed
- 2026-12-25 11:45 manual-researcher: resumed (research step only, no product code per brief)
- 2026-12-25 11:49 manual-researcher: re-fetched BB243390044.15145 pages 1-94 (scratchpad lost); p.51 + p.59 confirm the earlier reading; main.1 of 3.2.20 lists "COBOL System Reference (Issue 2, April 1994)" = this book. Now checking 2.3 U2 ja mapping pages (level 18 also borrows ED 3.0+ BKFHFHNAMEU002)
- 2026-12-25 11:52 manual-researcher: V2 (BB243390046.15153) fetched: p.19 cobconfig default $COBDIR/cobconfig, p.72 COBDATA; VC23U2 ja BKFHFHNAME* fetched; web search (WebSearch, Yahoo! JAPAN, Bing; DDG captcha) found no other 3.2 page
- 2026-12-25 11:54 manual-researcher: commit f9d8a5cd8 (reference rows, SHA256SUMS, evidence en/zh/ja); Result written; progress 50 (research done = brief step 1 of 2; code part for runtime-engineer)

- 2026-12-25 11:55 runtime-engineer: started code part (files.rs Cobol32, configuration.rs, Java, tests, docs)

## Result

Research step done 2026-12-25 (commit f9d8a5cd8 in t0243-mf32-file-mapping: reference rows, SHA256SUMS, search record in docs/evidence en/zh/ja). No product code changed (brief).

**Conclusion: documented.** COBOL 3.2 has its own file-name mapping page: Micro Focus COBOL System Reference Vol 1 (HP B2433-90044, "Edition Issue 2 April 1994" = the "COBOL System Reference (Issue 2, April 1994)" of 3.2.20 main.1), ch 11, p. 51 (3kranger BB243390044.15145/51). So "3.2" must not borrow OC 4.1 (fhname 2.3); it gets its own `MappingVersion` (e.g. `Cobol32`), selected by "3.2" explicitly, with these pages cited. Level 10 alone (`MF:10`) is shared by 3.2 and OC 4.1: keep refusing where the two differ (as other shared levels do).

Pages (in reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/):
- V1 p.51 `system-reference-1-51.htm` (Ch 11 Operation) - the rule. V1 p.59 (Ch 13 assignment). V2 p.19 (Ch 26 cobconfig `setenv`). V2 p.72 (App L COBDATA). V2 is B2433-90046, BB243390046.15153, same issue.

Exact mapping for 3.2 (UNIX; the book is the UNIX edition with DOS/OS2 notes):
1. Not mapped: names starting with "/", "-" or a digit 0-9 (p.51 "File-names which begin with a slash ( / ), a hyphen ( - ) or the digits 0 to 9 are not mapped.").
2. First element only (text before the first "/"); variable `dd_<first>` with "." written "_" ("dd_file_PNT ... refers to the logical file-name "file.PNT""); "DD_" "is also recognized" (both set to different values: refuse, as now).
3. Value replaces the first element; rest appended ("prefixes this to the remaining elements"). Unset **or empty** value -> unmapped name ("finds the environment variable but the contents of this are not set, the system assumes that the physical name of the file is the same as its logical name"). Today an empty value gives "" (defect).
4. Multiple paths, separated by **":"** ("dd_dir="/a/b:/c/d: ...""; leading ":" = current directory first), only for INPUT or I-O; "For files OPENed I/O or OUTPUT, if the file is not found on any part of the path, it will be created in the first directory". EXTEND with a path list: the page is silent -> refuse. Today ':' is not refused (only ';'): either implement the list or refuse it naming p.51.
5. Search order DYNAMIC: dd_ env, cobconfig `setenv`, COBDATA, unmapped. EXTERNAL: dd_, cobconfig, "$filename environment variables", file-name literals (variable with or without dd_), COBDATA, unmapped. For EXTERNAL "only the last element of the file-name following the final hyphen is significant" (p.51; p.59 example `a-b-c-defg` -> variable `defg`): map by the text after the last hyphen (today refused). The unmapped name of a hyphenated EXTERNAL name is not stated -> refuse when nothing maps it. Item 3 of EXTERNAL ("$filename environment variables") is unclear -> refuse only if a variable `$<name>` is set.
6. cobconfig: 3.2 default file is `$COBDIR/cobconfig` (V2 p.19 "called $COBDIR/cobconfig if COBCONFIG is undefined"), not `$COBDIR/etc/cobconfig` (configuration.rs uses SE 4.0 SP2's). `setenv` "override values already set in the environment" (V2 p.19) while p.51 lists dd_ env before cobconfig: conflict -> refuse a name set both ways with different values.
7. "$" first: forced mapping, "search for the environment variable "dd_file1" then "$file1"", else "file not found" (status 35), never the bare name; only to a file name, not a path list, pipe or split. Today refused as "tells nothing" (wrong). Implement: dd_/DD_ set -> map; neither nor `$file1` set -> file not found; `$file1` set -> refuse (meaning unclear).
8. Refuse: value starting "&" (split index/data), "%NLS%" in name or value, pipes "<", ">", "|" (as now).
9. COBDATA (p.51, V2 p.72): set if non-empty; "must begin with a colon"; ":"-separated, empty entry = current directory; tried in order "followed by a slash", next if "not found, or is not readable"; create in the first directory; "All mappings are ignored for any file-name starting with a hyphen ( - ) character or a "/"" -> such names stay as they are (today with_cobdata refuses "-"); no sub-path exception (today `subpaths`). COBDATA not starting with ':' -> refuse (behaviour "will not work" unstated).

Differences from OC 4.1 fhname 2.3: list separator ':' vs ';'; creation on I/O or OUTPUT (4.1 adds EXTEND); hyphen rule marked "(DOS, Windows and OS/2)" on p.59 but general on p.51; cobconfig path.

Tests to pin (each names BB243390044.15145/51 unless said): `MappingVersion::of("3.2")` -> Cobol32; `MF:10` refuses where 3.2/4.1 differ; `.`->`_`; "/", "-", digit not mapped; empty dd_ -> unmapped; ':' list (INPUT second dir, OUTPUT first dir, EXTEND refused); EXTERNAL `a-b-c-defg` -> dd_defg (also /59); `$file1` three cases; `&`, `%NLS%`, pipes refused; COBDATA without ':' refused, '-' name unmapped (also BB243390046.15153/72); cobconfig default path for 3.2 (BB243390046.15153/19). Each refusal by a program run, not only a unit test.

Related, outside 3.2 (for the PM): VC 2.3 U2 ja BKFHFHNAMEU002 (now in reference/) documents every element but names only `dd_`, and BKFHFHNAMES009 shows UNIX lists with ';' (`dd_dir=/a/b;/c/d;`) and creation on OUTPUT/I-O/EXTEND. Levels 16-18 (2.x) map to `EveryElement`, whose comment cites ED 3.0-11.0 and mgfile SE 4.0 SP2 for `DD_`; a 2.3 page now exists to cite, and `DD_` is not on it. Worth a check task (2.3 is the main MF target).

Code part: hand to runtime-engineer (files.rs MappingVersion, configuration.rs cobconfig path, tests, docs execution.md en/zh/ja, compatibility table).

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted). T0242 and T0243 may both touch crates/cobaltite-runtime/src/files.rs: T0242 only line endings / COBOPT, T0243 only MappingVersion.
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
- 2026-12-25 11:55 pm: research f9d8a5cd8 verified; code part handed to runtime-engineer in the same worktree. 2.3 mapping check -> T0495 (high).
