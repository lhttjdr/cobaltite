---
id: T1251
title: "Hitachi: commits 7 to 13 of T0614 (file keys, display, HITACHI executes)"
short: "日立执行规则：其余提交（7–13）"
state: running
priority: high
size: L
estimate_h: 7
actual_min: 28
depends: [T0614]
claims: []
started: 2026-12-31 07:58
progress: 10
updated: 2026-12-31 08:27
---

## Brief

Order: commit 8 (files.variable-contents = not-used) before 7. Passed design of T0614. Gap to close: with binary-byte-order = big-endian HITACHI runs BINARY-LONG with the lowest byte first without a word: the key must hold for every binary item or the program is refused, as the page says. Java refuses DISPLAY of signed items even where URR070 is accepted: correct or tell. Details in tasks/T0614.
- NOT <> could run as a logical NOT: 3021-3-605-60 p. 455 does not list <> among the operators whose NOT can be read in two ways (T0614).
- Row ids: HIT-070 to 170 are of this task, 171 to 199 of T0614 (confirmed by the PM).
- PM 2026-12-30: `run` tells Hitachi debugging lines too (they are comments there, the clause is only a note): a warning as in check; row with T1213 (design/debugging-lines.md).

## Time

- 2026-12-31 07:58 → 08:08 task-investigator (10 min)
- 2026-12-31 08:09 → 08:27 feasibility-checker (18 min)

## Log

- 2026-12-31 08:05 task-investigator: loop 0 study `studies/T1251.md` (83 lines): design §8 lines 7–13 mapped to S1 (8, 7; HIT-070..112 + T0614 rows), S2 (9, 10; HIT-113..144), S3 (11, 12, 13; HIT-145..170, HIT-022), 8 h (9 h if D1); gap 1 (big-endian BINARY-LONG) verified closed on main by HIT-188 on pool i-07b1f5893076ae67f (8 passed, 0 failed, 4/173 cases); gap 3 NOT <> needs a third `run.abbreviated-not` value (rows 062–065, 191 move to run); gap 2 Java signed DISPLAY = decision D1; gap 4 debug lines needs T1213 (running, batch 303) = D2; 7 decisions. Submitting study gate.
- 2026-12-31 08:27 feasibility-checker: loop 0 PASS with notes; checked in studies/T1251.md §9: A2 proved by pool trial (section-3+4 file keys -> DISPLAY runs rc0; line 8 alone -> 37 missing); A3 proved (AsWritten sites ir/runtime/interp/native/Java; device refusal needs file context; FILE_RULES hides it in shipped S1); A4 proved (X 456/default + X 564; third enum; proxy outputs for 062-065 GC and 191 IBM recorded); A5 proved wider (zoned Last/First/Leading sign front, Trailing separate behind, minus zero, packed; displayDigits wrong; ~1-1.5 h); A6 proved (IR only; NOT_YET entry removed; files.rs:417 likely unchanged); A7 proved (0 HITACHI rows; 5 interp + 5 semantics + backend test files); 4.5 h low (7-9 h or split D1/D4); rows 070..112 have no cases yet and 6 of 100..112 are no-test; points in selfcheck/T1251-points.md P1-P12.
- 2026-12-31 08:08 task-investigator: PM decisions applied to studies/T1251.md (81 lines): D1 Java sign-in-front in S1 (+1 h, 4.5 h); D2 debug-line warning dropped from T1251 (T1213's, no dependency); D3 new rows plain ids per row-ids.md:250, but flagged that HIT-171..190 are already T0614 rows (only HIT-126..129 unused; S1 needs 2 rows); D4 NOT <> third abbreviated-not value in S1; D5 HIT-162/165/166 no-test until T1181 slices 3/4; D6 HIT-170 guide limit only; D7 T1251 = S1 only, S2/S3 separate tasks later; T1181 needs them too. Study resubmitted at gate for feasibility-checker.
