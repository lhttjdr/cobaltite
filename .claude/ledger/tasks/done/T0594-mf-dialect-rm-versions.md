---
id: T0594
title: "DIALECT"RM" per version (R1)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2
actual_min: 19
progress: 100
state: merged
started: 2026-12-26 00:26
finished: 2026-12-26 00:42
updated: 2026-12-26 00:45
worktree: ../koopa-rs-t0594-mf-dialect-rm-versions
branch: t0594-mf-dialect-rm-versions
depends: T0592
claims: crates/cobaltite-rules options.rs (DIALECT lists), MF-run.toml
commits: [9d7fc415d, b746b64c3, 2acf328fa]
---

## Brief

Refuse DIALECT"RM" before ED/VC 2.3U1 (HRCDRHCDIR2P); the two directive lists (2.3U1/U2: 26, ALIGN"4"; 3.0-12.0: 27, ALIGN"4 FIXED", NOFASTINIT; GUID-FFB75D4D, byc1742952256386); RM"ANSI" through the dialect. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-26 00:26 → 00:40 runtime-engineer (14 min)
- 2026-12-26 00:41 → 00:42 runtime-engineer (2 min)
- 2026-12-26 00:42 → 00:45 reviewer (3 min)

## Log

- 2026-12-26 pm: created from T0592's split.
- 2026-12-26 00:30 runtime-engineer: read T0592 evidence (5d47c93a4) and GUID-FFB75D4D of ED 2.3U1/3.0/11.0 ja in reference/ (lists confirmed: 26 with ALIGN"4", 27 with ALIGN"4 FIXED" NOFASTINIT).
- 2026-12-26 00:34 runtime-engineer: RM into MF_DIALECTS (3.0-12.0 list), MF_DIALECT_CHANGES Ed23U1To23U2 (-ALIGN"4 FIXED" -NOFASTINIT +ALIGN"4"), RM_CAME_WITH_2_3_UPDATE_1 guard (level <18 or before 2.3U1), MF_DIALECTS_REFUSED removed; tests in rules, interp micro_focus_dialects.rs, java micro_focus.rs; docs option-effects + compat README en/zh/ja. Progress 80% (code+tests+docs written, not run).
- 2026-12-26 00:39 runtime-engineer: EC2: rules all green (lib 80/80 incl. micro_focus_dialect_rm_by_version, dialects_and_what_keeps_them_refused), interp micro_focus_dialects 9/9, java dialect_rm 1/1, manual_pages 3/3, grammars green; check --workspace --tests 0 warnings. Commit 9d7fc415d. Progress 100%.
- 2026-12-26 00:42 runtime-engineer: on PM request merged t0592-dialect-rm-bs2000 (5d47c93a4) as b746b64c3; reworded the RM rows of "What keeps each refused now" in docs/{,zh/,ja/}evidence/micro-focus.md (2acf328fa). git grep MF_DIALECTS_REFUSED: only the historical review line in .claude/ledger/tasks/done/T0401-mf-23-dialect-sets.md (another task file, left as is). Docs only, no rebuild.
- 2026-12-26 00:45 reviewer: PASS for 9d7fc415d and 2acf328fa; merge b746b64c3 clean (its diff against 9d7fc415d is exactly T0592's 5d47c93a4 content, against 5d47c93a4 exactly 9d7fc415d). Checked: lists against stored GUID-FFB75D4D of ED 2.3U1, ED/VC 2.3U2 (26, ALIGN"4", no NOFASTINIT), ED 3.0, 5.0, VC 11.0 (27, ALIGN"4 FIXED", NOFASTINIT), none in ED 2.3; version guard (level <18 or before 2.3U1; MF:18 = 2.3U2 takes the 2.3U1 list) right; each refusal reached by a program in $SET and from outside (interp), in Java before translation; docs en/zh/ja, CJK spacing fine, no table cell change needed; no todo.md. Golden not needed: no golden/NIST source has DIALECT"RM". Non-blocking: (1) crates/cobaltite-grammars/src/dialects.rs:637 sets fold_copy_name from the list even when the list names no FOLDCOPYNAME, so DIALECT"RM" (and already DIALECT"ACU") drops an earlier FOLDCOPYNAME"UPPER" for COPY lookup; the RM page names none, so it should stay; RM is refused, ACU is the real case -> PM: new task. (2) COPYEXT",cbl,CBL" now applies under DIALECT"RM" in copybook lookup (COPY X with only X.cpy no longer found); follows the page and the program is refused anyway, but no grammar test pins it. (3) The IBMCOMP-subset/CALL-flag guard is only the exact-message tests; T0595-T0599 must not just update the expected text.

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
- 2026-12-26 00:42 runtime-engineer: (done) T0592 merged into this branch and the evidence row reworded (2acf328fa).
- 2026-12-26 00:40 runtime-engineer: T0595-T0599 change the expected RM message in micro_focus_dialect_rm_by_version, dialect_rm_by_version_guid_ffb75d4d and dialect_rm_refused_guid_ffb75d4d when they clear ASSIGN-PRINTER"" etc.; the IBMCOMP subset and CALL flag must be done or refused before the list stops refusing.
- 2026-12-26 00:41 pm: 9d7fc415d; asked to merge T0592 branch and reword the RM row (MF_DIALECTS_REFUSED removed); then review. T0592 will ride in with T0594.
- 2026-12-26 00:42 pm: 2acf328fa verified; review dispatched.
- 2026-12-26 00:46 pm: review PASS; ready-to-merge at 2acf328fa (batch 276, carries T0592).
- 2026-12-26 01:06 pm: merged in batch 276 (main a480da89b).
