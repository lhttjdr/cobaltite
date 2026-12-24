---
id: T0443
title: "MF: FUNCTION LENGTH of an NCHAR item and of NCHAR/DBCS literals at level <=15 - characters, bytes or refuse"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 20
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0443-nchar-item-length
branch: t0443-nchar-item-length
depends: []
commits: [11920f214]
started: 2026-12-25 07:39
finished: 2026-12-25 07:59
updated: 2026-12-25 07:59
claims: [docs/evidence/README.md (own section)]
---

## Brief

From T0431 (tasks/T0431-dbcs-literal-followups.md, Open). FUNCTION LENGTH of an NCHAR item returns bytes today, untested. lhedbc01 (NE 5.1 WP1) and HRLHLHEDBC01 (2.3U2 ja): an NCHAR item's length "for all purposes" is the number of N, B, / and 0 characters "except where otherwise stated"; HRLHLHPDF70O: alphanumeric character positions for any class other than national. Search the MF manuals (all levels, ja and en, LENGTH function page, NCHAR/DBCS chapters, release notes) for what LENGTH returns for an NCHAR item under NCHAR"1"/NCHAR"2", and DBCS. Output: conclusion + page IDs in Result for a runtime follow-up; search record in docs/evidence. Research only.

## Time
- 2026-12-25 07:39 → 07:59 manual-researcher (20 min)

## Log

- 2026-12-25 pm: created from T0431 doubt; high because NCHAR"2" programs are a priority.
- 2026-12-25 07:39 manual-researcher: started; reading reference/ for LENGTH and NCHAR pages.
- 2026-12-25 07:51 manual-researcher: scope widened by PM (LENGTH of NCHAR/DBCS literals at <=15 too). Local reference/ walked: LENGTH pages of COBOL 3.2 (HP MPE/iX LR p.48), OC 4.1/NE 3.0-4.0/SE 1.0-2.2 lrpdf7, NE 5.0/5.1 WP1/SE 4.0 SP1-5.1 (+ja) lhpdf70o, ED 2.1-11 HRLHLHPDF70O, VC 11; NCHAR chapters (lhedbc01, HRLHLHEDBC01, HP additional-topics-45..49), DBCS chapters, glossary, concepts. progress 50 (local done; web next).
- 2026-12-25 07:56 manual-researcher: web: amc SE40 atdbcs/atedbc/lrpdf7, SE40/SE50 prnals, white papers 059/074; NE 3.1 atedbc/atdbcs via Wayback; WebSearch x2; Yahoo! JAPAN x4, Bing x2 (Playwright). Found AMC white paper 074 (VC 2.2U2, 2024-02): LENGTH counts characters for PIC G/N DISPLAY-1 and PIC N NCHAR items under SJIS (implied). Stored in reference/micro-focus/other-books/t0443/ (README row, SHA256SUMS line; reference/README.md and SHA256SUMS were unclaimed). progress 90.
- 2026-12-25 07:59 manual-researcher: commit 11920f214 (docs/evidence en/zh/ja section "length-nchar-t0443", reference README + SHA256SUMS). No code, no tests run (research only). progress 100 (all brief steps + widened scope done).

## Result

Commit 11920f214 on t0443-nchar-item-length: the search record is in docs/evidence/README.md (en/zh/ja), section `#length-nchar-t0443`. White paper 074 is in reference/README.md and SHA256SUMS. No code was changed and no tests were run.

Conclusions, for the runtime follow-up:

1. **NCHAR item (PIC N USAGE NCHAR/JAPANESE, under NCHAR"1" or NCHAR"2") and DBCS item (PIC G, or PIC N DISPLAY-1 under DBCS): characters (the number of N, G, B, / and 0), not bytes.** The current bytes result is not backed by any page.
   - lhedbc01 (NE 5.1 WP1), HRLHLHEDBC01 (ED 2.1 to 11.0) and COBOL 3.2 additional-topics-45 say that each N, B, / or 0 is "one 2-byte character position", and that "except where otherwise stated, the length of the data item for all purposes is the number of" those characters. The DBCS chapter says the same for G and B (lhdbcs01, HRLHLHDBCS01S010).
   - AMC white paper 074 (MFWPV3-2402-00MFB, February 2024, Visual COBOL 2.2 U2), chapter 2, says: with USAGE NATIONAL, LENGTH counts "２バイト文字項目" in characters "UTF-8 環境に移行後も同様に". This implies that under SJIS LENGTH counts PIC G/N DISPLAY-1 and PIC N NCHAR items in characters.
   - Bytes rests only on one reading. HRLHLHPDF70O and lhpdf70o say "class other than national → alphanumeric character positions", and the glossary (lhglos01) and concepts (lhclan "character positions (bytes)") equate a character position with a byte. Neither page names the NCHAR or DBCS class.
   - Residual doubt: the white paper only implies this, and the LENGTH page can be read as bytes. If the PM wants strictness, this can be a refused unspecified point instead.
2. **NCHAR literal (quoted DBCS characters under NCHAR, N"..." under NCHAR) and DBCS literal (G"...", N"..." under DBCS): no page settles it, at any level.** This should become a refused unspecified point.
   - HRLHLHPDF70O, lhpdf70o and lrpdf7 name only alphanumeric and national literals.
   - lhedbc01 "Category of NCHAR Literals" and HRLHLHDBCS01S014 only say where these literals may be used.
   - HRLHLHEDBC0P and lhedbc0p only compare an NCHAR VALUE literal with the PICTURE size.
   - The PM's note says 2.1 settles bytes. It does not: HRLHLHPDF70O (ED 2.1) has the same words as lhpdf70o (NE 5.1 WP1), and the literal chapters are the same too.
3. **A quoted DBCS-only literal without NCHAR is a mixed literal, which is alphanumeric: bytes.** Sources: HRLHLHPDF70O; lhedbc01 "A mixed literal is of category alphanumeric"; white paper 074, where LENGTH("あいうえお") is 10 under SJIS.
4. **COBOL 3.2 (MF:3.2): LENGTH of a DBCS item or literal is refused.** The COBOL 3.2 Language Reference (Issue 14 April 1994, HP MPE/iX 5.0 reprint, language-reference-48.htm) says "For MF only: It must not be DBCS". For an NCHAR item at 3.2, LENGTH counts "character positions", and the NCHAR chapter calls each N a "2-byte character position", so this reads as characters.

Tests that should pin these (each named after its page):
- `nchar_item_length_characters_lhedbc01_white_paper_074`: PIC N(3) under NCHAR"1", NCHAR"2" and NCHAR at NE5.1, 15, 2.1 and MF → 3. Also PIC G(3) and PIC N(3) DISPLAY-1 under DBCS (HRLHLHDBCS01S010) → 3.
- `nchar_literal_length_unspecified_hrlhlhpdf70o`: LENGTH("日本") under NCHAR and LENGTH(N"日本") under NCHAR/DBCS, and LENGTH(G"日本") → refused unspecified, with its message, at ≤15 and ≥16, and at the default and a non-default policy level.
- `mixed_literal_length_bytes_hrlhlhpdf70o`: LENGTH("日本") without NCHAR → 4.
- `length_dbcs_refused_mf32_language_reference_48`: at MF:3.2, LENGTH of a PIC G item and of G"..." → refused.
- Note that T0431's test nchar2_quoted_dbcs_literal_length_white_paper_6_1_2 (which expects 4 bytes at every level) contradicts point 2.

## Notes for others
- 2026-12-25 07:59 manual-researcher: outside claims, I added only one row to reference/README.md and one line to SHA256SUMS (white paper 074). No running or review task claims these files. The PDF itself is in the main checkout's reference/ (gitignored).
- 2026-12-25 08:01 pm: 11920f214 checked (research + evidence + ref row); PM decision: items count characters per lhedbc01 "for all purposes"; literals refused point; done via T0431. ready-to-merge.
- 2026-12-25 08:09 pm: merged in batch 250 (main ea21fdb64), moved to done.
