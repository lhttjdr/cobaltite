# B302 itdesign, second review (2026-12-30): RETURN, four corrections

Read: the replies, the diff b43974356 to ca927e33a, the diff of df00f108d on its merge, cases 129 to 137, the new table of T0739 and T1215. Tried with main (12:41): NUM-730, the programs of 131 to 137, the two of 130, `check` and `lint` of DLI-212.

Settled: points 2 to 10 of the first review but for 1 below; 1 of it but for 4 below. COV-070 to 079: row-ids.md now gives T1221 others.

1. **129, NUM-730 is red as written** (cause: expected value). The program has `display 'ok'`, the case, the table and `--- out` have `OK`; `fits` in arithmetic_cases.rs compares exactly, and `run` shows `ok`. The two lines of zeros are right (pages worked through: quotient 10^34, difference with 35 digits).
2. **137 does not meet T0739** (cause: pair). It has a static `CALL P(... OUT)`, which T0739 did not bring; "What has run" says itself that main gives the expected result. What both changed is `sharing.rs`: T0739 the host variables of `OPEN ... USING` of a prepared statement (`held_places`), T1215 the parameter which is never named. Take a prepared `{call P(?, ? out)}` in S, with Z named only in `EXECUTE S1 USING :N, :Z`, and the same with a cursor, `OPEN C1 USING :N, :Z` and CLOSE. The COPY can stay.
3. **T0739 is told in part** (cause: claim). Reason f says it changes calls and positioned statements in dynamic SQL. It also refuses a host variable with a subscript or a part, in OpenESQL, Db2, HiRDB and NetCOBOL (openesql.md, "Host variables with a subscript"; OES-060 to 064, 075). Say so in f. With 301 it meets: `:QTY(2)` which comes from `COPY ARGS.` in a block, refused before the run, once, with its place (T1175, T1176). Neither 131 nor OES-060 to 064 has a COPY. The valid neighbour `:QTY` is 131.
4. **130, `run` for MF alone** has no reason (cause: way). With GC and OpenESQL the same program shows 7 with main. Run it for both, or say why not.

Right as they are: 101 to 128 with their additions, 130 to 136 but for the above, reasons a, d, e, g, h. "Tried with main" of 129, 131 to 136 is true.
Next round: these four only.
