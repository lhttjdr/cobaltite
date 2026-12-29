---
id: T1057
title: MF - a NAME literal such as #1st in JSON and XML
short: JSON/XML 名字 #1st
state: merged
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0965-t0974
branch: t0965-t0974
depends: [T0974]
claims: [crates/cobaltite-interp (markup.rs), design/json-xml-names.md]
progress: 100
batch: 294
---

## Brief

The record #mf-hash-in-names of docs/evidence/micro-focus.md takes #1st as a valid name, the design of T0974 says it is not read as one name. Read the pages again, make lexer, run, compiled and Java follow them, with rows and a test.

## Log

- 2026-12-29 09:29 Written on top of T0965 and T0974 (one grammar change, one golden run): `justAName` of Cobol.kg takes `#` before a name with a digit first, MF only; rows JXN-014 to 016, test, compiled case, guide (en, zh, ja). Not compiled yet.
- 2026-12-29 10:02 Compiled and tested. #12 is refused as before. Commit 6413924f5 in t0965-t0974 on 6392beb6e. golden full, core, parser, semantics, interp, ir, lint, rules; java markup, micro_focus, unspecified; cli compile, lint: pass; precheck of 6413924f5 against 6392beb6e: ok (NIST not run).
- 2026-12-29 12:48 PM: closed, in main with 6413924f5.

## Time

- 2026-12-29 09:26 → 2026-12-29 10:02 runtime-engineer

## Result

`#1st` is one data name for Micro Focus: `1st` in JSON, `_1st` in XML. Our reading of two rules (docs/evidence/micro-focus.md#mf-hash-in-names). Commit 6413924f5, tested.

Affected: none that ran: such names were refused with `not understood`. docs/using/json-names.md (en, zh, ja) says so.

## Notes for others

- Found: `COPY … REPLACING pfx BY #pid` is refused (`something is missing here`): the rule cobolWord of CobolPreprocessing.kg has no `#`. Not changed.
