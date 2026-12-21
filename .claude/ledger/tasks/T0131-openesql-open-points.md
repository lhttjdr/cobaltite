---
id: T0131
title: OpenESQL open points: WITH NO PROMPT, INIT vs DB, DIALECT NONE prefixes
owner: manual-researcher
priority: 1
size: M
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0131-openesql-open-points
branch: t0131-openesql-open-points
depends: []
claims: [docs/{,zh/,ja/}input.md "A database through ODBC" section, docs/{,zh/,ja/}evidence.md #openesql-odbc]
evidence: []
commits: []
updated: 2026-12-22 01:34
---

## Brief

User 2026-12-22: "未定义，不明确的，继续调查，扩大搜索范围，语种，从互联网搜索". Undefined or unclear points are investigated further before anything is refused or decided: wider sources, other languages (Japanese, Chinese, German, French, …), the internet (vendor sites, knowledge bases, APARs/technotes, Wayback, forums and mailing lists as leads that point to vendor documents). Vendor documents stay the evidence; forum posts only lead to them. Never run or probe IBM/MF/Fujitsu/Hitachi compilers; never read libcob source. Record every place searched and its answer in docs/evidence.md (en/zh/ja); download useful vendor pages into the main checkout's reference/ and list them under Notes for others (README/SHA256SUMS are registered by a later task). No EC2. Estimate: raw 2 h × research factor 0.18.

Open points from T0063 (tasks/T0063-openesql-odbc.md Log and Result; this worktree starts from its tip 4d72642b9): (1) what CONNECT ... WITH NO PROMPT does (only the syntax diagram is known); (2) the conflict between GUID-CFEF4211 and HRDBRHSQLO0G on INIT with DB; (3) the WHERECURRENT "Windows only" note hidden in an HTML comment of 11.0 GUID-DC52546D; (4) DIALECT missing from the iog1742952486558 option list; (5) under DIALECT=NONE only the NOPLAN prefix is supported (tko1742951800123): which prefixes exist and are refused. Search other Visual COBOL / Enterprise Developer versions (Japanese amc.rocketsoftware.co.jp, English docs.rocketsoftware.com, older Net Express/Server Express OpenESQL manuals in reference/micro-focus and the Wayback), release notes, knowledge base. Update input.md and evidence.md to what is found.

## Time

## Log

- 2026-12-22 01:34 pm: created and dispatched; worktree from 4d72642b9

## Result

## Notes for others
