---
id: T0626
title: "Java: SQL inside a PL/SQL block with a short VARCHAR2 bind cuts text to 4000 bytes silently (RPAD) or gives ORA-01489; run gives the longer text"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 15
progress: 80
state: blocked
worktree: ../koopa-rs-t0526-plsql-binds
branch: t0526-plsql-binds
depends: T0623
claims: crates/cobaltite-java/src/CobolDatabase.java (block binds), apps/cobaltite-cli/tests/oracle.rs (T0623 test)
started: 2026-12-26 10:39
updated: 2026-12-26 11:43
---

## Brief

Left by T0623 (tasks/T0623-java-clob-concat-sjis-1489.md, Open), pinned there as differences and documented:
(a) SQL inside a PL/SQL block with a short VARCHAR2 bind: Oracle sizes the expression by the declared bind size, the JDBC driver declares at most 4000 bytes; ORA-01489, or RPAD cuts silently. A silent cut is a wrong result, so high.
(b) SQL with a CHARF of 1001-2000 bytes that are not valid UTF-8, client and database AL32UTF8: ORA-01489.
Find a way to declare the size run uses (for example a local variable of that size in the wrapped block, or another setter), and measure it on both databases. A blanket refusal of (a) is ruled out: it would refuse WHERE X = UPPER(:1). If no way exists, refuse only the expressions that can differ, or warn, and say so to the PM first. Turn the pinned differences into equalities; docs en/zh/ja.

## Time

- 2026-12-26 10:39 → 2026-12-26 10:51 procobol-engineer (12 min)

- 2026-12-26 11:10 → 2026-12-26 11:15 reviewer (2 min of a review of four tasks)

- 2026-12-26 11:40 → 2026-12-26 11:43 reviewer (1 min of a re-review of five tasks)

## Log

- 2026-12-26 03:27 pm: created from the T0623 report.
- 2026-12-26 10:39 procobol-engineer: started; reading the T0623 result and code.
- 2026-12-26 10:51 procobol-engineer: patch written (15 files), read twice; not compiled. The page of the Concatenation Operator says 4000 characters, not bytes: corrected in the evidence
- 2026-12-26 11:28 procobol-engineer: review: LISTAGG and SYS_CONNECT_BY_PATH, in T0526-review.patch
- 2026-12-26 11:39 procobol-engineer: review fixes are in T0526-review.patch; nothing compiled, needs EC2

## Result

Written, not compiled, uncommitted: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0626.patch` (on T0653.patch). Java only; run is as it was.

- (a) A local variable of the block does not help: it already has 32764 bytes, and PL/SQL binds it by its value. So a text variable in a statement of SQL of the block which has `||` or a function such as RPAD goes as `NVL(Qk, :ej)`, `:ej` an empty text of a bind of 32764 bytes (`widened`, `wrapped`, the slot Empty). `WHERE X = :1` and `VALUES (:1)` stay as they were. Columns of ORA-06550 are mapped back (`Wrapped.column`).
- (b) The CHARF in a CAST goes in the same NVL where it is an operand of `||` or such a function (`Jdbc.wideChars`, `lengthens`).
- Refused in Java, "not yet", before anything runs: (b) inside another function or CASE of a longer text, or in a compared `||`; (a) in GROUP BY (ORDER BY with DISTINCT) and elsewhere in the same statement.
- The pinned gaps of the T0623 test are equalities now.

What only Oracle can tell, in `a_text_bind_in_sql_of_a_block_t0626` (both databases, run beside Java):
| Answer | Then |
| --- | --- |
| INS to OPN equal | done |
| INS to OPN 4000 or ORA-01489 in Java | the driver does not declare the size in a block: register `:ej` as OUT too (slot Empty in `executeBlock`) |
| USE and PRC 4000 in both | done |
| USE or PRC 9000 in run, 4000 in Java | the size goes on with the host variable: bind it itself there where the block gives it no value, else refuse |
| ERR differs in its column | `Wrapped.column` |

EC2 (needs EC2): `cargo check` as T0653, then
1. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'`
2. `ec2.sh t0526-plsql-binds 'export COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start; tools/oracle-test.sh t0626'`, then the same without a name (all of oracle, oracle_sjis, description), once for T0626, T0569 and T0526 together
After the review, in T0526-review.patch: the delimiter of LISTAGG and the character of SYS_CONNECT_BY_PATH stay without an NVL (`delimiter` in CobolDatabase.java). Forms LAG and PTH in `a_text_bind_in_sql_of_a_block_t0626`; if PTH is ORA-30003 in both, nothing follows.

## Notes for others
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0526-plsql-binds, code first without the box (batch 281).
- 2026-12-26 11:10 pm: written; sent to review.

## Review

- 2026-12-26 11:15 reviewer (read-only, not compiled): **PASS**; the way itself rests on the Oracle run, as the Result says.
- Checked by hand: the expected lines of the probes Widened (blocks, slots, columns, OPERAND/WITHIN/NOT) agree with the code; NULL stays NULL in the NVL; a CHARF in a block is a VARCHAR2 in both, so NVL changes no comparison there; outside of blocks a compared CHARF is refused; refusals come before prepareCall.
- The test settles its question in one session: each answer has its follow-up, and run and Java are compared.
- Doubt: LISTAGG(X, :1) and SYS_CONNECT_BY_PATH(X, :1) are in LENGTHENING, so their delimiter becomes NVL(Qk, :ej). Oracle may want a constant or a bind there; then Java gives an ORA error where run works. No form of the test has it: add one.
- Doubt: a text in GROUP BY UPPER(:1) alone is neither widened nor refused (`lengthening(.., false)`), which the docs do not say.
- 2026-12-26 11:16 pm: review: T0626, T0569 PASS; T0653, T0526 MUST-FIX; sent back together. Bind size 32767 or the item's: probe now, decided in T0659.
- 2026-12-26 11:39 pm: written (fixes, T0656); sent to re-review.
- 2026-12-26 11:43 reviewer, re-review (read, not compiled): **PASS**. The delimiters of LISTAGG and SYS_CONNECT_BY_PATH stay without NVL, with forms LAG and PTH in the Oracle test and lines in the probe.
- 2026-12-26 11:44 pm: re-review PASS; ready for the EC2 round (batch 281).
