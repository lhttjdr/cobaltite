---
id: T0398
title: "MF 2.3: DBSPACE $SET placement by version, refusal reasons by version"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 21
progress: 100
started: 2026-12-25 00:34
finished: 2026-12-25 00:55
state: merged
worktree: ../koopa-rs-t0398-mf-23-set-reasons
branch: t0398-mf-23-set-reasons
depends: T0389, T0395 merged
claims: crates/cobaltite-rules/src/options.rs and its tests
commits: [eb5427a55, 99b9b4def]
updated: 2026-12-25 00:59
---

## Brief

Area A: DBSPACE may be set anywhere in 2.1-2.3 and only initially from 2.3U1 (HRCDRHCDIR2J); Cobaltite refuses a late DBSPACE at every version. Area E: refusal reasons that are wrong for 2.3 (CHECKREFMOD: its 'JVM only' reason; 2.3 has no restriction), keep the refusal where it holds.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time

- 2026-12-25 00:34 → 00:44 runtime-engineer (10 min)
- 2026-12-25 00:45 → 00:51 rules-reviewer (6 min, review)
- 2026-12-25 00:56 → 00:59 rules-reviewer (3 min, re-review)
- 2026-12-25 00:50 → 00:55 runtime-engineer (5 min, review fixes)

## Log

- 2026-12-25 pm: created from T0395's proposed areas.

- 2026-12-25 00:40 runtime-engineer: read brief, tsv areas A/E, page copies: 2J $SET 任意 in 2.1/2.2/2.2U1/2.2U2/2.3, 初期 in 2.3U1/2.3U2/3.0/4.0, 最初の行 from 5.0; GUID-874F9C72 2.3 no restriction, 2.3U1/U2 managed only, 11.0 JVM only.
- 2026-12-25 00:40 runtime-engineer: options.rs: dbspace_is_anywhere (levels 16-17, products before 2.3U1) → DBSPACE/NODBSPACE taken between programs, refused in a program where it changes a setting (DBSPACE_IN_PROGRAM); Initial message says 初期 for DBSPACE at levels 18-19; checkrefmod_refused by product (2.3 untold / U1-U2 managed / 19+ JVM). 2 tests. Docs en/zh/ja: options.md, option-effects.md, dialect-versions.md. First lib run (options filter) 46/46 ok. progress 70 (code+tests+docs; left: full rules tests, check, commit).
- 2026-12-25 00:44 runtime-engineer: EC2: cobaltite-rules all binaries ok (lib 72/72 incl. the 2 new tests, manual_pages and others all ok), cargo check --workspace --tests: no warnings. Committed eb5427a55. progress 100.

- 2026-12-25 00:50 rules-reviewer: review of eb5427a55: MUST-FIX. (1) DBSPACE_IN_PROGRAM (options.rs:62) says "no page tells what it does to the statements around it": false. HHBUCHCOMP08 of ED 2.3 ja (already cited in docs/evidence/micro-focus.md) says a directive in a $SET other than the first takes effect for the compilation after that $SET. The refusal is justified only as a limit here (settings per program, as LITVALSIZE): reword code+docs en/zh/ja to cite HHBUCHCOMP08 and say per-position settings are not done here, or implement per statement as SPZERO (Program::spaces_zero). (2) dbspace_is_anywhere keeps levels <16 Initial "whose manuals were not read": cyadir of OC 4.1 (level 10), SE 2.2 SP1 (11) and SE 4.0 SP2 (12, CP932) give DBSPACE "$SET: Any"/"任意の行"; the new test pins MF:12 refused citing HRCDRHCDIR2J "最初の行" (a 5.0+ page). Extend (13-15 by the usual before/after rule) or justify. (3) checkrefmod_refused gives "JVM COBOL only" at levels 19-20 (3.0, 4.0, 5.0): HRCDRHCDIR0D/0W of ED 3.0, 4.0, 5.0 ja say managed COBOL; JVM from 6.0 (0D of 6.0-10.0). Test pins MF:3.0 -> jvm. Minor: HRCDRHCDIR0W of ED 2.1 has no CHECKREFMOD, MF:2.1 gets the "page of 2.3" reason (MF_CAME_WITH with first product 2.2 would fit). Doubt: the 2.3 "untold" CHECKREFMOD reason is an unspecified point outside the UDI registry. OK: boundaries 16/17/2.2U2/2.3 vs 2.3U1/2.3U2/18; refusals tested at Settings::apply with exact messages; settings restored; docs en/zh/ja match, CJK spacing ok; no vendor comparison; no Cargo change.
- 2026-12-25 00:53 runtime-engineer: review fixes. (1) Chose to keep the in-program refusal and reword it as a Cobaltite limit citing HHBUCHCOMP08 (code, test, docs en/zh/ja). Why: a per-statement DBSPACE (as SPZERO) would touch cobaltite-semantics/interp (the DBCS space in SPACE, padding, CONVSPACE reading), outside this task's claims, and is well over 45 min. (2) dbspace_is_anywhere now covers every level up to 17 (OC 4.1 cyadir "$SET: Any" level 10, SE 2.2 SP1 level 11, SE 4.0 SP2 「任意の行」 level 12; 13-15 by the 12/16 rule). Test: MF:OC4.1, SX2.2, SX4.0SP2, 10, 12, 14 are accepted between programs; the MF:12 "最初の行" pin is removed. (3) CHECKREFMOD gives the managed reason for 2.3U1-5.0 (levels 18-20, HRCDRHCDIR0D/0W of 3.0/4.0/5.0) and JVM from 6.0 (21+); MF_CAME_WITH row CHECKREFMOD 16/"2.2" (2.1 0W does not list it): MF:2.1, 12 and 15 refuse CHECKREFMOD and NOCHECKREFMOD as not there. EC2 run started.
- 2026-12-25 00:55 runtime-engineer: EC2: cobaltite-rules all binaries ok (lib 72/72, manual_pages ok), cargo check --workspace --tests clean. Committed 99b9b4def. state review.

- 2026-12-25 00:59 rules-reviewer: re-review of eb5427a55..99b9b4def: PASS. (1) DBSPACE_IN_PROGRAM now a Cobaltite limit citing HHBUCHCOMP08 and the cyadir pages; (2) dbspace_is_anywhere l<=17 || before 2.3U1, tested at OC4.1/SX2.2/SX4.0SP2/10/12/14 between programs and in program; MF:12 row removed from Initial list; (3) CHECKREFMOD managed 18(U1+)-20, JVM 21+, came-with row from 2.2 refuses CHECKREFMOD and NOCHECKREFMOD at MF:2.1/12/15, each tested with exact message; docs en/zh/ja match. Nits, not blocking: stale "no page tells" in the code comment at options.rs:1584 and in the first lines of the doc comment of micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j; the search (cyadir x3, HHBUCHCOMP08, 0D 3.0-10.0) is cited in the docs but not added to docs/evidence/micro-focus.md.

## Result

- Review fixes 99b9b4def: (1) the in-program DBSPACE refusal is kept as a Cobaltite limit and cites HHBUCHCOMP08 (per-statement handling would need semantics/interp, outside the claims, and more than 45 min); (2) DBSPACE anywhere at every level up to 17 (OC 4.1, SE 2.2 SP1, SE 4.0 SP2 cyadir); (3) CHECKREFMOD: managed COBOL for 2.3U1–5.0, JVM from 6.0; MF_CAME_WITH from 2.2 (2.1 refuses it and NOCHECKREFMOD as not there). Superseded open points: levels <16 and 3.0–10.0 are now covered.

- Commit eb5427a55 on t0398-mf-23-set-reasons (options.rs + docs en/zh/ja).
- Area A: `dbspace_is_anywhere` (MF:2.1-2.3 products, MF:16, MF:17): DBSPACE/NODBSPACE taken between programs; in a program refused where it changes a setting (message names HRCDRHCDIR2J of ED 2.3 "$SET: 任意"). MF:2.3U1/2.3U2/18/3.0/4.0 refused late naming "初期"; 5.0+, MF and levels <16 keep "最初の行". Test `micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j`.
- Area E: `checkrefmod_refused`: 2.1-2.3/16/17 "page of 2.3 does not tell what a failed check does"; 2.3U1/2.3U2/18 managed COBOL only; 3.0+ and MF JVM only (GUID-874F9C72). NOCHECKREFMOD accepted at all. Test `micro_focus_checkrefmod_reason_by_product_guid_874f9c72`.
- Docs: compatibility/options.md, compatibility/option-effects.md, dialect-versions.md (en/zh/ja). compatibility/README.md version table unchanged (no cell changes: rows stay ◐/✔ as before).
- Tests: `cargo test -p cobaltite-rules` (all binaries) ok; `cargo check --workspace --tests` clean.
- Open: ARITHMETIC "$SET: 不可" in 2.2/2.2U1 (tsv area A row) not done (not in brief). Levels <16: DBSPACE stays Initial (old manuals not read for it). JVM-only reason for 3.0-10.0 not checked page by page (only 11.0 read).

## Notes for others
- 2026-12-25 00:45 pm: eb5427a55 verified; to rules-reviewer. ARITHMETIC $SET row -> T0399.
- 2026-12-25 00:51 rules-reviewer: MUST-FIX (see Log 00:50): DBSPACE reason contradicts HHBUCHCOMP08; levels <=12 $SET Any in cyadir; CHECKREFMOD managed at 3.0-5.0.
- 2026-12-25 00:50 pm: review must-fix sent back (HHBUCHCOMP08 settles mid-program $SET: implement per statement or reword as limit; levels 10-15 Any; CHECKREFMOD managed for 3.0-5.0).
- 2026-12-25 00:53 pm: note: T0388 drops its DBSPACE/CHECKREFMOD lines; your docs own evidence/micro-focus.md (MF 2.3 directive section) and dialect-versions.md bullets for them; T0388 merges in the same batch, expect a small conflict near dialect-versions.md:237.
- 2026-12-25 00:55 pm: 99b9b4def; re-review. Follow-ups: per-statement DBSPACE -> T0403; CHECKREFMOD 2.3 untold -> registry point in T0399.
- 2026-12-25 00:59 rules-reviewer: re-review 99b9b4def PASS (nits in Log 00:59).
- 2026-12-25 00:56 pm: re-review pass; ready-to-merge. Nits (two stale "no page tells" comments, evidence record of the pages searched) -> T0399.
- 2026-12-25 01:12 pm: merged in batch 241 (main 4d3bfd827, pushed).
