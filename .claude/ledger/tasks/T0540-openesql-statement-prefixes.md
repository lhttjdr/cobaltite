---
id: T0540
title: "OpenESQL: statement prefixes are not parsed"
owner: grammar-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 70
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0540-openesql-grammar
branch: t0540-openesql-grammar
depends: T0511
claims: crates/cobaltite-grammars/kg (EXEC SQL OpenESQL), parser tests, to_odbc.rs dispatch
---

## Brief

Split from T0511 (tasks/T0511-openesql-cursors-connections.md, Result/Open). OpenESQL statement prefixes (see the T0511 brief and the HRDBRHESQL pages) are not parsed yet. Grammar work: COBALTITE_GOLDEN=full, -p cobaltite-semantics -p cobaltite-interp; then execute them through ODBC or refuse with a test. Points: ask the PM for a USQ code. Java refuses ODBC kinds before running (NOT_YET, T0514). Tests via tools/odbc-test.sh naming the page IDs; docs en/zh/ja. Start after T0511 is merged.

## Time
- 2026-12-25 19:05 → (open) grammar/runtime agent

## Log

- 2026-12-25 pm: split from T0511.
- 2026-12-25 19:12 agent: syntax from omn1742951800388 (HCOSS: [NOPLAN] [MAINFRAME] [NODIALECT], NOPLAN first) and pul1742952785439 (HCOPG). Grammar: SQL.kg statementPrefix, Cobol.kg execSQLStatement takes ( sql::statementPrefix )* before sqlStatement (outside it, so the text sent and every sqlStatement walker are unchanged). IR: Lowerer::statement_prefixes in host_declarations (all EXEC SQL, both divisions): [MAINFRAME]/[NODIALECT] refused (yke1742951800539, tko1742951800123), [NOPLAN] runs as without (docs decision), refused with TARGETDB=POSTGRESQL (new OpenEsqlOptions.target_postgresql) and without OpenESQL. Strict mode (open_esql.rs) reports each prefix (VC 11 has no DIALECT). Parser tests ok (openesql 2/2, dialects other_precompilers 1/1); full batch running. progress 70.

## Result

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0540-openesql-grammar. One agent: T0546, T0540. to_odbc.rs shared with t0539 (different functions: describe/dispatch only).
