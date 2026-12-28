---
id: T1015
title: Server Express 4.0: IDXFORMAT in extfh.cfg wins over the directive
short: extfh.cfg 的 IDXFORMAT 优先于指令
state: blocked
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1015-extfh-idxformat
branch: t1015-extfh-idxformat
depends: [T0695]
claims: [crates/cobaltite-runtime]
progress: 85
batch: 294
---

## Brief

In Server Express 4.0 the entry IDXFORMAT of extfh.cfg wins over the directive (page mgdirs); ours lets the directive win in every release. Row IXF-111 of design/cases/indexed-file-format.tsv (branch t0695-idxformat-21). Read the page of every release, then follow each. Found by reading, not tried.

## Log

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
