---
id: T1165
title: Pro*COBOL: a host variable whose entry begins in the program and goes on in a copybook is accepted
short: Pro*COBOL：描述写到 COPY 里的宿主变量未报错
state: running
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree: ../koopa-rs-t1165-entry-in-copybook
branch: t1165-entry-in-copybook
depends: [T0964]
claims: []
progress: 0
batch: 298
---

## Brief

Without OLDCOPY: `01 X COPY PICM.` with `:X`, and `COPY M REPLACING ==01 OLD== BY ==01 NEW==.` with `:NEW`: accepted without a word by check and run, though Pro*COBOL does not read COPY (GUID-0499C071); a declaration wholly in the copybook is refused already. Design part and rows are prepared in T0964 (design/mf-oldcopy.md, koopa-rs-t0964-oldcopy). Programs which run today stop: guide with the way out (EXEC SQL INCLUDE), en, zh, ja.

## Log

## Time

## Result

## Notes for others
