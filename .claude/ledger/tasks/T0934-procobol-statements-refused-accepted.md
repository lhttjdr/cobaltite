---
id: T0934
title: Pro*COBOL statements - valid code refused, invalid code accepted
short: Pro*COBOL 语句误拒和误收
state: running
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

- 2026-12-29 07:21 → (open) procobol-engineer

## Log

- 2026-12-29 07:21 procobol-engineer: branch cut from 8e8f41761 (T0933, T0954: the same code of PREPARE and OPEN). No machine: nothing is run or committed until the PM names one.

## Result

## Notes for others

## Also here, from the review of T0897

PST105 INTO DESCRIPTOR with RETURNING refused (14; docs/using/input/sql.md:606 and 683 give the wrong reason), and errors with an SQL-021xx number refused as unknown or accepted in silence (15 to 18, PST102, 108, 113).

From its second review: PST084 and PST096 (too few or too many host variables with EXECUTE USING): web search, measure an INSERT, register the point. Defect 14 also touches USQ027 (inventory, unspecified-behaviour.md, sql/cases.rs:3686); 15 to 18 the list of refusals in docs/using/input/sql.md (en, zh, ja). PST113: COUNT = 0 then gives existing programs -2148: say so in the guide.
