---
id: T0934
title: Pro*COBOL statements - valid code refused, invalid code accepted
short: Pro*COBOL 语句误拒和误收
state: planned
priority: high
size: M
estimate_h: 4
owner: procobol-engineer
depends: [T0897, T0933]
worktree: ../koopa-rs-t0934-procobol-refused-accepted
branch: t0934-procobol-refused-accepted
claims: []
progress: 0
---

## Brief

Valid code refused: SELECT_ERROR inline (PST046); a place-holder twice in a dynamic block (PST086); Java, WHENEVER DO PERFORM of a section with several paragraphs (PST008). Invalid code accepted: PST063, 064, 067, 123, 142. Wrong message: PST035 (REPLACE VIEW with --preprocess; try other SQL with REPLACE or COPY too).

Details, programs and pages: "Defects" in tasks/T0897-audit-procobol-statements.md, rows of design/cases/procobol-statements.tsv (branch t0897-audit-procobol). Each row turns from `defect` to `ok` with its test in run, compiled and Java at Oracle Free; docs in three languages where users see it.

## Time

- 2026-12-29 07:21 → 2026-12-29 07:27 procobol-engineer
- 2026-12-29 07:40 → 2026-12-29 07:43 procobol-engineer (set aside for Review 2 of T0933)

## Log

- 2026-12-29 07:21 procobol-engineer: branch cut from 8e8f41761 (T0933, T0954: the same code of PREPARE and OPEN). No machine: nothing is run or committed until the PM names one.
- 2026-12-29 07:27 procobol-engineer: set aside for the returns of T0933 and T0954; pages, code and points read, no case table yet and no code. Found so far:
  - 10-17, 10-19, E-32: INTO DESCRIPTOR of EXECUTE and OPEN is for RETURNING, so USQ027 can be retired; the items need REF DATA (10-14); Pro*C 26 (DML Returning Clause) has more than one row as not supported by ANSI dynamic SQL.
  - Error Messages 19, 154-7: SQL-02145 to 02149; also 02150 (length 0 in SET), a neighbour without a row.
  - ROLLBACK TO x RELEASE goes into `unknown` of rollbackStatement in SQL.kg and is passed over. ORACA is the only inline option followed (`oraca_inline` in cobaltite-ir/src/sql.rs): SELECT_ERROR needs the same walk.
  - 5-9: 31 characters of a cursor name count, the same in 19 and 26. 3-5: AT :host-variable needs no DECLARE DATABASE.
  - The web for PST-084 and PST-096: Bing gives a script only generic hits, DuckDuckGo a check page, Mojeek an error page of about 400 bytes, asktom and forums.oracle.com 403; Stack Overflow by the tag oracle-pro-c has no question on it. No Playwright browser in this session. The search is not finished.

## Result

## Notes for others

## Also here, from the review of T0897

PST105 INTO DESCRIPTOR with RETURNING refused (14; docs/using/input/sql.md:606 and 683 give the wrong reason), and errors with an SQL-021xx number refused as unknown or accepted in silence (15 to 18, PST102, 108, 113).

From its second review: PST084 and PST096 (too few or too many host variables with EXECUTE USING): web search, measure an INSERT, register the point. Defect 14 also touches USQ027 (inventory, unspecified-behaviour.md, sql/cases.rs:3686); 15 to 18 the list of refusals in docs/using/input/sql.md (en, zh, ja). PST113: COUNT = 0 then gives existing programs -2148: say so in the guide.
