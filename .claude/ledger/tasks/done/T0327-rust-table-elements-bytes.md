---
id: T0327
title: "Rust: PL/SQL host-table elements set by a block at an exact database come as characters (X'FF' -> U+FFFD silently)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 13
progress: 100
state: merged
worktree: ../koopa-rs-t0327-table-elements-bytes
branch: t0327-table-elements-bytes
depends: [T0282, T0314]
claims: [crates/cobaltite-description sql oracle.rs (Bound::Table elements), sql receive of table elements, apps/cobaltite-cli tests/oracle samples and lists, docs input.md compatibility.md en/zh/ja]
evidence: [GUID-372A5104; Pro*COBOL 12.2 4-33, 4-34]
commits: [9992abb90, 4cc3a7b1a]
updated: 2026-12-23 12:50
---

## Brief

From T0314 Open (tasks/T0314-sql-bytes-s4c-fetch.md, Result "Review round 1"): at a database whose set equals NLS_LANG (`exact`), PL/SQL host-table elements set by a block are taken as characters in Rust, so X'FF' silently becomes U+FFFD. Take them as the bytes OCI gives (like the other CHAR data since T0271), or refuse when the bytes are unknown. Java already refuses (tableTexts); once Rust is right, restore a common test (run/compiled/Java the same or both refuse). Branch from main after T0282 and T0314 merge. Done: Oracle tests on EC2, 0 warnings, docs en/zh/ja, committed.

## Time
- 2026-12-23 12:37 → 12:50 procobol-engineer (13 min)

## Log

- 2026-12-23 pm: created from T0314 Open.
- 2026-12-23 12:45 procobol-engineer: merged t0282 (9992abb90; conflicts only in compatibility.md en/zh/ja, kept both bullets). Oracle back end already returns table elements as bytes (Bound::Table Chars, table_sets Value::Chars when exact); reproducing with a new sample on EC2.
- 2026-12-23 12:47 procobol-engineer: repro (AL32UTF8, run): with PICX=CHARF the element is CHAR(2000), padded by the block, refused as too long ("the block gives "あ�   …(2000 bytes)" to :V-TAB(1), which has 6 bytes"); the U+FFFD is only the shown text of the message, the bytes are E3 81 82 FF. That padding is the known CHAR(2000) gap (docs/input.md host tables in blocks, todo item 40), not this task. With PICX=VARCHAR2 run gives X'E38182FF2020': no Rust defect. Interpreter beside the database refuses ("the Oracle client gave a text which is not UTF-8"). Java refused first with ORA-17041 (table used twice in the block); block rewritten to use the table once, then Java refuses via tableTexts.
- 2026-12-23 12:50 procobol-engineer: committed 4cc3a7b1a. EC2: cli --features oracle --test oracle --include-ignored 10/10 (59 programs in Java); description --features oracle 43/43; interp --test sql 139/139; manual_pages 3/3; check --workspace --tests 0 warnings. progress 100 (repro, tests, docs done).

## Result

- No product code change needed: the Rust Oracle back end already gives elements of PL/SQL host tables set by a block as the bytes of the connection (oracle.rs `array_value_bytes` -> `Bound::Table` Chars -> `table_sets` Value::Chars when exact). The T0314 observation was the CHAR(2000) padding of a PICX=CHARF element (known gap, todo item 40) whose message shows X'FF' as U+FFFD.
- Commits (branch t0327-table-elements-bytes): 9992abb90 merge of t0282 (compatibility.md en/zh/ja: both bullets kept); 4cc3a7b1a tests + docs.
- Tests added: tests/oracle/samecharset-table.{cbl,args,database,out} (AL32UTF8, PICX=VARCHAR2; run and compiled get X'E38182FF2020'; an element sent as あい comes back as it went; REFUSED_IN_JAVA "so that the bytes are not known", via tableTexts); tests/oracle-refused/samecharset-table-interpreter (interpreter beside the database refuses: "the Oracle client gave a text which is not UTF-8").
- Docs: input.md en/zh/ja (sub-bullet under "The same character set as the database"); java.md en/zh/ja (the tableTexts refusal now has a test; removed the wrong claim that run takes the elements as characters). compatibility.md unchanged (no support change).
- Open: the interpreter's refusal message ("the Oracle client gave a text which is not UTF-8") is accurate but terse compared with the scalar case ("so that the bytes are not known"); a possible polish, not done.

## Notes for others
- 2026-12-23 12:50 procobol-engineer → pm: I edited docs/java.md, docs/zh/java.md, docs/ja/java.md (outside my claims): one sentence about the tableTexts test, which had become false. T0323 (Java) may touch java.md too; expect a small merge there.

## Notes for others
- 2026-12-23 12:37 pm: dispatched from t0293-sql-bytes-s5 1f934bdaa (+ merge of t0282 8cd112b19 as first step).
- 2026-12-23 12:51 pm: 9992abb90 4cc3a7b1a verified (trailers, clean, no disallowed wording). No product defect: Rust already keeps the bytes; T0314 saw the CHARF CHAR(2000) padding (todo 40). Common test added, java.md corrected. Tests and docs only: no separate review. ready-to-merge, batch 226.
- 2026-12-23 13:07 pm: merged in batch 226 (main a9d624e4b, 3011/0).
