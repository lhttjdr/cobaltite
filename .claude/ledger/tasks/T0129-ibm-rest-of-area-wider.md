---
id: T0129
title: IBM rest of the record area after a short READ: wider search (languages, DFSMS, internet)
owner: manual-researcher
priority: 1
size: M
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0129-rest-of-area-wider
branch: t0129-rest-of-area-wider
depends: []
claims: [docs/{,zh/,ja/}evidence.md #ibm-rest-of-area (append a wider-search part)]
evidence: []
commits: []
updated: 2026-12-22 01:39
---

## Brief

User 2026-12-22: "未定义，不明确的，继续调查，扩大搜索范围，语种，从互联网搜索". Undefined or unclear points are investigated further before anything is refused or decided: wider sources, other languages (Japanese, Chinese, German, French, …), the internet (vendor sites, knowledge bases, APARs/technotes, Wayback, forums and mailing lists as leads that point to vendor documents). Vendor documents stay the evidence; forum posts only lead to them. Never run or probe IBM/MF/Fujitsu/Hitachi compilers; never read libcob source. Record every place searched and its answer in docs/evidence.md (en/zh/ja); download useful vendor pages into the main checkout's reference/ and list them under Notes for others (README/SHA256SUMS are registered by a later task). No EC2. Estimate: raw 2 h × research factor 0.18.

Question: what the record area holds beyond a shorter record after READ, for IBM (NIST SQ107A, SQ218A–SQ224A, RL207A, RL209A, IX105A, IX121A, IX217A, RL106A; docs/todo.md ~595). T0107 searched the English IBM COBOL manuals (all say undefined; tasks/done/T0107-ibm-rest-of-area-research.md, evidence.md#ibm-rest-of-area) — do not repeat that. New directions: z/OS DFSMS (Using Data Sets, Macro Instructions for Data Sets: QSAM GET move/locate mode, what the buffer/work area holds for variable and short records; VSAM); Enterprise COBOL Programming Guide sections on QSAM/VSAM buffers and the RECORD area, APARs and technotes; Language Environment; Japanese, German, French and Chinese editions of IBM manuals (ibm.com/docs/ja etc.); IBM-MAIN archives and other forums as leads; what the NIST CCVS85 documentation or the programs' own comments expect; ISO/IEC 1989:1985/2002/2014 wording. T0110 runs in parallel on the refusal message and RL207A in code: do not touch code. Conclusion: either a vendor document that defines the bytes (then name it and how), or a complete record that none does.

## Time
- 2026-12-22 01:39 → (open) manual-researcher

## Log

- 2026-12-22 01:34 pm: created and dispatched; worktree from main
- 2026-12-22 01:39 manual-researcher: started; reading T0107 result and evidence.md#ibm-rest-of-area

## Result

## Notes for others
