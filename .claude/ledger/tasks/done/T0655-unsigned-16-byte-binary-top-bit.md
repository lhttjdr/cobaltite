---
id: T0655
title: run - a 16-byte unsigned BINARY with the top bit set is read as a negative number
state: merged
worktree: ../koopa-rs-t0650-java-comp
branch: t0650-java-comp
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
depends: [T0650]
started: 2026-12-26 11:15
updated: 2026-12-26 14:59
progress: 100
actual_min: 17
claims: crates/cobaltite-runtime/src/{number,lib}.rs, crates/cobaltite-native/src/unit.rs, crates/cobaltite-java, crates/cobaltite-interp/tests/{micro_focus,rm_cobol}.rs, apps/cobaltite-cli/tests/compile/binary-sixteen-bytes-mf.*, docs/{,zh/,ja/}{execution/semantic-rules,translation/java}.md
---

## Brief

Read, not measured (T0650, Notes for others): run gives a negative number for an unsigned binary item of 16 bytes whose top bit is set; Java ends the run there since T0650. First find which dialects have such an item (Micro Focus COMP-5/COMP-X of 16 bytes, GnuCOBOL binary-double? IBM ARITH(EXTEND) has none over 8) and what their pages say; measure with cobc for the GC dialects. Then make run and Java give the number, or refuse where the value cannot be held. If only non-MF dialects can reach it, lower to medium.

## Time

- 2026-12-26 11:15 → 2026-12-26 11:22 java-engineer (7 min)
- 2026-12-26 11:22 → 2026-12-26 11:25 reviewer (3 min)
- 2026-12-26 11:25 → 2026-12-26 11:30 java-engineer (5 min)
- 2026-12-26 11:30 → 2026-12-26 11:32 reviewer (2 min)

## Log

- 2026-12-26 11:07 pm: created from T0650.
- 2026-12-26 11:15 pm: dispatched, code first without the box (batch 281).
- 2026-12-26 11:22 java-engineer: pages. Micro Focus reaches it: BINARY (n) and COMP-5 (n), n 1 to 16, PICTURE up to 38 digits (HRLHLHPDF40Q); the item holds "the largest binary number for which the allocated storage has space" (HRLHLHCLANU943). COMP-X and COMP-5 of 19 digits or more have no layout here. RM/COBOL: 16 bytes for 19 to 30 digits, "always interpreted as a positive number" (User's Guide 12, pp. 466-467). IBM: 18 digits, 8 bytes.
- 2026-12-26 11:22 java-engineer: cobc 3.2, run locally: 9(38) COMP-X has 16 bytes, but reading it as a number (also 9(21) and more, over 8 bytes) ends with "buffer overflow detected", so it gives no value; COMP and COMP-5 end at 18 digits. Cobaltite does not execute COMP-X of GnuCOBOL. Priority stays high, as Micro Focus reaches it.
- 2026-12-26 11:22 java-engineer: 2 ** 127 and more has 39 digits and no room in Decimal (i128), so reading it is refused (`Fault::HighestBit`), also with ON SIZE ERROR; storing it (MOVE -1) stays. Found by reading and fixed: `Number::put` of such a result into COMP-5 (16) panicked in run (`expect("a number which fits its field")`).
- 2026-12-26 11:22 java-engineer: written, nothing compiled or run. Patch T0655.patch; the four patches on 70a5b4c28 give exactly the worktree.

- 2026-12-26 11:25 reviewer: read, nothing compiled or run; 1 must-fix (Java, CALL), see Review.
- 2026-12-26 11:30 java-engineer: MUST-FIX fixed. Every used unsigned binary item of 16 bytes is in `areas.tested`; COMP-5 (16) always, and BINARY (16) in LINKAGE, given by a CALL or in such a group, are in an area (`find_areas`), so pass and take_back copy characters. Found by reading and fixed too: a group passed by a CALL whose item of this kind no statement names decoded it in `set`.
- 2026-12-26 11:30 java-engineer: BY VALUE and INSPECT traced: run, compiled and Java share the lowering, which refuses both (more bytes than the system area, HRLHLHPDF804; no USAGE DISPLAY); RM has no BY VALUE. A numeric literal passed by a CALL has at most 8 bytes, so `give_number` refused it for 16 bytes before as well.
- 2026-12-26 11:30 java-engineer: nothing compiled or run. Patch T0655-review1.patch; the five patches on 70a5b4c28 give exactly the worktree.
- 2026-12-26 11:32 reviewer: T0655-review1.patch read, nothing compiled or run; PASS, see Review 2.
- 2026-12-26 14:59 java-engineer: compiled, tested and committed with T0660 in 760489900; counts and what changed since the review are in the log of T0660.

## Result

- Commit 760489900 on t0650-java-comp, tested on EC2; golden and NIST are left to the merge test.
Blocked: needs EC2. Progress 70 % = code, tests and docs written; compiling, tests, fixes and commit are open.

- run and compiled: `Number::get` refuses; compiled code reads items over 8 bytes through the runtime. Java: `Cobol.fromBytes` with the same text; an unsigned COMP-5 item of 16 bytes is always in an area, so that it is refused where it is read and not where it is stored.
- NICE of T0650: the refusal of NOT ON SIZE ERROR alone names SUM and RANGE, with a test.
- Tests: `sixteen_bytes_without_a_sign_hrlhlhpdf40q` (runtime, interpreter), `sixteen_bytes_without_a_sign` (RM), `more_than_eight_bytes_hrlhlhpdf40q` `functions_of_filled_items`, `sixteen_bytes_through_a_call_hrlhlhpdf40q` and `sixteen_bytes_read_elsewhere_hrlhlhpdf40q` (Java), `binary-sixteen-bytes-mf` (compiled).
- Patches, in this order: T0650.patch, T0650-review1.patch, T0650-review2.patch, T0655.patch, T0655-review1.patch, in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/java-281/`; the worktree has all of them, uncommitted.

Commands, besides those of T0650:

    ec2.sh t0650-java-comp 'cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-interp 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
    ec2.sh t0650-java-comp 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|binary-sixteen"'

Least certain, look here first: the area for a plain COMP-5 (16) item in Java, MOVE of the literal -1 to it, COMPUTE C = W + W with 39 digits, the RM test.
- 2026-12-26 11:22 pm: written; sent to review.

## Review

By reading only; nothing compiled or run. Paths under `crates/cobaltite-java/src/`.

MUST-FIX

1. Java reads the number where run only copies its bytes. `calls.rs`, `pass` and `take_back`, go through `stored.rs`, `bytes_of` and `put_bytes`, whose getter or `decoded` calls `Cobol.fromBytes`, which now throws. Main has no such check, so the program works there.
   - `01 C PIC 9(9) COMP-5(16). MOVE -1 TO C. CALL 'S' USING C.` with S: `LINKAGE SECTION. 01 P PIC X(16). ... USING P. DISPLAY 'IN'. IF P = HIGH-VALUES DISPLAY 'ALL' END-IF.` By run IN and ALL; Java ends at the CALL. The other way too: S puts HIGH-VALUES into P, and the caller never reads C as a number. With the same description on both sides Java also ends at the CALL, not in S.
   - Fix to try: put the items of `is_wide` (`areas.rs`) into `areas.tested` as well. Then `bytes_of` and `put_bytes` take the characters of the area (`cText()`). A COMP-5 (16) parameter is an area now, so it goes by the characters too. A parameter of BINARY (16) which is no area still goes by the value (`is_same_number`) and needs the same. Test both directions.

NICE

- `calls.rs`, `give_number`: a wide parameter is now an area, so a numeric literal BY VALUE for COMP-5 (16) is refused as "not described as the parameter". Loud and rare.
- No test of SORT, FUNCTION, a subscript, SQL, JSON/XML or CALL; by reading each goes through `Number::get`, and the fault is passed on.

Right by reading

- run: MOVE, comparison, DISPLAY, arithmetic, FUNCTION, SORT keys, SQL, JSON/XML and subscripts get the fault. NUMERIC is true for any binary item, file keys and group moves use bytes. `is_size_error` does not take HighestBit, so ON SIZE ERROR does not hide it.
- Storing: MOVE -1 gives all FF; W + W is within 16 bytes, so it is no undefined size error, and its highest byte is 96h. `lowest_bits` keeps the last 128 bits. The other panics of `Number::put` are gone.
- compiled: inline code only takes 1 to 8 bytes (`inline.rs:109`), so the usual reads are unchanged; run has one comparison more, for items without a sign.
- Tests: the values are right by hand, also 2 ** 120 - 1 cut to 30 digits for RM. Page IDs, the RM pages and the docs in three languages agree. No compile error seen.
- 2026-12-26 11:25 pm: 1 MUST-FIX (Java CALL) sent back.
- 2026-12-26 11:30 pm: fix written (T0655-review1.patch); re-review.

## Review 2

PASS, by reading only (T0655-review1.patch); nothing compiled or run.

- CALL, both directions: the items are in an area and in `areas.tested`, so `pass` and `take_back` copy the characters; also BINARY (16) in LINKAGE or given by a CALL, and equal descriptions on both sides.
- Groups with such an item which no statement names: the item is an area of its own in the class of the group, or is dropped as inner where the group is one. FILLER has its name (`name_item`), OCCURS and REDEFINES are handled; the `is_empty` filter is needed where neither description of a redefined item is named.
- Other programs: the new areas are only for unsigned binary items of 16 bytes. The `is_empty` filter also applies to shared and RENAMES storage and to items with any characters; no case found where the Java changes (inner areas are removed at the end of `find_areas`). Not proven: the Java tests of the batch have to show it.
- Tests: expected values right by hand; the refusal texts are in `calls.rs` and `strings.rs`, HRLHLHPDF804 is cited there. Docs changed in en, zh and ja.
- 2026-12-26 11:32 pm: re-review PASS; ready for the EC2 round (batch 281). Run all of cobaltite-java: the filter in find_areas (areas.rs) is wider than the task.
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:59 pm: committed 760489900, green on EC2; two late changes reviewed again, the merge goes on in parallel.
- 2026-12-26 15:01 pm: re-review of 760489900 PASS; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
