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
