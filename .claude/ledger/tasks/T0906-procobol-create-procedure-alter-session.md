---
id: T0906
title: Pro*COBOL - static CREATE PROCEDURE is created invalid; ALTER SESSION ends cursors; misleading message for a long value
short: CREATE PROCEDURE 丢分号
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0906-create-procedure
branch: t0906-create-procedure
depends: [T0659]
claims: [static DDL and session statements of Pro*COBOL in cobaltite-description, -runtime, -java]
size: S
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 9, 12 and 10 of T0873 (task file, by number, with programs and pages). 9 is silent and with the default settings: a static `EXEC SQL CREATE [OR REPLACE] PROCEDURE | FUNCTION | PACKAGE | TRIGGER | TYPE ... END; END-EXEC` loses its last `;`. run and Java, both databases; every form of the statement a row in design/cases/procobol-runtime.tsv.

## Time
- 2026-12-29 01:51 → (open) procobol-engineer

## Cases

## Log

## Result

## Added by the PM
From the audit T0870 (its "## Defects", rows in design/cases/procobol-host-variables.tsv of branch t0870-audit-hostvars): S1 is defect 9 above (CREATE TYPE BODY and PACKAGE BODY too); L1: noise on stderr at CREATE OR REPLACE.

