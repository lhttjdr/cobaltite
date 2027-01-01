---
id: T1279
title: "Exit status of a program which the run-time system ends: 255 (Server Express, UNIX), ours 3"
short: "Micro Focus：运行错误后的退出状态应为 255"
state: ready-to-merge
batch: 310
priority: high
size: S
estimate_h: 5
depends: []
claims: []
progress: 100
actual_min: 309
updated: 2027-01-01 02:36
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

KB 14751, RC 9583: 'the return code is always 255' (studies/points-web/arithmetic-data-run.md:94). Scripts around a program see it. Study: compiled, run and Java apart (3 of cobaltite run tells tools that nothing was executed or that a run-time error ended it: docs and AI loop), other releases and Windows, STOP RUN and RETURN-CODE stay.

## Time
- 2027-01-01 02:11 → 02:36 engineer (code, after the second return; 25 min)
- 2027-01-01 01:38 → 02:09 engineer (code, after the return; 31 min)
- 2027-01-01 00:51 → 01:31 engineer (code, after the usage limit; 42 min)
- 2026-12-31 21:16 → 00:35 engineer (code; 199 min, about 110 of them waiting for a pool machine)
- 2026-12-31 13:48 → 14:00 task-investigator (12 min)
- 2026-12-31 20:12 → 20:17 internal-designer (after the third return)
- 2026-12-31 20:08 → 20:11 internal-designer (the default turned round)
- 2026-12-31 20:06 → 20:08 internal-designer (after the second return)
- 2026-12-31 19:52 → 20:02 internal-designer (after the return)
- 2026-12-31 19:25 → 19:48 internal-designer

## Log

- 2026-12-31 20:24 pm: design passed (addb22de92). Code: another engineer, after 307 is pushed; the notes for him are the last entry of T1279 in gates.tsv.
- 2026-12-31 13:48 task-investigator: started; merged origin/main into t1279 (base 7a03fae4f); read task, run.rs, interp Failure, native fail, Cobol.java.
- 2026-12-31 13:52 task-investigator: pages found: SE 2.0 `emrunt.htm` §4.2.6 (Windows 32, UNIX -1→255) and SE 4.0 SP2 ja `classic/emrunt.htm`; RC 9583 fetched from community sitemap; no other vendor page. Tried binary: 163/CALL-missing → run 3, Java 3 (+json exit 3); MOVE -1 → 255 both.
- 2026-12-31 13:59 task-investigator: study written `studies/T1279.md` (87 lines): placements, neighbours (design/calls.md:310-330, CALLS-314), assumptions, size 2.5–3 h (2 h tight), decisions D1–D7. Progress 20% (study of 4 loops; design/code/test remain). Submitted at study gate.

- 2026-12-31 19:48 internal-designer: design `design/exit-status.md`, rows EXS-001 to 052 in `design/cases/exit-status.tsv`, branch t1279, commit 947da8948a; docs tests green. Today's programs tried with the binary of 12-30 in run, compiled, Java (`selfcheck/T1279-logs`); the rule run as a model against 45 rows, 0 wrong. Found: a Java program loses what it displays on a full device without a word and ends with 0 or RETURN-CODE, in every dialect (EXS-039).
- Beyond the decision of 16:02, for the review: besides `not supported`, `not yet:`, `internal error` and the description, also a named point, `not known`, `undefined`, `no page`, `not executed` and texts which name Cobaltite keep 3, as they are ours for the same reason.
- Size: slice 1 (all but section 6) about 4.5 h with tests and docs; slice 2 (section 6, Java, lost output) about 1.5 h. Not tried: Windows; CHAIN (the binary is older).

- 2026-12-31 20:02 internal-designer: second design after the return, commit 2c848a72ef. Ours is settled by the head of the text, a registered point (`Refusal::with` adds the head) or the constructor of an area (EXEC SQL, CICS, DL/I, OpenTP1, MQ), never by a word inside. 24 places in Rust and 8 in Java need a head. Java output is out (T1330). Rows EXS-053 to 065, ids 061 to 080 reserved. Two slices: status and heads about 7 h; the checked list of messages (EXS-065, P16) about 2.5 h, 1554 texts to be read, draft in `selfcheck/T1279-logs/texts.tsv`.
- Seen, not of this task: `EXEC SQL EXECUTE BEGIN P(:E(I)); END; END-EXEC` with I beyond the table goes on with status 0 in the three ways (`selfcheck/T1279-logs/today-sql.log`, SQS).

- 2026-12-31 20:08 internal-designer: third design, commit 51a8939f84. New heads `not known: ` and `not done here: `, which none of the readers of `not supported` asks for, so `cobaltite test` stays (tried: exit 1 and a document; the 42 told before was of a suite which was refused as a whole, my mistake). `INVOKE` of a class which is not executed: EXS-066. `messages_have_an_answer` with slice 1, today's texts `unread 2026-12-31`, 116 with a red word read there. Slice 1 about 9 h, slice 2 (about 1440 texts to read) about 1 h.

- 2026-12-31 20:11 internal-designer: fourth design, commit 523bebd7e6, by the PM's turn: 3 is the default, 255 only by one constructor where a run-time error is made (14 places in Rust, about 32 in Java). No row falls out; heads, areas and the list of messages are gone, no text changes. One slice, about 3 to 3.5 h.

- 2026-12-31 20:17 internal-designer: fifth design, commit addb22de92: every place followed to the exit (design section 3): `Gen::fail` of no_program, 17 places where an io::Error and 8 where a Fault becomes a text. New in the table: 048, 166, 114 (RC 9583 names it). EXS-068 to 072. One slice, about 3.5 to 4 h.
- Seen, not of this task: `GO TO.` without ALTER goes on with status 0 in the three ways (emrunt 214, Fatal); `OPEN` of a name of one space is refused by run and compiled programs and has the status 35 in Java (binary of 12-30).
- 2026-12-31 21:36 engineer: code written (runtime end_of_run.rs, 19 places in Rust, about 50 in Java), 62 case programs, exit_status.rs, unit tests, guide in 3 languages, reference page of RC 9583; first run in the pool started. Found beside the design: CobolSql.occurrence, CobolMarkup, `is used up to byte` and `checkNotCalledAgain` in Java make the same errors as Rust, so they are marked; Cobol.java may not name CobolSql (it is not beside every program), so an interface marks its exceptions.
- 2026-12-31 22:31 engineer: wide run (commit not made yet): runtime 301 + 9, cli 20 targets green but for my own test programs, one JVM flag, one SORT of a file another run has (9/065, MF: now 255); docs tests 11 of 11; precheck text clean. Two finds: `three_ways` had 3 written in for every failure of run (corrected, its in-process run asks Failure::status), and Java gave 3 for an index behind RETURNING, whose item it does not know (corrected, exs-008-returning). Corrected tests, Java targets and three_ways wait for a machine (place 13 of the queue since 22:27).
- 2027-01-01 00:04 engineer: third run: Java 1046 tests of 9 targets green (sql.rs 559 with the status compared), three_ways green, results_of_run: 2604 programs changed, all of Micro Focus, all only 3 to 255. exs-068-mod found a Fault made a text inside the runtime (calls.rs, remainder), corrected. First precheck: commit, text, check, clippy ok; rules, results and tests did not run, the machine had 7 GB free; my folders there removed. Second precheck waits (place 14).
- 2027-01-01 01:31 engineer: whole precheck on 5a82cd920: all but three tests of mine or with an old number green (a tuner, RM in Java, the version 57); corrected, precheck of the corrections ok (159973091). At the database: statements_of_pro_cobol and a_text_bind_cut ok; CSTOPERR has 32, not 255 as the design had, as its rules have platform = windows: test and design corrected. Handed in.
- 2027-01-01 02:09 engineer: return answered, 598bf9595: input which cannot be read (callbacks.rs, connection.rs feed_first, typedLine in Java), NOBOUND keeps 3 in the three ways (Reach::Assumed; field NOBOUND of the Java class), EXS-074, 075; the list of the io errors is in selfcheck/T1279-code.tsv. Precheck against 159973091 ok.
- 2027-01-01 02:36 engineer: second return answered, a5010d55d: `Subscript::is_asked` carries whether the check is asked for, so NOBOUND keeps 3 behind ODOSLIDE and for bit items (EXS-076, 077), storage passed or addressed stays 255 (EXS-078, guide). Precheck against 598bf9595 ok.

## Result
Code: commits 5a82cd920, 796b60895, 159973091, 598bf9595, a5010d55d in t1279 (5a82cd920 alone has three red tests; the tip is green). 78 rows, 77 with a test, EXS-039 is T1330. Tests: whole precheck (logs/precheck-whole-5a82cd920-red.log), corrections (precheck.log), new tests 16 + 57 cases, unit 3 + 1 + 1, database 3 tests. Not run: Windows, golden full, NIST, whole three_ways (sample green), whole Oracle suite.
Affected: Micro Focus programs which a run-time error ends gave 3, now 255 (32 on Windows): docs/using/status.md#a-run-time-error-ends-with-255, en, zh, ja. 2604 programs of the tests changed, each from 3 to 255 and nothing else.
Against the design, for the review: `Cobol.entersFirst` (the name `enters` was taken); exceptions which take no suppressed ones are `Cobol.Marked`; more places in Java (CobolSql.occurrence, CobolMarkup, `is used up to byte`, checkNotCalledAgain, positionOfPart, an index behind RETURNING); in Rust the Fault of MOD and REM and SET TO ENTRY; three_ways asks Failure::status; row EXS-073; CSTOPERR 32.
Study `studies/T1279.md`. Base `7a03fae4f`; no code changed. Pages: SE 2.0 `emrunt.htm` §4.2.6, SE 4.0 SP2 ja `classic/emrunt.htm`, RC 9583. Open: D1 (which failures count), D2 (host vs rules platform), D4 (Windows 32), D5 (`run --json` exit), row ids and points file for design.
- 2026-12-31 16:02 pm: decisions on the study: D1 (b): each failure of the executing program which is a run-time error gets 255; what stops before the run, and a `not supported` in the middle of it, keep 3 (they are ours, no page has them). D2: the platform of the rules where it is given, else that of the host. D3: Micro Focus only. D4: 32 on Windows by SE 2.0 and 4.0, 4.2.6. D5: `run --json` shows the exit status the process has. D6: every row and page which says 3, who is affected (scripts which ask $?), Changed-results. D7: rows EXS 001 to 060; points file with the design. Next: design. Not given out now: more than 5 tasks wait for their push (README, Convergence).
- 2027-01-01 00:04 pm: seen: its tests waited for the pool since about 22:10; large machine since 00:03.
- 2027-01-01 00:31 pm: its tests run in the pool.
- 2027-01-01 01:32 pm: code submitted; goes with delivery 310, as 2606 programs change their status.
