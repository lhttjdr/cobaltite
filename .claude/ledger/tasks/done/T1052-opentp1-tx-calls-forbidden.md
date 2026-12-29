---
id: T1052
title: OpenTP1: TX calls that table 4-2 forbids return TX-OK in an MHP, a service and a main program
short: OpenTP1：不允许的 TX 调用返回成功
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1052-opentp1-tx-forbidden
branch: t1052-opentp1-tx-forbidden
depends: []
claims: [crates/cobaltite-description/src/opentp1, crates/cobaltite-java]
progress: 100
commits: [7a18c039d, fc7c09df9, b1d38d240, 0a9e6f601]
actual_min: 28
batch: 295
---

## Brief

Defects 2 and 3 of the audit T0901: TXROLLBACK and TXCOMMIT in an MHP end its transaction, TXINFORM in a service, TXOPEN and TXCOMMIT in a main program run; table 4-2 (PCBL0163) forbids them: give the status of the page. A new branch whose client can only roll back gets TX-ACTIVE: a registered point, after a search. OpenTP1 support is not narrowed beyond the page.

## Log

- 2026-12-29 09:47 runtime-engineer: pages of table 4-2, all TX calls, the guide 2.3.1, 2.3.2, 3.7, 5.2 and the X/Open specification read; web searched. TX-PROTOCOL-ERROR is the status for a call in a wrong context, so it is given in an MHP; TXOPEN has none (UTP025 is widened); TXBEGIN in an MHP outside a transaction is a contradiction of the pages (UTP032); the state in another branch is UTP033.
- 2026-12-29 10:10 runtime-engineer: committed 7a18c039d; opentp1 107 passed, rules and description green; precheck against 6392beb6e ok.
- 2026-12-29 10:48 runtime-engineer: UTP034 added (fc7c09df9, inventory lines b1d38d240): opentp1 mcf 24 passed; the whole opentp1 suite before the correction of the new test 107 of 108; precheck of b1d38d240 against 6392beb6e ok.
- 2026-12-29 11:04 runtime-engineer: review 1 written in the worktree, NOT TESTED, not committed (no machine): only a service program of an MHP and what is below it is refused; the main program is not (3.7.1 (5), p. 213). 3.7.1 as a whole is PROG0112 (counted by the headings; the site could not be asked, its certificate does not verify here); PROG0114 is 3.8.1. To run: -p cobaltite-cli --test opentp1 --test mcf (transaction_control_in_an_spp...), -p cobaltite-rules, -p cobaltite-java --test unspecified, precheck.

## Time

- 2026-12-29 12:28 → 13:18 runtime-engineer: joined tree on the pool, returns, one commit (time shared, counted in T1022)
- 2026-12-29 09:42 → 2026-12-29 10:10 runtime-engineer (28 min, T0876, T0952 and the change of UCA042 beside it)
- 2026-12-29 12:06 → 12:09 runtime-engineer (return; nothing built)

## Cases

They become OTP-095 and on of design/cases/opentp1.tsv; the rows OTS-001 to 007 of the audit table are answered by them. OpenTP1 runs only in `run` (compiled and Java refuse `[opentp1]`).

| Case | Expected | Page |
| --- | --- | --- |
| Service program of an MHP in its transaction: TXBEGIN, TXCLOSE, TXCOMMIT, TXROLLBACK, TXINFORM, TXSETCOMMITRET, TXSETTIMEOUT, TXSETTRANCTL (also with a wrong value) | TX-PROTOCOL-ERROR, TX-INFO-AREA as before; the transaction goes on and its message is sent | PCBL0163, page of each |
| The same without the transaction attribute, and in the main program before and after MAINLOOP; but TXBEGIN | TX-PROTOCOL-ERROR, also where atomic-update is not told | PCBL0163 |
| TXOPEN in these three places | UTP025 | PCBL0163, PCBL0184 |
| TXBEGIN in the main program and without the attribute | UTP032 | PCBL0163, PCBL0180, PROG0195 |
| TPCALL in an MHP | TPEPROTO, no service is executed | PCBL0163, PCBL0168 |
| TXINFORM and CBLDCTRN INFO in a service program of an SPP which the MHP called, and the calls which have a status there | as in every SPP | PCBL0163 |
| BEGIN, U-ROLL, TXBEGIN, TXROLLBACK there, where they would do something, also from the main program of the MHP and below another SPP | UTP034 | PROG0059, PROG0112 against PCBL0139, PCBL0145, PCBL0163, PCBL0180, PCBL0185 |
| TXINFORM in the branch after its own TXROLLBACK, and in the next CALL of a chained RPC | TX-ROLLBACK-ONLY | PCBL0185, PROG0062 |
| TXINFORM in the client (root) after a branch called TXROLLBACK; TXCOMMIT | TX-ROLLBACK-ONLY; TX-ROLLBACK | PROG0060, PCBL0182 |
| TXINFORM in a new branch of such a transaction, and in a branch between | UTP033 | PCBL0183, PCBL0185 |
| The same branch calls TXROLLBACK first; a service outside the transaction (+32) | TX-ROLLBACK-ONLY; not in a transaction | PCBL0185, PCBL0114 |
| TX-CHAINED: TXCOMMIT of a transaction which can only roll back; TXINFORM; TXCOMMIT | TX-ROLLBACK; TX-ACTIVE; TX-OK | PCBL0182, PCBL0188 |

## Result

- 2026-12-29 13:18: in 0a9e6f601. The guide says for UTP025 and UTP033 what earlier builds gave and what to do (en, zh, ja).
- Tree ../koopa-rs-join-library-295, branch join-library-295, base f8c6d4dc7. Precheck ok; tests of the changed crates and tables 100 % passed; three_ways and the whole workspace not run.
- In an MHP the calls of TX give TX-PROTOCOL-ERROR (-05) and TPCALL gives TPEPROTO; nothing is executed and its transaction goes on. TXOPEN (UTP025) and TXBEGIN outside a transaction (UTP032) are refused at every level.
- What a branch did to the transaction is known to the caller; TXINFORM in another branch is refused (UTP033), as no page tells it.
- BEGIN, U-ROLL, TXBEGIN and TXROLLBACK in an SPP below an MHP are refused (UTP034), a contradiction of the guide and the pages.
- Rows OTP-095 to OTP-103, OTP-105 and OTP-106; search in docs/evidence/README.md.
- 2026-12-29, return written, NOT COMPILED OR TESTED: UTP032 and UTP034 have the value `as-in-spp` at `unguaranteed`; `/home/demo/Workspaces/koopa-rs-join-library-295` (branch join-library-295 on f8c6d4dc7, uncommitted), patch `~/.cobaltite/patches/batch295/join-library-295-untested.patch`, with the three commits up to b1d38d240.

## Notes for others

- OTP-104 belongs to T0876.
- The audit rows OTS-001 to 003 and 005 of design/cases/opentp1-openesql.tsv (other branches) lose "defect" at the merge: the status is TX-PROTOCOL-ERROR.

## Review 1 (RETURN)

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

## Review 2 (RETURN)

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

## Review 3 (RETURN)

Second round on join-library-295 (index on f8c6d4dc7). **T1022, T1023 and T1042 with T1112: PASS. T1052: RETURN, guide text only.** I read the diff; nothing of this branch was compiled or run. The passes depend on the tables, `library_files`, `library_byte_files` and `two_runs` being green.

**T1022: PASS. T1023: PASS**
I found no path in run or Java that deletes, empties or overwrites a user's file against the pages or the guide. Points of the last review:
- **"a.dat/":** run and Java both give 9/009 and change nothing; "link/" counts as the folder. Tested in three ways, also after CBL_CHANGE_DIR.
- **Changes left by a killed run:** CHECK, COPY (both files), DELETE, RENAME, OPEN and CREATE look at the side file before the change. `two_runs` covers pending, later version, broken and differing, with the file there and missing. The side file is removed only if the lock is held alone and the data has everything.
- **RENAME:** another folder, or a folder in only one name, is UCA060 before anything. An existing target, or a name of the same file, is refused.
- **Files in use:** a file open in this run is refused. One that another run has open is UCA060, except as a COPY source beside readers.
- **Byte CREATE:** it empties the file only after the deny-modes, the lock and the side file are checked.
- **Also answered:** wildcards in folder names, the half copy, the MFEXTMAP folder, the web search with a browser, the guide row for CREATE and WRITE. VERSION is 46.

Do at the join:
1. **T0952 (d8d8c5a37) is not in this base; it makes an unreadable side file a refusal.** `left_beside` (`crates/cobaltite-runtime/src/one_path.rs`) and `leftBeside` (`CobolFile.java`) must ask `unreadable_text` / `unreadable` first.
   - Otherwise CBL_DELETE_FILE or CBL_COPY_FILE passes silently over another user's side file with mode 600, and its changes are lost.
   - It will still compile without this, so add a row and a test.
2. **VERSION:** other patches of the batch use 46, 47 and 48. Take the highest plus 1.

Notes, not holding up:
- UCA060 for a file of another run (`ELSEWHERE`) is tested only at the default level. Add one `unguaranteed` case to `whole_files_in_two_runs_…`.
- `docs/using/library-routines.md` (en, zh, ja): the remedy "open the file I-O and close it" fits only pending changes, not a side file that is broken, of a later version or for other data.
- `docs/evidence/micro-focus.md` says that post 22724 "adds nothing", and near line 2352 that it is the basis of `run-time-error`. Remove the first.
- `byte_files.rs`: the comment "Whether a folder of the path is a library" now stands above `names_a_folder`; it belongs to `is_in_library`.

**T1042 with T1112: PASS**
- The second `$set` is gone.
- A constant X"91" is the number, also beside a program j.
- An item looks first for a program, entry or answer j, then for an answer to the number; otherwise the run ends, also with ON EXCEPTION. Run and compiled read the same, and Java refuses EBCDIC data.
- LIB-149 to 162 have tests. `check` tells the item and the constant. The guide row has who, old, new and what to do.

**T1052: RETURN (guide only, en, zh, ja)**
UTP032 and UTP034 are right: value `as-in-spp`, tested at the default, `measured` and `unguaranteed`, and the guide says that earlier builds ran them. Two other new refusals, which no level accepts, stop programs that ran before, and `docs/using/input/README.md` does not say so:
1. **UTP025, TXOPEN in an MHP outside a transaction** (main program after `CBLDCRPC('OPEN    ')`). The base gives TX-OK. The guide only adds "or in an MHP". My review 2 table had it, but I did not ask for the sentence.
2. **UTP033, TXINFORM in a branch after another branch called TXROLLBACK** (PCBL0183, PCBL0185; `STATEPGM` in `xopen/mod.rs`). The base gives status 1 with TRANSACTION-STATE 0, or 2 where the branch itself called the one which rolled back. Missed before.

Correction: say for each what it gave before and what to do.
- UTP025: probably leave TXOPEN out in an MHP; its transaction ends with `CBLDCMCF`.
- UTP033: ask TXINFORM in the client which began the transaction.

The existing tests already reach both places. No code change is needed.

**Lines for `.claude/ledger/found.md`** (I did not write them)
`| A | 2026-12-29 | Java, CobolFile OPEN | OPEN OUTPUT of "a.dat/" empties a.dat, status 00; run gives 30 and leaves it (tried with the build of main, Java 17): Path drops the separator | - | review T1022 |`
`| B | 2026-12-29 | run_records.rs side_state, CobolFile.sideState | a side file which cannot be read counts as none, so changes of a killed run are passed over; T0952 (d8d8c5a37) corrects OPEN | - | T1022 |`

**Proposed lines for `cases.md`**
- "A new refusal which no level accepts: does the guide say that the program ran before, and what it gave?"
- "A state of a file which another patch of the batch adds (unreadable side file): does each new reader of that state ask it too?"
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
