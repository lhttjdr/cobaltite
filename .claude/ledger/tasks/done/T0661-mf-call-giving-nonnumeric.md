---
id: T0661
title: Micro Focus - CALL ... GIVING/RETURNING of a nonnumeric item with convention 0 is refused
state: merged
worktree: ../koopa-rs-t0595-callconv-1024
branch: t0595-callconv-1024
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.7
actual_min: 71
progress: 100
claims: as T0595, and crates/cobaltite-interp/tests/{micro_focus,ebcdic,description_texts_in_source_encoding}.rs, apps/cobaltite-cli/tests/compile/returning-{nonnumeric,object,storage,storage-invoke,nchar}-mf.*, crates/cobaltite-interp/src/{pointers,objects,objects/asking,objects/iterating,objects/sorted}.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-llvm/src/emit.rs, crates/cobaltite-native/src/described.rs, crates/cobaltite-java/src/{areas,calls,lib,objects,pointers,sharing}.rs, crates/cobaltite-java/tests/{micro_focus,objects}.rs
started: 2026-12-26 11:31
updated: 2026-12-26 15:03
commits: 6cc78a7ec, 89665d51c
depends: [T0595]
---

## Brief

A header with a nonnumeric RETURNING item is accepted with convention 0, but no COBOL CALL can take its value: refused today. HRLHLHPDF804 and HRLHLHPDF620S007 speak for allowing it, sjz1742952238557 (moving from RM/COBOL) against it ("must have a numeric RETURNING/GIVING argument"). See docs/evidence (T0595, convention 0). Weigh the pages of all versions; then execute it where both sides match in size and type (run, native, Java), or keep the refusal with both pages in the message, or a registered point. See also T0657 (prototypes).

## Log

- 2026-12-26 15:00 runtime-engineer: compiled and tested on EC2, committed 6cc78a7ec (one commit for T0595 and T0661); details in Result.
- 2026-12-26 11:30 pm: created from T0595.
- 2026-12-26 11:31 pm: dispatched to the agent of T0595, same worktree (batch 281).
- 2026-12-26 11:34: pages weighed: no version of the Language Reference has a rule for the class (HRLHLHPDF804, 907, 602, 620S007, 620S008); only the migration page sjz1742952238557 wants a number. Decision: executed.
- 2026-12-26 11:43: written: run, native, Java, new point UCA022, tests, docs in three languages. Nothing compiled or run; progress 80 = all but the EC2 round.
- 2026-12-26 12:06: review points done in code, tests and docs (storage of the returning item shared in run and compiled programs, copied in and out in Java; INVOKE; UCA022 `searched`; OCCURS DEPENDING ON; NCHAR and NATIONAL). Nothing compiled or run; progress 85 = all but the EC2 round, which has more to find now.
- 2026-12-26 12:16: second review done in Java: occurrence held before the call, storage shared through sharing.rs, object references refused only where it can tell. Nothing compiled or run.
- 2026-12-26 12:21: third review done in Java: a recursive call reads and takes views of all it gives first; INVOKE target; subscript range. Nothing compiled or run.
- 2026-12-26 12:22: test for share_passed_on alone added (recursive_programs_keep_what_a_shared_parameter_changed_hrlhlhpdf307_hrlhlhpdfx02 in micro_focus.rs of cobaltite-java); patch mf-281/T0661-review3-test.patch, on top of T0661-review3.patch. Not run.

## Time

- 2026-12-26 14:33 → 2026-12-26 15:00 runtime-engineer (EC2, both tasks together 27 min; 19 min here)
- 2026-12-26 11:31 → 2026-12-26 11:43 runtime-engineer (12 min)
- 2026-12-26 11:44 → 2026-12-26 11:45 reviewer (1 min)
- 2026-12-26 11:46 → 2026-12-26 12:06 runtime-engineer (20 min)
- 2026-12-26 12:06 → 2026-12-26 12:10 reviewer (4 min)
- 2026-12-26 12:10 → 2026-12-26 12:16 runtime-engineer (6 min)
- 2026-12-26 12:17 → 2026-12-26 12:19 reviewer (2 min)
- 2026-12-26 12:19 → 2026-12-26 12:21 runtime-engineer (2 min)
- 2026-12-26 12:22 → 2026-12-26 12:22 runtime-engineer (1 min)
- 2026-12-26 12:22 → 2026-12-26 12:24 reviewer (2 min)
- 2026-12-26 15:01 → 2026-12-26 15:03 reviewer (2 min)

## Result

State (2026-12-26 15:00): review. Commit 6cc78a7ec holds T0595 and T0661, as T0661 rewrote lines of T0595. The text below is from before anything was compiled.

- `cargo check --workspace --tests`: 0 warnings. rules, ir, description, semantics, llvm, native, interp, java (all tests of each): 2612 passed, 0 failed, 6 ignored. cobaltite-cli compile, unspecified, graph, opentp1: 125 passed, 0 failed, 2 ignored. No golden, NIST or real database run.
- The first run had 8 failures in 7 tests, and 2 compile errors (the names `view` and `held` in Java's calls.rs existed already; now `shared_view`, `held_place`).
- Behaviour changed since the fourth review:
  1. crates/cobaltite-ir/src/calls.rs:686: an object reference after RETURNING or GIVING of a CALL was refused by the lowering ("which only SET, INVOKE and conditions can have"), against HRLHLHPDF620S008 and our docs. It is executed now, run and compiled; Java refuses it with its own message, as reviewed. With 1024 it is taken as the first parameter too (test: object_references_with_the_standard_convention_…, commit 89665d51c).
  2. crates/cobaltite-description/src/given.rs:100 and crates/cobaltite-java/src/CobolDescription.java:2718: the description of the input cannot give an object reference a text or a number, which would be the number of an object. This also holds for parameters. Tests: micro_focus_conventions.rs described_programs_…, java/tests/sql.rs description_parameters_….
- Tests only: the case of COMP-2 in the_item_of_returning_is_that_of_the_call_… runs with UAR001=unguaranteed, as it compares.

State: blocked, needs EC2 (code first). Nothing was compiled or run. Uncommitted in the worktree, on top of T0595. Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/mf-281/T0661.patch (applies on T0595.patch).

- A nonnumeric item after GIVING or RETURNING of a CALL with convention 0 is executed; size and type are checked as for numbers, with the messages there were.
- It gets the bytes of the item of the header (cobaltite_ir::returns_bytes): a MOVE would edit X/XX again. INVOKE uses the same code, so a method which returns an edited item changes too.
- UCA022 (undefined, refused at every level, before the run): a nonnumeric item larger than the system area. An item with OCCURS DEPENDING ON is refused too.
- Java: national and DBCS items and object references are refused, and differing descriptions as before.
- Inventory: UCA007 is no point any more; 642 rows, 388 points.

EC2 commands: 1, 2 and 5 of T0595's Result as they are; for 3 add `--test ebcdic --test description_texts_in_source_encoding`; for 4 add `--test files_and_calls --test messages_in_source_encoding`. Then `cargo test -p cobaltite-rules --test manual_pages` is part of 2.

Open:
- A numeric item of a header which is larger than the system area is still accepted (as on main), though HRLHLHDPF602 warns of it.
- A note of HRLHLHDPF602 has the returning item in the storage of the caller; here it is in the called program (as for numbers).
- By reading, routines of the run-time system (CBLTDLI, MQ, SQLADR, …) ignore RETURNING of the CALL, for numbers as well.
- 2026-12-26 11:43 pm: written; sent to review.

### After the review (2026-12-26 12:06)

State: blocked, needs EC2. Nothing was compiled or run. Uncommitted. Patch on top of the reviewed state: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/mf-281/T0661-review.patch (applies on T0661-before-review.patch; full.patch is all of the worktree). This replaces what is said above of the storage, `returns_bytes`, INVOKE and OCCURS DEPENDING ON.

- Storage (HRLHLHDPF602; HRLHLHPDF307 says the same in the versions from Net Express 3.0 without that note; Object COBOL 4.1 only of linkage items in general; no page against it): one behaviour for all versions, numbers and other items, programs and methods. The item of the header is one more parameter, `Program::returning_storage`. A method which the class library calls has storage of its own.
- Java copies before the CALL and after it. Refused there: the item, or its subscript, also after USING BY REFERENCE. Difference which stays, in the docs: what a program reaches in another way during the call (EXTERNAL, data of an object, a pointer) changes only after it.
- OCCURS DEPENDING ON: maximum length (HRLHLHPDF620S007); refused only where ODOSLIDE moves what follows.
- NATIONAL is refused by the lowering for Micro Focus everywhere, so the Java test of the first round expected the wrong text, and the clause for wide items in Java could not be reached: removed. NCHAR runs and compiles.
- Tests: interp micro_focus_conventions (4 new, national, ODO), compile fixtures returning-storage-mf, returning-storage-invoke-mf, returning-nchar-mf, Java micro_focus and objects. No existing number test was changed; by reading none shows an item which the called program leaves unset.
- EC2: 1, 2 and 5 of T0595; 3 with `--test ebcdic --test description_texts_in_source_encoding --test objects --test pointers --test entries --test micro_focus`; 4 with `--test files_and_calls --test messages_in_source_encoding --test objects --test recursion --test pointers`; the compile tests of cobaltite-cli.

## Review

By reading only; nothing compiled or run. Pages read: HRLHLHPDF804, 907, 602 in 2.1 en; HRLHLHPDF620S007/008 in 11.0 ja. Not every version. Verdict: MUST-FIX (1, 2).

1. MUST-FIX, storage of the returning item. HRLHLHDPF602: "in COBOL, the storage for the returning item is allocated in the activating source unit. The activated element contains only a formal description in its linkage section." A program sees that. `01 T PIC X(4) VALUE "old".` `CALL "S" RETURNING T`, S has `PROCEDURE DIVISION RETURNING LT`, displays LT and goes back without setting it. By the page LT is "old" and T stays "old"; here LT is LOW-VALUES and T is overwritten with them (interp `leave`, `given_back`; execution.md says so, resting on IBM's manual). So the sentence in evidence/README.md (1641, and zh, ja), "No page tells what a program sees of the difference before that", does not hold. Either follow the note (start the callee's item with the bytes of the caller's, or share the storage; run, native, Java), or refuse or register the case; with a test of a program which does not set the item. Numbers have the same defect on main: do both here, or a task for the numbers.
2. MUST-FIX, INVOKE without a test. `returns_bytes` also changes a method which returns an edited item: on main the bytes were edited a second time, now they come back as they are. The new result is right (HRLHLHPDF907: the value of the RETURNING item is the result), but no test in the patch or in tests/objects.rs has it. Add one with PIC X/XX for run, and compiled.
3. Small: `searched` of UCA022 in calls.toml says HRLHLHPDF804 and HRLHLHDPF602 both warn of corruption. For the returned item only 602 does; 804 says it of BY VALUE arguments to non-COBOL programs, and of the size here only that it "limits the maximum value". The docs cite it correctly. "undefined" is right by the quotation of 602.
4. Small: national items after RETURNING in run and compiled programs have no test (only the refusal in Java), nor has recursion.
5. Doubt: items with OCCURS DEPENDING ON are refused, though HRLHLHPDF620S007 gives varying items their maximum length. A refusal of what a page settles; a task is enough.

In order: execution is justified (no class rule in the pages read; sjz1742952238557 is on moving from RM/COBOL); edited, JUSTIFIED, groups, differing sizes and RETURN-CODE have tests; numbers and pointers keep their old branch; compiled code matches run by reading; Java refuses before the run what it lacks; UCA022 is tested at its place at the default and other levels; en, zh and ja agree; 388 and 642 are each one more than before, as the changes tell. No compile error found by reading.

For the PM, new tasks:
- Run-time routines ignore RETURNING of a CALL silently in run: `Machine::call` gives `returning` only to `call_described`, not to call_unit_test, call_dli, call_oracle, call_opentp1, call_mq. The item keeps its value, without a message, numbers as well. Not traced in compiled programs or Java.
- A numeric header item larger than the system area is accepted, though HRLHLHDPF602 warns of it (author's Open).
- 2026-12-26 11:46 pm: 2 MUST-FIX sent back; the storage note of HRLHLHDPF602 is followed, for numbers too.
- 2026-12-26 12:06 pm: fixes written; second review started.

### Second review (T0661-review.patch)

By reading only; nothing compiled or run. The two points of the first review are answered in run and compiled programs. Verdict: MUST-FIX, both in Java.

1. MUST-FIX, a wrong result without a message. crates/cobaltite-java/src/calls.rs:1246-1249: `take_back` finds the occurrence after the call, `give_returning` before it. The refusal (1378-1388) looks only at arguments BY REFERENCE, not at a subscript which the called program changes in another way (GLOBAL item in a contained program, EXTERNAL, data of the object).
   `01 I PIC 9 VALUE 2 GLOBAL.` `01 G.` `05 T PIC 9(3) OCCURS 3.` (G = 001002003), `CALL "NEXT" RETURNING T (I)`, NEXT contained, `ADD 1 TO I  ADD 40 TO L`. Run and compiled: 001042003. Java: 001002042. On main run looked after the call too, so this difference is new. The docs name only what is seen late, not another occurrence. Find the occurrence once before the call, or refuse it (`World::is_changed_by_call` exists for a CALL; INVOKE and EXTERNAL need their own check), with a test. The same check would find the item itself used in the called program under its GLOBAL or EXTERNAL name, which is now a difference told only in the docs, not refused.
2. MUST-FIX, a regression. calls.rs:1383-1387 refuses each argument BY REFERENCE which is the subscript, also when the called program only reads it. `CALL "SQ" USING I RETURNING T (I)` with `COMPUTE L = P * P` is a number, had no such refusal on main, and Java's result is right. Refuse the subscript only where the parameter `changes` (Parameter::changes, calls.rs:99), and test the accepted case; the test of the refusal (RSBOTH, ADD 1 TO P) stays.
   The same item in both, `CALL "SQ" USING N RETURNING N`, also translated on main. It is right there only if P is not changed and not read after L is set. Refusing it is defensible, but it is a regression: narrow it, or the PM accepts it and the docs say so.

Small:
- The refusal is made while translating, so nothing runs before it, and it is tested for CALL (item and subscript). For INVOKE it has no test.
- execution.md "Java copies the item before the call and after it" should name the subscript case of point 1, whichever way it is settled.

In order, by reading:
- Storage in run (`place_returning`), compiled (`shared`, `returning_at`) and INVOKE: both evaluate the item before the called program starts; size and kind are checked equal before; recursion, subscripts, the item also after USING, items left out of USING, ODO at maximum length have tests in run and as compiled fixtures. A main program with RETURNING is refused as before. What is not COBOL (`call_described`) and a program without RETURNING keep the old path. `Area::Parameter` for RETURNING is made only for ByValue::SystemArea, so other dialects keep theirs.
- UCA022 at three levels, ODOSLIDE and NATIONAL are tested where they refuse. The inventory changes only line numbers: 388 and 642 stand. en, zh and ja say the same.
- Compile errors: none found in cobaltite-ir, -interp, -llvm, -native, -java by reading types and borrows.
- 2026-12-26 12:10 pm: second review: 2 MUST-FIX in Java; back to the author. Decided: USING N RETURNING N shares storage in Java if that is small, else refused only where the result can differ from run.

### After the second review (2026-12-26 12:16)

Uncommitted, nothing compiled or run. Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/mf-281/T0661-review2.patch (applies on T0661-before-review2.patch; full.patch is all of the worktree).

1. The subscripts of the item are kept in local variables before the call (`held` in calls.rs) and used before and after it. The reviewer's program itself is refused by the lowering for all targets ("a program in another one cannot have RETURNING"), so a GLOBAL subscript cannot be changed that way; the test has that refusal, and an EXTERNAL subscript for the behaviour.
2. The refusal for a subscript in USING is gone; tests with one which is only read, and one which is changed.
3. `USING N RETURNING N` shares storage: the item of RETURNING is one more parameter for sharing.rs, also for INVOKE. So are an EXTERNAL item and data of an object. Left refused: an object reference after both USING and RETURNING of an INVOKE, if the method changes the parameter or can use it after it set what it returns (`is_told_apart`); accepted and refused case tested.
4. Difference left, in the docs: what a program reaches through a pointer changes only after the call.

Tests: `the_occurrence_and_the_storage_of_returning_hrlhlhdpf602_hrlhlhpdf307` (micro_focus.rs), `the_same_item_after_using_and_returning_of_invoke_hrlhlhdpf602` (objects.rs), fixture returning-storage-invoke-mf. EC2: as above; all of the Java tests with CALL and INVOKE, as sharing.rs changed (`--test files_and_calls --test objects --test micro_focus --test recursion --test pointers`).
- 2026-12-26 12:17 pm: fixes written; third review (Java part) started.

### Third review (T0661-review2.patch, Java)

By reading only; nothing compiled or run. Verdict: MUST-FIX (1, 2).

1. MUST-FIX, recursion with shared storage. crates/cobaltite-java/src/calls.rs:1063 (arguments), then 1428-1433 (item of RETURNING). A recursive program has one object, so `area` of an argument can be the object's own field. The code gives `P.shareWith(L)` first and `L.shareWith(...)` of the item of RETURNING after it. `shareWith` keeps a reference to the other area (Cobol.java:3809), so P then follows L to the new storage. The view is made only for the item of RETURNING, not for the arguments.
   `01 A PIC 9(3) VALUE 1.` `CALL "RHR" USING A RETURNING A`. RHR: LOCAL-STORAGE `01 K PIC 9(3).`, LINKAGE `01 P PIC 9(3). 01 L PIC 9(3).`, `USING P RETURNING L`: `IF P = 0 MOVE 100 TO L GOBACK END-IF  SUBTRACT 1 FROM P  MOVE 50 TO K  CALL "RHR" USING L RETURNING K  ADD K TO L  GOBACK.`
   Run: the second call has P = 0, A = 100. Java: P of the second call is K, 50, so it goes on calling itself until the stack overflows. RHREC of the test passes, as it has K in both places. The copying path has the same fault: `L.shareWith(new Cobol.Area(...))` in `give` (1534) also moves P.
   Take a view (`shifted(0)`) of each shared argument before the first `shareWith` when `is_again`, and add this program as a test. By reading, two swapped shared parameters of a recursive program without RETURNING (`USING B A`) have the same fault on main; the same change would settle them.
2. MUST-FIX, a refusal of a program which translated on main and whose result is right. calls.rs:1809-1813, `is_told_apart`: the places of the end of a block are taken together, so the target of an INVOKE counts as used after the item of RETURNING of the same INVOKE. Method `"next"` `USING P RETURNING L` with `INVOKE P "getNext" RETURNING L`, called with `INVOKE O "next" USING Cur RETURNING Cur`, the way to walk a linked list, is refused. The target is read before anything is set. Look at the target with `returned` as it was before the INVOKE; keep the arguments as they are. Test it.

Answers:
- Subscripts: found once, in `held`, before the arguments are given and before the call, and used for both copies. Literals stay. The order against the arguments cannot be seen, as neither changes anything. Small: an item which the called program does not name is not looked at, so a subscript out of range ends run but not Java.
- sharing.rs without RETURNING: a CALL gives the same sharing as before (`returned` is None, the arguments beyond the parameters had no effect before either), so neither the code nor its speed changes. INVOKE is looked at only for a method with RETURNING whose item is no object reference; there its arguments after USING can now become areas too.
- `calls` in find_sharing has no INVOKE, so a method which passes its shared parameters on to a method defined before it may not find them shared. `give_returning` then refuses, so no wrong result, but a refusal whose text says "which Java copies here".
- The refusal for object references is made while translating, before anything runs; tested both ways. Such programs did translate on main: a regression, defensible where the result can differ, not in case 2.
- "a program in another one cannot have RETURNING" is on main too (HEAD, crates/cobaltite-ir/src/calls.rs:349), in the lowering, so for run, compiled and Java. My GLOBAL program of the second review could not run; the point stood for EXTERNAL, which is now tested.
- execution.md and java.md agree in en, zh and ja.
- Compile errors: none found by reading types and borrows.
- 2026-12-26 12:19 pm: third review: 2 MUST-FIX in Java (recursion, INVOKE target); back to the author.

### After the third review (2026-12-26 12:21)

Uncommitted, nothing compiled or run. Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/mf-281/T0661-review3.patch (applies on T0661-before-review3.patch; full.patch is all of the worktree).

1. When the called program can be running, all values are read into locals and all views (`shifted(0)`) taken before any parameter is set (`keeps_given`, `kept`, `view` in calls.rs), for shared and copied arguments and for programs without RETURNING. By reading there was one more fault: a parameter with storage of its own, passed on to a shared one, was given back its old value by `restoreFrame`. It is shared too now (`share_passed_on` in sharing.rs, recursive programs only); no test has it alone. Test: `recursive_programs_pass_their_parameters_on_in_other_places_…` with RHR (100) and `USING L P`, only read and changed.
2. `is_told_apart`: target, names, subscripts and copied arguments of a CALL or INVOKE count as read before its RETURNING item is set; an argument BY REFERENCE counts as used after it. Test: `INVOKE P "yourself" RETURNING L` with the same item in USING and RETURNING.
3. A subscript out of range now ends Java before the call (`Objects.checkIndex` in `held`), also if the callee does not name the item. Tested against run; no text in java.md needed.
- 2026-12-26 12:22 pm: fixes written; fourth review (Java) started; the author adds a test for the fix in sharing.rs.

### Fourth review (T0661-review3.patch, Java)

By reading only; nothing compiled or run by anyone yet. Verdict: PASS, no MUST-FIX.

- Recursion: all values and views are taken before the first `shareWith` (`kept`, `view`, `keeps_given` in calls.rs). BY CONTENT, BY VALUE, groups, LOCAL-STORAGE, omitted arguments, fewer or more arguments: same result as before, by reading. Numeric literals need no local. Pointers were and are refused when the called program can be running.
- `share_passed_on` (sharing.rs): right, as `saved()` clones the storage of the parameter and `restore()` copies it back over a change made through the inner view. Complete for CALL, the item of RETURNING and mutual recursion included (every program of the cycle has to be recursive); the loop ends, as the set only grows. It has no test of its own in this patch.
- INVOKE target, names, subscripts and copied arguments are tested against RETURNING as before the call, BY REFERENCE as after it: right.
- Subscripts: `Objects.checkIndex(n - 1, max) + 1` ends at the same values as `statements::occurrence`. BOUND, NOBOUND, SSRANGE and NOSSRANGE are accepted and do not switch the check of run off, so the two agree with every setting.
- Compile errors, Rust and generated Java: none found.

Follow-up, no wrong result:
1. `calls` in find_sharing has no INVOKE (known from the third review): a refusal, not a wrong value.
2. `keeps_given` stays true if `call_one` returns early with an error; it matters only if translation goes on after that. Reset it on that path too.
3. A parameter which `share_passed_on` makes an area costs some speed in recursive programs.
- 2026-12-26 12:24 pm: fourth review PASS; needs EC2 (batch 281). Follow-ups are T0671.
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 15:01 pm: committed 6cc78a7ec and 89665d51c, green on EC2; two late changes reviewed again, the merge goes on in parallel.

### Fifth review (6cc78a7ec, 89665d51c: object references, description of the input)

By reading only; the reviewer ran nothing. Verdict: PASS, no MUST-FIX. One gap in the new refusal (follow-up 1), worth its one-line fix.

- Object reference after RETURNING or GIVING (crates/cobaltite-ir/src/calls.rs:684-690):
  - Lifetime: a reference is the number of an object; there are no reference counts, so nothing is lost or freed by the call.
  - A callee which sets nothing leaves the old reference, as the storage is shared. One without RETURNING ends the run with "does not have its type and usage", as RETURN-CODE is COMP-5; GOBACK GIVING of an object reference is copied as bytes.
  - A callee which is not COBOL: the description gives it no text or number (below).
  - Size: a header with an item of another kind or size is refused by `check_returning`. A part `E(1:2)`, NIL and SELF do not come in as references.
  - Java refuses it while translating, when the program is among those given (calls.rs:991).
- Description (given.rs:100, CobolDescription.java:2718): no regression for a program which was right.
  - A number was refused on main too ("needs a text"). A text was put in as characters, which is the number of no object.
  - Still possible: NULL as `{ hex = "00…" }` or by `rest = "low-values"`, and a text for the group which holds the reference, as that has the kind of the group.
  - `kindOf` in CobolSql.java has OBJECT as its default, but every other kind has its own case, so no other item is refused by it.
- The corrected tests are right, not weakened: `SHOW` is the name as the message has it; UAR001=unguaranteed is only for the comparison of COMP-2 in the callee; the WHENEVER test now runs with Micro Focus, which it is about; the NOT_YET entry of Java rests on the refusal of 1024 there.

Follow-up:
1. given.rs:83: a text which is not ASCII, with a source in Shift_JIS or EUC-JP, goes to `give_text_bytes` before the new arm, as only Number, Floating and Pointer are left out there. `01 E OBJECT REFERENCE.` `CALL "BACK" RETURNING E` with `returning = '日'` and `--encoding Shift_JIS` is not refused: the bytes go into E and the run goes on until E is used ("E does not refer to an object"). So no wrong object, but the refusal comes late or never. Add `| Kind::Object` to that `matches!`, with this program as a test in description_texts_in_source_encoding.rs. Compiled programs use the same function. For parameters it is so on main too.
2. Typed references: `Kind::Object` has no class, so `01 E OBJECT REFERENCE A` gets one of a header with class B without a check, which SET makes. HRLHLHPDF620S008 wants the same type. It is so for INVOKE RETURNING on main.
3. `rest = "spaces"` and `"initialized"` fill an object reference in a parameter with spaces, not NULL; on main too, and for pointers.
- 2026-12-26 15:03 pm: re-review of 89665d51c PASS; to batch 281. Follow-ups are T0684.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
