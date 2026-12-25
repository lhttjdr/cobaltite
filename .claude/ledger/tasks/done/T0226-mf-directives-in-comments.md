---
id: T0226
title: MF DIRECTIVES-IN-COMMENTS (HRCDRHCDIR2S): directives in comment lines in source preprocessing
owner: grammar-engineer
priority: 1
size: S
estimate_h: 0.6
actual_min: 39
progress: 100
started: 2026-12-22 21:56
state: merged
worktree: ../koopa-rs-t0226-mf-directives-in-comments
branch: t0226-mf-directives-in-comments
depends: [T0217]
claims: [crates/cobaltite-cobol source preprocessing (ProgramArea, CompilerDirectives), crates/cobaltite-grammars (Directives.kg, dialects.rs, tests/directives.rs), crates/cobaltite-parser/tests/micro_focus.rs, options.rs (DIRECTIVES-IN-COMMENTS arm only), docs compatibility + own evidence section]
evidence: [tasks/T0217-mf-directives-b3-late-initial.md Result (what is left and why); tasks/done/T0198-*.md, T0199-*.md audit rows]
commits: [6e4a85a03]
updated: 2026-12-22 22:56
finished: 2026-12-22 22:56
---

## Brief

Left over from T0217. Implement per page 2S, or refuse what it leaves undefined, with tests naming the page; it changes preprocessing, so golden full in its own round.

## Time
- 2026-12-22 21:56 → 22:19 grammar-engineer (23 min)
- 2026-12-22 22:20 → 22:21 grammar-engineer (1 min)
- 2026-12-22 22:22 → 22:28 grammar-engineer (6 min)
- 2026-12-22 22:47 → 22:56 grammar-engineer (9 min)

## Log

- 2026-12-22 pm: created from T0217 Open.
- 2026-12-22 21:56 grammar-engineer: started. Page 2S (VC 8.0/11.0 ja), OC 4.1 cyadir (en), SE 4.0 SP2 cyadir: $SET processed in a comment line (asterisk in column 7) when it is the first thing on the line; default NO, $SET 任意. HHBUCHCOMP08: $ in column 7 for ordinary $SET lines. Branch fast-forwarded to T0230 2febd934c (docs-only, ready-to-merge) so the compat table edit does not conflict.
- 2026-12-22 22:05 grammar-engineer: design: Directives.kg `set` gets `%only(MF) ((inComment: (@FIXED|@VARIABLE <7..7>) '*' '$') ++ SET)`; CompilerDirectives drops such a tree unless the flag holds (with_directives_in_comments, hook from Dialect::with_formats, initial from outside directives via by_switch); ProgramArea strips `inComment` like `indicator` and does not call check_dollar for its `$`; set_text skips the `*`. Undefined forms refused into `indented_directives` (unclear list: warning, not executed): `/` in column 7, `*`/`/` in column 1 of free format. `*>`, `**`, text before $SET, $IF/$DISPLAY stay comments (not first thing / not $SET). Paths outside the brief's crate: cobaltite-grammars (kg, dialects.rs, tests), cobaltite-rules options.rs (only the DIRECTIVES-IN-COMMENTS arm, its test entry, one new test fn), cobaltite-parser tests/micro_focus.rs.
- 2026-12-22 22:15 grammar-engineer: tests written (not run, box down): parser micro_focus.rs `directives_in_comments_hrcdrhcdir2s` (default/NO, on with spaces, seq number, lower case, inline *>, executing, NO after and in a comment line, ON after the line, *>/**/text/$DISPLAY, outside, variable, SOURCEFORMAT"FREE", copybook, continuation equivalence, `/` col 7 fixed+variable, free `*`/`/` col 1); grammars directives.rs `set_in_a_comment_line_hrcdrhcdir2s`; rules options.rs `directives_in_comments_hrcdrhcdir2s`; mf_directives.rs row Whole -> Accepted, counts [65, 33, 179]. Docs en/zh/ja compatibility: counts 179/33/65, table 32 others, new section "Directives in comment lines". progress 80 (code+tests+docs done; EC2 run, warnings, commit left).
- 2026-12-22 22:21 grammar-engineer: per PM, evidence record written as a new section at the end of docs/{,zh/,ja/}evidence.md ("Micro Focus: DIRECTIVES-IN-COMMENTS (T0226)"); the T0217 "Left:" line left as is. Uncommitted; waiting for pre-review.
- 2026-12-22 22:28 grammar-engineer: pre-review PASS with 2 fixes done: (1) check_comment_set also refuses a `*`-column-7 line with $SET first that the grammar does not read (flag on), test `unread_set_in_a_comment_line_is_refused_hrcdrhcdir2s` in cobaltite-grammars directives.rs (parser stub that reads nothing); add `-p cobaltite-grammars --test directives` (already in command 2). (2) evidence.md en/zh/ja T0217 "Left: HRCDRHCDIR2S" marked done by T0226 with a link to the new section. Uncommitted.
- 2026-12-22 22:56 grammar-engineer: EC2 (batch 203 box): cargo check --workspace --tests 0 warnings; grammars directives 12/12, parser micro_focus 21/21, rules lib 57/57, mf_directives+manual_pages 2+2; crates cobol grammars parser semantics interp rules 83 binaries 1538 passed 0 failed; COBALTITE_GOLDEN=full golden 3/3 (cobol85 510/510, pp 459/459, koopa 2, 0 differ); NIST samples IBM GC ISO1985 5/5 (no MF dialect in nist.rs). Committed 6e4a85a03. target/tmp and target/release removed. progress 100.
- 2026-12-22 22:27 reviewer: pre-build review PASS (by reading, nothing built). Page reading matches cyadir OC 4.1/2S; non-MF and flag-off trees dropped at compiler_directives.rs:547-549 (in_comments only for name MF); no test source has `*$SET` or the directive; counts 65/33/179 agree; en/zh/ja ok; no #[test] stolen; no diagram regen (no spec/list change). Doubts: a `*$SET` the set grammar rejects stays a silent comment while the flag holds (check_comment_set refuses only / and free); evidence.md:2499 'Left: HRCDRHCDIR2S' superseded by the new section but not marked.

## Result

Commit 6e4a85a03 in t0226-mf-directives-in-comments (on top of T0230 2febd934c). Green on EC2, see log 22:56. No golden or NIST change.

Changed: crates/cobaltite-grammars/kg/Directives.kg (set/inComment); crates/cobaltite-cobol/src/sources/compiler_directives.rs (with_directives_in_comments, filter, check_comment_set); crates/cobaltite-cobol/src/sources/program_area.rs (strip inComment, no dollar check); crates/cobaltite-grammars/src/dialects.rs (set_text, has_/directives_in_comments_after, wired in with_formats); crates/cobaltite-rules/src/options.rs (arm accepted + test fn; one refused-list entry removed); crates/cobaltite-rules/tests/mf_directives.rs; tests in cobaltite-parser/tests/micro_focus.rs and cobaltite-grammars/tests/directives.rs; docs/{,zh/,ja/}compatibility.md.

EC2 commands (worktree name t0226-mf-directives-in-comments):
1. `ec2.sh t0226-mf-directives-in-comments 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5'`
2. `ec2.sh t0226-mf-directives-in-comments 'cargo test --locked --no-fail-fast -p cobaltite-parser --test micro_focus directives_in_comments; cargo test --locked --no-fail-fast -p cobaltite-grammars --test directives; cargo test --locked --no-fail-fast -p cobaltite-rules --lib -- directives_in_comments micro_focus_rest_of_the_list; cargo test --locked --no-fail-fast -p cobaltite-rules --test mf_directives --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
3. `ec2.sh t0226-mf-directives-in-comments 'cargo test --locked --no-fail-fast -p cobaltite-cobol -p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
4. `ec2.sh t0226-mf-directives-in-comments 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
5. MF NIST samples: `ec2.sh t0226-mf-directives-in-comments 'cargo test --locked --release --no-fail-fast -p cobaltite-cli --test nist -- --nocapture 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped|MF"'`
6. Diagram overview (Directives.kg changed, no spec/list changed; run only if the PM wants it checked): `COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview`, then `git diff --stat docs/` (expect no change).
Then delete target/tmp; commit with trailer.

Golden/NIST expectation: no change. A `*$SET` comment line now parses as a directive tree in the hook but is dropped unless DIRECTIVES-IN-COMMENTS holds; only MF sets the flag (outside or $SET).

Open: none. nist.rs has no MF run, so the "MF NIST samples" are the IBM/GC/ISO1985 samples; full NIST in the batch.

## Notes for others
- 2026-12-22 21:55 pm: dispatched (box down).
- 2026-12-22 22:19 grammar-engineer → PM: docs/evidence.md is claimed by T0227, so not edited. Needed there (en/zh/ja): line ~2499 "Left: HRCDRHCDIR2S" → done in T0226; search record: VC 8.0/11.0 ja HRCDRHCDIR2S, OC 4.1 cyadir (en text quoted), SE 4.0 SP2 cyadir (same), HHBUCHCOMP08 ($ in column 7), NX 3.1/4.0 dbxdbi ($$XDB in comments for the XDB SQL Option preprocessor with this directive; XDB not supported here), VC 9.0 en-unix GUID-D6A9BC2F (MFUPP: use it to hide $SET from non-MF dialects). No page defines `/` lines or free format → refused.
- 2026-12-22 22:19 grammar-engineer → PM: branch contains T0230 2febd934c (fast-forward); merge T0230 first or together. options.rs: my edits are the DIRECTIVESINCOMMENTS arm (~3650), removal of its line in micro_focus_rest_of_the_list (~4667), new test fn before HOSTARITHMETIC test; T0206 should not conflict except by proximity.
- 2026-12-22 22:20 pm: written; claims widened; asked to write its own evidence.md section; pre-review dispatched. Note: T0232 (SPZERO) may also change the MF counts; merge resolves.
- 2026-12-22 22:27 pm: pre-review PASS; two small fixes sent (malformed *$SET under the flag must be refused, not silent; mark the old Left line).
- 2026-12-22 22:29 pm: both fixes verified in the diff; blocked on the box round (golden full).
- 2026-12-22 22:56 pm: 6e4a85a03 verified (on T0230 2febd934c); ready-to-merge (batch 203).
- 2026-12-22 23:06 pm: merged in batch 203, main 227b88e88 pushed.
