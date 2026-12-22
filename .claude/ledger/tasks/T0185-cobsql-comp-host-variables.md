---
id: T0185
title: "COBSQL: what happens to COMP/COMP-4 host variables (COMP→COMP-5) — research, then refuse exactly those or implement"
owner: manual-researcher
priority: high
size: S
estimate_h: 0.5
actual_min: 8
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0185-cobsql-comp
branch: t0185-cobsql-comp
depends: []
claims: [docs/evidence.md section of its own, docs/{,zh/,ja/}compatibility.md #cobsql note]
evidence: [tasks/done/T0069-procobol-comp5-format.md Result: Pro*COBOL COMP5 option kept refused — only the Getting Started for Windows (10.2 A96113-04 2-2, 26 GUID-AFBB4EE2) describes it; YES converts COMP/COMP-4 "potential host variables" to COMP-5, undefined; tasks/T0163-cobsql-refusals-lint.md: COBSQL_NOT_YET kept because of "COMP->COMP-5"]
commits: [6eb4b755c]
updated: 2026-12-22
---

## Brief

T0163 kept the COBSQL_NOT_YET guard "until COMP→COMP-5 (T0069)", but T0069 is merged: it kept Pro*COBOL's COMP5 option refused. Find what the Micro Focus COBSQL pages (VC/ED all versions in reference/micro-focus, amc mirror; SE 4.0 cobsql pages) say about COMP/COMP-4/BINARY host variables under COBSQL with Oracle (COBSQLTYPE=ORACLE): is COMP5=YES passed or implied, are host variables converted, does the program see different bytes? Conclude: (a) programs without such host variables can run exactly → the guard can be narrowed to a refusal of COMP/COMP-4 host variables (with page), or (b) the conversion is described exactly → implement. Record search in docs/evidence.md. No EC2.

## Time
- 2026-12-22 11:40 → 11:48 (8 min) manual-researcher

## Log
- 2026-12-22 11:41 worktree ../koopa-rs-t0185-cobsql-comp, branch t0185-cobsql-comp from origin/main 78c913241.
- 2026-12-22 11:44 read local pages: fcx1742952535182, vue1742952535100 (ED 11/12), HRDBRHCSQL09 + GUID-180AA399 (VC 3.0), wsr1742952511382, znh1742952511316, qfm1742952511753, SE 4.0 SP2 dbcsql.htm, NX 3.0-5.0 / SE 2.0/5.1 dbcsql.htm, OC 4.1 fhorac.htm; Oracle GS Windows 10.2 A96113-04 2-2, PG 26ai G44201-03 F.1/F.1.2. No downloads.
- 2026-12-22 11:48 commit 6eb4b755c (compatibility.md #cobsql-comp-items, evidence.md #cobsql-comp-items, en/zh/ja). Docs only, no build; new IDs in compatibility.md are non-GUID/HR (manual_pages unaffected).

## Result
Conclusion (a): the guard COBSQL_NOT_YET can be narrowed. No page describes the conversion exactly (scope differs: WS COMP/COMP-4 fcx1742952535182; "all variables" SE 4.0 SP2 dbcsql.htm with contradictory default NOMAKESYN; all COMP/BINARY/COMP-4 with DECLARE_SECTION=NO wsr1742952511382; BINARY with comp5=yes znh1742952511316; "potential host variables" GS 10.2 A96113-04 2-2), but all limit it to USAGE COMP, COMP-4, BINARY. Converted items are machine order (PG 26ai F.1.2: MF big endian, Oracle little endian; COBSQL provides MAKESYN "COMP-5"="COMP" automatically, F.1). NOMAKESYN/KEEPCOMP leave COMP host variables incompatible with Oracle on x86 (wsr, vue) -> also refuse. (b) not possible.
Proposed implementation (new task, procobol-engineer; claims crates/cobaltite-semantics/src/options.rs, cobsql.rs, interp tests/cobsql.rs):
- Refuse a COBSQL program with any item of USAGE COMP, COMPUTATIONAL, COMP-4, BINARY (after reserved-word synonyms; any section, copybooks included) — cite fcx1742952535182, wsr1742952511382, znh1742952511316, PG 26ai F.1.2.
- Refuse byte use of SQLCA/ORACA/SQLDA (group reference, REDEFINES, ref-mod) since sqlca.cob etc. have COMP items (SE 4.0 SP2 dbcsql.htm); value reads of their fields run. SQLDA (method 4) under COBSQL: simplest refuse.
- Everything else runs as plain Pro*COBOL; COMP-5, COMP-X unchanged (no page converts them).
- Tests to pin: cobsql_comp_items_refused (COMP, COMP-4, BINARY, in WS, LS, copybook; names fcx1742952535182 wsr1742952511382 znh1742952511316); cobsql_without_binary_items_runs (COMP-5 + DISPLAY host vars run, same output as --sql oracle); cobsql_keepcomp_nomakesyn_still_refused (vue1742952535100, wsr1742952511382); cobsql_sqlca_bytes_refused (SE 4.0 SP2 dbcsql.htm); replace cobsql_programs_are_refused_yet; update COBSQL_NOT_YET text.
Open: which COMP5 value Pro*COBOL takes from pcbcfg.cfg is the plain Pro*COBOL open point (input.md comp5-and-format), not COBSQL.

## Notes for others
