---
id: T1015
title: Server Express 4.0: IDXFORMAT in extfh.cfg wins over the directive
short: extfh.cfg 的 IDXFORMAT 优先于指令
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1015-extfh-idxformat
branch: t1015-extfh-idxformat
depends: [T0695]
claims: [crates/cobaltite-runtime]
progress: 100
batch: 294
---

## Brief

In Server Express 4.0 the entry IDXFORMAT of extfh.cfg wins over the directive (page mgdirs); ours lets the directive win in every release. Row IXF-111 of design/cases/indexed-file-format.tsv (branch t0695-idxformat-21). Read the page of every release, then follow each. Found by reading, not tried.

## Log
- 2026-12-29 12:48 PM: closed, in main with ea2ef2586. Left: note: RETRYLOCK of extfh.cfg against the directive was not looked at.

## Time

- 2026-12-29 08:00 → 08:05 runtime-engineer: pages of each release, draft of the code
- 2026-12-29 08:17 → 08:30 runtime-engineer: rows, programs, code on the new patch of T0695, docs

## State (runtime-engineer, 2026-12-29)

- Patch: ~/.cobaltite/patches/batch294/t1015-on-t0695.patch, to be applied on t0695.patch. **Not compiled, no test run, nothing committed.** Waits for a machine.
- Who wins: Server Express and Net Express the file (mgdirs; Net Express 5.1 has the page, 3.0 to 5.0 follow it), Object COBOL 4.1 the directive but not "0", Enterprise Developer and Visual COBOL the directive, COBOL 3.2 and earlier and levels 13 to 15 not settled: UFI050. The same for KEYCHECK=ON against NOKEYCHECK in Server Express and Net Express.
- Rows IXF-109 to 111 and 142 to 158, 50 programs; `handler_entries.rs`, a test in `unspecified_files.rs`. `VERSION` of cobaltite-native is 38.
- Tried with the older build of main (run only): the rows where a refusal or 39 is new run there with 00, those where the directive wins hold already; IXF-110 needs T0695.
- On a machine: `file_cases`, `compiled_programs_do_what_run_does` for `extfh-*` and `filetype-0-extfh-mf`, cobaltite-rules, the unit tests of cobaltite-runtime, `index_format_hrcdrhcdir3n`, docs tests.

## Result

## Notes for others

- Java reads neither IDXFORMAT nor KEYCHECK of extfh.cfg: a translated program runs by its directives without a message (IXF-158, `defect`).
- RETRYLOCK of extfh.cfg against the directive in Server Express and Net Express is not looked at; only its default is taken in the file.
- KEYCHECK=ON against NOKEYCHECK from Enterprise Developer on: no page; the rule of IDXFORMAT is taken (IXF-156).

## Review 1 (RETURN)

T1015: RETURN, points 1 to 3. By reading only: nothing compiled, no test run. I ran only the older binary, once, for point 2.

Must fix
1. **Java marks are wrong, so two tests will fail.** In apps/cobaltite-cli/tests/indexed_cases.txt, IXF-147, 147b, 155, 155b and 155c have `java yes`, but their rows have `read`. `rows_of_indexed_files_have_their_programs` fails on that. `file_cases` fails too: Java does not read the entries, so it gives 00 instead of 39 and never tells UFI050. IXF-158b marks the same case as 155b `wrong`. Write `read` in all five.
2. **IXF-150 (`stops`, `java yes`) fails in the harness.** `cobaltite java` refuses the program while translating (older binary: exit 1). file_cases.rs then calls `judge("java", "yes", Some(..))`, which always counts as wrong. Judge a failed translation with `differs(case, &made, &java)`, as compiled does. Missed before: T0695's IXF-095, 096 and 129 (`IDXFORMAT"21"` refused by release) take the same path.
3. **KEYCHECK=ON against NOKEYCHECK is a point to register; no reading holds.**
   - ED/VC: HRCDRHCDIR3Z (nothing checked at OPEN) and HRFLRHEXFH1C (ON: all must match, else 3/9) contradict each other, and neither names the other. HRCDRHCDIR3N and HRFLRHEXFH15 speak of the index format only.
   - Object COBOL 4.1, COBOL 3.2 and levels 13 to 15 also let the directive win silently, with no row and no "ours". For 4.1, mgdirs names only IDXFORMAT, and docs/evidence/micro-focus.md:1707 says "not settled", against the new table in execution.md.
   - Needed: a new number, refused at the start when ON is written; `unguaranteed`: the directive. Add rows and programs at both levels, the guide row (en, zh, ja), and correct IXF-156. Limit line 1707 to an entry that is not written.

Your other questions
- Release rule for IDXFORMAT: right for Server Express (I read 4.0; the other editions not again), Object COBOL 4.1 and ED/VC. Net Express is an inference: mgdirs of 5.1 names only Server Express, and 3.0 to 5.0 have no page. Design and evidence say so; the message and execution.md cite "(mgdirs)" as if it covered Net Express. Mark it as ours there.
- UFI050: open, as far as the pages here show. Tested in place at the default, `measured` and `unguaranteed`, in run and compiled.
- Start refusals: nothing runs before them in run; compiled has the same check, and the cases expect no output. The message gives the reason but not the remedy: add "take IDXFORMAT out of the file, or set it to 0 or 8" (KEYCHECK likewise). The guide has old, new and remedy in three languages, with cases behind them.
- NOKEYCHECK after UFI048: consistent in code, guide and evidence; no UFI048 left in crates, apps, docs or design. rhcdir3z of Net Express 5.1 says "without any checks".
- Java: told in the guide, execution.md and the compatibility README, in all three languages.

## Joined on batch293 (runtime-engineer, 2026-12-29 09:00; not compiled)

- Step `03-t1015.patch` in `~/.cobaltite/patches/batch294/join-files/`, all steps uncommitted in `../koopa-rs-join-files-294`; tests in `commands.txt` there.
- Review 1: point 1 (`java read`), point 2 (`differs(case, &made, &java)`), point 3 (UFI051, rows IXF-156, 159, 160) and the remarks (remedy in the messages; Net Express is ours) are done.
- Not examined: `RETRYLOCK` of extfh.cfg against the directive.

## Compiled and tested in the joined tree (runtime-engineer, 2026-12-29 09:04 to 10:45)

- Commit ea2ef2586 on `join-files-294` (`../koopa-rs-join-files-294`), base 6392beb6e; corrections of tests in cfb8702f1, the tip.
- COBOL 3.2 has rows of its own, IXF-167 to 169, as Java does not translate its files. This commit alone does not compile (`cobaltite-interp/src/lib.rs:253` still asks functions which are fields now); the next one does.
- Tests: the tip of `join-files-294`, counts in the report to the PM.
