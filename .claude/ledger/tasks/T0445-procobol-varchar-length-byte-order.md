---
id: T0445
title: "Pro*COBOL: byte order of the length fields of EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR, LONG VARRAW"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 36
progress: 100
state: running
worktree: ../koopa-rs-t0445-varchar-length-byte-order
branch: t0445-varchar-length-byte-order
commits: [2fa5c3111]
started: 2026-12-25 11:45
finished: 2026-12-25 12:21
updated: 2026-12-25 12:21
evidence: [Pro*COBOL Programmer's Guide 19c F.1.2 GUID-5EBBE48C, F.1.1 GUID-68A666E6, 4.1.2.11/12/19/22, Getting Started for Windows 10.2 2-2]
depends: [T0380]
claims: crates/cobaltite-runtime/src/sql* (VAR length fields), crates/cobaltite-description/src/sql* (length fields), Java CobolSql length fields, tests, docs sql.md en/zh/ja
---

## Brief

From docs/todo.md (section Pro*COBOL, item 41 (second)). Settle by the Pro*COBOL Programmer's Guide (19c/21c/23ai) and Oracle Free; Java equal; tests naming the page.

## Time
- 2026-12-25 11:45 → 12:21 procobol-engineer (36 min)
- 2026-12-25 12:27 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).
- 2026-12-25 11:58 procobol-engineer: evidence: 19c F.1.2 GUID-5EBBE48C (also 23, 26, GS Windows 10.2 2-2): "Oracle libraries expect binary numbers ... Little Endian format (machine format)"; Appendix F builds with MAKESYN "COMP-5" = "COMP". So VAR length fields go in machine order (big-endian rules unchanged: already right there); COMP (big-endian) length item under little-endian rules -> new point USQ053 (no value; COMP-5=yes conversion of "potential host variables" unexplained, GS 10.2 2-2).
- 2026-12-25 12:04 procobol-engineer: code (ir declare_var/var_length_field/varying_var, little_prefix by rules), tests in sql/cases.rs, oracle program varmf.cbl, registry USQ053, docs en/zh/ja (sql.md, unspecified-behaviour.md, evidence/sql.md, compatibility note 17, inventory, todo 41 narrowed to ANSI DATA TYPE 9/15/94/95). progress 60% (code+docs written; EC2 build/tests and oracle run left).

- 2026-12-25 12:19 procobol-engineer: EC2: check --workspace --tests clean (0 warnings); interp --test sql 160/160, java --test sql 188/188 (incl. both new tests), java --test unspecified 2/2 after regenerating Unspecified.java, rules all ok (unspecified_sql updated for USQ053), ir/description ok. Oracle suite run 1: varmf run/compiled/Java agree with each other but VR (VAR VARRAW) read back from a RAW column gets the hex characters: RAW columns are always defined as VARCHAR2(4000) (sql/oracle.rs for_rows_into define) - pre-existing defect outside byte order, not fixed here; varmf now reads R back by RAWTOHEX. Rerunning the oracle program tests. progress 85%.
- 2026-12-25 12:21 procobol-engineer: oracle rerun (with_the_database filter): 4/4 incl. with_the_database_and_with_the_answers and in_java_with_the_database, 81 programs; run 1 had description oracle 51/51, oracle_sjis 8/8, other cli oracle tests ok. Committed 2fa5c3111. state review.

## Result

Commit 2fa5c3111 on t0445-varchar-length-byte-order.

- Done: EXEC SQL VAR VARCHAR/VARRAW/LONG VARCHAR/LONG VARRAW length field in the byte order of the machine (run.byte-order; refused without it); group taken by its first item only when that is a binary of the 2/4 bytes in machine order, else as its bytes (before: refused or text at the wrong offset); little-endian + COMP/BINARY/COMP-4 length item = new point USQ053, refused at every level (no value). Big-endian rules unchanged (they were already right; the defect was on little-endian, i.e. MF on Intel).
- Tests: cobaltite-interp --test sql 160/160, cobaltite-java --test sql 188/188, --test unspecified 2/2, cobaltite-rules all ok, ir/description ok, check --workspace --tests 0 warnings; tools/oracle-test.sh: varmf.cbl (new, --dialect mf) run/compiled/Java/answers agree with Oracle Free.
- Docs en/zh/ja: using/input/sql.md, unspecified-behaviour.md, evidence/sql.md (procobol-var-length-field-byte-order), compatibility note 17; unspecified-inventory.tsv; todo.md item 41 narrowed.
- Open: (1) ANSI dynamic SQL DATA of PIC X with TYPE 9/15/94/95 still high-order first (ansi_typed/ansiTyped have no byte order at run time; todo 41). (2) Method 4 SQLADR COMP-buffer refusal stays a plain error, not USQ053. (3) Found, not fixed: a RAW column fetched with a database into a host variable of EXEC SQL VAR RAW/VARRAW gets the hex characters, as sql/oracle.rs defines every RAW column as VARCHAR2(4000); the answers give bytes. No web search beyond the local manuals and the COMP5 search of 2026-12-21/22 (evidence/sql.md#procobol-comp5-format).

## Notes for others
- 2026-12-25 12:21 procobol-engineer: new task proposals: (a) RAW column into VAR RAW/VARRAW with a database gives hex characters (sql/oracle.rs for_rows_into defines RAW as VARCHAR2(4000)); (b) ANSI DATA TYPE 9/15/94/95 length field byte order (todo 41). USQ053 is now taken (T0473 or others adding USQ points: next free is USQ054).
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
- 2026-12-25 12:22 pm: 2fa5c3111 verified; review dispatched. Open 1+2 -> T0500, open 3 -> T0501.
- 2026-12-25 12:26 pm: review must-fix (big-endian group shapes changed untested -> point USQ054 default refuse; MAKESYN advice untested). Sent back.
