---
id: T1190
title: "Pro*COBOL: what the precompiler reads of a host variable's entry"
short: "Pro*COBOL：宿主变量条目里 REPLACE、JUSTIFIED 误收"
state: merged
priority: medium
size: S
estimate_h: 1.5
actual_min: 251
depends: [T1176]
claims: [crates/cobaltite-semantics/src/pro_cobol.rs, crates/cobaltite-rules/src/oracle.rs, apps/cobaltite-cli/tests/host_variable_cases.rs]
branch: t1190-host
worktree: ../koopa-rs-t1190-host
batch: 305
commits: [4c42c7bf3, f8501f036, 35af99222]
progress: 100
updated: 2026-12-31 13:05
---

## Brief

studies/found-2026-12-30.md section 2, No. 4. Pages on REPLACE first (G5, section 4).

## Log
- 2026-12-30 18:41 task-investigator: Study written: REPLACE is done (USR013, T1175); JUSTIFIED is forbidden up to 11.2 and valid from 12.1 on (bug 9266470); 1 slice, 1.5 h. studies/T1190.md, selfcheck/T1190-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.
- 2026-12-30 20:06 feasibility-checker: review 1 answered, 4ff2227fe: a remedy for each direction and value, run in MF, IBM, GC and Java; matrix from the log.
- 2026-12-30 20:21 feasibility-checker: R10 and B1 to B3 answered, 1881e2ee3: the indicator of the program stays and none is added; what is only read takes PIC X; each remedy run beside the item itself.
- 2026-12-30 20:22 procobol engineer: code begun in t1190-host.
- 2026-12-30 20:25 procobol engineer: stopped before any product code, nothing changed in t1190-host. Two rules of the design are wrong or open in the code: "Design gaps" below. Evidence: selfcheck/T1190-logs/code-stop.log.
- 2026-12-30 20:40 procobol engineer: rule, guide, compatibility, evidence and test written (uncommitted in t1190-host); 499 runs of the programs right with the binary of main, the refusals not run yet. Waiting: local check in the queue, commit of the page.
- 2026-12-30 20:44 feasibility-checker: **for the coder: acad069c2 in t1193-forms has G1, G2 and the whole message.** New, found in the lists: (1) a group with `EXEC SQL VAR G IS ...` is one value and is not asked for its items: it runs today and would have stopped (PHV-440); (2) names below `descriptorName` are left out; (3) level 49 is one value only with VARCHAR=YES (PHV-429, `Texts::is_varying`).
- 2026-12-30 20:45 procobol engineer: acad069c2 merged (7f36032cc); the rule answers it as it stands. Corrected: until now the call in semantics lib.rs and the field third_number were missing in t1190-host, as an edit had failed; the entry before and the notes for the page spoke of them as there. They are in now, not compiled yet.
- 2026-12-30 20:57 procobol engineer: R11 to R13 in the code, 7 programs more (descriptor of ANSI dynamic SQL in five statements, VAR in a contained program, CONVBUFSZ alone); each runs on with the binary of main.
- 2026-12-30 21:05 procobol engineer: scratchpad/T1190 was deleted by somebody else; lost are the generator of the cases and the script which tried them (the cases themselves are in the worktree, their run in code-programs.log), and the output of the first compile check. The second one runs; logs now in ~/.cobaltite/scratch-moved/T1190/code.
- 2026-12-30 21:10 procobol engineer: compiled in the pool (cargo check --tests of cli, semantics, rules, ir, interp, java): no error, no warning, selfcheck/T1190-logs/code-check.log. No test run. Uncommitted in t1190-host, base 7f36032cc. Ready for the review by reading; the submit waits for the design (R11 to R13, B4 to B6 on the page, rows).
- 2026-12-30 21:11 feasibility-checker: **for the coder: c6c5cd7cb in t1193-forms has R11 to R13 and B6.** To change in the worktree: (1) `is_below(.. "descriptorName")`: left out are only a reference whose node is `descriptorName` itself (no colon), and any name below `describeOracle` or `describeInto`; `INTO :SEL` runs today (PHV-442), `DESCRIPTOR :A` of ANSI dynamic SQL is refused (PHV-441). (2) `typed`: by a `varStatement` with `externalDataType`, and only of the program of the statement and those around it (PHV-440). 800 is right. B4 and B5 are on the page too; the guide stays with you.
- 2026-12-30 22:50 procobol-engineer: resumed after the pause, pool machine i-0092a60435f5f4496 (seed c0ba18f03). Checked the uncommitted C1 to C5 corrections already in the worktree (rs 21:16, txt and pro_cobol.rs 21:23): reading them against points C1 to C5, rows need the cases C3 and C4 named and the proof renewed; then compile and tests in the pool.
- 2026-12-30 23:15 procobol-engineer: C1 to C5 checked and completed: code at pro_cobol.rs:173 (descriptorName node + describeOracle/describeInto), PHV-440 to 442 cases, PHV-426-do-call, PHV-428-char-column/plain, PHV-436-opened-again, project test the_version_of_a_project_pcb_00214; rows PHV-426, 428, 436 and design page updated; rows 420 to 442 filled with test yes/yes/yes and state. First run in the pool on the uncommitted tree: host_variable_cases 6 passed (127 cases, 519 runs); docs/design_cases local 11 passed. Committed 4c42c7bf3 on t1190-host.
- 2026-12-30 23:18 procobol-engineer: rerunning host_variable_cases on 4c42c7bf3 and then precheck against 4d14a1055 in the pool; proof renewed (gate proof whole).
- 2026-12-30 23:08 procobol-engineer: host_variable_cases on 4c42c7bf3: 6 passed, 0 failed, 127 cases, 519 runs (selfcheck/T1190-logs/tests.log). Related suites and precheck (base 4d14a1055) queued in the pool.
- 2026-12-30 23:17 procobol-engineer: related suites green in the pool (semantics all, rules oracle:: 31, check_for 38, source_cases 18), code-other-tests.log. Precheck on 4c42c7bf3 against 4d14a1055: commit, text, check, clippy, rules, tests ok; results FAILED with 331 untold programs of the batch 302 trial base, none of T1190 (precheck.log). Code submitted at the gate for the reading review; C1 to C5 and proof in selfcheck/T1190-code.tsv.
- 2026-12-30 23:36 procobol-engineer: resumed after code review round 2 return (C6 to C9, bindings C10, C11). Correcting: PHV-442 short DESCRIBE S INTO :SEL case; control lines; guide 8.0.5 to 11.2, IN, group exceptions; compatibility zh/ja wording; project test status at 12.1; design page signature and VARCHAR sentence; guide cases for read-and-filled and Declare Section; rows PHV-434, 435, 440, 442; selfcheck rows/code proof.
- 2026-12-30 23:40 procobol-engineer: first pool run of round 2: PHV-442-short, PHV-434-declare-section and PHV-435-read-and-filled pass (130 cases, 528 runs); the project test caught lint exit 1 with its SQL005 warning at 12.1, so the lint assertion accepts SQL005 and checks no error; green on the rerun. Committed f8501f036 on t1190-host (tests, design rows/page, guide en/zh/ja; no product code changed).
- 2026-12-30 23:45 procobol-engineer: on f8501f036 in the pool: host_variable_cases 6 passed (130 cases, 528 runs), docs/design_cases 11 passed; precheck of f8501f036 against 4c42c7bf3: text FAILED only because en/zh/ja compatibility README changed in different commits of the branch (en in round 1, zh/ja in round 2); check, clippy, rules, tests ok. Running precheck against the branch base 4d14a1055 (full branch, all three languages).
- 2026-12-30 23:48 procobol-engineer: precheck of f8501f036 against 4d14a1055: commit, text, check, clippy, rules, tests ok; results FAILED with the 331 untold programs of the batch 302 trial base (none of T1190, no product code changed). Resubmitted code at the gate for round 3.
- 2026-12-30 23:52 procobol-engineer: resumed after code review round 3 return (C12, C13, B12 to B14). Correcting guide group sentence (own entry with clause, type/SAME AS), design page redefines as ours, PHV-434 title 14-13, new PHV-435-into-and-where case for INTO and WHERE, proof line 18 lint, cause lines.
- 2026-12-30 23:57 procobol-engineer: round 3 committed 35af99222 on t1190-host (guide en/zh/ja, design page, rows and case; no product code). Pool on 35af99222: host_variable_cases 6 passed (131 cases, 531 runs), docs 11 passed, precheck against f8501f036 ok (commit, text, check, clippy, rules, tests). Resubmitted code at the gate for round 4.
- 2026-12-31 00:01 procobol-engineer: round 4 return only C14 (proof line 17 cited PHV-440-into for redefines instead of PHV-426-redefines). Fixed selfcheck/T1190-code.tsv:17 (ledger only, no repo change, no commit on t1190-host; head stays 35af99222). Resubmitted at the gate.
- 2026-12-31 00:01 procobol-engineer: code review passed (round 5, all C1-C14/B1-B14). Unit loop: running the task-file suites (semantics, rules oracle::, check_for, source_cases), docs/design_cases and precheck against 4d14a1055 on 35af99222, logs into selfcheck/T1190-logs; tests.log already on 35af99222 (131 cases, 531 runs).
- 2026-12-31 00:06 procobol-engineer: unit logs on 35af99222: tests.log host_variable_cases 6 passed (131 cases, 531 runs); suites.log semantics 22 green binaries (47, 39, 25, 5, 15, 17, 31, 3, 50, 25, 23, 11, 20, 30, 12, 53, 2, 1, 0 and others), rules oracle:: 31, check_for 38, source_cases 18; unit.log docs_contents/manual_pages/design_cases 11 passed; precheck.log commit/text/check/clippy/rules/tests ok, results FAILED only by the 331 untold programs of the batch 302 trial base (none of T1190; same base red as T1188/T1191/T1226/T1227/T1269). Unit submitted at the gate.

## Design gaps (found on coding, back to the design)

- **G1, wrong rule: a cursor escapes.** The page (line 121) leaves out each name in a statement of `is_declaration`. `DECLARATIONS` (pro_cobol.rs:453) has `declareCursorStatement`, whose query holds host variables. With 11.2, `DECLARE C CURSOR FOR SELECT ... WHERE ENAME = :A` with A JUSTIFIED would go on: OPEN sends A and does not name it. PCB-00214 says "used in a SQL statement", and PHV-434 and the guide ("for a cursor before its OPEN") take it as refused. No row has A itself in the query of a cursor; the matrix has only the remedy (258 to 260).
  - Proposal: leave out only a name below `varStatement` or `arraylenStatement`, not `is_declaration`. PHV-432 also gets ARRAYLEN alone. PHV-424 gets the query of a cursor.
- **G2, open: a group of a type.** `01 T TYPEDEF. 05 A PIC X(5) JUST.`, `01 G USAGE T.`, `:G` and `:G.A`. The items in G are copies with the same node as those of T (`DataItem::copy_of`, semantics lib.rs:532; build.rs `copy`), so their "own entry" has the clause and the rule refuses them. The page says that an item of a type is not refused. PHV-426 has only an elementary type. SAME AS goes the same way and is not named.
  - Proposal: the clause counts only with `copy_of` empty; a group of a type and SAME AS go into PHV-426.
- **To settle in the same pass:** the whole message for an item in a group (the page has only its beginning and "the group is what gets the other item"); `:G` with N from a copybook and A with JUST: one message or two, as line 131 speaks of the entry of A only.
- B4 and B5 are not in the page or the guide yet: they stay with the code.
- No pool commands are written: there are no tests yet to name.

## Pool commands (after midnight, UTC+9)

W=/home/demo/Workspaces/koopa-rs-t1190-host, R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh

1. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test host_variable_cases -- --nocapture'` (117 cases, 527 runs; grep `kipped`, the line `117 cases, 527 runs`)
2. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-semantics; cargo test --locked --no-fail-fast -p cobaltite-rules --lib -- oracle::; cargo test --locked --no-fail-fast -p cobaltite-cli --test check_for --test source_cases'`
3. With everything committed: `$R any $W tools/dev/precheck.sh`, with the tip of the batch base as its argument (4d14a1055)
- One case again: `COBALTITE_CASES=PHV-424 cargo test --locked -p cobaltite-cli --test host_variable_cases -- --exact host_variable_cases`

## For the page (author of the design)

- Still open on the page after acad069c2: `805 ≤ release` (line "Where"), B4 (`SQLCODE = 0 OR 1403` for a host table) and B5 ("the one value for which A differs from before").
- Cases beyond the rows of acad069c2: phv-424-descriptor-* (R11), phv-440-inner (R12), phv-440-convbufsz (R13), phv-424-for and -at. If the rows get other ids, the ids of the cases follow.
- The columns of the rows with their tests: selfcheck/T1190-rows.tsv, as design/ is yours. design/README.md, table of the functions which run cases: `host_variable_cases` | `host_variable_cases` (run, compiled, Java, check, lint) | `every_row_has_its_case`.

- The border is `800 <= release < 1201`, not 805: `release_of` (rules/src/oracle.rs) has major and minor only, so 8.0.5 is 800 and 8.1.5 to 8.1.7 are all 801. With 805 the release 8.0.5 would go on.
- The third number for the message comes from a new field `OracleOptions::third_number`, set by `of_version`.
- `AT :db` and `FOR :n` stand before the first word of the statement and are passed over for "in INSERT".
- Host table (B4): the lines with SQLERRD(3) stand inside `IF SQLCODE = 0 OR 1403`, not before it as in q-fetch-table: after an error SQLERRD(3) is not known and the COMPUTE would stop the program (USQ118).

## Result

Commits 4c42c7bf3, f8501f036 and 35af99222 on t1190-host (base 7f36032cc, design c6c5cd7cb): Pro*COBOL refuses an item with JUSTIFIED as host variable for `--sql oracle:8.0.5` to `oracle:11.2` and `pro-cobol` of those versions in a project (PCB-00214; release notes 12.1, bug 9266470), in run, compiled programs, Java, check and lint, with the statement, item/group and remedy. Rows PHV-420 to PHV-442, programs in `apps/cobaltite-cli/tests/host_variable_cases.{rs,txt}`, guide `docs/{,zh/,ja/}using/input/sqlca.md#justified-host-variables`, other-results, compatibility README and `docs/evidence/sql.md`; design `design/procobol-host-variables.md` and `design/cases/procobol-host-variables.tsv`. Code review round 1 (C1 to C5), round 2 (C6 to C11) and round 3 (C12, C13, B12 to B14) corrected: SQLDA node and ancestors including short `DESCRIBE S INTO :SEL`, cases/rows for PHV-440 to 442, WHENEVER DO CALL, CHAR column, plain MOVE, second OPEN, read-and-filled CALL and INTO/WHERE, Declare Section, project version test statuses, guide 8.0.5 to 11.2 / IN / own-entry group rule, compatibility zh/ja wording, proof and selfcheck rows.

Tests on 35af99222 in the pool: `host_variable_cases` 6 passed, 0 failed (131 cases, 531 runs), tests.log; suites.log: semantics all binaries (47, 39, 25, 5, 15, 17, 31, 3, 50, 25, 23, 11, 20, 30, 12, 53, 2, 1, 0 passed), rules `--lib oracle::` 31, check_for 38, source_cases 18; unit.log: docs_contents/manual_pages/design_cases 11 passed; precheck.log against 4d14a1055: commit/text/check/clippy/rules/tests ok, results FAILED only with the 331 untold programs of the batch 302 trial base (none of T1190, the same base red recorded by T1188/T1191/T1226/T1227/T1269). Precheck against f8501f036 was ok. Logs in `selfcheck/T1190-logs/`.

## Notes for others

Files which T1190 will change and koopa-rs-t1194-sql changes too: design/procobol-host-variables.md, docs/evidence/sql.md, and in en, zh and ja docs/using/input/sqlca.md and docs/dialects/compatibility/README.md. No product source is shared: T1190 is in semantics/src/pro_cobol.rs and lib.rs, which that worktree does not change.

## Affected

With `--sql oracle:8.0.5` to `oracle:11.2` a program whose SQL uses an item with JUSTIFIED ran and stops before the run (PCB-00214). What to do: an item without the clause in the SQL: MOVE to it before what is sent, and back by its length, with the tests for no row, NULL and an empty text; or the version 12.1 where that is the precompiler. Without a version and from 12.1 on nothing changes. Guide in en, zh, ja: `selfcheck/T1190-guide.md`.

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
- 2026-12-30 19:33 → 2026-12-30 20:06 feasibility-checker (corrections of the designs, T1190, T1193 and T1195 together)
- 2026-12-30 20:12 → 2026-12-30 20:21 feasibility-checker
- 2026-12-30 20:22 → 2026-12-30 20:25 procobol engineer (code, stopped at the design)
- 2026-12-30 20:26 PM, decided: G1 as proposed (only varStatement and arraylenStatement are exempt; rows PHV-424, 432). G2 as proposed (the clause counts only where copy_of is empty; typed groups and SAME AS in PHV-426). The message names the item as its entry has it, with the group behind OF, and the statement; one message for each entry, so two for a group with one item from a copybook and one with JUST. The code goes on meanwhile.
- 2026-12-30 20:26 → 2026-12-30 21:10 procobol engineer (code, by the decision above; part of it waiting for the local line)
- 2026-12-30 20:27 → 2026-12-30 20:44 feasibility-checker (G1, G2; 12 min of it waiting for the local tests)
- 2026-12-30 20:57 → 2026-12-30 21:11 feasibility-checker (R11 to R13, B6)
- 2026-12-30 22:47 → 2026-12-30 23:20 procobol-engineer (33 min)
- 2026-12-30 23:36 → 2026-12-30 23:50 procobol-engineer (14 min)
- 2026-12-30 23:52 → 2026-12-30 23:57 procobol-engineer (5 min)
- 2026-12-31 00:00 → 2026-12-31 00:02 procobol-engineer (2 min)
- 2026-12-31 00:01 → 2026-12-31 00:07 procobol-engineer (6 min)
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
