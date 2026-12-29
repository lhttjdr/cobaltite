---
id: T1044
title: Java: IDXFORMAT and KEYCHECK of extfh.cfg are ignored without a message
short: Java：extfh.cfg 的两个设置被忽略
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-join-files-294
branch: join-files-294
depends: [T1015]
claims: [crates/cobaltite-java]
progress: 100
batch: 294
---

## Brief

IXF-158 (defect, from T1015): translated programs ignore both entries and run by their directives without a word. Do what run does, or refuse before running as not yet; rows, tests in three ways, guide indexed-files.md.

## Log

- `cobaltite_ir::handled_files` gives the indexed files which a run opens, with the directive and the key check of all programs; `run` and the translation use it.
- Java reads both entries when the run starts (`Cobol.handlerConfiguration`), refuses their wrong values, and `KeyedFile.refusedByHandler` refuses the run with the words of `handler.rs`; UFI050 and UFI051 by the policy of the program which describes the file.
- `KEYCHECK=ON` which wins over `NOKEYCHECK`: `unlessHandlerChecks`, asked at OPEN, as the file object is made before main reads extfh.cfg.
- A program which Java code starts without its main reads the file itself, also one which another program calls: `readHandlerFile`, once in the classes; the test starts both.
- 2026-12-29 09:07 steps 05 (T0708, T0709), 06 (T0957) and 07 (T0958) are on the tree, without conflicts.
- The new programs were run with an older build where that has the rule (run only); IXF-158 was not, as that build has no SX-4.0-SP2 rules.
- 2026-12-29 12:48 PM: closed, in main with 648081fbb.

## Time

- 2026-12-29 08:45 to 09:00: 15 min (estimate 2 h, tests outstanding).

## Result

Written, not compiled: step `04-t1044.patch` in `~/.cobaltite/patches/batch294/join-files/`, tests in `commands.txt` there. Rows IXF-109, 111, 142 to 160 are `yes` in Java, 158 and 161 to 165 are new.

Affected: classes translated anew stop at their start where extfh.cfg has another IDXFORMAT than 0 and 8 which counts, KEYCHECK=OFF or a value which is none, and give 39 where KEYCHECK=ON wins; docs/using/indexed-files.md.

## Notes for others

## Review 1 (RETURN)

T1044: **return**, 2 must-fix. Read only, nothing compiled or run. `04-t1044.patch` and the tree were replaced at 09:06 while I was reading. This verdict is for the 09:06 version, where the known limit (a program called by another one, started by Java code) is closed and tested (`CalledDriver`). Paths are below `/home/demo/Workspaces/koopa-rs-join-files-294`.

**Must fix**
1. `crates/cobaltite-java/src/Cobol.java:2267`, `crates/cobaltite-java/src/files.rs:1119` (confirmed by reading): `hasHandlerConfiguration` is set before anything is checked, and only a `main` or the unit driver resets it. `readHandlerFile` then returns at once, so within one JVM:
   a) Java code catches the refusal and calls `run()` again: the program runs by its directives without a word.
   b) Java code starts a program of translation A, then one of a separate translation B: the files of B are never checked. The same happens after a program of other rules, which sets the flag to true.
   Set the flag only after `refusedByHandler` passed, and do that check once per translation, not once per JVM. Test: one driver which starts twice after a refusal, and one with two translations.
2. `crates/cobaltite-java/src/unit.rs:102`: the driver of `cobaltite test --java` now refuses for both entries, but no test reaches that. `apps/cobaltite-cli/tests/unit_test.rs:673` has only WRITETHRU with a sequential file. Add a suite which opens an indexed file, with IDXFORMAT=3 and with KEYCHECK=ON against NOKEYCHECK, in all ways.

**Should fix**
3. `Cobol.java`, loop of `handlerConfiguration` (about 2297): a line without `=` (`IDXFORMAT 3`, `KEYCHECK`) is skipped silently; `handler.rs` refuses it as "neither a tag nor an option". Refuse it at least for these names, with a row beside IXF-163.
4. `docs/using/indexed-files.md:69` (zh, ja too): the list of what newly stops in Java is incomplete. Missing: an entry before the first tag, a name in small letters, a tag without its end (IXF-163e, f, h, i). For these "take the line out" is not the only remedy. It also does not say that programs started by Java code are concerned.
5. `crates/cobaltite-java/src/KeyedFile.java`, `refusedByHandler`: of two files with the same name in two programs it keeps the first; run and compiled take the smaller text (`.min()` on name and text). The message can differ from run; compare the text too.
6. `design/cases/indexed-file-format.tsv`: IXF-162 expects a refusal but is `ok`; IXF-164 joins a program which runs and one which stops (164b). The task log still says "unless a program of the translation calls it".

**Doubts, not confirmed**
7. `files.rs:1103`: the `expect` would panic if a translation has only a class whose PROCEDURE DIVISION uses files. I did not find out whether such a class gets that far.
8. An `extfh.cfg` in Shift_JIS: `run` stops as it is not UTF-8, Java reads on and garbles the tag in the message. The reading is older than this patch.

**In order**: the rule agrees with mgdirs (SX 4.0 SP2, NX 5.1), HRFLRHEXFH15 and HRFLRHEXFH1C; the search by EXTFH, COBDIR and current folder is the same in Rust and Java; in `main` the refusal comes before the program's first statement; the texts around UFI050 and UFI051 are the same as in `handler.rs`; both points have Java rows at the default, `measured` and `unguaranteed`; the guide's IDXFORMAT example is covered by IXF-111; en, zh and ja agree. No vendor comparison.

## Compiled and tested in the joined tree (runtime-engineer, 2026-12-29 09:04 to 10:45)

- Commit 648081fbb on `join-files-294` (`../koopa-rs-join-files-294`), base 6392beb6e; corrections of tests in cfb8702f1, the tip.
- Review 1 worked in: check once per translation, the flag only after the check passed, suites tested at both entries, lines without `=`, the guide's list, the message by name and text, IXF-162 to 166. Doubt 7: only programs ask for the method, a known limit in the design. Doubt 8: a file not in UTF-8 is refused as by run. `two_runs.rs` made classes of a second program as the runtime; corrected.
- Tests: the tip of `join-files-294`, counts in the report to the PM.
