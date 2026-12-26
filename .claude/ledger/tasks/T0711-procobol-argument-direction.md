---
id: T0711
title: Pro*COBOL Java - ask the data dictionary for the direction of an argument where compiling the block does not tell
state: planned
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
depends: [T0686]
---

## Brief

After T0686 Java refuses a block that ran right on main: an empty OUT or IN OUT element in the same call as a whole table of a package type, `P(:E(1), :T)`. One query of ALL_ARGUMENTS.IN_OUT or DBMS_DESCRIBE.DESCRIBE_PROCEDURE would tell the direction (it may also remove refusals of T0656). Only stored routines; overloads, synonyms and P@LINK are resolved or stay refused. No page for either is in reference/oracle: fetch the Database Reference and the PL/SQL Packages Reference pages first. See "### Second review" in tasks/T0686-*.md.

## Time

## Log

- 2026-12-26 18:02 pm: created from the second review of T0686.

## Result
