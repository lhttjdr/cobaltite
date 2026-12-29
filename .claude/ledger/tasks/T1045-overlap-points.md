---
id: T1045
title: Overlapping storage in STRING, UNSTRING, INSPECT, INITIALIZE and IBM MOVE: both vendors call the result undefined, run gives one without a word
short: 重叠存储：结果未定义的语句
state: running
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1045-overlap
branch: t1045-overlap
depends: [T1030, T1046]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-java, crates/cobaltite-llvm]
progress: 85
batch: 294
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

## Time

- 2026-12-29 10:52 → 11:12 runtime-engineer (T1045, T1081 and T1082 together)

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
