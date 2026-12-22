---
id: T0191
title: Feedback: VALUE h'8AE9' on PIC 9(4) COMP-5 (MF)
owner: manual-researcher
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 1
actual_min: 13
progress: 100
started: 2026-12-22 12:31
finished: 2026-12-22 12:44
state: merged
worktree: none (research; records go to docs/evidence.md via a later docs commit)
branch: none
depends: []
claims: []
evidence: user feedback 2026-12-22 (screenshot of downstream report: 263 programs, 217 accepted, ~40 refused on purpose; run with --sql oracle:19 --directives "DBCS 3" NOEOF-1A --precompiler-option IRECLEN=200 ORECLEN=200); HRLHLHCLANU943; HRLHLHPDF40R (VC 11.0 en x8Z6XLzodKj7q_Fs5M9XZQ); HRLHLHCLANU014F002; HRCDRHCDIR73; HRCDRHCDIR20; uiadis.htm and uisckb.htm of Server Express 4.0 SP2 / Object COBOL 4.1
commits: []
updated: 2026-12-22
---
## Brief
1 program, four items: VALUE h'8AE9' on PIC 9(4) COMP-5. Cobaltite refuses 'the VALUE does not fit the PICTURE. A COMP-5 item is not truncated to its picture under the MF default; the value is 35561.' Find what MF manuals say about hexadecimal (H'..', X'..') literals in VALUE of numeric/COMP-5 items, whether the VALUE is a byte image, TRUNC/NOTRUNC and COMP-5 picture limits for VALUE, and the default directives. Check the existing Cobaltite rule source (grep the message in crates/) and its page.
Research only: find what the manuals say (page IDs), what was searched, and propose the exact behaviour Cobaltite could implement (or a user-declared option, if manuals are silent). No code. Write findings in Result; search records as a draft for docs/evidence.md in Notes.
## Time
- 2026-12-22 12:31 → 12:44 manual-researcher (13 min)
## Log
- 2026-12-22 12:31 manual-researcher: started; grep refusal in crates/, then reference/ for hex VALUE rules
- 2026-12-22 12:33 manual-researcher: refusal is crates/cobaltite-ir/src/lower.rs:1407 (Kind::Number, `n.put(&mut bytes, number, false, true)` fails); H"8AE9" is already lowered to the number 35561 in crates/cobaltite-ir/src/operands.rs:519-528 (HRLHLHCLANU014F002). The second sentence of the downstream message ("A COMP-5 item is not truncated…") is in no worktree: the downstream tool added it
- 2026-12-22 12:36 manual-researcher: HRLHLHCLANU943 (ED 2.1 en, ED 11.0 ja): COMP-X/COMP-5 limited by storage, not by the 9s, not affected by TRUNC; VALUE rule HRLHLHPDF40R: range "indicated by the PICTURE clause or the USAGE clause" (progress 50%: rule pages found)
- 2026-12-22 12:40 manual-researcher: MF examples with VALUE over the 9s on COMP-X: uiadis.htm `pic 9(2) comp-x value 126`, uisckb.htm `pic 99 comp-x value 255` (SE 4.0 SP2, Object COBOL 4.1); none in VC/ED folders (progress 80%)
- 2026-12-22 12:43 manual-researcher: TRUNC (HRCDRHCDIR73) and COMP-5 directive (HRCDRHCDIR20) read; compiler message lists searched without result; Result written (progress 100%: all brief questions answered)
## Result
**Conclusion.** Accept `VALUE H"8AE9"` on `PIC 9(4) COMP-5`: the VALUE is the number 35561, a COMP-5 item holds what its storage holds (2 bytes, 0 to 65535), and TRUNC does not apply to COMP-5. Store it as a number in COMP-5 byte order (on Intel: E9 8A), not as the byte image 8A E9. The present refusal applies the picture limit (9999), which the MF manuals do not apply to COMP-5 and COMP-X.

Evidence:
- Numeric Literals, HRLHLHCLANU014F002 (ED 2.1 en; VC/ED 3.0–11.0): "hexadecimal binary values can be attributed to numeric literals by expressing literals as: H"nn" … nn can be repeated up to 8 times, but the number of hexadecimal digits must be even." So H"8AE9" is a numeric literal with the value 35561, not a byte string (X"..", which is alphanumeric, would be refused on a numeric item: "a number needs a numeric VALUE" is right there).
- COMPUTATIONAL-X and COMPUTATIONAL-5 Formats, HRLHLHCLANU943 (ED 2.1 en; ED 11.0 ja same text): "Whether the PICTURE character-string consists of "x"s or "9"s, the value that can be stored is limited to the largest binary number for which the allocated storage has space. The item is not affected by the TRUNC, COMP, and ALIGN Compiler directives." The 9s count only for ON SIZE ERROR. Same page: "a PIC X(5) COMPUTATIONAL-5 item with a numeric internal value of: h "12 34 56 78 9A" would be stored as: 9A 78 56 34 12" on reverse-order systems: the H value is a number, laid out in machine order.
- The VALUE Clause, HRLHLHPDF40R (ED 2.1 en; VC 11.0 en x8Z6XLzodKj7q_Fs5M9XZQ, GUID-C090CB06; also lhpdf40r/lrpdf4 of SE 4.0–5.1, NE 4.0–5.1, Mainframe Express 3.0), syntax rule 2 of all formats: "all literals in the VALUE clause must be numeric and have a value that is within the range of values indicated by the PICTURE clause or the USAGE clause. If the usage is other than float-short or float-long this value must not require truncation of non-zero digits." For COMP-5/COMP-X the range is the one HRLHLHCLANU943 gives (storage); 35561 in 2 bytes needs no truncation.
- MF's own examples give a VALUE above the 9s on COMP-X: Server Express 4.0 SP2 `uiadis.htm` (Adis, x"AF" parameters) `03 filler pic 9(2) comp-x value 126.`; `uisckb.htm` (sample program) `05 row-number pic 99 comp-x value 255.` Both also in Object COBOL 4.1. HRLHLHCLANU943 puts COMP-X and COMP-5 under the same storage rule.
- TRUNC, HRCDRHCDIR73 (VC 11.0 ja; default TRUNC"ANSI"): every parameter speaks only of "COMP、BINARY、および COMP-4 項目". COMP-5 is not named, consistent with HRLHLHCLANU943.
- COMP-5 directive, HRCDRHCDIR20 (VC 11.0 ja; default COMP-5"2"): only the sign of values stored in unsigned COMP-5; with "2" negatives are stored in two's complement, so unsigned COMP-5 "behaves like COMP-X".

Proposed behaviour (lower.rs initial_value, Kind::Number):
1. USAGE COMP-5 and COMP-X (also PIC X(n) COMP-5/COMP-X): a numeric VALUE (decimal or H"..") is accepted when, scaled to an integer by the picture's decimal places with no non-zero digit dropped, it fits the allocated bytes: unsigned 0 … 2^(8n)−1, signed −2^(8n−1) … 2^(8n−1)−1. Bytes: COMP-X big-endian; COMP-5 in the configured machine order. `PIC 9(4) COMP-5 VALUE H"8AE9"` → 35561, bytes E9 8A on little-endian.
2. Still refused: a value beyond the storage (e.g. `PIC S9(4) COMP-5 VALUE H"8AE9"`, 35561 > 32767; `PIC 9(2) COMP-5 VALUE 256`), a negative VALUE on an unsigned item (syntax rule 1), dropped non-zero decimal digits, and H literals that are not 2–16 even hex digits (already).
3. COMP/BINARY/COMP-4/COMP-3/DISPLAY: keep the picture limit (TRUNC"ANSI" default and the VALUE rule); NOTRUNC is not evidence for VALUE (HRCDRHCDIR73 speaks of stored data, not VALUE), so no change there.
4. Error text for case 2: "the VALUE does not fit the storage of the COMP-5 item (HRLHLHCLANU943)".

Tests that should pin it (names cite the page):
- `mf_comp5_value_above_picture_fits_storage_hrlhlhclanu943`: `01 N PIC 9(4) COMP-5 VALUE H"8AE9".` DISPLAY N → 35561; bytes E9 8A (little-endian).
- `mf_comp5_value_decimal_above_picture_hrlhlhclanu943`: `PIC 9(4) COMP-5 VALUE 65535` accepted; `VALUE 65536` refused.
- `mf_comp5_signed_value_beyond_storage_refused_hrlhlhclanu943`: `PIC S9(4) COMP-5 VALUE H"8AE9"` refused.
- `mf_compx_value_above_picture_uisckb`: `PIC 99 COMP-X VALUE 255` (uisckb.htm, SE 4.0 SP2) → 255, byte FF; `PIC 9(2) COMP-X VALUE 126` (uiadis.htm).
- `mf_comp_value_above_picture_still_refused_hrlhlhpdf40r`: `PIC 9(4) COMP VALUE H"8AE9"` keeps "the VALUE does not fit the PICTURE".
- Existing `programs.rs:219` (`PIC 9 VALUE 12`) stays.

Docs: semantic-rules.md / MF-run.toml comment near `comp-5 = "wraps"`, compatibility.md MF row if VALUE on COMP-5 is listed; en/zh/ja. No commits from this task (research only).

## Notes for others
PM: a runtime/IR task is needed for the change above (lower.rs:1395-1410, `n.put(.., false, true)` checks the picture for COMP-5 too). Draft for docs/evidence.md (and zh/ja), section "Micro Focus: VALUE above the picture on COMP-5 and COMP-X":

> **Searched on 2026-12-22.** Conclusion: a VALUE on COMP-5/COMP-X is limited by the storage, not the picture (HRLHLHCLANU943, HRLHLHPDF40R); link from semantic-rules.md.
> - `reference/micro-focus/enterprise-developer-2.1-en/` and `enterprise-developer-11.0-ja/`: HRLHLHCLANU943 (storage limit, not affected by TRUNC), HRLHLHCLANU014F002 (H"nn" numeric literals), HRLHLHPDF40R (VALUE range "PICTURE clause or the USAGE clause").
> - `visual-cobol-11.0-en/` x8Z6XLzodKj7q_Fs5M9XZQ (VALUE clause, same rule); oeQ~lmEDunT01ly3h64sHA (format rules of another dialect: range of the PICTURE) and tGuHT1MntqOzDg9S7O22DA (Report Section VALUE) say only "PICTURE clause"; NwOth74Esi1T1AIdlMUCvg is the ACUCOBOL USAGE page (not MF native).
> - `visual-cobol-11.0-ja/` HRCDRHCDIR73 (TRUNC names only COMP, BINARY, COMP-4) and HRCDRHCDIR20 (COMP-5"2").
> - Examples with a VALUE above the 9s on COMP-X: `server-express-4.0-sp2/uiadis.htm`, `uisckb.htm`, same in `object-cobol-4.1/`; no such example in the Visual COBOL or Enterprise Developer folders, and no COMP-5 example with an H VALUE in any folder.
> - Compiler messages (`vcedmessages-12.0-en/`, COBCH*.html of VC 3.0–11.0 ja, SE 4.0 SP2 error pages): no message on a VALUE above the picture.

- PM 12:50: research accepted; conclusion goes to docs in T0192; closes when T0192 merges.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
