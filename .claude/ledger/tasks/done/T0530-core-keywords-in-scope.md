---
id: T0530
title: "cobaltite-core: keywords in scope skip later Scoped rules of the same short name; %not inner match taken as furthest match in errors"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3
actual_min: 50
progress: 100
state: merged
worktree: ../koopa-rs-t0530-core-keywords
branch: t0530-core-keywords
depends: T0485
commits: [acec17082, d230fd232, 1f8b6e779]
claims: crates/cobaltite-core (grammar.rs keywords in scope, error position), golden expectations
---

## Brief

From T0485 Notes for others (tasks/T0485-mf-syntax-refused-3-8-16.md): (1) grammar.rs add_all_keywords_in_scope / add_all_leading_keywords mark Scoped rules as seen by their unqualified name, so every later `where private def body` (same short name) is skipped: keywords of those rules are missing from scope, which can misparse valid code (T0485 hit it with COPY in SM103A). (2) The inner match of a `%not` lookahead counts as the furthest match for error messages, giving misleading messages. Fix both at the source in cobaltite-core; COBALTITE_GOLDEN=full plus -p cobaltite-semantics -p cobaltite-interp and NIST samples; any golden message change is explained per file in Result. Start after T0485 is merged.

## Time
- 2026-12-25 16:54 → 17:29 grammar-engineer (35 min)
- 2026-12-25 17:33 → 17:38 grammar-engineer (5 min)
- 2026-12-25 17:42 → 17:45 grammar-engineer (3 min)
- 2026-12-25 18:07 → 18:14 grammar-engineer (7 min)
- 2026-12-25 17:30 → 17:35 reviewer (5 min)
- 2026-12-25 17:39 → 17:42 reviewer (3 min)
- 2026-12-25 18:14 → 18:17 reviewer (3 min)

## Log

- 2026-12-25 15:53 pm: created from T0485 notes.
- 2026-12-25 17:07 grammar-engineer: fix written: grammar.rs seen set keyed by node (P), not name; parse.rs %not and get_keyword (a peek too: memoized, so its reach was nondeterministic; kept.rs the_first_word_of_the_unit_goes_on showed plain vs unit parse differ once %not stopped masking it) restore `reached`. New crates/cobaltite-core/tests/scope.rs (2 tests). -p cobaltite-core 5 binaries ok. Starting golden full, semantics+interp, grammars/kg/parser/cobol, NIST samples. progress 40 (code + core tests of 5 brief steps).

- 2026-12-25 17:25 grammar-engineer: run1 (fix 1 + early fix 2): semantics+interp, NIST samples 5/5, cobol85_pp ok; failures all from fix 1 except 3 golden msgs: cobol85 SM103A (COPY now a keyword in the program: 48:62 computerName), ACU diagrams 20 sentences (DISPLAY SCREEN 80/SIZE, WINDOW SCREEN LINE/COLUMN: SCREEN now a keyword in the whole program, via dataDivision$body -> screenSection), dialects words_which_are_names_elsewhere (CLASS-CONTROL, via configurationSection$body), issues accept_and_display #29 (DISPLAY INDEPENDENT WINDOW SCREEN LINE 5). Fix 1 is correct in the core but exposes grammar gaps that the name-keyed set hid (Java Koopa keys by name too: Scoped.java:172-190); needs Cobol.kg work (ACU DISPLAY format 4 and SCREEN phrases, foreign marking of CLASS-CONTROL), which T0536/T0505 own now. Split: fix 1 held back.
- 2026-12-25 17:25 grammar-engineer: fix 2 refined: a try that made a failed keyword compare not count moved 13 golden messages and broke messages.rs/speed.rs, which pin Koopa's rule that the error points at the word which is not the keyword; dropped. Kept: %not restores reached; words known from a cache (keyword memo of get_keyword, words cache of read_word, known mismatch in Keyword) now take note as the first read did (reach_word), so a %not or a unit no longer changes where the parse got. run3 (fix 2 only): golden full 0 diffs, grammars/kg/cobol/parser all ok. Debugged the tokens=None case of known words (Public keyword rule: markers) -> read again. progress 70.

- 2026-12-25 17:29 grammar-engineer: run5 (fix 2 as committed): -p cobaltite-core all ok (furthest 2/2, kept 8/8); golden full (release) cobol85, cobol85_pp, koopa_samples ok, 0 diffs; grammars/kg/cobol/parser all ok (Koopa stages and Java comparisons included); semantics+interp ok; NIST samples 5/5; check --workspace --tests 0 warnings. 109 test results ok, 0 failed. Committed acec17082. Fix 1 held back (see Result). EC2 line removed, target/tmp deleted.
- 2026-12-25 17:35 reviewer: MUST-FIX for acec17082. The %not now drops what its matches reach, but the outcome cache of match_scoped (parse.rs:2155) replays a failed rule as plain `false` with no reach. A Scoped rule which fails inside a %not after its sub-rules matched part of the input (x = ab "D", ab = "A" "B", input A B C, file = %not(x "Z") x eof) is cached as failed; outside the %not, `x` at the same place is replayed, B is never reached, and the message differs from the one for `file = x eof` (up to 2). Before the commit the reach inside the %not hid this. Same class as the words cache, which reach_word fixed; the outcome cache needs the same (keep a Furthest in Outcome, as Unit does, and redo it on replay) plus a test in furthest.rs with this grammar. Doubts, not blocking: the keyword memo (keyed by data identity only) replays `count` forwards under other limiters/no-skip, so reach_word may reach fewer tokens or the token before the word; reach_word notes the head without the keyword rule where a nested Scoped rule inside a keyword rule would have noted a deeper stack on the first read (COBOL/SQL `word` rules are native, so not hit today). Tests: furthest.rs 2 #[test]s, attributes right. Docs: none needed (internal), agreed.

- 2026-12-25 17:38 grammar-engineer: review must-fix done: Outcome in match_scoped keeps a Furthest and the last token, as Unit does, and replays them when the cached outcome (matched or failed) is used. New test furthest.rs what_a_failed_rule_reached_counts_where_its_outcome_is_used_again (with/without %not, x as unit or not). -p cobaltite-core all ok (furthest 3/3), golden full (release) 3/3 ok, grammars/kg/cobol/parser 38 ok, check 0 warnings. Commit d230fd232.
- 2026-12-25 17:42 reviewer: re-review d230fd232: MUST-FIX. Outcome Furthest store/replay is right for nested Parser frames, and the new test covers the reported grammar (with/without %not, unit/no unit). New regression: match_scoped now sends every reach inside a rule through `inside(around, head)` (parse.rs fn inside), which walks around.head up to the rule frame and otherwise to the root. A limiter check (%upto/%before closure, run by accepts_closure with the head captured at add_limiter, i.e. at the UpTo node above the rule) reaches with a head chain that does not pass through the rule frame, so `inside` returns the whole closure chain to the root and final_rule_stack becomes closure rules + UpTo..root + rule..UpTo..root (ancestors twice) instead of closure rules + UpTo..root. Units avoid it (is_alone needs no limiters); match_scoped only excludes observers. Reached in SQL (Pro*COBOL): limiter closures with keywords (THEN, FROM, RETURNING, WHEN ...) read via the Scoped keyword rule, and whereBoundary/havingBoundary rules; the next word is often the furthest, and the stack is printed as "Last successful match: a < b". Fix: keep the absolute Around when the chain does not reach the rule frame (or relativize only then); add a furthest.rs test with %upto set in an outer rule and a keyword limiter reached inside a cached rule, checking the stack. Also the re-run was core + golden only: cobaltite-parser (dump.rs pins final_rule_stack, speed.rs execSQLStatement), grammars and kg must run on the fix, since every rule match now goes through this path. Doubts (a)/(b): answers accepted.

- 2026-12-25 17:45 grammar-engineer: re-review must-fix (17:42) coded, NOT committed (box went down at 17:44 before the first test run): parse.rs Outcome keeps Seen (Inside, or the whole Around where the stack does not pass through the rule's frame, as in a limiter closure) for before/last; match_scoped uses seen_from_here/reach_outcome both the first time and on reuse; reach split into reach/reach_at. New test furthest.rs a_limiter_reached_in_a_rule_tells_its_own_rules (%upto in file, keyword limiter THEN read while r is matched; expects stack [file]); not yet checked that it fails without the fix. State waiting-for-box. To run: -p cobaltite-core, -p cobaltite-parser (dump.rs, speed.rs), -p cobaltite-grammars -p cobaltite-kg, COBALTITE_GOLDEN=full golden.

- 2026-12-25 18:14 grammar-engineer: re-review fix tested: -p cobaltite-core all ok (furthest 4/4), golden full (release) cobol85, cobol85_pp, koopa_samples ok; grammars/kg/parser ok (38 results ok, 0 failed, incl. dump.rs and speed.rs); check 0 warnings. Without the parse.rs change the new test fails with stack [file, r, file]. Committed 1f8b6e779.
- 2026-12-25 18:17 reviewer: re-review 1f8b6e779: PASS. seen_from_here keeps the absolute Around only where the reach stack does not pass through the rule frame (limiter closures set above the rule), relative Inside otherwise, as units do; nested outcomes compose (an absolute Around stays absolute one level up); replay under the same Place has the same limiter (limits key), so the kept head is right. Test a_limiter_reached_in_a_rule_tells_its_own_rules pins the stack: the limiter reach via r comes first and the later THEN reach of file does not replace it (strict <). Nit, not blocking: parse.rs:2300 the doc line "What the rules in a unit reached, seen from outside." of reach_furthest now sits on seen_from_here, and reach_furthest has none; move it back when next touched.

## Result
- Re-review fix 1f8b6e779: a kept outcome keeps the whole stack where a limiter's closure does not pass through the rule (Seen::Around); test a_limiter_reached_in_a_rule_tells_its_own_rules (fails without the fix: [file, r, file]).
- Review fix d230fd232: cached rule outcomes (match_scoped) keep and replay what their rules reached; test what_a_failed_rule_reached_counts_where_its_outcome_is_used_again.
- Review doubts, noted, not changed: (a) the keyword memo is keyed by data identity only, without limiters or no-skip, so its count could differ under other limiters; this keying predates T0530 (the word itself is cached the same way), and reach_word only follows it. (b) reach_word notes the stack without the keyword rule: the same as the first read, where accepts pops the keyword rule's frame before reach_last.

Commit acec17082 (branch t0530-core-keywords): brief item (2) done; item (1) found correct in the core but held back, as it needs Cobol.kg work.

(2) `%not` and furthest match (crates/cobaltite-core/src/parse.rs):
- `Node::Not` restores `reached` after its lookahead.
- Words known from a cache now take note of the word as its first read did (`reach_word`): keyword memo of get_keyword (memo now keeps the item count), words cache of read_word, and a known word which is not the keyword in `Node::Keyword` (only where the word is only tokens; else it is read again). Without this, dropping the %not's reach made a parse with units differ from one without (kept.rs the_first_word_of_the_unit_goes_on failed).
- Tried and dropped: failed keyword compares not counting. It moved 13 cobol85 messages and broke messages.rs the_furthest_place_with_or_without_tokens and speed.rs place_of_a_statement_without_end_exec, which pin Koopa's rule that an error points at the word which is not the keyword.
- Tests: new crates/cobaltite-core/tests/furthest.rs (2 tests: %not with rules, and keywords read in a %not then read again, with a visible and an invisible keyword rule).
- Golden: no expectation changed (golden full 0 diffs).

(1) keywords in scope by node, not by name (grammar.rs, two hunks: `seen: &mut FastSet<P>` and `if !seen.insert(p) { return; }` in place of the name check, in add_all_keywords_in_scope and add_all_leading_keywords):
- Java Koopa does the same as our port today (Scoped.java addAllKeywordsInScopeTo/addAllLeadingKeywordsTo key by name), so the grammars were tuned against it.
- With the fix, every nested `body` counts. In programDefinition this adds the first words of dataDivision$body (SCREEN, COPY, …) and configurationSection$body (CLASS-CONTROL, …) as keywords for the whole program.
- Failures with it (run1): cobol85 SM103A (COPY no longer a computer name: 484:20 → 48:62; land 2291 → 22); diagrams_of_acucobol 20 sentences (acu6-152a DISPLAY SCREEN [SIZE] 80/132, acu6-164a/183a ... WINDOW SCREEN LINE n SCREEN COLUMN n); dialects words_which_are_names_elsewhere (CLASS-CONTROL); issues accept_and_display #29 (DISPLAY INDEPENDENT WINDOW SCREEN LINE 5 HANDLE h). semantics, interp, NIST samples and cobol85_pp passed.
- The ACU sentences seem to parse today only because SCREEN is taken as a name. The grammar needs real rules for them: DISPLAY format 4 (p. 6-152 of the ACUCOBOL-GT 8.1.3 Reference Manual) and the SCREEN LINE/COLUMN phrases. CLASS-CONTROL needs dialect marking so that it stays a name where it is one. SM103A without preprocessing needs a decision: the new message is honest, the old parse took COPY as a computer name.
- T0485 workarounds: still needed while fix 1 is out (golden full green with them). With fix 1, dataDivision's own body makes COPY a keyword anyway, so the headless first-entry restriction would no longer be what keeps SM103A as it is.

Not run: Java NIST/compiled (batch only).
## Notes for others
- 2026-12-25 16:53 pm: dispatched after batch 265 (main 6c6a8c9d7).
- 2026-12-25 17:29 grammar-engineer (for PM): T0530 fix 1 (keywords in scope by node) needs Cobol.kg work, which T0536/T0505 own now: ACU DISPLAY format 4 and SCREEN LINE/COLUMN phrases, CLASS-CONTROL dialect marking, and a decision on SM103A without preprocessing. Suggest a follow-up task after their merge (M, about 3-4 h). The core patch is two hunks in grammar.rs (Result).
- 2026-12-25 17:30 pm: scope narrowed to item (2) (acec17082); item (1) moved to T0548 (after T0505/T0536 merge). Review dispatched.
- 2026-12-25 17:33 pm: review must-fix (outcome cache loses furthest after %not restore). Sent back.
- 2026-12-25 17:39 pm: d230fd232 verified; re-review sent. Semantics/interp/NIST not rerun after d230fd232: batch covers them.
- 2026-12-25 17:42 pm: re-review must-fix (rule stack doubled under limiter closures via inside()). Sent back.
- 2026-12-25 17:45 pm: fix written, untested (box down 17:44). Next round: also check the new test fails without the fix.
- 2026-12-25 18:14 pm: 1f8b6e779 verified; re-review sent.
- 2026-12-25 18:15 pm: re-review PASS; ready-to-merge (1f8b6e779). Nit for T0548: reach_furthest doc line moved onto seen_from_here (parse.rs:2300).
- 2026-12-25 18:56 pm: in batch 268 (merge-tester).
- 2026-12-25 19:11 pm: merged in batch 268 (main 9aeef6825).
