---
id: T1011
title: Java - panic and wrong value with a GLOBAL item of LINKAGE and SET ADDRESS
short: Java：GLOBAL 连接项与 SET ADDRESS 出错
state: merged
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree: ../koopa-rs-t1011-java-based-storage
branch: t1011-java-based-storage
depends: [T0883]
claims: [crates/cobaltite-java/src/sharing.rs]
progress: 100
actual_min: 30
batch: 295
updated: 2026-12-29 12:48
---

## Brief

Finding 5 of the second review of T0883: glob.cbl, ptr2.cbl, ptr2s.cbl make cobaltite java panic in record_of (sharing.rs, owner has no arm for Area::OuterBased); ptr.cbl (IBM, GC): the callee does SET ADDRESS OF B TO Q with Q the address of X, Java shows other values than run. Programs: ~/.cobaltite/patches/batch294/t1011/.

## Log

- 2026-12-29 07:28 Worktree on 1a1e5556a with the uncommitted tree of T0883 (second return) staged under it; own changes are the diff against that tree (id in scratch T1011/base-tree).

- 2026-12-29 07:44 Written, not compiled, not committed: `owner` knows OuterBased; a record which is where a pointer says can be each storage whose address is taken (`by_pointer`). Rows CALLS-475 to 498 with `run` as expected (old binary; 485 and 492 measured with cobc 3.2). Old Java: panic in the GLOBAL rows, wrong in 485, 487 to 492, 494 to 497, right in 493. Patch: ~/.cobaltite/patches/batch294/t1011-on-t0883-return3.patch, on top of t0883-return3.patch.
- To look at once it compiles: the words of the refusals of CALLS-483 and 484, and the generated Java of a GLOBAL based record in a contained program, which the panic hid until now.

- 2026-12-29 08:05 On batch293, not compiled. `OuterBased` in nest.rs, `owner` and `element_of` is that of T0953; my own arm in `owner` fell away. Mine now: ADDRESS OF a GLOBAL based record in a contained program, and passing it to a parameter whose address is used, refused by name; a part of such a record is read alone, as in its own program. Rows CALLS-505 to 516 with `run` as expected: 505 (numbers, silently wrong before), 506 (nogl.cbl), 507 to 510, pointers in a table, EXTERNAL, redefined, ALLOCATE, of a parameter, SQLADR. Patch: ~/.cobaltite/patches/batch294/t1011-on-t0883-on-batch293.patch.
- 2026-12-29 08:12 The three points of review 2 done, not compiled: not_yet.tsv has narrower texts (piece_code; ADDRESS OF of the GLOBAL record on its own line; ENTRY not given), CALLS-483, 484 and 507 are `ok` with java `no` as TLK-007. Patch renewed; it rebuilds tree d169f34cd on the T0883 patch. To see in the full three_ways run: whether a program reaches "which is in another program" of SET TO ENTRY, which the old broad line also took.
- 2026-12-29 09:03 Joined on koopa-rs-join-calls-294 (patches 01 to 05) as `~/.cobaltite/patches/batch294/join-calls/07-t1011.patch`; worktree koopa-rs-t0883-on-calls-294 has the three. Not compiled; tests in tests.txt there.
- 2026-12-29 12:48 PM: closed, in main with dba353b5c.

## Time

- 2026-12-29 07:28 → 2026-12-29 07:44 java-engineer (6 of these minutes were T0883)
- 2026-12-29 07:50 → 08:05 java-engineer (review 1 and the merge with batch293, half of it T0883)
- 2026-12-29 08:09 → 08:13 java-engineer (points of review 2)

## Result

## Notes for others

- Inside one program (no CALL), a record at the address of another item, older defects: IBM `STRING x(4:3) x(1:3) INTO b` with b at x: run `defdef`, Java `defabc`; MF `MOVE x(1:4) TO b(3:4)`: run stops (BYTE-MODE-MOVE), Java goes on. Refusing all which could overlap would refuse right programs: needs a check at run time.

## Review 1 (RETURN)

**T0883: RETURN (one point left). T1011: RETURN (its panic is not corrected).**
By reading; nothing compiled. "Run" means `run` and Java of the older main binary. Programs: /tmp/claude-1000/s/124976812947/scratchpad/r883/.

T0883
**Your corrections**
- Declaratives and methods that call or cancel a running program: met (`Running`, CALLS-464 to 467, 470 to 472).
- LINAGE-COUNTER per file (468) and changed by the callee (469): met. No program that ran is refused by 469, as its Java never compiled.
- JSON-STATUS and XML-CODE: met (473, 474).

**Sets that do not use the pieces**
- `World::reached`: right. What it leaves out is now found when it happens.
- `by_item`: right. Which programs it leaves out is still decided by CALL alone, and those end the run with a message.
- `Running` itself leaves out the class library: wrong, see 1.

**Must fix**
1. **The class library calls back into a running program: silent difference** (missed before). `sharing.rs` calls `find_running` before `next` gets what the library can call (`calls_back`). The library's own calls also do not go through `call_one`, so neither `checkNotRunning` nor `enters` is there. MF:
   - `ecb.cbl`: P invokes an entryCallback on "P". `run` stops: "P is called again before it came back". Java shows `again / p / after`.
   - `ecb2.cbl`: the entryCallback calls Q, which does `CALL "P"`. `run` shows `q` and stops. Java shows `q / again / p / after`.
   - `ecb3.cbl`: the same with `CANCEL "P"`. `run` shows `q` and stops: "P is cancelled before it came back". Java shows `q / p / after`.
   - Remedy: give `find_running` the sets with the call-backs, and check and count where the library starts a program. Add the three rows. Until then the header of `executed.rs` and `design/calls.md` claim too much.

**Minor**
2. The message "gets LINAGE-COUNTER BY REFERENCE and changes it, and Java cannot set it" is not in the table of the guide (en, zh, ja).
3. Doubt: under `cobaltite test` the runner starts the first program without `enters`. A declarative or method that calls or cancels it would not be noticed. Not tried.

T1011
**Must fix**
1. **The cause of the panic is in `nest.rs:235-238`, which the patch does not touch.** `for_each_place` moves item numbers by those of the owner, but its match has only `Outer` and `OuterParameter`. An `OuterBased` item is therefore moved by the numbers of the contained program.
   - `glob.cbl`: B is item 3; 3 + 4 = 7, which is the "len is 4 but the index is 7" of the panic. `ptr2.cbl`: 2 + 3 = 5, also as reported.
   - The new arm in `owner` does not change the number, so `record_of` still fails. CALLS-475 to 484 should still panic.
   - **It is worse where the contained program has items enough: another item is taken, without a panic.** `nogl.cbl` (B GLOBAL, five PIC X(3) items in SUBP, `ADD 1 TO B`): `run` shows `after 0002`; Java adds to a text item and javac refuses it. With items of the same type, the wrong one would be changed in silence (by reading).
   - Remedy: add `OuterBased` there and list the other areas by name, without `_`. Add `nogl.cbl` as a row, with numeric items in the contained program.

**Doubts, to settle when it compiles**
2. CALLS-484 (`ADDRESS OF` a GLOBAL based record in a contained program): I see no explicit refusal. `based_records()` has only the program's own records, so `pointer_value` can fall through to `Cobol.address(...)`, which would give B an address of its own. Refuse `OuterBased` by name there, with words the test checks. Check the words for CALLS-483 too.
3. CALLS-481 where T also uses the address of its parameter: `tell_addresses` asks `based_records()` of the caller, which does not know a GLOBAL one. Add a row.

**Your questions**
- **A right program refused now?** None found. The new pairs are not kept as aliases, so MOVE and STRING do not refuse more. `has_aliases` only makes a loop or subscript more careful. Sharing refuses a short argument just as copying did.
- **Anything silent left?** Between arguments and pointed records I found nothing apart from 1 to 3. What a pointer holds is not followed, so pointers as arguments, in tables, in EXTERNAL data or redefined all count. ADDRESS OF a parameter reaches its arguments through `held_by`; SQLADR is in `addressed_places`; storage of ALLOCATE counts as two pointed records.
- Object references are left out of `by_pointer`. `objp.cbl` (MF, STICKY-LINKAGE"2") is right on main.

**Minor**
4. No row for a pointer in a table, in EXTERNAL data, redefined, from ALLOCATE or SQLADR, or for ADDRESS OF a parameter passed on. One each would hold the claim.
5. `statements.rs:651-654` (INITIALIZE with REPLACING) has the same `_` arm: a GLOBAL based item in a table is looked up in the wrong program and, by reading, refused with a misleading reason.
6. The guide does not say that SET ADDRESS OF and ADDRESS OF a GLOBAL record are refused in a contained program; only `java.md` does.

**For cases.md**
- a panic with an index: compute the reported number from the source before correcting, and give the contained program enough items that it would not panic
- "what is running": also what the class library (callback, entryCallback) and the test runner start

## Review 2 (2026-12-29, pass by reading)

Text: last review in the file of T0883. Three minor points on not_yet.tsv:97 and :98 and the state of CALLS-483, 484, 507 (one state, as TLK-007: refused/ok), to do when it is compiled.
