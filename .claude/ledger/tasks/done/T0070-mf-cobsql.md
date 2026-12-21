---
id: T0070
title: "Micro Focus COBSQL: outside precompilers (Pro*COBOL) run by the compiler"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 1
actual_min: 19
progress: 100
started: 2026-12-21 23:51
finished: 2026-12-22 00:17
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0070-mf-cobsql
branch: t0070-mf-cobsql
depends: []
claims:
  - docs/evidence.md
  - docs/compatibility.md
evidence:
  - "Enterprise Developer 10.0 (ja) has COBSQL pages: reference/micro-focus/enterprise-developer-10.0-ja/BKDBDBCSQLU006.html, GUID-180AA399-2A42-4B41-AC8F-F84F97285AF5.html; (en) dbj1743377586009.html"
  - "Enterprise Developer 10.0 (en), CSQL message pages in reference/micro-focus/enterprise-developer-10.0-en: ack1743377768857 (CSQL-F-025), bcj1743377769657 (CSQL-F-042), bnj1743377769372 (CSQL-I-038)"
  - "crates/cobaltite-rules/src/options.rs:3479: PREPROCESS\"cobsql\" only in a window1 test"
commits: [860500653, 029442b7f]
updated: 2026-12-22 01:00
---

## Brief

Micro Focus can run an outside precompiler (Oracle Pro*COBOL, others) during compilation through the COBSQL directive, so a Micro Focus program of Oracle may carry it in $SET lines instead of being precompiled apart. Cobaltite does not handle it: the precompiler is chosen only by --sql / sql = (docs/compatibility.md "Precompilers", around lines 198 and 309) or the MF directive SQL (OpenESQL).
Find in the Micro Focus manuals (Visual COBOL / Enterprise Developer, all versions in reference/micro-focus, then amc.rocketsoftware.co.jp; old Server Express/Net Express pages too): which precompilers COBSQL runs, its directive options (and how options reach Pro*COBOL), how it relates to PREPROCESS"cobsql", and what the run-time side needs. Then propose how COBSQL with Pro*COBOL maps to sql = "oracle" (and Pro*COBOL options), so that such a program runs without other options; what stays refused.
Done: conclusion with page IDs in docs/compatibility.md (Micro Focus directives) and docs/input.md as fits (en/zh/ja), search record in docs/evidence.md, proposal to the PM; then the todo.md paragraph on COBSQL moves into the docs.

### PM additions (2026-12-21 23:50)

Claims are shared with the other research tasks running now (T0063, T0066, T0069, T0070): in each claimed doc write only a section or table row of your own, in en/zh/ja, and do not reflow others; the merge keeps all. A separate session will add a link line for a new docs/precompilers.md to input.md and compatibility.md: leave such a line alone. Estimate re-sized by the PM to the new research bounds (estimates.md). No EC2. Commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; if a doc cites page IDs in compatibility.md, say so under Notes for others (manual_pages runs at merge). Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 00:09 → 2026-12-22 00:14 reviewer (5 min, review)
- 2026-12-21 23:51 → 2026-12-22 00:07 manual-researcher (16 min)
- 2026-12-22 00:14 → 00:17 manual-researcher (3 min)

## Log

- 2026-12-21 23:47 PM: entered on the user's request of 2026-12-21 (relation of precompiler, compiler, database and dialect)

- 2026-12-21 23:50 pm: dispatched by the PM (handed over by the other session)
- 2026-12-21 23:51 manual-researcher: started; reading reference/micro-focus for COBSQL

- 2026-12-21 23:59 manual-researcher: evidence found: VC 8.0/12.0 en PREPROCESS(cobsql) (GUID-70F1CBD6 / qfm1742952511753), COBSQLTYPE (HRDBRHCSQL02 / pbg1742952534367), options list (HRDBRHCSQL01 / vso1742952352784), ED 2.3 ja BKDBDBCSQL chapter, VC 12.0 known issues qzy1742952329320, Oracle Pro*COBOL 26 Developer's Guide F.1.4 (G44201-03) and Getting Started 9.2 A96113-04 2-4; 13 VC 12.0 pages saved to reference (SHA256SUMS, sources.tsv). progress 60 (research steps 3/5: manuals read; docs, evidence, proposal left)
- 2026-12-22 00:06 manual-researcher: docs written (compatibility.md #cobsql-of-micro-focus en/zh/ja, evidence.md #mf-cobsql en/zh/ja, todo.md plan, reference README row + SHA256SUMS); committed 860500653; progress 100 (5/5 steps of the brief: manuals, conclusion, evidence, proposal, todo)
- 2026-12-22 00:07 manual-researcher: state review
- 2026-12-22 00:14 reviewer: verdict: facts approved (they match the pages; 13 hashes verified); approve the plan only after 4 fixes listed under Notes for others (SOURCEFORMAT TERMINAL, END/END-COBSQL terminators, CSTOP needs a rollback test in every backend, COMP-5 open points); sources.tsv hash now stale because another session appended to it
- 2026-12-22 00:17 manual-researcher: review fixes in 029442b7f (en/zh/ja): TERMINAL; END-COBSQL/END markers, missing ENDP, short names, last COBSQLTYPE counts (CSQL-I-003 only for a wrong value); CSTOP planned as refused until every path (ODPI-C, JDBC, description) is tested to roll back; COMP->COMP-5 open points (DECLARE_SECTION, MODE=ANSI, BINARY, F.1 vs fcx); `*>` comments; softened intro. Planned tests with pages in docs/todo.md. sources.tsv SHA line left stale for T0106.

- 2026-12-22 00:47 pm: review fixes 029442b7f checked; plan in todo.md approved by the PM (implementation task to be created); ready-to-merge.

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result

Commits 860500653, 029442b7f (review fixes) in t0070-mf-cobsql (docs only; no code, no tests run: none touched; manual_pages not run, the new paragraphs cite only Rocket IDs such as qfm1742952511753, which its ID matcher does not take).

Conclusion: PREPROCESS(cobsql)/P(cobsql) runs Pro*COBOL (COBSQLTYPE ORACLE|ORACLE8, default ORACLE8; a wrong or missing value also means Oracle, CSQL-I-003) or Sybase/Informix (SYBASE, INFORMIX-NEW). Syntax: COBSQL options END-C Pro*COBOL options ENDP compiler directives (VC 12.0 qfm1742952511753; Pro*COBOL 26ai G44201-03 F.1.4). Set in $SET on line 1, command line, cobol.dir, or cobsql.dir (vpw1742952351254). Default turns WS COMP/COMP-4 into COMP-5 (MAKESYN fcx1742952535182, KEEPCOMP vue1742952535100). Not for OO or nested programs (qzy1742952329320), SOURCEFORMAT other than FIXED (Pro*COBOL also VARIABLE/TERMINAL, CSQL-F-047 zak1742952538582), .NET/JVM (npw1742952538665). Run time: csqlsupp for CSTART/CSTOP only (zir1742952510930).

Proposal (in docs/todo.md): COBSQLTYPE not SYBASE/INFORMIX-NEW → sql = "oracle"; END-C..ENDP → --precompiler-option table; listing/debug options do nothing; CSTOP nothing if abnormal end rolls back (Pro*COBOL 26ai 3.5); XAID refused; COMP→COMP-5 after T0069; refuse OO, nested, other formats, Pro*COBOL 8 rejected items, == in $SET; cobsql.dir read or refuse.

Tests to pin when implemented (each names its page): cobsql_type_chooses_oracle (pbg1742952534367, xqe1742952536056); cobsql_sybase_informix_refused (pbg1742952534367); cobsql_options_reach_pro_cobol (qfm1742952511753); cobsql_options_which_do_nothing (vso1742952352784, ysj1742952534248); cobsql_comp_to_comp5 (fcx1742952535182, vue1742952535100); cobsql_refuses_oo_nested_free (qzy1742952329320, zak1742952538582); cobsql_set_on_first_line (vpw1742952351254).

Open: order of $SET Pro*COBOL options vs project/command line; == in $SET; COMP5 dependency (T0069); nested contradiction (qzy vs wsr1742952511382).

## Notes for others
- 2026-12-22 00:07 manual-researcher → PM: commit 860500653 edits docs/todo.md (COBSQL paragraph only) and reference/README.md + reference/SHA256SUMS, outside the claims; no running task claims those parts. compatibility.md cites only Rocket IDs (no HR/BK/GUID), so manual_pages should stay green; run it at merge anyway. The 13 new pages are in the main checkout's reference/micro-focus/visual-cobol-12.0-en/ (gitignored; sources.tsv appended).
- 2026-12-22 00:14 reviewer → PM (review of 860500653; no build, no doc edits):
  - Checked: the 13 page hashes in SHA256SUMS match the files in the main checkout reference/micro-focus/visual-cobol-12.0-en/; every cited ID exists (oxs1742952535268 only in enterprise-developer-12.0-en, as the doc says). Each fact bullet matches its page. zh/ja match en; CJK spacing is right. No version-table change needed (still refused; options.rs:1343 refuses all but WINDOW1/PREXML). Merges cleanly with 94f6ee4ba (T0100) and merge-188 (git merge-tree, no conflicts).
  - Bug (merge hazard): reference/micro-focus/visual-cobol-12.0-en/sources.tsv was appended by another session at 00:03 (26 lines from lnp1742952472170 on, 629 lines now). The SHA256SUMS line of 860500653 (a14584a1…) matches only the first 603 lines, so `sha256sum -c` now FAILS for sources.tsv. The session that added those lines (probably T0063) must update the same SHA256SUMS line: at the merge, recompute it; do not keep either side.
  - Plan fix 1 (todo.md): it refuses "a SOURCEFORMAT other than FIXED or VARIABLE", but zak1742952538582 and mwm1742952510851 also allow TERMINAL with Pro*COBOL. Add TERMINAL, or give the reason for refusing it. (The PM brief's "SOURCEFORMAT FIXED only" is also wrong for Pro*COBOL.)
  - Plan fix 2: the COBSQL terminator is END-COBSQL | END-C | END (qfm1742952511753, vso1742952352784, vpw1742952351254). The doc syntax and the plan name only END-C. Also from qfm: a missing ENDP means everything after it goes to COBSQL (Oracle's own example `P(COBSQL) CSQLT=ORA8 ENDP` has no END-C). Also the short names CST, CSP, DEB, DIS, CSQLT, and "the last COBSQLTYPE directive" counts (xqe1742952536056). Each needs a test.
  - Plan fix 3, "CSTOP does nothing if a run rolls back on abnormal end": for a real Oracle server this is backed by Pro*COBOL 26ai G44201-03 3.5 and 3.9 (Oracle rolls back when the program fails, or ends without COMMIT/ROLLBACK ... RELEASE), and kzt1742952534548 says CSTOP loads a module that rolls back on abnormal end. But it is a claim about Cobaltite's runtime: it holds only if each backend (Rust ODPI-C, Java JDBC, description-file mock) really rolls back on abnormal end. Doubt: the Oracle JDBC driver's close() with autocommit off may commit, so check that. Keep CSTOP refused until a test pins rollback on abnormal end in every backend, or implement CSTOP as an explicit rollback.
  - Plan fix 4, COMP to COMP-5: deferring it to T0069 is right, but the open list misses what the pages say: wsr1742952511382 (with DECLARE_SECTION=NO, the default, Oracle converts all COMP/BINARY/COMP-4; DECLARE_SECTION=YES or MODE=ANSI limit it); znh1742952511316 (BINARY is converted too with comp5=yes); Oracle G44201-03 F.1 says that with COBSQL "the MAKESYN directive is provided automatically", which seems to conflict with fcx1742952535182 (with neither MAKESYN nor NOMAKESYN, all COMP of Working-Storage is converted). Add these to evidence.md "What they leave open" and keep the conversion refused.
  - Doubts (minor): en says a missing COBSQLTYPE gives CSQL-I-003, but xqe says the message appears only if the last COBSQLTYPE "has an incorrect value" (a missing one means the default ORACLE8, with no message). wsr says Pro*COBOL 8 takes only ANSI comments in the Data Division (no `*>`); the plan does not list this. "The manuals tell enough to run such a program" is a bit strong while COMP to COMP-5 is open. The open points ($SET order, `==` in $SET, the nested contradiction, COMP5) stay refused or open in the plan; nothing is guessed.
