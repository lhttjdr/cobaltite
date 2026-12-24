---
id: T0409
title: "Audit: a typical MF 2.3U2 (UNIX) directive set — what Cobaltite does with each directive and value"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
started: 2026-12-25 02:03
updated: 2026-12-25 02:03
state: running
worktree: none (probe programs in the scratch dir; run main's build on EC2 via box.sh run)
branch: none
depends: none
claims: none (audit: findings into Result only; no repo edits — options.rs is held by T0400)
---

## Brief

Goal: for the directive set below, at dialect MF:2.3U2 (Visual COBOL / COBOL Server 2.3 Update 2, UNIX, Linux x86_64), state for each directive and value what Cobaltite does today: executed with which effect, accepted without effect, or refused (with the message), and whether that matches the ED/VC 2.3 ja/en pages (page IDs). Drive each through a small program and through the places a directive can come from (cobol.dir in $COBDIR/etc, a directives file, `-C`/COBFLAGS-style command line, $SET).

Set:
- cobol.dir: CURRENCY-SIGN"92", NCHAR"2" (and the effect of NCHAR"2" on a quoted 2-byte literal VALUE for PIC N)
- command line: COPYLIST HOSTARITHMETIC NOBWZSTAR NODBCHECK NATIVE-FLOATING-POINT NOQUERY STDERR; `-C nolist`; `-P`
- directive tables mfans85.dir / dfans85.dir (MF default directive table containing NODBCS): how Cobaltite reads such a stacked set and what the effective DBCS value is (cf. UDI007)
- extfh.cfg IDXFORMAT=3
- Pro*COBOL options: MAXLITERAL=30, INCLUDE=.., RELEASE_CURSOR=YES, PREFETCH=0, MODE=ORACLE, no DECLARE_SECTION
- environment: LANG=ja_JP.SJIS, NLS_LANG=Japanese_Japan.JA16SJIS, Shift_JIS source and copybooks, DB charset JA16SJIS, CHAR(n) byte semantics

Priority within the audit: HOSTARITHMETIC and NATIVE-FLOATING-POINT (reported as refused, which changes or blocks numeric results): find what the 2.3 pages say each does, and what would be needed to execute it exactly.

Result: a table directive | source place | Cobaltite today | manual (page IDs) | verdict (ok / defect / missing / refusal correct) | proposed fix with size. The EC2 box is up (approved); build main with `box.sh run` in the main checkout or reuse a worktree target, cleaning target/tmp. Final message in the summary format.

## Time
- 2026-12-25 02:03 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from a user-provided production directive set (02:05); dispatched.

## Result

## Notes for others
