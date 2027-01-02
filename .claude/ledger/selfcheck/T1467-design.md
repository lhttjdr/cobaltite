# T1467 design: the case-state gate, the smoke on main, and the task-work lines

Incident 2027-01-02 (T1460-2): design commit `45c5711b61` added the executable rows STF-441..463 to
`apps/cobaltite-cli/tests/strings_cases.txt` and `design/cases/strings-functions.tsv` marked `java right` / `java yes`
for Java code that was not in the tree. Main was red (`strings_cases`, `three_ways`) until `70c5bf98d0` marked the
rows with main's Java state (`wrong` + `--- seen`, `refused` + `--- not yet <words>`). The rule is already in
`.claude/rules/testing.md` ("Design commits touch only `design/` pages and the brief; executable case files ... belong to
the code task, or carry `not-yet(<way>)` on every way the tree does not satisfy today"). This design makes the rule
enforceable without a build, and gives the push a cheap smoke on main.

What the tree does today (selfcheck/T1467-logs/today.log, today_lookalikes.log): on `45c5711b61` the old gate `ways.py`
reports 0 errors (it only asks whether the test source calls `java`), and `precheck.py mapped` would run the changed
cases, but the design commit was made on main and no precheck ran. On `72de561c87` (round 2, green) `ways.py` also
reports 0 errors and the cases STF-464/465 are new with `run right compiled right java refused`. On `5e0a50f8ee` (a unit
fix of case programs, green) the case bodies change and the marks stay right. Valid look-alikes pass today:
`371dbddf04` and `480b7ce95` (code + case files, `--no-tests`), `25963ff99b` (row-only tools change, no executable case
file), `a2427364d3` (a change of `tests/compile/*.cbl`; mapped gives its compile line), `a28e49a93d` (a design/cases
row only; mapped gives its `case` line). All are in the two logs.

## Decisions

- **D1 — a design change is a commit, not a range.** Each commit of `base..head` is judged on its own (`git rev-list
  --reverse base..head`, diff against its first parent), with its own files and its own subject. A commit is a *design
  commit* when it changes no product code under `crates/` or `apps/` and either changes a path under
  `.claude/ledger/selfcheck/` or has a subject starting with `Design`. Product code is any changed path under
  `crates/`, `apps/` (outside executable case files), `vendor/`, or named `Cargo.toml` or `Cargo.lock`, that is not a
  `*.md`; an executable case file is every file under `(crates|apps)/<pkg>/tests/` except test code `*.rs` and
  Markdown pages `*.md` (`executable_case_file` below). A unit-test fix of case programs (`5e0a50f8ee`) changes neither product code nor
  selfcheck and has a subject `T1351 unit: ...`: it is not a design commit. A range with a Design commit and a later
  unit-fix commit is judged twice: the Design commit by R3, the unit fix not (PCK-043); a sneaky design row hidden
  behind an earlier Design commit is still caught because each commit carries only its own paths. A code commit
  (`371dbddf04`, `480b7ce95`), a row-only tools change (`25963ff99b`), a commit adding a design/cases row only
  (`a28e49a93d`, no selfcheck and subject not Design) and the fix commit `70c5bf98d0` are not design commits.
- **D2 — the gate refuses only what is certain.** The marks of a `*_cases.txt` block are read from its facts line
  (`case_parts`, D4): `--- status ...`, `--- run ...` or `--- dialect ...` (`plain_write_cases.txt` has
  `--- dialect MF run n/a compiled n/a java n/a told 19 21` in all 203 blocks); a `--- not yet` line or a
  `--- ways` line is never a facts line. For a design commit the gate refuses any changed case that claims
  the tree does the expected result (`right`/`yes` in a `*_cases.txt` facts line, `"state": "holds"` in a
  `*_cases.json` row) when the commit's parent tree does not already have that same case id with that way
  `right`/`yes`/`holds` and the same program body. A new case, an upgraded way, or a changed body therefore fails: the
  text gate cannot show that the tree satisfies it, and a design commit cannot add code. Not-yet shapes are excluded
  and pass: `refused`, `no`, `wrong`, `stops`, `open`, `?`, `n/a`, `read` in a case, `"state": "wrong"` in JSON, row
  cells `no`/`defect`. The remedy is tried in `rule-against-rows.log`: mark every unsatisfied way with what the tree
  gives today (`PCK-003`, `PCK-005`, `PCK-006`, `PCK-011`), or land the executable case file with the code task, a
  change that has product code (`PCK-021`).
- **D3 — `--no-tests` is refused only when the tests are the state check.** `text_checks(change, is_batch,
  no_tests)` refuses `--no-tests` when the change touches an executable case file **and** has no product code anywhere
  in the range. A change with product code (a code task, a batch merge, a `--no-tests` run on the merged tree) passes;
  a row-only tools change (`design/cases/*.tsv` + `tools/dev/`, `25963ff99b`) passes because a design/cases row is not
  an executable case file; a design commit that only marks not-yet rows in a case file is refused by `--no-tests`
  (PCK-034's fixture: a new refused case with `--- not yet` and a row no/no/no: 1 guard error naming the file) and
  passes the whole gate without the flag (0 errors) because its changed cases are run by the tests step (`PCK-029`,
  `PCK-030`). The guard error is a `text_checks` error: `precheck.py text` exits 1 (`sys.exit(1 if found else 0)`),
  `precheck.sh`'s `step text` fails (`gate=FAILED`), runs none of check, clippy, rules, results or tests, prints
  `precheck of ...: FAILED: text` and exits 1 on its last line `[ "$result" = ok ]`.
  The mapped plan already has the `case` lines for changed case tables and rows and the `cargo` lines for changed
  program folders (`PCK-033`, `PCK-035`, `PCK-036`); `case-state` prints the commands for the push smoke.
- **D4 — one place reads a case, one predicate names an executable case file.** `ways.py` already reads the ways of a
  case (`ways_of_case`); it gains `case_parts(block)` and `ways_of_case` calls it. `case_parts` takes the facts line
  from the first leading `--- ` line (those directly after the title, before the first line not starting `--- `) that
  matches `\b(run|compiled|java|check|graph) (\S+)` and is not a `--- not yet ...` line and not a `--- ways ...`
  line. It reads `--- status ...`, `--- run ...` and the `--- dialect ...` line of all 203 `plain_write_cases.txt`
  blocks (149 `{run n/a, compiled n/a, java n/a}`, 50 `{run refused, compiled n/a, java n/a}`, 4
  `{run yes, compiled n/a, java n/a}`), and reads no mark from `--- not yet (run) k is not a program, and a run
  starts ...` (today's `ways_of_case` marks `{'run': 'starts'}` on DBL-026/037/043/095; with `case_parts` `{}`) nor from
  `--- ways run compile`. `ways_of_case` keeps its answer for every other block and `ways.py`'s whole-table output is
  unchanged (122 errors, 441 notes on main, measured). `tests-for.py` holds the one predicate `executable_case_file(path)`. The row↔program agreement is checked only for a changed row and a changed
  program of the **same case id** in the **same commit** (a row with parts in two tables is not joined by prefix
  here), because the table tests (`the_table_has_the_cases`, `rows_and_programs`, `table_and_cases`) already check
  every row against its programs.

## The gate (`tools/dev/precheck.py`, called by `text_checks`)

`executable_case_file(path)` in `tools/dev/tests-for.py` (imported by `precheck.py` through `ways` as today):

```python
TEST_FOLDER = re.compile(r"(?:crates|apps)/[^/]+/tests/")
def executable_case_file(path):
    return bool(TEST_FOLDER.match(path)) and not path.endswith((".rs", ".md"))
```

Every file under a crate's or app's `tests/` is case data: the `*_cases.txt` and `*_cases.json` tables, the program
lists (`evaluate_when_programs.txt`, `floating_moves.txt`, `external_float_refusals.txt`, `mq/cases.txt`,
`scan/check.txt`), the program and expectation folders `compile/`, `flow/controls/`, `flow/programs/`, every folder
under `graph/` (`calls`, `cics`, `control`, `copybooks`, `data`, `definitions`, `embedded`, `files`, `incremental`,
`layout`, `mq*`, `sql`, `structure`, `text`, `cases/*`), `inline/`, `usage-bytes/`, `settings/` (programs, `.toml`
configs, `ITEMIN`, `expected/`), `oracle/`, `oracle-sjis/`, `oracle-refused/`, `oracle-statements/`,
`oracle-samples/`, `oracle-defects/`, `reads/`, `nist/`, `three_ways/*.tsv`, `oracle-samples`, the crate test data
folders (`crates/cobaltite-cobol/tests/data`, `crates/cobaltite-interp/tests/pcw`, `crates/cobaltite-parser/tests/
copybooks`, `micro_focus`, `diagrams`, `crates/cobaltite-semantics/tests/understood`, `forms`,
`crates/cobaltite-plsql/tests/*`, `crates/cobaltite-rules/tests/*`, ...). Only `*.rs` (the test code, which can call
new library items) is product code and not an executable case file. A Markdown page under a test folder is neither
product code nor an executable case file: `apps/cobaltite-cli/tests/oracle-defects/README.md` and
`crates/cobaltite-parser/tests/diagrams/README.md` are the two on main, and `tests-for.py`'s `Needed.look` (line 803,
`path.endswith(".md")`, before the test-folder branch at 805) routes them to `page()` (`cargo test -p cobaltite-rules
--test docs_contents`), not `data()`. A change touching only such a page has `touches_case` false, is not a design
change (no selfcheck path, subject not `Design`), is allowed with `--no-tests` (no guard error), and `case-state`
prints `case-state: ok (no executable case file changed)` (`PCK-041`, `PCK-032`). `tools/dev/*.py` and
`design/cases/*.tsv` are not executable case files either. `tests-for.py`'s `Needed.data` already maps every case file
to the test which runs it and `mapped` already prints its line (`PCK-035`, today_lookalikes.log).

New functions, in `tools/dev/precheck.py`:

- `product_code(path)`: `(path.startswith(("crates/", "apps/", "vendor/")) or path in ("Cargo.toml", "Cargo.lock")) and not executable_case_file(path) and not path.endswith(".md")`.
- `commits_of(change)`: `[Change(sha + "^", sha) for sha in git("rev-list", "--reverse", f"{change.base}..{change.head}").split()]`
  (each commit against its first parent; the uncommitted synthetic commit of `with_uncommitted()` is one of them,
  subject `not committed yet`).
- `design_change(change, subject)`: `not any(product_code(p) for p in change.files) and (any(p.startswith(".claude/ledger/selfcheck/") for p in change.files) or subject.startswith("Design"))`.
- `touches_case(change)`: `any(executable_case_file(p) for p in change.files)` (design/cases rows do not count).
- `case_state_checks(change, no_tests=False)` → list of error lines; called at the end of `text_checks` (before the
  step returns; `text_checks(change, is_batch=False, no_tests=False)`). It runs R1, R2 and (when `design_change`)
  R3 on each commit of `commits_of(change)`, commits in chronological order and changed blocks and rows in file
  order; then the no-tests check once over the whole `change`.

The parser `case_parts(block)` in `ways.py`:
- The leading lines are those directly after the title `=== <id> ...` up to the first line which does not start with
  `--- `.
- facts line = the first leading line matching `\b(run|compiled|java|check|graph) (\S+)` that is not a
  `--- not yet ...` line and not a `--- ways ...` line; `marks` = `{"run": "yes", **found}`, with today's
  `compiled no` → `refused` rule when `java refused` (as `ways_of_case` today). It reads `--- status ...` (41
  files), `--- run ...` (`strings_cases.txt`, `arithmetic_cases.txt`) and `--- dialect ...` (all 203 blocks of
  `plain_write_cases.txt`: `--- dialect MF run n/a compiled n/a java n/a told 19 21` → `{run n/a, compiled n/a,
  java n/a}`). It reads nothing from `--- not yet (run) k is not a program, and a run starts ...` (DBL-026/037/043/095:
  `{'run': 'starts'}` today, `{}` new) nor from `--- ways run compile` (`program_headers_cases.txt`). A block with no
  such leading line (e.g. `--- status 0` alone) has `facts` None and `marks {}`: 638 blocks on main, counted as blocks
  in file order: 204 `host_variable_cases.txt`, 117 `debugging_lines_cases.txt`, 245 `program_headers_cases.txt`, 72
  `screen_cases.txt`. `program_headers_cases.txt` has 48 distinct ids repeated over 245 `=== ` blocks (`STR-422` 59
  times, `STR-419` 15, `STR-414` 10, ...); `program_headers.rs:35` splits on `=== ` and pushes every block, so all 245
  are real blocks.
- `not_yet` = all lines `--- not yet <rest>`: `(<way>[ 255]) <words>` → `(way, words)`, else `(None, rest)`.
- `body` = the block lines without the title, the facts line, every `--- not yet ...` line, and the lines of a
  `--- seen` or `--- today` section (that line up to the next line starting `--- `); `\r\n`→`\n`, right-stripped.
  Two bodies are compared exactly.
- family: right for `strings_cases.txt` and `arithmetic_cases.txt` (marks `right`/`wrong`/`refused`/`?`); yes for
  every other `*_cases.txt`; json for `*_cases.json` (row `state` must be `holds` or `wrong`; solid = `holds`;
  body = `json.dumps({k: v for k, v in row.items() if k != "state"}, sort_keys=True, ensure_ascii=False)`).

Blocks are an ordered list of `(id, block)` pairs in file order; the parser never keys them by id. A parent block and
a commit block are paired by **id and occurrence index in file order**: the k-th block of id X in the parent is paired
with the k-th block of X in the commit (a `*_cases.json` row: by id and occurrence in array order). A block is
*changed* when its text (JSON row) differs from its paired parent block or has no parent counterpart (the id is new,
or it is an extra occurrence of an existing id). A parent occurrence with no commit counterpart is a *removed* block;
it has nothing to check and gives no error. If an earlier occurrence of a repeated id is removed, the later occurrences
shift down and are paired with the earlier parent block, so they count as changed unless the shifted block is
byte-identical to its new paired parent block (removing an identical duplicate counts as unchanged); conservative:
a design commit that removes an earlier duplicate whose successor claims right is refused; land the removal with
the code task). Repeated
ids are real: `program_headers_cases.txt` 245 blocks / 48 ids, `library_cases.txt` 140 / 134,
`library_text_cases.txt` 108 / 107. Changing the first of two blocks that share an id is therefore compared with the
parent's first block, not dropped and not compared with the last block of that id (`PCK-047`, `PCK-048`, `PCK-049`).
The changed rows of `design/cases/*.tsv` are those whose cells differ or whose id is new.

Checks on the changed blocks of a commit and the changed rows:

- **R1 structure** (always, for every changed `*_cases.txt` block that has a facts line, so `marks` non-empty; a
  block with `marks {}` is skipped by R1): the marks of a right-family block are in
  `right wrong refused ?`; of a yes-family block in `yes no wrong refused stops open n/a read not looked at unknown`;
  of a JSON row `state` in `holds wrong`. In a file that uses `--- not yet` lines or is right-family: for every way
  in run/compiled/java with mark in `refused no stops`, there is a `--- not yet` line for it (general or `(<way>)`)
  with two words or more, and every `--- not yet` line (way not check/graph) is for a way that refuses. (No `seen`
  rule here: `strings_cases.rs` asserts `--- seen` for `wrong` at run time.) The skip of blocks with `marks {}` is the
  rule, not a hidden branch: the 16 `debugging_lines_cases.txt` blocks with `--- not yet` lines and no ways (DBL-025,
  DBL-026, DBL-037, DBL-043, DBL-095, DBL-126..130, DBL-132, DBL-134..136, DBL-138, DBL-143; 20 not-yet lines) are
  skipped and give 0 faults (`PCK-037`); without the skip those 20 lines would be 20 faults (`PCK-044` fixture, model
  log `not_yet_lines_without_marks_would_be=20`).
- **R2 agreement** (a changed row and a changed block of the same id, lower-case, in the same commit; each changed
  block of that id is checked): row cell `yes` with block mark in `refused no ? not looked at n/a read` → error; row
  cell `no` with row state `ok` and block mark in `right yes` → error. Both cases, also when the block is unchanged
  and only the row changed (checked against each unchanged block of that id in the case tables the commit changed;
  case tables the commit did not touch are not read).
- **R3 tree today** (only when `design_change(commit, subject)`): for every way marked `right`/`yes` (JSON `holds`)
  the paired parent block (same id and occurrence index) must exist, have the same body, and have that way
  `right`/`yes` (JSON `holds`). Every way marked otherwise is excluded. A JSON row `holds` with a changed body or
  upgraded from `wrong` fails (`PCK-038`, `PCK-039`); an extra occurrence of an id claiming right is new and fails
  (`PCK-049`).
- **no-tests** (once per range, when `no_tests=True`): when `touches_case(change)` and `not any(product_code(p) for p
  in change.files)`, one error naming the executable case files.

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

`{why}` is `the case is new`, `its program or expectation changed`, or `the base tree has it {base_mark}` (for JSON
`{base_mark}` is `wrong`); `{files}` is the sorted executable case file paths joined by `, `. The order is per commit:
R1, R2, R3 per changed block, rows in file order; then the no-tests error; no program and no build runs before a fault
(`text` gates `check`, `clippy`, `rules`, `results`, `tests` as today). The no-tests error is a `text_checks` error:
`precheck.py text` exits 1, `precheck.sh`'s `step text` fails with `gate=FAILED`, prints `... FAILED: text` and exits 1
on its last line, running no check, clippy, rules, results or tests (`PCK-034`).

## The subcommands, the plan and the smoke

- `precheck.py text <base> [--batch] [--no-tests]`: `--no-tests` is passed by `precheck.sh` when it runs with
  `--no-tests` (`main` accepts it for `text` only); `text_checks` then calls the no-tests check. `precheck.sh` line 211
  becomes `step text python3 "$here/precheck.py" text "$base" "${batch[@]}" $([ $tests = 0 ] && echo --no-tests) || gate=FAILED`.
- `precheck.py case-state <base> [--needs-run]`, on committed `HEAD` (`Change(base, "HEAD")`):
  - `--needs-run`: exit 1 (print `touches case files`) when `touches_case(change)`, else exit 0.
  - Without it: when `touches_case(change)` is false, print `case-state: ok (no executable case file changed)` and exit 0.
    Otherwise run `case_state_checks(change)` (each commit, R1/R2/R3). With errors: print them and
    `case-state: FAILED (<n> faults)` and exit 1. Without errors:
    - when any path in the range is `product_code`: print `case-state: ok (<n> executable case files changed; code in
      the range: the tests step and the full test cover them)` and no `run:` line; exit 0.
    - otherwise print one `run:` line per plan line of `mapped(change)`:
      - kind `case`: `run: COBALTITE_CASES=<a> cargo test --locked -p <crate> --test <b> -- <c>` (without
        `COBALTITE_CASES=<a> ` when `a` is `-`);
      - kind `cargo` or `cargo-env` whose `a` starts with `--test ` and does not name `three_ways`:
        `run: <env> cargo test --locked -p <crate> <a>` (no `<env> ` when `env` is `-`);
      - kinds `python`, `skip`, whole-crate `cargo` lines (`a` without `--test`) and `three_ways` lines print
        nothing.
      Then `case-state: ok (<n> case ids changed; run the lines above on the built tree)` when there is a `case` line
      (`n` = distinct ids for which `a` is not `-`), or `case-state: ok (<m> executable case files changed; run the
      lines above on the built tree)` when only program folders changed (PCK-035, PCK-042). Exit 0.
- `mapped` is unchanged: a change of a `*_cases.txt`, a `*_cases.json`, a `design/cases/*.tsv` row or a program in
  `tests/compile`, `tests/graph/cases`, `tests/flow/programs` already gives `case`/`cargo` lines (today.log,
  today_lookalikes.log). The code task pins this with `PCK-033`, `PCK-035`, `PCK-036`.
- The push checklist (claims widened by the PM for T1467-2):
  - `.claude/agents/merge-tester.md` step 5: note `before=$(git rev-parse origin/main)` just before
    `git push origin main`; after the push, on main, run `python3 tools/dev/precheck.py case-state "$before"`. A fault:
    fix main at once (mark the case with what the tree gives today, or move the executable rows to the code task's
    commit) and push the fix. Each commit of a batched push is judged on its own. Each `run:` line: run it once on the
    machine which has the build (before `down`) or with `tools/dev/pool-run.sh any <worktree> '<command>'`; a red
    command is reported at once.
  - `.claude/skills/ec2-round/SKILL.md` §2 push bullet (line 32), after the sentence which ends `every review passed`:
    `After the push, on main, `python3 tools/dev/precheck.py case-state <the commit which was origin/main before it>`
    must pass, and each `run:` line it prints is run once before the machines are ended (skill `task-work`, "Case
    files and the design").`
  - `.claude/rules/git-and-merging.md`, section "Pushing", one bullet after "A batch whose full suite passed":
    `After the push, run on main `python3 tools/dev/precheck.py case-state <the commit pushed before>`: a design
    commit pushed without its code fails here, and the `run:` lines it prints are run once.`

## The task-work SKILL.md lines (this design commit)

In `.claude/skills/task-work/SKILL.md`, after the paragraph of "Case table before the code" (`Measure what a real Oracle
or cobc can answer ...`), the subsection (corrected for the round-3 conditions):

```
### Case files and the design

- An executable case file is every file under `(crates|apps)/<pkg>/tests/` except the test code `*.rs` and the Markdown pages `*.md`: the
  `*_cases.txt` and `*_cases.json` tables, the program and expectation folders (`tests/compile`, `flow/programs`,
  `flow/controls`, every folder under `graph/`, `inline`, `usage-bytes`, `settings`, `oracle*`, `oracle-statements`,
  the crate test data folders) and their lists and fixture configs. A design commit never lands an executable case
  file with a way marked `yes`/`right` (`"state": "holds"`): those rows belong to the code task's commit, or the
  design change carries them only in the not-yet shape, as the tree answers today — row `no`/`defect`; case
  `refused` + `--- not yet <words>`, `wrong` + `--- seen <shown>`/`--- today`, or `state`: `wrong` in JSON. A new
  case whose `run`/`compiled` is right today still goes in the code task's commit. `python3 tools/dev/precheck.py
  text <base>` refuses anything else (each commit is judged on its own).
- A design whose rows or case programs change includes one row-vs-tree run: run the changed cases once with the tree
  (`COBALTITE_CASES=<ids> cargo test --locked -p <crate> --test <target> -- <functions>`, as
  `python3 tools/dev/precheck.py cases <base>` gives it; in the pool with `pool-run.sh`) and put the raw output in
  `selfcheck/T####-logs/row-against-tree.log`. The marks say what the tree does today; the page says what it must do.
- `precheck.sh --no-tests` is refused when the change touches executable case files and has no product code under
  `crates/` or `apps/`: the changed cases are the state check. A code change, a batch merge and a row-only change
  (`design/cases/*.tsv` + `tools/dev/`) may use it. `python3 tools/dev/precheck.py case-state <base>` runs the gate
  over a committed range (commit by commit) and prints the `run:` lines which run the changed cases.
```

## The code task's deliverables

- `tools/dev/ways.py`: `case_parts(block)` as above (facts line from the leading `--- ` lines, excluding
  `--- not yet`/`--- ways`; `compiled no` → `refused` when `java refused`); `ways_of_case(program)` keeps its answer
  for every block but DBL-026/037/043/095, built on `case_parts`.
- `tools/dev/tests-for.py`: `executable_case_file(path)` as above (every file under `(crates|apps)/tests/` except
  `*.rs` and `*.md`).
- `tools/dev/precheck.py`: `commits_of`, `design_change(change, subject)`, `touches_case`, `product_code`,
  `no_tests_guard`; the functions and messages above; R1/R2/R3 per commit and the no-tests check in
  `case_state_checks`; the `case-state` subcommand and `--needs-run`; `--no-tests` for `text`; the header comment of
  `precheck.sh` and `precheck.py` names the new check.
- `tools/dev/precheck.sh`: pass `--no-tests` to `text` when `$tests = 0`; nothing else.
- `tools/dev/precheck_test.py`: one test for each PCK row's named test (see `selfcheck/T1467-cases.tsv`, 50 rows),
  built on temp git repositories as `Uncommitted` and `Guide` are today (multi-commit ranges for `PCK-043`), and one
  whole-tree structure scan (`test_the_real_case_tables_are_clean`, 0 faults, over all 13,580 blocks: 638 blocks
  without facts = 204 host_variable + 117 debugging_lines + 245 program_headers + 72 screen, 16 debugging lines
  blocks / 20 not-yet lines, 203 plain_write dialect facts lines). New named tests: `test_a_block_without_a_facts_line_is_skipped`
  (`PCK-044`), `test_a_dialect_facts_line` (`PCK-045`: the `--- dialect` facts line marks; `PCK-046`: upgrade `run n/a`
  → `run yes` is a tree-today fault), `test_duplicate_ids_are_paired_by_occurrence` (`PCK-047`: two blocks of one id in
  `strings_cases.txt`, the first block's body changes keeping right marks → 3 tree-today errors; `PCK-048`: yes-family
  duplicate-id look-alike, the first block's body changes with `no` marks and `--- not yet` → 0 errors; `PCK-049`: an
  extra occurrence of an existing id claiming right is new → 3 errors, removing the trailing duplicate → 0 errors),
  `test_structure_of_a_case` (`PCK-050`: a general `--- not yet` line with no refusing way → 1 error),
  `test_json_and_mark_vocabulary` (`PCK-017`: yes-family and right-family vocabulary words),
  and `test_case_state_command` (`PCK-032`) also runs a range changing only the two `**/tests/**/README.md` pages.
  `tools/dev/tests_for_test.py`:
  `test_executable_case_files_survey_the_test_folders` (`PCK-041`: 22 true samples and 9 false samples including both
  Markdown pages).
- `tools/dev/ways_test.py`: `case_parts` (facts including `--- dialect`, not-yet with and without way, `--- ways` not
  read, body without seen/not-yet, JSON row).
- `design/precheck.md` + `design/cases/precheck.tsv` (in the same commit as the code, because `design_cases` requires
  every named test to exist): the page links the table, has the heading `The gate`, describes D1–D4, the three rules,
  the no-tests condition and the messages, and the `case-state` lines; the table is `selfcheck/T1467-cases.tsv`
  copied unchanged: the 9 columns `id situation expected source run compiled java test state`, source
  `ours: design/precheck.md, "The gate"` in every row, `n/a n/a n/a` for run/compiled/java (script rows), state `ok`,
  no ledger task id in any cell (50 rows).
- `design/tests-for.md:25`: states that `precheck.py text` adds the case-state gate (R1/R2/R3, the `--no-tests`
  guard) and that `case-state` and `mapped` work as above; claims widened by the PM to include it.
- the checklist lines above (`.claude/agents/merge-tester.md`, `.claude/skills/ec2-round/SKILL.md`,
  `.claude/rules/git-and-merging.md`).

## What changes for programs and commands today

- No COBOL program changes; no way's result changes.
- Refused now (remedies tried in `rule-against-rows.log`): a design commit (D1, per commit) marking a case way
  `right`/`yes`/`holds` where its parent tree has no same id, body and way (`45c5711b61`: 69 errors; `72de561c87`: 4
  errors for STF-464/465 `run`/`compiled` — they go in the code task's commit; JSON body change `PCK-038`, upgrade
  `PCK-039`); a design commit with R1/R2 faults; and `precheck.sh --no-tests` on a change with no product code that
  touches an executable case file (design change, unit fix, docs+case change; `PCK-034`, `PCK-042`).
- Still pass (look-alikes, tried in `rule-against-rows.log`): `70c5bf98d0` (fix commit, downgrade only),
  `5e0a50f8ee` (unit fix; `case-state` prints its `run:` line), `371dbddf04` and `480b7ce95` (code + case, `--no-tests`
  allowed), any change with product code; `25963ff99b` (row-only tools change, `--no-tests` allowed); a range with a
  Design commit and a unit-fix commit (judged per commit, `PCK-043`); a design commit touching a program folder
  (`tests/inline/a.cbl`: executable case file, no R3 fault, no-tests refused, `run:` lines from `mapped`);
  not-yet-only new cases (`PCK-003`, `PCK-011`, `PCK-013`); a block with a `--- not yet` line and no facts line
  (`PCK-044`); a new `plain_write` block with `--- dialect ... run n/a ...` (`PCK-045`); a yes-family duplicate-id
  look-alike (`PCK-048`: two blocks share `DAT-001`, the first body changes with `no` marks and `--- not yet` → 0
  errors); a removed trailing duplicate (`PCK-049` → 0 errors); a change of one
  `tests/.../README.md` (`PCK-041`: not a case file, not product code, `--no-tests` allowed, `case-state` says no
  executable case file changed).
- Limits: R1 does not check `--- seen` (the case tests do); R1 skips a block with no facts line (marks `{}`), so its
  not-yet lines are not checked; the facts line must be among the leading `--- ` lines; the right/yes family is
  recognized by the two file names `strings_cases.txt` and `arithmetic_cases.txt`; program folders have no marks, so
  the text gate only requires them to be run (`mapped`/`case-state`) and the skill's row-vs-tree run; a `*.md` page
  under tests is not an executable case file; a design commit that omits
  `.claude/ledger/selfcheck/` and has no `Design` subject is not recognized as a design commit (the skill requires
  the selfcheck); a design commit that changes only `*.rs` test code is product code and not a design commit;
  pairing by occurrence index makes a leading removal of one occurrence of a repeated id count the later occurrences
  as changed (a design commit that only removes an earlier duplicate whose successor claims right is refused).
