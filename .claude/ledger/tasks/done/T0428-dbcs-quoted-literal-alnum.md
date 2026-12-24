---
id: T0428
title: "MF 16-18: a quoted literal of DBCS characters only (no N/G) is alphanumeric, not NCHAR (AMC white paper 6.1-2)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 33
progress: 100
started: 2026-12-25 03:49
finished: 2026-12-25 04:24
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0428-dbcs-literal
branch: t0428-dbcs-literal
commits: [edb86d285, afab3076f]
depends:
claims: national/DBCS literal classification (semantics/ir), tests, docs/execution/national-dbcs.md (en/zh/ja)
---

## Brief

T0424 found (tasks/T0424-browser-research-sweep.md, Result; reference row "Visual COBOL アプリケーション互換性ガイド", updated 2025-12-11): section 6.1 item 2 says the old products took a quoted literal of DBCS characters only (no N/G) as a 2-byte-character literal, a defect fixed in Visual COBOL; example `IF A-WK = "あいう"` is true in Visual COBOL, false in the old products. Cobaltite takes it as NCHAR in VALUE at levels 16-18 (national-dbcs.md, test nchar2_value_by_version_hrlhlhedbc01_s012). Change: alphanumeric from VC 2.1 (levels 16+; HRLHLHDBCS01S015 agrees from 3.0), NCHAR reading only up to level 15. Tests name the white paper section 6.1-2 and the example; docs en/zh/ja; compatibility rows.

## Time
- 2026-12-25 03:49 → 04:09 runtime-engineer (20 min)
- 2026-12-25 04:16 → 04:24 runtime-engineer (8 min)
- 2026-12-25 04:10 → 04:16 reviewer (6 min)
- 2026-12-25 04:24 → 04:29 reviewer (5 min)

## Log

- 2026-12-25 pm: created from T0424 item 1 (later source; PM decision: follow it).

- 2026-12-25 04:05 runtime-engineer: white paper 6.1-2 read (pdftotext p.22). Classification lives in IR literal lowering: new `old_nchar_literal` (national.rs) makes a quoted DBCS-only literal an NCHAR literal with NCHAR at levels <=15 wherever a DBCS literal can be (VALUE of NCHAR item, MOVE, comparisons, STRING...); from 16 alphanumeric (nchar_value text arm removed, message names the white paper). Concatenation parts never taken. Comparison with alnum item at <=15 refused (as N"..."), message names 6.1-2. Figuratives keep <=18 (white paper silent). Java works on IR: same classification, NCHAR items refused there anyway.
- 2026-12-25 04:05 runtime-engineer: tests: micro_focus_dbcs 45/45 (before adding ALL case); new nchar2_quoted_dbcs_literal_white_paper_6_1_2; docs en/zh/ja national-dbcs.md, compatibility README note, evidence/micro-focus.md line. progress 70% (code+tests+docs done; check/related tests running).
- 2026-12-25 04:09 runtime-engineer: EC2 (own target): cargo check --workspace --tests 0 warnings; -p cobaltite-ir -p cobaltite-interp -p cobaltite-java 74 binaries, 1638 passed / 0 failed (incl. micro_focus_dbcs with the ALL case); cobaltite-rules manual_pages 3/3. Committed edb86d285. progress 100%.

- 2026-12-25 04:16 reviewer: verdict CHANGES REQUESTED (1 must-fix, 2 test gaps). (1) Must-fix: level 88 regression at <=15. conditions.rs:330 lowers every 88 value with dbcs_literals=Some(false), so old_nchar_literal now makes `88 C VALUE "日本"` under an alphanumeric item a DBCS value, and named_condition (conditions.rs:298) refuses `IF C` / SET C TO TRUE with "a DBCS literal can only be a value of a level 88 of an item of class DBCS (HRLHLHDBCS0X)". NE 5.1 WP1 lhedbc0s.htm "Condition-name" defines it: an NCHAR literal of a 88 whose item is not NCHAR is treated as an SBCS alphanumeric literal (ja HRLHLHEDBC01 2.3U2 too). Before the change this was accepted; fix (only DBCS/NCHAR parents take it) + test at NE5.1. (2) Test gap: STRING/UNSTRING/INSPECT with such a literal and alphanumeric operands is a new refusal at <=15 (check_dbcs_text) with no test reaching it; add one (refused at NE5.1, accepted at 2.1). MOVE "あいう" TO PIC X at <=15 (G2, bytes, SBCS padding) also unpinned. LENGTH/BYTE-LENGTH: same byte count either way, no test needed. (3) VALUE "あいう" for PIC N at 16-18: refusal is right. HRLHLHEDBC01 VALUE rule (VC 2.3U2 ja, ED 2.1 en HRLHLHEDBC0P) requires an NCHAR-category literal, no conversion (DBCS chapter HRLHLHDBCS01 VALUE likewise); white paper 6.1 item 1 (example `PIC G(10) VALUE "あいう"`) says a literal without G/N is alphanumeric and conflicts with the data type, result may not be as intended, which backs the refusal; suggest citing item 1 too. Doubt (not a defect): 2.x ja s012 still calls it an NCHAR literal and the white paper does not name the fixing version; 2.1 vs 3.0 is a PM call, refusing at 16-18 is the safe side. Minor: check_micro_focus_dbcs appends the quoted-literal note also when the operand is N"..."/G"...". Docs en/zh/ja consistent, CJK spacing ok; #[test] placement ok; no vendor comparison; no Cargo/Java change needed (IR shared).

- 2026-12-25 04:24 runtime-engineer: review fixes (afab3076f): level-88 values of non-NCHAR items keep quoted DBCS literals alphanumeric at <=15 (conditions.rs condition_values); VALUE refusal cites white paper 6.1 item 1; comparison note only when the relation has a quoted DBCS literal (not N"..." alone). Tests added in nchar2_quoted_dbcs_literal_white_paper_6_1_2: MOVE to PIC X (G2) NE5.1/2.1, level 88 IF/SET NE5.1/2.1, STRING/UNSTRING/INSPECT refused NE5.1 run 2.1, N"..." compare without note. EC2: check 0 warnings; ir/interp/java 74 binaries 1638/0; manual_pages 3/3. Docs en/zh/ja national-dbcs.md.
- 2026-12-25 04:29 reviewer: re-review afab3076f: PASS. (1) Level 88 fixed: conditions.rs condition_values sets dbcs_literals to None for a quoted (unprefixed, ALL stripped) value of a non-NCHAR item, so old_nchar_literal leaves it alphanumeric; N"..."/G"..." values and NCHAR parents keep Some(false); test IF C / SET C TO TRUE at NE5.1 and 2.1. (2) STRING/UNSTRING/INSPECT refusal reached at NE5.1 with its message, run at 2.1; MOVE "あいう" TO PIC X(08) pinned (G2, SBCS padding) at NE5.1/2.1. (3) White paper 6.1 item 1 cited in the VALUE message (test checks it) and in docs en/zh/ja; CJK spacing ok. (4) has_quoted_dbcs_literal (national.rs) acceptable: it runs only after the refusal is decided and only chooses the message note; nothing executes. Doubt (non-blocking): it scans text_of(node), so in an abbreviated or concatenated relation (`IF A = N"x" OR "日本"`, `"日" & "本"`, doubled quotes) the note can appear where old_nchar_literal did not take the literal; cleaner later: a flag from old_nchar_literal on the operand. Accepted follow-up: LENGTH/BYTE-LENGTH at <=15.
## Result
- Commit edb86d285 on t0428-dbcs-literal.
- Code: `old_nchar_literal` (crates/cobaltite-ir/src/national.rs), called from `literal_text` (operands.rs): with NCHAR at MF levels <=15 a quoted DBCS-only literal is an NCHAR literal wherever a DBCS literal can be; from 16 alphanumeric. `nchar_value` no longer accepts it at 16-18 (message names white paper 6.1-2). Concatenation parts never taken. Comparison with alnum item at <=15 refused with a 6.1-2 note (white paper shows one case, not the rule). Figuratives (ZERO etc.) unchanged: <=18 (white paper silent).
- Java: translates the IR, so same classification; NCHAR items refused there anyway (doc unchanged).
- Tests: updated nchar2_value_by_version_hrlhlhedbc01_s012 (quoted literal accepted only NE5.1/SX4.0SP2/3.2/12/15, refused 2.1..12.0 with white paper named); new nchar2_quoted_dbcs_literal_white_paper_6_1_2 (white paper example TRUE at 2.1/16/2.3U2/3.0/12.0/MF, refused at NE5.1/SX4.0SP2/3.2/15; without NCHAR TRUE at NE5.1; at <=15 compare with NCHAR item, MOVE to JUSTIFIED, DISPLAY, VALUE ALL "日" = ALL N"日"; at 2.1/12.0 compare and JUSTIFIED move refused).
- Docs: docs/{,zh/,ja/}dialects/compatibility/national-dbcs.md (new paragraph, figuratives paragraph and refused list adjusted), compatibility README note (3 langs), evidence/micro-focus.md record (3 langs).
- STRING/UNSTRING/INSPECT, level 88 and MOVE to alphanumeric now tested (afab3076f). Not tested: FUNCTION LENGTH/BYTE-LENGTH of such a literal at <=15.
## Notes for others
- 2026-12-25 03:49 pm: dispatched from main 518d98092+.
- 2026-12-25 04:10 pm: report received (edb86d285); review dispatched (key: VALUE refusal for PIC N at 16-18).
- 2026-12-25 04:16 pm: review changes (level-88 regression ≤15, two tests, cite white paper 6.1-1) sent back; boundary stays 2.1.
- 2026-12-25 04:24 pm: fixes afab3076f received (clean, trailer ok); quick re-review dispatched. LENGTH/BYTE-LENGTH at <=15 untested: follow-up.
- 2026-12-25 04:25 pm: re-review passed on afab3076f; ready-to-merge. Follow-up T0431.
- 2026-12-25 04:49 pm: merged in batch 247 (main a5d096140), pushed.
