---
id: T1212
title: "OpenESQL drops the subscript of a host variable in USING"
short: "OpenESQL：EXECUTE USING 丢掉下标，用错数据"
state: review
priority: high
size: S
estimate_h: 2
actual_min: 59
depends: [T0739]
claims: [host variables in ir/src/sql.rs, SQL.kg parameterList]
worktree: /home/demo/Workspaces/koopa-rs-t0739-describe
branch: t0739-abe
owner: procobol-engineer
progress: 90
batch: 302
updated: 2026-12-30 13:36
---

## Brief

Wrong result without a word: EXECUTE S1 USING :T(2) runs for the whole table, :A:IND(2) takes IND(1). Tried with answers in run, through ODBC for the indicator. Programs ~/.cobaltite/scratch-moved/T0739/ind/d.cbl, e.cbl. Every place that reads a host variable (USING, INTO, OPEN USING, CALL, FOR, indicators, Pro*COBOL too), run and Java. Second: with answers, EXECUTE of a prepared {call P(? out)} gets 0 from other-sql and the OUT item stays.

## Time
- 2026-12-30 14:33 → 15:20 procobol-engineer (points P1 to P6; one half with T0739)
- 2026-12-30 13:40 → 14:32 procobol-engineer, after the review points of T0739

## Log
- 2026-12-30 15:58 procobol-engineer: points P1 to P6 answered in selfcheck/T1212-code.tsv, de0139603. selfcheck/T1212-matrix.tsv: 288 programs run with the build of the branch; all 180 with a subscript for OpenESQL, Db2 and HiRDB are refused in run, Java and compile; Pro*COBOL is unchanged. An answer sets the parameter which comes back (OES-076 to 079). DFL-970 and 971 are now DFL-989 and 990, as 988 was taken by T1196.
- 2026-12-30 14:32 procobol-engineer: 80e02642d in t0739-abe. The question is settled by pages: OpenESQL takes no subscript in SQL (iwu1742952492283 of VC 12.0; error COBES0124, njz1743377762425 of 10.0), nor Db2 (SC27-8845-02, p. 290), nor NetCOBOL (B1WD-3304-05ENZ0, 8.3.5); HiRDB has no manual at hand. So it is refused before the run, for every precompiler but Pro*COBOL, whose rule is unchanged. Rows OES-060 to 075, ODY-083, DFL-968 to 971.
- With answers a prepared call with OUT takes `sets` at EXECUTE and at CLOSE (run, compiled, Java) and needs an answer.
- Found by flow_trace and corrected: the graph told EXECUTE USING of OpenESQL as read only.
- `:A(1:2)` in OPEN USING is refused as "not understood: (1:2)", as the grammar does not read it; the grammar was not changed.
- No points file was there (selfcheck/T1212-points.md); selfcheck/T1212-code.tsv is written.
