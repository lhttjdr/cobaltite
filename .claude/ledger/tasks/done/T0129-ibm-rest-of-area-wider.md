---
id: T0129
title: IBM rest of the record area after a short READ: wider search (languages, DFSMS, internet)
owner: manual-researcher
priority: 1
size: M
estimate_h: 0.4
actual_min: 45
progress: 100
state: merged
worktree: ../koopa-rs-t0129-rest-of-area-wider
branch: t0129-rest-of-area-wider
depends: []
claims: [docs/{,zh/,ja/}evidence.md #ibm-rest-of-area (append a wider-search part)]
evidence: [ANSI X3.23-1985 VII-47 XVII-97; ISO FCD 1989:2001 p.504 p.701; ISO CD 1.2 2009 p.535 p.728; DFSMS SC23-6855-02 pp.348 352; SC23-6852-01 p.46; EC PG 2.2/4.2 p.12; EC LR ja SC43-3031-04 pp.450-454; SC88-9117-00 p.372]
commits: [103f04acf, 3c4f7b5d7 (merge of main), 61a329c23]
updated: 2026-12-22 02:39
---

## Brief

User 2026-12-22: "未定义，不明确的，继续调查，扩大搜索范围，语种，从互联网搜索". Undefined or unclear points are investigated further before anything is refused or decided: wider sources, other languages (Japanese, Chinese, German, French, …), the internet (vendor sites, knowledge bases, APARs/technotes, Wayback, forums and mailing lists as leads that point to vendor documents). Vendor documents stay the evidence; forum posts only lead to them. Never run or probe IBM/MF/Fujitsu/Hitachi compilers; never read libcob source. Record every place searched and its answer in docs/evidence.md (en/zh/ja); download useful vendor pages into the main checkout's reference/ and list them under Notes for others (README/SHA256SUMS are registered by a later task). No EC2. Estimate: raw 2 h × research factor 0.18.

Question: what the record area holds beyond a shorter record after READ, for IBM (NIST SQ107A, SQ218A–SQ224A, RL207A, RL209A, IX105A, IX121A, IX217A, RL106A; docs/todo.md ~595). T0107 searched the English IBM COBOL manuals (all say undefined; tasks/done/T0107-ibm-rest-of-area-research.md, evidence.md#ibm-rest-of-area) — do not repeat that. New directions: z/OS DFSMS (Using Data Sets, Macro Instructions for Data Sets: QSAM GET move/locate mode, what the buffer/work area holds for variable and short records; VSAM); Enterprise COBOL Programming Guide sections on QSAM/VSAM buffers and the RECORD area, APARs and technotes; Language Environment; Japanese, German, French and Chinese editions of IBM manuals (ibm.com/docs/ja etc.); IBM-MAIN archives and other forums as leads; what the NIST CCVS85 documentation or the programs' own comments expect; ISO/IEC 1989:1985/2002/2014 wording. T0110 runs in parallel on the refusal message and RL207A in code: do not touch code. Conclusion: either a vendor document that defines the bytes (then name it and how), or a complete record that none does.

## Time
- 2026-12-22 01:39 → 2026-12-22 02:10 manual-researcher (31 min)
- 2026-12-22 02:11 → 2026-12-22 02:25 reviewer (14 min)
- 2026-12-22 02:42 → 2026-12-22 02:47 reviewer (re-review)
- 2026-12-22 02:25 → 2026-12-22 02:39 manual-researcher rework (14 min)

## Log

- 2026-12-22 01:34 pm: created and dispatched; worktree from main
- 2026-12-22 01:39 manual-researcher: started; reading T0107 result and evidence.md#ibm-rest-of-area
- 2026-12-22 02:04 manual-researcher: searched ISO 1985/FCD 2001/CD 2009 (explicitly undefined, not implementor-defined), CCVS85 SQ107A/SQ218A-SQ223A (INFO, either outcome accepted), DFSMS Using Data Sets 2.1 + Macro Instructions (move/locate mode, silent on rest), PG 2.2/4.2/6.4 + Tuning Guide 6.4, ja LR 3.1/6.1 PDFs, IBM Docs de/fr/zh/ja 6.4, APARs PI95094 PH19230 PH08300 PH60896 PI63286, LE, IBM-MAIN (login), NTRL CCVS85 guide (abstract only). No document defines the bytes. progress 70 (6 of 8 brief directions + writing left)
- 2026-12-22 02:10 manual-researcher: wrote evidence.md#ibm-rest-of-area "Wider search (T0129)" en/zh/ja, commit 103f04acf (branch t0129-rest-of-area-wider); docs only, no tests run (no code, no GUID page IDs). progress 100 (all 8 brief directions searched, docs written)

- 2026-12-22 02:11 pm: 103f04acf; sent to review; registration → T0104; test pins → T0134
- 2026-12-22 02:25 reviewer: verdict on 103f04acf: ACCEPT WITH FIXES (docs only; no blocking error in the conclusion). Verified against reference/iso, reference/ibm, ../koopa/testsuite/cobol85: ANSI 1985 GR 13 p. VII-47 (scan "to be right") and item (14) p. XVII-97 and 1.6 p. I-9; FCD 2001 GR 13 p. 504, B.2 item 39 p. 701 cites GR 13, not in B.1; CD 2009 GR 13 p. 535, A.2 item 42 p. 728 cites GR 13; SQ107A/SQ218A-SQ223A SECT-*-0002 print only the two remarks, no PASS/FAIL; SQ224A has none; DFSMS SC23-6855-02 pp. 348/352 and SC23-6852-01 p. 46 quotes exact; OS/390 2.2 PG p. 12 AWO exact; Tuning Guide AWO p. 16, QSAM p. 57; 6.4 PG p. 10, p. 41, Table 139 p. 935. Japanese PDFs not re-checked (Adobe-Japan1 CIDs need cmap). zh/ja: same 37 lines, same page refs, CJK spacing clean (only hits inside vendor quotes).
- 2026-12-22 02:25 reviewer: fix 1 (overstatement): the summary "CCVS85 accepts any content" rests only on SQ107A and SQ218A-SQ223A. The other 8 refused programs (RL207A, RL209A, IX105A, IX121A, IX217A, RL106A, SQ224A; todo.md 595) have no information section and were not examined; SQ224A is said to have no section but why it touches the rest of the area is not stated. Narrow the sentence to the 7 programs, or examine the 8 and record what they check (matters for the open user decision in todo.md 597).
- 2026-12-22 02:25 reviewer: fix 2 (overstatement): ANSI 1985 item (14) cross-references READ GR 6 (VII-45, several record descriptions share the area), not GR 13; the 1985 list has no entry citing GR 13 (VII-47). The wording still covers the case, but say it cites GR 6; only FCD 2001 item 39 and CD 2009 item 42 cite GR 13 directly.
- 2026-12-22 02:25 reviewer: fix 3 (page cites): Enterprise COBOL 4.2 PG AWO sentence is on p. 13, not p. 12 ("p. 12 each" true only for OS/390 2.2); 6.4 PG "File-definition (FD) storage" is p. 592, not 593; CD 2009 clause 3.4 starts p. 6 but the quoted sentence is on p. 7. All three languages.
- 2026-12-22 02:25 reviewer: doubt: "the bytes after a short record are whatever the buffer holds there" is an inference from the 6.4 PG "storage undefined" text, not a statement of any manual; mark it as inference. Search record otherwise complete (403s, IBM-MAIN login, NTRL abstract only, VS COBOL II APG not found recorded). No vendor-compiler comparison.

- 2026-12-22 02:47 reviewer: re-review 61a329c23 + merge 3c4f7b5d7: ACCEPT. All three fixes and the inference label are in en/zh/ja (29 added lines each, same page refs and 14 table rows, CJK spacing clean). Spot-checked in ../koopa/testsuite/cobol85: SQ224A 74/437/488/504 (copy never compared), IX105A 536-582 (INFO ONLY, PASS on long record 144), IX121A 741-746 (REWRITE 280, bytes 241-280 unset, 00 or 44 passes, file not reread). Decision recorded in evidence.md and compatibility.md (en/zh/ja), removed from todo.md (en only; no zh/ja todo exists), MOVE-marks idea kept open. Merge: git diff 9f454a3ac 3c4f7b5d7 = only the three evidence.md files of 103f04acf; nothing else.

## Result

Conclusion: no vendor document defines the bytes after a short READ; the search is complete. run.files.rest-of-area = "undefined" stays (no code change needed).
- Standard: ANSI X3.23-1985 READ GR 13 (VII-47) and Undefined Language Element List (14) (XVII-97); ISO FCD 1989:2001 GR 13 p.504 + B.2 item 39 p.701; ISO CD 1.2 2009 GR 13 p.535 + A.2 item 42 p.728. Explicitly undefined, not in the implementor-defined lists, so IBM need not document it.
- Rework (61a329c23): item (14) cites READ GR 6 (VII-45), only ISO 2001 item 39 / CD 2009 item 42 cite GR 13. User decision 2026-12-22: keep refusing (recorded in evidence.md and compatibility.md, removed from todo.md).
- CCVS85, all 14 programs checked (table in evidence.md#ibm-rest-of-area): none lets the bytes decide PASS/FAIL. Info tests: SQ107A, SQ218A-SQ223A, IX105A, RL106A. Copy never compared: SQ224A (MOVE of the whole 2048-char item, line 488), IX217A (657). REWRITE with 00 or 44 accepted: IX121A (741). Truncating MOVE only: RL207A, RL209A (run on main since the MOVE rule). So 12 stay refused.
- DFSMS (Using Data Sets SC23-6855-02 pp.348/352, Macro Instructions SC23-6852-01 p.46): move or locate mode, silent on the rest. COBOL PG 2.2 p.12 / 4.2 p.13: input files process the data in the buffer unless AWO/EXTERNAL/SAME RECORD AREA; that the bytes are buffer contents is our inference from 6.4 PG "storage undefined".
- Other languages (IBM Docs 6.4 ja/de/fr/zh; ja PDFs 6.1 SC43-3031-04, 3.1 SC88-9117-00): same "undefined". APARs PI95094, PH08300, PH19230, PH60896, PI63286, Ideas COBOLVUE-I-60: defects or other subjects. LE: storage location/init only.
Commits 103f04acf, 3c4f7b5d7 (merge of main), 61a329c23 (branch t0129-rest-of-area-wider): docs/{,zh/,ja/}evidence.md, docs/{,zh/,ja/}compatibility.md, docs/todo.md. No tests (docs only).
Tests that should pin it (owner T0110/PM): the refusal test of rest-of-area names ANSI X3.23-1985 READ GR 13 (VII-47) and Enterprise COBOL 6.4 LR SC27-8713-03 p.429 "READ statement notes"; failures.tsv/IBM.tsv rows of the 12 refused programs give the kind (info / copy / rewrite) from the evidence table; a test that a MOVE of a record area to a shorter item after a short READ is no error (RL207A/RL209A, LR 6.4 pp.403/405).

## Notes for others
- PM / T0106: register in reference/README.md and SHA256SUMS (files in C:/Users/lhttjdr/Workspace/koopa-rs/reference/ibm/):
  - zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf 993497ee9cf415cba80e1fcc7aaed0b0abd1bf972075fc82bdb3a94e52da167f (https://publibfp.dhe.ibm.com/epubs/pdf/dgt3d402.pdf)
  - zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf 1dde69c6aef458f65aa132fa64499bdb6c1df8bfc5f658b6f42c82190ee7f7ea (https://publibz.boulder.ibm.com/epubs/pdf/dgt3d501.pdf)
  - enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf 1d9d5325315a9c793388f6a04a4529dafe6512ea5351a223799fb194e27f5ebd (https://publibfp.dhe.ibm.com/epubs/pdf/c4330314.pdf)
  - enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf d92b1418259035a7010df182220a4c1fe5d242e0fa50a8c429b54d4d3f1e317f (https://publibfp.dhe.ibm.com/epubs/pdf/c8891170.pdf)
  - enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf 146c86298ec08f15a50878578727ed119a9926ff21ff9cfcb25ac003c8327bca (https://publibfp.dhe.ibm.com/epubs/pdf/igy6tg40.pdf)
  - support/apar-PI95094.html f37a12986bb29325e855d8670d400d1ff13d0081c5650f4d06ed13b964f9e401; support/apar-PH19230.html 0f8f96921f7431d5ed12f6ab9a62626cf3317a7b30a344596251cf8f93620722; support/apar-PH08300.html 37ee472245c92159be65a55c5387d9b3ea0648242a66a76717cf2e9fcb47ff21 (ibm.com/support/pages/node/3762813); support/apar-PH60896.html 87d01bb400e425d348727ff98073fe45daa9e7ac42395bfe4c6c7fe67143f9b4
- Tip for later Japanese IBM PDFs: pdftotext without poppler-data prints raw Adobe-Japan1 CIDs; mapping them through cmap-resources UniJIS-UTF16-H restores the text.

- 2026-12-22 02:50 pm: review 02:25 accept-with-fixes; sent back: examine the other 7 refused programs (RL207A, RL209A, IX105A, IX121A, IX217A, RL106A, SQ224A), fix the ANSI item 14 -> rule 6 citation, three page numbers, mark the buffer-content inference.
- 2026-12-22 02:55 pm: user decision: keep refusing reads of the undefined rest of the record area (NIST INFO sections). Relayed to the T0129 rework: move the decision into the docs and delete it from todo.md.
- 2026-12-22 02:25 manual-researcher: rework started (review 02:25 fixes 1-4 + PM note: user decided 2026-12-22 to keep refusing). Clock note: the start line was first written as 02:52 by mistake; `date` said 02:25.
- 2026-12-22 02:35 manual-researcher: examined RL207A, RL209A, IX105A, IX121A, IX217A, RL106A, SQ224A in ../koopa/testsuite/cobol85 (and re-checked the info sections of SQ107A, SQ218A-SQ223A): none lets the bytes past the record decide PASS/FAIL. Kinds: info tests (SQ107A, SQ218A-SQ223A, IX105A, RL106A), copy never compared (SQ224A, IX217A), REWRITE with status 00 or 44 accepted (IX121A), truncating MOVE only (RL207A, RL209A; both already run on main since the MOVE rule). ANSI item (14) checked in fips-21-2 text: "(See 4.4.4, general rule 6, on page VII-45; ...".
- 2026-12-22 02:39 manual-researcher: merged main into the branch (3c4f7b5d7, docs only on my side), commit 61a329c23: evidence.md#ibm-rest-of-area (decision, 14-program table, SQ224A reason, item 14 -> GR 6, pages 4.2 PG p.13 / FD storage p.592 / CD 3.4 p.7, buffer content marked as inference), compatibility.md refusal bullet, todo.md decision removed (open: MOVE-marks idea for IX217A/SQ224A). en/zh/ja. No cargo run (no EC2; manual_pages not run: no new GUID page IDs). progress 100.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
