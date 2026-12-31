---
id: T1305
title: MF: check --for tells no refusal of CHAIN USING whose parameter cannot be given
short: MF：check 应提前说明 CHAIN USING 无法传参
state: doing
priority: high
size: S
estimate_h: 2
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1333
branch: t1333
depends: [T1134]
claims: []
progress: 0
---

## Brief

Found by the integration cases of delivery 306 (264, 266 b and d; it/B306-results.md): run and compiled stop at the CHAIN (exit 3, 'not supported: CHAIN cannot give a value to parameter P of S, …' and 'not yet: this MOVE to P …'), check --for run,compile tells nothing of it. The feedback loop of an agent needs it before the run.

## Log

## Time

## Result

## Notes for others
