---
id: T0401
title: "MF 2.x: DIALECT directive sets by version; COB370 vs COBOL370 as unspecified point"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 49
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0401-mf-23-dialect-sets
branch: t0401-mf-23-dialect-sets
depends: T0400 (same file)
claims: crates/cobaltite-rules/src/options.rs and its tests
commits: [fcce4f116, b68e4de7b]
updated: 2026-12-25 03:10
---

## Brief

Area D: DIALECT sets are taken from 11.0; the 2.x dialect pages differ (no ALIGN OPT, no FASTINIT, no TRUNCCALLNAME"8", HOSTNUM*"2", the COB370 names, COMS85). The 2.x DIALECT page (2P) lists COBOL370, its sub-page B3 says COB370/371/372; T0395 searched ED 2.1 English (no directive pages) and English 2.3 (404). Before deciding, search 3.0+ ja/en DIALECT pages and record in evidence; if still conflicting, register an unspecified point per the policy (refuse by default; unguaranteed accepts both names).
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time

- 2026-12-25 02:16 → 02:55 runtime-engineer (39 min)
- 2026-12-25 03:00 → 03:10 runtime-engineer (10 min)

## Log

- 2026-12-25 pm: created from T0395's proposed areas.
- 2026-12-25 02:40 runtime-engineer: research done. Extracted the item lists of HRCDRHCDIRB0-BC (+ DOSVS GUID-890698BF) of ED 2.1, 2.2, 2.2U1, 2.2U2, 2.3, 2.3U1, 2.3U2, 3.0, 4.0, 5.0-10.0 and diffed with 11.0: groups 2.1-2.2U1 / 2.2U2-2.3 / 2.3U1-U2 (only ENTCOBOL, DOSVS differ) / 3.0 / 4.0 / 5.0; 6.0-10.0 = 11.0. MF at 2.x: ALIGN"8", no FASTINIT, +NOEXTINDEX NOFLAGCD NOOLDSTRSUB (also 3.0-5.0), +COMP5-BYTE-ORDER"NATIVE" (2.1-2.2U1). ANS85: +COMS85 up to 4.0 (so refused there as standalone COMS85 is), no TRUNCCALLNAME before 3.0. Fetched DOSVS GUID-890698BF of ED22U1, ED22U2, ED23 (2.1/2.2: 404; their 2P links HRCDRHCDIRB4, 404) and ED30-ED110 Eclipse: reference/ (README row + SHA256SUMS pending).
- 2026-12-25 02:40 runtime-engineer: COB370 search: 2P of 2.1-2.3 lists COBOL370 (link to B3), B3 body DIALECT"COB370/371/372" in 2.1-2.3U2, English <title> "COB370, COB371 and COB372 DIALECT settings" (2.x); 2P of 2.3U1/U2 lists the page titles (COB370); 3.0-11.0 B3 body COBOL370..372, ja title still COB370 but English title COBOL370 (3.0 feedback subject; 7.0-12.0 en toc); SX 4.0 SP2 cyadir DIALECT list COBOL370 (only), its set PERFORM-TYPE"COB370". PERFORM-TYPE page (53): COB370 2.1-4.0, COBOL370 and OS390 from 5.0. RECMODE (5H): COB370 to 2.3, COBOL370 from 2.3U1. Decision: at 2.1-2.3U2 both DIALECT names lead to the same set, which is refused (COBFSTATCONV) at every level, so no program depends on the name: no registry point now (also unspecified/*.toml is claimed by T0410); the code says it becomes one if COBFSTATCONV is ever supported.
- 2026-12-25 02:40 runtime-engineer: PM cobol.dir question: HHBUCHCOMP09 of ED 2.3 says "cobol.dir ファイルに指定された指令がコンパイラに拒否された場合は、コンパイルは継続されます": the pass-over (with remark PRT002, docs/using/input/README.md:528) follows the page; not a hidden refusal. progress 30% (research done; code, tests, docs left).

- 2026-12-25 02:55 runtime-engineer: committed fcce4f116 (options.rs DialectBook deltas per product, COB370 names of DIALECT/RECMODE/PERFORM-TYPE by product, COMP5-BYTE-ORDER"NATIVE" 2.1-2.2U2; new interp tests micro_focus_dialects.rs; docs en/zh/ja; reference README+SHA256SUMS). EC2: rules all ok (lib 77/77, manual_pages 3/3), interp micro_focus 167 (+4 ignored), dbcs 43, defaults 5, values 8, dialects 7/7; java micro_focus 62/62; workspace check 0 warnings. progress 100.

- 2026-12-25 03:15 reviewer: review of fcce4f116 (648a1af92..HEAD), read-only: MUST-FIX. (1) COMP5-BYTE-ORDER is taken at 2.3, 2.3U1, 2.3U2 and MF:18 (options.rs MF_LEVELS_16_TO_19 0b0111 + arm `Some(16..=18)`; tests micro_focus_dialects.rs:175 and options.rs pin MF:18 as taken), but HRCDRHCDIRCD is absent from 2.3 on (tools/mf-manuals/ja-editions-directives.tsv:338; 0W 2.2U2->2.3 drops comp5-byte-order), and dialect_book in the same commit reads MF:18 as 2.3U2: refuse after 2.2U2 (a "gone with" counterpart of MF_CAME_WITH), test at MF:2.3/2.3U2/18. (2) Levels <16: DIALECT still executes the 11.0 lists although the commit knows they differ (SE 4.0 SP2 cyadir DIALECT"MF" has no FASTINIT, has NOCOMS85, DBCS"3", SEG ...); e.g. MF:12 `NOFASTINIT DIALECT"MF"` + INITIALIZE of a table with FILLER runs FASTINIT. Documented only as a statement in dialect-versions.md ("not followed yet"), not in todo.md, not refused: refuse DIALECT at levels <16 where the cyadir list differs (or follow it), at least a todo.md item + PM task. NITS: COMP5-BYTE-ORDER"PORTABLE" refused without reason text, and the standalone directive is in no doc; PERFORM-TYPE"COBOL370"/"OS390" refusal at MF:12 untested; dialect-versions "refused as they set COBFSTATCONV or NOANS85" omits BS2000. OK: MF/ANS85 deltas (the only observable dialects; the rest stay refused) match TSV B0/B7/CD; COB370 analysis and no-registry decision sound and documented; DOSVS 2.1/2.2; RECMODE/PERFORM-TYPE names with program tests; en/zh/ja, compat rows, reference README + 11 SHA lines (files in main reference/, gitignored as usual); cobol.dir pass-over cites HHBUCHCOMP09 (PASSES_OVER).

- 2026-12-25 03:10 runtime-engineer: review fixes committed b68e4de7b. (1) MF_GONE_WITH (COMP5BYTEORDER, 18, "2.3"): refused at 2.3, 2.3U1, 2.3U2, MF:18 with COMP5_BYTE_ORDER_GONE_WITH_2_3 (HRCDRHCDIRCD absent from 2.3, ja-editions-directives.tsv); NATIVE still taken at 2.1-2.2U2, MF:16, MF:17; PORTABLE refused with reason COMP5_PORTABLE. (2) DIALECT"MF"/"ANS85" refused at levels <16 (DIALECT_LISTS_BEFORE_16, names cyadir OC 4.1, SX 1.0-4.0 SP2, the SX 4.0 SP2 MF list differences, no book of 13-15 and what was searched); other dialects there stay refused for what they set; no todo entry (T0420 by PM). Nits: PERFORM-TYPE"COBOL370"/"OS390" at MF:12 tested (rules + program); BS2000 wording. Program tests in micro_focus_dialects.rs (comp5 at MF:2.3/2.3U1/2.3U2/18 in $SET and from outside; new dialect_mf_and_ans85_refused_before_level_16_cyadir at MF:10/12/SX4.0SP2/13/15, $SET and outside). Docs en/zh/ja: dialect-versions.md, compatibility note. EC2: rules all ok (lib 77/77, manual_pages 3/3, others ok), interp micro_focus_dialects 8/8, micro_focus 167 (+4 ignored), dbcs 43, defaults 5, values 8; workspace check --tests 0 warnings. progress 100.

- 2026-12-25 03:12 reviewer: re-review of b68e4de7b (fcce4f116..HEAD), read-only: PASS (nits only). (1) MF_GONE_WITH + missing_at_level: COMP5-BYTE-ORDER (and NO-form) refused at MF:2.3/2.3U1/2.3U2/18, still taken at 2.1-2.2U2/16/17; program tests in $SET and from outside; rules test pins the message. (2) PORTABLE refused with COMP5_PORTABLE reason, tested at 2.1-2.2U2/16/17; doc bullet en/zh/ja. (3) DIALECT"MF"/"ANS85" (and ROCKET->MF) refused at levels <16 with DIALECT_LISTS_BEFORE_16 naming cyadir OC 4.1/SX 1.0-4.0 SP2 and the 13-15 search; arm precedes the Effect::Dialect arm, so nothing is applied; program test at MF:10/12/SX4.0SP2/13/15 by $SET and from outside, plus baseline run without DIALECT; other dialects at <16 refused by what they set (NOANS85/COBFSTATCONV, ACU by missing_at_level, RM by MF_DIALECTS_REFUSED). (4) PERFORM-TYPE COBOL370/OS390 at MF:12 tested (rules + program). (5) BS2000 wording (HRCDRHCDIR1K) en/zh/ja. Docs en/zh/ja and compat notes consistent, CJK spacing ok. Callers below level 16: no test/tool/LSP/GUI/NIST/golden passes DIALECT"MF"/"ANS85" with MF:<16 (communication.rs MF:12, micro_focus.rs MF:7/8/12, micro_focus_dbcs.rs MF:NE5.1/SX4.0SP2/3.2, lsp server.rs MF:OC4.1 use no DIALECT; no code synthesizes a DIALECT setting; NIST/golden use no MF level); DIALECT in cobol.dir at <16 is passed over with PRT002 as documented (HHBUCHCOMP09). NITS: PM asked for a todo.md item (en) for the pre-16 lists, none added (T0420 covers it in the ledger) - PM to decide; compat note gives "cyadir lists differ" as the only reason, though 13-15 are refused for having no book (dialect-versions.md states both).

## Result

DIALECT at MF 2.1-5.0 now uses the item lists of each product (HRCDRHCDIRB0-BC, GUID-890698BF), as deltas to 11.0: groups 2.1-2.2U1, 2.2U2-2.3, 2.3U1-U2, 3.0, 4.0, 5.0; 6.0-10.0 = 11.0. DIALECT"MF" at 2.x no longer sets FASTINIT; ANS85 sets COMS85 up to 4.0 (refused there); DOSVS at 2.1/2.2 refused (no page). COB370 vs COBOL370: both accepted at 2.1-2.3U2 (same set, refused via COBFSTATCONV at every level), so no registry point; RECMODE"COB370" to 2.3, "COBOL370" from 2.3U1; PERFORM-TYPE"COB370" 2.1-4.0, "COBOL370"/"OS390" from 5.0. Search record in docs/evidence/micro-focus.md. The T0400 note "SIGN DYNAMIC/EXTERNAL" is ASSIGN"DYNAMIC"/"EXTERNAL", same in 2.x pages: no change. cobol.dir pass-over is backed by HHBUCHCOMP09 (ED 2.1-2.3).

Tests: see last log line. Docs: dialects/dialect-versions.md, dialects/compatibility/README.md, evidence/micro-focus.md (en/zh/ja); reference/README.md, SHA256SUMS.

Review fixes (b68e4de7b): COMP5-BYTE-ORDER refused from 2.3 on (MF_GONE_WITH), PORTABLE with a reason; DIALECT"MF"/"ANS85" refused before level 16 (cyadir lists differ; real lists are T0420).

Open: per-product DIALECT lists before level 16 (T0420); PERFORM-TYPE ENTCOBOL/VSC2 values at <=12 unchecked; COB370 naming becomes a registry point only if COBFSTATCONV is ever supported.

## Notes for others
- 2026-12-25 pm: from T0399 (tasks/T0399-mf-23-defaults.md Notes): $SET DIALECT"MF" at 2.x still turns FASTINIT on (dialect sets from 11.0); handle here.
- 2026-12-25 pm: from T0400 review (tasks/T0400-mf-23-values.md Log): the 11.0 DIALECT sets also apply at 2.x DIALECT"MF" SIGN"DYNAMIC" and BS2000-OFFLOAD SIGN"EXTERNAL"; handle with the dialect sets by version.
- 2026-12-25 02:16 pm: dispatched from t0400 tip 648a1af92. Also check: a directive 2.3 lacks (e.g. EBC-COL-SEQ) given in cobol.dir is passed over silently (T0400 Result) — is that what the 2.3 pages say for cobol.dir, or a hidden refusal?
- 2026-12-25 02:56 pm: verified fcce4f116; review dispatched.
- 2026-12-25 03:00 pm: review must-fix (Log above): (1) refuse COMP5-BYTE-ORDER after 2.2U2, tests at MF:2.3, MF:2.3U2, MF:18; (2) levels below 16: refuse DIALECT"MF"/"ANS85" with a message naming the unchecked per-version lists, add todo.md item (en only) and PM task T0420 for the per-version lists; nits: PORTABLE reason + doc, PERFORM-TYPE COBOL370/OS390 at MF:12 test, BS2000 wording. Fresh runtime-engineer dispatched.
- 2026-12-25 03:10 pm: verified b68e4de7b; re-review dispatched. Open noted: PERFORM-TYPE ENTCOBOL/VSC2 at level 12 and below unchecked (fold into T0420).
- 2026-12-25 03:13 pm: re-review pass; ready-to-merge (batch 244). T0420 is enough (no todo entry).
- 2026-12-25 03:33 pm: merged in batch 244, main 518d98092 (3276 passed, golden 3/3, NIST same, oracle 84, mq 21).
