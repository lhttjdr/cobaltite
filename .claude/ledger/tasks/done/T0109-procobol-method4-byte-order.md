---
id: T0109
title: "Pro*COBOL method 4: INTEGER (3) buffers and indicators read in the run rules' byte order"
owner: procobol-engineer
state: merged
priority: high
size: M
estimate_h: 1.5
actual_min: 37
progress: 100
started: 2026-12-22 00:14
finished: 2026-12-22 00:47
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0109-method4-byte-order
branch: t0109-method4-byte-order
depends: []
claims:
  - crates/cobaltite-description/src/sql.rs
  - crates/cobaltite-interp/tests/sql/**
  - tests/oracle/method4.cbl, method4for.cbl, ansifor.cbl (if they live elsewhere, the same programs)
  - docs/{,zh/,ja/}input.md: method 4 paragraph
evidence:
  - Pro*COBOL 26 GUID-55C667BD (Table 11-2: COMP5 on byte-swapped platforms)
  - Pro*COBOL 10.2 Programmer's Guide 11-3 ("use COMP5 … when declaring a SQLDA")
commits: [baef00908]
updated: 2026-12-22 01:43
---

## Brief

Defect confirmed by the T0069 review (tasks/T0069-procobol-comp5-format.md, Notes for others): crates/cobaltite-description/src/sql.rs defines `binary` as big-endian (lines ~2814, 2886, 3007) and uses it for INTEGER (3) buffers (~2849, 2940) and for indicators. Under MF rules (little-endian) a PIC S9(9) COMP-5 buffer holding 1, declared as Table 11-2 says, is read as 16777216. Fix: read these buffers (and indicators) in the byte order of the run rules; refuse when the byte order is unknown (reading by USAGE is impossible from an SQLADR address). Update the method-4 test programs that use COMP buffers (method4.cbl, method4for.cbl, ansifor.cbl) to what the guide says, and add a test with COMP-5 buffers under MF rules naming GUID-55C667BD. Check the Java runtime's EXEC SQL for the same defect and keep it equal (cross-check tests, .claude/rules/design.md); if Java needs a change, include it or list it as not-yet with the reason. Also note in input.md the open question whether SQLDA fields are read more forgivingly than SQLLIB. EC2 needed. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 00:14 → 2026-12-22 00:47 procobol-engineer (33 min)
- 2026-12-22 00:50 → 2026-12-22 00:54 reviewer (4 min)

## Log

- 2026-12-22 00:14 pm: created from the T0069 review

- 2026-12-22 00:14 pm: dispatched (no real dependency on T0069's docs). EC2 start approved by the user for this round; register in ../ec2.md.
- 2026-12-22 00:14 procobol-engineer: started; read sql.rs, guides 10.2 (11-3, Table 11-2) and 26 (GUID-55C667BD)
- 2026-12-22 00:23 procobol-engineer: code: OracleSqlda.is_little (runtime/src/sql.rs, set in ir/src/sql.rs from rules.is_little_endian with needs(run.byte-order)), description/src/sql.rs reads INTEGER (3) and indicators as Repr::Native, Java CobolSql.java the same (machineBinary), native meta VERSION 23->24 (postcard layout). Outside claims: runtime/src/sql.rs, ir/src/sql.rs (not OO, T0006 claims OO only), java/src/CobolSql.java, native/src/meta.rs (one line); logged under Notes. Test oracle_method_4_integer_byte_order (IBM COMP, MF COMP-5, MF COMP read 16777216, unknown byte order refused); docs input.md en/zh/ja. progress 60 (code+test+docs written, EC2 run pending)

- 2026-12-22 00:39 procobol-engineer: EC2 up (i-0ae969dda972b4c2e). interp --test sql oracle 6/6; interp sql 113/113, java sql 114/114; description/runtime/ir all ok; check --workspace --tests 0 warnings; cli compile compiled_programs_do_what_run_does ok. Found a 2nd defect via method4mf.cbl (method4.cbl with COMP-5, --dialect mf): DESCRIBE -32767 into a COMP-5 SELDVTYP refused (Wrapped: size error by picture); fixed in ir oracle_sqlda (Wrapped -> Native, as Binary -> WholeBinary); test extended with DESCRIBE. method4mf with answers: same as method4.out except MF display of COMP-5 (+sign). progress 80 (Oracle DB run pending)

- 2026-12-22 00:45 procobol-engineer: Oracle Database Free on EC2 (tools/oracle-db.sh): cobaltite-cli --features oracle --test oracle with_the_database_and_with_the_answers, in_java_with_the_database, refused_with_the_database, host_length_with_the_database 4/4 (45 programs incl. method4mf: answers, run and compiled with the DB, Java/JDBC). oracle.rs now reads <name>.err (run's notes on stderr; MF rules print the assumed-rules note). manual_pages, format_corpus, graph, parser dialects ok; check --workspace --tests 0 warnings. Commit baef00908. progress 100 (all brief steps done)
- 2026-12-22 00:47 procobol-engineer: EC2 down (In use empty, no cargo); review

- 2026-12-22 00:49 pm: verified baef00908 exists, tree clean. Accepted edits outside claims (runtime/ir sql.rs oracle_sqlda, CobolSql.java, native meta.rs VERSION 24, cli tests/oracle.rs). FLOAT (4) under IBM → T0124. Sent to review
- 2026-12-22 00:54 reviewer: verdict on baef00908 (diff vs dbe79c292, read-only): no confirmed bug; mergeable. Checked: description/src/sql.rs oracle_values/oracle_put_row use Repr::Native{d.is_little} only for INTEGER (3) and the 4-byte indicators; Db2 in_sqlda (500/496/492, SQLIND) still WholeBinary; Native{false} == WholeBinary, so IBM-rule tests and method4/method4for/ansifor are unchanged. ir oracle_sqlda: needs("run.byte-order") is the only such call, so the NO_BYTE_ORDER case really tests it; Wrapped->Native keeps the declared byte order (COMP-X stays big-endian). Java: isLittle read from is_little, machineBinary builds NumberKind "Native" which CobolDescription already handles; parity covered since java/tests/sql.rs includes cases.rs and compares interpreter and Java byte for byte, test not in NOT_YET. Test oracle_method_4_integer_byte_order names 10.2 11-3 and GUID-55C667BD, has its own #[test]. meta VERSION 24 justified (postcard field). Docs en/zh/ja same content, CJK spacing ok. compatibility.md needs no change: support per version unchanged; a missing byte-order rule already fails Run::for_programs (byte-order not in SELDOM_NEEDED), so the new refusal is reachable only from tests. Doubts, not blocking: (1) method-4 VARCHAR/VARRAW/LONG VARCHAR/LONG VARRAW (9/15/94/95) buffers read their length field with signed_prefix, always big-endian (G 4-21 PIC S9(4) COMP); Table 11-2 (26) gives PIC X(n) VARYING there and no COMP5 note, so under MF rules this may be the same gap: candidate for T0124 or a sibling, manual search first. (2) the third test case (MF, COMP buffer, D=16777216) asserts only Ok(0), not the output; it still proves the bind read, as OPEN refuses a non-matching answer (answer? in answered). (3) en bullets are unwrapped long lines while the surrounding en list is wrapped: style only. (4) crates/cobaltite-interp/tests/sql/cases.rs.orig is tracked in main since c5bdd0cfd (merge leftover, not this commit): PM may remove it.

- 2026-12-22 00:54 pm: review passed; ready-to-merge (batch 189). Doubt 1 (VARCHAR prefixes) and the stray cases.rs.orig → T0124

- 2026-12-22 01:43 pm: merged in batch 189, main 32e6d1643 pushed

## Result

Commit baef00908 in t0109-method4-byte-order.

- Fix: OracleSqlda.is_little (cobaltite-runtime/src/sql.rs) set from run.byte-order in cobaltite-ir/src/sql.rs (needs("run.byte-order"); today an unknown byte order already refuses every program in Run::for_programs). description/src/sql.rs oracle_values/oracle_put_row read and write INTEGER (3) buffers and the 4-byte indicators as Repr::Native { is_little }. Java CobolSql.java the same (OracleSqlda.isLittle, machineBinary). Db2 in_sqlda untouched (mainframe, big-endian by its manual).
- Second defect found by the MF variant: a COMP-5 SQLDA under MF rules (Repr::Wrapped, size error by picture) refused DESCRIBE's NULL bit in SELDVTYP (-32767). ir oracle_sqlda now maps Wrapped -> Native as it mapped Binary -> WholeBinary.
- Native meta VERSION 23 -> 24 (postcard layout of OracleSqlda changed).
- Tests: crates/cobaltite-interp/tests/sql/cases.rs oracle_method_4_integer_byte_order (IBM COMP; MF COMP-5 with DESCRIBE; MF COMP buffer read as 16777216; no byte-order rule refused), names GUID-55C667BD and 10.2 11-3; run by interp and Java cross-check. apps/cobaltite-cli/tests/oracle/method4mf.{cbl,args,toml,out,err}: method4.cbl with COMP-5 and --dialect mf, against real Oracle (run, compiled, answers, Java). oracle.rs: optional <name>.err.
- method4.cbl, method4for.cbl, ansifor.cbl unchanged: they run with --dialect ibm (big-endian), where COMP is what Figure 11-1 and Table 11-2 say; ansifor uses ANSI descriptors (host variables by USAGE), not the SQLDA.
- Test numbers: interp --test sql 113/113, java --test sql 114/114, description/runtime/ir ok, cli compile compiled_programs_do_what_run_does 1/1, Oracle 4/4, manual_pages/format_corpus/graph/dialects ok, check 0 warnings.
- Docs: docs/{,zh/,ja/}input.md, "More of Method 4": the rule, the COMP-5 SQLDA, tests, and the open question (SQLDA fields read by USAGE: more forgiving than SQLLIB). compatibility.md unchanged: a defect fix, method 4 support per version is the same.
- Open: FLOAT (4) buffers are read as little-endian IEEE (Floating::Short/Long) under every rule set, also IBM where COMP-1 is hexadecimal and the machine big-endian; not in this brief, worth a task. Indicator size: Figure 11-1 has PIC S9(4) COMP, the examples S9(9) COMP; 4 bytes kept (already documented).

## Notes for others
- To PM: touched outside claims (none claimed by a running task for this purpose): crates/cobaltite-runtime/src/sql.rs (field), crates/cobaltite-ir/src/sql.rs (oracle_sqlda only; T0006 claims ir/** for OO lowering only), crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-native/src/meta.rs (VERSION 24; merge conflict likely with any other bump: take the highest + 1), apps/cobaltite-cli/tests/oracle.rs and tests/oracle/method4mf.*.
- To PM: possible follow-up task: method-4 FLOAT (4) byte order / hexadecimal under IBM rules (description/src/sql.rs method4_type).
- To PM: ec2.md registration line was not written (sed anchored on a line already removed); usage logged in ec2.md Log.
