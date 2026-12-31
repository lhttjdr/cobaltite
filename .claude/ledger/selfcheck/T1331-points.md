# T1331: points of the review (feasibility-checker, from the study and its section 9)

P1 Do `>>IF`, `>>EVALUATE TRUE`, `FALSE` and `__unix` as operand, `>>WHEN` and `$IF`, `$ELIF` with `__unix` and `__windows` each stop run, compile and java when no platform is given, with a row for each form?
P2 Does each such directive give one message, not two (`platform_condition` in build.rs and `ConditionalCompilation::problems`)?
P3 Has `check --json` for `$IF __unix` (`feas/dol.cbl`) still line 6 and column 8, and has `>>IF` (`feas/iso.cbl`) its line and column? `problems()` gives the file alone today.
P4 Does `check --json --for run,compile,java` say refused 1 for `feas/iso.cbl` (0 and complete today), and does the manifest of the graph tell both `$IF` and `>>IF`?
P5 Is the remedy (`platform` in a rule file, `--define __unix`, `--define __windows`) in the message for `>>IF`, and was each tried with a `>>IF`?
P6 Does the message or the design say that HRLHLHCOMP0N speaks of `>>IF`? It does not; the point is open until the browser search is recorded in docs/evidence/README.md.
P7 `>>DEFINE __unix AS 1` before `>>IF __unix DEFINED`: true, no refusal; the same `>>DEFINE` before `$IF __unix DEFINED`: still refused. CONSTANT and level 78 the other way round. Which rows?
P8 `>>DEFINE __unix OFF` and `>>DEFINE __unix AS PARAMETER` without a value: what counts then, and which row?
P9 With `platform = "unix"` and `"windows"`: are the branches of `>>IF` and `$IF` those of today, `__native` and `__jvm` included?
P10 A condition with the names in a branch left out, or in `>>WHEN` behind a branch taken (`p/i_nested.cbl`, `p/e_late.cbl`): still no refusal?
P11 MF:VC-8.0 and older, IBM and GC: `>>IF __unix DEFINED` is false there and refused nowhere?
P12 Are STR-358 (`source_units.rs:2326`), `platform_constants_not_known`, `design/program-structure.md:108` and MIF-029 changed or kept on purpose, each with the reason?
P13 Are strict-mode.md:180 and 184 (en, zh, ja) and `dialects.rs` corrected: the English pages of 11.0 and 12.0 do tell of the constants?
P14 Does docs/using say that programs with `>>IF __unix` stop now, with the message and what to set, in a tested example?
P15 (design review) `>>DEFINE X AS 1` and `>>DEFINE X AS 2` in the two branches, and `>>DEFINE X AS __unix` followed by `>>IF X = 1`: does run tell the platform, or only "X is defined already" with "Could not parse", as the parser stops before the semantics?
P16 (design review 2) Does the platform message say which text was read and which branch was not checked, in the graph too where `Every` does not parse and the text of one platform is taken (MIF-082, second program of MIF-084)?
P17 (for the coder) Is MIF-085 (one reading, one parse without the names) a test which counts both?
P18 (design review 4) `unknown`, `parse` and `query` where the text of both branches does not parse and that of one platform does (MIF-082 with an entry which is not understood in the Windows branch): is it told that the other branch was not read? `first_which_parses` falls back to one platform, and these commands do not tell the refusal of the semantics.
P19 (code review, 3598c1be06) `uses`, `flow` and `layout` go through `cmd_semantic` with `Purpose::Analysis`, so they read as on UNIX: `>>IF __unix DEFINED` with `MOVE "u" TO U1`, `>>ELSE` with `MOVE "w" TO W1`: `uses` gives `U1 set: 11` and nothing for W1, status 0, and no word of the platform or of the branch not read (tried). Before, both branches were there. Same cause as P18, other callers: each command which takes one platform's text tells the note, or has both branches; a row and a test for each of the three. Design step 4 does not name them.
P20 (code review, small) `$DISPLAY` in both branches: run and check show `on unix` and `on windows` beside a refusal which says `read as on UNIX`. Step 3 joins `told` so on purpose; a row, or only the text of the reading which goes on.
P21 (design review 5, small, for the coder) The table of readers says `Could not parse`, status 1, for `rules`, `batch` and `dialects` too; MIF-087 runs none of the three, and `rules` has words of its own ("not parsed, so EXEC ORACLE OPTION may be missing here; see check"). Add them to the test, and name the words of `rules`.
