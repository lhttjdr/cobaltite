---
id: T0952
title: Pipes - a pipe left open at the end of a run loses its point UFI020 without a word
short: 未关闭的管道丢失提示
state: merged
worktree: ../koopa-rs-t0876-keyed-side-file
branch: t0876-keyed-side-file
commits: [9cad2b306]
batch: 296
priority: high
owner: runtime-engineer
depends: [T0877]
claims: []
size: S
estimate_h: 1.5
progress: 100
---

## Brief

Found by the review of T0877. A file assigned to a pipe whose command ends with another status, and STOP RUN before CLOSE: `run` gives exit 0 and no message, at `refuse` and at `unguaranteed`; `close_all` (crates/cobaltite-interp/src/files.rs:843) never takes the refusal.

- The end of a run closes the pipe as CLOSE does: same point, message and exit status, in run, compiled and Java. Read the pages, examples included, for what the end of a run does with an open pipe.
- Rows for STOP RUN, GOBACK and an error at the end, in the main program and in a called one.
- docs/using says who is affected.

## Cases

STOP RUN and CANCEL execute an implicit CLOSE and no USE procedure (HRLHLHPDFC06, HRLHLHPDF805, Enterprise Developer 2.1), so UFI020 is reached there as at CLOSE. The table is PRT-022 to PRT-030 of design/cases/policy-at-run-time.tsv in the worktree.

## Log

- 2026-12-29 10:28 runtime-engineer: code, tests, docs (en, zh, ja) and design written, uncommitted in ../koopa-rs-t0876-keyed-side-file on d8d8c5a37. First run: 2 of 21 tests of policy_of_file failed: an implicit CLOSE was asked by the policy of the program which ended the run; now by that of the program whose OPEN started the command. The last form was never compiled or tested: runs stopped until about 11:40, batch 295.
- 2026-12-29 10:57 runtime-engineer: committed 9cad2b306 on d8d8c5a37. policy_of_file 21, file_cases 4, json 26, mf_pipes 22, runtime 215 + 7, rules all, Java micro_focus 144, opentp1 105, unit_test 17 passed; precheck against 6392beb6e ok.
- 2026-12-29 11:04 runtime-engineer: note of review 1: the refusal of every pipe left open is told, of the run and of its service groups (PRT-031); written in the worktree of T0876 on 9cad2b306, NOT TESTED, not committed (no machine). To run: -p cobaltite-cli --test opentp1 pipes_left_open, --test policy_of_file, precheck.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- until 2026-12-29 10:57 runtime-engineer; done beside T1052 and T0876, so its own minutes were not taken

## Result

- STOP RUN, the end of the run and CANCEL close a pipe as CLOSE does, without a USE procedure; UFI020 is told there in run, compiled, Java and the JSON document. The policy of the program whose OPEN started the command decides.
- Rows PRT-022 to PRT-030; guide in three languages with a tested example.

## Notes for others

- No test: a pipe left open by a program called with CICS LINK in a compiled program (`close_retired`).

## Review 1 (PASS)

By reading only; I compiled and ran nothing. **T0952: PASS. T1052: RETURN (one point, small).**

**T0952, 9cad2b306 on d8d8c5a37: PASS**
- Pages: HRLHLHPDFC06 (STOP RUN) and HRLHLHPDF805 (CANCEL) have an implicit CLOSE for each open file and no USE procedure. I read the Japanese pages of 11.0 and 10.0. So UFI020 is reached there as at CLOSE.
- The end of the run, CANCEL, an error and two failing pipes read the same in run, compiled and Java. The policy is that of the program whose OPEN started the command. The tests cover both at every level, and the JSON document is tested for `run`.
- The guide says who is affected, exit code 3 instead of the program's, the message and what to do. Its example is tested against all three languages.

Notes, not holding up:
1. `crates/cobaltite-interp/src/lib.rs`, `close_all(is_failed).and(close_servers(is_failed))`, and the loop in `close_servers`: if a pipe of the main program and one of an OpenTP1 service group both fail, or those of two groups, only the first refusal is told. Within one process both are (PRT-028). Exit code 3 is right. Pass on that something has already failed, as `close_retired(result)` does.
2. No test for a pipe left open in a service group, nor for CICS LINK compiled (the author names the second).

**T1052, fc7c09df9 and b1d38d240 on 7a18c039d: RETURN**

The choice "call from the main program of the MHP" is not supported, and a page was missed.
- Page: guide 3000-3-D51-A0, 3.7.1 (5), printed p. 213: "MHP でも，サービス関数の処理範囲以外（メイン関数の処理範囲）ならば，トランザクションの開始（dc_trn_begin 関数）を使えます", between dc_rpc_open and dc_mcf_mainloop, or between that and dc_rpc_close.
- So the ban in 2.3.1 ("MHP から … 呼び出せません") is meant for the service function. 3.7.1 gives the reason: the processing of a message is always a transaction of OpenTP1. That reason does not hold for the main program.
- Program: the main program of the MHP calls the SPP service before MAINLOOP, and the service calls `CBLDCTRN` `BEGIN` (the test's own case `in_main`). PCBL0139 allows it in an SPP. It ran at 7a18c039d and is refused now.
- `docs/evidence/README.md:174` lists PROG0114 among the pages which "say nothing of it". If that is the page with (5), the line is wrong; check the ID.
- Correction: in `called_by` (`crates/cobaltite-description/src/opentp1.rs:712`) set `under_mhp` only where the client executes a service program of the MHP (`mcf.is_serving()`) or is itself below one. Turn `in_main` into a case that runs, and correct OTP-105, the evidence and the design. In the guide and the point, in the three languages, say that it concerns the service program of the MHP.

**The other choice, an SPP called by such an SPP: the refusal can stay, the wording cannot.**
- Both sentences (2.3.1, 3.7.1) speak only of the SPP whose service the MHP requests. No page says whether one below it is meant, and the pages of the calls allow it.
- `docs/unspecified-behaviour.md` writes "directly or by another SPP … The guide says that such an SPP cannot use the calls", which the guide does not say for the second. `opentp1.toml`, the guide and zh/ja join the two in the same way. Say: "for one which another SPP called, no page tells whether this holds".

**Read as right:** BEGIN, U-ROLL, TXBEGIN and TXROLLBACK are refused only where they would do something, at every level. Calls with a status keep it. INFO and TXINFORM run. Nothing is refused below a SUP. The mark is set anew at each service, so a later client which is no MHP is not affected.

For `cases.md`: "A ban for a kind of program (MHP, SPP): look for the page which excepts its main program."

## Review 2 (PASS)

**T1042: RETURN. T1052: RETURN, one point; it depends on your rule "nothing that runs today is lost". T0952: PASS.** Read only: nothing of the three patches was compiled or run. Where I ran something, it was the old build of Dec 29 00:53.

1. T1042: RETURN

**Confirmed**

1. **A new test will be red:** `apps/cobaltite-cli/tests/library_cases.txt:2537`, "a program j called by its letter".
   - It has a second `$set charset"ebcdic"` after `end program M.`. CHARSET is `set = "first-line"` (`crates/cobaltite-rules/directives/MF.toml:672`).
   - The old build stops this program with "not supported: the option charset"ebcdic", which is not before the first line of COBOL code (HRCDRHCDIR1T …)", status 1. Without the second `$set` it shows `program j`, status 0.
   - Correction: delete that line.

2. **LIB-149 belongs into this task, and so does a constant, which has no row.**
   - Both programs start with `$set charset"ebcdic"`: `01 n pic x value x"91".` with `call n on exception display "E" end-call`, and `78 prt value x"91".` with `call prt on exception …`. The old build shows `E`, `end`, status 0, for both.
   - The patch does not change this. `number_of_routine(&text_of(node))` (`crates/cobaltite-ir/src/calls.rs:512`) sees `prt`, not the literal.
   - ON EXCEPTION is taken without a word. `design/library-routines.md` rules that out: "can give a wrong result with status 0". It is the defect of the brief in another place.
   - The guide says only that a number in an item "is not recognised". It does not say that ON EXCEPTION is taken, nor name constants.
   - Correction, constant: use its value at lowering.
   - Correction, item: in `name_of_program` (`crates/cobaltite-interp/src/lib.rs:1027`) and `name_in` (`crates/cobaltite-native/src/programs.rs:45`), look at the byte before it is converted. If it is a number on the list and no program, entry or answer is called `j`, treat it as the number. A program J that is there still runs.
   - A program that today goes on in ON EXCEPTION would then stop: put that under "Affected".
   - If you want the patch in this batch without it, LIB-149 needs its own task (high), and the guide must tell about ON EXCEPTION and constants.

**Read as right**
- `check` and `lint` tell `SET ... TO ENTRY` for a literal, a number and an item with a known value, in the words of `run`. The comment and the rule setting turn it off, and a program of that name in another file takes the routine's place.
- The CALL findings keep their conditions after the move into `lacking`.
- X"AF" is now refused before the run instead of at the CALL.

**Note:** for an item or constant holding X"91", `check` gives only CAL001 at a CALL, and nothing at SET ... TO ENTRY.

2. T1052: RETURN, one point

**The correction of review 1 is right.**
- `called_by` now marks only an SPP called while an MHP service program runs (`is_serving()`), or one below it.
- `is_serving()` ends with the service, so the main program is free before and after MAINLOOP. The mark is set anew at each service.
- The former `in_main` case is now one that must run: before MAINLOOP, through a second SPP, and after MAINLOOP. The wording separates the two kinds of SPP in all three languages.

**What programs on main still lose.** None of the three T1052 commits is in main, and the new refusals have no level that accepts them:

| Program | On main | With the patch | Page |
| --- | --- | --- | --- |
| SPP called by an SPP below an MHP: BEGIN, U-ROLL, TXBEGIN, TXROLLBACK | runs | UTP034 | none forbids it; PCBL0139 and PCBL0145 allow it |
| SPP called by the MHP service: the same calls | runs | UTP034 | guide forbids (PROG0059, PROG0112), call pages allow |
| MHP, main program too: TXBEGIN outside a transaction | runs | UTP032 | table 4-2 allows, PCBL0180 forbids |
| MHP: TXOPEN outside a transaction | runs | UTP025 | table 4-2 does not allow it |

- **Holding up, row 1:** a program that no page forbids stops, and the user cannot switch it on. In review 1 I said this refusal can stay; under your rule it cannot.
- **Correction:** give UTP034 an `unguaranteed` value, "executed as in every SPP". The call pages say what the calls do, so there is a value to record, as UTP018 has one. It covers rows 1 and 2. Test it at that level and name it in the guide.
- **Your decision:** the same for UTP032, where two pages contradict each other. UTP025 also covers TXOPEN in a transaction, which main refuses already.
- **Also changed:** in an MHP the other TX calls now give TX-PROTOCOL-ERROR, and TPCALL gives TPEPROTO. TXINFORM gave 0 or 1 on main. The pages support this, but "Affected" must name it.
- The guide has a remedy for UTP034, but does not say that such programs ran before.

3. T0952: PASS

- `close_servers` gets the result of the run's own files and passes on that something has already failed. So each later refusal is written as a line, and the run ends with the first. The exit code stays 3.
- After an error of the program, all refusals are lines before it, as before.
- The new test covers the client and two service groups in five combinations, refused and `unguaranteed`. It checks the count, each text once, the order, the files and the exit code. Its description and options fit the harness.

**Notes**
- Only refusals of pipes (UFI020) are all told. If two ordinary files cannot be closed, only the first is, as before.
- PRT-031 is marked `ok` before any run: set it from the run.

**Proposed lines for `cases.md`**
- "A literal treated specially: also the constant (level 78) and the item that hold it."
- "A new refusal of something that runs on main: which level lets the user keep it? If the pages tell what the call does, record that as `unguaranteed`."
- "A test with several programs in one file: a `$SET` that is allowed only before the first line stands there once."
