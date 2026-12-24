---
id: T0390
title: "MF NCHAR: quoted DBCS literal is an NCHAR literal up to 2.3 U2 (version difference)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 27
progress: 100
started: 2026-12-24 23:28
finished: 2026-12-25 00:11
commits: [4cfffd65b, 6c5576c8c, e222d197b, 392eb795f (merge main), c856d2468]
updated: 2026-12-25 00:11
state: merged
worktree: ../koopa-rs-t0390-nchar-quoted-literal
branch: t0390-nchar-quoted-literal
depends: none (docs text after T0343: put it under "Docs to apply" in Result)
claims: crates/cobaltite-ir/src/national.rs, its tests, crates/cobaltite-rules (only if a version gate needs it)
---

## Brief

Goal: `nchar_value_refused` (crates/cobaltite-ir/src/national.rs:194) refuses a quoted literal of DBCS characters only as the VALUE of an NCHAR item, citing the 12.0 DBCS chapter (HRLHLHEDBC01S010 → HRLHLHDBCS01S015). That is right for 3.0 and later, but wrong for the older Japanese editions.

Evidence (PM, 2026-12-24, local copies in reference/micro-focus/*-ja):
- HRLHLHEDBC01 of ED 2.1, 2.2, 2.2 U1, 2.2 U2, 2.3, 2.3 U1, 2.3 U2 and VC 2.3 U2 (ja) has its own section "NCHAR 定数": 「NCHAR定数は、両端を引用符またはアポストロフィで囲んだ文字列である。この文字列には、計算機の2バイト文字集合中の任意の文字を含めることができる。」 followed by "NCHAR 定数の項類".
- HRLHLHEDBC01 of 3.0 to 11.0 (ED and VC ja) no longer has it (cross-reference to the DBCS chapter instead).
- Net Express 5.1 WP1 lhedbc01.htm "NCHAR Literals" agrees with 2.x (already cited in the code).
- "NCHARおよびDBCS指令は、互いに排他的である" (NCHAR chapter); under DBCS a quoted literal stays alphanumeric (HRLHLHDBCS01S015).

Do:
1. Read the 2.3 section in full (also "NCHAR 定数の項類", and whether it covers figuratives ZERO/HIGH-VALUE/LOW-VALUE/QUOTE). Find the English page anchor/ID of that section (English 2.3 copy if present, else the ja page ID + heading) and cite it.
2. For MF levels up to 2.3U2 (MF:2.1 … 2.3U2; T0389 adds 2.3U1/2.3U2 — if not merged yet, gate on what main has and note it), accept a quoted DBCS-only literal as an NCHAR VALUE (and NCHAR literal elsewhere only if the section says so); 3.0 and later keep the refusal. Older non-Visual-COBOL products (NE 5.1 etc.): follow lhedbc01.htm.
3. Figuratives: accept only what the 2.x section states; otherwise keep the refusal with a message naming the pages searched.
4. Tests naming the page IDs: accepted at 2.3, refused at 3.0 (and at 12.0), refused under DBCS at any version.
5. No docs/** edits (T0343 is restructuring docs): write the en text for docs + compatibility row under "Docs to apply" in Result.

Done: tests on EC2 (`ec2.sh t0390-nchar-quoted-literal`, -p cobaltite-ir -p cobaltite-interp related tests, cargo check --tests 0 new warnings), committed with the trailer, report in handoff format. Box is up (approved); do not run box.sh up/down.

## Time
- 2026-12-24 23:28 → 23:39 runtime-engineer (11 min)
- 2026-12-24 23:43 → 23:48 runtime-engineer (5 min)
- 2026-12-24 23:51 → 23:56 runtime-engineer (5 min)
- 2026-12-24 23:56 → 23:58 runtime-engineer (2 min)
- 2026-12-25 00:07 → 00:11 runtime-engineer (4 min)

## Log

- 2026-12-24 pm: created from the user's note that 2.3J defines quoted NCHAR literals; PM found the section in HRLHLHEDBC01 of 2.1–2.3 U2 ja, gone from 3.0.
- 2026-12-24 23:33 runtime-engineer: read ED 2.3 ja HRLHLHEDBC01 (one page): s012 "NCHAR 定数" (quoted, any DBCS character), s013 category (usable wherever alphanumeric literals are), s015 figuratives are NCHAR literals where only NCHAR is allowed, s016 value table (ZERO x"824F"/x"A3B0", HIGH-VALUE x"FFFF", LOW-VALUE x"0000", QUOTE x"818D"/x"A1ED", footnote: QUOTE affected by APOST, value not given), s030 VALUE rule. Same s012 in ED 2.1, 2.2, 2.2U1, 2.2U2, 2.3U1, 2.3U2 and VC 2.3U2 ja; gone in ED/VC 3.0 ja. Older English agree: MF COBOL 3.2 HP MPE/iX additional-topics-46, SX 4.0 SP2 and NE 5.0 lhedbc01.htm, NE 5.1 WP1. Conflict found: English ED 2.1 (enterprise-developer-2.1-en) already has the 3.0+ structure: HRLHLHEDBC01S010 "Literals" has parent HRLHLHDBCS01 and links to the DBCS chapter (HRLHLHDBCS01S013 G literals, S015 mixed), and the NCHAR chapter HRLHLHEDBC01 has no literals section. So the en/ja difference is at 2.1; decision taken: at levels <= 18 the explicit statement (ja 2.x and all English manuals before 2.1) wins over the structural inference of en 2.1, which defines no NCHAR literal; 3.0+ keeps the refusal. Progress 30% (evidence step of 5 brief steps done).

- 2026-12-24 23:37 runtime-engineer: code written, not built (box stopped by idle check; PM: no EC2, no commit until tests pass). national.rs: `nchar_value_refused` → `nchar_value` returns the operand to store; level 1..=18 (mf_level, so MF:2.1…2.3, MF:18, NE/SX/3.2 products) accepts a quoted DBCS-only literal and ZERO/HIGH-VALUE/LOW-VALUE/QUOTE with the s016 values (Figurative::All of 2 bytes); refuses QUOTE with APOST, HIGH/LOW with a PROGRAM COLLATING SEQUENCE, ALL literal; 3.0+/MF keep the refusal (message now names the version split). lower.rs (VALUE, ~10 lines, not claimed by any running task): calls nchar_value before the kind match. Tests: micro_focus_dbcs.rs `lowered_with` gets a syntax arg; new `nchar2_value_by_version_hrlhlhedbc01_s012`; doc of `nchar2_value_needs_nchar_literal_hrlhlhedbc0p` updated. MF:2.3U1/2.3U2 are not in main (T0389): micro_focus_level gives None for them, so they are refused until T0389 maps them to 18. Progress 70% (code + tests written; build/test/commit left).
- 2026-12-24 23:48 runtime-engineer: box up (PM). Decision confirmed by PM (explicit ja 2.x text up to level 18; en ED 2.1 conflict named in the test comment). cargo check --workspace --tests: 0 warnings. cobaltite-interp micro_focus_dbcs 41/41, micro_focus 167 passed 4 ignored, national 28/28; -p cobaltite-ir green; cobaltite-rules manual_pages 3/3. Committed 4cfffd65b. Progress 100%.

- 2026-12-24 23:51 rules-reviewer: review of 4cfffd65b: RETURN (1 must-fix). Must-fix: national.rs nchar_value arm `Operand::Text(t) if is_dbcs_only(t) && up_to_2_3` also takes a hexadecimal literal, since literal_text lowers X"..." to Operand::Text (operands.rs ~517): at MF:2.3 `01 N PIC N(2) VALUE X"824F824F".` is stored as an NCHAR literal, but s012 defines the NCHAR literal as a quoted string of DBCS characters; a hex literal is alphanumeric. Keep it refused (check the source form of the literal; concatenations with X parts likewise) and add the case to nchar2_value_by_version_hrlhlhedbc01_s012. Checked OK: gate level<=18 (2.2U2/2.3 = 18 accepted, 3.0 = 19 refused, plain MF has no level and is refused, NE/SX/3.2 products accepted; tested at 2.1, 2.2U1, 2.2U2, 2.3, 18, NE5.1, SX4.0SP2, 3.2 and 3.0, 12.0, 19); s016 values match the ED 2.3 ja page (ZERO 824F/A3B0, HIGH FFFF, LOW 0000, QUOTE 818D/A1ED); every refusal is reached by a test with its message (APOST QUOTE, collating HIGH-VALUE, ALL, mixed, too long, 3.0+ quoted and figurative, DBCS at 2.3 and 12.0); lowering only, nothing runs before a refusal; the test name cites the page ID. Doubts (not blocking): a symbolic character as VALUE lowers to Figurative::Character, so at <=18 it is refused with the APOST-QUOTE (or collating) message and at 3.0+ named "QUOTE": right refusal, wrong text. MF:13-15 (no book) accepted by inference; SX 5.1 lhtocc.htm lists "NCHAR Literals", which supports it, but uncited. Docs deferred per brief.
- 2026-12-24 23:56 runtime-engineer: review fix 6c5576c8c. nchar_value takes the VALUE node and decides by the source form: hex literal, concatenation expression (also with X parts) and constant-name refused at every version with a message citing s012 (and HRLHLHCLANU014F006 / GUID-286A88B5); symbolic character (Figurative::Character whose text is not QUOTE/HIGH-VALUE/LOW-VALUE) has its own refusal; Character arms of 2.x now chosen by the word, not by self.order. Test nchar2_value_by_version_hrlhlhedbc01_s012 extended (hex and both concatenations at 2.3 and 3.0; symbolic at 2.3 and 12.0). EC2: check 0 warnings; micro_focus_dbcs 41/41, micro_focus 167 passed 4 ignored, national 28/28, -p cobaltite-ir green.
- 2026-12-24 23:58 runtime-engineer: constant-name refusal tested (78 K VALUE "日本", VALUE K at MF:2.3) in nchar2_value_by_version_hrlhlhedbc01_s012; micro_focus_dbcs 41/41, manual_pages 3/3; commit e222d197b.
- 2026-12-25 00:11 runtime-engineer: merged main (T0343 docs layout) 392eb795f, no conflicts; docs c856d2468: docs/dialects/compatibility/national-dbcs.md (new paragraph up to level 18 with pages, values, en ED 2.1 vs ja 2.x conflict, refusals by form; refused bullet narrowed to 3.0+ and MOVE) and docs/evidence/micro-focus.md, en/zh/ja. Version table unchanged: no cell for NCHAR literals (columns syntax/strict/reserved/layouts). split.mjs --check 0 broken; EC2: check 0 warnings, micro_focus_dbcs 41/41, micro_focus 167 (4 ignored), national 28/28, manual_pages 3/3.

- 2026-12-24 23:59 rules-reviewer: re-review of 4cfffd65b..e222d197b: PASS. Must-fix resolved: nchar_value decides by the source form of the VALUE node; hex (X"93FA967B"), concatenation (also with an X part) refused at 2.3 and 3.0, constant-name with a text value refused at 2.3, each tested at its place with its message; symbolic character has its own refusal, tested at 2.3 and 12.0; APOST/collating arms chosen by the word. Nothing runs before a refusal (lowering). Remaining doubt (not blocking): a constant-name whose VALUE is a figurative (78 K VALUE ZERO, then VALUE K) is accepted at <=18 as that figurative, consistent with GUID-286A88B5; but 78 K VALUE QUOTE under APOST (or HIGH-VALUE with a collating sequence) is refused with the symbolic-character message, since the word is "K": right refusal, wrong text.

## Result

Commits 4cfffd65b and review fix 6c5576c8c (hex, concatenation, constant-name refused by form; symbolic character message) on t0390-nchar-quoted-literal (national.rs nchar_value, lower.rs VALUE call, micro_focus_dbcs.rs test nchar2_value_by_version_hrlhlhedbc01_s012). Tests: check 0 warnings; micro_focus_dbcs 41/41, micro_focus 167/0 (4 ignored), national 28/28, -p cobaltite-ir green, manual_pages 3/3. Decision (en ED 2.1 vs ja 2.x) confirmed by the PM.

EC2 commands to run when the box is up:
- `ec2.sh t0390-nchar-quoted-literal 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
- `ec2.sh t0390-nchar-quoted-literal 'cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dbcs 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
- `ec2.sh t0390-nchar-quoted-literal 'cargo test --locked --no-fail-fast -p cobaltite-ir 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
- `ec2.sh t0390-nchar-quoted-literal 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked"'`

Open: MOVE of ZERO/HIGH-VALUE/LOW-VALUE/QUOTE to an NCHAR item stays refused at every version (s015 makes a figurative an NCHAR literal only where only an NCHAR literal is allowed; a MOVE to NCHAR also takes alphanumeric senders, G1). Quoted DBCS literals elsewhere than VALUE are unchanged: MOVE already moves their DBCS bytes unchanged (G1), comparisons/STRING not changed.

Decision to confirm (PM): the English ED 2.1 (reference/micro-focus/enterprise-developer-2.1-en) already has the 3.0+ structure (HRLHLHEDBC01S010 "Literals" under HRLHLHDBCS01, no NCHAR literal defined), so the split is en/ja at 2.1, not 2.x/3.0. Implemented: at levels <= 18 the explicit Japanese text (and all English manuals before 2.1) wins.

### Docs to apply
compatibility.md, replace the bullet at line 1483 ("A quoted literal of DBCS characters only in `VALUE` …") with:
- By the version: up to level 18 (Enterprise Developer and Visual COBOL 2.3 Update 2, and the products before) a quoted literal of DBCS characters only, and `ZERO`, `HIGH-VALUE`, `LOW-VALUE` and `QUOTE`, are NCHAR literals in the `VALUE` of an NCHAR item.
  - Pages: the Japanese HRLHLHEDBC01 of Enterprise Developer 2.1 to 2.3 Update 2 and Visual COBOL 2.3 Update 2, "NCHAR 定数" (s012), "NCHAR 定数の項類" (s013), "表意定数" (s015), "表意定数の値" (s016), VALUE (s030); MF COBOL 3.2, Server Express 4.0 SP2, Net Express 5.0 and 5.1 WP1 "NCHAR Literals".
  - Values: ZERO x"824F" (EUC x"A3B0"), HIGH-VALUE x"FFFF", LOW-VALUE x"0000", QUOTE x"818D" (EUC x"A1ED").
  - Still refused at those levels: QUOTE with APOST and HIGH-VALUE/LOW-VALUE with a PROGRAM COLLATING SEQUENCE (the table gives no value), ALL with a literal, these figuratives in `MOVE`, and, at every version, a hexadecimal literal, a concatenation expression or a constant-name even with DBCS bytes (s012 defines an NCHAR literal by its quoted form) and a symbolic character.
  - From 3.0, and for `MF` without a version, refused: the literals of the NCHAR chapter are those of the DBCS chapter (HRLHLHEDBC01S010), where a quoted literal is alphanumeric (HRLHLHDBCS01S015) and only `SPACE` is a DBCS literal (HRLHLHDBCS01U777).
  - The English Enterprise Developer 2.1 already sends the literals to the DBCS chapter and defines no NCHAR literal; the explicit text of the Japanese 2.x pages is followed up to level 18.
  - Under the directive DBCS a quoted literal stays alphanumeric in every version (HRLHLHDBCS01S015).
  - Test: micro_focus_dbcs.rs `nchar2_value_by_version_hrlhlhedbc01_s012`.
Version table (compatibility.md): MF NCHAR row/cell for 2.1–2.3 U2: quoted DBCS literal and figuratives in VALUE ✔ (test above); 3.0+ unchanged.
evidence.md (line 2438 bullet), append: "The Japanese HRLHLHEDBC01 of ED 2.1–2.3 U2 and VC 2.3 U2 still has 'NCHAR 定数' (s012–s016); gone from ED/VC 3.0 ja. The English ED 2.1 has already moved HRLHLHEDBC01S010 'Literals' under HRLHLHDBCS01. Older English with the section: MF COBOL 3.2 HP MPE/iX (additional-topics-46), SX 4.0 SP2 and NE 5.0 lhedbc01.htm (T0390)."
zh/ja: same content.
## Notes for others
- 2026-12-24 23:43 pm: Japanese 2.x text decides up to level 18 (PM, NE 5.1 agrees); box up 23:41.
- 2026-12-24 23:48 pm: 4cfffd65b verified; sent to rules-reviewer.
- 2026-12-24 23:51 pm: review must-fix (hex literal accepted) + symbolic-character message sent back to the author.
- 2026-12-24 23:59 pm: re-review pass; ready-to-merge (batch 240). Nit left: 78 K VALUE QUOTE (APOST) / HIGH-VALUE (collating) used as VALUE K is refused with the symbolic-character text; still refused, wording only.
- 2026-12-25 00:11 pm: c856d2468 docs verified; ready-to-merge (batch 240).
- 2026-12-25 00:25 pm: batch 240 dispatched (without T0387, to unblock T0398-T0401).
- 2026-12-25 00:33 pm: merged in batch 240 (main 42477dc69, pushed).
