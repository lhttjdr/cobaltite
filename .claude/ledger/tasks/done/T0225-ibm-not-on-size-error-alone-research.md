---
id: T0225
title: Research - IBM NOT ON SIZE ERROR alone at a size error (LR p.296 "truncation" vs NIST/ANSI keep); third-party sources and errata
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.3
actual_min: 18
progress: 100
state: merged
worktree:
branch:
depends: []
claims: [docs/evidence.md#not-on-size-error-alone (search record only)]
evidence: [tasks/T0211-mf-size-error-refuse-undefined.md Log 19:54 and Result; tasks/T0220-not-on-size-error-alone-research.md Result]
commits: []
started: 2026-12-22 19:53
finished: 2026-12-22 20:11
updated: 2026-12-22 20:11
---

## Brief

Conflict found by batch 201: Enterprise COBOL 6.4 LR pp.296-297 says "If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply"; NIST (NC170A etc., ANSI VI-67 6.4.2) expects the target unchanged when only NOT ON SIZE ERROR is written; FCD 1989:2001 D.1 item 17 says the 1985 rules were unclear and most implementors did the size error checking. IBM's imperative-statement list counts NOT ON SIZE ERROR as making the statement conditional; Appendix H claims ISO 1989:1985 + AMD1:1992 + AMD2:1994.

User rule: when sources conflict, search third-party sources and errata. Find: (1) the text of ISO 1989:1985 AMD2:1994 (or ANSI X3.23b-1993) on SIZE ERROR / NOT SIZE ERROR alone; (2) IBM sources that speak to NOT ON SIZE ERROR alone: other LR editions (VS COBOL II, COBOL/370, Enterprise COBOL 3.x-6.5), Programming Guide, migration guides, APARs, IBM support notes, Redbooks; (3) third-party documentation of IBM behaviour (books, vendor migration guides, forum answers citing IBM). Do not run or compare any IBM compiler. Save useful pages to reference/ (README row, SHA256SUMS), record every search in docs/evidence.md (en only is fine for the search record; the conclusion paragraph goes in en/zh/ja). Report: which reading the evidence supports for IBM ("keep" or "truncate"), with page IDs. Do not edit code.

## Time
- 2026-12-22 19:53 → 20:11 manual-researcher (18 min)

## Log

- 2026-12-22 pm: created from T0211 blocked report (user rule: conflict → third-party sources and errata).
- 2026-12-22 19:53 manual-researcher: started; read T0211 Log 19:54/Result, T0220 Result; pdftotext of all reference/ibm and reference/iso PDFs (scratchpad).
- 2026-12-22 19:58 manual-researcher: ANSI X3.23b-1993 (FIPS PUB 21-4B, nvlpubs) downloaded: its section VI changes do not touch 6.4.2; B-28 item 45 / B-35 item 8 only restate "without ON SIZE ERROR -> undefined". Does not settle NOT alone.
- 2026-12-22 20:02 manual-researcher: every local IBM LR (COBOL/VSE 1.1, OS/390 & VM 2.2, EC 3.2-6.4, Linux x86 1.2) and EC 6.5 online rlpdssiz.html: same "truncation rules apply" sentence; PGs, migration guides, APARs, FLAGSTD silent on NOT alone.
- 2026-12-22 20:06 manual-researcher: NIST VPL 1994 No.4 (NISTIR 5510) and 1995 No.4 (NISTIR 5731): CCVS85 4.2 current; IBM COBOL/370 V1R1 High, NIST-94/1081, 94/1082, 94/1923 under 2.7.1 "certificates - no nonconformities". NC170A of 4.2 (Apr 1993) expects keep, so IBM's compiler kept. VSRs not found.
- 2026-12-22 20:10 manual-researcher: saved 3 PDFs to reference/iso (README rows, SHA256SUMS); evidence.md en/zh/ja: new section #not-on-size-error-alone-ibm appended at the end. progress 100 (the three search areas of the brief done).

## Result

**Conclusion: keep** (target unchanged, NOT phrase skipped) for IBM Enterprise COBOL when only NOT ON SIZE ERROR is written and a size error occurs. Confidence: medium-high (about 75%). The basis is indirect (certification); no IBM text says it, and the LR sentence read literally says truncation.

Evidence:
- NIST Validated Products List 1994 No. 4 (NISTIR 5510, Oct 1994) and 1995 No. 4 (NISTIR 5731), section 2.7.1 "Language processors with certificates - no nonconformities", p. 2-8: IBM SAA AD/Cycle COBOL/370 V1R1, High, NIST-94/1081, 94/1082, 94/1923; section 2.5: current suite "COBOL 85 (CCVS85) 4.2"; 2.4: no extension without retest once a new suite version is out. CCVS85 4.2 NC170A MPY-TEST-F2-23 (and NC106A, NC171A-173A, NC175A-177A, NC202A, NC253A) require keep; truncation would fail them.
- ANSI X3.23b-1993 = ISO 1989:1985/Amd 2:1994 (FIPS PUB 21-4B): no change to 6.4.2; B-28 item 45, B-35 item 8: "If a size error condition occurs and an ON SIZE ERROR phrase has not been specified, the program will continue and the value of any affected resultant identifier is undefined." Neutral on NOT alone (FCD 1989:2001 D.1 item 17 still calls the 1985 rules unclear).
- IBM LRs (COBOL/VSE 1.1 SC26-8073-02, OS/390 & VM 2.2 SC26-9046-04, EC 3.2-6.4 [6.4 SC27-8713-03 pp. 296-297], Linux x86 1.2, EC 6.5 SS6SG3_6.5/lr/ref/rlpdssiz.html): all "If the ON SIZE ERROR phrase is not specified ... truncation rules apply"; nothing on NOT alone. Same books: imperative list footnote "Without the ON SIZE ERROR or the NOT ON SIZE ERROR phrase" (6.4 LR); Appendix H AMD2 and "all required modules ... highest level".
- IBM i: COBOL/400 V3R0M5 Reference p. 189 "unpredictable"; ILE COBOL 7.3 p. 252 ANSI wording (other product).

Tests that should pin it (T0211 follow-up): IBM-run `run.not-on-size-error-alone = "keep"`, test naming "NIST VPL 1994 No. 4 (NISTIR 5510) 2.7.1 COBOL/370 NIST-94/1081" + "CCVS85 4.2 NC170A MPY-TEST-F2-23", keeping the IBM LR p. 296 truncation test for statements with no SIZE ERROR phrase at all; NIST IBM full NC106A/NC170A-177A/NC202A/NC253A then pass.

Files (uncommitted, main checkout): docs/evidence.md, docs/zh/evidence.md, docs/ja/evidence.md (new section `#not-on-size-error-alone-ibm` at the end; it links to `#not-on-size-error-alone`, which exists only in T0211's branch 2ea5f5b5e, so merge T0211 in the same batch or the link is dangling); reference/README.md (2 rows); reference/SHA256SUMS (3 lines); reference/iso/fips-21-4b-ansi-x3.23b-1993.pdf, nistir-5510-validated-products-list-1994-4.pdf, nistir-5731-validated-products-list-1995-4.pdf (git-ignored). No tests run (docs only); manual_pages not run (box down) - run it in the batch.

Searched without result: VS COBOL II LR GC26-4047 and COBOL/370 LR (bitsavers index, web), VSRs NIST-94/108x/1923 (NTIS, DTIC, web), NISTIR 5693 (404), APARs, IBM-MAIN/forums/tutorials, COBOL/VSE Migration Guide GC26-8070-00, COBOL for MVS & VM R2 announcement; full list in docs/evidence.md#not-on-size-error-alone-ibm.

## Notes for others
- 2026-12-22 20:11 manual-researcher -> PM/T0211: IBM NOT ON SIZE ERROR alone = keep (see Result). evidence.md section appended at the end of main's files; T0211's branch adds `#not-on-size-error-alone` higher up, so the merge should be clean, but fold or keep the new section as you prefer.
- 2026-12-22 20:12 pm: conclusion IBM keep (NISTIR 5510 2.7.1). Docs moved from the main checkout into the T0211 worktree (staged) and reverted in main. Closes with T0211.
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.
