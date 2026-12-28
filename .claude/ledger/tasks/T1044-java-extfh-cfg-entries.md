---
id: T1044
title: Java: IDXFORMAT and KEYCHECK of extfh.cfg are ignored without a message
short: Java：extfh.cfg 的两个设置被忽略
state: blocked
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-join-files-294
branch: join-files-294
depends: [T1015]
claims: [crates/cobaltite-java]
progress: 85
batch: 294
---

## Brief

IXF-158 (defect, from T1015): translated programs ignore both entries and run by their directives without a word. Do what run does, or refuse before running as not yet; rows, tests in three ways, guide indexed-files.md.

## Log

- `cobaltite_ir::handled_files` gives the indexed files which a run opens, with the directive and the key check of all programs; `run` and the translation use it.
- Java reads both entries when the run starts (`Cobol.handlerConfiguration`), refuses their wrong values, and `KeyedFile.refusedByHandler` refuses the run with the words of `handler.rs`; UFI050 and UFI051 by the policy of the program which describes the file.
- `KEYCHECK=ON` which wins over `NOKEYCHECK`: `unlessHandlerChecks`, asked at OPEN, as the file object is made before main reads extfh.cfg.
- A program which Java code starts without its main reads the file itself, unless a program of the translation calls it.
- The new programs were run with an older build where that has the rule (run only); IXF-158 was not, as that build has no SX-4.0-SP2 rules.

## Time

- 2026-12-29 08:45 to 09:00: 15 min (estimate 2 h, tests outstanding).

## Result

Written, not compiled: step `04-t1044.patch` in `~/.cobaltite/patches/batch294/join-files/`, tests in `commands.txt` there. Rows IXF-109, 111, 142 to 160 are `yes` in Java, 158 and 161 to 165 are new.

Affected: classes translated anew stop at their start where extfh.cfg has another IDXFORMAT than 0 and 8 which counts, KEYCHECK=OFF or a value which is none, and give 39 where KEYCHECK=ON wins; docs/using/indexed-files.md.

## Notes for others
