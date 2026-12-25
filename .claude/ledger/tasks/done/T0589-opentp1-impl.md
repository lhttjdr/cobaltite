---
id: T0589
title: "OpenTP1: implement the split proposed in T0066"
owner: runtime-engineer
priority: high
size: S
estimate_h: 4
actual_min: 50
progress: 100
state: merged
worktree: ../koopa-rs-t0589-opentp1
branch: t0589-opentp1
depends: 
claims: OpenTP1 runtime (see T0066 Result)
commits: [0b9349eca, 158723653, e8c395a8f, 22668ec80]
updated: 2026-12-26 02:06
---

## Brief

User named OpenTP1 high (2026-12-21). Implement the split proposed in T0066's Result; check first which part T0470 (subsystems) already holds and do not duplicate. Split further if over 4 h.

## Time
- 2026-12-26 00:50 → 01:19 runtime-engineer (29 min)
- 2026-12-26 01:42 → 01:54 runtime-engineer (12 min)
- 2026-12-26 01:57 → 02:06 runtime-engineer (9 min)

## Log

- 2026-12-25 pm: created from T0578's todo mapping (tasks/T0578-retire-todo-md.md, Result).
- 2026-12-26 00:50 runtime-engineer: started. T0470 is still planned and holds no OpenTP1 work (its "OpenTP1 execution research" is T0066, done), so nothing is duplicated. Took piece 1 of T0066's split (dispatch, refusal table, RPC/ADM/TRN/LCK/LOG); read PCBL0027-0191 from itpfdoc (HTML pages, local copies in the session scratchpad only).
- 2026-12-26 01:00 runtime-engineer: cobaltite-description/src/opentp1.rs (table PROGRAMS 40, REQUESTS 29, Session, execute) reusing mq::Arguments; interp/src/opentp1.rs (call_opentp1 after call_mq, pre-run refused_call incl. EBCDIC); native refuses [opentp1] before start; Java CobolDescription refuses "opentp1".
- 2026-12-26 01:10 runtime-engineer: EC2: check workspace --tests 0 warnings; cli --test opentp1 9/9 (compiled test ran, no Skipped); java --test descriptions 4/4; rules manual_pages 3/3 (11 PCBL lines dropped from manual_pages_exempt.tsv, now named by code); description 64+13 green.
- 2026-12-26 01:15 runtime-engineer: commit 0b9349eca (code, tests, docs en/zh/ja input/README.md#opentp1, compatibility row). progress 100% of this task's scope (piece 1 + split of the rest below).
- 2026-12-26 01:19 runtime-engineer: self-check found two refusals (short parameter, no binary item at a COMP field) without a test; added, cli opentp1 9/9; commit 158723653. state review.
- 2026-12-26 01:54 runtime-engineer: took over the uncommitted work of the interrupted agent and finished the review fixes; commit e8c395a8f, progress 100% (4 MUST-FIX items and the Minor line).
  1. CLOSE after a failed OPEN 00000 (PCBL0115); OPEN again after a failed OPEN 00302 (PCBL0124, "すでに呼び出しています").
  2. UTP001-UTP005 (new area opentp1, scope OPENTP1), each tested at its place at default, unguaranteed and measured. Search: docs/evidence/README.md#hitachi-opentp1-points (en/zh/ja). Google 429, DuckDuckGo captcha, Bing irrelevant results; Yahoo! JAPAN answered.
  3. COMPLETE again 01833 (PCBL0034).
  4. 00367 implemented: PCBL0114 (2) confirms it; PROG0043 of 3000-3-D51-A0 says how the chain ends (end of the transaction, or C = 0 to the group).
  Minor: short data name J is UTP005 with a test; RELALL/RELNAME 00455, LOG F = 0 01900, empty names and I = 0 00301 tested.
- 2026-12-26 01:54 runtime-engineer: EC2: check --workspace --tests 0 warnings; cli opentp1 12/12, cli unspecified 11/11; java unspecified 2/2, descriptions 4/4; rules manual_pages 3/3, unspecified 21/21, docs_contents 3/3; description 64+13. After the upload only a comment in opentp1.rs (module header) was reworded.
- 2026-12-26 02:06 runtime-engineer: re-review fix, commit 22668ec80. PCBL0114 (8) read: it lists 00311, 00317, 00319, 00326; 00323 to 00325 say in their own entries that the branch rolls back. Commit then 00902, too long 00326 in the transaction, 00319 for no byte or over 1 MB. atomic-update per service group (DEFI0138), default true (DEFI0133). An OPEN which failed counts as called for every program: CALL and LOG after it are UTP001. UTP002 for any request code after CLOSE; UTP004 unknown. Found on the way: the run gave 00311 and others to C = 1, which PCBL0114 (9) says are never given; now refused as a wrong description.
- 2026-12-26 02:06 runtime-engineer: tmphero.org PDFs opened: D55-60 and D54-60 (older editions, same rules); D64-20 has an unreadable text layer, not searched.
- 2026-12-26 02:06 runtime-engineer: EC2: check --workspace --tests 0 warnings; cli opentp1 13/13, unspecified 11/11; java unspecified 2/2, descriptions 4/4; rules manual_pages 3/3, unspecified 21/21, docs_contents 3/3; description 64+13. After that run only the test of an answer over 1 MB and one phrase in the docs were added; opentp1, manual_pages and docs_contents rerun green.

## Result

Commit 0b9349eca in t0589-opentp1. With `[opentp1]` in the description (`atomic-update`, `[[opentp1.services]]` with group/name and answer, answer-hex or status), `cobaltite run` executes:
- CBLDCRPC OPEN/CLOSE/CALL (C = 0, 1, 4, each +32; answers from services; 00301/00302/00309 and a described status) — PCBL0114, PCBL0115, PCBL0124;
- CBLDCADM COMPLETE (01831) — PCBL0034; CBLDCTRN BEGIN/C-COMMIT/C-ROLL/U-COMMIT/U-ROLL/INFO (00905, 00001, 00908) — PCBL0139-0145; CBLDCLCK GET/RELALL/RELNAME (00401, 00455, 00456; TEST locks nothing; end of transaction releases) — PCBL0069-0071; CBLDCLOG PRINT (line "KFCAnnnnn-x PG: text" to the run's messages; 01900, 01901) — PCBL0073.
Refused: whole programs (not yet: DAM, JNL, MCF, RSV, TAM, TPCALL, TPRETURN, TPSVCSTART, TX*; never: ADT, DMB, IST, JUP, PRF, RAP, RTS, UTO, XAT, TPACALL, TPGETRPLY, TPCANCEL, TP(UN)ADVERTISE, TPCONNECT, TPDISCON, TPSEND, TPRECV) before the run by literal CALL, at the call by identifier; the 15 refused request codes at the call; C = 2, +256, > 1 MB, undescribed service; EBCDIC run units before the run; EXEC SQL in the run at the end of a transaction; LOG text > 222 bytes.
Commit 158723653 adds the refusals of a parameter shorter than its layout and of a missing binary item to the tests (self-check).
Tests: apps/cobaltite-cli/tests/opentp1.rs (9 tests: every program and request code of the tables is driven to its refusal; compiled program refusal); crates/cobaltite-java/tests/descriptions.rs java_refuses_opentp1_pcbl0114.

Commit e8c395a8f (review fixes) replaces what is said above on CLOSE, COMPLETE and program errors: see the log of 2026-12-26 01:54.

## Notes for others
- 2026-12-26 02:06 runtime-engineer: T0618 also needs システム定義 3000-3-D52-C0 (DEFI0133) and -D0 (DEFI0138), cited now in code, docs and evidence.
- 2026-12-26 01:54 runtime-engineer, choices to check: (a) OPEN again after a failed OPEN gives 00302 by the literal text of PCBL0124; (b) for 00367 the described services are taken as having the transaction attribute, and a chained CALL whose service has a described status opens no chain; the operand rpc_extend_function is taken as absent (docs/using/input/README.md says the first and the last).
- 2026-12-26 01:54 runtime-engineer: Hitachi published 3000-3-D55-B0 (2026); the 12 pages compared have the same text. reference/ still has A0: a task to fetch B0 may be wanted.
- 2026-12-26 01:54 runtime-engineer: merging: totals of docs/unspecified-behaviour.md (349 points, 573 rows) and Unspecified.java need recounting/regenerating if another branch adds points.
- 2026-12-26 00:49 pm: dispatched from origin/main.
- reviewer: refusals where the program breaks a stated rule without a status code (call before OPEN PCBL0124, after CLOSE / CLOSE before OPEN PCBL0115, COMPLETE twice PCBL0034, CBLDCTRN without atomic-update PCBL0139, parameter count, first parameter < 13 bytes PCBL0027) are treated as program errors against the page, not registered as unspecified points (no "measured" source exists for Hitachi; never compare with Hitachi software). Say if they should be registered instead.
- PM, remaining pieces of T0066's split (each needs its own task; sizes are estimates):
  1. SPP service programs among the sources called by CBLDCRPC('CALL') and CBLDCRSV('MAINLOOP') with service requests in the description (PCBL0029, PCBL0030, PCBL0011, PCBL0129): M, ~3 h (needs a hook in the interpreter's frame to set status/length after the service program returns). high.
  2. CBLDCMCF on TCP/IP (PCBL0074-0105, TCPI0068-0086): M, ~3 h. high.
  3. CBLDCDAM and CBLDCTAM over files of the description (PCBL0038-0048, PCBL0132-0137): M, ~2.5 h. high.
  4. XATMI TPCALL/TPRETURN/TPSVCSTART and TX (PCBL0163-0188), reusing services: S-M, ~2 h. high.
  5. CBLDCJNL('UJPUT') (PCBL0063): S, ~0.5 h; needs a decision where user journals go (a file named in [opentp1]).
  6. Java execution of [opentp1] (parity with run, now refused as not yet): M, ~3 h, medium; native execution: M, ~3 h, low.
  7. Hitachi programs are refused by run as a whole (HITACHI-run.toml) — OpenTP1 now runs only with another dialect's rules (tests use --dialect MF). Real use needs HITACHI execution rules; check whether a task exists. high for OpenTP1 users.
  8. DML (PCBL0149-0161): parser first, then execution: L.
- 2026-12-26 01:19 pm: 0b9349eca+158723653 verified; review dispatched; rest split into T0607-T0613.
- 2026-12-26 01:35 reviewer: review of 0b9349eca+158723653 → MUST-FIX (4 items). Pages checked: PCBL0027, 0034, 0069-0071, 0073, 0114, 0115, 0124, 0139, 0140, 0142, 0144.
  1. opentp1.rs:367-370 (description): CLOSE after an OPEN that failed is refused ("comes before OPEN"). PCBL0115 says to call CLOSE even when OPEN returned an error. OPEN with C=1 (00301, state stays NotOpened) then CLOSE stops the run. Fix: record that OPEN was called (even when it fails) and let CLOSE give 00000/00301; add a test.
  2. Your question, answered from docs/unspecified-behaviour.md "Classes": `undefined` = "the manual ... says that a program must not do it". A rule the page states with no status code is exactly that class, so it must be registered (new prefix for OpenTP1, default refuse, with the search recorded in docs/evidence). Points: a call before OPEN (PCBL0124), a call after CLOSE / OPEN after CLOSE (PCBL0115), CBLDCTRN with atomic-update = false (PCBL0139/0140/0142), wrong parameter count, and a first parameter < 13 bytes or a short layout (PCBL0027 says "データ名のけた数は…変更しないでください…正常に動作しないことがあります"). Not registered: atomic-update missing (the user can give it; it stays a description refusal), and "not executed yet" refusals. Measured has no source for Hitachi; with no recorded choice, unguaranteed also refuses. Each needs a test at the default and at a non-default level (`--unspecified <code>=unguaranteed` still refuses with the code).
  3. COMPLETE twice (opentp1.rs:392-394): PCBL0034 gives 01833 "ユーザサーバが正常開始中，または再開始中ではありません", which describes the server after its start has been reported complete. Either return 01833, or state why it does not apply and register it under item 2.
  4. rpc_call (opentp1.rs:447-482): the run returns 00000 where PCBL0114 gives 00367 ("連鎖RPCを使った場合": a transactional chained RPC, C=4 inside a transaction, then a non-transactional CALL, C+32, to the same server). Scenario: BEGIN; CALL C=4 group G; CALL C=36 group G → 00000, page 00367. Implement 00367 or refuse it, and test it.
  Minor (please do too): untested refusal: an answer longer than data name J but not than I (set_bytes "has N bytes, not M", opentp1.rs:478). Untested status values: RELALL/RELNAME 00455, LOG F<1 01900, CALL with an empty service/group or I<1 00301.
  Doubts (no fix required): in a transaction without +32, an answer longer than I may be 00326 rather than 00309 (PCBL0114 lists both). LOG F>444 is wrong on every OS (01900?) but is refused. The message ID number outside 05000-06999 is accepted. The "short parameter" check measures to the end of the storage area, not the item (args.bytes = argument_range), so a short item followed by other data is executed. That is consistent with MQ, but the Result overstates it. PCBL0147 leaves the exempt list only because a range comment in code names it; the test logic forces this, so it is fine.
  OK: whole-program refusals before the run (literal) and at the call (identifier), each with a test; request-code refusals at the call before anything of it; native and Java refuse before start, with tests; docs en/zh/ja and compatibility row consistent; CJK spacing fine; no todo.md; no vendor comparison; the other status codes match the pages (OPEN 00301/00302, CALL 00302/00301/00309, LCK 00401/00455/00456, TRN 00905/00001/00908, LOG 01900/01901, ADM 01831/01802); the exempt-list drop is correct (stale check forces it).
- 2026-12-26 01:25 pm: review must-fix (4 + minor) sent back to the author.
- 2026-12-26 01:41 pm: agent interrupted when its session ended; changes uncommitted in the worktree. Re-dispatched: continue from the working tree. Box is stopped: do not start it.
- 2026-12-26 01:55 pm: e8c395a8f verified; re-review dispatched.
- 2026-12-26 01:57 rules-reviewer: re-review of e8c395a8f: earlier items fixed; MUST-FIX 2 new.
  1. crates/cobaltite-description/src/opentp1.rs:526-530, 564-574: commit gives 00000 where the page rolls back. PCBL0114 (8): in a transactional request 00311, 00317, 00319, 00323-00326 always roll back; the commit then gives 00902 (PCBL0140, PCBL0144). Failing: status="00319"; BEGIN; CALL C=0; U-COMMIT -> 00000. Also an answer longer than I inside a transaction without +32 gives 00309, then commit 00000; PCBL0114 has 00326 for it. Test at apps/cobaltite-cli/tests/opentp1.rs:248 pins the wrong values. Fix: rollback-only flag, 00326 and 00902; test C-COMMIT, U-COMMIT and +32 (not affected).
  2. 3000-3-D51-A0 (PROG0043, opentp1.rs:299) has no file/README row/SHA256SUMS line in reference/; same for D54-A0, D50-D0, D55-B0. -> moved to T0618.
  Readings: (a) OPEN after a failed OPEN 00302 acceptable, but CALL then also gives 00302 (PCBL0114 "OPEN not called") and LOG 01901: "called" is read two ways; state it in the docs or register both under UTP001, and test LOG. (b) 00367/item 1 assume the transaction attribute; PROG0061: an SPP without it never joins. Add an optional atomic-update per service.
  Non-blocking: UTP004 should be class unknown; answer="" gives 00000 length 0, PCBL0114 00319 for answer length < 1; tmphero.org hits not opened; wrong request code after CLOSE untested.
- 2026-12-26 01:57 pm: sent back to the author (item 1, readings, non-blocking); item 2 is T0618.
- 2026-12-26 02:06 pm: 22668ec80 verified; re-review dispatched.
- 2026-12-26 02:07 rules-reviewer: 22668ec80 PASS. pm: ready-to-merge, with or after T0618 (manuals it cites).
- 2026-12-26 02:40 pm: merged in batch 277 (main c89bf5c76).
