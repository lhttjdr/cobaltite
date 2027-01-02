# T1467 design: the case-state gate, the smoke on main, and the task-work lines

Incident 2027-01-02 (T1460-2): design commit `45c5711b61` added the executable rows STF-441..463 to
`apps/cobaltite-cli/tests/strings_cases.txt` and `design/cases/strings-functions.tsv` marked `java right` / `java yes`
for Java code that was not in the tree. Main was red (`strings_cases`, `three_ways`) until `70c5bf98d0` marked the
rows with main's Java state (`wrong` + `--- seen`, `refused` + `--- not yet <words>`). The rule is already in
`.claude/rules/testing.md` ("Design commits touch only `design/` pages and the brief; executable case files ... belong to
the code task, or carry `not-yet(<way>)` on every way the tree does not satisfy today"). This design makes the rule
enforceable without a build, and gives the push a cheap smoke on main.

What the tree does today (selfcheck/T1467-logs/today.log): on `45c5711b61` the old gate `ways.py` reports 0 errors
(it only asks whether the test source calls `java`), and `precheck.py mapped` would run the changed cases, but the
design commit was made on main and no precheck ran. On `72de561c87` (round 2, green) `ways.py` also reports 0 errors and
the cases STF-464/465 are new with `run right compiled right java refused`. On `5e0a50f8ee` (a unit fix of case programs,
green) the case bodies change and the marks stay right. All four are in `today.log`.

## Decisions

- **D1 — a design change.** A change is a *design change* when it changes no product code under `crates/` or `apps/`
  and it is the design step's commit: a changed path under `.claude/ledger/selfcheck/`, or a commit subject in
  `base..head` that starts with `Design`. Product code under `crates/` or `apps/` is any changed path there that is
  not an executable case file and not `*.md`; `vendor/`, `Cargo.toml` and `Cargo.lock` count too. A unit-test fix of
  case programs (`5e0a50f8ee`) changes neither code nor selfcheck and has a subject `T1351 unit: ...`: it is not a
  design change, its changed cases are run by precheck's tests step, and the smoke prints the command to run them.
- **D2 — the gate refuses only what is certain.** For a design change the gate refuses any changed case that claims
  the tree does the expected result (`right`/`yes` in a `*_cases.txt` facts line, `"state": "holds"` in a
  `*_cases.json` row) when the base tree does not already have that same case id with that way `right`/`yes`/`holds`
  and the same program body. A new case, an upgraded way, or a changed body therefore fails: the text gate cannot show
  that the tree satisfies it, and a design change cannot add code. Not-yet shapes are excluded and pass: `refused`,
  `no`, `wrong`, `stops`, `open`, `?`, `n/a`, `read` in a case, `"state": "wrong"` in JSON, row cells `no`/`defect`.
  The remedy is tried in `rule-against-rows.log`: mark every unsatisfied way with what the tree gives today
  (`PCK-003`, `PCK-005`, `PCK-006`, `PCK-011`), or land the executable case file with the code task, a change that has
  code under `crates/` or `apps/` (`PCK-021`).
- **D3 — the state check runs where the change is not a design change.** A change touching executable case files
  without code that is not a design change (a unit-test fix, a test-only change) is not refused by the text gate; its
  changed cases must run: `precheck.sh` refuses `--no-tests` for such a change, the mapped plan already has its `case`
  lines (`PCK-033`), and `case-state` prints the `run:` commands for the push smoke.
- **D4 — one place reads a case.** `ways.py` already reads the ways of a case (`ways_of_case`); it gains
  `case_parts(block)` and `ways_of_case` calls it. `tests-for.py` holds the one predicate `executable_case_file(path)`
  (which files hold programs a test runs); `precheck.py`'s gate and plan ask it. The row↔program agreement is checked
  only for a changed row and a changed program of the **same case id** in the same change (a row with parts in two
  tables is not joined by prefix here), because the table tests (`the_table_has_the_cases`, `rows_and_programs`,
  `table_and_cases`) already check every row against its programs.

## The gate (`tools/dev/precheck.py`, called by `text_checks`)

`Case` in `Change` gains `self.subjects = git("log", "--format=%s", f"{self.base}..{self.head}").splitlines()`
(empty for the synthetic uncommitted commit of `with_uncommitted()`).

New functions, in `tools/dev/precheck.py`, using `ways.case_parts` and `ways.tests_for.executable_case_file`:

- `executable_case_file(path)` (`tests-for.py`): `re.fullmatch(r"(?:crates|apps)/[^/]+/tests/(?:.*/)?\w+_cases\.(?:txt|json)", path)`,
  or one of `apps/cobaltite-cli/tests/evaluate_when_programs.txt`, `floating_moves.txt`,
  `external_float_refusals.txt`, or under `apps/cobaltite-cli/tests/compile/`, `graph/cases/`, `flow/programs/`,
  `oracle-statements/`.
- `product_code(path)`: `(path.startswith(("crates/", "apps/", "vendor/")) or path in ("Cargo.toml", "Cargo.lock")) and not executable_case_file(path) and not path.endswith(".md")`.
- `design_change(change)`: `not any(product_code(p) for p in change.files)` and
  (`any(p.startswith(".claude/ledger/selfcheck/") for p in change.files)` or `any(s.startswith("Design") for s in change.subjects)`).
- `touches_case(change)`: any changed path is `executable_case_file(p)` or `design/cases/*.tsv`.
- `case_state_checks(change, no_tests=False)` → list of error lines; called at the end of `text_checks` (before the
  step returns; `text_checks(change, is_batch=False, no_tests=False)`).

The parser `case_parts(block)` in `ways.py`:
- facts line = the first line after the title that starts with `--- status ` or `--- run ` and matches
  `\b(run|compiled|java|check|graph) (\S+)`; `marks` = `{"run": "yes", **found}` (as `ways_of_case` today). Lines
  `--- ways ...` (program_headers_cases.txt) are no facts line.
- `not_yet` = all lines `--- not yet <rest>`: `(<way>[ 255]) <words>` → `(way, words)`, else `(None, rest)`.
- `body` = the block lines without the title, the facts line, every `--- not yet ...` line, and the lines of a
  `--- seen` or `--- today` section (that line up to the next line starting `--- `); `\r\n`→`\n`, right-stripped.
  Two bodies are compared exactly.
- family: right for `strings_cases.txt` and `arithmetic_cases.txt` (marks `right`/`wrong`/`refused`/`?`); yes for
  every other `*_cases.txt`; json for `*_cases.json` (row `state` must be `holds` or `wrong`; solid = `holds`;
  body = `json.dumps({k: v for k, v in row.items() if k != "state"}, sort_keys=True, ensure_ascii=False)`).

Checks on the changed blocks (a block is changed when its text or JSON row differs from the base, or the id is new)
and the changed rows of `design/cases/*.tsv` (a row is changed when its cells differ or the id is new):

- **R1 structure** (always, for every changed `*_cases.txt` block): the marks of a right-family block are in
  `right wrong refused ?`; of a yes-family block in `yes no wrong refused stops open n/a read not looked at unknown`;
  of a JSON row `state` in `holds wrong`. In a file that uses `--- not yet` lines or is right-family: for every way
  in run/compiled/java with mark in `refused no stops`, there is a `--- not yet` line for it (general or `(<way>)`)
  with two words or more, and every `--- not yet` line (way not check/graph) is for a way that refuses. (No `seen`
  rule here: `strings_cases.rs` asserts `--- seen` for `wrong` at run time.)
- **R2 agreement** (a changed row and a changed block of the same id, lower-case): row cell `yes` with block mark in
  `refused no ? not looked at n/a read` → error; row cell `no` with row state `ok` and block mark in `right yes` →
  error. Both cases, also when the block is unchanged and only the row changed.
- **R3 tree today** (only when `design_change(change)`): for every way marked `right`/`yes` (JSON `holds`) the base
  block of the same id must exist, have the same body, and have that way `right`/`yes` (JSON `holds`). Every way
  marked otherwise is excluded.
- **no-tests** (when `no_tests=True`): when `touches_case(change)`, one error.

Exact error lines:

```
{path}: {id}: {way} is {mark}, and no `--- not yet <words>` line says why
{path}: {id}: {way} is {mark}, and its `--- not yet` line has one word only; give two words or more
{path}: {id}: a `--- not yet ({way})` line is for a way which is not refusing ({mark})
{path}: {id}: a `--- not yet` line is for no way which refuses
{path}: {id}: {way} is {mark}, not one of right wrong refused ?
{path}: {id}: {way} is {mark}, not one of yes no wrong refused stops open n/a read not looked at unknown
{path}: {id}: state {state} is not holds or wrong
{rowpath}: {id}: {way} yes, but its program says {way} {mark} in {casepath}
{rowpath}: {id}: {way} no, but its program says {way} {mark} in {casepath}
{path}: {id}: {way} is {mark}, but this design change (no code under crates/ or apps/) cannot make the tree satisfy it: {why}. Mark it with what the tree gives today (not yet: `{way} refused` + `--- not yet <words>`, or `{way} wrong` + `--- seen <shown>`), or land this case with the code task
{path}: {id}: {state}, but this design change (no code under crates/ or apps/) cannot make the tree satisfy it: {why}. Mark it wrong with what it shows, or land this case with the code task
this change touches executable case files ({files}); --no-tests would skip their state check: run the tests step, or the commands of precheck.py case-state <base>
```

`{why}` is `the case is new`, `its program or expectation changed`, or `the base tree has it {base_mark}`.
The order is R1, R2, R3 per changed block, rows in file order, then the no-tests error; no program and no build runs
before a fault (`text` gates `check`, `clippy`, `rules`, `results`, `tests` as today).

## The subcommands, the plan and the smoke

- `precheck.py text <base> [--batch] [--no-tests]`: `--no-tests` is passed by `precheck.sh` when it runs with
  `--no-tests`; `text_checks` then also calls the no-tests check. `precheck.sh` line 211 becomes
  `step text python3 "$here/precheck.py" text "$base" "${batch[@]}" $([ $tests = 0 ] && echo --no-tests) || gate=FAILED`.
- `precheck.py case-state <base> [--needs-run]`, on committed `HEAD` (`Change(base, "HEAD")`):
  - `--needs-run`: exit 1 (print `touches case files`) when `touches_case(change)`, else exit 0.
  - Without it: when `touches_case(change)` is false, print `case-state: ok (no executable case file changed)` and exit 0.
    Otherwise run `case_state_checks(change)` (R1, R2, R3 when the range is a design change). With errors: print them
    and `case-state: FAILED (<n> faults)` and exit 1. Without errors: if the range has no product code, print for each
    plan line of `cases_and_options(change)[0]` with target not `three_ways`/`--lib`:
    `run: COBALTITE_CASES=<ids> cargo test --locked -p <crate> --test <target> -- <functions>` (or without
    `COBALTITE_CASES=` when ids is `-`), then `case-state: ok (<n> case ids changed; run the lines above on the built
    tree)`; if the range has product code, print `case-state: ok (<n> executable case files changed; code in the range:
    the tests step and the full test cover them)` and no `run:` line. Exit 0.
- `mapped` is unchanged: a change of a `*_cases.txt`, a `*_cases.json`, a `design/cases/*.tsv` row or a program of
  `tests/compile`, `tests/graph/cases`, `tests/flow/programs` already gives `case`/`cargo` lines (today.log). The
  code task pins this with `PCK-033`, `PCK-035`, `PCK-036`.
- The push checklist (claims widened by the PM for T1467-2):
  - `.claude/agents/merge-tester.md` step 5: note `before=$(git rev-parse origin/main)` just before
    `git push origin main`; after the push, on main, run `python3 tools/dev/precheck.py case-state "$before"`. A fault:
    fix main at once (mark the case with what the tree gives today, or move the executable rows to the code task's
    commit) and push the fix. Each `run:` line: run it once on the machine which has the build (before `down`) or with
    `tools/dev/pool-run.sh any <worktree> '<command>'`; a red command is reported at once.
  - `.claude/skills/ec2-round/SKILL.md` §2 push bullet (line 32), after the sentence which ends `every review passed`:
    `After the push, on main, `python3 tools/dev/precheck.py case-state <the commit which was origin/main before it>`
    must pass, and each `run:` line it prints is run once before the machines are ended (skill `task-work`, "Case
    files and the design").`
  - `.claude/rules/git-and-merging.md`, section "Pushing", one bullet after "A batch whose full suite passed":
    `After the push, run on main `python3 tools/dev/precheck.py case-state <the commit pushed before>`: a design
    commit pushed without its code fails here, and the `run:` lines it prints are run once.`

## The task-work SKILL.md lines (this design commit)

In `.claude/skills/task-work/SKILL.md`, after the paragraph of "Case table before the code" (`Measure what a real Oracle
or cobc can answer ...`), a new subsection:

```
### Case files and the design

- A design commit never lands an executable case file (`apps/*/tests/*_cases.txt`, `*_cases.json`, the program folders
  `tests/compile`, `tests/graph/cases`, `tests/flow/programs`, `tests/oracle-statements`) with a way marked `yes`/`right`
  (`"state": "holds"`): those rows belong to the code task's commit, or the design change carries them only in the
  not-yet shape, as the tree answers today — row `no`/`defect`; case `refused` + `--- not yet <words>`, `wrong` +
  `--- seen <shown>`/`--- today`, or `state`: `wrong` in JSON. A new case whose `run`/`compiled` is right today still
  goes in the code task's commit. `python3 tools/dev/precheck.py text <base>` refuses anything else.
- A design whose rows or case programs change includes one row-vs-tree run: run the changed cases once with the tree
  (`COBALTITE_CASES=<ids> cargo test --locked -p <crate> --test <target> -- <functions>`, as
  `python3 tools/dev/precheck.py cases <base>` gives it; in the pool with `pool-run.sh`) and put the raw output in
  `selfcheck/T####-logs/row-against-tree.log`. The marks say what the tree does today; the page says what it must do.
- `precheck.sh --no-tests` is refused on a change touching executable case files: the changed cases are the state
  check. `python3 tools/dev/precheck.py case-state <base>` runs the gate over a committed range and prints the
  commands which run the changed cases.
```

## The code task's deliverables

- `tools/dev/ways.py`: `case_parts(block)` as above; `ways_of_case(program)` keeps its answer, built on `case_parts`.
- `tools/dev/tests-for.py`: `executable_case_file(path)`.
- `tools/dev/precheck.py`: `Change.subjects`; the functions and messages above; `case_state_checks` in `text_checks`;
  the `case-state` subcommand and `--needs-run`; `--no-tests` for `text`; the header comment of `precheck.sh` and
  `precheck.py` names the new check.
- `tools/dev/precheck.sh`: pass `--no-tests` to `text` when `$tests = 0`; nothing else.
- `tools/dev/precheck_test.py`: one test for each PCK row's named test (see `selfcheck/T1467-cases.tsv`), built on
  temp git repositories as `Uncommitted` and `Guide` are today, and one whole-tree structure scan
  (`test_the_real_case_tables_are_clean`, 0 faults). The test names are those of PCK-001..037.
- `tools/dev/ways_test.py`: `case_parts` (facts, not_yet with and without way, body without seen/not-yet, JSON row).
- `design/precheck.md` + `design/cases/precheck.tsv` (in the same commit as the code, because `design_cases` requires
  every named test to exist): the page links the table, describes D1–D4, the three rules and the messages; the table is
  `selfcheck/T1467-cases.tsv` with the header `id situation expected source run compiled java test state` and source
  `ours: design/precheck.md, "The gate"`.
- the checklist lines above (`.claude/agents/merge-tester.md`, `.claude/skills/ec2-round/SKILL.md`,
  `.claude/rules/git-and-merging.md`).

## What changes for programs and commands today

- No COBOL program changes; no way's result changes.
- Refused now (with the remedy tried in `rule-against-rows.log`): a design change (D1) marking a case way
  `right`/`yes`/`holds` where the base tree has no same id, body and way (`45c5711b61`: 69 errors; `72de561c87`: 4
  errors, STF-464/465 `run`/`compiled` — they go in the code task's commit); a design change with R1/R2 faults; and
  `precheck.sh --no-tests` on a change touching executable case files.
- Still pass: `70c5bf98d0` (downgrade only), `5e0a50f8ee` (unit fix, not a design change; `case-state` prints its run
  command), any change with code under `crates/` or `apps/`.
- Limits: R1 does not check `--- seen` (the case tests do); the right/yes family is recognized by the two file names
  `strings_cases.txt` and `arithmetic_cases.txt`; program folders have no marks, so the text gate only requires them
  to be run (mapped/case-state); a design commit that omits `.claude/ledger/selfcheck/` and has no `Design` subject is
  not recognized as a design change (the skill line requires the selfcheck).
