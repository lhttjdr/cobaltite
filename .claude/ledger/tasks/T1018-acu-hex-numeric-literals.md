---
id: T1018
title: ACUCOBOL-GT: strict mode misses GOBACK GIVING H"nn"; H#nn and decimals after STOP RUN and EXIT PROGRAM do not parse
short: ACU：GIVING 后的十六进制数值
state: todo
priority: medium
size: S
estimate_h: 2
owner: grammar-engineer
worktree:
branch:
depends: [T0884]
claims: [crates/cobaltite-grammars/kg]
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

--dialect ACU --strict does not report GOBACK GIVING H"07" (a nonnumeric literal, BKRFRFSTRCRF2.1.2.2; the value must be numeric, S146, S147, S216); H#07, X#07 and 1.5 after STOP RUN and EXIT PROGRAM do not parse. Evidence: 5ab2444ee, last section of docs/evidence/README.md. Golden full.

## Log

## Time

## Result

## Notes for others
