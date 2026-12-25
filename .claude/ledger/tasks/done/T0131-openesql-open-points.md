---
id: T0131
title: OpenESQL open points: WITH NO PROMPT, INIT vs DB, DIALECT NONE prefixes
owner: manual-researcher
priority: 1
size: M
estimate_h: 0.4
actual_min: 46
progress: 100
state: merged
worktree: ../koopa-rs-t0131-openesql-open-points
branch: t0131-openesql-open-points
depends: []
claims: [docs/{,zh/,ja/}input.md "A database through ODBC" section, docs/{,zh/,ja/}evidence.md #openesql-odbc]
evidence: [Net Express 3.0 dbesql.htm 7.4, Server Express 2.0-4.0 dbembe.htm, ibk1742952485065, njx1742952484881, hff1742952527287 (visualcoboleclux_ug_120), rtw1742951807493, aod1742952786018, rme1742952214503, omn1742951800388, pul1742952785439, yke1742951800539, tko1742951800123, ogr1742952786371, qqt1742952490982]
commits: [0187b14a8, eb75cf640]
finished: 2026-12-22 02:37
updated: 2026-12-22 02:37
---

## Brief

User 2026-12-22: "未定义，不明确的，继续调查，扩大搜索范围，语种，从互联网搜索". Undefined or unclear points are investigated further before anything is refused or decided: wider sources, other languages (Japanese, Chinese, German, French, …), the internet (vendor sites, knowledge bases, APARs/technotes, Wayback, forums and mailing lists as leads that point to vendor documents). Vendor documents stay the evidence; forum posts only lead to them. Never run or probe IBM/MF/Fujitsu/Hitachi compilers; never read libcob source. Record every place searched and its answer in docs/evidence.md (en/zh/ja); download useful vendor pages into the main checkout's reference/ and list them under Notes for others (README/SHA256SUMS are registered by a later task). No EC2. Estimate: raw 2 h × research factor 0.18.

Open points from T0063 (tasks/T0063-openesql-odbc.md Log and Result; this worktree starts from its tip 4d72642b9): (1) what CONNECT ... WITH NO PROMPT does (only the syntax diagram is known); (2) the conflict between GUID-CFEF4211 and HRDBRHSQLO0G on INIT with DB; (3) the WHERECURRENT "Windows only" note hidden in an HTML comment of 11.0 GUID-DC52546D; (4) DIALECT missing from the iog1742952486558 option list; (5) under DIALECT=NONE only the NOPLAN prefix is supported (tko1742951800123): which prefixes exist and are refused. Search other Visual COBOL / Enterprise Developer versions (Japanese amc.rocketsoftware.co.jp, English docs.rocketsoftware.com, older Net Express/Server Express OpenESQL manuals in reference/micro-focus and the Wayback), release notes, knowledge base. Update input.md and evidence.md to what is found.

## Time

- 2026-12-22 02:11 → 02:21 reviewer (10 min)
- 2026-12-22 02:22 → 02:37 manual-researcher (15 min)

- 2026-12-22 02:44 → 02:52 reviewer (8 min, re-review)

## Log

- 2026-12-22 01:34 pm: created and dispatched; worktree from 4d72642b9

- 2026-12-22 02:02 manual-researcher: (1) NO PROMPT: no page in any version (SE 5.1 rhesql07, VC 3.0-12.0, NE 3.0-5.1, Rocket docs search API, web, community thread 2012) describes it; NE 4.0-5.1 dbesql: WITH PROMPT "not available on UNIX". (2) INIT vs DB resolved: NE 3.0 dbesql 7.4 "connect ... to the data source specified in the DB option"; INIT has no value (ibk1742952485065); DB = ODBC DSN (njx1742952484881, rhsqlo0g). progress 40% (2 of 5 points)

- 2026-12-22 02:10 manual-researcher: (1) more: SE 2.0-4.0 dbembe "The WITH PROMPT option has no effect in a UNIX environment". (3) WHERECURRENT Windows-only: visible in VC/ED 4.0 ja, commented 5.0-11.0 ja, absent from en 5.0-12.0 and ja 9.0; page is in the Linux/UNIX bundle visualcoboleclux_ug_120 (fetched to reference/micro-focus/visual-cobol-12.0-eclux-en). (4) DIALECT: iog is the shared list; DIALECT only under ED HCOSS/HCOPG lists (rtw, aod); VC 12.0 tocs (VS, Eclipse UNIX) have none; rme1742952214503 "Enterprise Developer also provides tooling". (5) yke1742951800539: [MAINFRAME]/[NODIALECT] "cause compilation errors when DIALECT is set to NONE"; [NOPLAN] allowed (omn1742951800388). Wayback offline 2026-12-22. progress 70% (research done; docs left)

- 2026-12-22 02:10 manual-researcher: docs en/zh/ja input.md + evidence.md, commit 0187b14a8; state review. progress 100% (5 of 5 points answered, docs done)

- 2026-12-22 02:37 manual-researcher: rework of review 02:21 / pm 02:40: (a) range fixed, (b)(c)(f) reworded as decisions with search recorded, (e) INIT=S/X covered (pev1742952501134); commit eb75cf640; state review. progress 100% (5 of 5 fix items)

- 2026-12-22 02:11 pm: 0187b14a8; sent to review; page registration given to T0104. Tests listed in Result go to the OpenESQL implementation task

- 2026-12-22 02:21 reviewer: verdict on 0187b14a8 — all 5 conclusions match the saved pages (bcj, SE 2.0/2.0.11/2.2/4.0 dbembe, NE 3.0 dbesql 7.4, ibk, njx, nbj, hff in visualcoboleclux_ug_120 toc, rtw/aod/iog/rme, omn/tko/yke/pul/ogr/qqt; GUID-DC52546D shown 4.0 ja, commented 5.0-11.0 ja except 9.0, absent en). zh/ja agree with en; CJK spacing clean. No confirmed bug beyond: (a) NE 4.0 dbesql lists WITH PROMPT as unsupported with OCI WITHOUT "(not available on UNIX)" (only 5.0, 5.0 WS3, 5.1 WP1 have it): input.md and evidence.md en/zh/ja say "Net Express 4.0 to 5.1 WP1" for the quote. Doubts: (b) input.md states "A form without WITH PROMPT does not prompt" and NO PROMPT = form without clause as fact; bcj only says WITH PROMPT causes prompting, and the explicit NO keyword hints the default may differ (ODBC SQL_DRIVER_COMPLETE); word it as Cobaltite decision/inference. (c) [NOPLAN] taken without product scope, though doc itself finds no VC page has NOPLAN or DIALECT and omn/pul say prefixes "must be used in conjunction with the DIALECT compiler directive option"; also omn says NOPLAN "treats the statement as dynamic SQL at run time", omitted from the "does not change what the statement does" bullet. (d) PG refusal keyed on TARGETDB only, not on kind=postgresql without TARGETDB. (e) ibk Comments name INIT=S and INIT=X, not covered by "values are INIT, INIT=PROT, INIT=P". (f) WITH PROMPT rationale "platform, which Cobaltite does not know" reads oddly. Verdict: approve after fixing (a); (b)-(f) for the author/PM.

- 2026-12-22 02:52 reviewer: re-review of eb75cf640 — approve. Checked: OCI WITH PROMPT note range (NE 4.0 list without the parenthesis; NE 5.0/5.0 WS3/5.1 WP1/6.0, SE 2.0/2.0.11/2.2/4.0 SP2/5.0/5.1 WP2 with it; SE 4.0 SP2 classic ja in SJIS has it; NE 3.0/3.1 no list) all match; NO PROMPT and [NOPLAN] now worded as Cobaltite decisions with omn dynamic-SQL sentence and ED scope; INIT=S/X = Db2 INIT[={[PROT|P] | S | X}] in pev1742952501134 (VC 11.0/12.0), absent from OpenESQL syntax, refused; NE 3.0 connect.app quote exact; new WITH PROMPT reason fits the pages. zh/ja same 14+9 added lines, same content, CJK spacing clean. Open (not a doc defect): the remaining open point is that kind=postgresql without TARGETDB is not given as a reason to refuse [NOPLAN].

## Result

Rework eb75cf640 (2026-12-22 02:37, docs only, en/zh/ja input.md + evidence.md): (a) OCI "(not available on UNIX)" range = NE 5.0, 5.0 WS3, 5.1 WP1, 6.0 and SE 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 SP2, 5.0, 5.1 WP2 dbesql.htm; NE 4.0 has the item without the note. (b) NO PROMPT = no clause, neither prompts: worded as Cobaltite decision; further search (grep NO PROMPT/NOPROMPT, NE 3.0/3.1 connect.app sample, search API, web, OpenESQL Assistant HCOMDBSASSS022) in evidence.md, nothing settles it. (c) prefixes scoped to Enterprise Developer (omn/pul Dependencies "must be used in conjunction with the DIALECT compiler directive option"; no VC page has NOPLAN or DIALECT; tko/yke speak of NONE itself and win for NOPLAN); omn "treats the statement as dynamic SQL at run time" quoted; "does not change what the statement does" replaced by a stated Cobaltite decision. (e) INIT=S/INIT=X = values of the Db2 preprocessor INIT (pev1742952501134: INIT[={[PROT|P] | S | X}], shared/exclusive); OpenESQL INIT syntax never has them (ibk, HRDBRHSQLO0P 3.0-11.0, SE 4.0 SP2 dbesql, SE 5.1 rhsqlo0p) -> refused. (f) WITH PROMPT refusal reason: manuals leave the effect to the platform (Windows dialog, "no effect" SE 2.0-4.0 UNIX, silent SE 5.1 / VC 12.0 Linux book); Cobaltite does not pick one. (d) untouched. No new page IDs in compatibility*.md, so manual_pages not affected; no EC2. Extra test to pin: INIT=S and INIT=X refused (pev1742952501134, ibk1742952485065).

Commit 0187b14a8 (branch t0131-openesql-open-points, on T0063 tip 4d72642b9): docs/{,zh/,ja/}input.md "A database through ODBC", docs/{,zh/,ja/}evidence.md #openesql-odbc new subsection "Searched again". Docs only; no tests run (no EC2; page IDs are in input/evidence, not compatibility*.md).

Conclusions:
1. WITH NO PROMPT: no page in any version describes it (syntax only). Taken = same form without the clause: only WITH PROMPT prompts (bcj1764777205979, SE 5.1 rhesql07). WITH PROMPT stays refused: SE 2.0-4.0 dbembe.htm "no effect in a UNIX environment", Windows dialog; NE 4.0-5.1 dbesql (OCI) "not available on UNIX".
2. INIT vs DB resolved: INIT connects to the data source named by DB with PASS (NE 3.0 dbesql.htm 7.4 quote); INIT has no value (ibk1742952485065); DB = data source / ODBC DSN (SE 5.1 rhsqlo0g, njx1742952484881). The overview line (GUID-CFEF4211, nbj1742952474252) loses.
3. WHERECURRENT Windows-only: shown only in VC/ED 4.0 ja, commented 5.0-11.0 ja, absent elsewhere; the page is in the Linux/UNIX book visualcoboleclux_ug_120 (hff1742952527287). Not a restriction.
4. DIALECT: ED only (HCOSS rtw1742951807493 / HCOPG aod1742952786018 lists; VC 12.0 VS and Linux tocs lack it; rme1742952214503). iog is the shared general list.
5. Prefixes: [NOPLAN], [MAINFRAME], [NODIALECT] (omn1742951800388; HCOPG pul1742952785439 has no NOPLAN). DIALECT=NONE: [NOPLAN] taken, [MAINFRAME]/[NODIALECT] refused (yke1742951800539 "cause compilation errors"); with TARGETDB PostgreSQL [NOPLAN] refused (HCOPG pages differ, unclear).

Tests to pin (implementing task, each names the page): WITH NO PROMPT accepted in forms 1/2/6 (bcj1764777205979); WITH PROMPT refused (bcj1764777205979, SE 2.0 dbembe); INIT+DB connects to DSN of DB (ibk1742952485065, njx1742952484881); [NOPLAN] taken, [MAINFRAME] and [NODIALECT] refused under NONE/no DIALECT (yke1742951800539, omn1742951800388); [NOPLAN] with TARGETDB=PGSQL refused (pul1742952785439, ogr1742952786371); DIALECT=MAINFRAME/MIXED refused in VC mode (rtw1742951807493); WHERECURRENT taken with postgresql on Linux (hff1742952527287).

Open: Wayback was offline on 2026-12-22 (sx11 dbembe could not be checked).

## Notes for others
- PM: new reference pages need README rows and SHA256SUMS lines (outside my claims): new folder reference/micro-focus/visual-cobol-12.0-eclux-en (bundle visualcoboleclux_ug_120: toc.json, hff1742952527287, bcj1764777205979, njx1742952484881, ibk1742952485065, nbj1742952474252; sources.tsv), and enterprise-developer-12.0-en/rme1742952214503.html (sources.tsv appended).
- PM: the docs-be.rocketsoftware.com search API (/api/search?q=..&page=n) works and is worth noting in tools/mf-manuals/README.md (not in my claims).

- 2026-12-22 02:40 pm: review 02:21 found the NE 4.0 range wrong; sent back with (b),(c),(e),(f) wording fixes. (d) TARGETDB vs kind=postgresql goes to the OpenESQL implementation task.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
