---
id: T1317
title: Micro Focus: RECORD CONTAINS with a level 78 constant gives the file variable length
short: MF：RECORD CONTAINS 写常量名时文件格式错，数据多出头部
state: doing
priority: high
size: S
estimate_h: 2
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1317
branch: t1317
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by FILES-1380 of T1298 (branch t1298). RECORD CONTAINS L with 78 L VALUE 4: record_lengths (crates/cobaltite-ir/src/files.rs:128) reads numbers only, so the file gets variable length with headers: 144 bytes in place of 8 (FILES-1090, HRLHLHPDFB02). Look at every clause which takes a number and may name a constant (BLOCK CONTAINS, RECORD VARYING, OCCURS, LINAGE, and constant-names of ISO 2002 and GnuCOBOL), in run, compiled, Java, lint FIL003 (KNOWN of mf_plain_write.rs).

## Log

- 2026-12-31 19:25 pm: study passed. Yes: IBM and ISO 1985 change with T1317 (a constant which is taken must have its value everywhere). Three slices: (a) T1317 with VARYING TO n; (b) T1318 slice 1 with T1210; (c) T1318 slice 2, the graph. Branch t1317 is at the tip of t1298 (a42f9715c); it goes into the delivery after 308 or, when ready, with it.

- 2026-12-31 19:21 feasibility: PASS, section 9 of the study; points in selfcheck. Programs and trial: ~/.cobaltite/scratch-moved/T1317/feas.

- Decisions of the PM (2026-12-31 18:41): D1 yes: LENGTH OF, data items, negative and text constants are refused with the page; D2 yes: VARYING TO n in this slice, before the constant; D3 yes: T1320; D4 yes: GnuCOBOL too. One branch t1317 with T1318, two slices, a commit and a gate each, on a tree with T1217 and T1298. The guide says: files written before with headers have to be converted (with a tested example), and Java opens another file than before.

- 2026-12-31 18:40 study: studies/T1317.md. One root, `record_lengths`/`varying_bounds` in ir/src/files.rs; also lost records (status 44) and wrong GnuCOBOL bytes; `VARYING TO n` refused with a literal. LINAGE, reports, BY VALUE SIZE and section numbers refuse a constant: own places. Programs: ~/.cobaltite/scratch-moved/T1317.

## Time

- 2026-12-31 18:21 → 2026-12-31 18:40 task-investigator, study of T1317 and T1318 together

## Result

## Notes for others
- T1298 joined: the commit of T1317 takes FILES-1090 out of KNOWN in mf_plain_write.rs, or that test is red.
