---
id: T0985
title: Micro Focus: P64 is the default on 64-bit UNIX, docs and run take NOP64
short: MF：64 位 UNIX 上默认 P64
state: running
priority: high
size: S
estimate_h: 3
owner: manual-researcher
worktree: ../koopa-rs-t0985-p64
branch: t0985-p64
started: 2026-12-29 06:22
updated: 2026-12-29 06:22
depends: []
claims: [docs/evidence/micro-focus.md, later crates/cobaltite-rules]
progress: 0
batch: 294
---

## Brief

docs/ has NOP64 as the default, but HRCDRHCDIR92 makes P64 the default on UNIX with cob64 or COBMODE=64. RETURN-CODE and pointers then have 8 bytes (layouts, CALL parameters, ADDRESS OF, INDEX items, status of a run). First research: every version from 2.1 on (manual, release notes, sizes of USAGE POINTER, RETURN-CODE, PROCEDURE-POINTER, sample makefiles); what cob, cob32, cob64 and COBMODE say; then what a run of Cobaltite has to choose by default and how the user says it. Report the conclusion with page ids and the programs whose result would change; implementation is a task of its own.

## Log

## Time
- 2026-12-29 06:22 → (open) manual-researcher

## Result

## Notes for others
