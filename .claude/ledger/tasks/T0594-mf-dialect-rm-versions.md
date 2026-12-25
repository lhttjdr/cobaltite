---
id: T0594
title: "DIALECT"RM" per version (R1)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2
actual_min: 14
progress: 100
state: review
started: 2026-12-26 00:26
finished: 2026-12-26 00:40
updated: 2026-12-26 00:40
worktree: ../koopa-rs-t0594-mf-dialect-rm-versions
branch: t0594-mf-dialect-rm-versions
depends: T0592
claims: crates/cobaltite-rules options.rs (DIALECT lists), MF-run.toml
commits: [9d7fc415d]
---

## Brief

Refuse DIALECT"RM" before ED/VC 2.3U1 (HRCDRHCDIR2P); the two directive lists (2.3U1/U2: 26, ALIGN"4"; 3.0-12.0: 27, ALIGN"4 FIXED", NOFASTINIT; GUID-FFB75D4D, byc1742952256386); RM"ANSI" through the dialect. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-26 00:26 → 00:40 runtime-engineer (14 min)

## Log

- 2026-12-26 pm: created from T0592's split.
- 2026-12-26 00:30 runtime-engineer: read T0592 evidence (5d47c93a4) and GUID-FFB75D4D of ED 2.3U1/3.0/11.0 ja in reference/ (lists confirmed: 26 with ALIGN"4", 27 with ALIGN"4 FIXED" NOFASTINIT).
- 2026-12-26 00:34 runtime-engineer: RM into MF_DIALECTS (3.0-12.0 list), MF_DIALECT_CHANGES Ed23U1To23U2 (-ALIGN"4 FIXED" -NOFASTINIT +ALIGN"4"), RM_CAME_WITH_2_3_UPDATE_1 guard (level <18 or before 2.3U1), MF_DIALECTS_REFUSED removed; tests in rules, interp micro_focus_dialects.rs, java micro_focus.rs; docs option-effects + compat README en/zh/ja. Progress 80% (code+tests+docs written, not run).
- 2026-12-26 00:39 runtime-engineer: EC2: rules all green (lib 80/80 incl. micro_focus_dialect_rm_by_version, dialects_and_what_keeps_them_refused), interp micro_focus_dialects 9/9, java dialect_rm 1/1, manual_pages 3/3, grammars green; check --workspace --tests 0 warnings. Commit 9d7fc415d. Progress 100%.

## Result

Commit 9d7fc415d on t0594-mf-dialect-rm-versions.

- DIALECT"RM" refused before ED/VC 2.3 Update 1, and in SE/NE (levels 11-15): RM_CAME_WITH_2_3_UPDATE_1 (GUID-FFB75D4D, HRCDRHCDIR2P); up to level 10 the existing DIALECT_CAME_WITH_LEVEL_11.
- From 2.3U1 the list of the page per version (MF_DIALECTS "RM" = 3.0-12.0 list; MF_DIALECT_CHANGES for 2.3U1/U2). Refused by the first refused directive of the list: ASSIGNPRINTER"" (HRCDRHCDIR1E); COMP"UNPACKED", DEFAULTCALLS"1024", FILETYPE"21" also refused (RM_REFUSED_ITEMS in the tests).
- RM"ANSI" in the list is only itself (existing Settings::take behaviour), tested by taking the rest of the list: index size stays (NOOLDINDEX), DISPLAY"CRT" stays, rm = Some(true).
- MF_DIALECTS_REFUSED removed. The non-list effects (IBMCOMP subset, CALL flag) are guarded by the exact-message tests: they fail once the list stops refusing, so R2-R6 must handle them first (comment at the RM entry of MF_DIALECTS).
- Java: translation is refused with the same messages (test dialect_rm_refused_guid_ffb75d4d).
- Grammars: micro_focus_dialect("RM") is now known, so the grammars take COPYEXT",cbl,CBL" of the list for DIALECT"RM" (as their doc comment already said).
- Tests: rules (all binaries) green, interp micro_focus_dialects 9/9, java micro_focus dialect_rm 1/1, manual_pages 3/3, grammars green; cargo check --workspace --tests 0 warnings. Not run: golden/NIST (no grammar change).
- Docs: docs/{,zh/,ja/}dialects/compatibility/option-effects.md, docs/{,zh/,ja/}dialects/compatibility/README.md (version paragraph; no table cell changes, support stays refused).

## Notes for others
- 2026-12-26 00:26 pm: dispatched from origin/main.
- 2026-12-26 00:40 runtime-engineer: when T0592 (5d47c93a4) merges, its docs/evidence/micro-focus.md table "What keeps each refused now" names MF_DIALECTS_REFUSED for RM, which this commit removes; the RM refusal is now by RM_CAME_WITH_2_3_UPDATE_1 before 2.3U1 and by the list (ASSIGN-PRINTER"" first) after. The row needs that wording at the merge (en/zh/ja).
- 2026-12-26 00:40 runtime-engineer: T0595-T0599 change the expected RM message in micro_focus_dialect_rm_by_version, dialect_rm_by_version_guid_ffb75d4d and dialect_rm_refused_guid_ffb75d4d when they clear ASSIGN-PRINTER"" etc.; the IBMCOMP subset and CALL flag must be done or refused before the list stops refusing.
