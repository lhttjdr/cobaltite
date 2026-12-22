---
id: T0281
title: "T0273 S7: two-code characters in REPLACE/REPLACING matching and user-defined names (research first)"
owner: manual-researcher
priority: high (Japanese)
size: S
estimate_h: 1.0
actual_min: 10
progress: 50
started: 2026-12-23 05:58
state: planned
commits: [16482917a]
worktree: ../koopa-rs-t0273-literal-bytes
branch: t0281-two-code-research
depends: [T0275]
claims: [research; then cobaltite-cobol replacing]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
updated: 2026-12-23 06:08
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S7. Keep scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 05:58 → 06:08 manual-researcher (10 min)

## Log

- 2026-12-23 pm: created from the T0273 design.

- 2026-12-23 05:58 manual-researcher: started; branch t0281-two-code-research in worktree koopa-rs-t0273-literal-bytes from 4906bb1a4.
- 2026-12-23 06:06 manual-researcher: MF: by representation (HRLHLHDBCS01S007, HRLHLHDBCS0ZU902, HRLHLHEDBC0T, HRLHLHCOMP02/03); national literal conversion unspecified (HRLHLHCLANU014F003). IBM 6.4 LR p.12, p.277, p.702. cobc 3.2: different by bytes (GC only). Fetched ED110 GUID-5DA8A03E. progress 60% (searches done; evidence docs and Result left).

- 2026-12-23 06:08 manual-researcher: research phase done; commit 16482917a (docs/evidence en/zh/ja, reference README+SHA256SUMS). progress 50% (research done; implementation S7 left). Handed back for review.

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

## Notes for others
- 2026-12-23 05:58 pm: research phase dispatched (docs only, in the t0273 worktree on branch t0281-two-code-research).
- 2026-12-23 06:08 pm: verified 16482917a (docs). Decision: implement "two codes are two characters" (compare source bytes, per HRLHLHCOMP02/03, HRLHLHDBCS01S007, HRLHLHDBCS0ZU902) and refuse national literals with two-code characters (HRLHLHCLANU014F003 names no table). Research commit goes in the next batch; code after T0275.
