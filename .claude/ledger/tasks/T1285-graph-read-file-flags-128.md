---
id: T1285
title: "Graph: CBL_READ_FILE with the literal flags 128 does not write the buffer"
short: "流程图：标志 128 的 CBL_READ_FILE 被当成写了缓冲区"
state: open
priority: high
size: S
estimate_h: 1
depends: [T1269, T1236]
claims: []
progress: 0
updated: 2026-12-30 21:03
---

## Brief

semantics/src/calls.rs:2424; P14 of T1269: the MOVE before the CALL still reaches the DISPLAY, but the CALL is told as a write too. A wrong edge for the indexer. Not begun: no new tasks (user, 2026-12-30).
