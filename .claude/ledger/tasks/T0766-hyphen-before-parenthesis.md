---
id: T0766
title: SQL: a hyphen right before a parenthesis, :A-(:B)
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
actual_min: 2
progress: 80
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0757]
claims: [crates/cobaltite-parser separation.rs, crates/cobaltite-grammars/kg/SQL.kg]
commits: []
---

## Brief

Valid code `:A-(:B)` in EXEC SQL is refused with "A- is not defined"; it is the difference of A and (B). A COBOL word cannot end in a hyphen. Done: run, Java and PL/SQL blocks take it, a COPY placeholder stays whole, tests in each, docs in en/zh/ja where they state the rule, golden full in the round.

## Time

- 2026-12-26 20:55 → 20:57 procobol-engineer

## Log

- 2026-12-26 20:52 pm: created and sent to the author of T0757/T0765 (code first, no box).
- 2026-12-26 20:59 procobol-engineer: code, tests and docs written, nothing compiled or run.

## Result

Patch `C:/Users/lhttjdr/.cobaltite/patches/T0766.patch`, on bb79e92c7 + T0752 + T0757 + T0765 (the four give the worktree exactly).

- `word` (crates/cobaltite-core/src/sources/separation.rs): the hyphen before `(` is split off a name which follows a colon, qualified too. SQL.kg is not changed.
- A placeholder of COPY stays whole: parentheses with only characters of a word, one of them a letter, as `:A-(TAG)`. Names without a colon (`X-(TAG)`) are as before.
- So `:A-(B)`, B a name of the block, stays refused. The message says that it reads as a placeholder and to write `:A - (B)`; in docs/using/input/sql.md (en, zh, ja).
- The rule also meets a reference modification in COBOL: `X(1:A-(B + 1))` now has the hyphen as a minus.
- Tests: separation.rs, plsql.rs (parser), database.rs, to_database.rs, java tests/sql.rs, `a_difference_with_a_parenthesis_8_3_1_1` (run and Java), and the Oracle test below.

To run in the round:

1. `cargo test --locked --no-fail-fast -p cobaltite-core -p cobaltite-parser -p cobaltite-semantics -p cobaltite-description -p cobaltite-interp -p cobaltite-java`
2. Golden full, and the NIST samples: the tokens change.
3. `tools/oracle-test.sh`, both databases: `a_range_of_host_variables_plsql_example_12_28`.

## Notes for others

### Review

2026-12-26 21:02 cobaltite-reviewer, by reading only; cobc 3.2 run for the COBOL side. **RETURN**, for one missing test; no wrong result found.

1. **The side effect in COBOL has no test.** `word` also changes `X(1:A-(B + 1))`, a behaviour change outside SQL, and no test has it. The new meaning is right: a word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68), and cobc 3.2 (`-std=default` and `-std=ibm`) shows ABC for X "ABCDEFGHI", A 5, B 1, and refuses `01 A- PIC 9`. To add:
   - a test which runs `DISPLAY X(1:A-(B + 1))` and expects ABC;
   - a COPY case with a number as placeholder after a colon, `:TAG:-X-(01)-Y` with `==:TAG:== BY ==P== ==(01)== BY ==Q==`, giving `P-X-Q-Y`. The hyphen is a token of its own there now, as the rule asks for a letter. By reading it still works, as `DZACAG1-(AX1090)-PGM` does in crates/cobaltite-parser/tests/issues.rs.
- Can valid text change its meaning or be refused now? None found:
  - placeholders with a letter, `:TAG:-X-(ABC)-Y`, stay whole, and names without a colon before them are as before;
  - a PICTURE string has a colon only from a placeholder, and no valid one has a letter, a hyphen and a parenthesis in a row after it;
  - one theoretical case: pseudo-text which itself ends with the hyphen, `==:TAG:-X-==` against `:TAG:-X-(01)`. The operand keeps `X-`, the text has `X` and `-`, so it no longer matches. No source or test in the repository has the changed spelling.
- SQL part, right as read: `:A-(:B)`, `:G.A-(...)`, `:A:I-(...)` and `:T(1)-(1)`; the message for `:A-(B)`; Oracle values 0002 0001 and 0001 0010 stay right with the added terms; docs in en, zh and ja agree.
- Open, not from this patch: without a colon, `X(A-(B + 1):1)` and `X(1:A-(B))` still have the word `A-` and are refused as not defined, though valid; cobc shows C and ABCD. Suggest a task (Micro Focus too, by the same rule of words).
- 2026-12-26 21:03 pm: review RETURN (one missing test); sent to the author with T0769.
