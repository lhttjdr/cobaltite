# Precheck: the case-state gate and the push smoke

## Purpose and limits

`tools/dev/precheck.py text` runs the case-state gate over every commit of a range, and
`precheck.py case-state <base>` runs the gate over a committed range and prints the commands which run the changed
cases; it is the smoke a push runs on main. The gate reads the diff and the parent tree only: it builds nothing and
runs no program. What the programs of a case really do is left to the tests step and the full test.

The cases are in [cases/precheck.tsv](cases/precheck.tsv).

## Parts

- `tools/dev/ways.py` `case_parts(block)` reads one `*_cases.txt` block: its facts line, marks, `--- not yet` lines,
  `--- seen` lines and body; `ways_of_case(program)` returns its marks.
- `tools/dev/tests-for.py` `executable_case_file(path)` is the one predicate for an executable case file.
- `tools/dev/precheck.py` holds `product_code`, `commits_of`, `design_change`, `touches_case`, `no_tests_guard`,
  `blocks_of`, `occurrences`, `structure_errors`, `commit_case_checks`, `case_state_checks` and `case_state`, and
  calls them at the end of `text_checks`. Its `mapped` plan is unchanged.
- `tools/dev/precheck.sh` passes `--no-tests` to `text` when it runs with `--no-tests`; nothing else changes.

## The gate

`executable_case_file(path)` is every file under `(crates|apps)/<pkg>/tests/` except the test code `*.rs` and the
Markdown pages `*.md`: the `*_cases.txt` and `*_cases.json` tables, the program and expectation folders
(`tests/compile`, `flow/programs`, `flow/controls`, every folder under `graph/`, `inline`, `usage-bytes`, `settings`,
`oracle*`, `oracle-statements`, the crate test data folders) and their lists and fixture configs. `product_code(path)`
is a path under `crates/`, `apps/` or `vendor/`, or `Cargo.toml` or `Cargo.lock`, that is not an executable case file
and not a `*.md` page. `touches_case(change)` is true when a changed path is an executable case file; a row of
`design/cases/*.tsv` is not one.

- **D1 — a design change is a commit, not a range.** Each commit of the range is judged on its own against its first
  parent. A commit is a design change when it has no product code and either changes a path under
  `.claude/ledger/selfcheck/` or has a subject starting with `Design`. A range with a Design commit and a later
  unit-fix commit is judged per commit: the Design commit by R3, the unit fix not.
- **D2 — the gate refuses only what is certain.** For a design commit the gate refuses a changed case that claims the
  tree does the expected result (`right`/`yes` in a `*_cases.txt` facts line, `"state": "holds"` in a `*_cases.json`
  row) when the commit's parent tree does not already have that same id, body and way. Not-yet shapes are excluded
  and pass: `refused`, `no`, `wrong`, `stops`, `open`, `?`, `n/a`, `read`, `"state": "wrong"`, row `no`/`defect`.
- **D3 — `--no-tests` is refused only when the tests are the state check.** `precheck.py text --no-tests` refuses
  when the range touches an executable case file and has no product code anywhere in the range. A change with product
  code (a code task, a batch merge, a `--no-tests` run on the merged tree) and a row-only tools change
  (`design/cases/*.tsv` + `tools/dev/`) pass.
- **D4 — one place reads a case, one predicate names an executable case file.** `case_parts` takes the facts line
  from the first leading `--- ` line (those directly behind the title, before the first line that does not start with
  `--- `) matching `\b(run|compiled|java|check|graph) (\S+)` that is not a `--- not yet ...` line and not a
  `--- ways ...` line. It reads `--- status ...`, `--- run ...` and the `--- dialect ...` line of every block of
  `apps/cobaltite-cli/tests/plain_write_cases.txt`. `marks` is `{"run": "yes", **found}`, with `compiled no` as
  `refused` where `java refused`; a block with no facts line has `marks {}` and is skipped by R1. `not_yet` is every
  `--- not yet <rest>` line: `(<way>[ 255]) <words>` gives `(way, words)`, else `(None, rest)`. `body` is the block
  without the title, the facts line, every `--- not yet` line and the `--- seen` and `--- today` sections; two bodies
  compare exactly. The right family is `apps/cobaltite-cli/tests/strings_cases.txt` and
  `apps/cobaltite-cli/tests/arithmetic_cases.txt`; every other `*_cases.txt` is the yes family; a `*_cases.json` row
  has `state` `holds` or `wrong` (`holds` is solid) and its body is the row without `state`.

Blocks are an ordered list of `(id, block)` pairs in file order; the parser never keys them by id. A parent block and
a commit block are paired by id and occurrence index in file order (JSON rows by id and occurrence in array order). A
block is changed when its text or JSON row differs from its paired parent block or has no parent counterpart (the id
is new, or it is an extra occurrence). A parent occurrence with no commit counterpart is a removed block and gives no
error. When an earlier occurrence of a repeated id is removed, later occurrences shift down and are paired with the
earlier parent block; such a shifted block counts as changed unless it is byte-identical to that earlier block
(removing an identical duplicate counts as unchanged). The changed rows of `design/cases/*.tsv` are those whose cells
differ or whose id is new.

Checks on the changed blocks and rows of a commit, in file and block order:

- **R1 structure** (every changed `*_cases.txt` block with a facts line): the marks of a right-family block are in
  `right wrong refused ?`; of a yes-family block in
  `yes no wrong refused stops open n/a read not looked at unknown`; of a JSON row `state` in `holds wrong`. In a file
  that uses `--- not yet` lines or is right-family: for every way in run/compiled/java with mark `refused`, `no` or
  `stops` there is a `--- not yet` line for it (general or `(<way>)`) with two words or more, and every `--- not yet`
  line (way not `check`/`graph`) is for a way that refuses.
- **R2 agreement** (a changed row and a changed block of the same id, lower-case, in the same commit; each changed
  block of that id is checked): row cell `yes` with block mark in `refused no ? not looked at n/a read`, or row cell
  `no` with row state `ok` and block mark in `right yes`, is an error. Both also hold when the block is unchanged and
  only the row changed, checked against each unchanged block of that id in the case tables the commit changed (case
  tables the commit did not touch are not read).
- **R3 tree today** (only when the commit is a design change): for every way marked `right`/`yes` (JSON `holds`) the
  paired parent block must exist, have the same body and have that way `right`/`yes` (JSON `holds`). Every other mark
  is excluded.
- **no-tests** (once per range, when `--no-tests` is given): when the range touches an executable case file and has no
  product code, one error naming the executable case files.

Error lines:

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

`{why}` is `the case is new`, `its program or expectation changed`, or `the base tree has it {base_mark}` (JSON
`wrong` for a base state `wrong`); `{files}` is the sorted executable case file paths joined by `, `.

The gate is part of `text_checks`: `precheck.py text` exits 1, and `precheck.sh` fails the step `text` before
`check`, `clippy`, `rules`, `results` and `tests` run, printing `precheck of ...: FAILED: text` and exiting 1.

## The subcommands and the smoke

- `precheck.py text <base> [--batch] [--no-tests]`: `--no-tests` is accepted for `text` only.
- `precheck.py case-state <base> [--needs-run]`, on committed `HEAD`: each commit of `base..HEAD` is judged on its
  own.
  - `--needs-run`: exits 1 and prints `touches case files` when the range touches an executable case file, else exits
    0.
  - Without it: a range that touches no executable case file prints
    `case-state: ok (no executable case file changed)` and exits 0. Otherwise the gate runs; with errors it prints
    them and `case-state: FAILED (<n> faults)` and exits 1. Without errors, a range with product code prints
    `case-state: ok (<n> executable case files changed; code in the range: the tests step and the full test cover them)`
    and no `run:` line; otherwise it prints one `run:` line for each plan line of `mapped`: a `case` line as
    `run: COBALTITE_CASES=<ids> cargo test --locked -p <crate> --test <target> -- <functions>` (without
    `COBALTITE_CASES=<ids> ` when the ids are `-`), and a `cargo` or `cargo-env` line whose options start with
    `--test ` and do not name `three_ways` as `run: <env> cargo test --locked -p <crate> <options>` (without `<env> `
    when the env is `-`); `python`, `skip`, whole-crate and `three_ways` lines print nothing. It ends with
    `case-state: ok (<n> case ids changed; run the lines above on the built tree)` when there is a `case` line (`n`
    distinct ids whose list is not `-`), or
    `case-state: ok (<m> executable case files changed; run the lines above on the built tree)` otherwise, and exits
    0.
- After a push, on main, `python3 tools/dev/precheck.py case-state <the commit which was origin/main before>` runs
  the gate over the pushed commits (each on its own) and its `run:` lines are run once (checklist:
  `.claude/agents/merge-tester.md` step 5, `.claude/skills/ec2-round/SKILL.md`, `.claude/rules/git-and-merging.md`,
  "Pushing").

## Known limits

- R1 does not check `--- seen` (the case tests do).
- R1 skips a block with no facts line (`marks {}`), so its `--- not yet` lines are not checked; the facts line must
  be among the leading `--- ` lines.
- The right family is recognized by the two file names above.
- Program folders have no marks; the text gate only requires them to be run (`mapped` and `case-state`).
- A `*.md` page under tests is neither product code nor an executable case file.
- A design commit that omits `.claude/ledger/selfcheck/` and has no `Design` subject is not recognized as a design
  commit.
- A design commit that changes only `*.rs` test code is product code and not a design commit.
- Pairing by occurrence index makes a leading removal of one occurrence of a repeated id count the later occurrences
  as changed, unless the shifted block is byte-identical to its new paired parent block.

## Interfaces touched

none: the gate and the smoke are scripts and checklist files, not a shared surface of the software's crates.
