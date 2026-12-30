---
id: T1212
title: "OpenESQL drops the subscript of a host variable in USING"
short: "OpenESQL：EXECUTE USING 丢掉下标，用错数据"
state: open
priority: high
size: S
estimate_h: 2
depends: [T0739]
claims: []
progress: 0
updated: 2026-12-30 13:36
---

## Brief

Wrong result without a word: EXECUTE S1 USING :T(2) runs for the whole table, :A:IND(2) takes IND(1). Tried with answers in run, through ODBC for the indicator. Programs ~/.cobaltite/scratch-moved/T0739/ind/d.cbl, e.cbl. Every place that reads a host variable (USING, INTO, OPEN USING, CALL, FOR, indicators, Pro*COBOL too), run and Java. Second: with answers, EXECUTE of a prepared {call P(? out)} gets 0 from other-sql and the OUT item stays.
