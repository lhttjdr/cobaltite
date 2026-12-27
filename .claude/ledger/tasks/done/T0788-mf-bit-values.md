---
id: T0788
title: Micro Focus - USAGE BIT at level 14, part 2: VALUE, MOVE, comparison, INITIALIZE, DISPLAY in run
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.0
progress: 100
updated: 2026-12-27 10:06
actual_min: 84
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0788-bit-values
branch: t0788-bit-values
depends: [T0774]
claims: []
commits: [be9bd0dba]
---

## Brief

Part 2 of the split in the Result of T0774. T0774 gives the layout; run refuses programs with storage for a bit item.

## Time

- 2026-12-27 04:05 → 04:41 (usage limit) runtime-engineer
- 2026-12-27 08:01 → 08:04 runtime-engineer
- 2026-12-27 08:08 → 08:17 runtime-engineer
- 2026-12-27 08:19 → 08:20 runtime-engineer
- 2026-12-27 09:31 → 10:06 runtime-engineer

## Log

- 2026-12-27 03:11 pm: created from the report of T0781 and T0774.

- 2026-12-27 04:05 pm: dispatched, code first (box off).
- 2026-12-27 04:41 runtime-engineer: code, registry points, Java rows and docs written; tests drafted.
- 2026-12-27 08:04 runtime-engineer: moved to b0bfca94a (conflicts in lower.rs, java micro_focus.rs and the evidence docs resolved, both sides kept), tests checked by reading against the code, inventory rows, patch saved. Progress 80 %: all is written, nothing is compiled or run. Needs EC2.
- 2026-12-27 08:17 runtime-engineer: the three findings of the review done, JUSTIFIED refused, patch refreshed; nothing compiled. Progress 85 %.
- 2026-12-27 08:20 runtime-engineer: second review done (two test lines, VALUE before PICTURE 1), patch refreshed; nothing compiled. Needs EC2.

- 2026-12-27 10:06 runtime-engineer: tested on EC2, committed be9bd0dba (progress 100: all related tests green).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

**State now (10:06): commit be9bd0dba on dcab5fcc4 (batch 284 base).** This replaces "nothing compiled or tested" below.

- check --workspace --tests: 0 warnings. rules 249/249 (options dump, dialect_questions, manual_pages included), runtime and semantics green; interp micro_focus_bits 19, micro_focus 189 (4 ignored), micro_focus_dialects 20; java micro_focus 119, unspecified 2; cli compile 28, none skipped. Not run: the other tests of interp, java and cli, golden, NIST.
- Fixed after the first run: BINLIT inside a program was refused as "not before a program"; the new dialect questions are the rule `has_micro_focus_bits`.
- hashes.tsv: beside BINLIT and the new field, the rows of the record lock settings changed (WRITELOCK, RETRYLOCK, DETECTLOCK, FILESHARE, RM, `write_locks` …). They were missing on dcab5fcc4 (043b96487, 999b60675), so the dump test should be red there without this commit (inferred from the diff, not run); not from T0788.


Patch: C:/Users/lhttjdr/.cobaltite/patches/T0788.patch, on b0bfca94a (`git apply --check` passes). **Nothing was compiled or tested.**

- `run` executes bit data items and bit groups in VALUE, level 88 and SET TO TRUE, MOVE (also CORRESPONDING), = and NOT =, INITIALIZE (also REPLACING BOOLEAN) and DISPLAY. All in the new `crates/cobaltite-ir/src/bits.rs`; only its functions give a place as `Kind::Bits`, everywhere else `kind_of` and `place_in` refuse the item before the run. Runtime: `crates/cobaltite-runtime/src/bits.rs`; layout: `Layout.bits`.
- Pages: HHPTCHPTIP05 = uyr1742952957772 "Manipulating Bits", HRLHLHPDFA02, 90B, 40G, 40Q, 40R, 40V, 60A, 60C, 60I, 80D, GUID-653C3E8B.
- New points: UDT055 comparison of different lengths (refuse; unguaranteed = zeros), UDT056 bits with an alphanumeric group (no level accepts), UDT057 INIT-BY-TYPE (no level accepts). Search record: `docs/evidence/micro-focus.md#mf-bit-items`. Next free: UDT058.
- java: "not supported in Java yet: …"; compile: "not supported when compiling: …", both before anything is translated.
- Tests: `crates/cobaltite-interp/tests/micro_focus_bits.rs` (new), and changed ones in micro_focus_dialects.rs, model.rs, java micro_focus.rs, cli compile.rs, unit tests in runtime bits.rs. No program that runs on main is refused now.

EC2:

```
cargo check --locked --workspace --tests
cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-runtime -p cobaltite-semantics
cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_bits --test micro_focus_dialects --test micro_focus
cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified   # rows by hand: COBALTITE_WRITE_UNSPECIFIED=1 if they differ
cargo test --locked --no-fail-fast -p cobaltite-cli --test compile -- --nocapture   # no "Skipped"
```

Open: PIC 1 with USAGE DISPLAY and level 78 constants with a boolean literal stay refused; expressions, a bit item as a condition, EVALUATE and functions: T0789; Java: T0790; compile: no task.

**After the review** (patch refreshed, still on b0bfca94a; nothing compiled or run):

1. `binary_literals_with_binlit` follows the new behaviour.
2. BINLIT counts (GUID-9B910ADC): `Settings::binary_literals_are_boolean` and `sem::Program::boolean_literals` (by position: the directive, or a PICTURE 1 before the literal, up to BINLIT"NUMERIC"). A literal which is a number is refused. What a PICTURE 1 set is not carried into the next program of the source, as no page tells it. Test `binlit_guid_9b910adc`; options.md in three languages.
3. One MOVE is one operation, so what is sent is copied once, aliases included. Only a bit item sent to groups and to other items in one MOVE is refused. In the interpreter the check for overlapping no longer takes the subscript of the sender again (also for MOVEs without bits). Test `what_is_sent_is_taken_once_hrlhlhpdfa02`.
- JUSTIFIED on a bit item is refused (GUID-653C3E8B). `check_moved` is for zoned numbers, which cannot go to bit items. ODOSLIDE: T0797.
- Zeros: HRLHLHPDFA02 itself has "any necessary alignment and zero filling" for a boolean receiver (enterprise-developer-2.1-en, reuze-developer-6.0d). The side, right, still rests on HHPTCHPTIP05.

EC2, besides the commands above: a new setting changes the options dump, so run `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules`, look at the difference (only BINLIT and the new field) and copy `crates/cobaltite-rules/tests/options_dump/` back.

**After the second review** (patch refreshed; nothing compiled or run):

- **A program which ran before can stop now**, without bit items too: `MOVE E(I) TO I TE(6:4)`, where a receiver changes the subscript, reference modifier or length of what is sent and a later receiver starts within what is sent. It stops with "starts within it, without BYTE-MODE-MOVE", as any such overlap does; before, it moved silently. The other way round `MOVE E(I) TO I TE(2:4)` stopped falsely and runs now. Both are in `what_is_sent_is_taken_once_hrlhlhpdfa02`. Micro Focus only.
- `01 A1 VALUE B"101" PIC 1(3) BIT.` is accepted: GUID-9B910ADC lets the data item set BINLIT(BOOLEAN), not its PICTURE clause, so the whole entry counts. A few lines in `boolean_literals` (cobaltite-semantics/src/options.rs), tests in `binlit_guid_9b910adc`, options.md in three languages.

### Review

2026-12-27 08:07, cobol-reviewer, by reading only: **RETURNED**, three findings. Paths are under crates/ of the worktree.

Confirmed by reading:

1. cobaltite-interp/tests/micro_focus.rs, `binary_literals_with_binlit` (about line 2976), not changed by the patch, will fail: it expects "not supported: B\"101\"" for `MOVE B"101" TO N` (PIC 9(3)), and `moves_bits` now gives "a boolean item cannot be moved to N".
2. BINLIT is ignored (cobaltite-ir/src/bits.rs:139, `boolean_literal`). GUID-9B910ADC: the default is NUMERIC, and BOOLEAN is set by itself only in a program with PIC 1 items. So without PIC 1, or with `BINLIT"NUMERIC"`, `MOVE B"101" TO X` (PIC X(3)) silently gives the characters 101 of a boolean literal, where the page says a number. Take the literal as boolean only where BINLIT is BOOLEAN (written, or by a PIC 1 item before it), else refuse as before, with tests of default, NUMERIC and BOOLEAN. The comment at cobaltite-rules/src/options.rs:5486 and the BINLIT sentence of docs/dialects/compatibility/options.md:512 (zh:503, ja) are now false.
3. The sender is taken more than once (bits.rs, the guard after "The sending item is only taken once" in `move_bits`). It compares only the records of sender and receivers, not the sender's subscripts. `MOVE T(I) TO I FOUR` (T alphanumeric, I in another record, FOUR a bit item) makes two operations, and the second reads T of the new I: a wrong value silently. HRLHLHPDFA02: subscripts are evaluated once, before the first receiver. The same for a level 01 which REDEFINES the sender's record, and for LINKAGE items at one address. Refuse these or use a copy, with a test.

Doubts:

- GUID-653C3E8B does not allow JUSTIFIED on boolean items, nor boolean items with ODOSLIDE around a table of variable length. No refusal of either was found in bits.rs, lower.rs or layout.rs, and no test.
- The zeros on the right rest on HHPTCHPTIP05, which is not in reference/, so the quotation was not checked. HRLHLHPDFA02 only points to the Standard Alignment Rules.
- With mixed receivers `Way::Other` does not call `check_moved` as the usual path does.

Good: padding and cutting as the docs state them; only the item's own bits change (`put`, `put_bit_values`, INITIALIZE); groups; the expected hex values which were traced. UDT055 is tested at all three levels. UDT056 and UDT057 are proper registered points: many others (UCI001, UDT046) also record no value, and both are tested at each level. zh and ja agree with en; the row stays ◐.

Not run: any test. Not traced: the MOVE CORRESPONDING expectations, the line numbers in the inventory.

2026-12-27 08:19, cobol-reviewer, second review, by reading only: **RETURNED** for one missing test. No fault was found in the code, and the three findings above are closed.

Confirmed by reading:

1. The change for MOVEs without bit items (cobaltite-interp/src/lib.rs, `source_at` in the overlap check) has no test which tells old from new. In `what_is_sent_is_taken_once_hrlhlhpdfa02` the later receivers are bit items or in other records, so `forward_overlap` gives none either way. It changes results, only for Micro Focus and only when an earlier receiver changes a subscript, a reference modifier or the length of the sender. Two lines with the data of that test, but without bit items:
   - `MOVE E(I) TO I TE(2:4)`, I = 2: main stops with "starts within it", as it looks at E(1); now it runs, I is 1 and TE is 101011010011.
   - `MOVE E(I) TO I TE(6:4)`, I = 2: main moves silently; now it stops with "starts within it, without BYTE-MODE-MOVE", as for any such overlap. This program ran before: say so in the Result.

Both new results are right by HRLHLHPDFA02. Native takes the place of the sender once already (cobaltite-llvm/src/emit.rs, `cbl_move_from` before the loop), and Java refuses what can overlap.

Closed: BINLIT by position, in $SET, by a PICTURE 1, after a later NUMERIC and in the next program, each tested; one operation for each MOVE; JUSTIFIED refused and tested. The mixed MOVE (bit item to groups and to others) is refused while lowering, so nothing runs before it, and is tested at its place. The expected values of the new tests were traced and agree.

Doubt: `01 A1 VALUE B"101" PIC 1(3) BIT.`, with VALUE before PICTURE, is refused as a number, as the literal comes before the picture. It is a refusal, not a wrong result; "at that point" (GUID-9B910ADC) does not settle it.

Not run: any test. The options dump has still to be written on EC2, as the task says.

2026-12-27 10:08, reviewer, third look, only what changed since the patch (commit be9bd0dba), by reading only: **PASS**.

- BINLIT from its place on, also inside a program: right by GUID-9B910ADC ("$SET: Any"). Tested with NUMERIC inside a program (`binlit_guid_9b910adc`: literal, 88, comparison, MOVE).
- VALUE before PICTURE 1: a reading of "at that point", stated in options.md (en, zh, ja), and tested by default, after BINLIT"NUMERIC" and after a $SET inside. `has_micro_focus_bits` is only another name for `is_micro_focus`.
- Options dump: beside BINLIT and the new field only rows of the record locks change. The FILESHARE, WRITELOCK and `write_locks` rows compared are those of 999b60675 again; dcab5fcc4 has the older values, so they were lost in the merge.
- To add with the next commit, no condition: BINLIT"BOOLEAN" inside a program without PICTURE 1, the literal before it a number and the one after it boolean. No test runs that direction.

## Notes for others

- HHPTCHPTIP05 / uyr1742952957772 "Manipulating Bits" is cited and not in `reference/`: to be filed (T0791 files other bit pages).
