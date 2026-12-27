---
id: T0707
title: Micro Focus - HOSTFD: record areas of files that are not open
state: running
priority: high
owner: runtime-engineer
size: L
estimate_h: 3.5
actual_min: 11
progress: 5
started: 2026-12-27 19:49
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0707-mf-hostfd
branch: t0707-mf-hostfd
depends: [T0689, T0690]
updated: 2026-12-28 01:25
claims: [HOSTFD: rules settings and effects, cobaltite-ir, cobaltite-runtime, cobaltite-interp, cobaltite-native and cobaltite-llvm, cobaltite-java, tests, docs (en, zh, ja)]
---

## Brief

Row d of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). run, Java and native.

## Time

- 2026-12-27 19:49 → 2026-12-27 20:00 runtime-engineer (11 min)

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.
- 2026-12-27 20:00 runtime-engineer: stopped, as the user pauses new work. **No code, test or doc is written**: only reading and design. The worktree has the index tree 79146f76f and no change of mine; patches/T0707.patch is therefore an empty file. Nothing compiled or run, EC2 not used.

### Found
- HRCDRHCDIR8S (default NOHOSTFD, $SET only first-line, already in directives/MF.toml): the record area is allocated at OPEN and usable only while the file is open. No effect on EXTERNAL and SORT files or files in SAME RECORD AREA. Access before OPEN or after CLOSE "may" give COBRT203 or COBRT114 (HRERRHRERR4D, HRERRHRERR2B; the 2.1 pages lack that sentence). No page tells that the error always comes, nor what the area holds after OPEN. Evidence: docs/evidence/micro-focus.md, anchor mf-entcobol-directives.
- HOSTFD is refused at options.rs:5206 today, so no program that runs now is affected.
- With HOSTFD taken, the mainframe dialects are still refused by INDD/OUTDD. Tests to change: options.rs 5842, 6082-6084, 6917-6938, 8089-8092, 8167-8169; mf_directives.rs:227 (Whole to Accepted); interp micro_focus_dialects.rs:219.
- The "undefined bytes" marks exist in all three ways and can carry the after-OPEN part: cobaltite-ir/src/undefined.rs, cobaltite-runtime/src/undefined.rs, native undefined.rs, llvm emit/undefined.rs, java undefined.rs and Cobol.java. A READ defines the whole area (files.rest-of-area = "spaces").

### Decided (design, not built)
1. Settings field + Effect + HOSTFD/NOHOSTFD arms as COBFSTATCONV (options.rs 312, 889, 1153, 1710, 5201; dump.rs:188). `File::area_while_open` = HOSTFD and not EXTERNAL, not SORT, not `shares_record` (ir lower.rs:1409, files.rs:561).
2. Two points, scope MF, value as-nohostfd (unguaranteed), measured refuses: UFI039 unspecified.files.hostfd-file-not-open (area used while the file is not open), UFI040 unspecified.files.hostfd-after-open (bytes used that nothing filled since OPEN). Both codes were free on 2026-12-27; check again.
3. UFI039: a new IR module lists the areas each operation, end and leaf condition reaches; interp, native and Java ask before the statement whether the file is open. READ/WRITE/... of a closed file keep 47/48/49.
4. UFI040: a new cause "opened" in the marks, set at a successful OPEN, dropped at CLOSE; INITIALIZE leaves FILLER undefined. IBM behaviour must stay. Native FileMeta gets a flag: meta VERSION 35 to 36.
5. Refused at lowering, before anything runs (accepted only with both points unguaranteed): ADDRESS OF an item there, a GLOBAL file used by a contained program, screen/CICS/DL/I/INVOKE/XML/JSON statements with such an item, SELECT/FD items there, DECLARE CURSOR host variables there. UNSTRING into, or CALL BY REFERENCE of, a not yet filled area is refused too.

### Left
- All code (rules, IR, runtime, interp, native/llvm, Java), all tests in the three ways, registry tests (unspecified_files.rs), docs en/zh/ja (option-effects, options, compatibility README, unspecified-behaviour, unspecified-inventory.tsv, user guide docs/using/input). Larger than size M.
- hashes.tsv rows expected to change: HOSTFD (2329), a (none) row for the new field, mainframe DIALECT rows first refused by HOSTFD, and combinations of these.
- On EC2 then: cargo check --locked --workspace --tests; COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified (copy Unspecified.java back); options_dump; the related tests of rules, runtime, ir, interp, java, native, llvm; cobaltite-cli compile and two_runs; cobaltite-rules --test manual_pages.

- 2026-12-27 20:01 pm: paused by the user after the design; estimate 2.0 to 3.5 (raw guess, larger than M). The empty worktree is removed; make a new one from main.

- 2026-12-28 01:25 pm: batch 290, code first; dispatched, the box is off.

## Result

Paused by the user before any code was written; design and findings are in the log.
