---
id: T0176
title: "Pro*COBOL line rules are never applied to copybooks and EXEC SQL INCLUDE members"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 20
progress: 100
started: 2026-12-22 09:19
finished: 2026-12-22 09:36
state: ready-to-merge
worktree: ../koopa-rs-t0176-procobol-include
branch: t0176-procobol-include
depends: [T0175]
claims: [crates/cobaltite-cobol compiler_directives.rs replaced(), crates/cobaltite-procobol oracle.rs line rules]
evidence: [see T0123/T0157 Pro*COBOL FORMAT pages]
commits: [5f607763b, eb6356e71]
updated: 2026-12-22 09:47
---

## Brief

From T0175 Notes (tasks/T0175-utf8-byte-columns-impl.md): Pro*COBOL's line rules (FORMAT, IRECLEN, multibyte/area refusals) return early in `replaced()` for copybooks and EXEC SQL INCLUDE members, yet Pro*COBOL reads INCLUDE members; so refusals and the new file-name prefix appear only for the main file. Check the Pro*COBOL Programmer's Guide for which rules apply to INCLUDE members (and to COPY files, which COBOL, not Pro*COBOL, expands), apply them, test with pages. Also: oracle.rs's pre-11.1 UTF-8 check compares Koopa widths with bytes — stale comment/logic now that counts_bytes covers UTF-8. Start after T0175 merges.

## Time
- 2026-12-22 09:19 → 09:36 procobol-engineer (17 min)
- 2026-12-22 09:44 → 09:47 procobol-engineer (3 min)
- 2026-12-22 09:37 → 09:44 reviewer (7 min, review)

## Log
- 2026-12-22 09:19 procobol-engineer: started; reading T0175 notes, replaced(), oracle.rs

- 2026-12-22 09:30 procobol-engineer: evidence: INCLUDE replaced by a copy of the file (26 2.3.3 GUID-807D6563; 10.2 2-15), FORMAT/IRECLEN not inline (GUID-B054DAC4, GUID-251BA944), COPY not parsed (GUID-0499C071). Implemented PrecompilerMembers registry (SqlInclude adds each member's Replaced; CompilerDirectives checks a copybook line only if its whole chain is members); oracle.rs width removed (Pro*COBOL source counts bytes since T0175, so pre-11.1 UTF-8 = bytes); cli test + docs en/zh/ja. progress 70 (code+docs done, EC2 tests pending)

- 2026-12-22 09:36 procobol-engineer: EC2 green (see Result); committed 5f607763b on t0176-procobol-include; state review. progress 100 (brief steps all done, tests green).
- 2026-12-22 09:47 procobol-engineer: review follow-up: oracle.rs input_line_problems_by_counting pins pre-11.1 UTF-8 `ééé` from column 8 taken (bytes 8-13), from column 9 refused (bytes 11-12 across area A); cli test: same member included twice checked both times. EC2: check 0 warnings, rules lib 35/35, cli input 31/31. Commit eb6356e71.

- 2026-12-22 09:44 review (5f607763b): PASS, no blocking defect. (a) main-file lines carry no Replaced, path unchanged. (b) SqlInclude registers the same Rc that AsReplacing puts on member tokens, before the stack push; chain via Replaced.context: COPY in member (C->M) skipped, member in COPY (N->C) skipped, nested member (N->M) checked, same file twice = two Rc both registered; name and line from the member token. (c) UTF-8 bytes >= Koopa columns, so IRECLEN refusals are the same set (only the message changes); area refusal now by byte span only, agrees with input.md l.86 (bytes wherever Pro*COBOL reads), compatibility bullet and the 2026-12-22 decision; 11.1+ UTF-8 non-ASCII still refused first. (d) tokens.rs/sql_include.rs only fill a side registry; token stream unchanged; non-Pro*COBOL has no precompiler_lines. Page IDs verified in reference/oracle (26 PDF; ja 2.2.8, 2.3.3, 14.8.19, 14.8.25; 10.2 TOC 2-10, 2-15). Docs en/zh/ja consistent, CJK spacing ok. Built-in Oracle copybooks <= 72 columns, ASCII, no tabs, so SQLCA is not newly refused.
- 2026-12-22 09:44 review minor (non-blocking): 1) no test pins a pre-11.1 UTF-8 line that is now accepted (old refused where Koopa-column area != byte area, e.g. 'ééé' from col 8 in a block: third é col 10 vs bytes 12-13); one assert in oracle.rs input_line_problems_by_counting would pin it. 2) same member included twice untested (correct by construction). 3) EXEC SQL INCLUDE inside a COPY copybook: GUID-0499C071 says COPY files "cannot contain ... embedded SQL statements"; already in Open, candidate refusal later.

## Result

Commits 5f607763b, eb6356e71 (review tests) (branch t0176-procobol-include, from cf41cc25b).

- Evidence: "each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement" (Programmer's Guide 26, 2.3.3, GUID-807D6563; 10.2, 2-15); FORMAT and IRECLEN "Cannot be entered inline" (GUID-B054DAC4, GUID-251BA944), so they hold for the whole input; "Copy statements are not parsed by Pro*COBOL" (GUID-0499C071; 10.2, 2-10).
- Code: `PrecompilerMembers` (cobaltite-cobol compiler_directives.rs): SqlInclude adds the Replaced of each member before its lines are read (sql_include.rs, wired in parser tokens.rs); check_precompiler_line checks a copybook line only if it and all Replaced holding it are members. So: member lines and nested members checked, refusal prefixed with the member file name; COPY copybooks (also inside a member) not checked; main-file behaviour unchanged.
- oracle.rs: `InputLine.width` removed (and pro_cobol::column_width): every Pro*COBOL source is read in bytes (Dialect::counts_bytes, T0175), so pre-11.1 UTF-8 now counts bytes like any encoding (IRECLEN in bytes, character across an area end); the old "multibyte ... as Cobaltite counts columns" refusals are gone. Tests updated (input_line_problems_by_counting).
- Test: `pro_cobol_line_rules_in_include_members` (apps/cobaltite-cli/tests/input.rs): IRECLEN=72 + sequence number in member (refused, M.cob named) vs COPY copybook (runs), COPY inside member (runs), nested member (N.cob named), one message + "(and 1 more line)" across member and program, $SET SOURCEFORMAT"FREE" in member with FORMAT=ANSI (MF), FORMAT=TERMINAL, Shift_JIS character across col 72/73 in EXEC SQL of a member, missing member.
- Tests on EC2: check --workspace --tests 0 warnings; rules/cobol/grammars --lib ok; cobol+parser --tests 20 binaries 0 failed; cli --test input 31/31; interp --test sql 116/116; cli golden (sampled) 3/3; rules manual_pages 2/2. No golden full (preprocessing change touches only the Pro*COBOL check, token stream unchanged), no NIST.
- Docs: input.md (COMP5 and FORMAT list, IRECLEN UTF-8 bullet, Tests), compatibility.md Pro*COBOL bullet; en/zh/ja.
- Outside the listed claims (small, necessary): crates/cobaltite-grammars/src/dialects.rs (2 lines, InputLine without width) and pro_cobol.rs (column_width removed, test field) — T0103 claims grammars/** (kg files); apps/cobaltite-cli/tests/input.rs (new test at end) — T0162 claims apps/cobaltite-cli; parser sql_include.rs/tokens.rs.
- Open: a member of EXEC SQL INCLUDE inside a COPY copybook is still expanded by Cobaltite although Pro*COBOL never sees it (pre-existing; not changed here, its lines are not checked).

## Notes for others
- T0176 → PM: commit 5f607763b touches small parts outside its claims: cobaltite-grammars src/dialects.rs + pro_cobol.rs (T0103 claims grammars/**, only kg there), apps/cobaltite-cli/tests/input.rs (new test at the end; T0162 claims apps/cobaltite-cli). Expect trivial or no conflicts at batch 197.
