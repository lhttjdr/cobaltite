---
id: T1309
title: MF: MOVE of a pointer AS typedef is refused (valid)
short: MF：MOVE 指针 AS 类型 被拒绝（合法写法）
state: doing
priority: high
size: S
estimate_h: 2
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1309
branch: t1309
depends: []
claims: []
progress: 0
---

## Brief

The page names MOVE beside SET for pointer coercion (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0); MOVE P1 AS T TO P2 is refused with a message, on main too (design/data-descriptions.md says not yet). Two rare points with it, from the review of delivery 306: is_class looks at classSpecifier of the REPOSITORY and not at the CLASS-CONTROL paragraph; SET ADDRESS OF L AS KIND3 TO P2 with an unknown name can still be told 'the types must match, which AS can make them'.

## Log

## Time

## Result

## Notes for others
