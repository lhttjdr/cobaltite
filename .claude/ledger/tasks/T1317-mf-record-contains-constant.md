---
id: T1317
title: Micro Focus: RECORD CONTAINS with a level 78 constant gives the file variable length
short: MF：RECORD CONTAINS 写常量名时文件格式错，数据多出头部
state: todo
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by FILES-1380 of T1298 (branch t1298). RECORD CONTAINS L with 78 L VALUE 4: record_lengths (crates/cobaltite-ir/src/files.rs:128) reads numbers only, so the file gets variable length with headers: 144 bytes in place of 8 (FILES-1090, HRLHLHPDFB02). Look at every clause which takes a number and may name a constant (BLOCK CONTAINS, RECORD VARYING, OCCURS, LINAGE, and constant-names of ISO 2002 and GnuCOBOL), in run, compiled, Java, lint FIL003 (KNOWN of mf_plain_write.rs).

## Log

## Time

## Result

## Notes for others
- T1298 joined: the commit of T1317 takes FILES-1090 out of KNOWN in mf_plain_write.rs, or that test is red.
