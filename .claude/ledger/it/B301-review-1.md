# B301 itdesign, first review (2026-12-30): RETURN, corrections

1. Case 93: `NAMEPIC.cpy` is no unit through `cobcpy = ["src"]` (manifest has CUST.cbl and a PART.cbl; STR-278). Use a part named `.cbl` for the `info`, `incomplete: true` and the whole entry; NAMEPIC.cpy may stay for the 20 to 10 step.
2. Case 87 contradicts 86: "no word" is false for `--json` (one info) and `--for` over the folder (error, status 1, STR-277); `check --for run` without `--json` is status 2. Name files, options and result of each command; CUST: warning, status 0; run refuses ("something is missing here: COPY NAMEPIC."); compile, java, --for missing. TOTAL without --preprocess is PHC-108 for OpenESQL: only the folder and `expand = false` are new.
3. Case 88 (2): LOBS.cpy alone has no expected result: what is told, status, `info` in --json.
4. Case 83: overtaken by SHS-131 of T1127; what remains is KEPT from a COPY, and compiled (row says `no`, case says stop: main's compile builds it).
5. Reasons of empty pairs not true: T1123 x T1176 (add to 89 `LOB COPY :AMT` with AMT behind the ODOSLIDE table: reads N, `implicit`); T1127 x T1176 (COMMAREA beside or from a COPY in a CICS block, or the true reason); T1171 x T1177 (the test is in source_units.rs, not in a case file).
6. Case 98: `ADD TN(2) TO U` needs a run in each way (CALLS-1225: `compiled: not looked at`).
7. Case 99: `-INC` and `++INCLUDE` in a block of Pro*COBOL are missing (other-results.md:29).

Read again on the joined tree: 83, 93, 94, 96.
