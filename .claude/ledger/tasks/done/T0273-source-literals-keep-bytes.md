---
id: T0273
title: "Shift_JIS literals with two-code characters keep the source bytes (instead of refusing)"
owner: runtime-engineer
priority: high (Japanese)
size: L
estimate_h: 13.5
actual_min: 5
progress: 100
state: merged
worktree: ../koopa-rs-t0273-literal-bytes
branch: t0273-literal-bytes
depends: [T0274]
claims: [crates/cobaltite-core decode, crates/cobaltite-ir literals, interp/native/java literal emission, format]
evidence: [tasks/done/T0270-sjis-two-code-literals-audit.md Result]
updated: 2026-12-23
---

## Brief

Today a Shift_JIS program whose literal holds NEC special or IBM extended characters with two codes (≒ X'8790' vs X'81E0', X'ED40' vs X'FA5C') is refused (core util.rs:361 encode_with, ir lower.rs:2145-2166, Java texts.rs:46, format.rs:115). These characters are common in Japanese programs (①, ㈱, №, ≒). Design and implement keeping the original source bytes of literals (and SQL text) so such programs run with the exact bytes, in interp, native and Java, and the formatter keeps them. Research first (design note in Result, split into steps of at most 3.5 h before coding). Same principle as the user's decision for Oracle data: refuse first, then carry the bytes.

## Time

- 2026-12-23 05:53 → 05:58 runtime-engineer (phase 1 design), 5 min (by `date`)

## Log

- 2026-12-23 pm: created from T0270.
- 2026-12-23 05:53 runtime-engineer: phase 1 (design only) started; reading T0270 Result, decode/source map, IR literals, back ends.
- 2026-12-23 05:55 read: core util.rs (decode_placed, encode_with, ambiguous), data.rs (Token ranges, Position = resource + char index from 1), line_splitter.rs, parser bad_bytes.rs (MemberBytes, placed), ir lower.rs bytes_of / operands.rs literal_text, java texts.rs, cli format.rs; branches t0264 (99b210134 characters_with), t0252 (nls decode_exact escapes U+100000+code), t0261 (Program::source_encoding).
- 2026-12-23 05:57 design written into Result. Size was wrong: new estimate 15 h in 7 steps (was 6 h). progress 10% (design of 7 steps done, no code).

## Result

Phase 1 (design). No product files changed, no commits, nothing run.

### Where the bytes are today
- Decoding is the first step and loses them: `read_source_file_checked` (core util.rs:313) gives a `String`; the bytes are gone after it. Only bytes which are no character survive, as `BadSourceBytes` (line, column, offset).
- Every token keeps where each of its characters came from: `Token::ranges` → `Position { resource = canonical path, position_in_file = char index from 1 }` (data.rs:39, line_splitter.rs:169). This holds through continuation (`join`), `subtoken`, tab stops, CONVSPACE, copybooks (positions in the member) and COPY REPLACING / REPLACE (replacement tokens keep their place in the REPLACING text).
- So (resource, position_in_file) is a key that finds the source bytes of any program-text character, if the reader records them. Model: `bad_bytes` already does exactly this for U+FFFD (parser bad_bytes.rs `MemberBytes::read`, `placed`).
- Interp, native (LLVM), MCS and Java take the literal bytes from the IR (`Operand::Text(Vec<u8>)`; Java `texts.rs::quoted` writes octal escapes). Once `Lowerer::bytes_of` gives the source bytes, all four back ends are right with no change. Only SQL text, the formatter and JSON are strings.

### Design
1. **Record (core).** While decoding a source or member in a non-UTF-8 encoding, record each character of `ambiguous(e)` with its char index and its bytes (all of them, the canonical code too, so "not recorded" means "not known"). Built on T0264's `characters_with` (byte range + char per character). New `cobaltite_core::sources::SourceBytes`: `resource (canonical_name) → sorted [(position_in_file, bytes)]`, plus the encoding the file was read in (hook for T0260 per-copybook encodings). Lookup `bytes_at(&Position) -> Option<&[u8]>`. Empty for UTF-8 / Latin-1 / ASCII, so no cost there.
2. **Carry.** `read_source_file_checked` returns a struct (text, bad, kept); `CobolParser::parse_file`, `MemberBytes::read` (record every member, not only those with bad bytes) and backend `read_source_checked` fill `ParseResults::source_bytes`. `sem::Options` → `sem::Model::source_bytes` (Arc, Send). Text given by an editor (LSP, `parse_text`) has none: lowering refuses as today; nothing executes from there.
3. **Encode (IR).** `Lowerer::bytes_of(text, node)`: for each ambiguous char c of `text`, collect the recorded bytes of every occurrence of c among `node.tokens()` (by their ranges). One code for all → use it; none (not from a recorded source, e.g. a CONSTANT directive) or two different codes of c in the same node → refuse with a message naming both codes and the place. New core `encode_with_kept(text, enc, |c| ...)` = `encode_with` with the ambiguous chars given. No alignment of text to token columns is needed, and nothing is guessed.
   - Callers that pass the use node instead of the definition get the definition node: constants (`constant.node`, operands.rs:688, cics.rs:607, registers.rs:123), 88 values (`Condition.node`), VALUE (`value_clause`, lower.rs:1369). Not fixed callers still refuse (safe).
   - Covers VALUE, MOVE/compare literals, `ALL lit` (recursion keeps the node), Z"..", DBCS G/N literals (national.rs:358/424), continued literals, COPY REPLACING pseudo-text, MAPNAME/ENTRY/DO CALL (T0261/T0274 route them through `bytes_of`). National UTF-16 literals need nothing (both codes are the same Unicode char).
4. **SQL text.** Same lookup in `text_of` (ir sql.rs:770): a char whose recorded code is not the canonical one becomes T0252's escape (U+100000 + code, `nls::Charset::decode_exact`); move the escape convention to core so IR and description share it. Oracle with `carries_bytes()` (NLS_LANG set = source encoding) sends `encode_exact` → exact bytes (GUID-372A5104). Mock, PL/SQL interpreter, other charsets, Java/JDBC (GUID-CFA6BCB6): an escape in the text is refused with T0274's message. Needs T0274 and T0252 in main.
5. **Formatter** (format.rs:115). Decode with kept codes; format the text; encode the result taking the recorded codes of the ambiguous chars in order. The formatter moves whitespace and changes keyword case, never reorders or drops content chars, so the sequence of (char, code) of ambiguous chars must be equal before and after; check it and refuse the file otherwise (current message). Comments keep their bytes too.
6. **CFG/DFD JSON.** Text stays Unicode (the indexer hashes the source bytes). Optional: literal/operand objects get `"bytes": "<hex>"` only when a recorded code is not the canonical one; or a docs/json.md note only. PM to decide.
7. **Open, not in this task:** REPLACE/REPLACING matching compares Unicode, so `==≒==` (X'8790') matches X'81E0' in the text; user-defined words with two codes (e.g. ⅰ X'FA40'/X'EEEF') are one name in semantics. Proposal: refuse a match or name whose occurrences have different recorded codes (no manual says how MF matches; search first, docs/evidence.md).

### Tests (page IDs)
- Core unit: Shift_JIS X'8790'/X'81E0' (≒), X'ED40'/X'FA5C', X'EEF9'/X'FA54'/X'81CA' (¬, three codes), EUC-JP JIS X 0212 vs 0208; UTF-8 records nothing.
- Interp (crates/cobaltite-interp/tests, MF dialect): VALUE, MOVE, IF =, ALL, PIC G literal, 78 constant, continued literal, copybook literal, COPY REPLACING literal; DISPLAY to a LINE SEQUENTIAL file and compare bytes. Cite SOURCE-ENCODING GUID-8D8BB85B and RUNTIME-ENCODING GUID-12D27CD2 (literals are not converted when RUNTIME-ENCODING = source). Refusals: both codes of one char in one literal; constant from a directive.
- GnuCOBOL oracle (`COBALTITE_COBC`, GC dialect only): cobc 3.2 does not transcode, the same program writes the same bytes.
- Native: the same program compiled (cobaltite-native tests) gives the same file bytes. Java: the interp cases are picked up by the Java cross-check, or listed with a reason.
- SQL: Oracle JA16SJIS database (`COBALTITE_ORACLE`) INSERT with X'8790' literal → SELECT DUMP gives 87 90 (GUID-372A5104); mock and Java refused.
- Format: `shift_jis_stays_shift_jis` extended: X'8790' in a comment and X'ED40' in a literal come back byte for byte; changed order is refused.
- Docs: input.md (en/zh/ja) refusal list lines 149-150 become the rule; compatibility.md row; run `cobaltite-rules --test manual_pages`.

### Steps (each ≤ 3.5 h)
| # | Step | h | Claims | After |
|---|---|---|---|---|
| S1 | Record codes in core, `SourceBytes`, `encode_with_kept`; parser/backend fill `ParseResults::source_bytes` | 3.0 | core util.rs, core sources/ (new file), parser parser.rs + bad_bytes.rs, backend session.rs/parser.rs | T0264 in main (characters_with) |
| S2 | Model carries it; `bytes_of` lookup; definition nodes for constants/88/VALUE; interp tests | 3.5 | semantics lib.rs (Options/Model), ir lower.rs, operands.rs, registers.rs, cics.rs:607, national.rs, cli run.rs | S1 |
| S3 | Native + Java tests, cobc oracle test, docs input/compatibility en/zh/ja | 1.5 | native tests, java tests, docs | S2 |
| S4 | Formatter keeps codes | 2.0 | apps/cobaltite-cli/src/format.rs, tests/format.rs | S1 (parallel to S2) |
| S5 | EXEC SQL text escapes; shared escape in core | 2.5 | ir sql.rs, description sql.rs/nls.rs, java sql | S2, T0274 and T0252 in main |
| S6 | JSON `bytes` field or doc note | 1.5 | api types.rs, docs/json.md | S2, PM decision |
| S7 | Research + refusal for REPLACING matches and names with differing codes | 1.0 (+ research) | parser preprocessing, semantics names | S1 |

Total about 15 h (estimate was 6 h). Order: S1 → S2 → S3; S4 beside S2; S5 after T0274/T0252 merge; S6, S7 last.

## Notes for others
- 2026-12-23 05:53 pm: dispatched (box up; worktree from main e9025b7b1).
- 2026-12-23 05:58 pm: design accepted. Steps as tasks T0275 (S1) T0276 (S2) T0277 (S3) T0278 (S4) T0279 (S5) T0280 (S6, JSON bytes field: yes, for the indexer); S7 separate T0281 with research first. S1 after batch 212.
- 2026-12-23 07:16 pm: S3 (T0277) ready-to-merge; only S5 (T0279) left, after T0290.
- 2026-12-23 15:58 pm: umbrella closed: all its step tasks are merged (see tasks/done); it was left as planned by mistake and inflated the remaining high hours.
