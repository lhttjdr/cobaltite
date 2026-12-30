---
id: T1212
title: "OpenESQL drops the subscript of a host variable in USING"
short: "OpenESQL：EXECUTE USING 丢掉下标，用错数据"
state: review
priority: high
size: S
estimate_h: 2
actual_min: 164
depends: [T0739]
claims: [host variables in ir/src/sql.rs, SQL.kg parameterList]
worktree: /home/demo/Workspaces/koopa-rs-t0739-describe
branch: t0739-abe
owner: procobol-engineer
progress: 90
batch: 302
updated: 2026-12-30 17:52
---

## Brief

Wrong result without a word: EXECUTE S1 USING :T(2) runs for the whole table, :A:IND(2) takes IND(1). Tried with answers in run, through ODBC for the indicator. Programs ~/.cobaltite/scratch-moved/T0739/ind/d.cbl, e.cbl. Every place that reads a host variable (USING, INTO, OPEN USING, CALL, FOR, indicators, Pro*COBOL too), run and Java. Second: with answers, EXECUTE of a prepared {call P(? out)} gets 0 from other-sql and the OUT item stays.

## Time
- 2026-12-30 17:44 → 17:52 procobol-engineer (return 3 of the design)
- 2026-12-30 17:10 → 17:38 procobol-engineer (return 2 of the design; about half of it waiting for local-run)
- 2026-12-30 16:00 → 17:09 procobol-engineer (return of the design, 3 points; much of it waiting for a place of local-run)
- 2026-12-30 14:33 → 15:20 procobol-engineer (points P1 to P6; one half with T0739)
- 2026-12-30 13:40 → 14:32 procobol-engineer, after the review points of T0739

## Log
- 2026-12-30 17:52 procobol-engineer: return 3. CURSOR behind a parameter is for CALL and prepared calls only, source cdz1742952471651; iaq1742951816041 has the five other words, not CURSOR. `EXECSP P :N CURSOR` (last parameter) is refused now as well, so that the message is true. unread_way sees `K => ?` (Rust, Java). `:N IS NULL` and `:N AT TIME ZONE` are in the guide and in the test. Compiled without warnings, javac, docs tests 11/11; patch renewed; still no test run.
- 2026-12-30 17:38 procobol-engineer: return 2. EXECSP takes IN, INPUT, INOUT, OUT, OUTPUT (SQL.kg; dbesql.htm of NE 5.1, "Stored Procedures", has them for both statements). Every word tried by reading over CALL, EXECSP, prepared, earlier and last parameter, statement and cursor (108 lines of the matrix). Found by it: an unknown or second word ran as IN on main, also in CALL (`:N FOO`, `:N IN OUT`) and in a prepared call; refused now (OES-091). There is no statement EXEC: `EXEC P :N` is refused as not supported. `with`: "whose values differ", FILLER. New rows OES-088, 089, 091 (090 is of it302), DFL-992.
- Still NOT RUN: every test of rounds 1 and 2. Compiled here without warnings (ir, parser, runtime, description with odbc, interp, java), javac, docs tests 11/11. t1212-pool.sh has golden full now, as SQL.kg changed; t1212-r2.patch is renewed and has both rounds.
- 2026-12-30 17:09 procobol-engineer: the 3 points of the return. The way of a parameter is now of the use (`Host::way`, set by the lowering), so a group is its items; `with` leaves out by place; CALL :NAME in DECLARE CURSOR is let out. Two findings of the search, done with it: a group in a static statement through ODBC ended as "a defect of Cobaltite" (now its items go in the text), and `with` for an item sent twice with two values compared the first (now refused). Rows OES-080 to 087, ODY-091 to 093.
- NOT RUN YET: no pool today. The change is uncommitted in the worktree (tip stays de0139603, tested) and saved as ~/.cobaltite/scratch-moved/T0739/t1212-r2.patch. Checked here: cargo check of runtime, ir, description (odbc), interp, java without warnings; javac of the Java runtime; docs tests. No test of the new rows has run.
- Tomorrow, one command: `bash ~/.cobaltite/scratch-moved/T0739/t1212-pool.sh` (tests of ir, runtime, description, interp sql, Java sql, compile, flow_trace, graph_cases, ODBC, then the matrix; log t1212-r2.log). Then fill the cells "expected, run on 2026-12-31" of selfcheck/T1212-matrix.tsv, commit, `tools/dev/precheck.sh de0139603`, submit the code.
- 2026-12-30 15:58 procobol-engineer: points P1 to P6 answered in selfcheck/T1212-code.tsv, de0139603. selfcheck/T1212-matrix.tsv: 288 programs run with the build of the branch; all 180 with a subscript for OpenESQL, Db2 and HiRDB are refused in run, Java and compile; Pro*COBOL is unchanged. An answer sets the parameter which comes back (OES-076 to 079). DFL-970 and 971 are now DFL-989 and 990, as 988 was taken by T1196.
- 2026-12-30 14:32 procobol-engineer: 80e02642d in t0739-abe. The question is settled by pages: OpenESQL takes no subscript in SQL (iwu1742952492283 of VC 12.0; error COBES0124, njz1743377762425 of 10.0), nor Db2 (SC27-8845-02, p. 290), nor NetCOBOL (B1WD-3304-05ENZ0, 8.3.5); HiRDB has no manual at hand. So it is refused before the run, for every precompiler but Pro*COBOL, whose rule is unchanged. Rows OES-060 to 075, ODY-083, DFL-968 to 971.
- With answers a prepared call with OUT takes `sets` at EXECUTE and at CLOSE (run, compiled, Java) and needs an answer.
- Found by flow_trace and corrected: the graph told EXECUTE USING of OpenESQL as read only.
- `:A(1:2)` in OPEN USING is refused as "not understood: (1:2)", as the grammar does not read it; the grammar was not changed.
- No points file was there (selfcheck/T1212-points.md); selfcheck/T1212-code.tsv is written.
- PM 2026-12-30 17:14: the first commit 80e02642d (refusal of subscripts) is in batch302 already, below T0739: T1212 has to pass before the full test of 302, or 80e02642d is reverted there.
