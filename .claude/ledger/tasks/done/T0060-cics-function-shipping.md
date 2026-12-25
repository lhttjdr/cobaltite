---
id: T0060
title: "CICS: function shipping to described systems (SYSID listed)"
owner: runtime-engineer
state: merged
priority: high
size: M
estimate_h: 3
actual_min: 31
progress: 100
started: 2026-12-22 01:27
finished: 2026-12-22 01:58
worktree: ../koopa-rs-t0060-cics-function-shipping
branch: t0060-cics-function-shipping
depends: [T0059]
claims: [CICS runtime in crates/cobaltite-interp + cobaltite-description (SYSID, remote systems), docs/{,zh/,ja/}cics.md, compatibility.md CICS rows]
  - crates/cobaltite-interp/src/cics.rs
  - crates/cobaltite-interp/src/cics/**
  - crates/cobaltite-interp/tests/cics.rs
  - crates/cobaltite-description/src/cics*
  - docs/{,zh/,ja/}cics.md
evidence:
  - docs/cics.md#five-options-of-enterprise-developer (T0054, eb4fd618b)
commits: [92b693e55]
updated: 2026-12-22 02:10
---

## Brief

Implementation part of T0044 (split). T0054 Notes item 1b: a listed system with its own files/TS/TD and an out-of-service flag, same conditions as local (ISC guide SC34-7415-00); START SYSID only written out. LINK SYSID as a DPL server is a further M: ask the PM before including it.

## Time
- 2026-12-22 01:27 → 01:58 runtime-engineer (31 min)

## Log

- 2026-12-21 23:08 pm: created from T0044 (split after T0054)

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main
- 2026-12-22 01:27 runtime-engineer: started; reading T0054 notes and docs/cics.md
- 2026-12-22 01:47 runtime-engineer: implemented: cics.systems gets files/ts/td/out-of-service (cobaltite-description cics.rs); Stores per remote system swapped in for shipped file/queue commands, sync point over all systems, SET slots qualified by system (store.rs); out-of-service SYSIDERR RESP2 130/4/28/none + EIBRCODE X'0800' (fig. 5 p.899, raw text confirms pairing), START SYSID remote only written, START NOCHECK out-of-service refused (LOCALQ p.59), LINK/CANCEL SYSID remote refused (commands.rs, tasks.rs). Tests: function_shipping, start_on_a_remote_system, links_out_of_service. EC2 -p cobaltite-interp --test cics 55/55; check --workspace --tests no warnings. en docs/cics.md written. progress 70 (code+tests+en doc done; zh/ja, compatibility, todo, commit left)
- 2026-12-22 01:56 runtime-engineer: page numbers checked against PDF footers (sync point quote p.45, synchronization levels p.28, not 44/27). zh/ja cics.md, compatibility.md rows (products, run, native) en/zh/ja, todo.md CICS item updated. Added compile case apps/cobaltite-cli/tests/compile/cics-shipping-ibm.{cbl,toml,args} (new files, outside claims, no other task touches them) so native is checked against run. EC2: interp --test cics 55/55, description 21/21, native ok, rules manual_pages 2/2, cli compile compiled_programs_do_what_run_does 1/1 (not skipped), check --workspace --tests 0 warnings
- 2026-12-22 01:58 runtime-engineer: committed 92b693e55 on t0060-cics-function-shipping; progress 100 (all items of the brief done); state review

- 2026-12-22 02:01 pm: 92b693e55; new compile case files accepted; sent to review. LINK SYSID as DPL server → T0136 (planned). T0061/T0119 wait for this merge (same CICS files)

- 2026-12-22 02:09 reviewer: verdict PASS (no confirmed bugs) for 92b693e55. Checked against reference/ibm PDFs: EIBRCODE X'0800' fig. 5 p.899 (raw text: 08 00 = all sessions out of service), D0 rows for 06/08/0A/10, LINK no row -> byte 3; RESP2 130 (file pages incl. "link ... closed"), 4 TS, 28 LINK "not in service", none DELETEQ TS/TD/START/CANCEL; ISC pp.251/253/259/59/45/28 quotes match. Native shares forced/common_command path; Java has no EXEC CICS (java.md row), so parity N/A. Tests name pages; docs en/zh/ja + compat rows ok, CJK spacing ok; todo keeps only LINK DPL; merges clean into main. LINK out-of-service -> SYSIDERR 28 is right without a DPL server (raised before the request leaves; LINK note 1: no local queuing on SYSIDERR). Doubts (not bugs): START SYSID(in service) without NOCHECK always NORMAL though p.259 says remote conditions (e.g. TRANSIDERR) apply - same policy as local only-written START, forceable via cics.conditions; rollback cites p.28 (APPC sync levels) for all connection types; compile case has no pinned output (run==native only). Warnings not rebuilt (no cargo here), trusting EC2 log 0 warnings.

- 2026-12-22 02:10 pm: review passed (Log line 47); ready-to-merge (batch 191). Doubts 1-2 (START remote conditions; rollback cites p.28) noted in T0136

## Result

Commit 92b693e55 (branch t0060-cics-function-shipping).

- Description: `[[cics.systems]]` takes `files`, `ts`, `td` (as `cics`) and `out-of-service = true`.
- Shipping: file and queue commands with SYSID of a described, in-service system run against that system's own Stores (swapped in for the command); conditions and RESP2 as local (ISC 5.3 SC34-7415-00 p.251, p.253). Browses, READ UPDATE and SET slots are per system; TOKEN unique across systems. SYNCPOINT (ROLLBACK of recoverable remote resources too) covers all systems (p.45, p.28).
- START SYSID(remote) only written, no task scheduled (p.259).
- Out of service: SYSIDERR, RESP2 130 files / 4 READQ-WRITEQ TS / 28 LINK / none for the others; EIBRCODE bytes 1-2 X'0800' (API ref 5.3 fig. 5 p.899, pairing confirmed with pdftotext -raw). START NOCHECK to it refused (local queuing LOCALQ/XISLCLQ/XISQLCL, p.59, not described).
- Still refused: LINK SYSID(described, in service) = DPL server (not included, as the brief asked); CANCEL SYSID(described) (remote START requests unknown). LINK to an out-of-service system is SYSIDERR 28 (no DPL involved).
- Tests: crates/cobaltite-interp/tests/cics.rs function_shipping, start_on_a_remote_system, links_out_of_service (systems_which_are_not_defined adjusted); compile case apps/cobaltite-cli/tests/compile/cics-shipping-ibm (new files outside claims). EC2: interp --test cics 55/55, description 21/21, native ok, rules manual_pages 2/2, cli compile 1/1 (not skipped), check --workspace --tests 0 warnings.
- Docs: docs/{,zh/,ja/}cics.md new section #function-shipping and updated SYSID bullets; compatibility.md products row and EXEC CICS rows (run, native) en/zh/ja; docs/todo.md CICS item now names only LINK (DPL).
- Open: LINK SYSID as a DPL server (PM decision); remote-only conditions (busy link, ISCINVREQ, mirror abends) only via cics.conditions.

## Notes for others

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
