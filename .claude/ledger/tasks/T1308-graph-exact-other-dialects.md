---
id: T1308
title: Graph and check: exact answers for places left as unknown (ACUCOBOL-GT RECEIVE and WAIT, Hitachi REPLY)
short: 流程图：ACU、日立几处“未知”可按手册定准
state: todo
priority: medium
size: S
estimate_h: 3
owner: -
worktree:
branch:
depends: [T1268]
claims: []
progress: 0
---

## Brief

Left open on purpose by T1268 (design/reads.md, Known limits). Pages: Hitachi 3021-3-605-60 p. 291 rule 3 (REPLY is DISPLAY and then ACCEPT of the same item: read and written); ACUCOBOL-GT 6-305 to 6-307 and 6-382 to 6-384. Also: INVOKE ... NAMED (Hitachi) is refused by check with 'NAMED is not defined' though the grammar has the phrase.

## Log

## Time

## Result

## Notes for others
- 2026-12-31 pm: also ACUCOBOL-GT: RECEIVE ... BEFORE TIME and SIZE IN with a qualified or subscripted name do not parse (Cobol.kg:7408, 7411 try `numeric` before `identifier`; 8.1.3 p. 6-306).
