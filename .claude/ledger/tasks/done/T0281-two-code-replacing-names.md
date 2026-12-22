---
id: T0281
title: "T0273 S7: two-code characters in REPLACE/REPLACING matching and user-defined names (research first)"
owner: grammar-engineer
priority: high (Japanese)
size: S
estimate_h: 1.0
actual_min: 38
progress: 100
started: 2026-12-23 05:58
finished: 2026-12-23 07:10
state: merged
commits: [16482917a, ab42e701c, c415d4263, 472f050e2, a57edb047, a1f9c7989]
worktree: ../koopa-rs-t0281-two-code-replacing-names
branch: t0281-two-code-replacing-names
depends: [T0276]
claims: [research; then cobaltite-cobol replacing]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
updated: 2026-12-23 07:10
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S7. Keep scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 05:58 → 06:08 manual-researcher (10 min)
- 2026-12-23 06:34 → 06:48 grammar-engineer (14 min)
- 2026-12-23 06:55 → 07:07 grammar-engineer (12 min)
- 2026-12-23 07:08 → 07:10 grammar-engineer (2 min)

## Log

- 2026-12-23 pm: created from the T0273 design.

- 2026-12-23 05:58 manual-researcher: started; branch t0281-two-code-research in worktree koopa-rs-t0273-literal-bytes from 4906bb1a4.
- 2026-12-23 06:06 manual-researcher: MF: by representation (HRLHLHDBCS01S007, HRLHLHDBCS0ZU902, HRLHLHEDBC0T, HRLHLHCOMP02/03); national literal conversion unspecified (HRLHLHCLANU014F003). IBM 6.4 LR p.12, p.277, p.702. cobc 3.2: different by bytes (GC only). Fetched ED110 GUID-5DA8A03E. progress 60% (searches done; evidence docs and Result left).

- 2026-12-23 06:08 manual-researcher: research phase done; commit 16482917a (docs/evidence en/zh/ja, reference README+SHA256SUMS). progress 50% (research done; implementation S7 left). Handed back for review.
- 2026-12-23 06:34 grammar-engineer: code phase started in worktree koopa-rs-t0281-two-code-replacing-names (from e9f121254).
- 2026-12-23 06:44 grammar-engineer: REPLACING/REPLACE compare codes: parser SharedCodes (bad_bytes.rs) filled before members' tokens flow, phrases (preprocessing/replacing.rs Codes) compare per-char codes after text matches (MATCHING, LEADING, TRAILING, JOINING); tests parser/tests/two_codes.rs 3/3, parser crate all green on EC2. progress 35% (1 of 3 parts: replacing done; names, literals/national left).
- 2026-12-23 06:46 grammar-engineer: EC2: cargo check --workspace --tests 0 warnings; -p cobaltite-cobol -p cobaltite-semantics -p cobaltite-interp 55 binaries 1153 passed 0 failed; manual_pages 2/2; parser 3/3 new + all green. Golden full not run: EC2 disk full (/ 96G 100%, 440M free; stale targets merge-210/211/212, t0259, t0264 ~4.5G each, docker 14G); deleted only my target/release and target/tmp.
- 2026-12-23 06:47 grammar-engineer: commit c415d4263 (replacing part, docs compatibility.md en/zh/ja). Names and literal parts wait for T0276: it adds sem Options/Model::source_bytes (needed for name comparison) and already refuses national literals with two-code chars in ir national.rs (its uncommitted diff) and gives literals their source bytes (DBCS/alphanumeric comparisons then follow). progress 45% (replacing 1 of 3 parts + docs; names, literal tests left). Blocked.
- 2026-12-23 06:55 grammar-engineer: resumed; merged T0276 cf3b7dc19 (merge 472f050e2).
- 2026-12-23 07:06 grammar-engineer: (b) names: semantics resolve.rs filters candidates/procedures by codes (written_alike, Options::source_bytes), message for "same characters in other codes"; core SourceBytes::char_codes/same_codes/same_characters (parser uses them). (c) found DBCS G-literals with ≒ refused as "not a DBCS literal" (national.rs DBCHECK path, code.encode fails on two-code chars): fixed to take the source code via bytes_of when every char has 2 bytes. Tests interp two_code_comparisons.rs 3/3. EC2: check 0 warnings; core+parser+cobol+semantics+interp+ir 82 binaries 1524 passed 0 failed; manual_pages 2/2; COBALTITE_GOLDEN=full release golden 3/3. Commit a57edb047 (merge 472f050e2 of T0276 cf3b7dc19). progress 100%.
- 2026-12-23 07:10 grammar-engineer: PM: qualifiers too. resolve.rs qualified_alike/names_container/containers (OF/IN items, files; section qualifier of paragraphs); test qualifiers_two_codes_are_two_names_hrlhlhdbcs01s007; EC2 check 0 warnings, semantics+interp 51 binaries 1139/0, manual_pages 2/2. Commit a1f9c7989; docs Names bullet en/zh/ja.

## Result

Research phase done (no code). Commit 16482917a on branch t0281-two-code-research (worktree koopa-rs-t0273-literal-bytes): docs/{,zh/,ja/}evidence.md section `#two-code-characters`, reference/README.md row + SHA256SUMS line for micro-focus/t0281/ed11-ja-GUID-5DA8A03E (file in main checkout's reference/, git-ignored). No cargo run.

**Conclusion: different.** Two codes of one character (X'8790'/X'81E0' ≒, X'ED40'/X'FA5C' 纊) are two different characters for MF and IBM in (a) COPY REPLACING / REPLACE matching, (b) user-defined words, (c) compile-time comparisons of alphanumeric and DBCS/NCHAR literals (VALUE THRU, 88 values, EVALUATE). The manuals compare representations; no page names the pair itself, so this rests on the general rules below. Exception: (c) for national literals (N"…" as USAGE NATIONAL) is unknown: the conversion table is not stated -> refuse when the two codes would meet.

Evidence:
- MF HRLHLHDBCS01S007 (ED 2.1 en; VC/ED 3.0-11.0 ja; SE 5.1 WP2 lhdbcs01): "Where a character exists in both the DBCS and SBCS character sets, its DBCS and SBCS representations will not be regarded as equivalent." (names = representation)
- MF HRLHLHCOMP02 / HRLHLHCOMP03 (ED 2.1 en): match "if, and only if, ... equal, character for character"; case folding only "as specified for the COBOL character set".
- MF HRLHLHDBCS0ZU902 / HRLHLHEDBC0T: DBCS collating "based on the numeric values of the bit patterns ... as if they were binary numbers"; "No conversion, editing, or de-editing is done".
- MF HRLHLHPDF60C: alphanumeric comparison by the collating sequence (native unless PROGRAM COLLATING SEQUENCE).
- MF HRLHLHCLANU014F003: national literal run-time value "results from converting the compile-time value ... to its runtime equivalent" (table unnamed; GUID-8D8BB85B, GUID-12D27CD2 silent).
- IBM Enterprise COBOL 6.4 LR p.12 (DBCS case letters "not equivalent"), p.277 (DBCS comparison binary), p.702 (REPLACE character for character); PG 6.4 p.354 table 47 (EBCDIC CCSIDs, pair does not arise). COBOL for Linux x86 1.2 LR p.250 (binary unless COLLSEQ(LOCALE)).
- cobc 3.2 (GC only): unequal, REPLACING does not match across codes, two data-names.

Tests that should pin it (S7 implementation):
- `replacing_two_codes_do_not_match_hrlhlhcomp02` (COPY REPLACING ==Y≒Z== with X'81E0' vs library X'8790'; partial LEADING too) and `replace_two_codes_do_not_match_hrlhlhcomp03`.
- `names_two_codes_are_two_names_hrlhlhdbcs01s007` (data-name and paragraph-name differing only in code: reference to the other is undefined / two distinct names).
- `dbcs_literals_two_codes_unequal_hrlhlhdbcs0zu902` (G"…"/N"…" under NCHAR, VALUE THRU and 88) and `alphanumeric_literals_two_codes_unequal_hrlhlhpdf60c`.
- `national_literal_two_codes_refused_hrlhlhclanu014f003` (N"…" USAGE NATIONAL compared/matched across codes: refused, message cites the page).
Implementation note: where Cobaltite matches on decoded Unicode, both codes decode to the same char; the step must compare source bytes (T0275 keeps them) or refuse when the Unicode texts match but the bytes differ.

Searched without result: see docs/evidence.md#two-code-characters (local MF all versions for 外字/機種依存/NEC/IBM 拡張/CP932/SJIS; NCHAR/JAPANESE/DBCS/DBCHECK directives; GUID-5DA8A03E; HHDATHCONF03; NE 5.0 ja PDFs and IBM 6.1 ja LR unreadable by pdftotext; 2 web searches).


**Code phase (2026-12-23, grammar-engineer), partial.** Branch t0281-two-code-replacing-names: ab42e701c merge of t0281-two-code-research (docs), c415d4263 (code).
- Done: COPY REPLACING / REPLACE / LEADING / TRAILING / DISJOINING-JOINING compare per-character codes after the text matches. Parser `bad_bytes::SharedCodes` (Rc<RefCell<SourceBytes>>) seeded with the main file in `do_parse`, filled by CopyInclude/SqlInclude as members are read (`with_codes`), given to Replace and the phrases (`preprocessing/replacing.rs` `Codes`); `tokens::cobol_tokens_with_codes`; `ParseResults::source_bytes` now comes from it. Unknown code on a side (editor text) or different encodings → compared as text (documented).
- Tests: crates/cobaltite-parser/tests/two_codes.rs `replacing_two_codes_do_not_match_hrlhlhcomp02`, `replace_two_codes_do_not_match_hrlhlhcomp03`, `text_not_read_matches_as_text_hrlhlhcomp03` 3/3. EC2: check 0 warnings; parser all green; cobol+semantics+interp 1153/1153; manual_pages 2/2. **Golden full NOT run (EC2 disk full)** — must run before merge (batch golden covers it).
- Docs: docs/{,zh/,ja/}compatibility.md paragraph after the REPLACING placeholder paragraph.
- Open: (b) names (`names_two_codes_are_two_names_hrlhlhdbcs01s007`) needs `sem::Options::source_bytes` from T0276 (in its uncommitted diff): plan = in semantics resolve, compare codes of reference name tokens with the definition's (refuse "undefined" when they differ; definitions differing only by code → refused as not told apart). (c) `dbcs_literals_two_codes_unequal_hrlhlhdbcs0zu902`, `alphanumeric_literals_two_codes_unequal_hrlhlhpdf60c` are interp tests that hold once T0276 gives literals their source bytes; `national_literal_two_codes_refused_hrlhlhclanu014f003`: T0276 already writes this refusal in ir national.rs — the test should live with it (or here after T0276 merges).


**Code phase complete (2026-12-23 07:07).** Further commits: 472f050e2 (merge of T0276 cf3b7dc19), a57edb047.
- Names: semantics `resolve.rs` `written_alike` keeps only definitions whose name tokens have the reference's codes (data, conditions, files, indexes, constants via candidates_where; paragraphs/sections in `procedure`); undefined because of other codes → message names HRLHLHDBCS01S007. Qualifiers too (a1f9c7989, `qualified_alike`).
- Core: `SourceBytes::{char_codes, same_codes, same_characters}`, `CharCode` (parser `Codes` now uses them).
- IR national.rs: G"…" with two-code chars of two bytes takes the source code (`bytes_of`) instead of the DBCHECK refusal (defect found by the DBCS test).
- Tests: interp two_code_comparisons.rs `names_two_codes_are_two_names_hrlhlhdbcs01s007`, `dbcs_literals_two_codes_unequal_hrlhlhdbcs0zu902`, `alphanumeric_literals_two_codes_unequal_hrlhlhpdf60c` 3/3; national refusal = T0276's `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`. EC2: check 0 warnings; core/parser/cobol/semantics/interp/ir 1524/1524; manual_pages 2/2; golden full 3/3. NIST not run (batch).
- Docs: compatibility.md en/zh/ja, second paragraph (names, literals).

## Notes for others
- 2026-12-23 05:58 pm: research phase dispatched (docs only, in the t0273 worktree on branch t0281-two-code-research).
- 2026-12-23 06:08 pm: verified 16482917a (docs). Decision: implement "two codes are two characters" (compare source bytes, per HRLHLHCOMP02/03, HRLHLHDBCS01S007, HRLHLHDBCS0ZU902) and refuse national literals with two-code characters (HRLHLHCLANU014F003 names no table). Research commit goes in the next batch; code after T0275.
- 2026-12-23 06:34 pm: dispatched from t0275-literal-bytes-reader e9f121254.
- 2026-12-23 06:48 grammar-engineer → pm: (1) EC2 disk full (96G, 440M free): stale targets merge-210/211/212, t0259, t0264 (~4.5G each), docker 14G; I could not run golden full for c415d4263. (2) T0276: national-literal refusal (ir national.rs) is in its diff; please have it name its test `national_literal_two_codes_refused_hrlhlhclanu014f003` and add `dbcs_literals_two_codes_unequal_hrlhlhdbcs0zu902` / `alphanumeric_literals_two_codes_unequal_hrlhlhpdf60c` (VALUE THRU/88/EVALUATE with X'8790' vs X'81E0'), or redispatch me after T0276 commits. (3) Names part waits for T0276's `sem::Options::source_bytes`.
- 2026-12-23 06:50 pm: verified c415d4263 (REPLACING part; golden full left to the batch). EC2 disk cleared (45G free). Decision: T0276 keeps the national-literal refusal; T0281 resumes names + the two literal tests after T0276 commits.
- 2026-12-23 06:54 pm: dispatched on top of t0276-literal-bytes-ir cf3b7dc19.
- 2026-12-23 07:08 pm: verified a57edb047; sent back for qualifiers (OF/IN) by code too.
- 2026-12-23 07:11 pm: verified a1f9c7989; ready-to-merge (batch 215).
- 2026-12-23 08:22 pm: merged in batch 215 (main 2871605c0, pushed).
