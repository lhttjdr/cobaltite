---
id: T0107
title: "IBM: what the rest of the record area holds after READ (and after a READ of a shorter record) — research"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 1.5
actual_min: 16
progress: 100
started: 2026-12-22 00:13
finished: 2026-12-22 00:29
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0107-ibm-rest-of-area
branch: t0107-ibm-rest-of-area
depends: []
claims:
  - docs/{,zh/,ja/}evidence.md: a section of your own
  - docs/{,zh/,ja/}semantic-rules.md: the IBM rest-of-area paragraph, if a conclusion is found
evidence:
  - IBM Enterprise COBOL 6.4 Language Reference, "READ statement notes" (rest of the area undefined)
commits: [64995a67d]
updated: 2026-12-22 01:00
---

## Brief

User decision of 2026-12-22 (board decision 1, relayed by the other session): neither keep refusing nor let it go on yet; search further, also on the web, first. Context: docs/todo.md "The COBOL 85 test suite": 15 NIST programs (RL207A, RL209A, IX105A, IX121A, IX217A, RL106A, SQ107A, SQ218A–SQ224A; RL208A follows) are stopped because they use record bytes that the 6.4 Language Reference calls undefined (`run.files.rest-of-area = "undefined"` in crates/cobaltite-rules/rules/IBM-run.toml).

Find what IBM says about the rest of the record area after a READ, and after a READ of a record shorter than the area. Sources, in order: other Enterprise COBOL versions (Language Reference and Programming Guide, all of reference/ibm), older VS COBOL II and COBOL for MVS & VM manuals, IBM support pages and APARs, the Wayback Machine (per .claude/rules/evidence.md; never compare with an IBM compiler). Download what you find into reference/ (do NOT edit reference/README.md or SHA256SUMS: list the files under Notes for others; T0106 registers them).

Done: the search record in docs/evidence.md (en/zh/ja). If a source states what the bytes hold, write the conclusion with page IDs into semantic-rules.md (en/zh/ja) and, under Notes for others, the exact rule change for IBM-run.toml (`run.files.rest-of-area`) and which NIST programs it would let run — the PM then dispatches the implementation. If nothing is found, say so; the refusal stays and its message must name the search (the PM routes that change). Related, not this task: T0048. No EC2. Commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 00:13 → 00:29 manual-researcher (16 min)

## Log


- 2026-12-22 00:13 pm: created from the user's decision (relayed), dispatched

- 2026-12-22 00:14 manual-researcher: started; read brief, IBM-run.toml run.files, todo.md NIST paragraph
- 2026-12-22 00:16 manual-researcher: reference/ibm LRs 4.2–6.4, PGs 4.2/6.2/6.4, MG 6.4, COBOL/400, ILE 7.3 grepped: all "undefined" (6.4 LR pp. 426, 429; PG p. 10, p. 423; MG p. 204)
- 2026-12-22 00:19 manual-researcher: fetched OS/VS COBOL GC26-3857-3 (bitsavers): p. 148 "undefined"; Enterprise COBOL 3.2/3.4/4.1, COBOL for OS/390 & VM 2.2 (LR/PG/MG), COBOL for VSE/ESA (LR/PG) from IBM: all "undefined"
- 2026-12-22 00:22 manual-researcher: IBM Support: swg21515326 (READ INTO pads INTO item), swg21242182 (login only), APAR PH17873 (unrelated); Wayback 404/login/offline; VS COBOL II and COBOL for MVS & VM LR not obtainable
- 2026-12-22 00:25 manual-researcher: looked at RL207A/SQ218A sources (see Notes for others)
- 2026-12-22 00:28 manual-researcher: commit 64995a67d docs/{,zh/,ja/}evidence.md section ibm-rest-of-area; progress 100 (all brief steps: search done, record written, conclusion = nothing found)

- 2026-12-22 00:47 pm: nothing found; refusal stays. Docs-only commit 64995a67d checked by the PM (search record only, no rule change); ready-to-merge. Follow-ups: refusal message + todo/compatibility links → T0110; RL207A false positive → T0110; INFO tests → user.

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result
Conclusion: no IBM source says what the rest of the record area holds after a READ of a shorter record. Every manual that speaks calls it undefined: OS/VS COBOL GC26-3857-3 (1983) p. 148, COBOL for VSE/ESA SC26-8073-02 p. 295, COBOL for OS/390 & VM 2.2 SC26-9046-04 p. 344, Enterprise COBOL 3.2/3.4/4.1/4.2/5.2/6.1/6.2/6.3/6.4 (6.4 SC27-8713-03 pp. 426, 429), PG 6.4 "VLR" p. 423 and p. 10 ("storage undefined"), MG 6.4 p. 204 (quotes the 1985 standard). `run.files.rest-of-area = "undefined"` stays; semantic-rules.md not changed (no new rule).
Commit 64995a67d (branch t0107-ibm-rest-of-area): docs/{,zh/,ja/}evidence.md, section `#ibm-rest-of-area`, with the full search record. No code, no tests run (docs only; no page IDs in compatibility docs touched, manual_pages not affected).

## Notes for others
- PM / T0106: downloads to register in reference/README.md and SHA256SUMS (all in C:/Users/lhttjdr/Workspace/koopa-rs/reference/ibm/):
  - os-vs-cobol-2.4-reference-gc26-3857-3.pdf f2f88e9c5ccfbc8c2c402e27c5ffb9759e235cabc8af73526803704964ee2f1d (bitsavers pdf/ibm/370/OS_VS/cobol/GC26-3857-3_IBM_VS_COBOL_for_OS_VS_Rel_2.4_Aug83.pdf)
  - enterprise-cobol-3.2-language-reference.pdf e8ca816bfc03c63edb837878652102bd9bfcb82e1af5b445a17a83528d2f70eb (publibfp igy3lr10.pdf, SC27-1408-01)
  - enterprise-cobol-3.4-language-reference.pdf d1729c2fc7db7de524d86e8edc964672a7d0f46dc84d25b2166ba134d45b081c (igy3lr30.pdf, SC27-1408-03)
  - enterprise-cobol-4.1-language-reference.pdf 0ebde82ae266000595f3244777a326d65168e2fdd05147416258e0008a5778c6 (igy3lr40.pdf, SC23-8528-00)
  - cobol-vse-esa-1.1-language-reference-sc26-8073-02.pdf 3347d9f266cdd9a8e1c4a02c885f2bcd55b6dc0992f03c1d7ace5ad56f87fa73 (public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268073.pdf)
  - cobol-vse-esa-1.1-programming-guide-sc26-8072-02.pdf 5799f783d10ce1d0815f0686f8a1923a66a54e81c62a0f39723705ca38907da7 (…/sc268072.pdf)
  - cobol-os390-vm-2.2-language-reference-sc26-9046-04.pdf 594592b5ca09936d2d384c7dcde1347b29db9107a6656937a6cb60a5aab23cd9 (igylr205.pdf)
  - cobol-os390-vm-2.2-programming-guide-sc26-9049-05.pdf 7fbb59a7f9dda6803695bf85731ec1158182055d59e6483590d5dc9f2f1698ee (igypg205.pdf)
  - cobol-os390-vm-2.2-migration-guide-sc28-1939-02.pdf ce710db82bbbff408f3d245852420ba34022372a8af263b4e36fa68b985a2770 (igymg202.pdf)
  - support/node-swg21515326.html 1e6b8c171b9072f2f71382714bb998e616cdcb8733f2a1bfc58d936d47860d9f; support/node-swg21242182.html 7df5403c8f472512283d846db10b2cad4dcfc3000dec6666ab529f8405a8018e; support/apar-PH17873.html a7001f85bc64b0b2543b74c5fc608756f10d9c67381951944ff75f7d99695ef4
  - README's "Looked for and not found: IBM Enterprise COBOL 3.x, 4.1" is now outdated (3.2, 3.4, 4.1 LRs found).
- PM: the refusal message and docs/todo.md (NIST paragraph) / docs/compatibility.md (rest-of-area paragraph, line ~1487) should link docs/evidence.md#ibm-rest-of-area; not my claims.
- PM (implementation precision, not research): RL207A stops at `MOVE RL-FD1R1-F-G-140 TO FILE-RECORD-INFO-P1-120 (1)` (140 → 120, group move). By 6.4 LR "Group moves" p. 405 and the alphanumeric MOVE rule p. 403 ("excess characters on the right are truncated after the receiving item is filled"), bytes 121–140 never reach the result, and its REWRITE writes WRK-SIZE = 120 bytes (RECORD clause format 3, p. 188). So that stop is a false positive of the use check (the whole sending item counted as used), which also blocks RL208A. Worth a check of crates/cobaltite-ir/src/undefined.rs `uses` for truncating moves. RL209A, IX105A, IX121A, IX217A, RL106A, SQ224A not examined.
- PM: SQ107A and SQ218A–SQ223A read bytes 121+ of short records in NIST INFO tests ("THIS SECTION CHECKS IF THE ENTIRE RECORD AREA IS WRITTEN …", outcome "NO DEFINITE CONCLUSION POSSIBLE"): those genuinely use undefined bytes; whether informational tests may be skipped/accepted is a user decision.
