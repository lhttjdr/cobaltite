---
id: T1042
title: Micro Focus library: check and lint do not tell SET TO ENTRY of a routine, a number under CHARSET EBCDIC is not recognised
short: MF 库例程：SET TO ENTRY 与 EBCDIC
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1042-set-entry-numbers
branch: t1042-set-entry-numbers
depends: [T1020]
claims: [crates/cobaltite-lint, crates/cobaltite-semantics]
progress: 100
commits: [0a9e6f601]
batch: 295
---

## Brief

LIB-069: SET ... TO ENTRY of a routine we do not have is told by run, not by check and lint. LIB-129: a routine given by number (X91) is not recognised under CHARSET EBCDIC. Correct both, rows and tests.

## Log

- 2026-12-29 11:20 runtime-engineer: worktree from cc1a57c89; code only, no machine.

## Time

- 2026-12-29 12:28 → 13:18 runtime-engineer: joined tree on the pool, returns, one commit (time shared, counted in T1022)
- 2026-12-29 11:20 → 11:29 runtime-engineer (code, tests, docs; nothing built)
- 2026-12-29 11:58 → 12:06 runtime-engineer (return, with T1112; nothing built)

## Result

- 2026-12-29 13:18: in 0a9e6f601, with T1112. The first run found and corrected in the compiled program: a literal number with CHARSET"EBCDIC" was read as another (X"91" as X"9C"), by the change of this task; not on main.
- Tree ../koopa-rs-join-library-295, branch join-library-295, base f8c6d4dc7. Precheck ok; tests of the changed crates and tables 100 % passed; three_ways and the whole workspace not run.
Written in full, uncommitted; never compiled. check and lint tell `SET ... TO ENTRY`; a literal number keeps its byte with CHARSET"EBCDIC". Not done: X"91" in an item with CHARSET"EBCDIC" is still the letter j (row LIB-149, defect). Shares `crates/cobaltite-semantics/src/calls.rs` with T1022 and T1023.
- 2026-12-29, return written with T1112, NOT COMPILED OR TESTED: LIB-149 to 162; `/home/demo/Workspaces/koopa-rs-join-library-295` (branch join-library-295 on f8c6d4dc7, uncommitted), patch `~/.cobaltite/patches/batch295/join-library-295-untested.patch`.

## Notes for others

## Review 1 (RETURN)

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

## Review 2 (PASS)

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
