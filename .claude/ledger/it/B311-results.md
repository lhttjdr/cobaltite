# B311: joins and results

State at 09:00, 2027-01-01. **Tip ccd2ed59e0**, branch batch311, worktree `/home/demo/Workspaces/koopa-rs-b311`, from batch310 at 6445da55d4. All members but T1402 and T1390 are joined. At a4d28f7137 the workspace with its tests compiled with 0 warnings; behind it came tests and one condition in `Cobol.java`, which javac takes; the text step and the docs tests are green. No full test before the PM says so.

**Join check** (base 6445da55d4) on 218296dd69, on i-080b1e9fad9866f98 since 08:43: check ok, 373 test binaries built, the tests are running; it names failures only at its end. Two earlier starts gave nothing: the source could not be unpacked, and a wrong base of mine.

| Member | Commit | Conflicts, and how they were resolved |
| --- | --- | --- |
| tools (tests-for) | b78cf4f75b | none |
| T1391 | ec46780937 | none |
| T1285 | 67a61fee4 | none |
| T1282 | 299d04eff2 (t1272 up to there) | none |
| T1232 | f0f3e8be67 | none |
| T1306 | 324b211dc0 | none |
| T1339 | 3c7149d9fc | other-results.md in three languages: both sides |
| T1228, T1207 | 687db0733b | 11 files, below |
| T1306, tests | 4b57c47f28 | none |
| b311-passed (T1232 with T1228) | baa2f2e199 | none; four rows of T1232 follow on that branch |
| T1402, T1390 | | to come |

**T1228 against 308, T1135 and T1232:**

- **Row numbers:** T1228 and 308 both had CHK-169, 170 and 171 for other cases. Those of 308 are on main and stay. T1228's are now **CHK-264, 265a to c, 266a and b**, in the table, the programs and the list in `design/checks-of-operations.md`. No branch had these numbers.
- **`interp/src/lib.rs`:** the kept looks of 308 (`look_before`) stay, without the step which forgot marks: T1228 takes `forgetting` and `forget_changed` away.
- **`Cobol.java`:** `initialized` is gone, as T1228 has it. `passedOver`, `take` and `carry`, which it wrote anew, keep the `checkAddress` which T1135 put there.
- **`java/src/undefined.rs`:** the functions of T1232 for what is behind an argument stay; nothing forgets all marks any more.
- **Pages:** a line is taken from the side which changed it; new sections and rows of both sides stay, in en, zh and ja.
- `VERSION` of compiled programs is 60 (310 has 59).

Names of functions, cases and rows were compared with both sides after each join, over every merge base: none lost, none double.

**Changed results:** 15c3348563 is a commit without a change which tells those of T1339 (54 programs, `user_function_cases.rs`) and T1282 (1, `compile.rs`), which their branches did not tell.

**Against the trial join of `B311.md`, "Found while writing" 1:** the places of code are settled in the same way there and here. The review of a4d28f7137 found one thing more: `Cobol.usedBehind` has to skip marks which are only told (`u.passed`); baa2f2e199 does that.

**To come, each when the PM names it:** the four rows of b311-passed, T1285 (tests and guide), T1282 (one test), T1402, T1390 (only if its code is submitted by about 09:45), the later commits of batch310. Then a dry run of `beside311.sh` and `speed311.sh`; the second one asks that the tip of batch310 is in.
