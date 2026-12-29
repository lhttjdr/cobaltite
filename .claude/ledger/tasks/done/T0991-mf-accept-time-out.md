---
id: T0991
title: Micro Focus - ACCEPT with TIME-OUT AFTER
short: MF：ACCEPT 的 TIME-OUT
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0988-on-b294
branch: t0988-t0991-b294
depends: []
claims: [crates/cobaltite-ir screens, runtime screens, docs/using/screens.md]
progress: 100
batch: 296
commits: [0d2555c09]
updated: 2026-12-29 16:06
---

## Brief

TIME-OUT AFTER of ACCEPT; docs/using/screens.md says not yet. Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Log

- 2026-12-29 07:50 Table of 74 rows (ATO-001 to 074) and page written, uncommitted: design/accept-time-out.md, design/cases/accept-time-out.tsv. No code. By the old binary the phrase is refused in run and compile; `X"AF"` with "6" too.
- Found beside it: the terminal answers "late" for a limit of 0 without a look at waiting keys (cobaltite-console, key_within); `check --strict` warns about the page's own example ("does not have this screen phrase without WITH").
- Two new points proposed: CRT STATUS at a time-out (stops at the time-out only), two phrases with a time. Both without a value, as all points of the screen.
- The page links the anchor of 141b09210, which must be merged first.
- 2026-12-29 08:24 Table corrected by review 1 (83 rows: 62 ok, 15 refused, 6 no-test; the states hold only after the tests ran), page rewritten, code, tests, guide docs/using/screens.md (en, zh, ja) and three points USC048, USC049, USC050 written. NOT compiled, no Rust test run; `precheck.py text` finds nothing. Saved: ~/.cobaltite/patches/T0991.patch, to apply on 13ddc242c (branch t0991-accept-time-out: 6297cc619 of batch 293 with 141b09210 merged in, docs only).
- 2026-12-29 08:20 By mistake precheck.sh was started on the devbox in a throwaway worktree, and its `cargo check` ran about 3 minutes until it was stopped; it gave no result. Worktree and its target are deleted.
- To run on a machine: `cargo check --locked --workspace --tests`; `-p cobaltite-interp --test screens_time_out --test unspecified_screens --test screens --test screens_gnucobol`; `-p cobaltite-console`; `-p cobaltite-runtime`; `-p cobaltite-description`; `-p cobaltite-parser --test dialects --test diagrams --test gnucobol_words --test issues`; `-p cobaltite-semantics`; `-p cobaltite-java --test unspecified` (Unspecified.java was changed by hand); `-p cobaltite-rules`; `-p cobaltite-cli --test check_for --test flow_trace --test compile` (screens-*). Grammar changed: `COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden --no-fail-fast`; diagram overview only if it changes; precheck.sh 13ddc242c.
- 2026-12-29 08:41 Points 1, 2, 8 and 9 of review 2 corrected; ~/.cobaltite/patches/T0991.patch renewed (on 13ddc242c, applied with the same tree); `precheck.py text` finds nothing. Not compiled. 84 rows: 66 ok, 16 refused, 2 no-test (half a kanji, with its reason; ACCEPT FROM ESCAPE KEY, which does not apply). To run besides the list above: `-p cobaltite-semantics --test uses --test flow`, `-p cobaltite-interp --test screens_gnucobol`, `-p cobaltite-parser --test dialects`.

- 2026-12-29 11:18 Applied on top of T0988 on batch294, uncommitted, NOT compiled; ten files conflicted, all with both sides kept. `precheck.py text` finds nothing. Saved: ~/.cobaltite/patches/T0991-on-T0988.patch, to apply after T0988-rest-on-batch294.patch.
- 2026-12-29 11:33 Return worked in, one commit of T0988 and T0991: fa5b72cb1 on 0c0a57342 (branch t0988-t0991). NOT compiled since 11:22 (java and what is behind it never), no test run; precheck text rc=0. Runs: see T0988.

- 2026-12-29 11:58 Moved onto batch294 with T0988: e600f23b1. NOT compiled, no test run. Run: see T0988.
- 2026-12-29 16:06 main 71a5ff7b3 taken in, uncommitted, **not compiled, not run**. Tree ../koopa-rs-t0988-on-b294 (T0988, T0991, MFS-148). 10 files conflicted: lists, registry (URR065-067 and URR069) and docs the union; currency rows are ours, as Java does them, so the lines "not yet" of main and the row of not_yet.tsv are gone; texts.rs has DE-EDIT"1" of main and `codes()`. Patch: ~/.cobaltite/patches/batch296/t0988-t0991-mfs148-on-main.patch, tests: ~/.cobaltite/patches/batch296/t0988-t0991-mfs148-on-main-tests.txt.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 07:42 → 2026-12-29 07:50 runtime-engineer
- 2026-12-29 08:05 → 2026-12-29 08:26 runtime-engineer (with T0989)
- 2026-12-29 08:37 → 2026-12-29 08:41 runtime-engineer
- 2026-12-29 12:23 → 2026-12-29 13:52 runtime-engineer (in the time of T0988)

## Result

In one commit with T0988: 0d2555c09 on 45afa2fad (branch t0988-t0991-b294). Precheck ok.

Affected (docs/using/screens.md, en, zh, ja):
- Programs with TIME-OUT were refused as a whole and now run; they stop at a time-out with CRT STATUS (USC049) and, with a new start at each character, at a key which enters none (USC050).
- `BEFORE TIME 0` of the window syntax: a key which was typed before is now read; the ACCEPT ended without a look at it. No setting for the old way.
- `check --strict`: no message any more for TIME-OUT without WITH, a new one for TIMEOUT without AFTER.

Open: BEFORE TIME given twice still takes the last one without a word (no page looked up for it). No test: half a kanji at the time-out (reason in ATO-044).

## Notes for others

- 2026-12-29 07:35 manual-researcher: evidence is in commit 141b09210 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-accept-time-out.
  Cases to pin (HRLHLHPDF801 unless said otherwise):
  - +10: ends 10 seconds after the start although characters came at 5; the item has these characters; ON EXCEPTION is executed.
  - 0 with keys waiting: no time-out; 0 without: a time-out at once.
  - a negative value: no time-out.
  - Enter before the time: NOT ON EXCEPTION. ON ESCAPE as ON EXCEPTION. No phrase: the program goes on.
  - FULL and REQUIRED do not hold the ACCEPT.
  - X"AF" function 1 with "6" and 14 (tenths) or 15 (reset at each character): executed, or refused with these pages (uiadis of Server Express 4.0 SP2).
  Not told, for a registered point: CRT STATUS after a time-out; only that key 1 is not "0" (HRLHLHPDF205).

### PM, 2026-12-29

Research accepted (141b09210). CRT STATUS after a time-out is a registered point.

## Review 1 (RETURN)

T0991, case table of ACCEPT TIME-OUT: **RETURN**, for points 1 to 4. Checked against the pages and the code; the "now" states also with small runs of the older main binary.

**Proposals**
- (1) Zero with a key waiting: **yes**. HRLHLHPDF801 (ED 2.1 en): "no timeout occurs if characters are waiting". That Tab, Enter or F3 also count is ours, as ATO-021 says.
- (2) Every key restarts the time: **no**, see point 1.
- (3) `keys` that run out are a time-out: **yes**, as a rule of ours that the guide states. See point 3.
- (4) `X"AF"` "6" with 14 or 15: **yes**, uiadis (SE 4.0 SP2, OC 4.1). HRLHLHPDF801 allows such calls before or after an ACCEPT. I found no time-out text in the Adis pages of VC 11.0 (BKCICIADISS), so keep the edition in the source.
- (5) ADISCTRL not read: **yes, if the guide says it**. The run is silent. Today only docs/dialects/compatibility/screens.md:75 says it, about Backspace.
- (6) Java refuses: **yes**. It says "not supported in Java: ACCEPT on the screen" today.
- (7) Two points without a value: **yes, both**. ATO-043: HRLHLHPDF801 has the keys "updated", HRLHLHPDF205 has no row for a time-out. ATO-015: the diagram repeats the options (`...`), and no rule speaks of one given twice.

**Must fix**
1. ATO-050 and the decision "The later page counts" are wrong. HRLHLHPDF801 itself has both: "a new keyboard action" and, in its example, "each time a new character were entered". The newest page, BKCICIADCFS023 (VC 11.0 ja), option 33, also says a character, under a heading about keystrokes. So a character restarts the time. For Tab, Left, Backspace or a refused key the pages disagree: make it a registered point, raised at that key in reset mode, as USC004 is. Add BKCICIADCFS023 to the evidence and to ATO-056.
2. ATO-001 has to say whether `CONSOLE IS CRT` is there. By the syntax rule, without it and without AT, WITH, FROM CRT, MODE IS BLOCK or EXCEPTION, the statement is format 1. The code takes any screen phrase as format 5 (`is_for_screen`, cobaltite-ir/src/screens.rs:134). Make two rows; the second is a choice of ours. ATO-072 needs the same: the diagram has the phrase only after WITH, so only the example supports "no message".
3. Missing row: the list `keys` has no entry for this ACCEPT (`keys = []`). Today that is an error ("has 0 values of `keys`, but this ACCEPT is another one"). It must stay one and not become a time-out like `""`.
4. ATO-056 and ATO-063 rely on "the guide", but docs/using has no page for the screen. Name the page (en, zh, ja) and its tested example: options 32 and 33 are not read, `X"AF"` sets them, `keys` that end are a time-out, `now` stays.

**Minor**
5. The design says BEFORE TIME stays as it is, but ATO-074 changes it for 0. Correct the page and tell it under "Affected".
6. Missing rows: zero when only a key release or a resize waits (`poll` answers true, then `read` blocks, cobaltite-console/src/lib.rs:140); strict mode for `TIMEOUT 10` without AFTER (no message about AFTER today); TIME-OUT in a window of the window syntax and with the directive MS; the Adis restore buffer after a time-out; ACCEPT FROM ESCAPE KEY after one, or "does not apply".
7. ATO-064 is `no-test`, but cobaltite-interp/tests/screens.rs:401 tests its BEFORE TIME half. Split the row.
8. "Now" is right where I ran it: the phrase is refused as not supported in ATO-001, 004, 010, 015, 016 and 027; ATO-011 and 012 are "Incomplete parse".

### PM decision, 2026-12-29 (after review 1)

The proposals of the reviewer are accepted. A character restarts the time in reset mode; for Tab, Left, Backspace or a refused key it is a registered point, raised at that key. Code may follow the corrected table without another review of it.

## Review 2 (PASS)

T0991, code by reading (patch on 13ddc242c; nothing compiled, no test run): **PASS, with points 1 and 2 corrected in the same commit. No further look needed.** I found no defect in the product code.

**To correct before the commit**
1. `BEFORE TIME 0`: BKUIUIWNSYS003F001 speaks neither of 0 nor of keys typed before. It says only that the user has to enter data before the timer runs out. ATO-075, `design/accept-time-out.md:9` and the comments of `a_waiting_key_with_no_time_hrlhlhpdf801` and `before_time_zero_bkuiuiwnsys003f001` cite it as if it did. I agree with the result; write "ours: a reading of that page". The guide tells old and new and "no setting" in en, zh and ja.
2. ATO-083 (the words as data names) is `no-test`, although the grammar changed and a test needs no terminal. Add MF:LEVEL-6, MF:LEVEL-7, MF, IBM and GC to `crates/cobaltite-parser/tests/dialects.rs`, with `DISPLAY A TIMEOUT` and `ACCEPT TIMEOUT`. Today only TIME-OUT in FUJITSU and ILE is tested. By reading, Cobol.kg accepts the same text as before, and only the strict messages change.

**Checked and right**
3. Table review, points 1 to 4 and minor 5 to 7: done in table, design and code. For minor 5 only the source is wrong (point 1).
4. Places: USC048 when lowered. USC049 only when the time runs out and CRT STATUS is declared, before any item changes; a key in time runs normally. USC050 at that key, only in reset mode, and not for a key that ends the ACCEPT. Each has a program at the default and other levels in run; USC049 and USC050 also compiled.
5. Time: the end is set at the start, before the fields are shown. Seconds, or tenths by 14; a new start by 15. `poll` waits for what is left, so there is no busy loop. The tests have their own clock; described keys take no time and `now` stays.
6. Run and compiled share the code, and the compiled programs cover the main cases. Java refuses when translating (`check_for.rs`).
7. Guide: the three languages agree, and program and TOML are tested in all three.

**Minor**
8. The guide gives only the codes. Quote the start of the USC049 and USC050 messages, and let the guide test check them.
9. ATO-077 and 078 (data flow, graph) are `no-test` but can be tested, and the AI loop uses them. The same holds for ATO-043 and 072. Add them or give each a reason.
10. Before the merge: a compiled commit with counts, golden full for the grammar change, and precheck.

## Review 3 (PASS)

T0988 (rest): RETURN, short; no wrong result found in the product code. T0991: PASS by reading.
Basis: patches on 0c0a57342, never compiled when I read them. The worktree /home/demo/Workspaces/koopa-rs-t0991-on-t0988 now also has unstaged edits (editing_of split from numeric_editing, and an unused variable in java calls.rs). They look harmless, but they are in neither patch.

**T0988, holds it up**
1. **UDT066, search incomplete.** docs/evidence/micro-focus.md#mf-currency-string searched "currency string" and PICTURE SYMBOL, not "currency symbol". Missing:
   - Directive NLS-CURRENCY-LENGTH (fpk1742953132486_2, VC 12.0; GUID-6508FD4C-B346-4318-B077-0455676A5D6F, VC 2.3 U2 and later): "the number of bytes to allocate for the currency symbol in a PIC field", 1 to 32. It needs NLS.
   - HRLHLHPDF205 limits the string to 32 bytes in 6.0 to 11.0 ja and 7.0 en, but 2.1 en says "any length". data.toml cites the 32 without the edition.
   - Both speak for bytes, which our layout already counts. Neither says it outright for a string without NLS. Add the pages; the PM decides between settled as bytes and `unguaranteed` = bytes. Today no level accepts it.
2. **UCA050, record leaves out the deciding sentences.** HRLHLHPDF907: the program operates "as if a MOVE statement had been executed with identifier-1 as the sending item and the system area as the receiving item". HRLHLHPDF804: for RETURN-CODE the area is a numeric COMP-5 item. An alphanumeric MOVE would give spaces behind the item, a numeric one something else, so the refusal stands. Quote both in the record and calls.toml; "is not told" alone is too strong.
3. **User guide missing.** docs/using (en, zh, ja) has no word on EXHIBIT. By default URR065 refuses the common `EXHIBIT NAMED item-in-a-group`, and URR067 ends a run. Tell the message and the setting, with a tested example.

**The other points: nothing found settles them, refusals stand**
- URR065: the only output is the picture urd1742952287901. The tutorials omh1742952288002 (a level 01 item) and kvw1742952960731 (no output) do not help.
- URR066, URR067: HRLHLHPDF906, HRLHLHDMSO01U902/908/911, HP COBOL 5.0 and the change lists are silent.
- UDT067: add two pages to its record. CURRENCY-SIGN"integer" (HRCDRHCDIR2B) takes one character code. DBCS literals are not allowed as literal-6 (HRLHLHDBCS0P, HRLHLHEDBC0J), which matters for Shift_JIS.
- USC048 to USC050: HRLHLHPDF801 (2.1, 11.0, 12.0), SE 4.0 SP2, HP system-reference-1-13 and 1-20, and BKCICIADCFS023 are silent on them.

**T0988, notes (do not hold it up)**
- crates/cobaltite-ir/src/calls.rs:316 `is_integer_given` decides by the operand's text. By reading, a level 78 constant of value 1 in `EXIT PROGRAM RETURNING` into PIC X is refused, while the literal 1 is taken. Not tried. Test it.
- Layout and graph give the byte length of a UDT066 or UDT067 item as a fact, while run refuses it. Say it is assumed.
- EXHIBIT CHANGED compares by the collating sequence. With `ALPHABET ... ALSO`, a change between two characters of equal rank is not seen.
- national.rs: HRLHLHPDF40Q supports the refusal in national items; cite it.

**T0991**
- T0991-on-T0988.patch has the same changed lines as T0991.patch (1588, same hash when sorted), so Review 2 holds for them. I did not read its source again in detail.

**Not read:** T0991 tests in full; zh and ja texts; the code for EXTERNAL files with other DISK FROM items (I read its test).
**Not run by me, needed before the merge:** workspace check; interp, java, semantics, runtime, parser, rules, console and cli tests; golden full (Cobol.kg changed); diagram overview; precheck. T0984, T0916 and T0884 are not in batch294 and may conflict.

**Proposed line for cases.md:** "A search for a point also covers other words for the same thing (currency string, symbol, sign), the directives about it, and general rules with 'as if a MOVE'."
- 2026-12-29 12:23 Common run of e600f23b1 on i-0d52693e7ee1cfb95 started; log ~/.cobaltite/logs/t0988-common.log
- 2026-12-29 12:25 Moved to i-001a82d76178da5dc before anything was compiled (first machine overloaded)
- 2026-12-29 13:52 Tested in the run of T0988, see there.

## Review 4 (PASS)

T0988 and T0991, 0d2555c09: **PASS**, nothing holds up. I read what changed since e600f23b1 and the author's logs; I built and ran nothing. (The worktree is /home/demo/Workspaces/koopa-rs-t0988-on-b294.)
- **10 three_ways lines: position only.** I compared the message pairs in the logs by script: all ten are the same text once `file:line:column` is removed. The kind `java errors` means that only the messages differ, not output, status or files. run names the GOBACK or EXIT in the called program, Java the CALL. The last three_ways run of the named programs is green (t0988-w2.log).
- **NUMVAL-C (MFS-119):** right. runtime/src/functions.rs:218 now compares bytes, and Java is tested with UTF-8, Shift_JIS and windows-1252.
- **TIME-OUT without WITH:** right. Only this phrase is taken without WITH in MF from level 7 on; IBM, ILE, NonStop, ISO and Fujitsu are left out (Cobol.kg:5212).
- **USC049/USC050:** the levels now reach the run (runtime/src/screen/program.rs, `RUNNING`). Both are tested at every level where they stop (interp/tests/unspecified_screens.rs:159-168).
- **UXJ025:** names JSON or XML, in run and Java, tested at `refuse` and `unguaranteed`.
- **Java `PERFORM UNTIL P = NULL`:** right. The relation itself is turned round (texts.rs, `Condition::Addresses`), and `NOT … AND NOT …` is tested too.
- **`BEFORE TIME 0`:** a waiting key is read, a release or a resize is not taken for one (console/src/lib.rs, `first_key`). docs/using/screens.md:67 tells old and new. The page is silent on 0, and the test comment says so.
- **Note 1:** a Java user is sent to the CALL, not to the statement which gives the item back; the message does name program and item. C0 M0 R6 G0 U6 = 18.
- **Note 2:** MFS-119 has `read` for compiled; `NUMVAL-C` is in none of the `currency-*.cbl` programs. Add it to one. C0 M0 R6 G0 U6 = 18.
- **Not run, by the task file:** NIST and the full three_ways. The grammar changed, so the batch needs golden full.
