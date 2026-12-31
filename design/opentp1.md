# Hitachi OpenTP1

## Purpose and limits

A program that calls OpenTP1 (`CALL 'CBLDCRPC' USING ...`) runs without an OpenTP1 system: the description of the input says what is around the process, and the run does what the pages of the calls state.

- The page of each call is the specification: OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編 3000-3-D55-A0 (`PCBL…`). Rules of transactions and locks are in the guide 3000-3-D51-A0 (`PROG…`), operands of the system definition in 3000-3-D52 (`DEFI…`), the commands in 3000-3-D53 (`OPER…`), MCF on TCP/IP in 3000-3-D70-50 (`TCPI…`).
- Every program and request code of the manual is in a list, executed or refused with its page. Nothing is unknown to the run.
- `cobaltite run` executes the whole interface. A compiled program executes the single-process base (S1): a description with no `requests`, no service program of RPC or XATMI, no MCF table and no DAM or TAM file. A description outside S1 is refused before a compiled program starts, whole (`OPENTP1_NOT_YET`), and a program translated to Java does not start with `[opentp1]` in its description.
- Without `[opentp1]` a call of these names is a call as any other. A program which `[[calls]]` of the description answers is not one of OpenTP1.
- Users read [the guide](../docs/using/input/README.md#opentp1) and [the points](../docs/unspecified-behaviour.md) `UTP001` to `UTP034`.
- Cases: [cases/opentp1.tsv](cases/opentp1.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-description/src/opentp1.rs` | `OpenTp1` (the description), `PROGRAMS` and `REQUESTS` (every program and request code), `execute`, `Session` (one process), `Occupied`, RPC, `CBLDCTRN`, locks, message log, user journal |
| `…/opentp1/data.rs` | `CBLDCDAM` and `CBLDCTAM`: `FileServices` (description), `Files` (blocks, records, locks, changes), `Change` (the commit of one file) |
| `…/opentp1/mcf.rs` | `CBLDCMCF` on TCP/IP: `Mcf` (description), `McfSession`, `Serving` |
| `…/opentp1/tx.rs` | `TXBEGIN` and the other calls of TX |
| `…/opentp1/xatmi.rs` | `TPCALL`, `TPSVCSTART`, `TPRETURN`, and the services of XATMI |
| `crates/cobaltite-interp/src/opentp1.rs` | What needs the machine: processes (`Server`), executing service programs, the checks before the run, the end of the run |
| a new module `opentp1.rs` in the folder of `crates/cobaltite-llvm/src/emit/mq.rs` | The CALL hook of a compiled program (`cbl_opentp1_call_kind`, `cbl_opentp1_call`, `cbl_opentp1_refused_call`) and the refused-program metadata `Meta::opentp1_refused`; a new module `described_args.rs` beside it builds the argument arrays for MQ and OpenTP1 alike |
| a new module `opentp1.rs` beside `crates/cobaltite-native/src/mq.rs` | The runtime side: `cbl_opentp1_call_kind`, `cbl_opentp1_call`, `cbl_opentp1_refused_call`, the checks before the start (`prepare_opentp1_refused`, `prepare_opentp1`) and at the end (`opentp1_ends`); a new module `args.rs` beside it holds `Argument` and `Args`, shared with MQ |
| `crates/cobaltite-interp/src/files.rs` | OPEN of a file which another process of the run has open, or which is a DAM file or TAM table |
| `crates/cobaltite-rules/unspecified/opentp1.toml` | The points `UTP…` |
| `crates/cobaltite-native/src/described.rs`, `crates/cobaltite-java/src/CobolDescription.java` | The refusal of `[opentp1]`: compiled for a description outside S1 (`opentp1::is_single_process`), Java for every `[opentp1]` |

`cobaltite-description` does not know the machine. `execute` reads and sets the arguments through the trait `Arguments` and gives a `Next`; what needs a program to be executed is done by the interpreter, which then ends the call (`answered`, `xatmi::answered`, `main_loop_ended`).

## Compiled programs: the single-process base (S1)

A compiled program executes OpenTP1 with the same `cobaltite_description::opentp1::execute` as `cobaltite run`. Nothing of a call is decided again: `Around`, `Session`, `Files` and the `Arguments` trait are those of the interpreter; the compiled side supplies storage, policy, description, log and the end hook. The compiler never reads the description: every choice below is made in the runtime of a compiled program from `COBALTITE_INPUT`.

### Which descriptions a compiled program executes (D2)

`OpenTp1::is_single_process(&self) -> bool` in `crates/cobaltite-description/src/opentp1.rs` is the one predicate:

    self.requests.is_none()
        && self.services.iter().all(|s| !matches!(s.answer, Answer::Program(_)))
        && self.xatmi.services.iter().all(|s| !matches!(s.answer, xatmi::Answer::Program(_)))
        && self.mcf == mcf::Mcf::default()
        && self.files.is_empty()

- It is false for `requests = []` (`Some(vec![])`), for a service of RPC or XATMI whose `answer` is a `Program`, for any MCF key (`mcf-applications`, `mcf-terminals`, `mcf-messages` with `Some(…)` also `Some([])`, `mcf-events = []` which sets `no_events`), and for one `[[opentp1.dam]]` or `[[opentp1.tam]]` entry.
- It is true for no `dam`/`tam` keys and for `dam = []`/`tam = []` (`FileServices::is_empty`), for `xatmi.records`, `atomic-update`, `jnl-max-datasize`, `trn-expiration-time`, for file options with no file (`dam-update-block`, …), and for services or XATMI services answered by `answer`, `answer-hex`, `status` or an outcome (not a program). Those descriptions touch no host file and start no service-program process; `execute` gives the same statuses and refusals as `run` for CBLDCDAM, CBLDCTAM and CBLDCMCF calls (`data.rs:1024-1032`, `mcf.rs:563-596`).
- The predicate is asked in two places: `prepare_opentp1_refused` (below), which runs the pre-run checks only for a single-process description; and `make_parameters` (`described.rs`), which refuses the whole description with `OPENTP1_NOT_YET` when `[opentp1]` is there and the predicate is false. The compiler never asks it.

The refusal, at the place where the compiled refusal stands today (`make_parameters`, before `given::texts_in_ebcdic`), exit 3, no output, nothing executed:

    not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do not execute yet; nothing was executed

The constant stays `OPENTP1_NOT_YET`; the prefix `not supported: [opentp1] in the description of a compiled program` is unchanged. A non-S1 description does not run the S1 checks first: its EBCDIC or literal-refused-CALL cases still give this refusal.

### State of a compiled program

`Ctx` (`crates/cobaltite-native/src/lib.rs`) gets two fields with `Default`: `opentp1: opentp1::Session` and `opentp1_files: opentp1::data::Files`. They are taken out with `mem::take` around `execute` and put back as the interpreter does (`interp/opentp1.rs:57-78`): `log` is a local `Vec<u8>`, `files` a local `Files`, `policy` a clone of `ctx.policy()` (the running program, from `Ctx::running()` = `stacks.last().program`, the counter of the interpreter's `current.program`), `opentp1` a clone of the description's section. `Around` gets `has_sql: !ctx.meta.sql.is_empty()` (one entry per `Operation::Sql` at `emit/sql.rs:81`, pushed for every operation at `emit.rs:2730`), `atomic_update: o.atomic_update` (S1 has no service-group process, so never `session.is_server()`), `in_subprogram: false` (S1 serves no program), `now: ctx.time_now().ok()`.

There is no `Server`, no `swap_world`, no service-context check (`stops_service`, `after_tpreturn`, `of_service_data`), and no server list in S1.

### Before the run of a compiled program

In `cbl_parameters` (`crates/cobaltite-native/src/described.rs`), in this order:

1. `prepare_cics`, `prepare_dli` (unchanged).
2. `prepare_mq_refused`: split out of today's `prepare_mq`. If the description has `[mq]`, the first entry of `meta.mq_refused` whose name `calls` does not answer (trim, ASCII case-insensitive) fails at its position index (`ctx.fail_at(Some(position), &text)`).
3. `prepare_opentp1_refused`: if the description has `[opentp1]` and `o.is_single_process()`:
   - if `meta.programs[0].ebcdic`, fail at the default position (`ctx.fail_at(None, …)`, which prints `places[0]:0:0` as `run` prints `source:0:0`) with the EBCDIC text of `interp/opentp1.rs:592`: `not supported: [opentp1] in a run unit whose data are EBCDIC (CHARSET"EBCDIC"): the run reads and sets the request and status codes of OpenTP1 (3000-3-D55-A0 PCBL0027) as characters of ASCII only; nothing was executed`;
   - then the first entry of `meta.opentp1_refused` whose name `calls` does not answer fails at its stored position index with its stored text (`refused_program`). Entries are in program and block order, as `refused_call` walks them.
   - If the description is not single-process, neither check runs (step 7 gives the D2 refusal).
4. `prepare_opentp1`: only if `[opentp1]` is present and `o.is_single_process()`: `data::Files::new(&o)`; on `Err` `ctx.not_given(&text)` (input error, no position, exit 3). For a description not single-process no `[[opentp1.dam]]`/`[[opentp1.tam]]` path is canonicalized, opened or read here; step 7 gives the D2 refusal even if a file named there is missing or unreadable. For an S1 description there are no files and `new` does no I/O; the step keeps the order of `run` and is where S2 hooks in.
5. `prepare_mq_open`: the rest of today's `prepare_mq` (open the client, or `not_given(NEEDS_FEATURE)`/the error).
6. `first_needs_cics` (unchanged).
7. `make_parameters`: if `[opentp1]` is present and `!o.is_single_process()`, `ctx.not_given(OPENTP1_NOT_YET)` (the text above). Then `given::texts_in_ebcdic`, `arguments_in`, … unchanged. For an S1 description the D2 test is false and the method continues as today.

This is the order of `run` (`interp/lib.rs:336-352`, `interp/described.rs:271-274`): mq refused, opentp1 refused (EBCDIC, then literals), `Files::new`, mq client open, `texts_in_ebcdic`. For a non-S1 description, which `run` executes, the order of today's compiled refusal is kept: mq refused, mq open, D2 refusal, then `texts_in_ebcdic`.

### One CALL in a compiled program

`Gen::opentp1_call` (the new module `opentp1.rs` of `emit`) is called from `Gen::described` (`emit.rs:3947-3961`) after `oracle_call` and before `mq_call`, the order of `Machine::call` (`interp/lib.rs:1255-1258`). `Meta` gets `opentp1_refused: Vec<(u32, String, String)>` with `#[serde(default)]`, filled by `Gen::opentp1_refused` (called beside `mq_refused` at `emit.rs:815`): for each `End::Call { program: Operand::Text(name), .. }` of a program which is not found by `can_find` (`By::Call`, with `second_name(letters)`, `dynamic = !calls_statically`) and for which `opentp1::refused_program(name)` is `Some`, push the position index of `b.end_position` (the CALL's position, as `refused_call` returns `b.end_position`), the name and the text. `Meta::VERSION` goes 55 to 56; an older program stops at `cbl_start` (`lib.rs:249-250`: `the program was compiled for version 55 of the runtime, which is 56`).

The generated code calls `cbl_opentp1_call_kind(ctx, name, len) -> i32`, whose cases are those of `Machine::call_opentp1` in its order:

- `0`: no `[opentp1]`; or `opentp1::program(name)` is `None`; or `calls` of the description answers the name (trim, ASCII case-insensitive). The CALL is not one of OpenTP1 and goes on as today (`mq_call`, `cbl_described`, `cbl_no_program`).
- `2`: `calls` does not answer and `opentp1::refused_program(name)` is `Some`. The code calls `cbl_opentp1_refused_call(ctx, name, len)`, which recomputes the name and fails with that text at the CALL's position, before `returning_from` and `eib_outside`, as the interpreter checks `refused_program` before both (`interp/opentp1.rs:53-57`). Only a CALL by an item or a pointer reaches this; a literal CALL was refused before the run.
- `1`: the program is `InPart` or `Executed`. The code emits `self.returning_from` (UCA040 of the caller) and `self.eib_outside(false, name, length, false, arguments)`, as `mq_call` does, then `cbl_opentp1_call(ctx, caller, name, len, ptrs, lens, sizes, kinds, names, count, omitted, args, arg_count)` and branches to `then`. The argument arrays are emitted by one helper `Gen::call_arguments` (new `emit/described_args.rs`), used by `mq_call` and `opentp1_call` alike: an array of `max(count, 1)` for `ptr`, `i64` length, `i64` size, `i32` kind and `i32` name text; a null pointer, length 0 and size 0 for `Passing::Omitted`; `omitted` has bit `i` for the `i`th omitted argument (`cobaltite_native::args::OMITTED`, 1). `literal` names which are not `opentp1::program` emit no hook.

`cbl_opentp1_call` (the new module `opentp1.rs` of `cobaltite-native`) builds `Vec<Argument>` and `Args` from the new shared module `args.rs` (the code of today's `native/mq.rs:78-262`, used by `mq.rs` and `opentp1.rs`; `long`/`set_long` keep their MQLONG wording and OpenTP1 does not call them). It takes `session`/`files` out of `Ctx`, calls `opentp1::execute` with `Around`, puts them back, writes `log` to `ctx.errors` even when `execute` returned `Err` (a write error fails with that error's text), then:

- `Err(text)`: `ctx.fail(&text)`; `ctx.position` is the position set by `cbl_at` before the block end, which is the `end_position` of the CALL, as the interpreter's `p.at(id, &block.end_position)` (`interp/lib.rs:765`).
- `Ok(Next::Done)`: return to `then`; `RETURN-CODE` is unchanged and `has_given_back` is not set (S1 serves nothing).
- `Ok(Next::Service(_) | Next::Xatmi(..) | Next::MainLoop(_) | Next::McfMainLoop(_))`: no S1 description can produce them (`Answer::Program`, `xatmi::Answer::Program`, `requests` and `mcf-messages` are all outside the predicate). The code does not panic or `unreachable!`: it calls `ctx.fail` with `internal error: an [opentp1] description which compiled programs execute reached a service program or a main loop; nothing of the call was executed`.

The log lines of `CBLDCLOG('PRINT   ')` and `CBLDCJNL('UJPUT   ')` are appended to `log` by the shared code and written to stderr in one `write_all` after the call, so their bytes and their place among other messages and `DISPLAY UPON SYSERR` are those of `run`.

### `SET ... TO ENTRY` and `ADDRESS OF PROGRAM`

No compiled code is added for these. `crates/cobaltite-description/src/services.rs` already lists all 40 programs of OpenTP1 as routines of the run-time system for `RETURNING`/`UCA040`, `SET TO ENTRY` (`no_call`) and `ADDRESS OF PROGRAM` (`no_address`), for `run`, compiled programs and Java alike (`native/src/pointers.rs:297,328`). With an S1 `[opentp1]` description a pointer to `CBLDCRPC` does not call it and a CALL of the pointer stops as `run` does, while a literal CALL of the name runs the program (OTP-122, PGA-161); without `[opentp1]` the behaviour is as today.

### The end of a compiled program

In `cbl_stop` (`native/lib.rs:632-678`), after `dli_ends` and `cics_ends` and before `leave_screen`, call `ctx.opentp1_ends()`; on `Err(text)` `ctx.fail(&text)`. `Ctx::opentp1_ends` is the interpreter's (`interp/opentp1.rs:140-148`): with no own transaction, return; if `opentp1_files.changes(open) && !meta.sql.is_empty()`, an internal error (unreachable: `has_sql` refuses the first change in S1, and no files exist); else `opentp1_files.ended(&o, open, !opentp1.rolls_back())`. With empty files this writes nothing. A failed run does not call it (the interpreter's `finish` calls it only on `Ok`, `result.and_then`). No `Next` or log is produced at the end in S1.

### Positions and messages

`Ctx::fail` is split into `fail_at(&mut self, position: Option<u32>, text: &str) -> !`: `None` prints `places.first()` (with `from_here` if its relative flag is set) `:0:0`, `Some(i)` prints `meta.positions[i]` as today; both close files, print `{where}: {text}` unless `failed_for_runner` suppresses it, and exit 3. `fail` is `fail_at(Some(self.position), …)`. So pre-run EBCDIC uses `None` (`file:0:0`), pre-run literal refusals use the CALL's stored position, and runtime refusals use `ctx.position` = the CALL's `end_position` (`cbl_at` before the block end, `emit.rs:1033-1035`). Exit status and the program's stderr messages match `run`; the line `What the program does may depend on rules which are only assumed: …` which `cobaltite run` always prints (`run.rs:325`) and a compiled program does not is left out of the comparison, as `mq_mode.rs` does, while `file:line:column` stays compared. `run`'s `Failure::Program` with `Position::default()` prints `file:0:0` (`run.rs:64,71-73`, `interp/lib.rs:85`), and `Failure::Input` prints the text alone with exit 3, as `not_given` does. An error of reading the description (`Description::read`, `OpenTp1::read`) before the run ends with exit 2 on both sides (`wrong` in `described.rs`; `description()` in `run.rs:565-569`), with the message alone; EBCDIC after reading is exit 3 (OTP-109).

### Tests

The rows OTP-107 to OTP-126 and PGA-161 name these tests in their `test` cell; a row whose test is the compiled one has `compiled` `yes`.

- `apps/cobaltite-cli/tests/opentp1.rs`: helpers `run_both`, `run_both_with`, `run_both_programs` and `run_both_source` compile with `native::options()` and run the binary with `COBALTITE_INPUT` like `mq_mode.rs`; they compare exit status and stdout exactly, and the program's stderr messages after dropping lines starting with `What the program does may depend on rules which are only assumed` (printed by `cobaltite run`, not by the compiled program; `mq_mode.rs:246`) and replacing the folder prefix, keeping `file:line:column`.
- `compiled_opentp1_refuses_before_the_run_pcbl0027_pcbl0036_pcbl0166`: non-S1 descriptions (OTP-107), EBCDIC with the `file:0:0` position and before a literal refused CALL (OTP-109), literal CALL of every refused program with its page, text and CALL position (OTP-110), description errors (OTP-121); and `compiled_opentp1_call_by_item_and_without_opentp1_pcbl0125_pcbl0114_pcbl0036` for OTP-111 and OTP-112.
- `chain_with_opentp1_is_refused_before_the_run_hrlhlhpdf806_pcbl0124`: a CHAIN in any program of the run, `run` and compiled, after the refused literal CALLs (OTP-126; [CHAIN](calls.md)); `hitachi_programs_with_opentp1_refuse_its_calls_pcbl0124`: HIT-362 of `cases/hitachi.tsv`.
- `compiled_opentp1_pre_run_order_mq_pcbl0027`: `[mq]` + `[opentp1]` in each of the orders of "Before the run of a compiled program" (OTP-113), including a description with both an mq refusal and an opentp1 EBCDIC refusal, a non-S1 description with `[mq]`, and a non-S1 description with `[[opentp1.dam]]`/`[[opentp1.tam]]` whose file is missing or unreadable: it must give the D2 refusal, not a file error and without reading the file.
- `compiled_opentp1_matches_run_pcbl0114_pcbl0124_pcbl0034_pcbl0139_pcbl0069_pcbl0073_pcbl0063`: the single-process procedures of `rpc_and_complete…`, `transactions_and_locks…`, `message_log…`, `user_journal…`, `chained_rpc…`, `transactions_which_only_roll_back…`, `refused_at_the_call…` and `points_no_page_settles…` run both ways: outputs, stderr lines, statuses, exit codes and the CALL's position are equal (OTP-114, OTP-120, and the flipped rows OTP-003-005, 008-024, 039-041).
- `compiled_opentp1_xatmi_tx_matches_run_pcbl0168_pcbl0179_pcbl0182_pcbl0183`: `tx_calls…`, described `tpcall_answered…`, TXOPEN without the attribute without files, TPTRAN/TPNOTRAN on described services, `has_sql` refusal (OTP-087, OTP-084, OTP-085, OTP-117, OTP-125 and flipped rows).
- `compiled_opentp1_no_file_calls_match_run_pcbl0039_pcbl0132_pcbl0077_pcbl0081_pcbl0129`: missing `dam`/`tam`/`mcf-messages`/`requests` refusals and `dam = []`/`tam = []`/CBLDCMCF OPEN/CLOSE statuses (OTP-118, OTP-119).
- `compiled_opentp1_policy_is_the_callers_utp001_utp005_utp024_utp025`: default and `--unspecified` levels on calls of UTP001, UTP005, UTP024 and UTP025 in the main program and in a subprogram of another file, with the project override of `levels_of_two_files`; compiled with the same options; warnings `reached`/`told` and refusals equal `run` (OTP-115, OTP-116).
- `apps/cobaltite-cli/tests/program_address.rs::a_routine_is_executed_for_a_call_of_its_name_pcbl0124` updated: compiled matches `run` with S1 `[opentp1]` for SET ENTRY and ADDRESS OF PROGRAM; Java still refuses (OTP-122).
- The existing `compiled_programs_refuse_opentp1_pcbl0124` keeps a non-S1 description refused and adds S1 parity (OTP-001, OTP-107).
- `crates/cobaltite-native/src/lib.rs::old_meta_version_is_refused`: the check of `cbl_start` (`lib.rs:249-250`) is `pub(crate) fn check_meta_version(version: u32) -> Result<(), String>`; the test asserts the number of `VERSION`, that `check_meta_version` of the number before gives `the program was compiled for version <that> of the runtime, which is <VERSION>`, and that it is `Ok` for `VERSION` (row OTP-124 is `ok` with `compiled yes`).


## Data and states

### The process, `Session`

A run is one process. What its main program is follows from the description:

| Description | The run is | Its main loop |
| --- | --- | --- |
| Neither `requests` nor `mcf-messages` | A SUP, or a client | refused |
| `requests` | The process of an SPP | `CBLDCRSV('MAINLOOP')` executes the service programs of the requests |
| `mcf-messages` | The process of an MHP | `CBLDCMCF('MAINLOOP')` executes the service programs of the messages |

`requests` and `mcf-messages` together are refused, as one process is an SPP or an MHP (PCBL0029, PCBL0081).

| State | Set by | Then |
| --- | --- | --- |
| `NotOpened` | Start | Calls whose page has a status code for it give that; the others are UTP001 |
| `NotOpened`, but `open_called` | `CBLDCRPC('OPEN    ')` which failed | It was called: OPEN gives 00302, CLOSE 00000, everything else is UTP001 |
| `Opened` | OPEN with 00000 | |
| `Closed` | CLOSE with 00000 | Every call is UTP002, whatever its request code |

`main_loop`, `completed` (COMPLETE), `tx.used` and `trn_used` (TX and `CBLDCTRN` exclude each other) are set once and stay.

### Service groups

Each service group with a program is one more process, a `Server`: a `Machine` of its own, with its own storage, `EXTERNAL` records and files (PCBL0114 (9)). It is made at the first call and kept to the end of the run, so that storage stays from one service to the next (PCBL0030). Its main program is not executed, and a message says so. The DAM files and TAM tables are one for all processes.

There is one process for a group (`parallel_count` is 1 where nothing sets it, DEFI0133). `Occupied` says what keeps it:

- `chain`: a chained RPC (C = 4), until a synchronous CALL (C = 0) or the end of the transaction (PROG0043);
- `held`: a transaction, until it ends (PROG0062): after RPC without an answer, after a service with more than one branch of its own, or after a service that used DAM or TAM where its client is not known to be linked with it (PROG0063; `all-linked` says that it is).

A CALL which would need a second process is refused before the service is executed.

### Transactions

A transaction has a number of the run, `transaction`; each branch has a `branch_id`. `branch` says that this process is not the root.

- `CBLDCTRN` and TX share these fields, so that RPC, locks and files join a transaction of either.
- A service joins the transaction of its client unless 32 is added to data name C, or its group has `atomic-update = false`. While it is executed, the locks of the transaction are moved to its session, and back afterwards. The locks of a client which it does not join are `foreign`: it contends with them.
- `rollback_only` is set by the status codes of `ROLLS_BACK` (PCBL0114 (8)), by U-ROLL or TXROLLBACK of a branch, and by failures of XATMI. The commit of the root then gives 00902 or TX-ROLLBACK.
- `rollback_only` is what the branch itself did or was told: TXINFORM shows it. `others_roll_back` says that another branch made the transaction only roll back, which no page tells this one: `serve` sets it for a branch that begins later, `served` for one between that branch and the root. TXINFORM then is `UTP033`. The next CALL of a chained RPC is the same branch and keeps both.
- `is_mhp` says that a call comes from an MHP: from its service program, or from the main program of a run with `mcf-messages`. Of TX and TPCALL nothing is executed there. Each gives its status for a wrong context, but TXOPEN (`UTP025`) and TXBEGIN outside a transaction (`UTP032`). Where a level accepts `UTP032`, `in_mhp` has the transaction which TXBEGIN began, and the calls of TX in it are those of an SPP.
- `under_mhp` says whether the service program of an SPP is executed for the service program of an MHP, called by it or by another SPP below it: `called_by` sets it at each service. A main program of an MHP does not count, which can begin a transaction itself (PROG0112). There BEGIN, U-ROLL, TXBEGIN and TXROLLBACK are refused where they would do something (`UTP034`); a call which has a status in every SPP gives it.
- An MHP is the root of a transaction of its own for each message (`serve_mhp`; PROG0112).

### DAM files and TAM tables

A DAM file is a file of the host with its blocks one after another. A TAM table is one with its records one after another.

| `Files` has | Meaning |
| --- | --- |
| `blocks` | How many blocks each DAM file has. The blocks themselves stay on the disk |
| `tables` | The committed records of each TAM table, in the order of the file, with an index by key |
| `changed_blocks`, `changed_records` | What transactions changed and did not commit, with the owner. `None` is a deleted record |
| `locks` | By file, block, table or record: owners, and whether for update |
| `done`, `counts` | What an owner did last with a block (tables 4-1 and 4-3 of PROG0143 and PROG0147), and how many blocks count against `dam_update_block` |
| `opened` | Descriptors, with the transaction which opened a recoverable file |

To whom a lock belongs (`Owner`):

| Owner | For |
| --- | --- |
| Process | DAM files which are not recoverable |
| Branch | Recoverable DAM files (PROG0146) |
| Transaction | TAM tables (PROG0155), and DAM files with `dam-transaction-access = "global"` |

### MCF

`McfSession` has the state of `CBLDCMCF('OPEN    ')` and `('CLOSE   ')`, the messages that wait for the commit (`outgoing`), the temporary memory of each logical terminal (`temps`), and `Serving` for the message that is executed now.

| `Serving` | Set by | Effect |
| --- | --- | --- |
| `received` | RECEIVE of the first segment | The calls that need a message are possible |
| `at_end` | 71001 was given | The next RECEIVE gives 72000 |
| `committed` | COMMIT or `ROLLBACK('RTN ')` | No RECEIVE in this service any more |
| `replied` | REPLY | A response application without it is rolled back at its end |
| `temp_before` | Start of the service | `ROLLBACK('RTN ')` brings it back |

## Steps

### Before the run

1. The description is read and checked as a whole (`OpenTp1::read`): names, values, groups with one `atomic-update`, requests for one group.
2. The files are looked at (`Files::new`): they are there, no two entries have one file, the sizes fit, no key is there twice.
3. `refused_call` looks at the programs: EBCDIC data; service programs that are missing, with which the run starts, or that have the wrong parameters; EXEC SQL, EXEC CICS, EXEC DLI and the communication module with a service in another process; a CALL by a literal of a program of which nothing is executed.

If a step fails, nothing is executed.

### One call (`execute`)

The order matters: each step refuses or gives a status before a later one changes something.

1. The first parameter, with room for request and status code: else UTP004, UTP005.
2. After CLOSE: UTP002.
3. `CBLDCDAM` and `CBLDCTAM` go to `data::execute`: their request code is in the second parameter.
4. A request code which is none gives the status code of the page for that (`wrong_code`).
5. A request code of the list that is refused stops the run, with its page.
6. The number of parameters: UTP004.
7. A call which only the main program can make, from a service program: UTP007.
8. OPEN was not called: the status code of the page, or UTP001.
9. The call itself, whose items are checked before anything is set.

The calls of X/Open have no request code; `xopen` makes the same checks by the number of their areas.

### A CALL of a service

1. `rpc_call` checks the items, finds the service in the description and decides whether it joins the transaction. An answer or status of the description ends the call there.
2. For a program, `serve_elsewhere` refuses the group of the run itself and a process that is kept (`Occupied::keeps_from`).
3. `swap_world` gives the machine of the group what the run has only once: input, output, description, terminal, the list of servers, the user files. Which files the waiting processes have open goes along, so that an OPEN sees them.
4. `Session::serve` sets the branch, moves the locks, and `serve` lays out the four data areas (PCBL0030): input, its length, answer, its length. The answer is not set; a read of it before the program sets it is UTP010.
5. The program is executed until it comes back. STOP RUN is UTP006. A failure inside ends the whole run with its own position, not with a status code for the client.
6. `Session::served` refuses a transaction left open (UTP011) and gives locks and `rollback_only` back to the client. The world is swapped back.
7. `answered` sets answer, length and status; `Occupied::after` notes what keeps the process.

### The end of a transaction (`end_transaction`, `Files::ended`)

1. With EXEC SQL in the run it is refused before (`sql_keeps`), and the first change of a file is refused already at its call (`can_be_committed`).
2. If it commits and is not `rollback_only`, `Files::commit` writes the files.
3. Changes, locks, counts and files opened in the transaction go, whether it was written or not.
4. Locks of `CBLDCLCK` and chained RPCs end; the service groups that were kept are free.
5. The chained calls (C-COMMIT, TX-CHAINED) begin the next transaction.

`Files::commit` changes all files or none (PCBL0140, PCBL0144):

1. For each file a `Change` is prepared: `Parts` (blocks, changed and added records, with the bytes that are there now), or `Whole` for a table from which records were deleted (the new content is written beside the file). Every file is opened for writing here. If one cannot be, nothing is changed.
2. All changes are applied. If one fails, those before it, and what it did itself, are taken back: old bytes, old length, old file.
3. Only then the records in memory change.
4. A commit which fails ends the run. The message says that nothing was written, or which file could not be taken back.

### The end of the run

A transaction which is open at the end is committed (PROG0060), or rolled back if it can only be that. If the run fails, nothing is written.

### A message of an MHP

1. `serve_mhp` begins the transaction, `start_service` notes application, message and temporary memory.
2. The program is executed without parameters (PCBL0031).
3. `end_service`: a response application without REPLY is rolled back (PROG0104). The messages of SEND and REPLY go to the messages of the run only with a commit. The temporary memory of a continuation query response is deleted if the MHP ends without REPLY or its transaction rolls back at the end.

## Decisions

- **The description instead of a system.** What only the system knows (attribute of the transaction, operands, services that are not programs of the run) is asked for in `[opentp1]`. Where the program needs it and it is not told, the call is refused and names the key. Defaults are only those the manual states (`dam_update_block` 8, `jnl_max_datasize` 32000, `parallel_count` 1).
- **A rule without a status code is a point `UTP…`.** The pages state rules without telling what happens if they are broken. No source may be measured for OpenTP1, so every level refuses. Three have a recorded choice: UTP018, the order of a hash table, as the order of the keys finds each record once (PROG0153), and UTP032 and UTP034, calls which one page forbids where another allows them and tells what they do: they are executed as in an SPP.
- **A process is a machine of its own, not a thread.** Services run one after another, since the client waits for them. So a lock that another process has can never become free while a call waits for it: a call that waits (WAIT, or a DAM or TAM access that waits) is refused, one that does not gets its status code.
- **DAM blocks stay on the disk, TAM records are in memory.** A TAM call searches by key and order; a DAM call names its block. No other reason is recorded.
- **The commit prepares every file first.** A read-only file is the common failure, and it is found before anything has changed. There is no journal: a run that is killed between two files leaves the first one changed.
- **RPC without an answer is executed at once.** The page does not tell when the service runs. The process stays kept until the transaction ends, as its client cannot know that it is free (PROG0062).
- **The message log and the user journal go to the messages of the run**, at once. No rollback takes a journal record back, and nothing that a run executes reads the journal file (PCBL0063).
- **A program that fails in a service ends the run**, not with 00311 or 00317 for the client: the failure is one of the interpreter or of the program, and the developer has to see it.

- **Compiled programs share `execute`; only the start, the storage and the end differ.** A rule of a call is never copied into `cobaltite-native`: the compiled hook supplies the description, storage through `Arguments`, the policy of the caller and the log, and calls `execute`. The S1 description predicate (`is_single_process`) is the only new gate; it refuses whole descriptions that need a service-program process, requests, MCF or host files before the start (D2), and it allows empty `dam = []`/`tam = []` because they touch no file and the shared code gives `run`'s statuses.
- **`Meta` carries the pre-run refusals of OpenTP1 as it does those of MQ.** Literal CALLs of refused programs are stored with their position and text (`opentp1_refused`) and filtered by `calls` at the start; `Meta::VERSION` is 56. `has_sql` for the TX refusal is `!meta.sql.is_empty()`, and the policy is the running program's (`Ctx::policy()`), not program 0's.
- **`Next` variants that need a service program cannot be reached by S1.** `Service`, `Xatmi`, `MainLoop` and `McfMainLoop` are produced only by descriptions the predicate refuses; the runtime fails with an internal error if one is reached instead of panicking.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| `[opentp1]` in a compiled program: description outside S1 (`requests`, service program of RPC/XATMI, MCF, `dam`/`tam` file) | Before the run (`make_parameters`) | "not supported" (new `OPENTP1_NOT_YET` text) |
| `[opentp1]` with a program translated to Java | Before the run | "not supported" |
| A single-process `[opentp1]` description in a run unit whose data are EBCDIC | Before the run (`prepare_opentp1_refused`), `file:0:0` | PCBL0027 |
| A literal CALL of a refused program in a compiled program | Before the run (`Meta::opentp1_refused`) | its page |
| A CALL by an item of a refused program in a compiled program | At the call (`cbl_opentp1_refused_call`) | its page |
| A `Next` needing a service program in a compiled program | At the call, only if a non-S1 description ever reached it | internal error |
| Mistakes in the description, files that do not fit | Reading, `Files::new` | input error |
| A program of which nothing is executed | Before the run by a literal, at the call by an identifier | its page |
| A refused request code | At the call | its page |
| Asynchronous RPC (C = 2), a group with a domain (256), more than 1 MB | `rpc_call` | "not supported" |
| A service that needs a second process of its group, or the group of the run itself | `serve_elsewhere` | "not supported" |
| End of a transaction, and a change that waits for one, with EXEC SQL in the run | `sql_keeps`, `can_be_committed` | "not supported" |
| `RETURNING` of a call | Before the call | UCA040 |
| A rule of a page without a status code | Where it is broken | `UTP001` to `UTP034` |
| SELECT of a DAM file or TAM table | OPEN | "not supported" |

At a refused call nothing of that call is done. What was done before it stays, but a transaction that is open then is not written.

## Known limits

- Compiled programs: the single-process base (S1) only. Descriptions with `requests`, a service program of RPC or XATMI, MCF or `dam`/`tam` files are refused before the start (`OPENTP1_NOT_YET`); service-group processes (S3a/S3b), MCF (S3b) and DAM/TAM host files (S2) are later. Translated programs (Java): not yet.
- Asynchronous RPC, conversational services, block access of DAM, IST, the timers and connections of MCF, protocols other than TCP/IP: not executed, listed in `PROGRAMS` and `REQUESTS`.
- Times are not observed: `TXSETTIMEOUT` keeps its value for `TXINFORM` only, and no lock times out.
- The level of a point is that of the program whose statement or call is executed: `current.program` in `run`, and `Ctx::policy()` (`stacks.last().program`) in a compiled program; for a CALL in a subprogram it is the subprogram's policy (row UNS-017 of [unspecified behaviour](unspecified-behaviour.md)).
- `ROLLBACK` of MCF with `RTRY` and `NRTN`: not executed, as the message would have to be scheduled again.

## To change something

- A request code that becomes executed: `REQUESTS`, the number of parameters in `execute`, the part itself, the list in the guide, and the test that drives every refused code.
- A new key of the description: `OpenTp1::read` or `FileServices::entry`, the guide in three languages, `the_description…`.
- A new state of a process: `Session`, and ask what `serve`, `served`, `end_transaction`, `mcf::commit`, `mcf::rollback` and `mcf::end_service` do with it. The last three end a transaction by themselves and do not go through `end_transaction`.
- A description feature which compiled programs execute: change `OpenTp1::is_single_process` and the checks named in "Compiled programs: the single-process base (S1)"; a call whose `execute` path needs a process, a file of the host or another service is not a compiler hook. The compiled test `compiled_opentp1_*` and the rows OTP-107 to OTP-125 move with it.
