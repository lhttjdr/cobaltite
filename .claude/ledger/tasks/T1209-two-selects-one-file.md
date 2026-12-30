---
id: T1209
title: "Two SELECTs of one run on an indexed file lose the first REWRITE without a word (IBM, ISO:1985; GC as cobc)"
short: "同一程序用两个 SELECT 打开同一索引文件丢更新"
state: running
priority: high
size: S
estimate_h: 2
depends: [T0702]
claims: []
progress: 0
batch: 303
updated: 2026-12-30 13:24
---

## Log
- 2026-12-30 13:53 internal-designer: designed with T0702 (branch t0702-locks): design/files-between-runs.md "Other dialects: two SELECTs of one run", rows FBR-149 to 158. IBM: one control block structure for one ddname is the default (SC23-6855-02 p. 194); ISO: IX-33. One store for both; GC stays as cobc.

## Brief

studies/T0702.md, section Feasibility; designed together with T0702 (the lock inside one run).
