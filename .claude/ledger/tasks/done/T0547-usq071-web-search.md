---
id: T0547
title: "USQ071 (GET DESCRIPTOR RAW type differs): web search step of evidence.md not done"
owner: manual-researcher
priority: medium
size: S
estimate_h: 0.5
actual_min: 21
progress: 100
finished: 2026-12-25 20:43
started: 2026-12-25 20:22
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0547-browser-searches
branch: t0547-browser-searches
depends: T0525
commits: [268f5f558]
updated: 2026-12-25 20:43
claims: research only; docs/evidence (after merge, via a docs edit in a small branch)
---

## Brief

From the T0525 review (tasks/T0525-raw-hex-remaining-paths.md): the USQ071 search record lists only the Pro*COBOL guides 10.2/12.2/19/26. Do step 2 of .claude/rules/evidence.md: Oracle docs and support notes, Google/Bing/DuckDuckGo via Playwright (en, ja, zh), Pro*C guide text on GET DESCRIPTOR type conversion for RAW. If a source settles it, report so for a follow-up; record every place searched in docs/evidence (en/zh/ja). Start after T0525 is merged.

## Time
- 2026-12-25 20:22 → 20:43 manual-researcher (21 min)
- 2026-12-25 20:44 → 20:47 reviewer (3 min, review; not in actual_min)

## Log

- 2026-12-25 pm: created from T0525 review.

- 2026-12-25 20:25 manual-researcher: started; read sql.md records of USQ071, USQ074 SQLNAME, USQ077, T0539 (8 points); starting browser searches

- 2026-12-25 20:39 manual-researcher: searches done (Yahoo! JAPAN 49 queries, docs.rocketsoftware.com API 14+, Oracle pages, AMC, Wayback CDX); Google 429, DDG challenge, Bing first-word only; no point settled; progress 70 (searches done, record and commit left)

- 2026-12-25 20:43 manual-researcher: commit 268f5f558 (docs only: evidence README section exec-sql-browser-search-t0547 en/zh/ja; sql.md links + anchor openesql-cursor-options-t0539); no test needed (docs/evidence is excluded from manual_pages); state review
- 2026-12-25 20:46 reviewer: PASS for 268f5f558. en/zh/ja agree point by point; CJK spacing clean (regex over added lines, code spans stripped); anchors exec-sql-browser-search-t0547 and openesql-cursor-options-t0539 exist in all three trees; links README.md#..., sql.md#... and ../using/input/openesql.md (01S02 present) resolve; conclusion first, record as lists; no support claimed, all 8 points stay refused; no downstream-user wording; nus.edu.sg/unipi.it copies and SuperBOL named only as found-not-used; docs/evidence excluded from manual_pages (NOT_CITING_FOLDERS); trailer right. Optional nits: (1) Yahoo! JAPAN 49 queries, but the four lists hold 10+10+11+19=50; (2) "all 44 product folders of reference/micro-focus/" reads as if it held 44 products (131 dirs; 44 is the count containing BIND VARIABLES): say "the 44 folders where it occurs"; (3) the ja section is plain form while neighbouring ja README sections use desu/masu.

## Result

- Conclusion: no page settles any of the 8 points (USQ071; USQ074 SQLNAME of DESCRIBE BIND VARIABLES; USQ077 FETCH of a cursor not open; the 5 OpenESQL cursor refusals of T0539). All stay refused; no implementation task needed.
- Commit 268f5f558 on t0547-browser-searches (docs only): docs/{,zh/,ja/}evidence/README.md new section "exec-sql-browser-search-t0547"; docs/{,zh/,ja/}evidence/sql.md: USQ071/USQ077 records get a line, USQ074 SQLNAME and T0539 sentences "search still open" replaced, anchor openesql-cursor-options-t0539.
- Engines: Google /sorry/ 429; DuckDuckGo image challenge (both hosts); Bing first-word-only results; Yahoo! JAPAN 49 queries (en/ja/zh); docs.rocketsoftware.com search API 17 queries; Oracle docs/error help, AMC manuals.asp + FAQ, Wayback CDX.
- Nearest pages (none settles): Pro*C 19 ch.14 and Pro*COBOL 8.1.5 ch.10 GET DESCRIPTOR Usage Notes ("external type of your host variable"); SQL-02150..02159 (no TYPE-mismatch error); ORA-01001 error help 26ai ("When using precompilers ... OOPEN call", OCI v7 terms); XDB DESCRIBE INPUT "The SQLNAME field is not used" (XDB/DB2, not OpenESQL); BKDBDBDATAS012 (SQLDA holds column names of input parameters, general); MARS lqv1743705268322 / RO_CURSOR twj1743705306845 ("connection that supports MARS ... IC_FH is converted to FORWARD", MARS support still unknown in the input); HRDBRHESQL16 (01S02 warning SQLCODE 1, already used).
- Tests: none (docs only; docs/evidence is excluded from manual_pages).

## Notes for others
- 2026-12-25 19:24 pm: add: web search (evidence step 2) for the SQLNAME of an OpenESQL parameter (DESCRIBE BIND VARIABLES FOR, USQ074), from T0546.
- 2026-12-25 19:31 pm: add: web search for the error code of FETCH on a cursor not open (Pro*COBOL, USQ077), from T0552.
- 2026-12-25 19:37 pm: add from T0539: browser search for the 5 OpenESQL cursor refusals listed in docs/evidence/sql.md (T0539 section).
- 2026-12-25 20:21 pm: dispatched from main 5b64b76ce (batch 270 merged; load-based fill).
- 2026-12-25 20:44 pm: 268f5f558 verified (docs only); review dispatched. No point settled; all stay refused.
- 2026-12-25 20:46 pm: review PASS (ad045cd9885f05412); query count fixed to 50 by PM; ready-to-merge at 809896f88.
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
