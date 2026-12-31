# T1203 code, review round 2: PASS, free for the run

Read: round1.patch only. Nothing of the new code was executed.

- Point 1: the README says "no record of the program called", with the third case (own, but not of level 01 or 77), in en, zh, ja and in the table of older graphs; CALLS-1551 has USING for MF and IBM and RETURNING for MF.
- `--program`: `unknown_parameters` is set for the graph of one program too. It holds only for a program which was found, so nothing is told of other units; units.md says so in three languages, and each program of the graph test is compared with the whole graph.
- `returns_elsewhere` by `parameter (…).is_none ()`: an item of WORKING-STORAGE at level 01 is found as before and gets no reason.

## Binding for the commit, does not hold the run

- By reading: RETURNING or GIVING R in the header, R of the program itself below level 01, is told for Micro Focus only. `Entry::returned` is None in the other dialects (`passes_returning`), and `returns_elsewhere` of the header asks only whether R is an item of the program. The README names no dialect there, so its sentence is wider than the code for IBM, GnuCOBOL and RM. The lowering refuses such a header, so no program which runs is concerned. Tell it there too, with a line in the graph test and in CALLS-1551, or write the limit.
- Open from round 1: B5 (web in Japanese and Chinese), and CALLS-1537 after T1215.
