---
id: T0707
title: Micro Focus - HOSTFD: record areas of files that are not open
state: review
priority: high
owner: runtime-engineer
size: L
estimate_h: 3.5
actual_min: 348
progress: 100
started: 2026-12-27 19:49
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0707-mf-hostfd
branch: t0707-mf-hostfd
depends: [T0689, T0690]
updated: 2026-12-28 23:20
claims: [HOSTFD: rules settings and effects, cobaltite-ir, cobaltite-runtime, cobaltite-interp, cobaltite-native and cobaltite-llvm, cobaltite-java, tests, docs (en, zh, ja)]
---

## Brief

Row d of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). run, Java and native.

## Time

- 2026-12-27 19:49 → 2026-12-27 20:00 runtime-engineer (11 min)
- 2026-12-28 01:26 → 2026-12-28 04:02 runtime-engineer (156 min)
- 2026-12-28 06:01 → 2026-12-28 06:15 runtime-engineer (14 min)
- 2026-12-28 08:59 → 2026-12-28 09:50 runtime-engineer (51 min)
- 2026-12-28 11:10 → 2026-12-28 11:32 runtime-engineer (22 min)
- 2026-12-28 21:22 → 2026-12-28 22:21 java agent of batch 290 (19 min; the other 40 min are in T0844)
- 2026-12-28 21:20 → 23:05 runtime-engineer (about 60 min of it; the rest is in T0608)
- 2026-12-28 23:05 → 23:20 runtime-engineer (15 min)

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.
- 2026-12-28 22:21 java agent: Java refused GOBACK GIVING of an item in the record area at translation; the item is now checked at the end under the name of the system area (c9dda8ef3, test `giving_of_a_record_area_as_in_the_interpreter…`). Found: EXIT PROGRAM GIVING FB OF FR does not parse with MF:VC-2.3-U2, GOBACK GIVING FB OF FR does.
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

- 2026-12-28 04:02 runtime-engineer: code, tests and docs (en, zh, ja) written, NOT COMPILED, no cargo was run. Patch C:/Users/lhttjdr/.cobaltite/patches/T0707.patch (69 files, on main cee675998); also uncommitted in the worktree. blocked: needs EC2. progress 55: all five design points written, tests in the three ways written and docs written; unproved until compiled. UFI039 and UFI040 were still free; native meta VERSION 35 → 36 (no other task raised it on main).
  - What changed: rules (options.rs Settings.hostfd, Effect::HostFd, arms, MF_PAGE_DEFAULTS without NOHOSTFD, dump.rs; MF.toml already had HOSTFD line 726, unchanged), ir hostfd.rs new (area_while_open, operation/end/leaf-condition places, lowering refusals, GLOBAL file in nested.rs, SELECT/FD items, DECLARE CURSOR in sql.rs), ir File.area_while_open, undefined.rs holds_marks/watched/forgotten (String/Unstring/INSPECT/Outside targets), runtime Marks Opened/opened/forget_reads/forget_opened/check(policy), interp checks + OPEN/CLOSE/close_files marks + Fill pieces, native Undefined/FileMeta flag/version 36/cbl_hostfd/cbl_forget_reads/cbl_used and cbl_writing with program, llvm emit (hostfd checks, Fill, meta), java (Cobol marks opened/closed/initialized, UFI040 in usedPart, joins in lines/strings/conditions, CobolFile.hostfd, generator open/close/read/Fill/staticmethod arrays, conditions and named conditions), docs option-effects/options/README/unspecified-behaviour/unspecified-inventory.tsv/using input README (3 languages).
  - Tests written: options.rs record_areas_while_open_hrcdrhcdir8s, mf_directives HOSTFD Accepted (Whole/Partly/Accepted counts 61/35/181), unspecified_files hostfd_points_hrcdrhcdir8s; new shared cases crates/cobaltite-interp/tests/mf_hostfd/cases.rs in mf_hostfd.rs (interp) and cobaltite-java/tests/mf_hostfd.rs (Java): area_outside_open_is_ufi039_hrcdrhcdir8s, area_after_open_is_ufi040_hrcdrhcdir8s, external_and_same_record_area_are_not_affected_hrcdrhcdir8s, statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s, initialize_leaves_filler_undefined_hrcdrhcdir8s, hostfd_refuses_what_is_not_followed_hrcdrhcdir8s (AFTER out-of-area etc); compile.rs record_areas_while_open_in_compiled_programs_hrcdrhcdir8s with new fixtures apps/cobaltite-cli/tests/compile/hostfd-{ufi039,ufi040,unguaranteed,status}-mf.{cbl,args,shows}; two_runs.rs record_areas_of_the_guide_hrcdrhcdir8s (guide example in Run/Compiled/Java, all 3 languages).
  - On EC2 (box needed; I did not start it):
    1. `cargo check --locked --workspace --tests` (0 new warnings) and `cargo test --locked --no-fail-fast -p cobaltite-rules` (options::dump will fail hashes.tsv: run `COBALTITE_GOLDEN=full COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump` and bring crates/cobaltite-rules/tests/options_dump/hashes.tsv back; expected rows changed: the new `(none) hostfd` rows for all families, `mf HOSTFD`/`NOHOSTFD` and its valued forms, and every MF option whose settings text includes hostfd (all accepted options after HOSTFD/NO forms and DIALECT lists which set HOSTFD or the mainframe dialects' first refusal text changed from HOSTFD to INDD) — the tool names the exact lines).
    2. `cargo test --locked --no-fail-fast -p cobaltite-ir` (hostfd lowering unit paths via compile tests below), `-p cobaltite-runtime` (undefined Marks tests), `-p cobaltite-interp --test mf_hostfd --test micro_focus_dialects --test micro_focus_defaults --test micro_focus` (related points).
    3. `-p cobaltite-java --test mf_hostfd`; `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` then copy crates/cobaltite-java/src/Unspecified.java back (UFI039/UFI040 rows) and rerun `-p cobaltite-java --test unspecified`.
    4. `-p cobaltite-llvm -p cobaltite-native`; `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile record_areas_while_open_in_compiled_programs_hrcdrhcdir8s` (needs clang) and `-p cobaltite-cli --test two_runs record_areas_of_the_guide_hrcdrhcdir8s`; `-p cobaltite-cli --test guide_directives --test unspecified`; `-p cobaltite-rules --test manual_pages`.
    5. Full merge test once per batch; nothing run on branch.
  - Expected risks to check first on EC2: syntax of free-format EXEC CICS/DLI/INVOKE/DECLARE CURSOR/screen statements in the lowering-refusal test; Java translation of `SET P TO ADDRESS OF FA`, XML GENERATE, GLOBAL file and cursor under both unguaranteed; Java `CobolFile.hostfd` visibility; the options_dump counts; `docs/contents` and `manual_pages` for new page-name HRERRHRERR2B (named in options.rs comment).

- 2026-12-28 09:43 pm: paused by the user; box stopped; patches as last renewed in C:/Users/lhttjdr/.cobaltite/patches/.

## Result

Code first, written in `C:/Users/lhttjdr/.cobaltite/patches/T0707.patch` on main `cee675998`; not compiled, not committed. State blocked: needs EC2. Details, expected test commands and hashes rows are in the log above.

## Review

- 2026-12-28 05:20 reviewer (read only, nothing compiled; EC2 off): **RETURNED**.

1. Native does not compile: `crates/cobaltite-native/src/undefined.rs:15-63` puts `pub(crate) fn opened`, `clear`, `closed_file`, `defines`, `check_read`, `mark_accepted` and `has_read` inside `struct Undefined`; the struct's closing brace and `impl Undefined {` were removed. Restore `}` after line 24 and wrap the methods in `impl Undefined { ... }`; the workspace cannot parse this file.
2. Closed hostfd files do not keep status 48/47 for FROM/FDCLEAR statements. `hostfd.rs:311-342` excludes only the `Operation::Write`/`Rewrite` itself; `crates/cobaltite-ir/src/files.rs:1430-1437` lowers `WRITE ... FROM`/`REWRITE ... FROM` to `Operation::Move` before it (`statements.rs:1020`), and `files.rs:1518-1537` (FDCLEAR) adds `Operation::Fill` after it. The runtime check (`cobaltite-interp/src/files.rs:716-722` called from `lib.rs:1656`; Java `undefined.rs:54-72`; LLVM `emit/undefined.rs:69-71`) sees the Move/Fill target in closed F and raises UFI039 instead of status 48. Scenario: `$SET HOSTFD`, F closed, `WRITE FR FROM W` or `REWRITE FR FROM W` stops with `UFI039 ... F is not open` before the WRITE; with `$SET FDCLEAR`, even plain closed `WRITE FR` stops at the generated Fill. The test named in the Result covers only `WRITE FR` without FROM/FDCLEAR.
3. ADDRESS OF in a condition is neither refused nor checked: `hostfd.rs:424-437` refuses only `Operation::Point { at: Address::Of/In }`, while `Condition::Addresses` is created by `pointers.rs:486-489`, and `condition_files` (`hostfd.rs:376-387`) handles only six variants (also omits `Condition::Same` and `InstanceOf`). Scenario: `$SET HOSTFD`, F closed, `IF ADDRESS OF FA = P DISPLAY 'x' END-IF` lowers and prints `x`, with no UFI039 and no lowering refusal. Same hole in interp `files.rs:736-742`, Java `texts.rs:866-867`/`undefined.rs:78-84`, LLVM `emit/undefined.rs:195-204`.
4. `GOBACK GIVING`/`EXIT PROGRAM GIVING` is not in `end_files`: `hostfd.rs:347-372` leaves `End::Leave` empty, `crates/cobaltite-ir/src/undefined.rs:371-375` (`end_sent`) handles only commands, and `end_forgotten` gives an empty list for Leave. Scenario: a subprogram with `$SET HOSTFD`, F closed and `GOBACK GIVING FB` returns FB without UFI039 (and no UFI040 when unfilled), in run, compiled and Java. Also `UNSTRING` `DELIMITER IN`/`COUNT IN`: `hostfd.rs:439-449` checks only `into.to`, and `crates/cobaltite-ir/src/undefined.rs:563` forgets only `x.to`, not `x.delimiter`/`x.count`. Scenario: `OPEN F`, `UNSTRING W DELIMITED BY ',' INTO A COUNT IN FB` with FB in F's record area and A outside lowering accepts; after UNSTRING fills FB its Opened mark remains, so later `DISPLAY FB` falsely refuses UFI040.
5. Native loses UFI040 marks across programs by file name: `crates/cobaltite-native/src/programs.rs:161-184` calls `closed_file(&name)` on CANCEL/EXIT PROGRAM, and `native/src/undefined.rs:36-38` -> `crates/cobaltite-runtime/src/undefined.rs:85-86` removes every `Opened(file)` mark in the run, not just that file's range. Scenario: T has hostfd file F open and unfilled; T calls/CANCELs U which has any hostfd file also named F (even never opened); closing U clears T's mark, and native then uses unfilled F without UFI040 while interp (`files.rs:814-824`, by range) and Java (`data.rs:880-884`, by area) refuse.
6. Runtime accepted mode for CICS/DLI area operands misses the UFI039 warning: `hostfd.rs:369` uses `unknown::end_places`, whose CICS/DLI `command_uses` (`crates/cobaltite-ir/src/undefined.rs:380-430`) uses `inside` only, not the area place. With both points `unguaranteed`, `EXEC CICS RETURN COMMAREA(FA)` and DLI `INTO(FA)` pass lowering but `end_files` does not record UFI039 in interp, LLVM or Java. Default/partial levels still refuse at lowering.
7. Required tests are missing: `crates/cobaltite-interp/tests/mf_hostfd/cases.rs` tests only `FILE STATUS` among the SELECT/FD branches (`hostfd.rs:526-543` leaves RELATIVE KEY, RECORD DEPENDING ON, ASSIGN item and LINAGE untested); there is no SORT-file exclusion test (`hostfd.rs:36-38`), no runtime `NOHOSTFD` test, no accepted-both screen/CICS/DLI/INVOKE test, and the compile fixtures (`apps/cobaltite-cli/tests/compile.rs:231-241`) do not cover the new native INITIALIZE/FILLER Fill branch, EXTERNAL or SAME RECORD AREA. Each refusal branch needs a test at its place.
8. Docs/inventory out of date: `docs/unspecified-inventory.tsv:702-703` has no `:line` in the site column (`crates/cobaltite-interp/src/files.rs:708` and `crates/cobaltite-runtime/src/undefined.rs:148` are the decide sites); `docs/unspecified-behaviour.md:1359-1362`, `docs/zh/unspecified-behaviour.md:1358-1361` and `docs/ja/unspecified-behaviour.md:1359-1362` still say 697 rows, 629 unknown and 208 added (after the two new rows the file has 700 data rows and 632 unknown; update the totals). The three-language guide, option-effects, compatibility README, options counts and CJK spacing otherwise match; no vendor comparison was added.

- Doubts:
  - `refuse_select_items` only matches direct `Expression::Item` for LINAGE (`hostfd.rs:537-542`); `LINAGE IS FB + 1` with FB in a hostfd area is not refused at lowering.
  - `hashes.tsv` rows and `Unspecified.java` are not in the patch; the log notes both as EC2 steps before commit (expected).

- 2026-12-28 06:15 runtime-engineer: review return (8 points) fixed, NOT COMPILED: the box is stopped (box.sh status stopped; ssh to 35.79.226.2 timed out; same as T0693 at 05:54), so no cargo command ran and no commit was made. Patch T0707.patch renewed (78 files, 3975 lines, on main cee675998), also uncommitted in the worktree. progress 70.
  1. native/undefined.rs: struct Undefined closed before the new methods, `impl Undefined {` added; opened stores the range of each file index (so point 5 clears that range, not by name).
  2. WRITE/REWRITE FROM implicit Move and FDCLEAR implicit Fill: new Program.hostfd_implicit (position and file of each Write/Rewrite), hostfd::operation_files(program, operation, position) adds that file to `own` for Move/Fill; callers in interp/LLVM/Java pass the position. Tests: WRITE FR FROM W and FDCLEAR on a closed file -> status 48.
  3. Condition::Addresses/Same/InstanceOf added to hostfd::condition_files; ADDRESS OF/address in Condition::Addresses refused at lowering unless both points unguaranteed (recursive in Not/And/Or/Observed).
  4. End::Leave { given } added to end_files and undefined::end_uses, checked in interp/LLVM/Java end handling; UNSTRING DELIMITER IN/COUNT IN added to lowering refusal and undefined::forgotten. Tests: GOBACK GIVING FB closed (UFI039) and open unfilled (UFI040); UNSTRING delimiter/count.
  5. native closed_file(file index) clears the range stored at open; programs::close_files passes the index (another program's same-named file no longer clears T's mark).
  6. end_files CICS/DLI/INVOKE now uses special_end_places (areas themselves, names, numbers), so accepted-both area operands get UFI039 notices.
  7. Tests added to cases.rs: items_of_select_and_fd_hrcdrhcdir8s (RELATIVE KEY, RECORD DEPENDING ON, ASSIGN item, compound LINAGE IS FB + 1), sort_file_is_not_affected_hrcdrhcdir8s, nohostfd_runtime_hrcdrhcdir8s, accepted-both screen/CICS/DLI/INVOKE checks, WRITE FROM/FDCLEAR closed, UNSTRING delimiter/count, GOBACK GIVING; compile fixtures hostfd-initialize-mf (INITIALIZE/FILLER), hostfd-same-area-mf, hostfd-external-mf and compile.rs list.
  8. docs/unspecified-inventory.tsv: UFI039 :708 and UFI040 :148 added; docs/unspecified-behaviour.md en/zh/ja totals 700 rows, 632 unknown, 211 added by the area tasks.
  - duplicated check: nothing compiled; first EC2 step still `cargo check --locked --workspace --tests`; same test list as the log above plus the new fixtures.

- 2026-12-28 11:32 runtime-engineer: EC2 check at 09:29 on the box (tree f8020c8): cobaltite-ir 3 compile errors (Operand not imported; Option::for_each; &mut l on RefMut) and interp/java errors (lifetime 'a shadowed/required in check_hostfd_*; quoted_text takes &str; Vec<Cow> extend) fixed: hostfd public functions now return owned (FileId, String); Java quoted_text with &str; Cow::Borrowed; then the box was stopped at 10:09/11:10 before the rerun. Patch T0707.patch renewed (78 files). No commit; nothing since compiled; needs EC2. Also changed LINAGE test to `LINAGE IS FB LINES` (the grammar takes dataName or integer, not an expression; refuse_select_items still uses expression_uses).

### Batch 290 (2026-12-28 23:05, runtime-engineer)

- Commits on `batch290`: 5c7839e27 (GLOBAL fields and condition-names, carry rule of MOVE, fixtures, PCW list 98 to 89), 8911ba963 (review return, 4 points).
- 8911ba963: `forgetting_uses` checks what Outside, CANCEL, SORT of a table, SET UP/DOWN BY, FREE and ALLOCATE read; LENGTH OF and FUNCTION LENGTH of a GLOBAL field of fixed length are allowed in an inner program; tests for a second 01, REDEFINES and two levels; compiled fixture hostfd-environment-mf; docs example CANCEL instead of STRING. Java refuses SORT of a table and the environment statements before the marks are looked for (the translator panicked there).
- Tests on the pool (adc9d1399 + this change): interp mf_hostfd 10/10, options 38/38; java mf_hostfd 11/11, files_and_calls 23/23; cobaltite-ir 4/4; manual_pages 3/3; cli compile 34/34; no warnings in the workspace.
- 36c34e871 (23:20): SET of pointers, object references and ENTRY checks what it reads; ACCEPT FROM ARGUMENT-VALUE which fails keeps the marks; cases for ALLOCATE and FREE. Defect found by them: after ALLOCATE RETURNING FP, `run` still took FP as unfilled (Java did not); fixed. Pool: 1810 passed, 0 failed (whole cobaltite-interp and cobaltite-ir, java pointers and objects, manual_pages, cli compile); java mf_hostfd 13/13, files_and_calls 23/23; no warnings.
- Open: none.
