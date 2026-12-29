---
id: T1081
title: STRING whose sender overlaps the target takes bytes that were already changed (MF, NUM-422)
short: MF：STRING 源与目标重叠时结果错
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1045-overlap
branch: t1045-overlap
depends: [T1045]
claims: [crates/cobaltite-interp]
progress: 85
batch: 295
---

## Brief

Row NUM-422 of design/cases/rules-to-code.tsv (branch t0997-mf-research), HRLHLHPDFC07: STRING x(1:4) INTO x(2:7) gives aaaaafgh, we give aabcdfgh. Run, compiled, Java; per dialect as the rows say. Do it with T1045.

## Log

- 10:52 to 11:12: written with T1045, not compiled; same worktree, patch and commands, see T1045. `Stringing::one_by_one` in run and compiled, `putOneByOne` in Java; case NUM-422.

## Time

- 2026-12-29 10:52 → 11:12 runtime-engineer (T1045, T1081 and T1082 together)

## Result

Affected: STRING of Micro Focus from an item into itself gives another value (`aaaaafgh` for the row). Page: docs/using/overlapping-operands.md.

## Notes for others

## Review 1 (PASS)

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
