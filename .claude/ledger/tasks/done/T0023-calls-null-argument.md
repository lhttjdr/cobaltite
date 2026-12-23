---
id: T0023
title: "CALL ... USING NULL without BY VALUE: which dialects, what is passed"
owner: procobol-engineer
state: merged
priority: high (Pro*COBOL/MF; raised 2026-12-23 after the user asked to raise similar tasks)
size: M
estimate_h: 1.5
actual_min: 72
progress: 100
started: 2026-12-23 06:54
finished: 2026-12-23 08:07
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0023-call-using-null
branch: t0023-call-using-null
depends: []
claims:
  - docs/evidence.md (+zh, ja)
  - crates/cobaltite-ir/src/calls.rs
  - crates/cobaltite-ir/src/lower.rs (first value of SQL handles only; T0276 merged)
  - crates/cobaltite-rules/src/{lib,file}.rs (calls.null-arguments) and rules/{GC,GC+COBOL85,ISO1985,MF,IBM,FUJITSU,HITACHI,RM}.toml
  - SQLROWIDGET runtime routine (description sql.rs rowid_get/context_in, interp sql.rs call_oracle, native sql.rs cbl_oracle_call, llvm emit/sql.rs oracle_call)
  - tests for CALL USING NULL (interp pointers.rs, sql/cases.rs; java tests sql.rs, pointers.rs; cli tests compile/sql-oracle-rowid-*, oracle/rowidget-default, oracle.rs REFUSED_IN_JAVA)
  - docs input.md, compatibility.md, compatibility-notes.md, java.md, todo.md (+zh, ja)
  - cobaltite-java src/calls.rs (OMITTED message), src/sql.rs (sqllib refusal)
evidence:
  - Pro*COBOL Programmer's Guide 10.2, 4-26/4-27; 26ai 4.8.1
  - MF HRLHLHPDF804 (VC/ED 4.0-11.0; ED 2.1, SE 6.0), HRLHLHCLANU014F004
  - IBM Enterprise COBOL 6.4 LR, CALL statement pp. 318-322; COBOL for Linux x86 1.2
  - Fujitsu NetCOBOL 12.2 LR 6.4.6
  - ISO/IEC 1989 CD 1.2 (2009) 8.4.2.10.2
  - cobc 3.2 measured 2026-12-23
commits: [fc20009de, e9dad9eba, 4efc911c0]
updated: 2026-12-23 08:59
---

## Brief

todo.md "Calls": `CALL "SQLROWIDGET" USING NULL rowid` (Pro*COBOL Guide 10.2, 4-27) is refused (passed_pointer in crates/cobaltite-ir/src/calls.rs). Find which dialects allow NULL without BY VALUE and what the callee gets (null address or address of a null pointer). The IBM and Micro Focus CALL pages are not here: find them. Then hand over to runtime-engineer.

## Time
- 2026-12-23 06:54 → 07:35 procobol-engineer (41 min)
- 2026-12-23 07:44 → 08:07 procobol-engineer (23 min)
- 2026-12-23 08:51 → 08:59 procobol-engineer (8 min)
- 2026-12-23 07:37 → 07:43 rules-reviewer (6 min)
- 2026-12-23 08:07 → 08:09 rules-reviewer (2 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 06:54 procobol-engineer: started in worktree koopa-rs-t0023-call-using-null (at 07300ab95, main 626fdc19d + ledger)
- 2026-12-23 07:00 research: Pro*COBOL 10.2 4-27 / 26ai 4.8.1: NULL for default context, and "if your compiler does not allow NULL" BY VALUE S9(9) COMP 0 => callee gets a null address. MF HRLHLHPDF804 (VC/ED 4.0-11.0 ja; ED 2.1/SE 6.0 en): literal-3/4/5 not figurative; NULL is figurative (HRLHLHCLANU014F004); OMITTED = null address. IBM 6.4 LR CALL: BY CONTENT literal except NULL, BY VALUE literal list without NULL. Fujitsu 12.2 6.4.6: none. ISO CD 2009 8.4.2.10.2: only prototype-format CALL. The MF CALL pages ARE in reference/ (todo said not).
- 2026-12-23 07:05 cobc 3.2 measured (-std default/mf/ibm/cobol2014/rm): NULL, NULLS, BY REFERENCE NULL, BY CONTENT NULL -> callee ADDRESS OF param = NULL; BY VALUE NULL -> C compile error (except -std=rm).
- 2026-12-23 07:15 implemented: IR null_argument (GC: Passing::Omitted null address; GC BY VALUE, MF, IBM-pointer dialects refused with pages); SQLROWIDGET default context: null address (OMITTED/NULL) or 0 BY VALUE in interp + native (cbl_oracle_call gets a `passing` bitmask); rowid_get(Option<u64>); Java refuses (translation) with reason; CobolSql.java: only the context_in message text aligned (lines ~4442-4445, far from T0286's ~6310 hunk).
- 2026-12-23 07:17 docs en/zh/ja: compatibility (new section + footnote 17), compatibility-notes, input (#sqlrowidget), java.md, evidence.md; todo item removed. Size grew from research to implementation across interp/native/java: new estimate of the remaining work 1 h (total ~2.5 h).
- 2026-12-23 07:25 EC2: cargo check --locked --workspace --tests: 0 warnings, 0 errors. Progress 75% (code+docs written, check green; related tests left).

- 2026-12-23 07:27 old box ended at its 3 h limit mid-run; GC compile test sql-oracle-rowid-null dropped (`cobaltite compile --dialect gc` refuses `01 MY-ROWID SQL-ROWID`: GC+Pro*COBOL not a supported combination); oracle program switched to --dialect ibm (MF would need a guessed .err of assumed rules).
- 2026-12-23 07:34 new box: interp --test pointers 16/16, --test sql 127/127; description lib 26/26; java --test sql 129/129, --test pointers 14/14; rules manual_pages 2/2; cli --test compile 12/12 (no Skipped); oracle-test.sh with_the_database: cli oracle 4/4 (incl. rowidget-default, Java refusal). check --workspace --tests 0 warnings. Commit fc20009de.
- 2026-12-23 07:42 rules-reviewer: review of fc20009de (read-only, no build). Evidence checked in reference/: MF HRLHLHPDF804 (VC 11.0 ja: literal-3/4/5 not figurative; OMITTED = null address = BY VALUE 0), IBM 6.4 LR p. 321 ("except ALL literal or NULL/NULLS"), NetCOBOL 12.2 6.4.6 literal-2, ISO CD 2009 8.4.2.10.2: all as cited. cobc measurement recorded in docs/evidence.md (en/zh/ja). Java message of sqllibContext byte-equal with context_in; NOT_YET/REFUSED_IN_JAVA justified (calls.rs refuses OMITTED at :412 before sqllib at :449; sqllib refuses BY VALUE). Native/LLVM: OMITTED/NULL emit null ptr, len 0, never read (passed[0]==Omitted -> None; ROWID Omitted -> ctx.fail, which is `-> !`). Docs en/zh/ja present, CJK spacing fine, todo item removed. No Cargo changes; #[test] attributes intact.
- 2026-12-23 07:42 rules-reviewer: FINDING 1 (medium, confirmed): ISO1985.toml extends GC and GC+COBOL85.toml sets no `pointers`, so both inherit Pointers::GnuCobol and null_argument (crates/cobaltite-ir/src/calls.rs:698) accepts NULL as a null address. cobc 3.2 -std=cobol85 refuses it (measured 07:40: "'NULL' is not defined, but is a reserved word in another dialect"); docs/compatibility.md "the others" row says ISO refuses. The measurement list (default, mf, ibm, cobol2014, rm) missed cobol85; mvs, gcos, cobol2002, bs2000 measured now and pass a null address (NONE ABCD), acu and realia compile. Fix: a rule (or condition) that refuses for ISO1985 and GC+COBOL85, with tests.
- 2026-12-23 07:42 rules-reviewer: FINDING 2 (medium): the one form the guide shows, `CALL "SQLROWIDGET" USING NULL rowid`, is accepted only with GnuCOBOL rules, yet no test runs it (interp sql tests use IBM/MF; GC compile test dropped because compile --dialect gc refuses SQL-ROWID, cause not found by the author; I could not find it by reading either: Cobol.kg:3900 takes sqlPseudotype for every dialect, storage.rs sizes it 8 for GC). docs/input.md#sqlrowidget claims it works there. Either test it (interp with GC rules) or find and record why GC + SQL-ROWID is refused, and then say in input.md that the NULL form is not reachable.
- 2026-12-23 07:42 rules-reviewer: FINDING 3 (low): tests/compile/sql-oracle-rowid-default has no .shows; compiled_differs (compile.rs:106-148) passes when run and the compiled program fail with the same text. Add a .shows with UPDATED/DELETED lines so the new native bitmask path is pinned on its own.
- 2026-12-23 07:42 rules-reviewer: FINDING 4 (low): the NetCOBOL and "the others" refusals in the new table are not pinned by a test (null_as_an_argument_of_call checks GC, IBM, MF only); Fujitsu, Hitachi, RM go through the Pointers::Ibm arm (SELDOM_NEEDED), whose message names IBM/Fujitsu/ISO only.
- 2026-12-23 07:42 rules-reviewer: DOUBTS: (a) OMITTED is taken as the default context in every dialect (interp sql.rs oracle_context, native), while docs name only MF's OMITTED; IBM LR says only "no argument is passed" - no page for IBM/GC null address in the docs. (b) native cbl_oracle_call: arguments after the 32nd lose their OMITTED bit and are kept with a null ptr for non-SQLROWIDGET routines; harmless today (count check fails first), note only.
- 2026-12-23 07:55 review round: new rule `calls.null-arguments` (null-address | refused | pointer-by-content), in KEYS; GC null-address (measured), GC+COBOL85 and ISO1985 refused (cobc -std=cobol85; ANSI X3.23-1985 IV-10), MF/IBM/FUJITSU/HITACHI refused (manual), RM pointer-by-content (RM LRM 2nd ed. pp. 26, 145, 281, 282: NULL allowed in CALL USING, BY CONTENT as a 24-byte pointer whose fields are not told -> not supported). IR null_argument follows the rule, message by syntax family.
- 2026-12-23 07:58 finding 2 cause found: not the parser; `cobaltite run/compile --dialect gc` lowers a first value for every item without VALUE (FirstValue::Initialized), and SQL handles (Kind::Pointer) went to cleared_value (SPACE/ZERO into a pointer -> unsupported(node) = "not supported: 01 MY-ROWID SQL-ROWID."). Fixed at the source in ir lower.rs (`is_sql_handle`, also in INIT-BY-TYPE by_type): handles start null as pointers. lower.rs: T0276 is merged (batch 214), no running task claims it.
- 2026-12-23 08:00 cobc 3.2 measured: mvs, gcos, cobol2002, bs2000, acu, realia (DISPLAY UPON SYSOUT), mf-strict null address; cobol85, xopen refuse; ibm-strict takes USING NULL, refuses BY CONTENT NULL. Recorded in evidence.md en/zh/ja.
- 2026-12-23 08:02 doubt (a): IBM page found: Enterprise COBOL 6.4 Programming Guide "Testing for OMITTED arguments" p. 567 (callee finds ADDRESS OF = NULL); RM LRM p. 281 (OMITTED operands have a null address). Cited in tests/docs; IBM OMITTED case added to sqlrowidget_in_the_default_context_of_pro_cobol. Fujitsu (OMITTED only in INVOKE, 12.2 LR) and Hitachi (no OMITTED) have no CALL OMITTED, yet the grammar takes it for them (%except ISO<2002): outside T0023, noted under Open.
- 2026-12-23 08:04 tests added: pointers null_as_an_argument_of_call covers GC, GC+COBOL85, ISO1985, IBM, MF, Fujitsu(64), Hitachi(64), RM, rules without the key; sql cases GC NULL + GC BY VALUE + IBM OMITTED; compile sql-oracle-rowid-null-gc (+.shows) and .shows for sql-oracle-rowid-default (program now shows UPDATED/DELETED only at SQLCODE 0; other-sql removed so a wrong ROWID cannot pass). Docs en/zh/ja: compatibility table (rows GC cobol85/ISO 1985, Hitachi, RM, others), input.md#sqlrowidget, evidence.md. Progress 80% (code+docs done; test run on EC2 in progress).
- 2026-12-23 08:06 EC2: check --workspace --tests 0 warnings 0 errors; interp pointers 16/16, sql 127/127; rules files 15/15, manual_pages 2/2 (whole cobaltite-rules 65+ green in the run before); java sql 129/129, pointers 14/14; cli compile 12/12, no Skipped (incl. sql-oracle-rowid-null-gc and the .shows). Not run: oracle-test.sh (Oracle path unchanged this round; lower.rs change only affects items without VALUE under first-value rules). Commit e9dad9eba. Progress 100%.
- 2026-12-23 08:09 rules-reviewer: re-review of e9dad9eba (read-only): verdict merge. (1) calls.null-arguments: GC null-address, GC+COBOL85 and ISO1985 refused (overrides GC; tested via Rules::load GC+GC+COBOL85 and Rules::of(Iso1985)), MF/IBM/FUJITSU(64)/HITACHI(64) refused, RM pointer-by-content, None -> not supported; every row tested in pointers.rs. (2) lower.rs is_sql_handle = sql_pseudo except Context; only those items skip first-value clearing / get zero bytes in INIT-BY-TYPE, as pointers already do; ordinary GC items untouched. (3) GC USING NULL tested in interp (GNUCOBOL flag) and compile sql-oracle-rowid-null-gc; .shows pin UPDATED/DELETED and !SQLCODE/!not supported; other-sql removed so a wrong ROWID fails. (4) RM 12 LR checked: NULL allowed "in the USING phrase of the CALL statement", literal BY CONTENT, pointer "a 24-byte structure ... implementation-dependent", OMITTED null address: not supported is right (callee would get the address of a pointer, not a null address). (5) GC rules with another dialect's syntax/null_arguments: sound as a unit test of the rule value and message; a real run of those dialects can only refuse earlier. (6) IBM PG 6.4 p. 567 "Testing for OMITTED arguments" says what is cited.
- 2026-12-23 08:09 rules-reviewer: low notes, not blocking: (a) Hitachi without BY VALUE is worded as a language rule ("NULL cannot be ...", table "refused: a constant is passed only BY VALUE") though the 標準仕様編 CALL page (10.8.4) is not in reference/; 16.3.2 covers only BY VALUE. Better "not supported: page not here" for the non-BY VALUE case. (b) null_argument's `_` arm gives the COBOL 85 message to any refused rule set whose syntax is not MF/IBM/FUJITSU/HITACHI (GC+COBOL85 reaches it as syntax GC); a --rules file with refused would get that text.
- 2026-12-23 08:59 batch 216 red: java tests/files_and_calls.rs:494 expected the old exact text "CALL with OMITTED"; fixed to the new text. Other Java tests match by contains. EC2: whole cobaltite-java package green (20 binaries, 0 failed). Commit 4efc911c0.
## Result

- NULL in CALL USING is the rule `calls.null-arguments`: GnuCOBOL passes a null address (cobc 3.2: default, mf, mf-strict, ibm, mvs, gcos, cobol2002, cobol2014, bs2000, acu, realia, rm); GC+COBOL85 and ISO1985 refuse it (cobc -std=cobol85/xopen; ANSI 85 IV-10); MF, IBM, NetCOBOL, Hitachi (16.3.2) refuse with pages; RM/COBOL allows it but passes a 24-byte pointer BY CONTENT whose fields are not told (LRM pp. 26, 145, 282) -> not supported; rules without the key -> not supported. Tests in interp pointers.rs for every row.
- GC + SQL-ROWID refusal was a defect: first values of Pro*COBOL handles went to SPACE/ZERO clearing; fixed in ir lower.rs (`is_sql_handle`). The guide's `CALL "SQLROWIDGET" USING NULL rowid` now runs with GnuCOBOL (interp case + compile sql-oracle-rowid-null-gc with .shows).
- SQLROWIDGET default context: null address (NULL where allowed, OMITTED: MF HRLHLHPDF804, IBM Programming Guide 6.4 p. 567, RM p. 281, cobc measured) or 0 BY VALUE (G 10.2 4-27); interp + compiled; Java refuses (T0296). Tested against Oracle Database Free in round 1.
- Commits fc20009de, e9dad9eba on t0023-call-using-null.
- Open: the grammar takes CALL ... OMITTED for Fujitsu and Hitachi, whose manuals have no OMITTED in CALL (NetCOBOL 12.2: only INVOKE); outside T0023, candidate follow-up.

## Notes for others
- 2026-12-23 06:54 pm: raised to high.
- 2026-12-23 06:54 pm: dispatched from main 626fdc19d.
- 2026-12-23 07:18 T0023 -> T0286/PM: I changed one message string (and its javadoc) in crates/cobaltite-java/src/CobolSql.java `sqllibContext` (~lines 4442-4445) so that Java stays byte-equal with Rust's `context_in`; no other CobolSql change. Follow-up (not done): Java default context for SQLROWIDGET needs `CobolSql.sqllib` to learn how an argument is passed (BY VALUE / OMITTED).
- 2026-12-23 07:37 pm: fc20009de verified (trailer, clean); rules-reviewer dispatched. Follow-up T0296 for the Java default context.
- 2026-12-23 07:42 pm: review back; sent to the author: refuse NULL in ISO1985 and GC+COBOL85; find the cause of the GC SQL-ROWID refusal (fix it or record it); .shows file; NetCOBOL and others tests; OMITTED pages.
- 2026-12-23 08:07 pm: e9dad9eba verified; re-review sent. Follow-up candidate: grammar takes CALL ... OMITTED for Fujitsu/Hitachi without manual support (T0297).
- 2026-12-23 08:09 pm: re-review passed (e9dad9eba); ready for batch 216. Two low notes moved to T0297.
- 2026-12-23 08:57 pm: batch 216 red: java files_and_calls values_and_returning still expects the old refusal text (calls.rs:416 changed in fc20009de); sent back for the one-line fix. T0283 green in that run.
- 2026-12-23 09:00 pm: 4efc911c0 verified; ready; batch 216 rerun.
- 2026-12-23 09:07 pm: merged in batch 216 (main be2c74869, pushed).
