# T0614 code (uncommitted on 739bc2a0d), review 2: RETURN, three points hold the run
The new code is read, not run. "main" = target/debug/cobaltite of 12-30 12:41, run. Programs: `~/.cobaltite/scratch-moved/T0614/rev-code1/`. `local-run.sh docs` on the worktree: green.

## Hold the run
1. **Point 3 of review 1 is cured only for the edited receiver: a rule file of Micro Focus without `run.sign-of-zero` still changes results without a word.** `is_negative_zero` has three readers in moves.rs: 193 (MOVE to another signed number), 197 (edited), 826 (DISPLAY). `depends_on_sign_of_zero` (ir/src/looked_at.rs) uses `can_have_it` only for `Shown`. With usermf.toml on main, and what `Dropped` gives:
   - ss.cbl, `MOVE '000p' TO G`, `MOVE A TO C`, group of C shown: `000p`; now `0000`.
   - pp.cbl, the same with COMP-3, X"000D" by a REDEFINES: minus; now plus. A zero read from a file and written to another one goes this way.
   - da.cbl, `DISPLAY A` of such an item: `0000-`; now `+`.
   - gv.cbl, `01 G VALUE '000p'`, `MOVE A TO E`: stops at UAR022; now `[    0]`. `gets_bytes` knows statements only. It lacks the VALUE of a group or of another name, and what an end of a block fills: `end()` puts the places of EXEC CICS, DL/I and INVOKE into `uses` and not into `filled`, and leaves out what CALL and a function give back. Storage changed through ADDRESS OF is not in it either.
   Two ways: (a) ask for each of the three readers and complete `gets_bytes`; or (b) without the key take what the file did yesterday: `kept` where `run.surroundings` is `micro-focus`, else `dropped`. With (b) no such program stops or changes, and `depends_on_sign_of_zero`, `gets_bytes`, `filled` and the third line of the table in rule-files.md go. (b) is less code and closes all roads; it is a change of the design, so the PM decides.
2. **`MOVE N TO D`, N BINARY-LONG, D `PIC S9(9)`, is refused, and the message is not true.** With `binary-byte-order = "big-endian"`. `takes_no_sign(D)` is false, so the MOVE goes to the general branch and counts as a look at the bytes of N: "the program looks at its bytes". It takes the number, which is the same in each order. HIT-189 moves to an edited item only. In `Looks::operation` a sender whose own `zero_sign()` is not `Stored` gives only its number, whatever elementary item receives it (a group has it as characters already). A row with D of DISPLAY and COMP-3.
3. **Two sentences are not true, each in en, zh and ja:**
   - using/hitachi.md: "No setting and no accepted point changes that." A rule file with the other rules does, as unspecified-behaviour.md says and hitachi-rules.toml shows. Say: no directive and no accepted point; only a rule file which gives all missing rules.
   - using/other-results.md: `ADD 0 TO A` helps "as the result of a computation has no sign". For Micro Focus it can have one: HIT-035a, `COMPUTE A = Z - 0.1` gives `000p`. numbers.md has it right: "the result of `ADD 0` is zero, which is not negative".

## Binding for the commit, no reason to hold
4. other-results.md, first paragraph of the section: "a `MOVE` of such a zero to an edited item stops": only to one which shows signs, as the table says.
5. If (a) is taken: `Operation::Accept` asks also for ACCEPT FROM DATE, TIME and DAY, which are never below zero; and rule-files.md has to name DISPLAY and MOVE to a signed item.
6. Rows for each program of points 1 and 2; correct the self-check line "reader P25" ("the one function; its readers"): the readers of `is_negative_zero` are what counts.

## The points of review 1
1 cured (row, section, five runs in run and Java). 2 cured (three lines, tested). 3 open, above. 4 cured, but for point 2 above. 5 cured. 6 as the PM decided; words and rows are there. 7 cured. 8 cured but for one sentence. 9, 10, 11 cured; `wrong` fails when a defect is corrected, which is good.
Also read: `Kind::zero_sign` and its readers, `native_items`, the scope HI, the conditions, the runner, the blocks of the guide (56 in each language, the same; the eight which the test takes are there).
