---
id: T0322
title: "Research: GEN-SQLCA with the program's own SQLCODE/SQLSTATE (STDSQL(YES) semantics)"
owner: manual-researcher
priority: medium
size: S
estimate_h: 0.8
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0322-stdsql-research
branch: t0322-stdsql-research
depends: []
claims: [docs/evidence.md, docs/zh/evidence.md, docs/ja/evidence.md, docs/input.md, docs/zh/input.md, docs/ja/input.md, reference/ (new IBM Db2 pages, README row, SHA256SUMS)]
evidence: [GUID-F3AFCCF2, BKDBDBESQLS015, COBES0003, HRDBRHESQL15]
updated: 2026-12-23 12:12
commits: [b85c7c659]
finished: 2026-12-23 12:12
---

## Brief

T0237 implemented OpenESQL GEN-SQLCA but refuses it when the program declares its own SQLCODE or SQLSTATE. Review found the search before that refusal incomplete (evidence.md section openesql-gen-sqlca).

- GUID-F3AFCCF2 says the behaviour is "equivalent to STDSQL(YES) on mainframe DB2 z/OS". Find IBM Db2 for z/OS precompiler option STDSQL(YES) (Db2 12/13 docs on ibm.com), download the pages to `reference/` with README row and SHA256SUMS line.
- BKDBDBESQLS015 (MF) already describes copying values into the program's own items of the same name.
- Answer: with GEN-SQLCA and a program-declared 01 SQLCODE / 01 SQLSTATE, what happens (the generated SQLCA is updated, and the program's own items receive copies? when? picture/usage required?). Also: does MF say anything about other SQLCA field names declared by the program?
- Record in docs/evidence.md (en/zh/ja). Do NOT change code. Update the refusal text in input.md only if the conclusion changes it; otherwise put the conclusion in evidence.md and say in Result whether implementation is warranted.
- Worktree from branch t0237-gen-sqlca. Commit with the trailer. No downstream wording.

## Time

- 2026-12-23 11:53 → 12:12 manual-researcher (19 min)

## Log

- 2026-12-23 pm: created from the T0237 review (point 1).
- 2026-12-23 11:55 manual-researcher: started; merged t0237-gen-sqlca (a10170413, fast-forward) as asked.
- 2026-12-23 12:05 manual-researcher: ibm.com/docs 403 to curl (API and PDF), Wayback offline; found Db2 12 SQL Reference SC27-8859-02 and APSG SC27-8845-02 (2017) on publib.boulder.ibm.com (dsnsqp02, dsnapp02); copied to reference/ibm/. STDSQL(YES): SQL Ref "SQL standard language" p.334-335; APSG COBOL SQLCA topic p.323-324, Table 141 p.928. MF: NE 3.0 dbesql/dbedb2, SE 4.0 SP2 dbesql.htm same copy sentence. progress 50 (search done; docs left).
- 2026-12-23 12:12 manual-researcher: committed b85c7c659 (evidence.md en/zh/ja, input.md en/zh/ja refusal text, reference README row + 2 SHA256SUMS lines). No cargo run (docs only; new IDs are not page-ID forms the manual_pages test scans). progress 100 (all brief steps done).

## Result

Commit b85c7c659 in t0322-stdsql-research (on top of t0237-gen-sqlca a10170413).

Conclusion: implementing the copy is warranted.
- With GEN-SQLCA and a program-declared 01/77 SQLCODE (SQLSTATE), the name means the program's item; the generated SQLCA keeps its field under another name (Db2: SQLCADE/SQLSTAT), and after each EXEC SQL statement its value is copied into the item. Db2 12 SQL Reference SC27-8859-02 (2017) "SQL standard language" p.334-335 (db2z_sqlstandardlanguage); APSG SC27-8845-02 (2017) COBOL SQLCA topic p.323-324 (db2z_definesqlcommunicationcobol), p.195, Table 141 p.928; GUID-F3AFCCF2; BKDBDBESQLS015; NE 3.0 dbesql.htm/dbedb2.htm and SE 4.0 SP2 dbesql.htm (same copy sentence).
- The undeclared one of the two is defined by the generated SQLCA (GUID-F3AFCCF2; MF wins over Db2 here). Other SQLCA fields as with INCLUDE SQLCA.
- Picture/usage: MF silent; take Db2: SQLCODE PIC S9(9) BINARY/COMP/COMP-4/COMP-5, SQLSTATE PIC X(5), not in a group; others refused. No DECLARE SECTION needed (MF: need not be host variables).
- Still refused: own SQLCA; INCLUDE SQLCA with GEN-SQLCA (Db2 ignores with warning, MF silent, COBES0003); other SQLCA names declared by the program; references to SQLCADE/SQLSTAT.

Tests to pin it when implemented (name the pages): gen_sqlca_own_sqlcode_copied_after_each_statement (BKDBDBESQLS015, GUID-F3AFCCF2, db2z_sqlstandardlanguage), gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca (GUID-F3AFCCF2), gen_sqlca_own_sqlcode_picture_refused (db2z_definesqlcommunicationcobol), keep gen_sqlca_of_open_esql_guid_f3afccf2 refusals for SQLCA / INCLUDE SQLCA / other names.

Docs: docs/{,zh/,ja/}evidence.md#openesql-gen-sqlca, docs/{,zh/,ja/}input.md (refusal now "not yet implemented" with its meaning). compatibility.md unchanged (no support change; Db2 is evidence only). Tests: none run (docs only, no builds). PDFs in main checkout reference/ibm/ (gitignored).

## Notes for others
- 2026-12-23 12:01 pm: note: T0237 tip is now a10170413 (adds an INCLUDE SQLCA line to evidence.md/input.md); merge it into your branch before committing to avoid a conflict.
- 2026-12-23 12:13 pm: b85c7c659 verified (trailer, clean, no disallowed wording, docs+README+SHA256SUMS; PDFs in main reference/ibm, gitignored as usual). ready-to-merge, batch 224 (contains T0237 a10170413). Implementation -> T0325.
- 2026-12-23 12:29 pm: merged in batch 224 (main c981ab820, 2990/0).
