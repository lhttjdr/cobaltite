---
id: T0243
title: "MF 3.2 file-name mapping: MappingVersion::of(\"3.2\") falls back to Object COBOL 4.1's mapping"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 53
progress: 100
state: merged
worktree: ../koopa-rs-t0243-mf32-file-mapping
branch: t0243-mf32-file-mapping
depends: [T0240]
claims: crates/cobaltite-runtime/src/files.rs (MappingVersion), its tests, docs files mapping en/zh/ja
evidence: [3kranger BB243390044.15145/51 (System Reference Vol 1, Issue 2 Apr 1994, Ch 11 Operation); /59 (Ch 13); BB243390051.15068/7; BB243390049.15066/24; OC 4.1 fhname 2.3]
commits: [f9d8a5cd8, b34e29456, 3da8fcd09, faf9076bb]
updated: 2026-12-25 12:39
---

## Brief

From T0240: `MappingVersion::of("3.2")` (cobaltite-runtime/src/files.rs) falls back to level 10 = Object COBOL 4.1's file-name mapping, which no 3.2 page documents. Research the 3.2 User Guide / release notes for file-name mapping (dd_ and other environment variables, COBDIR, ASSIGN handling, extensions); then either implement 3.2's mapping, confirm it equals 4.1's with the page, or refuse what is unsettled with a message naming what was searched. Record the search in evidence.md; tests naming the pages; docs en/zh/ja. Research may hand the code part to runtime-engineer.

## Time
- 2026-12-23 02:50 → 02:56 manual-researcher (6 min)
- 2026-12-25 11:45 → 11:55 manual-researcher (10 min)
- 2026-12-25 11:55 → 12:23 runtime-engineer (28 min)
- 2026-12-25 12:30 → 12:36 runtime-engineer (review fixes, 6 min)
- 2026-12-25 12:36 → 12:39 runtime-engineer (re-review fix, 3 min)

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
- 2026-12-25 12:05 runtime-engineer: files.rs MappingVersion::Cobol32/Level10, cobol32_path (+paths, located, level10_path); configuration.rs Edition (3.2: $COBDIR/cobconfig; level 10 refused where the two files differ) + Configuration::overridden; edition plumbed through IR Program, native meta, llvm emit, interp/native start
- 2026-12-25 12:12 runtime-engineer: EC2 check: one E0716 in the unit test (temporaries), fixed; check 0 warnings
- 2026-12-25 12:15 runtime-engineer: program test showed the IR already strips EXTERNAL names to the part after the last hyphen (HRLHLHPDF209), so the 3.2 hyphen refusal was unreachable; IR now passes the whole word for MF:3.2 and MF:10 only (crates/cobaltite-ir/src/files.rs `assigned`)
- 2026-12-25 12:18 runtime-engineer: Java: the 3.2 mapping is refused at translation for MF:3.2 / MF:10 files (crates/cobaltite-java/src/files.rs), not ported (time); tests runtime lib 142/142, interp micro_focus_3_2_files 3/3, micro_focus 181/181, dialects/programs/dbcs/values/objects/pcw/described green, java filename_mapping* 3/3, manual_pages 3/3; check 0 warnings
- 2026-12-25 12:22 runtime-engineer: docs execution.md en/zh/ja (3.2 paragraph, refusals, level 10, Java, cobconfig path), compatibility README 3.2 manual cell en/zh/ja, evidence pointer en/zh/ja, MF-run.toml comment; commit b34e29456; progress 100 (all 9 points + defects of the Result done or refused with page; Java port left open)

## Result

**Code part done 2026-12-25 (runtime-engineer), commit b34e29456 in t0243-mf32-file-mapping.**

- `MappingVersion::of("3.2")` → `Cobol32` (own procedure `cobol32_path`, files.rs); `MF:10` → `Level10` (3.2 and OC 4.1 both run, refused where they differ, asking for the product); `MF:OC4.1` stays `ObjectCobol`.
- The 9 points: 1-4, 7 (dd_ found → map, none → status 35), 9 implemented; refused with the page: other platforms (book of UNIX), dd_/DD_ different, `$` with list or `/`, `$file1`/`file1` set, EXTERNAL `$name` set, hyphenated EXTERNAL that nothing maps, empty path for a one-element name, list + COBDATA, dd_-mapped relative path found only in a later COBDATA dir (p. 72 mapping order does not say whether COBDATA applies to it), COBDATA without ':', %NLS%, '&', pipes, setenv value different from the environment (configuration.rs `Configuration::overridden`). Path lists: search for every open mode, first entry when none found (p. 51 creation sentence + V2 p. 72 cover OUTPUT and "a file to be created"); p. 51's "for INPUT or I/O" sentence read as contradicted by its own page.
- Defects of the list: empty dd_ (already filtered in assigned_path_in, now pinned by test), ':' list, $file1, EXTERNAL hyphen (IR now keeps the whole word for MF:3.2/MF:10), COBDATA '-' names unmapped and no sub-path exception, cobconfig path (`configuration::Edition`, plumbed via IR `configuration_edition`, native meta), MF:10 — all done.
- Java: not ported; files of MF:3.2 / MF:10 are refused at translation (test `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51`). Port = follow-up.
- Tests: runtime `mapping_of_cobol_3_2_bb243390044_15145_51`, `where_the_file_of_cobol_3_2_is_bb243390046_15153_19`, `overridden_by_setenv_bb243390044_15145_51`; interp `micro_focus_3_2_files.rs` (mapped, refused, cobconfig subprocess); java above.
- Not done / open: Java port of cobol32_path; the refusals are plain refusals, not registered unspecified points (as the other mapping refusals of files.rs); the cobconfig tuner list used for 3.2 is still that of 11.0 (V2 ch 26 has 3.2's own list), and `filename_quote_char` handling applies to 3.2 names too.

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
- 2026-12-25 12:24 runtime-engineer: for T0495 (2.3 = levels 16-18): `MappingVersion::of` is in crates/cobaltite-runtime/src/files.rs; a new version is a variant + a `procedures` arm (element procedures) or, like Cobol32, a function taken aside in `micro_focus_path_on`. VC 2.3 U2 BKFHFHNAMES009 writes UNIX lists with ';' and creation also on EXTEND, unlike 3.2's ':'. Level-specific IR choice of the EXTERNAL word is in crates/cobaltite-ir/src/files.rs `assigned` (`whole`).
- 2026-12-25 12:24 runtime-engineer: claims were files.rs only; the change also touched configuration.rs, ir (files.rs, lib.rs, lower.rs), interp/native start, native meta, llvm emit, java files.rs + test, MF-run.toml comment, docs (execution, compatibility README, evidence) — all small and needed by the brief (cobconfig path, Java refusal); no other running task's claims were checked to conflict.
- 2026-12-25 12:24 runtime-engineer: follow-up candidates: Java port of the 3.2 mapping; 3.2's own cobconfig tuner list (Vol 2 ch 26).
- 2026-12-25 12:25 pm: b34e29456 verified; review dispatched. Beyond claims: ir files/lib/lower (T0463 claims ir lowering refusals: possible merge conflict, resolved at batch). Follow-ups: Java port -> T0502, 3.2 cobconfig tuner list -> T0503.
- 2026-12-25 12:29 pm: review must-fix (MF:10 hyphenated EXTERNAL refused; Mfextmap silently ignored for 3.2; Level10 Windows/unknown untested; EXTEND test; zh/ja anchors). Sent back. Points for manual-silent mapping refusals -> T0504.
- 2026-12-25 12:36 runtime-engineer: review must-fix done in 3da8fcd09: (1) IR gives the whole EXTERNAL word for MF:OC4.1 too; object_cobol_mapped (Rust + Java objectCobolMapped) maps by the text after the final hyphen and refuses only when nothing maps it; program tests for MF:3.2/OC4.1/10 (UT-S-MASTER with dd_MASTER opens; UT-S-NONE41 refused), Java cross-check external_names_of_object_cobol_4_1; (2) cobol32_path refuses environment_mapper=TRUE (unit + subprocess program test on Windows platform); (3) Level10 Windows/unknown cobconfig branches tested with the level-10 message; (4) EXTEND with a dd_ path list pinned (program test; docs give the V2 p.72 reading), zh/ja links now use an explicit anchor. Tests: check 0 warnings, runtime lib 142/142, interp micro_focus_3_2_files 3/3, micro_focus 181/181, dialects/objects/pcw green, java 4/4.
- 2026-12-25 12:36 pm: 3da8fcd09 verified; re-review sent.
- 2026-12-25 12:37 pm: re-review: one must-fix (Java unmapped OC4.1 hyphen refusal untested); sent back.
- 2026-12-25 12:39 runtime-engineer: re-review must-fix: external_names_of_object_cobol_4_1 now runs EXTERNAL UT-S-NONE41 in run and Java and asserts the refusal text equal (from "not supported: the file UT-S-NONE41, " to "...opened then"); java micro_focus 4/4; commit faf9076bb.
- 2026-12-25 12:40 pm: faf9076bb verified (the one test the re-review asked for); ready-to-merge.
- 2026-12-25 12:55 pm: merged in batch 257 (main d2e1916dd).
