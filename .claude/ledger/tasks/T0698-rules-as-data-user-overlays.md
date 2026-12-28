---
id: T0698
title: Rules as data - overlays by user files, rules --why, unlisted patches (step 13)
short: 用户规则文件
state: ready-to-merge
worktree: ../koopa-rs-t0698-rules-overlays
branch: t0698-rules-overlays
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 149
progress: 100
started: 2026-12-29 00:41
commits: [9089ead09, b32cc5c6f, fed083380, a5d07465b, 222a804a8, 631d65196, d32de38a3, 3aca5b0c6]
updated: 2026-12-29 04:06
depends: [T0690, T0853]
---

## Brief

Step 13: a user adds releases, statements and directives in the same format; cobaltite rules --why shows value, file, release and page. Design: tasks/done/T0688-rules-as-data-design.md.

## Time

- 2026-12-29 00:41 → 01:55 runtime-engineer (74 min)
- 2026-12-29 02:00 → 02:52 runtime-engineer (52 min, partly with T0877)
- 2026-12-29 03:40 → 03:50 runtime-engineer (10 min)
- 2026-12-29 03:53 → 04:06 runtime-engineer (13 min)

## Cases

Design, as far as the code of today decides it:

- One kind of file: the rule files of `--rules` and `rules = [...]` also take `vendor`, `[release."X"]`, `[since."X"...]`, `[directive.X]` and `[why]`, with the keys of the built-in files. No process-wide list: two projects of the language server may differ.
- A release of a user is its nearest built-in ancestor for all Rust code and built-in data, which name releases; only the user's `since` and `[directive]` see its own name. So a place that asks for a name or level cannot be missed. It has the level and words of its parent; `level`, `words`, `stands-for`, `was`, `checked` are refused with that reason.
- The user wins over built-in data for rules, as today. For a directive that Cobaltite knows a file can say where it is there, not what it does: the grammars read directives too, so half of it would change.

| # | Input | Expected |
| --- | --- | --- |
| 1 | `[release."VC-2.3-U2-OURS"]` with parent VC-2.3-U2; `--dialect MF:VC-2.3-U2-OURS --rules f`; also `syntax =` in the file and in a project (`syntax`, `dialect`, override) | runs as VC-2.3-U2, with the file's `since` for it |
| 2 | the same `--dialect` without the file, or `--dialect` before `--rules` | unknown dialect, as today; the order of options does not matter |
| 3 | release whose parent is unknown, or comes later; no parent | error with line |
| 4 | release with the name of a built-in one, an old name (`was`), a level; twice in one file; in two files | error with line; two files: names the first file. The same file reached twice through `extends`: fine |
| 5 | release with `level`, `words`, `stands-for`, `was`, `checked`, or an unknown key | error with line |
| 6 | release of a release of the user; two side by side | parents followed; side by side do not see each other |
| 7 | `since` with an unknown release, a level alone (`LEVEL-18`), out of order, unknown rule or value, `name`/`syntax`/`platform` | error with line |
| 8 | `since` for a rule: the file has a value above it / has none | below that release its own value / the inherited one of that release |
| 9 | `since` contradicts a built-in `since` or value | the user's holds from that release on; `--why` shows what is under it |
| 10 | user value equal to the built-in one of the last release, older `--dialect` | stays (today it is taken for the built-in one and changed): a change for old files, named in the guide |
| 11 | old user file: no new key; `syntax = "MF:LEVEL-12"` in the file | means the same, except 10, and that rules by release now follow that `syntax` too (today they have the last values, against the docs) |
| 12 | `vendor` without `since`, `release` or `directive`; one of them without `vendor`; unknown vendor; vendor other than the syntax of the rules; rules without syntax | error with line, or naming the file |
| 13 | empty file; no `format`; not TOML; not UTF-8; not there | error, as today |
| 14 | two user files (`a,b` and `b,a`); `extends` of a user file; circle | the later wins; a release of `a` can be used in `b` only when `a` is before it |
| 15 | `[directive.OURS]` unknown to Cobaltite: `rules`, `nothing`, `refused`, `outside-only`, by `since`, NO form, values; in `$SET`, on the command line, in a directive file | does what is said; form not named: refused as today |
| 16 | the same with `code`, `setting`, `point`, `unsettled`, `default`; unknown rule; missing without `why`; unused `why`; small letters | error with line |
| 17 | `[directive.CHECKDIV]`, known: `has`/`why`/`since`, a value with `has` | there or refused where the file says so; an outcome for it is an error, also for SOURCEFORMAT, which is in no file; twice (`X` and `NOX`) is an error |
| 18 | `[directive]` with vendor IBM | error: only Micro Focus has directives as data |
| 19 | `cobaltite rules --dialect MF:NE-3.0` (and MF:LEVEL-13 for `storage.bit`) | the values of that release; `storage.bit` as `?`; `MF` alone as today |
| 20 | `rules --why KEY`: a rule, a section, a directive, `NOX`, unknown name; with `--json`; with `--project`; `--why` on another command | value, file and line, release, evidence, the comment beside it (it has the pages), what is under it; unknown: error, exit code of usage |
| 21 | unlisted patch `MF:NE-5.1-WP7`, `MF:VC-2.3-U2-HF07` in `--dialect`, project, file | the release before the patch, with a warning; unknown update (`VC-2.3-U9`, `VC-2.3-U9-HF1`) an error as today; a release of the user with that name wins, no warning |
| 22 | run, compiled, Java, check, lint, graph, language server | all take the rules from one place, so one test each for run and the project, and Java by the shared rules |

## Log

- 2026-12-26 17:27 pm: created from the design; the user agreed to it.
- 2026-12-29 00:48 runtime-engineer: case table written ("## Cases"), after reading the code; three points of the T0853 review done first, in one commit. progress 10.
- 2026-12-29 01:55 runtime-engineer: precheck of a5d07465b against 288011fba ok (727 s); against f00c13e53 only the text step fails, on docs/{zh,ja}/evidence: b32cc5c6f takes back what a7525441f..f00c13e53 (T0853) changed there. progress 100, state review.
- 2026-12-29 01:59 rules-reviewer: RETURN (9089ead09, b32cc5c6f, fed083380; read, not run). Before the merge: names.words under since is taken for the wrong release on the command line; own_release and the patch warning stay when a later file extends a built-in one; evidence of the built-in value is lost below a since of the user; --why says of values "has it" or "does not have it" where the file or the pages do not. 9089ead09 is right. Details in the report to the PM.
- 2026-12-29 02:27 runtime-engineer: points 1 to 4 of review 1 are 222a804a8 (on a5d07465b), ready for batch 291; points 5 to 10 follow as a second commit. precheck of 222a804a8 against a5d07465b ok (284 s): 31, 15 and 147 passed, 0 failed. `COBALTITE_GOLDEN=full cargo test -p cobaltite-rules -p cobaltite-project`: 368 passed (29 binaries). cobaltite-cli `--test rules settings project unspecified check_for guide_versions guide_directives user_rules`: all passed (one wrong expectation in the new test corrected, user_rules 7 of 7 after it). Whole workspace, golden of cli and NIST not run. Run on i-066288a22ad88002b: the disk of i-039d74b59e1fcab2b was full (96 GB; t-batch291 21 GB, t-t0859 15 GB, t-t0854 9.5 GB).
- 2026-12-29 02:48 runtime-engineer: points 5 to 11 are 631d65196 (on 222a804a8). user_rules 11, user_rule_files 16, unit_test 16, json 25, copybooks 12, lsp server 27 passed, 0 failed; before point 11 `COBALTITE_GOLDEN=full -p cobaltite-rules -p cobaltite-project` and the settings, project and guide tests: 456 passed, 1 failed (a wrong expectation of the new test, corrected). Its precheck is running on i-066288a22ad88002b; nothing else is started there.
- 2026-12-29 02:52 runtime-engineer: precheck of 631d65196 against 222a804a8 ok (512 s): 31, 47, 27, 151 and 35 passed, 0 failed. State review for this commit, for batch 293; 222a804a8 stays passed for 291.
- 2026-12-29 03:50 runtime-engineer: d32de38a3 merges T0889 (247fa695b); the only conflict, design/cases/user-rule-files.tsv, is settled in the new form (39 rows). cobaltite-rules whole, cobaltite-cli user_rules, copybooks, unit_test, json, lsp server: 418 passed, 0 failed (29 binaries). precheck of d32de38a3 against 247fa695b ok (182 s): 40, 47, 27, 151, 35 passed, 0 failed.
- 2026-12-29 04:06 runtime-engineer: review 3 answered in 3aca5b0c6 (both points and both under "May follow"). cobaltite-rules whole, cobaltite-cli user_rules, rules, json: 369 passed, 1 failed (the new comparison of the graph looked for a plain file; corrected), user_rules after it 12 passed. precheck of 3aca5b0c6 against 247fa695b ok (321 s): 40, 48, 27, 151, 35 passed, 0 failed. State review.

## Result

- Rule files of users take vendor, [release], [since], [directive], [why]; `rules --why`; patches HF/WP/PU which are not listed. Design: design/user-rule-files.md, cases: design/cases/user-rule-files.tsv (26), guide: docs/using/rule-files.md.
- Changes for old rule files: a value equal to that of the last release now stays at older ones; `syntax` with a version in a file gives the other rules the values of that release. `cobaltite rules` shows the values of the release asked for.
- options_dump: 48 rows changed, all only in the value text of `rules.known` at older releases (compared with the text of 9089ead09 for P64, INTLEVEL, IBMCOMP, DIALECT).
- Other than the design: a user's release is its built-in ancestor for the code, without level or words of its own; of a known directive a file says only which releases have it.
- Not covered: the language server does not show the patch warning; --why not with --project; whole workspace, golden of cli and NIST not run.

## Review 1 (RETURN, fed083380)

Before the merge:
1. main.rs:939, :943: `o.syntax.with_rules(&o.rules)` takes the words before `with_syntax` chooses the release; a project chooses first (`rules_of`). `[since."VC-2.3-U2-OURS".names.words] TRACE-ITEM = "reserved"` counts with `--project` and not with `--dialect`; words under `since."VC-3.0"` count with `--dialect MF:VC-2.3-U2`. Choose the release first; tests both ways.
2. rules file.rs:175: `syntax` of a built-in file goes through `put`: `own_release` and the patch warning of an earlier file stay (`a.toml` syntax OURS or HF07, `b.toml` extends MF): grammar of the latest, rules of OURS. Reset both.
3. layers.rs:129, :273: evidence is kept by rule, not by file and release: a value of the built-in file shows `-` or the user's "measured", and the warning on uncertain rules is lost. `origins_of_values` does not check evidence.
4. directive_files.rs:276-289 `values`: `--why` ignores `says_state` ("ACOS": "this release has it" though refused) and prints `State::Untold` as "does not have it" (COMP-6"3" before VC-2.2-U2, UDI074); JSON `missing` the same. States of their own, tests, json.md in three languages.
Same branch, second commit (may follow the merge):
5. The warning for an unlisted patch is not in the JSON of check and run, nor in the language server: PM: put it into the JSON (AI loop) and json.md; COBCPY's too.
6. main.rs:900-914: one unlisted `--dialect` given twice warns twice.
7. mf.rs:1010: `[directive.FLAGCD] has = true` is refused with the built-in reason while `--why` says the release has it: refuse the file, or say the limit in the guide.
8. file.rs:527-538: one rule spelled in two ways under two `since` loses the first without a message.
9. Guide: a second file with `extends = ["MF"]` puts the built-in values over those of the file before.
10. Tests missing: a file that is not UTF-8; a user's directive in a directive file; lint, graph, format, language server.

## Review 2 (PASS)

T0698 review 2 of 222a804a8 (points 1 to 4): **PASS** for batch 291

I read the whole diff. I built the commit on i-066288a22ad88002b and ran about 60 probe commands of my own on it. The author's tests were not repeated; golden and NIST were not run.

**Points of review 1**
1. Met. main.rs:940-944 chooses the release before `with_rules`, the same order as a project. `words_of_a_release` tests both ways for the own release, its parent and VC-3.0. My probes also gave the right result for:
   - `check`, `lint`, `layout` and `run`
   - lower case names
   - `syntax =` in the rule file with `--dialect` absent, `MF`, older or newer
2. Met. file.rs:175 sends `syntax` of every file through `set_syntax`, which resets the release and the warning. Test: `a_later_syntax_replaces_the_release`.
3. Met. The evidence is now on the step of its file. Test: `evidence_goes_with_the_value`. Two user files, in the forms "evidence only", "extends MF" and "since only", each show the evidence of the value that holds.
4. Met for a user file over the built-in one, and for UDI073 and UDI074, in text and JSON. Test: `whether_a_release_has_a_directive`. One case with two user files is left (11 below).

Docs (json.md and rule-files.md in en, zh, ja) and the case table (URF-27 to URF-30) are in the commit.

**Before the merge:** nothing.

**May follow, with points 5 to 10**

11. layers.rs:245-252 (confirmed, missed before): `is_known` looks only at the built-in file, not at other user files. The comment at directive_files.rs:277 promises "another file under this one".
    - Example: `a.toml` has `[directive.OUR-MODE] has = false, why = 'gone'`. `b.toml` has only the form `FAST` with `nothing = true`.
    - `rules --rules a.toml,b.toml --dialect MF:VC-3.0 --why OUR-MODE` puts `b.toml: this release has it` first, also for `"FAST"`. `check` refuses `$SET OUR-MODE"FAST"` with a.toml's reason. The same happens where a.toml says `has = false` only for the value.
    - Execution is right, and a.toml's line below shows the refusal. Only the first entry is wrong; by the code, `has: true` in the JSON is too (not run).
    - Correction: `NotSaid` where any file below has the directive. It needs a test with two user files and a line in the case table.

**Not checked:** the language server, the indexer (graph) and the desktop application were not run. By reading, the project path (`rules_uncached`, `syntax_uncached`) is not changed by this commit. Point 10 still covers their tests.

My worktree and the folders on the machine are removed.
Needs: none; please add 11 to the second commit of the branch.

## Review 3 (RETURN)

T0698 review 2 of 631d65196 and d32de38a3: **RETURN**, two small corrections. Read only, nothing was run.

**Before the merge**
1. `crates/cobaltite-rules/src/file.rs:203-210` (confirmed by reading; rest of point 8): a rule spelled in two ways *outside* `since`, and again under `since`, loses a value without a message. With `COMP-N = 5` and `COMPUTATIONAL-N = 8`, then `since."VC-3.0"` `COMP-N = 6`, there are two steps with one key. `position` gives `later` to the first; `all_said` reads the second. So `for_release` sees no difference: MF:VC-2.3 keeps 6 instead of 8, and `--why` says 8 at every release. `design/user-rule-files.md:53` says "outside `since` the later line counts", and no test has this. Refuse it as inside `since`, or make it one step; add a test (values and `--why`) and a case row.
2. `json.md` contradicts the program, in en, zh and ja:
   - `docs/using/json.md:52-53` (zh:49, ja:49): standard error only has what ends the command before a document. The settings warnings are there too, and `what_is_told_of_a_patch_in_json` asserts it.
   - `:45` (zh:43, ja:43): the order leaves out that the settings diagnostics come first.
   - `:344-345` (zh:338, ja:338): in lint, diagnostics of check have `id` null. These have an `id`, as the same test asserts.

**Points of the reviews:** 5, 6, 7, 9 and 11 are met, each with a test at its place; 8 except for item 1. 10 is met except that the graph is tested weakly (below). Both refusals are reached by a test: twice in one `since` (new), and not UTF-8 (new test). Apart from item 1 I found nothing wrong in what else 631d65196 changes; `rule-files.md` agrees in the three languages.
**Merge:** no row is lost. URF-01 to 30 equal 247fa695b, URF-31 to 39 are added; the tsv is the only file merged by hand.
**May follow:** (a) `user_rules.rs`, `lint_flow_analyze_and_format_with_a_rule_file`: for `analyze -o graph` only standard output is compared, not the files written; URF-38 says "from a project", but flow takes none. (b) `tools/ai-loop/drill.py:104,121` would report the two new IDs as "no position", as they are warnings outside `NO_POSITION`.
**Proposed line for cases.md:** a key with two spellings: both in the base part, both in one release, and one in each, with the value read at every release and by `--why`.

## Review 4 (PASS)

T0698 review 3 of 3aca5b0c6: **PASS**. Read only; the test counts and the precheck are the author's, from the task log.
1. Met: one rule in two spellings outside `since` is now an error with its line, with or without a `since` under it. `one_rule_in_two_spellings` tests it at load, `why_of_a_rule_in_two_spellings` through `run` and `rules --why`. Guide (en, zh, ja), design page and URF-33/34 agree. A user file with both spellings, accepted until now, stops; the guide says which line to remove.
2. Met: `json.md` in en, zh and ja has the order, the IDs in lint and the warnings on standard error; `what_is_told_of_a_patch_in_json` tests all three.
"May follow", both met: the graph files are compared (without the manifest) and URF-38 names flow's exception; `drill.py` knows both IDs with their severity.
**May follow (missed before, older than this branch):** `docs/using/json.md:50-52` (zh and ja too) says standard error "only" has the two settings warnings. With `--project`, `tell_encoding` (`apps/cobaltite-cli/src/reading.rs:84-91`) also writes there that COBALTITE_ENCODING disagrees with `cobaltite.toml`, and that is not in the document. Send it through `tell_setting` with an ID of its own, plus a test and the `json.md` row.
