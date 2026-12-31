# B302 itdesign, first review (2026-12-30): RETURN, corrections

Read: all 28 cases, their tests in it302 and it302-wait, the guide pages, the diffs of the nine tasks. Not run: the batch (no built program here). The gaps marked "missing" are read in the tests, not seen red.

1. **T1089 x 301 has no case** (cause: pair). 101 is given for it, but no block of its test has a COPY: it is the rest of T1089's own unit review (FML-142, 143 with `--renumber`). 301 brought COPY in a block (T1175, T1176) and copybooks which are a part (T1171). Missing: a block with `COPY<tab>TAB.` and a tab between its words, `format`, `--renumber`, `--check`, then `check` or `run`, MF and GC, OpenESQL; and a part copybook with a tab in its literal, formatted by itself and copied, GC. STR-284 has no tab, SRL-013 no format.
2. **Reason "a" is not true for T1070 x 301** (cause: claim). The rules of T1127 hold for IBM too: SHS-100, 131 and 137 are IBM, and SHS-137 (b1b3b2092) corrected Java for numbers given by reference. Missing: IBM, in a called program with A, B, R by reference, `DIVIDE A BY B GIVING A REMAINDER R` with a quotient of 35 digits; run, compiled, Java. Tried with main (12:41): run `OK`, zeros; Java `TOO LARGE`, values unchanged. Program: `~/.cobaltite/scratch-moved/B302-review/d.cbl`. The same reason says T1160 is for Micro Focus alone; it also corrected Java for IBM (PGA-162).
3. **121 is not done for the tree of now** (cause: claim). Its run was before T1196 and T0739: lint.md had 1 COBOL block then and has 3, openesql.md 0 and now 1. "What has run" has to say so, and it is repeated. The comparison itself is right: apart from paths only the pages named differ.
4. **Ways named and not tested** (cause: way):
   - 103 `check`: COV-072 and 073 call run, compile and analyze. `compile --coverage` of the refused program is missing too ("with coverage in the same words" is tested with run alone).
   - 116 `check`, "nothing told of the arguments": dli_cases has run, compiled and Java, GRF-136 the graph. No `check` of DLI-211, 212.
   - 120 "at SETP.cpy": the harness cuts the place off before it compares. `check --json` with file, line and `copy` is missing.
   - 107 "one warning" in Java: only the output of Java is compared, not what it tells.
5. **128 has `check` alone** (cause: way). The section it cites is "Arguments in check, lint and the graph", and T1149 and T1196 both changed uses.rs. Add lint (CAL002) and the graph: PASSES from G.A for "sub", none and `not-found` for "SUB". On main both have the CALL of "SUB" joined.
6. **126 `graph`** tests ids and places only (cause: way). T1123 (N read with `implicit`) and T1196 (counts.rs, N OF G) meet in the data flow: add an item behind the table with DEPENDING ON N OF G and another N; it reads G.N and not H.N. DFL-955 is a read of the whole group, DFL-960 to 966 have no qualified name.
7. **Reason "d" for T1141 x T1196** (cause: claim): the area of 119 has DEPENDING ON. Name N with its group in the ODOSLIDE variant of 119, which main refuses, or give the true reason. The list of what T1196 changes also lacks STOP with a literal, DAT008 and SET in a user function.
8. **124**: the pages of existing programs which change lack lint.md (T1196: programs refused before now run) and program-names.md (T1149, T1160).
9. **Row ids** (cause: ids): COV-070 to 079 are also in the table of `koopa-rs-t1221-jacoco`; row-ids.md gives them to both (line 120: 030 to 099 T1221; line 166: B302). One of the two has to move, PM decides.
10. **Words**: "Numbers: 101 to 124" is 101 to 128. FML-145 (EXEC CICS) says "USQ052 refuses the program with SQL"; its test does not run it.

Right as they are: 102, 104 to 106, 108 to 115, 117 to 119, 122, 123, 125, 127. "Tried with main" of 125 to 128 is true (125, 127 and 128 run again; for 126 the refusal, with an item in place of the SEARCH ALL).
No return for: it302-wait not run.
Next round: these points and what changed; the meetings of T0739 with them.
