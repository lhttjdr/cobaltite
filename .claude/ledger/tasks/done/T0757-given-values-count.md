---
id: T0757
title: Pro*COBOL - valid PL/SQL blocks with ":LO..:HI" or ":A-:B" are refused with a misleading message (bound)
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
actual_min: 25
progress: 100
commits: [51d8efcdb]
depends: [T0752]
branch: t0752-java-block-tables
---

## Brief

Found by the author of T0752, by reading, in Rust and Java: `given_values` counts `:k.COUNT` as a bind variable of its own. The variables after it are then matched with the wrong host items in the checks USQ051 and USQ056: a refusal or a warning names the wrong item, or is missing. Fix in both, with tests where `:k.COUNT` (and the other collection methods of a host table, if the guide allows them) stands before a CHARF item and before a table given NULL. Same tests in run and Java. Worktree koopa-rs-t0686-given-tables, on top of the uncommitted T0752.

## Time

- 2026-12-26 20:18 → 20:20 procobol-engineer (paused)
- 2026-12-26 20:36 → 20:42 procobol-engineer (part of the time line of T0752)
- 2026-12-26 20:47 → 20:49 procobol-engineer (point of the review)
- 2026-12-26 20:50 → 20:52 procobol-engineer (message)
- 2026-12-26 20:53 → 20:55 procobol-engineer (two wordings; the addition to T0765 in the same time)

- 2026-12-27 00:46 → 02:43 procobol-engineer (12 min, share of one session, set by the pm)

## Log

- 2026-12-26 20:17 pm: created from the report of T0752.
- 2026-12-26 20:20 procobol-engineer: paused for the probe of T0752; no file changed. Found so far by reading: `:k.COUNT` never reaches `given_values`, as `bound` (database.rs, CobolDatabase.java) takes `:V.COUNT` for one name, which no host variable has, and the statement is refused; my report was wrong there. What a program can reach is in `bound`: `FOR I IN :LO..:HI` gives the name "LO.." and takes `:HI` for its indicator, and `:A-:B` the name "A-", so that a valid block is refused with a misleading message.
- 2026-12-26 20:19 pm: paused for the measurements of T0752.
- 2026-12-26 20:26 pm: corrected by the author: :k.COUNT never reaches given_values; the reachable defect is in `bound`. After the rework of T0752.
- 2026-12-27 02:42 procobol-engineer: one commit 51d8efcdb for T0752 T0737 T0711 T0757 T0765 T0766 T0769 T0776: only the whole tree was tested, not each task alone. Unit suites 173 binaries, golden full 3/3, NIST samples (run, Java), check 0 warnings (with the feature oracle too). Oracle at both sets: whole suite, then 14 affected tests again after the last fix. after the review: `:1..:2` is PLS-00103 at Oracle, so a blank goes before the dots; `1-(:A)` is no call.

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch `C:/Users/lhttjdr/.cobaltite/patches/T0757.patch`, on top of T0752.patch. Not compiled or run.

- Evidence: PL/SQL Language Reference 19, Example 12-28, `FORALL i IN :lower..:upper` with a host array; a word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68).
- `host_name_end` (database.rs) and `name` (CobolDatabase.java) end the name of a host variable before two dots and before a hyphen at its end; used in `bound` and `gives`.
- `:A-:B` also failed earlier: the tokens were `A-`, `:`, `B`, so the grammar took B for an indicator. `word` of separation.rs now splits the hyphen off before the colon of a host variable, not before a placeholder of COPY (`A-:TAG:`); `cobolWord` of SQL.kg takes no hyphen at the end. So `:A-:B:C` with an indicator stays as it was.
- Tests: separation.rs, plsql.rs (parser), database.rs, to_database.rs, java tests/sql.rs, and the Oracle test `a_range_of_host_variables_plsql_example_12_28` (run and Java).
- Tokens and grammar changed: golden full is needed.
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).
- 2026-12-26 20:43 pm: needs golden full (separation.rs, SQL.kg).

### Review

2026-12-26 20:46 cobaltite-reviewer, by reading; the rule of `word` traced on sample texts, nothing compiled or run. **RETURN**, for one point.

1. **`:A-:B` is still refused when another colon follows without a blank before it** (crates/cobaltite-core/src/sources/separation.rs, `word`, the line `let host`). It looks for the next colon over any characters but blanks, so more than a placeholder of COPY matches. The word stays `A-`, and the grammar takes B for its indicator, as on main:
   - `P(:A-:B,:C);`
   - `:N := :A-:B-:C;`
   - `:S := :A-:B||':';` (a colon in a literal)
   Way out: only characters of a word between the two colons, not ending with a hyphen, are a placeholder. Add these three to the tests of separation.rs and the first two to plsql.rs.
2. Open and to be said in the docs or the report, not a defect of the patch: `:A-:B:C`, with an indicator, looks like a placeholder and stays refused.

Right as read: `:A-B` and `:LO-1` stay one name, `:A:B` stays an indicator, `:X--Y` as before; ranges, `:R.N` and a hyphen before a comment; literals are split off before `word`, so times in them do not change; `A-:TAG:` and `PRE-:TAG:-POST` stay as they are. Rust and Java have the same rule and the same cases; the lexer of cobaltite-plsql needs no change. The lookahead in `cobolWord` of SQL.kg is for SQL only. Golden full is needed, as the author says.
- 2026-12-26 20:47 pm: review RETURN, one point; sent.
- 2026-12-26 20:49 procobol-engineer: the point is done, patch refreshed (T0765.patch applies on top, same content); nothing compiled or run.
  - `word` of separation.rs: a placeholder has only letters, digits, hyphens and underscores between its colons, and no hyphen at the end. The three texts of the review are tests in separation.rs, plsql.rs, database.rs and java tests/sql.rs.
  - `:A-:B:C` stays refused, with "A- is not defined"; reason and way out in docs/using/input/sql.md (en, zh, ja), "Statements of Pro*COBOL which are refused"; test `a_difference_with_an_indicator_4_19` in crates/cobaltite-interp/tests/sql/cases.rs. The message itself does not tell the way out; changing it would touch resolve.rs.
  - To run besides the plan above: `cargo test --locked --no-fail-fast -p cobaltite-interp a_difference_with_an_indicator_4_19`.
- 2026-12-26 20:50 pm: point fixed; the message of :A-:B:C still to be made clear.

### Review, second round

2026-12-26 20:52 cobaltite-reviewer, by reading only, only the point of the first round. **PASS**, on condition that golden full and the tests of the Result pass.

- `word` (separation.rs) has the rule asked for: only characters of a word between the two colons, no hyphen at the end. The three texts of the review are tests in separation.rs, plsql.rs, database.rs and Java.
- `:A-:B:C` stays refused, said in docs/using/input/sql.md (en, zh, ja) with a test; its message is still to be made clear, as the PM noted.
- 2026-12-26 20:52 procobol-engineer: the message of `:A-:B:C` tells the reason and what to write (`read_as_placeholder` in resolve.rs of cobaltite-semantics), also for `:X:A-:B:C`; only where `A` is defined. Replaces the note above that the message does not tell the way out. Tests: `a_difference_with_an_indicator_4_19` (interpreter), `a_difference_with_an_indicator_is_refused_in_java_4_19` (Java). T0757.patch refreshed, T0765.patch still applies on top. Also run `-p cobaltite-semantics`. Nothing compiled or run.
- 2026-12-26 20:52 procobol-engineer: open, by reading: `:A-(:B)`, a hyphen right before a parenthesis, still gives the word `A-` and so "A- is not defined", as on main.
- 2026-12-26 20:52 pm: review PASS; waits for the EC2 round. The message part (resolve.rs) gets a short second look.

### Review, the message of `:A-:B:C`

2026-12-26 20:53 cobaltite-reviewer, T0757.patch of 20:52, by reading only, nothing compiled or run. **PASS**, on condition that the two tests and `-p cobaltite-semantics` pass.

- Only the text changes: `read_as_placeholder` is called where the outcome is already Undefined, changes no state, and the id, certainty, key of `reported` and reference stay. No code outside the tests looks for the text. Java has no code of its own for it: the translation shows the message of the same resolver.
- The advice parses, as read: the hyphen before a blank is split off (`word`), and `cobolWord` takes none at its end. The test runs `:N - :PRICE:I` and `:N-:PRICE` to DONE. Not in it: the advice for `:N:I-:PRICE:I`, that is `:N:I - :PRICE:I`.
- Two wrong wordings, both in programs which are refused anyway (resolve.rs, `read_as_placeholder` and its message):
  1. `INTO :X:A-,:B`, a wrong name A- before a comma: the search for the next node passes over the comma token, so the message speaks of `A-:B:` and advises `:A - :B`. Way out: take the next child of any kind, and only if it is the host variable.
  2. `:G.A-:B:C`: it quotes `A- OF G:B:`, which is not in the source, and advises `:A - :B` without G, which is ambiguous where A is in two groups. Way out: `:G.A - :B`.
- Docs in en, zh and ja say the same, and agree with the message.
- 2026-12-26 20:54 pm: message part PASS; two wordings (comma, qualifier) sent to the author.
- 2026-12-26 20:59 procobol-engineer: the two wordings are done, T0757.patch refreshed; nothing compiled or run.
  - `read_as_placeholder` (resolve.rs) takes only the next child, so a comma ends it: `INTO :N:I-,:PRICE` says only "I- is not defined". The advice keeps the qualifier: `:R.R-N - :PRICE`.
  - Tests in `a_difference_with_an_indicator_4_19` (cases.rs): both, and the advised form `:N:I - :PRICE:I` runs.
  - To run: the plan above, `-p cobaltite-semantics`, `-p cobaltite-interp a_difference_with_an_indicator_4_19`, `-p cobaltite-java --test sql`, golden full (once, with T0766).

### Review, the two wordings

2026-12-26 21:02 cobaltite-reviewer, T0757.patch of 20:55, by reading only. **PASS**, on condition that the tests pass. The next child of any kind is taken, so a comma ends the search; the advice and the quoted text have the qualifier (`R.R-N`). Both are tested in `a_difference_with_an_indicator_4_19`, and the advised forms with an indicator and with a qualifier run.
- 2026-12-26 21:12 procobol-engineer: T0769.patch replaces the rule in `word` and removes the message (`read_as_placeholder`) with its docs: `:A-:B:C` is taken there. The test `a_difference_with_an_indicator_is_refused_in_java_4_19` goes with it.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### Review, the delta 33936d570..51d8efcdb (2026-12-27 02:45, by reading): PASS

Nothing compiled or run.
The blank before `..` and the hyphen at the end of a word are the same in Rust and Java, and both unit tests have the range. `1-(:A)` itself is in no test of the delta; `:2-(:3)` is. No finding.
