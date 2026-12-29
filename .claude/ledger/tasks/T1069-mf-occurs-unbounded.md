---
id: T1069
title: MF - OCCURS UNBOUNDED
short: OCCURS UNBOUNDED
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1069-occurs-unbounded
branch: t1069-occurs-unbounded
depends: [T1049]
claims: [crates/cobaltite-semantics (layout), crates/cobaltite-ir, crates/cobaltite-java]
progress: 85 (run and compiled ran at 11:20; the corrections of the review, Java and the guide are not compiled)
batch: 295
---

## Brief

Rows 190 and 191 of the table of tables and SORT (tasks/T1049-*.md): valid by the page but refused, since the record length is known only at run time. Do it for run, compiled and Java, or say precisely what is not yet.

## Cases

`design/cases/tables-sort.tsv` of the worktree: TABLE-190, 191 (now run and compiled; Java `no`) and TABLE-454 to 492, each with page and version; the programs are in `apps/cobaltite-cli/tests/table_cases.txt`. Pages: HRLHLHPDF40F (3.0 to 12.0), GUID-4336DCA4 (syntax; not in 2.3), GUID-EE81BF4C (ALLOCATE), GUID-B0078DBA (JSON PARSE), HRCDRHCDIR6Q (SSRANGE), Enterprise COBOL 6.5 LR pp. 208-210, 321, 324, 330, 360, 394, 547 and PG p. 96, cobc 3.2 measured.

## Log

- 2026-12-29 12:02 Does the stop of `Area.characters` hit ordinary tables? By reading: no. An ordinary parameter is always within its argument (`shared_storage` refuses a shorter one when translating, `shareWith` checks it), and the argument is within its piece; `shifted` and `within` count from the root. One exception was found and removed: the piece of an EXTERNAL record with OCCURS at level 01 was one occurrence (`piece_of` took `size`, not `total`), so an addressed parameter with X(2) would have stopped; ADDRESS OF X(3) stopped already before this task. Also done: the address of an EXTERNAL record is that of all of it (`Addresses.give`), which closes the open point on shorter views. Guide (en, zh, ja) with old, new and what to do; rows TABLE-513 to 515; test `other_parameters_have_all_of_their_argument_in_external_records`, the STRING case in the guide's test. NOT compiled. Also run: `cargo test --locked -p cobaltite-java --test files_and_calls -- unbounded_tables other_parameters`. INTO of ordinary DEPENDING ON groups is T1114.

- 2026-12-29 11:48 Review 2 answered, NOT compiled, not committed: (1) lib.rs two `any`; (2) Java reads and writes only the bytes in use (`area_in_use`, `Cobol.inUse/partInUse/setInUse`), also for OCCURS 1 TO n at an address (TABLE-508); (3) `piece_code` takes the piece of the address (TABLE-506, 507); (4) TABLE-463 java `no`, guide and compatibility tables say it; (5) `unbounded_received` for EXEC CICS (INTO, ASSIGN and other outputs, RIDFLD of READNEXT/READPREV, WEB) and EXEC DLI (INTO, KEYFEEDBACK): TABLE-509, 510; (6) test for methods and INVOKE (TABLE-511); overrun: `Area.characters` ends at the piece which the parameter got (TABLE-512, GnuCOBOL: a shorter EXTERNAL view).
- Commands with a machine, in this order: `cargo check --locked --workspace --tests`; `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump` and copy hashes.tsv back; `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` and copy Unspecified.java back; `cargo test --locked -p cobaltite-cli --test table_cases --test file_cases -- table_cases unbounded_tables_as_the_guide_tells_hrlhlhpdf40f`; `cargo test --locked -p cobaltite-interp --test cics_options --test dli unbounded_groups`; `cargo test --locked -p cobaltite-java --test objects --test files_and_calls unbounded_tables`; then `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-java` and `-p cobaltite-cli --test three_ways --test compile`; commit; `tools/dev/precheck.sh`.
- 2026-12-29 11:34 Point 3 of the review: the receiver of Micro Focus with its count inside is the point URR069 (refused by default; `unguaranteed`: the actual length); rows TABLE-460, 491, 505, the guide and its test. The rule `types.unbounded-receiver` has the values not-told, actual-length and, for GnuCOBOL, beyond-storage. NOT compiled. On the machine also: `COBALTITE_WRITE_UNSPECIFIED=1` for Unspecified.java. Merge: `docs/evidence/README.md` has the anchor `mf-unbounded-receiver`, as t0997-mf-research has; keep one section.
- 2026-12-29 11:28 On i-07b21e4471a5edd82 until 11:22, before the review: check --workspace --tests 0 warnings; table_cases 1/1 (456 cases, run and compiled; Java was refused then); cobaltite-rules and semantics green but `subscripts_and_sort_by_dialect` (ISO1985 took the value of GnuCOBOL; corrected in ISO1985.toml, not run again).
- 2026-12-29 11:28 After that, NOT compiled: the review (OLDINDEX refused by `most_occurrences`, rows 493 and 494; CALL RETURNING row 495; USE FOR DEBUGGING in interp/tests/debugging.rs; the branch "has another such table" removed, as the inner table is refused first; SET ADDRESS OF and ALLOCATE too short, rows 496 and 497). Found by the same question: slack bytes of SYNCHRONIZED at the end of an occurrence were left out (layout.rs, row 498), graph and `layout` told a length counted from the greatest storage (graph.rs test). New rules `types.occurs-unbounded` (MF from 3.0), `types.unbounded-byte-length`, `types.length-of-element-alone` (IBM p. 23, row 499).
- 2026-12-29 11:28 Java written (rows 500 to 504 and the java column); guide docs/using/occurs-unbounded.md in en, zh, ja with `unbounded_tables_as_the_guide_tells_hrlhlhpdf40f`.
- To do with a machine: check; regenerate `options_dump/hashes.tsv` (COBALTITE_WRITE_OPTIONS_DUMP=1); table_cases; file_cases unbounded_tables; graph; interp debugging; rules, semantics, ir, java, three_ways; commit; precheck.

- 2026-12-29 11:08 Code, rows, docs (en, zh, ja) and design written on 881366b63, not committed, not compiled: no machine. Table laid out with the most occurrences that fit 999,999,998 bytes; counts and storage are checked as for any DEPENDING ON.
- To do with a machine: `cargo check --workspace --tests`; table_cases; cobaltite-rules (regenerate `options_dump/hashes.tsv` for the new rule `types.unbounded-receiver`); semantics, ir; three_ways; json; precheck. Then commit.

## Time

- 2026-12-29 10:58 → 2026-12-29 11:09 runtime-engineer
- 2026-12-29 11:11 → 2026-12-29 11:35 runtime-engineer
- 2026-12-29 12:00 → 2026-12-29 12:02 runtime-engineer

## Result

## Notes for others

- 2026-12-29, web search for the receiver with the DEPENDING ON item inside done (WebSearch/WebFetch, no browser; samples too): silent for Micro Focus. HRLHLHPDF40F and `umc1742952254256` (VC 12.0 en) allow the reference and give "the maximum length", which UNBOUNDED does not have. The point can be registered: refused by default; the only value with a source is IBM's actual length (`unguaranteed` for Micro Focus). Record: `docs/evidence/README.md#mf-unbounded-receiver` on branch t0997-mf-research; it replaces "Not searched yet: the web" of your section.

## Review 1 (RETURN)

Verdicts: T1069 RETURN (3 points), T0987 round 2 RETURN (2 small points), T1029 round 2 PASS, T1039 round 3 (1c0b92299) PASS. All by reading; I did not compile or run any of the four. Each still needs its compile and test counts. "Old binary" below is `target/debug/cobaltite` of the main checkout. No project file changed.

**T1069: RETURN** (/home/demo/Workspaces/koopa-rs-t1069-occurs-unbounded; Java and guide entry not counted)
1. **Wrong result without a word: OLDINDEX.** crates/cobaltite-ir/src/lower.rs:1466 refuses an index of 2 bytes only when `occurs.max` is over 65535. For UNBOUNDED `max` is `None`, so nothing is refused.
   - Failing program: `$SET OLDINDEX`, `E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N INDEXED BY I`, N = 70000, `SET I TO N`, `DISPLAY E(I)`.
   - `I` should become 4464, and another occurrence is shown. The old binary cuts the index this way with a fixed table of 60000.
   - HRCDRHCDIR4P: at most 65535 occurrences by index. RM sets OLDINDEX too. Refuse it or check at run time, with a row.
2. **Three refusals without a test at their place** (no row, no test found):
   - `CALL ... RETURNING` of such a group, crates/cobaltite-ir/src/calls.rs:734.
   - `USE FOR DEBUGGING ON` such a group, crates/cobaltite-ir/src/debugging.rs:202.
   - "has another such table in it", crates/cobaltite-semantics/src/layout.rs:131. TABLE-480 has only the table inside another one.
3. **MF receiver with the count in it (TABLE-460) is refused before the search is finished.** docs/evidence/README.md says "Not searched yet: the web". Finish the search, then decide whether it becomes a registered unspecified point.

Notes:
- Storage that ends early is compared in run and compiled, for a parameter (TABLE-470, 471) and for an address. The address message has a general interpreter test (pointers.rs:93), but no row has it with UNBOUNDED. Add one with SET ADDRESS OF and one with storage from ALLOCATE that is too short.
- Versions agree with the pages: MF from 3.0; IBM not in 4.2. The 5.1.1 manual has the word; I did not read its rules.
- IBM INITIALIZE refused: supported by p. 360 (6.5).
- `options_dump/hashes.tsv` is still to be regenerated, by the author's log.

**T0987, round 2: RETURN, small** (t0987.patch). Both points of round 1 are answered: every sender to RETURN-CODE is compared or refused, and the warning and the group refusal are tested. ACCEPT, STRING, UNSTRING and INSPECT of RETURN-CODE and its comparison with characters were refused already (old binary).
1. **`CALL ... USING BY CONTENT RETURN-CODE` without a platform is neither refused nor told.** crates/cobaltite-ir/src/calls.rs:970 refuses only BY REFERENCE; the next branch copies 4 bytes. Missed before.
   - With `S9(9) COMP` in the called program and big-endian rules, it gets 7 where P64 gives the high bytes, 0 (your MDR-531 for BY REFERENCE). On little-endian both give the same.
   - With `S9(18)` the run stops at the parameter's end, without naming P64. Refuse it as BY REFERENCE, with a test.
2. **The guide omits programs which now stop:** `MOVE` to RETURN-CODE of characters which can be more than 31 (`PIC X(80)`) or of a character function (`FUNCTION TRIM(X)`). Only design/mf-p64.md and MDR-557 say so. Add them to docs/using/directives.md:551 (en, zh, ja) with the remedy.

Note: `cut_comp_5` is applied before the temporary for functions; run the function case in compiled too. MDR-556 has only an interpreter test, and Java has four of its senders.

**T1029, round 2: PASS** (t1029.patch, on top of T0987). TLK-027 tests the count item behind its own table with ODOSLIDE and ODOOSVS, used and unused. The guide tells the old result and the other text in en, zh and ja.

**T1039, round 3: PASS** (1c0b92299)
- `no_longer_open` / `noLongerOpen` is the only place which removes an open cursor. I searched both languages: 4 callers each, the same ones (settled CLOSE, CLOSE, failed OPEN, error of a row fetched ahead).
- A statement prepared again meanwhile is not released (`stale`).
- The returned case is tested with COMMIT and ROLLBACK, MODE=ORACLE and ANSI, each also without the option, and with PREPARE before the CLOSE. PST-360 and PST-361 cover the database.
- PST-332 to 361 are in an ignored test which needs Oracle: the count must come from a run with the database.
- Note: the row in docs/using/input/databases.md:469 (en, zh, ja) names tests up to PST347; add PST360 and PST361.

Proposed line for cases.md: "A limit asked from the greatest number of occurrences: what does it do where there is none (UNBOUNDED)?"

## Review 2 (RETURN)

**T1069, round 2: RETURN** (/home/demo/Workspaces/koopa-rs-t1069-occurs-unbounded, uncommitted on 881366b63). `run` and compiled look sound apart from point 5. Java does not compile, and once it does, it fails the guide's own example. By reading; "old binary" is `target/debug/cobaltite` of the main checkout, used where I say so.

**Holding up**
1. **Compile error, crates/cobaltite-java/src/lib.rs:317.** `i.cobol.iter().flatten().chain(&i.arguments)` joins `&Argument` with `&Sent` (crates/cobaltite-ir/src/objects.rs:141, 152). Use two `any` calls. I found no other compile error.
2. **Java ends the run at every read of the whole group.** `text_of` (crates/cobaltite-java/src/texts.rs:257-261, unchanged) makes `l.text().substring(0, length)`. `l` has the laid-out size, up to 999,999,998 bytes, so the new `characters()` in Cobol.java throws "a record is used up to byte …".
   - Same path in `moved_text` (texts.rs:644-656, `replaceStart` and `replaceUsed`), so MOVE to the group or to a part of it fails too, as do comparison, `LENGTH OF` and `L(2:3)`.
   - Seen with the old binary: `OCCURS 1 TO 900 DEPENDING ON N` over 12 bytes, `DISPLAY L`. `run` shows `2AB`, Java ends with "offset 0, count 901, length 12".
   - Hits the guide's `display "amounts " amounts` and the rows marked Java `yes` which use the whole group or a part of it, e.g. TABLE-456 to 459, 484, 486, 490, 503 to 505.
   - Take only the used part of the area (`area.part(1, length)`, as `watched_area` does), with length 0 for TABLE-503.
3. **Java refuses to pass a group that has its storage by SET ADDRESS OF.** sharing.rs now counts the parameter as "addressed", so the CALL goes to `piece_code` (pointers.rs:91-103), which refuses a based record: "passing AMOUNTS to a parameter whose address is used, as it is not known which storage it is in".
   - The guide does exactly this (`call "adds" using used amounts`) and says that `run`, `compile` and `java` do the same. No row has it.
   - The old binary gives that message for a fixed table passed the same way to a parameter that is passed on to a program using its address.
   - Give the piece of the address (`Addresses.at(record.address())`) and add a row, also with a called program whose parameter is an ordinary one.
4. **TABLE-463 says Java `yes`, but Java refuses it:** `function max(e(all))` gives "the subscript ALL in a function of characters" (crates/cobaltite-java/src/functions.rs:183; seen with the old binary). Set it to `no` and say so in the guide, or do it.
5. **URR069 is not asked for `EXEC CICS … INTO(L)` nor for the DL/I area of INTO**, with the count inside L.
   - crates/cobaltite-ir/src/cics.rs:975 and dli.rs:317 build the area without `received`. The group is changed with its actual length: no refusal, no warning. By reading, not run.
   - docs/unspecified-behaviour.md says a statement which changes the whole group is refused by default (HRLHLHPDF40F).
   - Failing program: `EXEC CICS READQ TS QUEUE("Q") INTO(L) ITEM(1) END-EXEC` with dialect MF. Use `received` for areas that receive, with a row each.
6. **A new Java refusal has no test:** "OCCURS UNBOUNDED in a method, or in a group which INVOKE passes" (lib.rs:322). Add one test for the method and one for INVOKE.

**Round 1**
- OLDINDEX: answered (TABLE-493, 494).
- Three refusals without a test: answered. CALL RETURNING is TABLE-495, USE FOR DEBUGGING is in interp/tests/debugging.rs, the third branch is gone.
- Receiver with the count inside: the search is recorded, and URR069 is tested at the default (TABLE-460) and at `unguaranteed` (TABLE-505). Open only by point 5.
- Rows 480, 496 and 497 fit their pages; 493 to 505 have never run.

**Checked right:** MF from 3.0, IBM from 5.1. RENAMES over such a table is refused by the existing rule. An inner unbounded table is refused. The URR totals (55) match the inventory. The guide's refusal tables agree in en, zh and ja.

**Notes**
- Where Java finds an overrun only in `Cobol.Area` (COMPUTE with ON SIZE ERROR, STRING, UNSTRING), it compares with the storage of the root area. If the argument's record is only a part of that area, bytes behind the record could be used without a word. Not proved; try a record passed from a larger area.
- Still to regenerate: `options_dump/hashes.tsv` and Unspecified.java.
- Merge: t0997-mf-research has the same evidence anchor `mf-unbounded-receiver`; keep one section.

**Next run:** after 1 to 3, first table_cases with Java and `unbounded_tables_as_the_guide_tells_hrlhlhpdf40f`; they show 2, 3 and 4 at once.

**Proposed for cases.md**
- A table laid out with a very large maximum: does Java read the whole laid-out size before it cuts to the length by the number?
- A group whose storage comes from SET ADDRESS OF, passed on by CALL, in Java.
- A rule for receivers: also INTO of EXEC CICS and of DL/I, which do not go through `target`.
