# T1150 slice 1 review points: CASE is the default with platform unix from level 16 on

Rule: platform unix, level 16 or above or none, and neither CASE nor NOCASE nor a rule file with `run.program-names`: the names of programs are those of CASE. From studies/T1150.md, before design and code.

P1 The levels, each with its page: 12 (NOCASE), 15 (no page: unchanged, and told), 16, 17, 18, 24 and `MF` alone (CASE). One row at each edge. HRCDRHCDIR1R of ED 2.1 names no platform: the text does not say "on UNIX" of that page.
P2 Not wider: windows and no platform stay as today at every level, with a row; other dialects with platform unix (`--dialect ACU --rules MF`, GC, IBM) are looked at.
P3 What wins over the default: NOCASE in `$SET`, on the command line, in cobol.dir, in cobaltite.toml; NOCASE in one file of two; a rule file with `any-case`. And CASE written gives the same as the default, also in `does_same`.
P4 FOLDCALLNAME"UPPER" and "LOWER", DIALECT"ENTCOBOL", "ANS85" and "MF" over the default, before and after it: the same value as with CASE written, NOFOLDCALLNAME back to it. SET TO ENTRY "s" with ENTCOBOL changes: a row.
P5 The same program in run, compiled and Java: CALL literal and item, CANCEL, SET TO ENTRY, ADDRESS OF PROGRAM, ENTRY, a file without PROGRAM-ID, a contained program. CALLS-251 and MDR-095 turn from defect to ok.
P6 Valid programs that stop: `program-id. sub.` with `CALL "sub" ON EXCEPTION`, with CANCEL, with SET TO ENTRY, on UNIX without any directive. Said openly in the report under Affected, with the number of tests and guide examples that changed, each named.
P7 The remedies are run as the guide writes them, on that program and on one with two files: NOCASE for all files, quotation marks (with END PROGRAM), the same letters in the CALL. The guide says how to set the platform and that it is what turns the default on.
P8 `check`, `lint` and the graph under the default: they rest on T1149. If a slice of it is not merged, the rows and the guide say which reader still joins in any letters.
P9 The page says "phase: generate": the design and the guide say that `run` takes the names of generated code, with KB 3791, and claim no page for it.
P10 No place still says that NOCASE is the default everywhere: MF-run.toml:131, MF.toml, compatibility/README.md:173 and 174, program-names.md, evidence, mf-names-of-programs.md, `run.program-names` in the evidence list ("assumed"); en, zh and ja.
