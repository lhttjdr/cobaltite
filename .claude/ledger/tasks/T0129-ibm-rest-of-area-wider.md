---
id: T0129
title: IBM rest of the record area after a short READ: wider search (languages, DFSMS, internet)
owner: manual-researcher
priority: 1
size: M
estimate_h: 0.4
actual_min: 31
progress: 100
state: review
worktree: ../koopa-rs-t0129-rest-of-area-wider
branch: t0129-rest-of-area-wider
depends: []
claims: [docs/{,zh/,ja/}evidence.md #ibm-rest-of-area (append a wider-search part)]
evidence: [ANSI X3.23-1985 VII-47 XVII-97; ISO FCD 1989:2001 p.504 p.701; ISO CD 1.2 2009 p.535 p.728; DFSMS SC23-6855-02 pp.348 352; SC23-6852-01 p.46; EC PG 2.2/4.2 p.12; EC LR ja SC43-3031-04 pp.450-454; SC88-9117-00 p.372]
commits: [103f04acf]
updated: 2026-12-22 02:11
---

## Brief

User 2026-12-22: "未定义，不明确的，继续调查，扩大搜索范围，语种，从互联网搜索". Undefined or unclear points are investigated further before anything is refused or decided: wider sources, other languages (Japanese, Chinese, German, French, …), the internet (vendor sites, knowledge bases, APARs/technotes, Wayback, forums and mailing lists as leads that point to vendor documents). Vendor documents stay the evidence; forum posts only lead to them. Never run or probe IBM/MF/Fujitsu/Hitachi compilers; never read libcob source. Record every place searched and its answer in docs/evidence.md (en/zh/ja); download useful vendor pages into the main checkout's reference/ and list them under Notes for others (README/SHA256SUMS are registered by a later task). No EC2. Estimate: raw 2 h × research factor 0.18.

Question: what the record area holds beyond a shorter record after READ, for IBM (NIST SQ107A, SQ218A–SQ224A, RL207A, RL209A, IX105A, IX121A, IX217A, RL106A; docs/todo.md ~595). T0107 searched the English IBM COBOL manuals (all say undefined; tasks/done/T0107-ibm-rest-of-area-research.md, evidence.md#ibm-rest-of-area) — do not repeat that. New directions: z/OS DFSMS (Using Data Sets, Macro Instructions for Data Sets: QSAM GET move/locate mode, what the buffer/work area holds for variable and short records; VSAM); Enterprise COBOL Programming Guide sections on QSAM/VSAM buffers and the RECORD area, APARs and technotes; Language Environment; Japanese, German, French and Chinese editions of IBM manuals (ibm.com/docs/ja etc.); IBM-MAIN archives and other forums as leads; what the NIST CCVS85 documentation or the programs' own comments expect; ISO/IEC 1989:1985/2002/2014 wording. T0110 runs in parallel on the refusal message and RL207A in code: do not touch code. Conclusion: either a vendor document that defines the bytes (then name it and how), or a complete record that none does.

## Time
- 2026-12-22 01:39 → 2026-12-22 02:10 manual-researcher (31 min)

## Log

- 2026-12-22 01:34 pm: created and dispatched; worktree from main
- 2026-12-22 01:39 manual-researcher: started; reading T0107 result and evidence.md#ibm-rest-of-area
- 2026-12-22 02:04 manual-researcher: searched ISO 1985/FCD 2001/CD 2009 (explicitly undefined, not implementor-defined), CCVS85 SQ107A/SQ218A-SQ223A (INFO, either outcome accepted), DFSMS Using Data Sets 2.1 + Macro Instructions (move/locate mode, silent on rest), PG 2.2/4.2/6.4 + Tuning Guide 6.4, ja LR 3.1/6.1 PDFs, IBM Docs de/fr/zh/ja 6.4, APARs PI95094 PH19230 PH08300 PH60896 PI63286, LE, IBM-MAIN (login), NTRL CCVS85 guide (abstract only). No document defines the bytes. progress 70 (6 of 8 brief directions + writing left)
- 2026-12-22 02:10 manual-researcher: wrote evidence.md#ibm-rest-of-area "Wider search (T0129)" en/zh/ja, commit 103f04acf (branch t0129-rest-of-area-wider); docs only, no tests run (no code, no GUID page IDs). progress 100 (all 8 brief directions searched, docs written)

- 2026-12-22 02:11 pm: 103f04acf; sent to review; registration → T0104; test pins → T0134

## Result

Conclusion: no vendor document defines the bytes after a short READ; the search is complete. run.files.rest-of-area = "undefined" stays (no code change needed).
- Standard: ANSI X3.23-1985 READ GR 13 (VII-47) and Undefined Language Element List (14) (XVII-97); ISO FCD 1989:2001 GR 13 p.504 + B.2 item 39 p.701; ISO CD 1.2 2009 GR 13 p.535 + A.2 item 42 p.728. Explicitly undefined, not in the implementor-defined lists, so IBM need not document it.
- CCVS85: SQ107A, SQ218A-SQ223A information sections print MAXIMUM RECORD SIZE WRITTEN or NO DEFINITE CONCLUSION POSSIBLE, never PASS/FAIL: the suite accepts any content. SQ224A has no such section.
- DFSMS (Using Data Sets SC23-6855-02 pp.348/352, Macro Instructions SC23-6852-01 p.46): move or locate mode, silent on the rest. COBOL PG 2.2/4.2 p.12: input files process the data in the buffer unless AWO/EXTERNAL/SAME RECORD AREA, so the bytes are buffer contents nobody documents.
- Other languages (IBM Docs 6.4 ja/de/fr/zh; ja PDFs 6.1 SC43-3031-04, 3.1 SC88-9117-00): same "undefined". APARs PI95094, PH08300, PH19230, PH60896, PI63286, Ideas COBOLVUE-I-60: defects or other subjects. LE: storage location/init only.
Commit 103f04acf (branch t0129-rest-of-area-wider): docs/{,zh/,ja/}evidence.md, new subsection under #ibm-rest-of-area. No tests (docs only).
Tests that should pin it (owner T0110/PM): the existing refusal test of rest-of-area should name ANSI X3.23-1985 XVII-97 item (14) and Enterprise COBOL 6.4 LR SC27-8713-03 p.426; a NIST note that SQ107A/SQ218A-SQ223A info sections are informational (no PASS/FAIL).

## Notes for others
- PM / T0106: register in reference/README.md and SHA256SUMS (files in C:/Users/lhttjdr/Workspace/koopa-rs/reference/ibm/):
  - zos-2.1-dfsms-using-data-sets-sc23-6855-02.pdf 993497ee9cf415cba80e1fcc7aaed0b0abd1bf972075fc82bdb3a94e52da167f (https://publibfp.dhe.ibm.com/epubs/pdf/dgt3d402.pdf)
  - zos-2.1-dfsms-macro-instructions-for-data-sets-sc23-6852-01.pdf 1dde69c6aef458f65aa132fa64499bdb6c1df8bfc5f658b6f42c82190ee7f7ea (https://publibz.boulder.ibm.com/epubs/pdf/dgt3d501.pdf)
  - enterprise-cobol-6.1-language-reference-ja-sc43-3031-04.pdf 1d9d5325315a9c793388f6a04a4529dafe6512ea5351a223799fb194e27f5ebd (https://publibfp.dhe.ibm.com/epubs/pdf/c4330314.pdf)
  - enterprise-cobol-3.1-language-reference-ja-sc88-9117-00.pdf d92b1418259035a7010df182220a4c1fe5d242e0fa50a8c429b54d4d3f1e317f (https://publibfp.dhe.ibm.com/epubs/pdf/c8891170.pdf)
  - enterprise-cobol-6.4-performance-tuning-guide-sc27-9202-02.pdf 146c86298ec08f15a50878578727ed119a9926ff21ff9cfcb25ac003c8327bca (https://publibfp.dhe.ibm.com/epubs/pdf/igy6tg40.pdf)
  - support/apar-PI95094.html f37a12986bb29325e855d8670d400d1ff13d0081c5650f4d06ed13b964f9e401; support/apar-PH19230.html 0f8f96921f7431d5ed12f6ab9a62626cf3317a7b30a344596251cf8f93620722; support/apar-PH08300.html 37ee472245c92159be65a55c5387d9b3ea0648242a66a76717cf2e9fcb47ff21 (ibm.com/support/pages/node/3762813); support/apar-PH60896.html 87d01bb400e425d348727ff98073fe45daa9e7ac42395bfe4c6c7fe67143f9b4
- Tip for later Japanese IBM PDFs: pdftotext without poppler-data prints raw Adobe-Japan1 CIDs; mapping them through cmap-resources UniJIS-UTF16-H restores the text.
