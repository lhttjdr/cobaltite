---
id: T1030
title: Java: STRING and MOVE between records which overlap at an address
short: Java：同址重叠记录的 STRING 与 MOVE
state: merged
priority: high
size: S
estimate_h: 7
owner: java-engineer
worktree: ../koopa-rs-t1030-java-overlap-at-address
branch: t1030-java-overlap-at-address
depends: [T1011]
claims: [crates/cobaltite-java]
progress: 100
actual_min: 118
updated: 2026-12-29 12:48
batch: 294
---

## Brief

Two silent differences from run inside one program, without a CALL, found by T1011: IBM STRING into a record at the address of its source gives another result in Java; MF MOVE between two such overlapping records goes on in Java where run stops. A check at run time is needed, as refusing every possible overlap would refuse right programs. Look at every statement where run has a rule on overlap (MOVE, STRING, UNSTRING, INSPECT, INITIALIZE, READ INTO, SORT, group MOVE by reference modification). Rows first.

## Cases

Local numbers; the final ones (NUM or a new area) are given after the review. x = "ab" + "cdefgh" (8 characters), y PIC X(8), b in LINKAGE with SET ADDRESS OF b. `b>x`: b PIC X(6) starts at byte 3 of x; `b=x`: b is at the start of x. Results as x, or as shown. Run and compiled gave the same in every row where both ran. Java is the old binary (without T1011). IBM pages: Enterprise COBOL 6.4 Language Reference, PDF pages. MF pages: ED 11.0 ja.

What the pages settle:

- [E] MOVE: a subscript, reference modification or function of the sender is evaluated once, before the first receiver; those of a receiver just before its own move; `MOVE A(B) TO B, C(B)` is the same as through TEMP. IBM p. 429; MF HRLHLHPDFA02.
- [U] Sender and receiver share storage: IBM "unpredictable" for all data manipulation statements (p. 327, MOVE again p. 429, STRING p. 487, INSPECT p. 387); MF undefined (HRLHLHDPF60RU031; INSPECT HRLHLHPDF90C, INITIALIZE HRLHLHPDF90B, UNSTRING HRLHLHPDFC0B; not when both are the same data description entry, which INSPECT, INITIALIZE and UNSTRING do not except). MF allows such a MOVE and lets BYTE-MODE-MOVE decide.
- [B] MF, target starting within the source: BYTE-MODE-MOVE one byte after the other; without it in pieces whose size depends on the system. HRCDRHCDIR8G.
- [S] IBM STRING (p. 487) and UNSTRING (p. 498): subscripts, reference modification, lengths and functions once, at the beginning, not changed by the statement. MF UNSTRING (HRLHLHPDFC0B): those of the INTO, DELIMITER and COUNT items just before each transfer; a second rule there, marked ANS85, says once before the examination (mark seen in Object COBOL 4.1, lrpdfc.htm). MF STRING (HRLHLHPDFC07) does not tell.
- Searched for more on [U]: IBM COBOL/400 V3R0M5, VSE/ESA 1.1, OS/390 2.2, Enterprise 3.4, 4.2, 6.5, Linux 1.2 (the same sentence), Programming Guides 6.2 and 6.4 (nothing); MF Object COBOL 4.1, Net Express 3.0, Server Express 4.0 SP2 (the same), COBOL 3.2 and 4.0.5 change notes (only the warning 656).

### A. Settled by a page

| # | Input | Expected | Page | run, compiled | Java now |
|---|---|---|---|---|---|
| A1 | `MOVE a(i) TO b c(i)`, b at i=2, a "1341" | i 3, c "0030" | E | right | 0040, silent |
| A2 | A1 with b the item i itself, no address | the same | E | right | refused |
| A3 | `MOVE t(i:1) TO b o`, b at i | b, o = "b" | E | right | stops "not a number" |
| A4 | `MOVE t(1:i) TO b o`, b at i | "a", "ab" | E | right | stops "not a number" |
| A5 | `MOVE FUNCTION UPPER-CASE(x) TO b y`, b>x | y ABCDEFGH | E | right | y ABABCDEF, silent |
| A6 | A5 with b a REDEFINES part of x | the same | E | right | refused |
| A7 | `MOVE FUNCTION UPPER-CASE(a(i)) TO y b`, b at i | B, B | E | right | stops "not a number" |
| A8 | MF, BYTE-MODE-MOVE: `MOVE x TO b`; to b(1:3); to a group at b; `x(1:4) TO b(3:4)` with b=x | abababab; ababafgh; abababab; abababgh | B | right | copy: ababcdef ..., silent |
| A9 | A8 as READ INTO b(3:6), b at the record of the file. WRITE FROM and RELEASE FROM can only be backward or at the same place, as the record starts at its own storage: same in all | abababab | B | right | ababcdef, silent |
| A10 | MF, NOBYTE-MODE-MOVE, the inputs of A8 and A9, `MOVE x TO y b`, MOVE CORRESPONDING, b GLOBAL set in the containing program | stops, "starts within it, without BYTE-MODE-MOVE" | B | right | goes on, silent; GLOBAL panics (T1011) |
| A11 | IBM: `STRING "3" a(i) a(i) INTO b`, b at the group of i=2, a "abcd" | 3bb- | S | **WRONG: 3cc-** | right |
| A12 | A11 into the group itself, no address | 3bb- | S | **WRONG: 3cc-** | refused |
| A13 | IBM: `UNSTRING "3,4,1,2" INTO i c(i) c(i)`, i=2 | i 3, c "0100" | S | **WRONG: 0010** | **WRONG: 0010** |
| A14 | MF: A13 | i 3, c "0010" (both transfers to c(3)) | S | right | right |
| A15 | INSPECT with a(i) after the first change (IBM only once, p. 388; MF HRLHLHPDF90C) | a3bd | E | right | right |

### B. The page says undefined: only run shows a value, and that is no proof

| # | Input | run, compiled | Java now |
|---|---|---|---|
| B1 | IBM: `MOVE x TO b`, b>x (one target; group, part, justified, edited too) | ababcdef (a copy) | same |
| B2 | IBM: `MOVE x TO b y`, b>x | y abcdefgh | ababcdef, silent |
| B3 | IBM, MF: `MOVE b TO x y`, b>x (backward) | x and y cdefgh | y efgh, silent |
| B4 | IBM: `MOVE x(1:6) TO x(3:6) y`, plain WORKING-STORAGE, **no address** | y abcdef | y ababcd, silent |
| B5 | IBM: `MOVE x(3:6) TO x(1:6) y`, no address; MF: Java refuses | y cdefgh | y efghgh, silent |
| B6 | IBM: `MOVE x TO b y`, b a REDEFINES part | y abcdefgh | refused |
| B7 | `MOVE b TO x`, one target, backward | cdefgh | same |
| B8 | `STRING x(1:3) x(4:3) INTO b`, b>x | ababcbcf | ababcdef, silent |
| B9 | `STRING x(4:3) x(1:3) INTO b`, b=x | defdefgh | defabcgh, silent |
| B10 | delimiter in the target, written by the item before | abzzabch | abzzabgh, silent |
| B11 | `STRING b(1:2) "-" b(1:2) INTO x`, b>x | cd--dfgh | cd-cdfgh, silent |
| B12 | `STRING "12" "3" INTO b POINTER n`, b at n | n 0004 | n 1231, silent |
| B13 | `STRING "12" b(3:2) INTO x POINTER n`, n=3, b=x | ab1212gh | ab12cdgh, silent |
| B14 | B8 and B12 with REDEFINES or parts of one item | ababcbcf, 0004 | refused |
| B15 | UNSTRING: source, delimiter, POINTER, COUNT or DELIMITER IN in a receiver | b "fgh", y "abab" and others | same |
| B16 | UNSTRING: TALLYING in a receiver | stops, "does not have a valid number" | same |
| B17 | INSPECT (TALLYING, REPLACING, CONVERTING) and INITIALIZE REPLACING BY an operand in the target | as tried | same |
| B18 | MF: A11, STRING with a subscript in the target (page silent, not undefined) | 3cc- | 3bb-, silent |
| B19 | MF, BYTE-MODE-MOVE: `MOVE x TO b y`; to a justified b | stops, as it is not known | goes on, silent |

### C. Neighbours

| # | Input | Result |
|---|---|---|
| C1 | MF: `MOVE e(i) TO b e(i)`, `MOVE b(1:1) TO x1 b(2:1) x2(3:1)`, parts of one item which do not overlap when it runs | run goes on (1234; c cccfgh); Java refuses, as it cannot tell before. With the check at run time it can go on |
| C2 | a number overwritten through b (`MOVE x TO b`, b edited, at x), then DISPLAY x | run shows the bytes 345,66; Java stops "not a number". With REDEFINES Java shows them too |
| C3 | the same item on both sides, `MOVE x TO x y`, `MOVE x TO b` with b=x | nothing changes; Java same |
| C4 | READ INTO, WRITE FROM and RELEASE FROM of WORKING-STORAGE records at an address, no overlap with the record | same. IBM has no ADDRESS OF in the FILE SECTION (refused), so no overlap there |
| C5 | ADD, COMPUTE, MULTIPLY with b at an operand | same. DIVIDE with REMAINDER is CALLS-497 (T1011) |
| C6 | SORT of a table at an address | run sorts; Java refuses table SORT altogether |
| C7 | GC: all rows | measured, see the log; zoned items are already refused there (`ZONED_OVERLAP`) |

Common part of cases.md: implicit MOVEs are A9, A10 and C4; GLOBAL with SET ADDRESS is A10; no message page, routine interface, exit status or RETURN-CODE is touched: does not apply.

### Cause and proposal

- MOVE: `is_itself` in `operation()` compares the item and not its part, so B4 and B5 pass; `can_overlap` does not know pointers, so A1, A5, B2 and B3 pass. One correction for all: with more than one target the sender is taken once into a local variable, whenever a target can change it, also by a pointer. A2, A6 and B6 then run and are no longer refused.
- MF: a check at run time (`Cobol.Area`), with the words of run, where only a pointer or a variable subscript decides.
- STRING: item by item as run, where a target can overlap by a pointer; subscripts first (A11).

Decisions asked:

1. Part B. Proposed: T1030 gives Java the value of run (needed at the level `unguaranteed` too), and a task of its own registers "overlapping operands" as a point in run, compiled and Java, `refuse` by default, as other results a page calls undefined. It stops programs that run today, B1 and B7 among them.
2. A11, A12 and A13 are defects of run and compiled (`crates/cobaltite-interp`, `cobaltite-runtime`, `cobaltite-native`), outside the claims here: a task of its own, or added to this one. Java must not follow run in A11.
3. C2: into this task, or its own.

## Log

- 2026-12-29 10:51 committed for batch 294: 65c3ae76894c5c5e7c83be5a1d0f049cdcc1082c, one commit on dba353b5c, tree 2ae403bc0 (the tested one), branch t1030-green. Not merged yet.

- 2026-12-29 08:05 Interrupted for the returns of T0883 and T1011. Worktree made on the older patches, nothing of its own in it: to be put on the T1011 tree on batch293. First comparison of run and old Java (scratch T1030/a/m.py, first.txt; GC still to run, its name is GC), with b at the address of a part of x. Other results in Java, IBM and MF: STRING whose later items or delimiter are in the target, and STRING with the pointer in the target; `MOVE x TO b y` and `MOVE b TO x y` (the source is taken again after the first target); MOVE of a function to several; MOVE of a number to an edited item at its own address, then DISPLAY of the source, which Java stops at. MF: each MOVE forward, also of groups, parts and justified items, where run stops. Same: MOVE back, UNSTRING, INSPECT, INITIALIZE as far as tried.
- 2026-12-29 08:36 Case table written from three matrices (scratch `/home/demo/.cobaltite/scratch-moved/T1030/a`: m.py, m2.py, m3.py with compiled, m4.py; results first.txt to ninth.txt), all with the old binary. No code. Stopped for the review of the table.
- 2026-12-29 08:38 Table accepted. Part B: values of run now, places easy to find for T1045 (the point). A11 to A13 are T1046: subscripts of STRING and UNSTRING stay as they are. C2 is done here.
- 2026-12-29 08:58 Code, cases, tests and docs written, as a patch; no cargo, so not compiled and no test run. Checked: rustfmt parses, javac takes Cobol.java, all 43 cases (CALLS-560 to 602) give the expected result with `run` of the old binary.
  - GnuCOBOL (cobc 3.2): as run in the rows tried, but for a plain sender (no subscript, no reference modification) of a MOVE to several items, which cobc reads again for each: `MOVE x TO b y` gives y `ababcdef`, run and compiled `abcdefgh`. Java keeps reading again for GC (`is_taken`); CALLS-603 to 605, state defect, with a line in three_ways/differences.tsv.
  - Also silent in the old Java: MOVE SPACES (or 0) before STRING (or INSPECT TALLYING) was left out where a pointer puts the source into the target (`take_clearing`; CALLS-595, 596).
  - Still refused: a floating-point number in a MOVE to several items which can change it; for MF a part of a group of variable length to what can overlap it.
  - Places for T1045: `can_touch`, `is_taken`, `within` in `sent.rs`, `string_by_items` in `strings.rs`.
  - To see on the machine: does it compile; CALLS-560 to 605, NUM-049; whether three_ways/not_yet.tsv lines 56 ("which can overlap") and 58 ("MOVE to several items") still have a program, by the full run.
- 2026-12-29 09:03 Joined on koopa-rs-join-calls-294 (patches 01 to 05) as `~/.cobaltite/patches/batch294/join-calls/08-t1030.patch`; worktree koopa-rs-t0883-on-calls-294 has the three. Not compiled; tests in tests.txt there.
- 2026-12-29 09:12 Return 1 corrected, on the calls tree with 01 to 09 (`cargo check` clean on i-07b21e4471a5edd82, tests running).
  1. The size goes with the text; a sender which is not taken and not moved over goes the old way (CALLS-607).
  2. BYTE-MODE-MOVE to a later item moves what is there then, as run: `Cobol.movedOver(text, now, distance)` (CALLS-608).
  3. GC: `Cobol.shareBytes` asks at run time where only a pointer tells that a zoned number shares bytes (CALLS-609).
  4. Floating point is taken into a local variable too; no refusal is left (CALLS-610 to 612).
  5. A part of a group of variable length is measured at run time (CALLS-613, 614). An item after an OCCURS DEPENDING ON was and is refused for the whole program by `rules.rs`, not by this.
  6. The guide has an example with SET ADDRESS OF, the message and both remedies, run by `examples_of_the_guide_on_calls_in_java`.
  - Lines 56 and 58 of not_yet.tsv are gone with their messages. My CALLS-600 is CALLS-606 now, as T1041 has 600.
- 2026-12-29 10:29 Return 1 done, on the calls tree as it is now (tree 556c9fda2 with 01 to 09): `joined/10-t1030.patch`, gives tree 2ae403bc0 (verified). i-07b21e4471a5edd82, before the last merge of 7 lines of differences.tsv: `cargo check` of cobaltite-java and -cli without warnings; whole cobaltite-java suite, docs_contents, manual_pages, call_cases, three_ways on the programs of T1030 and the ones beside it: 35 results, 1001 passed, 0 failed.
  - differences.tsv: `zoned_moves_refused#702759ba` (GC; Java translates the program now and stops at the MOVE). messages.tsv: one line for `zoned_moves_refused#c5e455f7`.
  - Not done: precheck (nothing is committed here); three_ways on all programs of this state, running, log `/home/demo/.cobaltite/scratch-moved/T1030/last-ways.log`. A run of 772 programs on the older tree showed about 50 programs whose message has another position in Java; not looked at one by one, no statement of T1030 seen among them.
- 2026-12-29 10:37 three_ways with all programs on tree 2ae403bc0 (calls tree with 01 to 10): 11 passed, 0 failed; 38502 programs, 1248 differ, each with its line. The 50 messages with another position are gone with that. Left: precheck, with the commit.
- 2026-12-29 12:48 PM: closed, in main with 65c3ae768. Left: CALLS-603 to 605 (GnuCOBOL): T1058.

## Time

- 2026-12-29 07:45 → 07:50 java-engineer (rows not written yet)
- 2026-12-29 08:06 → 08:37 java-engineer (4 of these minutes were T1011)
- 2026-12-29 08:38 → 08:58 java-engineer
- 2026-12-29 08:59 → 09:03 java-engineer (patches 06 to 08 on join-calls-294)
- 2026-12-29 09:05 → 10:29 java-engineer (return of review 1; 25 of these minutes were T1027, some more T1058)

## Result

Patch `/home/demo/.cobaltite/patches/batch294/join-calls/joined/10-t1030.patch` (after 01 to 09), tested as in the last line of the log. Precheck and commit with the calls tree.

## Notes for others

### PM decision, 2026-12-29

1. Part B: Java takes the values of run now; T1045 registers overlap as a point in all three ways later. 2. A11 to A13 in run and compiled, and A13 in Java: T1046. 3. C2 (DISPLAY of a number overwritten through an address): in this task.

## Review 1 (RETURN)

**T1030: RETURN** (tree e9bb3c760, by reading). "Run" and "old Java" below are main's older binary with JDK 17. The new Java was never compiled, so its results are read from the code. I read the text of 12 of the rows CALLS-560 to 602 and the table for the rest; I did not run them.

**Must-fix**
1. **Every ordinary program, wrong value without a message:** java/src/sent.rs, `text_of_sent`, `(None, false) => self.text(sent.from, 1)`. `text()` asks `sent_text` first, so the caller's size is lost for figurative constants. `MOVE ALL "ab" TO x` (PIC X(6)) gives `a     ` and `MOVE ZEROS TO y` (PIC X(4)) gives `0   `; run and old Java give `ababab` and `0000`. HIGH-VALUES, LOW-VALUES and QUOTE go the same way. Pass the size on, or answer only when the sender is taken or has a distance. Add a row without a pointer.
2. **MF with BYTE-MODE-MOVE, another value than run:** `move x(3:6) to x(1:6) x(5:4)`, x = "abcdefgh". Run shows `cdefefef`, as it moves what is there now (interp/src/lib.rs, `let now = …`). Java applies `movedOver` to the text taken before the first item and gives `cdefcdcd`. Old Java refused it. Follow run or refuse; add a row.
3. **GC, silent:** n PIC 9(4), b PIC X(4) at the address of n, `move n to b`. Run stops ("shares bytes with it", run.zoned-moves); old Java shows 1234. `zoned_move_guard` (texts.rs:388) still asks `can_overlap` and not `can_touch`, so the patch leaves it. Case C7 names this refusal, but no row tests it in Java.
4. **Right programs newly refused:** `is_taken` refuses floating point as soon as `can_touch` holds, which is so for any two records at addresses. `MOVE pf TO pa pc`, with pf COMP-2 in one LINKAGE record and pa, pc in another, gives 1515 in run and old Java, and is now not translated. Take the number into a local variable too, or check when it runs. The only test has the overlap by name.
5. **The same in `within`** for MF: an item after an OCCURS DEPENDING ON (`slides`), or a part of such a group, moved to or from a record at an address is refused for the whole program, although the two may never overlap. Check the distance at run time, or tell it in the guide.
6. **Guide:** you are right, java-calls.md has only table rows. It needs, in en, zh and ja, an example with `SET ADDRESS OF` and a forward MOVE, the quoted message of the stop, and what to do (`BYTE-MODE-MOVE`, or a MOVE through another item), with a test in files_and_calls.rs. What stays refused under 4 and 5 goes into "Refused now".

**No fault found**
7. The sender is taken once for subscripts, reference modification and functions; the receivers' subscripts are still read just before each move. For GC a plain sender is read again, as measured (603 to 605, `defect` for run and compiled).
8. The stop without BYTE-MODE-MOVE has run's words and condition (`forward_overlap`), also for READ INTO. STRING item by item, overflow, POINTER at the end and the kept `MOVE SPACES` agree with run in the rows I read.
9. Cost without a pointer: no run-time checks, except for MF where parts, table elements or redefinitions of one record can overlap. A function moved to several items now goes through one local variable. The only harm to ordinary programs is point 1.

**For the machine:** besides CALLS-560 to 605 and NUM-049, run the whole cobaltite-java suite. tests/programs.rs has `MOVE ALL '10' TO H`, which should show point 1.

**cases.md:** "a helper put in front of a common function: does it pass on every argument (size, figurative constants)?"; "a value taken before the first receiver: does run read it again for one kind of move?"; "a compile-time test widened to pointers: list each refusal behind it, as it now meets programs whose records never overlap".
