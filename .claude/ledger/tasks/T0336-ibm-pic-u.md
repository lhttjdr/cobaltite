---
id: T0336
title: "IBM PIC U (UTF-8, CCSID 1208): layout, the three forms, MOVE/compare, U functions in interpreter, native and Java"
owner: runtime-engineer
priority: low
size: XL
estimate_h: 19.0
actual_min: 14
progress: 10
state: todo
worktree:
branch:
depends: [T0333]
claims: []
evidence: EC 6.4 LR pp. 7-8 (CCSID 1208), pp. 176, 195, 207 (three forms); T0333 Result
updated: 2026-12-23
kind: code
phases: [study, design, code, unit]
---

## Brief

Execute IBM PIC U as the Language Reference says (T0333 refuses it today in IR lowering). Split before dispatch (layout+MOVE; compare; functions; Java).

## Time
- 2026-12-23 15:31 → 15:45 runtime-engineer (14 min)

## Log

- 2026-12-23 pm: created from T0333 Open.
- 2026-12-23 15:31 runtime-engineer: design started (read-only, main checkout).
- 2026-12-23 15:45 runtime-engineer: read LR 6.4 pp. 7-17, 43-45, 75, 169-176, 195-219, 245-249, 269, 275-279, 333, 350-353, 400-405, 459-470, 509-515, 531, 583-584, 659-676 and PG 6.4 pp. 142-153. Mapped the code points (semantics, ir, runtime, interp, native, java). Result written: 7 core steps (19 h raw) plus 2 optional (5 h). The task size L at 4.0 h is wrong: remaining is about 19-24 h raw, before the factor. Progress 10 = design done, 0 of 7 implementation steps.
- 2026-12-23 15:45 runtime-engineer: state review (design handed back for splitting into tasks).

## Result

Design only (no code, no box). Sources: Enterprise COBOL 6.4 Language Reference (LR, 2024 edition with PH57297/PH57400; printed page = PDF page - 28) and 6.4 Programming Guide (PG; printed = PDF - 36), both in `reference/ibm/`. In Table 59 (LR p. 509) `U` means national and `UT` means UTF-8.

### Rules (page IDs)

Encoding and the three forms
- UTF-8 items and literals are always CCSID 1208, whatever CODEPAGE says; one encoding unit is 1 byte (LR pp. 7-8). A character is one code point; combining marks count as characters of their own (LR p. 659).
- Category UTF-8: PICTURE with U, implied USAGE UTF-8 (LR p. 174, p. 218, USAGE UTF-8 p. 245). Clauses allowed: JUSTIFIED, EXTERNAL, GLOBAL, OCCURS, REDEFINES, RENAMES, SYNCHRONIZED, VOLATILE; not BLANK WHEN ZERO (p. 219). No UTF-8 edited, numeric or external float (PG p. 144).
- Fixed character length `PIC U(n)`: 4n bytes, unused bytes padded with UX'20' (LR p. 176; PG p. 143). As a sender it is the first n characters, so the byte length is found at run time (PG p. 143).
- Fixed byte length `PIC U BYTE-LENGTH m`: only one U, m bytes, not together with DYNAMIC LENGTH; truncated at a character boundary, always padded with UX'20' to m (LR p. 207; PG p. 143). As a sender: m bytes.
- `PIC U DYNAMIC LENGTH [LIMIT m]`: LIMIT counts bytes for PIC U (LR pp. 176, 195-196; PG p. 144).

Literals and figuratives
- `U"…"`: source characters converted to UTF-8; escapes `\uhhhh` and `\U00hhhhhh`, no surrogates, `\\` escapes the backslash; at most 160 bytes, truncated at a character boundary (LR pp. 43-44; PG p. 145). `UX"…"`: 2 to 320 hex digits, checked to be valid UTF-8 (LR pp. 44-45).
- SPACE UX'20', QUOTE UX'22'/UX'27', LOW-VALUE UX'00', HIGH-VALUE UX'F48FBFBF'. For a BYTE-LENGTH item whose length is not a multiple of 4, the last 3, 2 or 1 bytes take UX'EFBFBF', UX'DFBF' or UX'7F' (LR pp. 15-16; PG p. 147). A symbolic character is alphanumeric and gets converted (LR p. 17). ALL literal repeats encoding units (PG p. 147).
- A UTF-8 HIGH-VALUE is not equal to an alphanumeric or national HIGH-VALUE (PG p. 148).

VALUE, INITIALIZE, DISPLAY, lengths
- VALUE: UTF-8, alphanumeric or national literal (converted), or a figurative. For U(n) the literal may have at most n characters, otherwise at most the byte length (LR p. 247; PG p. 144). Level-88 THROUGH ranges use the binary order of the UTF-8 bytes (LR p. 249).
- INITIALIZE: the implied sender for category UTF-8 is SPACE, and UTF-8 is a category of REPLACING (LR pp. 350-353; PG p. 145).
- DISPLAY: no conversion for categories other than national (LR p. 333), so the bytes of the sender are written, n characters for U(n).
- FUNCTION LENGTH is n for U(n). For BYTE-LENGTH and DYNAMIC items the characters are counted at run time over all their bytes, padding included (LR pp. 583-584). BYTE-LENGTH and LENGTH OF always give bytes (LR p. 531, p. 22).

MOVE (LR pp. 400-405, Table 47 p. 404-405; alignment p. 174)
- Senders allowed into UTF-8: alphabetic, alphanumeric, alphanumeric-edited, numeric-edited, national, national-edited and UTF-8. Numeric integer, noninteger, floating and DBCS are not allowed.
- A UTF-8 sender may go only to national, national-edited or UTF-8. UTF-8 to alphanumeric is not allowed (Table 47; PG p. 146).
- A sender that is not UTF-8 is converted to UTF-8 first. Then the data is aligned left, padded with UX'20' and truncated at a character boundary (p. 174, p. 403).
- Group moves copy bytes. A UTF-8 group is a group only against an alphanumeric group (p. 400, p. 405).

Comparison (LR pp. 275-279; PG pp. 145, 151-153)
- UTF-8 can be compared with alphabetic, alphanumeric, alphanumeric-edited, numeric-edited (DISPLAY or NATIONAL), national, national-edited and UTF-8; never with numeric or DBCS (Table 23 p. 275-276; PG p. 145).
- The other operand is converted to UTF-8; national against UTF-8 is compared in UTF-8 (p. 277-278). The shorter operand is padded with UX'20' and the bytes are compared; PROGRAM COLLATING SEQUENCE has no effect (p. 279).
- Against an alphanumeric or national group the bytes are compared as a group comparison (Table 23; PG pp. 152-153).
- Class conditions test the UTF-8 forms of the characters (LR p. 269). SORT/MERGE keys compare bytes (PG p. 146).
- Manual conflict: in Table 23 the cell national × UTF-8 says "Group", but the text on p. 277 and the cell UTF-8 × national say UTF-8. The text is followed.

Reference modification
- Start and length count characters (code points), worked out at run time (PG p. 148; LR p. 75 is silent on UTF-8).
- When a reference-modified UTF-8 receiver changes its byte length, the rest of the item shifts left or right; a BYTE-LENGTH item can lose characters at the end (PG p. 149).

Functions (LR Table 59 pp. 509-515; PG pp. 146-147)
- ULENGTH (p. 659), UPOS (pp. 661-662), USUBSTR (pp. 665-666), UVALID (pp. 671-673, byte validity Table 71, UTF-16 Table 72) and UWIDTH (pp. 675-676) take alphabetic, alphanumeric or UTF-8 arguments as UTF-8, and national arguments as UTF-16. Positions are in bytes; for national, UPOS and UWIDTH count bytes too, per the examples on pp. 661 and 675. Invalid data is not defined, except for UVALID. Integer results have 9 digits (LP(32)).
- USUPPLEMENTARY (pp. 667-668): its p. 667 omits UTF-8 from argument-1, but Table 59 (p. 514) and PG p. 146 list it. Proposal: take it with the alphanumeric rule (byte position) and label the rule "inferred", recorded in evidence.md.
- UTF-8 arguments are also allowed for LENGTH, BYTE-LENGTH, HEX-OF, BIT-OF, NATIONAL-OF, DISPLAY-OF (UTF-8 to alphanumeric; national to UTF-8 with argument-2 = 1208), UPPER-CASE and LOWER-CASE (UnicodeData.txt; the byte length can change, p. 663), TRIM, CONTENT-OF, FORMATTED-* and the other *-FORMATTED-* functions. A UTF-8 function can be reference-modified (p. 499).

Statements
- STRING and UNSTRING work with UTF-8 items (PH57297): all operands UTF-8, figuratives are 1-character UTF-8 literals, counts are in UTF-8 character positions (LR pp. 459-466, p. 470; PG p. 146).
- ACCEPT, INSPECT, XML GENERATE and XML PARSE do not support UTF-8 (PG p. 146).
- JSON GENERATE and JSON PARSE accept UTF-8 (LR pp. 372+).

### Code points
- Semantics:
  - `crates/cobaltite-semantics/src/picture.rs:93-170, :288`: symbol U, `Category::Utf8`; only one U with BYTE-LENGTH; reject U mixed with other symbols. Gate by a new `PictureSettings` flag set for IBM>=6.3.
  - `storage.rs:82` `"UTF-8" => Usage::Utf8`; `storage.rs:174-262` `size_of`: 4n, or m from `byteLengthClause`.
  - `build.rs:1541`: GROUP-USAGE UTF-8 is read today as an alphanumeric group without a word, so it must be refused or modelled. `layout.rs:96`.
- IR:
  - `crates/cobaltite-ir/src/lower.rs:1088`: refusal when there is no layout. `lower.rs:1784-1820` `kind_of`: new `Kind::Utf8`; refused under EBCDIC like national items.
  - `national.rs:80` `utf8_refused`: keep it for other dialects and the parts still refused. `national.rs:375`: U and UX literals become a new `Operand::Utf8(Vec<u8>)`; put the escapes in a new `crates/cobaltite-ir/src/utf8.rs`.
  - MOVE/compare validity checks: `statements.rs`, `conditions.rs`.
  - `functions.rs:596-680`: LENGTH and BYTE-LENGTH paths; the U functions fall through to unsupported today, for every class.
  - `TextCall.is_national` (`lib.rs:761`): add `is_utf8`.
- Runtime, shared by the interpreter and native:
  - `crates/cobaltite-runtime/src/lib.rs:119`: `Kind::Utf8 { chars: Option<u32> }`, with `Some(n)` for U(n) and `None` for BYTE-LENGTH.
  - `moves.rs:149` `move_to`, `:384` `compare`, `:533` `class_test`, `:579` `display_as`; `Source::Utf8` and the U(n) sender cut; `sorting.rs:39`.
  - `calls.rs:256` `text_function`, plus new `NumberFunction` variants. Put the UTF-8/UTF-16 scanning in a new `crates/cobaltite-runtime/src/utf8.rs`.
- Interpreter: `crates/cobaltite-interp/src/lib.rs:1305, :1914` (`Source` from operands) and `functions.rs`.
- Native:
  - `crates/cobaltite-llvm/src/emit.rs:1544`: `Operand::Utf8` to `Constant::Utf8`.
  - `crates/cobaltite-native/src/lib.rs:449, :1133`.
  - Kinds go through the metadata to the same runtime, so moves, compares and functions come with the runtime.
- Java:
  - Refuse first in `crates/cobaltite-java/src/lib.rs:256`, as DBCS items are refused there.
  - Then `texts.rs:111, :339-434` and the `Cobol.java:170-230` helpers (`utf8Of`, `fittedUtf8`, `compareUtf8`), `functions.rs` and `Functions.java`.

### Steps (each ≤3.5 h of active work, each testable alone)
| # | Step | Depends | Claims | Est h |
| --- | --- | --- | --- | --- |
| S1 | Items and literals: picture U, USAGE UTF-8, BYTE-LENGTH layout, `Kind::Utf8`, U/UX literals with escapes, VALUE, DISPLAY, LENGTH OF / BYTE-LENGTH / LENGTH (n for U(n)). Refuse everything else with its page: MOVE, compare, functions, GROUP-USAGE UTF-8, DYNAMIC LENGTH, JUSTIFIED. Java refusal. Tests: new `crates/cobaltite-interp/tests/utf8.rs`; update `national.rs::utf8_items_are_refused_with_the_reason`. | — | semantics picture.rs storage.rs build.rs layout.rs; ir lower.rs national.rs lib.rs operands.rs new utf8.rs; runtime lib.rs moves.rs(display_as); interp lib.rs; java lib.rs texts.rs(match arm); llvm emit.rs; native lib.rs; interp tests utf8.rs national.rs; docs compatibility.md en/zh/ja | 3.0 |
| S2 | MOVE: every allowed sender (Table 47), alignment and truncation at character boundaries, figuratives with the HIGH-VALUE tail, the U(n) sender cut, INITIALIZE (SPACE, REPLACING UTF-8), refusals (UTF-8 to alphanumeric, numeric to UTF-8). Native compile test `apps/cobaltite-cli/tests/compile/utf8-moves-ibm.{cbl,args}`. | S1 | runtime moves.rs utf8.rs; ir statements.rs lower.rs; interp tests utf8.rs; cli tests compile/utf8-*; docs | 3.0 |
| S3 | U functions for alphanumeric and national arguments (independent of PIC U): ULENGTH, UPOS, USUBSTR, USUPPLEMENTARY, UVALID, UWIDTH, using the examples of pp. 659-676 as test cases. Runs in interpreter and native (shared `calls.rs`); Java refuses them until S7. | — (can run in parallel with S1) | ir functions.rs; runtime calls.rs new unicode scan module; interp tests functions (new `u_functions.rs`); java functions.rs refusal; docs | 2.5 |
| S4 | Comparisons: relation conditions, EVALUATE, level-88 on UTF-8 (THROUGH binary), class conditions (p. 269), SORT/MERGE keys, group comparison, refusals against numeric and DBCS. Native compile test. | S2 | runtime moves.rs sorting.rs; ir conditions.rs sorting.rs; tests; docs | 2.0 |
| S5 | UTF-8 arguments and results of functions: the U functions on UTF-8, LENGTH, BYTE-LENGTH, HEX-OF, BIT-OF, NATIONAL-OF, DISPLAY-OF (1208), UPPER-CASE, LOWER-CASE, TRIM; `TextCall.is_utf8`; sending reference modification in characters (PG p. 148). | S2, S3 | ir functions.rs lib.rs operands.rs; runtime calls.rs utf8.rs; llvm emit.rs (CallMeta); native calls.rs; tests; docs | 3.0 |
| S6 | Java part 1: items, literals, VALUE, DISPLAY, MOVE, INITIALIZE, comparisons, sort keys in `Cobol.java` and `texts.rs`. Cross-check tests in a new `crates/cobaltite-java/tests/utf8.rs` run the S1/S2/S4 programs through both. Lift the Java refusal. | S4 | java texts.rs lib.rs Cobol.java tests/utf8.rs | 3.0 |
| S7 | Java part 2: the functions of S3 and S5 in `Functions.java` and `functions.rs`, with cross-check tests. | S5, S6 | java functions.rs Functions.java tests/utf8.rs | 2.5 |
| S8 (optional) | GROUP-USAGE UTF-8 groups (LR pp. 169-170, 198-199; PG pp. 149-150) and STRING/UNSTRING with UTF-8 (LR pp. 459-470), interpreter and native. | S4 | semantics build.rs; ir lower.rs strings.rs; runtime strings.rs; tests | 3.0 |
| S9 (optional) | Reference-modified UTF-8 receivers that shift the rest of the item (PG p. 149). | S5 | runtime moves.rs; ir operands.rs; tests | 2.0 |

- Core S1-S7: 19 h. Optional S8-S9: 5 h. These are raw active-hour guesses; the PM applies the factor.
- The 4.0 h estimate of this task is far too low.
- Order: S1 ∥ S3, then S2, S4, S5, S6, S7.
- Every step updates compatibility.md (en/zh/ja) and the PIC U item of todo.md. S1 also records the manual conflicts in evidence.md (en/zh/ja).

### Still refused, and why
- `DYNAMIC LENGTH`, for PIC U and PIC X alike: storage that grows on the heap is a feature of its own (LR pp. 176, 195-196). Needs a separate task.
- JUSTIFIED on UTF-8 items: LR p. 198 excludes UTF-8 in its first sentence but gives its fill rule. For U(n) no page says where the 4n-byte padding goes.
- ACCEPT, INSPECT, XML GENERATE and XML PARSE with UTF-8 operands: IBM does not support them (PG p. 146).
- JSON GENERATE and JSON PARSE with UTF-8 and dynamic-length items: their own step after S5.
- FORMATTED-*, CONTENT-OF, INTEGER-OF-FORMATTED-DATE, SECONDS-FROM-FORMATTED-TIME and TEST-FORMATTED-DATETIME with UTF-8 arguments: possible later, after S5.
- UTF-8 host variables: they are Db2 only (PG p. 147), and Pro*COBOL does not apply.
- EBCDIC data (CHARSET/CODEPAGE EBCDIC): converting alphanumeric to UTF-8 needs the code page tables, as for national items (`ebcdic::not_yet`).
- Invalid UTF-8 or UTF-16 met at run time (in a U(n) sender cut, a conversion or the U functions except UVALID): a Fault, because the manuals call it unpredictable.
- Other dialects stay refused, but see the MF note below.
- Moves and compares that Table 47 and Table 23 do not allow: refused at lowering with their pages.

## Notes for others
- 2026-12-23 15:31 pm: split design dispatched (read-only, no box), T0333 merged in batch 229.
- 2026-12-23 15:45 runtime-engineer → PM: three findings outside this task, each possibly a new task.
  - (1) `DYNAMIC LENGTH` looks silently ignored for PIC X. `dynamicLengthClause` is checked only beside TYPEDEF (`crates/cobaltite-semantics/src/build.rs:949`) and is missing from the list in `layout.rs:96`, so `PIC X(10) DYNAMIC LENGTH` may run as a fixed item. Not verified (no box).
  - (2) The grammar takes `BYTE-LENGTH`, `GROUP-USAGE UTF-8` and USAGE UTF-8 for MF>=21 (Cobol.kg:3047, 3428, 3887), and Micro Focus has the directive `DISPLAY-PICU` (GUID-D7ABC936, rules options.rs:3922). The T0333 refusal says PIC U is "only of IBM". MF PIC U needs research (MF is priority 2).
  - (3) The U functions are not executed for any class today (`functions.rs` has only the version lists), so S3 is useful to every IBM and MF>=20 program even without PIC U.
- 2026-12-23 15:45 pm: design done (Result: S1-S7 core ~19 h raw, S8-S9 optional); steps become tasks when dispatched (low priority); MF PIC U -> T0346, DYNAMIC LENGTH -> T0347.
- 2026-12-23 16:10 pm: note: MF U function level fix is T0351 (level 18); S3 should build on it.

- 2027-01-01 pm: also for Micro Focus 9.0 (studies/T1401.md, rows 3 and 4, section 7 tasks 7 and 8): the same code serves both. High as soon as it is known that programs of 9.0 in use have it.
