---
id: T0301
title: "EXEC SQL text when the source encoding is not the NLS_LANG set"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 43
progress: 100
state: merged
worktree: ../koopa-rs-t0301-sql-text
branch: t0301-sql-text
depends: T0279, T0291
claims: description sql.rs (statement text), nls.rs, java CobolSql (statement text)
evidence: T0274 note; T0279 review R2 (tasks/T0279-literal-bytes-sql.md, Log 09:01)
commits: [da70b87f3 (t0301-research, evidence only), 9ba55af22 (merge of t0301-research), 6151a1b48 (merge of T0291 df14602e6), 3609ac18a (code, tests, docs), 88fa4f5cd (review fixes) on t0301-sql-text]
updated: 2026-12-23 10:15
---

## Brief

From the T0279 review, R2: a Shift_JIS source with ≒ as X'81E0', NLS_LANG AL32UTF8 and an AL32UTF8 database used to be refused. Now it runs and sends E28992, while Pro*COBOL sends the source bytes labeled as the NLS_LANG set. Every non-ASCII character of a source whose encoding is not the NLS_LANG set has the same gap. Research what Pro*COBOL does (Programmer's Guide, NLS chapter: is the source text converted, or sent as bytes?). Then do exactly that, or refuse non-ASCII statement text when the source encoding is not the NLS_LANG set, with the page. Rust and Java must be equal. Tests and docs in en/zh/ja.

## Time
- 2026-12-23 09:11 → 09:17 manual-researcher (6 min)
- 2026-12-23 09:33 → 09:38 procobol-engineer (5 min)
- 2026-12-23 09:37 → 10:05 procobol-engineer (28 min)
- 2026-12-23 10:11 → 10:15 procobol-engineer (4 min)

## Log

- 2026-12-23 pm: created from the T0279 review R2.
- 2026-12-23 09:11 manual-researcher: research part started (Pro*COBOL guide NLS chapter, options, Globalization guide).
- 2026-12-23 09:17 manual-researcher: evidence committed da70b87f3 (t0301-research); progress 40 = research done, code part (refusal + tests + docs) open; state blocked on T0279 for the code.

- 2026-12-23 09:33 procobol-engineer: code part started in koopa-rs-t0301-sql-text from main 8b5dbcda5.
- 2026-12-23 09:34 procobol-engineer: merged t0301-research: 9ba55af22 (evidence.md en/zh/ja conflicted with T0295's bms-namel-dbcs section; both kept; diff vs main is 25 lines per language plus reference README/SHA256SUMS).
- 2026-12-23 09:36 procobol-engineer: design check: NLS_LANG is known only at run time (description `environment`: `client_charset_of`, description sql.rs:1342; Java `clientCharset`, CobolSql.java:3672). The IR (lower.rs, ir sql.rs) never sees it and only carries `Sql::encoding` (source encoding, None = UTF-8). So the static-text refusal cannot go in lowering. It has to be a run-time check next to `source_bytes_kept` (description sql.rs:1485, called at 1975) and in its Java mirror `sourceBytesKept` (CobolSql.java:3765, called at 4232). Java needs its own change, so I stopped before editing it, as the brief says. State: blocked. Progress 45 = research + merge + design.
- 2026-12-23 09:36 procobol-engineer: dynamic text from a host variable already matches Pro*COBOL: `statement_chars` (sql.rs:3230) reads the host bytes in the NLS_LANG set and keeps their codes, with no conversion from the source encoding. Only static text is sent as characters, which means converted: that covers the PREPARE/EXECUTE IMMEDIATE literal (it is part of s.text) and the DECLARE query of OPEN.

- 2026-12-23 09:37 procobol-engineer: PM decisions: (1) Java CobolSql.java edited on top of T0291: Rust part now, uncommitted; merge t0291 tip when PM gives it, add Java mirror, commit all at once green; java tests/sql.rs only if must. (2) dynamic host-variable text: no refusal, pin with test (GUID-50BE1BB8, GUID-1AEFC772). (3) NLS AL32UTF8/UTF8: non-ASCII static text refused for any source, UTF-8 too (GUID-E8EED541). (4) NLS_LANG not set: non-ASCII static text gets not-told error, also with the mock; affected tests set NLS_LANG, none weakened. Same-set families: Shift_JIS~JA16SJIS(TILDE), EUC-JP~JA16EUC(TILDE).

- 2026-12-23 09:50 procobol-engineer: Rust part: description sql.rs `text_in_nls_lang` (after source_bytes_kept; texts: bound(static), OPEN query, PREPARE/EXECUTE IMMEDIATE literal), nls.rs `is_unicode`/`is_that_of` (DoubleByteCode families). Interp test added; affected tests fixed: texts_for_the_interpreter (text case now refused), cli input pro_cobol_columns_of_euc_and_shift_jis and pro_cobol_format_and_ireclen (NLS_LANG = source set). EC2: interp all green (sql 137/137), cli input 47/47.
- 2026-12-23 09:58 procobol-engineer: merged T0291 df14602e6 (6151a1b48; twocodes.cbl comment conflict, mine kept); Java mirror `textInNlsLang` + `doubleByteCode` in CobolSql.java, called right after sourceBytesKept (before codesKept, as Rust: codes_kept/encode_coded run later in to_database). oracle-refused: twocodes.why now the GUID-E8EED541 refusal; new sqltext-other-set (Shift_JIS, JA16EUC); both in REFUSED_ALSO_IN_JAVA.
- 2026-12-23 10:03 procobol-engineer: EC2: java sql 139/139 (cross-check incl. new test), oracle-test.sh: description 41/41, cli oracle 8/8 (first run had in_java_with_the_database 8/52 differing in lob etc., unrelated programs, green on rerun: likely Oracle shared with parallel sessions), oracle_sjis 1/1; manual_pages 2/2; cargo check --workspace --tests 0 warnings. Commit 3609ac18a. progress 100 = all of the brief's done items.
- 2026-12-23 10:15 procobol-engineer: review fixes 88fa4f5cd: input.md 10.2 paragraph (E8EED541 refusal for all releases, design.md), 'executed where sets differ' bullet limited to NLS_LANG = source family, CALL in checked texts (en/zh/ja); cases.rs 10.2 case; sql.rs bound with ? (no fallback). EC2: interp sql 137/137, java sql 139/139, manual_pages 2/2, check 0 warnings.

## Result

Code part (procobol-engineer, 2026-12-23), branch t0301-sql-text: 9ba55af22 (merge research), 6151a1b48 (merge T0291 df14602e6), 3609ac18a (code, tests, docs). Contains T0291: merge after or with it.
- Rule: Pro*COBOL static text that goes to the DB with a non-ASCII character is refused unless NLS_LANG has the source bytes (Shift_JIS~JA16SJIS(TILDE), EUC-JP~JA16EUC(TILDE)); UTF8/AL32UTF8 always (GUID-E8EED541), other sets (evidence.md#procobol-sql-text-not-nls), NLS_LANG not told (also mock). Dynamic host text and host values unchanged (GUID-50BE1BB8, GUID-1AEFC772). Rust description sql.rs `text_in_nls_lang`, Java CobolSql `textInNlsLang`, same messages.
- Tests: interp sql 137/137, java sql 139/139, interp all green, cli input 47/47, oracle-test.sh (description 41, cli oracle 8, oracle_sjis 1) green, manual_pages 2/2, check 0 warnings.
- Docs: input.md (new bullet, twocodes bullet), compatibility.md footnote 17 bullet; en/zh/ja.
- Open: the GUID-E8EED541 refusal also applies to oracle:10.2 and earlier, where that page is missing (PM decision 3 followed literally); the encode_coded refusal of static text is now preceded by this rule for AL32UTF8 (kept for other cases). Not tested at a JA16SJIS DB (T0293).

Research part (manual-researcher, 2026-12-23), commit da70b87f3 in branch t0301-research (worktree ../koopa-rs-t0301-research), docs/evidence.md#procobol-sql-text-not-nls en/zh/ja; 5 pages saved in reference/oracle/dl-nls/ with README row and SHA256SUMS.
- No conversion: the statement is in the NLS_LANG client set (Globalization Support Guide 19 GUID-50BE1BB8; Pro*C/C++ SQL text must be in the NLS_LANG set, GUID-302CBDBC; NLS_LANG FAQ: NLS_LANG does not change the client set). No Pro*COBOL option names a source encoding.
- NLS_LANG UTF8/AL32UTF8 + non-ASCII source: unsupported, Pro*COBOL Guide 11.1-26 GUID-E8EED541 -> refuse.
- Other set pairs: no Pro*COBOL page; bytes are taken as the NLS_LANG set; recommended: refuse non-ASCII statement text whenever source encoding != NLS_LANG set.
- Host variables: PIC X data charset = NLS_LANG (GUID-1AEFC772), Oracle converts (CHARSET_PICX GUID-580951D4): send bytes as is (as T0251).
- Tests to write in the code part: refusal (GUID-E8EED541, GUID-302CBDBC), ASCII statement with differing sets runs, host-variable bytes unchanged (GUID-1AEFC772), Rust and Java equal.
- Code part still open; waits for T0279 (depends).

## Notes for others
- 2026-12-23 09:10 pm: research part dispatched to manual-researcher now (code waits for T0279).
- 2026-12-23 09:18 pm: research da70b87f3 verified. Decision (design.md "refuse what is unknown"): broader refusal - refuse non-ASCII static/dynamic statement text whenever the source encoding differs from the NLS_LANG set (UTF8/AL32UTF8 case cites GUID-E8EED541, GUID-302CBDBC; other pairs: no page says what happens, see evidence.md#procobol-sql-text-not-nls). Code part to procobol-engineer after batch 217 merges; branch from new main and merge t0301-research.
- 2026-12-23 09:32 pm: T0279 merged; code part dispatched from main 8b5dbcda5 (merge t0301-research).
- 2026-12-23 09:38 procobol-engineer (for pm): CobolSql.java has to change: this is a run-time check, because NLS_LANG is not known at lowering. Needs a go-ahead to edit CobolSql.java (about 25 lines in sourceBytesKept, plus a helper for charset families), after or together with T0291. crates/cobaltite-java/tests/sql.rs (claimed by T0291) changes only if a case must go to NOT_YET. Plan and questions are in the handback.
- 2026-12-23 09:37 pm: decisions: (1) Java edit approved on top of T0291 (Rust part uncommitted until T0291 tip is merged in); (2) dynamic host-variable text: no refusal, pin with test; (3) UTF-8 source + AL32UTF8: non-ASCII static text refused too (GUID-E8EED541); (4) mock without NLS_LANG: same not-told error as host variables.
- 2026-12-23 10:06 pm: 3609ac18a verified; sent to rules-reviewer. Decision on oracle:10.2 and earlier: keep the E8EED541 refusal (manuals of those versions silent -> refuse what is unknown, design.md); docs should say so. Oracle flake seen twice (shared DB with parallel runs) -> merge-tester runs oracle-test.sh alone.
- 2026-12-23 10:11 pm: review (15 min): code OK; docs: 10.2 refusal + test, stale "executed where sets differ", unreachable fallback in text_in_nls_lang, CALL in list. Sent back.
- 2026-12-23 10:15 pm: 88fa4f5cd verified (4 review items; 10.2 pinned via for_release(1002)); ready-to-merge with T0291, batch 220.
- 2026-12-23 10:39 pm: merged in batch 220 (main 6026578b3, 2938/0).
