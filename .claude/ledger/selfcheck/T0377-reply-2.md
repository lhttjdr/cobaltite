# T0377, reply to review 2 (commit cca3b684d, branch t0377-evidence-2, on 3371a7131)

(1) RAD-071 has BY VALUE, GIVING and RETURNING of each statement, classes and objects; RAD-072 has RETURN-CODE and the other registers, COMP-6, EXHIBIT.
(2) Guide in en, zh, ja: EXIT PROGRAM, STOP RUN, CALL and the header; COMP-6.
(3) "Others can differ" in en, zh, ja; the comment above byte-order in MF-run.toml too.
(4) URR030 is line 447. All lines of URR026 to URR039 compared: URR027 and URR028 were wrong too (40, 43).
List: selfcheck/T0377-matrix.tsv, 55 lines. It showed places without a hook, now hooked: WHENEVER ... DO CALL and entryCallback (program-names); EXEC SQL VAR of a VARCHAR type, ALLOCATE DESCRIPTOR, SQL TYPE with a length, GEN-SQLCA (byte-order). RM GIVING was told for no reason. New rows RAD-074, RAD-075. LENGTH OF is settled: 9(9), HRLHLHCLANU020.

Tests
- Run on this machine: cobaltite-rules whole (before the last correction of a citation in RAD-074), docs on the commit, check of cobaltite-interp: green.
- unsettled_parts_of_the_run_rules (micro_focus.rs): ran once in the pool; of its first two tables one row was wrong (UNSIGNED-LONG is no usage of Micro Focus; now BINARY-LONG UNSIGNED). The corrected test has NOT run.
- unsettled_parts_of_the_run_rules_in_sql_... (sql.rs): has NOT passed yet; its programs were corrected after a failed run. RAD-074 rests on it.
- byte_order_is_not_told_for_giving_by_reference (rm_cobol.rs): passed in the pool.
- NOT run: everything else tests-for.py names, Oracle (.err of programs with VAR or a descriptor have byte-order already; none has DO CALL), Java, compiled.
