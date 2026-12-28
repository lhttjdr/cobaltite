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
progress: 35
batch: 294
---

## Brief

In Server Express 4.0 the entry IDXFORMAT of extfh.cfg wins over the directive (page mgdirs); ours lets the directive win in every release. Row IXF-111 of design/cases/indexed-file-format.tsv (branch t0695-idxformat-21). Read the page of every release, then follow each. Found by reading, not tried.

## Log

## Time

- 2026-12-29 08:00 → 08:05 runtime-engineer: pages of each release, draft of the code

## Draft (runtime-engineer, 2026-12-29 08:14)

- Pages: Server Express, every release found (mgdirs 2.0.x to 5.1): the file wins. Object COBOL 4.1: the directive, but not "0" (the same pages). Enterprise Developer and Visual COBOL: the directive (HRCDRHCDIR3N, HRFLRHEXFH15). Net Express, levels 13 to 15 and COBOL 3.2: no page tells, so a registered point.
- Rust draft: worktree, `target/t1015/t1015-wip.patch`, on the older patch of T0695. Not compiled. One error is known: `mod rules` of cobaltite-ir is private and `against_handler` is called from two other crates.
- To be put on the new patch of T0695: the point is UFI050 (UFI049 is taken), `VERSION` 38, the rows begin at IXF-142.
- Not written: rows, programs, registry, docs. KEYCHECK=ON against NOKEYCHECK in Server Express is in the draft.

## Result

## Notes for others
