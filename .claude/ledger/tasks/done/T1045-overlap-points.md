---
id: T1045
title: Overlapping storage in STRING, UNSTRING, INSPECT, INITIALIZE and IBM MOVE: both vendors call the result undefined, run gives one without a word
short: 重叠存储：结果未定义的语句
state: merged
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0922-t1045-joined
branch: t0922-t1045-joined
depends: [T1030, T1046]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-java, crates/cobaltite-llvm]
progress: 100
batch: 296
commits: [44ca0a65b, 5ae51a8a2, 7b8820c6e]
---

## Brief

Part B of the table in tasks/T1030-*.md (19 rows). Undefined by the page is a registered point: refused by default, a level that takes the value of run. Raised only where the parts really overlap, before anything is changed; the same in run, compiled and Java. It stops programs that run today: Affected, guide with a tested example.

## Log

- 10:52 to 11:12: all code, cases and docs written; nothing compiled. Worktree /home/demo/Workspaces/koopa-rs-t1045-overlap, branch `t1045-overlap`, nothing committed: batch294 (134c70be9) with t0997-mf-research merged and the diff of T1030 (on 01b71fc74). That base is the loose commit 8018cd459; the draft on it is 9f3cfdded and `~/.cobaltite/patches/batch295/t1045-t1081-t1082-on-8018cd459.patch`. T1046 is not in the base: the patch name in the brief does not exist, and its successor (`1-t1046-on-batch294-with-t0963.patch`) conflicts in the STRING and UNSTRING files.
- Point URR061 `unspecified.run.overlapping-operands`, asked at the start of the statement (`Operation::Shares`, crates/cobaltite-ir/src/shared.rs), in run, compiled and Java. `check.storage.shared` tells it from the descriptions.
- Cases: NUM-420 to 447 and 449 to 483, FILES-520 to 523 and 530 to 547, CALLS-569, 573, 580 to 582, 584 to 596. Guide `docs/using/overlapping-operands.md` with its test.
- NUM-424 and 451 had STRING into a group, which Micro Focus forbids; they now use `g(1:8)`.

On a machine:

1. `cargo check --locked --workspace --tests`, no warnings.
2. Write: `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`; `COBALTITE_WRITE_CASES=1 cargo test --locked -p cobaltite-cli --test arithmetic_cases the_table_has_the_cases` (63 rows into design/cases/move-arithmetic.tsv).
3. `-p cobaltite-runtime shared`; `-p cobaltite-rules`; `-p cobaltite-semantics`; `-p cobaltite-interp`; `-p cobaltite-java`; `-p cobaltite-native`; `-p cobaltite-cli --test arithmetic_cases --test call_cases --test file_cases --test strings_cases --test three_ways`; `--test manual_pages`.
4. precheck, then one commit for each task.

- 11:17: patch made anew (9ee507ef0), not compiled. NUM-474 confirmed by the PM: section of its own in the guide, told by check, tested. INTO whose element the record numbers was asked before the READ, a defect of the first patch: corrected (FILES-548 to 551, HRLHLHPDFB02 "after the record has been read"). Rows NUM-484 to 495: `MOVE X TO I T(I)`, ADD GIVING, REMAINDER (484, 485, 488 to 491 `wrong`, the point has to be asked right before that receiver), UNSTRING (492 to 495, found once at the start).
- For the rebase on T1046: 492 to 495 need his rule. He puts the kept values before the statement; `Operation::Shares` is inserted at the start of the statement and has to stand after them, as its places read them.
- 11:27: review 1 corrected, patch 7013f42ce, not compiled. (1) UNSTRING: INTO, DELIMITER IN and COUNT IN are no pairs among themselves (NUM-426, 458 run now; 506, 507). (2) check: two counters of INSPECT are not told (508, 509). (3) `ADD 1 TO N NR`: IBM a pair, p. 326 names all operands (500, 502, 503); MF none, each result is a statement of its own (HRLHLHDPF60RU032; 501); check and run say the same. (4) IBM: to a JUSTIFIED item it is the point (505). Notes: functions as sender (498, 499); guide names MOVE of a number to its redefinition and the table fill (511 to 513); SET, ACCEPT, JSON, XML told as not checked; LINKAGE arithmetic CALLS-650, 651. Java `shares_now`: by reading sharing.rs, two records with several names are always in areas, so ordinary LINKAGE items are not refused; a group with OCCURS DEPENDING ON and an item in it were, corrected but for IBM's MOVE to an item later in the group.
- 11:27: new point URR068, MF STRING of a part of an item into itself whose delimiter the moved characters cover or make (NUM-496, 497, 514; evidence #string-delimiter-in-itself, web not searched).
- 2026-12-29 11:44: review 2 corrected in draft 4 (snapshot f3263017f, same patch file): headline of the guide, web search of URR068 in the evidence, unreachable `return` in native. Second patch `t1045-late-receivers-on-f3263017f.patch` (snapshot f6f7000a2): a receiver which an earlier receiver numbers is asked when its turn comes, in run, compiled and Java; NUM-484, 485, 488 to 491 are `right`, NUM-516 to 523 are new. Values at `unguaranteed` computed by hand, and the same from main's older binary. Not compiled.

- 2026-12-29 13:52: commit 44ca0a65b on f8c6d4dc7, precheck ok (501 s). Results and what was corrected: T1045, "On f8c6d4dc7".
- 2026-12-29: 7b8820c6e on `t0922-t1045-joined` (review point corrected in 5ae51a8a2, batch295 up to 61de52956 merged). Details: T1045, "With batch295".

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 10:52 → 11:12 runtime-engineer (T1045, T1081 and T1082 together); review 1 until 11:27, start not noted
- 2026-12-29 11:38 → 11:44 runtime-engineer

## Result

Decisions to confirm:

- MF: a MOVE to a redefinition which starts at the same byte (NUM-474) is refused by default (confirmed by the PM).
- IBM NUM-438 has `a2 = a + a1 * 2`, as a1 and a2 of the row share no byte.

Affected: programs of MF and IBM with such overlaps ran and now stop before the statement, for IBM also `MOVE X(3:6) TO X(1:6)`. IBM MOVE to the right fills byte by byte where the characters before the target are all the same. Page: docs/using/overlapping-operands.md.

Limits: a pair is not checked where the statement can change before what the place of the receiver depends on (`MOVE X TO I T(I)`); `check` tells whole items only.

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, dce94e7d4). A row moves with its id into the table of its area, with its case program, when it is coded. NUM-420 to 445, FILES-520 to 523; evidence `#overlapping-operands`. The rule is wider than the title: arithmetic, READ/RETURN INTO, WRITE/REWRITE/RELEASE FROM. Two defects which are no points: MF STRING within one data description (NUM-422), GC UNSTRING into its own sender (NUM-445). To decide first: for IBM the point also stops `MOVE x(2:) TO x(1:)` and `MOVE x TO x(2:)` (NUM-432). CALLS-580 to 596 and 608 then get the refusal at the default level.

### Research, 2026-12-29, 2

Second part, e7420372d: rows NUM-446 to 448 new, NUM-431, 441 and 443 changed. By IBM's own words two forms are settled and run: both operands begin at the same byte (NUM-446), and the fill with one character (NUM-447), where run gives a wrong value today. The shift to the left stays the point. Unguaranteed for a shift to the right: byte by byte from the left. A check message only for a certain overlap; the message names the setting.

## Review 1 (RETURN)

**T1045 RETURN (points 1 to 4), T1081 PASS, T1082 RETURN (point 5).** By reading. I built nothing; I only tried small programs with main's older binary and with cobc 3.2. I read the patch. The worktree has moved on since: only its `shared.rs` differs among the four product files I compared.

**Wrong, by page**
1. **UNSTRING refuses valid programs (MF and IBM).** `pairs` in crates/cobaltite-ir/src/shared.rs compares INTO, DELIMITER IN and COUNT IN with one another, across all fields.
   - HRLHLHPDFC0B names identifiers 1 to 3 against 4 to 8, then 4, 5, 6 against 7 or 8, and 7 against 8. It does not name 4, 5 and 6 among themselves. All three only receive, so the general rules (HRLHLHDPF60RU031; IBM Language Reference 6.4, "sending and receiving fields", pp. 326 and 327) do not cover them either.
   - Scenario: `UNSTRING L DELIMITED BY "," INTO A DELIMITER IN W W A`, with W as a dummy item. Main gives `def/b`; the patch stops it, saying "the manual calls the result undefined", which is false.
   - Rows NUM-426 and NUM-458 expect this refusal and are wrong. Keep only the pairs with POINTER or TALLYING.
2. **`check` warns about a very common valid program.** In crates/cobaltite-semantics/src/overlaps.rs, `INSPECT X TALLYING N FOR ALL "a" N FOR ALL "b"` has two uses of N, both `Update` (uses.rs:1026). `is_same_told` is true for INSPECT, so it reports "INSPECT with N and N … the run stops here by default". The run has no such pair and goes on. HRLHLHPDF90C does not name counter against counter. No test has two counters.
3. **`check` and run disagree on arithmetic with several receivers.** For `ADD 1 TO N NR`, where NR redefines N, `check` says that the run stops. The run compares each receiver only with the value and with itself (`s.with`), so it goes on without a word. NR is read after N was changed, and IBM p. 326 speaks of all "operands in an arithmetic statement". The pair belongs in the run for IBM. For MF, decide it, and let `check` say the same.
4. **IBM: a MOVE to a JUSTIFIED item at the same byte is accepted without a word.** `Allows::Characters` also takes `Kind::RightText`. `MOVE X TO J`, with J `PIC X(3) JUSTIFIED` redefining X, gives `fghdefgh`. The evidence for "same first byte" (NET750, NUM-446) is a left-justified move where each byte goes onto itself; here it does not. Only `Kind::Text` receivers may have that exception, and the rest are URR061.
5. **GnuCOBOL: a regression in run and compiled (T1082).** The delimiters are read again with their subscripts (`self.text_of(d, …)` in interp strings.rs; `self.operand(d)` in the loop of emit.rs).
   - Scenario: X = `ab,cd;ef`, D(1) = `,`, D(2) = `;`, I = 1: `UNSTRING X DELIMITED BY D(I) INTO A COUNT IN I B`.
   - cobc 3.2 and main give `[ab    /cd;ef /2]`. With the patch, D(2) cuts B to `cd`.
   - Java re-reads only when a field can touch the delimiter itself, so it stays right and the three ways differ. Find the place of each delimiter once and re-read only its bytes. Add a row for it.

**Already corrected in the worktree, not in the patch**
- READ INTO with a subscript in the record: the patch evaluates the target before the READ. With an EXTERNAL record, or one whose address is taken, `READ F INTO LK-T(REC-N)` would stop on an old subscript. The newer `shared.rs` handles this (FILES-548, 549). Review that version, not this patch.

**Checked and in order**
- Operands which share no byte at run time, and the same item on both sides in MOVE and arithmetic.
- The MF exception of one data description entry, which UNSTRING, INSPECT and INITIALIZE do not have.
- NUM-474 (MF, a redefinition at the same byte): the page supports the refusal, as only one entry is excepted. It stops a common form such as `MOVE WS-9 TO WS-X`, so name that form in the guide.
- READ, RETURN, WRITE, REWRITE and RELEASE against their pages, and NUM-438.

**Notes**
- No row has a function as sender: `MOVE FUNCTION UPPER-CASE(X) TO X` and `COMPUTE N = FUNCTION NUMVAL(X)` with N in X. Both go on by the code; pin them in the three ways.
- IBM also names SET (Language Reference 6.4, "SET statement") and ACCEPT, JSON and XML (p. 327). They are not checked, and the guide does not say so.
- Doubt: Java's `shares_now` refuses to translate a program whose operands can be one storage but are not in areas. Look for programs which it translated before, mainly arithmetic between LINKAGE items.
- Doubt: MF `STRING X DELIMITED BY SPACE INTO X(2:7)` looks for the delimiter before the characters move. The page does not settle that order.
- IBM: filling a table by its first element (more than one character) is refused, as no source settles it. The guide should name this common form.

Proposed line for cases.md: "Two operands which only receive are no sender and receiver; one item named twice in a statement (two counters, a dummy item) is no overlap."

## Review 2 (RETURN)

**T1045 RETURN (small), T1081 PASS, T1082 RETURN (one point), T0922 case table: correct 6 rows first, T0912 RETURN (one word in three guides).**
I read everything and compiled nothing. I ran only cobc 3.2, main's old binary and a Python copy of the Oracle rule. T1045/T1081/T1082 is patch 7013f42ce.

**T1045: all four points of review 1 are answered, with rows** (NUM-426, 458, 500 to 509). URR068 does not stop the usual STRING forms: append at the same byte (NUM-514), other items, parts without a shared byte, BY SIZE. It is tested at both levels in the three ways. The guide says the same in en, zh and ja. Three small corrections:
1. The guide says that a shared byte "by a subscript" stops the program. `MOVE X TO I T(I)` (also ADD GIVING and REMAINDER; NUM-484, 485, 488 to 491) goes on without a word. Only `design/` tells this limit. Add it to `docs/using/overlapping-operands.md` in the three languages.
2. URR068 refuses, but its evidence says "Not searched: the web". `evidence.md` asks for that search first.
3. `crates/cobaltite-native/src/strings.rs:97-98`: `ctx.fail` returns `!`, so `return false` after it is an "unreachable statement" warning. Remove that line. I saw no compile error.
- Note: URR068 stops when that item's turn comes, after earlier items were moved. The guide's headline says "before the statement changes anything".

**T1082: the subscript point is answered (NUM-510), but a function as delimiter is still evaluated again, in run only.** Missed before.
- `crates/cobaltite-interp/src/strings.rs`, in the loop: `None => self.text_of(d, …)`.
- Program (GC): X=`b,cbd,e `, D=`,`: `UNSTRING X DELIMITED BY FUNCTION LOWER-CASE(D) INTO D Z Y`, with Z and Y PIC X(4).
- cobc 3.2 and main give `[b/cbd /e   ]`. By reading, run with the patch splits again at `b` and gives Z=`c`. Compiled keeps the first value, and so does Java here. Java evaluates the function again when an INTO item can touch X or a delimiter item (`held` in java `strings.rs`).
- Keep the text of a delimiter which is no item, and add a row.

**T0922 case table: the other pages I opened support their rows, but these are called open and a page settles them** (all Enterprise Developer 2.1 unless named):
- 782 and 784: HRLHLHPDF40S (VALUE OF). HRLHLHPDF405 is BLOCK CONTAINS. The item's content is the external name, and the item must be in WORKING-STORAGE. FILE-ID "cannot be used" when ASSIGN has a name, so 784 is a refusal.
- 739: READ of a sequential file has no PREVIOUS (diagram of HRLHLHPDFB02), and START is "not available" for it (HRLHLHPDFC05). Refused.
- 781: the diagram of HRLHLHPDF209 does not underline FILE, so it is an optional word: same as 219.
- 773: HRCDRHCDIR3Z: 39 by default. FILES-040 to 042, 284 and 285 already have this for other key differences; add only the split key.
- 779: `fhorgs` SE says "the OPEN statement causes a x"0D" to be written", without excepting EXTEND. Use it, or say why not.
- 744: `fhscod` SE also has RT210 "File is closed with lock" = 38, not tied to OPEN. That is the same kind of inference as 743 (35), so treat both alike.
- 761: supported by the diagram, as only the indexed format has WITH SIZE.
- Open as stated: 738, 759, 760 and 783. I did not check 746, 748, 749, 750 or the six rows accepted without a word.

**T0912: the conversion is right; one false statement in the guide.**
- Must: `docs/using/input/sqlca.md:152` (zh and ja :154) says that 12 / 7 is 20 units **above** the nearest number. It is 20 **below**: `oci-9.txt:48-50` has `c7 b6 …` against the nearest `db b6 …`. 1.9, .35 and .7 are above, as told. With that word changed it is a PASS; I need not see it again.
- My own copy of the rule gives all 10194 values of `oci-16.txt`, and all 49 FLOAT values I could parse from oci-4, 9, 10, 13 and 14.
- Outside the measured set:
  - 39/40 digits: only the first 9 pairs count, so the cut to 38 digits changes nothing. Tested by each way a value comes.
  - Negative: the sign is put on at the end.
  - Near 0 and large: measured from 1E-130 to 9.9E125 for COMP-2.
  - COMP-1: 1.2E-38 and 3.4E38 fit, and 1E-38 is -1426. The exact borders between are assumed, the same in Rust and Java.
- Rust and Java: same steps, same order of additions, same limits, by reading.
- USQ132: no mention is left in the worktree, whose diff is the patch.
- Change table: old and new value and what to do are there, with a tested example (1.89 to 1.90). I read en in full, and ja and zh only in part.
- Note: the comment of `asOracle` in `Cobol.java` names `design/probes/procobol-sqlca/floating.py`, which does not exist; it should be `m16.py` and `oci-16.txt`.
- Not run here: the new Oracle program hostfloat-digits, the changed long-comp1, long-comp2 and long-second, and the Java `sql` tests.

Proposed line for `cases.md`: "An operand which is read again in a loop: also as a function, whose argument the loop changes."

## Review 3 (RETURN)

**T1045 RETURN (one point, in patch 2). T1082 PASS. FILES-107: 9/129 holds, for WRITE. FILES-853: upper case holds for Micro Focus, and there is a better page.**
By reading. The new code was not run. I ran the main checkout's old binary and cobc 3.2.

**(1) Review 2: all points answered**
- T1045: the limit on receivers numbered by a subscript is replaced by the check itself, and the guide says so in en, zh and ja. The web search for URR068 is recorded. The `return false` after `ctx.fail` is gone. The headline now names the cases that stop in the middle of a statement.
- T1082: a delimiter that is no item keeps its text (crates/cobaltite-interp/src/strings.rs, `delimiters_at`), with row NUM-515. cobc 3.2 gives the row's `[b/cbd /e   ]`.

**(2) Patch 2: must be corrected**
- **Valid IBM programs stop.** crates/cobaltite-ir/src/shared.rs, `Operation::Compute` in `pairs`: `s.with` of ADD TO, SUBTRACT and MULTIPLY BY contains the receiver itself (statements.rs:1789, `t.as_expression`). It is then paired with itself as a sender "found at the start". Micro Focus leaves that pair out (`is_one_entry`); IBM does not.
  - Fails: `--dialect IBM`, `01 I PIC 9 VALUE 0.`, `02 TE PIC 99 OCCURS 3`, `ADD 1 TO I TE(I)`. The old binary shows `1/020203`. By the new code TE(0) is looked up before the statement, so it stops with "a subscript of TE is 0, and has to be from 1 to 3". This is the usual "count, then fill" form with a counter that starts at 0. All three ways look the place up at the start.
  - By this task's own rule each receiver is found when its turn comes (pp. 326 and 366). cobc with `-debug` also refuses this program, but that is evidence for GC only.
- **Java refuses more than before, from the same pair.** `compute_hexadecimal` and `compute_hexadecimal_checked` (crates/cobaltite-java/src/hexadecimal.rs:374 and 402) never call `shares_late`, so `all_shares_asked` refuses.
  - Fails: IBM, `TE COMP-2 OCCURS 3`, I = 1, `ADD 1 TO I TE(I)`. The old binary translates it, and `run` shows the right result.
- **Fix:** do not pair a receiver with itself. The two are always the same place, so nothing is lost. Add rows for I = 0 and for COMP-2, both IBM, three ways.
- **A refusal without a test:** `late_is_not_yet` (crates/cobaltite-java/src/sent.rs:456) has no test, neither for several operations nor for "not asked". After the fix, call `shares_late` in the two hexadecimal loops too. Then test each place that can still be reached, and make an unreachable one an internal error.

**Otherwise sound**
- I found no other valid common form that now stops. `MOVE T(I) TO J T(J)` is allowed: one data description entry for Micro Focus, the same start for IBM.
- Order and moment of the check are the same in run, compiled and Java for MOVE, for ADD and COMPUTE without hexadecimal floating point, and for DIVIDE REMAINDER.
- cobc 3.2 (`-std=mf`, measured for GC only) gives the `unguaranteed` values of NUM-484, 488, 490, 518, 520 and 522, and the output of 516.
- Compile errors: none found by reading.
- Note: in crates/cobaltite-interp/src/lib.rs the comment "Evaluates the value, and sets the targets in turn." now stands above `shares`. Remove it there.

**(3) T0922**
- **FILES-107, WRITE of record 0: 9/129, not 24.**
  - RT129 "Attempt to access record zero of relative file (Recoverable)": the RELATIVE KEY has to be greater than zero (`emrunt`, Server Express 2.0; `system-reference-2-58`, the 3.2 books). It still exists as COBRT129 in Enterprise Developer 8.0 (title of HRERRHRERR2O in `toc.json`).
  - 24 is only for writing beyond the boundaries, or for a number too long for the key (HRLHLPDF613U906, `fhscod`).
  - Keep the row to WRITE. For READ, REWRITE and DELETE of record 0, 23 ("that record does not exist") fits as well, so they need rows of their own.
  - I found no page `BKMAMASCODS004` under `reference/`. Correct the id before the START row rests on it.
- **FILES-853, name from the SELECT: upper case. Yes, for Micro Focus.**
  - The HP book is a reprint of the Micro Focus COBOL System Reference (Issue 2, April 1994, COBOL 3.2; `reference/README.md:171`).
  - "Later editions are silent" is not right: `object-cobol-4.1/fhname.htm` has the same sentence, "the logical (internal) filename is folded to upper case by the Compiler". Cite both. I found it in no `fhname` page after 4.1. HRLHLHPDF209 (ED 2.1) only says that the name is "the same as file-name-1", which does not contradict it.
  - The sentence is about `ASSIGN TO [DISK]` without a literal and without FILE-ID. Using it for UFI016 (PRINTER) is an inference, so UFI016 stays a point, with this as its evidence.

**Proposed line for cases.md:** "A check that finds an operand earlier than the statement does: the subscript is still 0 or out of range then (`ADD 1 TO I T(I)` with I = 0)."

## On 569d9b11d (12:06, not compiled)

- Worktree `../koopa-rs-t1045-on-295`, branch `t1045-overlap-on-295`, nothing committed. Snapshot cb669e76b, patch `~/.cobaltite/patches/batch295/t1045-t1081-t1082-on-569d9b11d.patch` (one patch for T1045, T1081, T1082; it replaces the older ones). Merged with 8018cd459 as base, so that only this task's lines are in it.
- Review 3: a receiver is not paired with itself; both loops of hexadecimal.rs call `shares_late`; "not asked" is an internal error; the refusal for a MOVE split by kind of item has NUM-529 and 580; the comment stands above `compute`. Rows NUM-524 to 528 for I = 0 and COMP-2.
- **Row ids changed**: java-values-294 (6a0678cee) has NUM-460 to 476, T1104 NUM-530 to 537. Here 460 to 476 are now 560 to 576 (474 is 574), 530 is 580.
- **Found while merging**: characters which are not known (SQLERRD(5) after COMMIT, USQ076) lost their mark where they are moved again: MOVE with BYTE-MODE-MOVE (so on 569d9b11d too) and STRING within one item. And the fill of IBM looked at bytes which are not known. Corrected in run and compiled, test `characters_not_known_which_are_moved_again_...` in guide_sqlerrd.rs.
- Left to t0997: design/rules-to-code.md and its table (not in 569d9b11d; NUM-420 to 448 and FILES-520 to 523 have to leave them when that branch comes) and the section `mf-count-item-place` of the evidence.
- T1046 is not in 569d9b11d: its held values have to stand before `Operation::Shares` when both are joined (NUM-492 to 495).

On a machine, in this order (`tools/dev/pool-run.sh <machine> <worktree> '<command>'`):
1. `cargo check --locked --workspace --tests`
2. `COBALTITE_WRITE_CASES=1 cargo test --locked -p cobaltite-cli --test arithmetic_cases` writes design/cases/move-arithmetic.tsv; copy it back. Then the generated `Unspecified.java` and the options dumps of cobaltite-rules, as their tests say.
3. `cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases --test call_cases --test file_cases --test guide_sqlerrd --test three_ways`
4. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-runtime -p cobaltite-ir -p cobaltite-semantics -p cobaltite-interp -p cobaltite-java`

## On f8c6d4dc7 (2026-12-29 13:52, committed as 44ca0a65b)

- Worktree `../koopa-rs-t0922-t1045-joined`, branch `t0922-t1045-joined` (one commit). This replaces the tree `../koopa-rs-t1045-on-295`.
- Compiles without a warning. Arithmetic table: 458 of 463 rows were right at the first run in which programs ran.
- **Found by running, corrected:**
  - the registry took one scope for a point, URR061 has two (`MF, IBM`): every program ended. A point can have several scopes now, each known; tests in crates/cobaltite-rules/tests/unspecified.rs.
  - `check.storage.shared` was never told: overlaps.rs compared the name of the verb with the `statement` node around it.
  - NUM-478 expected 1258, which does not fit PIC 99 (size error, refused as undefined): now `a / 100 + a1`, 1224.
- **For T1046:** NUM-492 to 495 (UNSTRING into an item and the element it numbers) are marked `wrong`, as places are found once at the start only with T1046. The test fails when they become right: whoever joins T1046 writes `right` and runs COBALTITE_WRITE_CASES=1. The held values have to stand before `Operation::Shares`.
- **Also found and corrected:** neighbouring bit items in one byte were refused (NUM-581, 582); Java refused IBM READ INTO (FILES-531, 532, 550, 551); calls-497 and calls-700 rest on URR061; tests of older rules which now get URR061 expect the refusal and, at `unguaranteed`, the old value (micro_focus_bits.rs, types.rs).
- **Green:** `cargo check --workspace --tests` without warnings; arithmetic_cases, call_cases, file_cases, guide_sqlerrd, three_ways, micro_focus_bits; crates rules, ir, semantics, java, runtime. file_cases and the whole crates ran before the last corrections (test expectations, two `_` arms named); the rest after, or in the precheck. Not run: the full suite, golden, NIST.
- **Open:** three lines in found.md (SCREEN without a dialect, bit item with a variable subscript, race in three_ways).

## Review 4 (RETURN)

**44ca0a65b (T1045, T1081, T1082): RETURN, small.** One defect, in `check` only. I found nothing to correct in run, compiled or Java. By reading; no build and no run of the new code.
1. **`check` says of valid file statements that the run stops, and it does not.** `crates/cobaltite-semantics/src/overlaps.rs`, `shared`. Missed before: until this commit the check never told anything. C 6, M 2, R 5, G 1, U 8.
   - **WRITE** (REWRITE and RELEASE share the arm): `read` and `changed` are both all named items, so ADVANCING counts as an operand. `WRITE R FROM LINE-AREA AFTER ADVANCING SPACING-N LINES`, with SPACING-N in LINE-AREA, is told as "WRITE with … the run stops here by default (URR061)". So is `WRITE R AFTER ADVANCING RN`, with RN in R and no FROM. The run only pairs the FROM item with the record (`crates/cobaltite-ir/src/shared.rs`, `is_file`). The graph of main's older binary has SPACING-N as a read of that WRITE.
   - **READ, RETURN**: `read` is every implicit write, so FILE STATUS counts too (`tests/uses.rs:217` lists `FS Write`). `READ F INTO WS`, with FS in WS, is told; the run has no such pair.
   - **Correction**: compare only the FROM item with the record, and only the records of the file with the INTO item. `operands_which_share_storage_hrlhlhdpf60ru031` has no file statement: add READ, RETURN, WRITE, REWRITE and RELEASE, each told and not told, with these three programs. With that done and green I need not see it again.
**In order:** review 3 is answered (a receiver is not paired with itself, both hexadecimal loops ask, rows NUM-524 to 529 and 580). I found no valid program settled by a page that stops in the run: MF excepts one data description entry, but not for UNSTRING, INSPECT and INITIALIZE, whose pages say so; IBM keeps the same first byte and the one-character fill. The three ways ask before the statement; the late receivers and URR068 are told in the guide. The message names `[unspecified]` and `--unspecified URR061=<level>`. The guide (en in full, zh and ja in part) says who stops and what to do. NUM-492 to 495 are left for T1046.
**Notes (do not hold)**
- `check` is silent where literals settle it, as IBM `MOVE X(3:6) TO X(1:6)`, and for `WRITE R FROM R`, which the run refuses. The guide says "where the descriptions of the items alone tell it", so nothing false is told. C 3, M 1, R 4, G 0, U 7.
- Bit items with a variable subscript can be refused without a common bit; already in found.md. C 4, M 0, R 1, G 0, U 4.
**Proposed line for cases.md:** "A check built on the list of uses: which uses are operands of the rule, and which are only named (ADVANCING, FILE STATUS, keys, lengths)?"

## With batch295 (7b8820c6e, 2026-12-29)

- **Review point:** `check` compares only the record with FROM or INTO; records of one file are one storage. Test `records_which_share_storage_...` in crates/cobaltite-semantics/tests/uses.rs: five statements, told and not told, with the three programs of the review.
- **Merge:** no ids to renumber. STF-036 is settled (XXXX, one character after the other); STF-070, 107, 108, 250 have URR061. `--- not yet` words for NUM-529, 580 to 582. One notation of the dialect in arithmetic_cases.txt. tests-for.tsv has a line for crates/cobaltite-ir/src/shared.rs.
- **Green on the merge of 61de52956:** check without warnings; arithmetic, call, strings, directive, file, control, data and table cases, three_ways; rules (design_cases, docs_contents, manual_pages, unspecified); semantics (uses, names, types); interp (micro_focus, micro_focus_bits); java (unspecified, micro_focus): 608 passed, 0 failed. The other tests of tests-for.py ran green on the merge of 82e4e6451.
- **Still to run:** `tools/dev/precheck.sh <base>` on the machine after the final commit of 295 is merged; on the merge of 82e4e6451 all its steps but the tests were ok, and those which failed are green now.

## With main 71a5ff7b3 (2026-12-29, not committed, not compiled)

- The merge stands uncommitted in the worktree; patch against main `~/.cobaltite/patches/batch296/t1045-t1081-t1082-on-main-71a5ff7b3.patch`, tests `~/.cobaltite/patches/batch296/t1045-tests.txt`. The branch is at 7b8820c6e.
- Seven files conflicted: six with lists or tables (URR061, URR068 and URR069), the union; `operations()` of crates/cobaltite-java/src/statements.rs leaves out both the checks of shared storage and those of DE-EDIT"1".
- Not marked by git: `numbers_into_floats` in crates/cobaltite-ir/src/lower.rs names every operation; `Shares` was added.
- To look at in the run: rows of main whose operands share storage meet URR061 now, also the pinned results of run (`three_ways`).

## On join296/29: one item for USING and RETURNING (2026-12-29 18:13)

- The class `sum` is from docs/using/methods.md, not from HRLHLHPDFX06, and our own test client gave M to USING and to RETURNING. `opusob` ("Message Sending", Server Express 2.0 and 4.0 SP2) calls that form unpredictable, so URR061 stays and the test and the guide were corrected.
- Patch `~/.cobaltite/patches/batch296/t1045-invoke-same-item-on-join296-29.patch` (worktree koopa-rs-t1045-296, not committed): test, CALLS-840, guides in three languages, evidence with its two repeated copies removed.
- Tests on i-096d382107f05f1da: objects 115/115, call_cases CALLS-840 with run, compiled and Java, manual_pages, docs_contents, unspecified_files, the guide on overlapping operands, three_ways for the test of the guide: green. design_cases red for 7 rows of other tasks.
