---
id: T0619
title: "MF: words of managed COBOL (NEW, DECIMAL, CREATE, RAISE, AWAIT, END-TRY, END-SYNC) as data names in native programs"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1
actual_min: 52
progress: 100
state: merged
worktree: ../koopa-rs-t0621-mf-display-words
branch: t0621-mf-display-words
depends: T0564
commits: 283218fdf 7498ede7d bafb4c2b1
claims: same as T0621, same agent, after it; crates/cobaltite-core/src/{names,parse}.rs, crates/cobaltite-grammars/{src/dialects.rs,words/MF-MANAGED.txt}, crates/cobaltite-interp/tests/managed_words_as_names.rs
---

## Brief

T0564 (tasks/T0564-names-elsewhere-words.md, Result and Open) left these words pinned in crates/cobaltite-parser/tests/names_elsewhere.tsv: the grammar does not tell managed from native code, so valid native MF code using them as data names is misparsed. Find the MF pages on which directives make code managed (ILGEN, JVMGEN, ...) and whether the words are reserved in native code (2.3U2 first). Then free them in native programs. Look also at EXCEPTION-OBJECT, CONSTANT and CONDITION-VALUE (2.3U2). Done: tsv shrinks or the reason with its page stands there; tests as in T0564; golden full; docs en/zh/ja.

## Time
- 2026-12-26 02:52 → 2026-12-26 03:24 grammar-engineer (33 min, test runs included)
- 2026-12-26 03:29 → 2026-12-26 03:35 grammar-engineer (6 min)
- 2026-12-26 03:37 → 2026-12-26 03:39 grammar-engineer (2 min)
- 2026-12-26 04:19 → 2026-12-26 04:30 grammar-engineer (11 min, test runs included)

## Log

- 2026-12-26 02:05 pm: created from the T0564 report.
- 2026-12-26 02:56 grammar-engineer: started while the T0621 batch runs. Pages: MGD column of HRLHLHARES01U005 (NET up to 2.3) = JVMGEN, ILGEN or DOTNET; HRCDRHCDIRBL, HRCDRHCDIRCR, GUID-A042F670: off by default, command line only, not in $SET, so a source does not say which it is; HRLHLHNOTN: extra words reserved only with their directive. So: a source which defines an item of such a name is native, and the word is a name in all of it (Names::with_absent in cobaltite-core); no large change. With ILGEN, DOTNET or JVMGEN from outside the words are reserved (words/MF-MANAGED.txt). CONSTANT, EXCEPTION-OBJECT and BIT the same by column I2. Code, tests, docs and tsv (MF rows of SX4.0SP1 to 12.0 all gone) written, not yet tested. progress 50 (written, of written + tested + committed).

- 2026-12-26 03:22 grammar-engineer: found while testing: CREATE, DECLARE, SYNC and TRY after SET were swallowed as unknown text of the SET; fixed in somethingFollowingAStatement. Committed 283218fdf, see Result.
- 2026-12-26 03:24 grammar-engineer: 7498ede7d adds the cases of a file and an index to the test; check 0 warnings, dialects 175/175.
- 2026-12-26 03:29 grammar-engineer: review MUST-FIX (3) taken up; box is stopped, code only. progress 80 (fixes and their test runs left).
- 2026-12-26 03:35 grammar-engineer: review fixes written, UNCOMMITTED on 7498ede7d, not compiled or tested (box stopped). blocked: needs EC2. progress 90 (test run and commit left).
  1. dialects.rs: a period directly before a word ends no sentence (pieces_and_touching), so System.Decimal. is no paragraph.
  2. MF-MANAGED.txt has the versions, extracted from the column NET/MGD of every table in reference/: SX4.0SP1, SX4.0SP2, NE5.0 (= 2.1 to 2.3), 2.3U1 (= 3.0), 4.0, 6.0, 10.0 English (adds CONSTANT). Differs from the review: NULLABLE is in the table of 6.0, not first in 8.0. Dialect::reserves_for_managed reads it.
  3. ILGEN default corrected: ILGEN"MAIN" from 2.3 Update 2 on; HRCDRHCDIRBL of 2.3 Update 1 still says NOILGEN.
  Doubts: ISO2002 words and AWAIT marked as inferred in the docs; with ILGEN, DOTNET or JVMGEN no word is taken out of the syntax (CONSTANT clause stays); ilgen, dotnet, jvmgen are switches apart; Cobol.kg:4682 unchanged, as marks do not change the parse: new test for IBM, ILE, GC, RM, FUJITSU, TANDEM, ISO:2014, MF after SET, CALL, ACCEPT, GO TO.
  Tests to run: cargo check --locked --workspace --tests (0 warnings); -p cobaltite-parser --test dialects first (new: micro_focus_managed_words_of_each_version_hrlhlhares01u005, words_of_statements_after_set_call_accept_and_go_to_guid_057a5a55; changed: micro_focus_managed_words_as_keywords_hrlhlhares01u005); then -p cobaltite-core -p cobaltite-grammars -p cobaltite-kg -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp -p cobaltite-java, cli --test mq_mode, rules --test manual_pages, all --no-fail-fast; COBALTITE_GOLDEN=full --release cli --test golden; NIST sample (cli --test nist).
- 2026-12-26 03:38 grammar-engineer: re-review item done, uncommitted, not compiled: type_at_the_end asserts no typedefName; paragraph DECIMAL alone after a line end and after a `*>` comment, fixed and free format, asserts typedefName 1. State stays blocked: needs EC2.

  EC2 commands, from the workstation. First:

  ```
  bash C:/Users/lhttjdr/.cobaltite/ec2/ec2.sh t0621-mf-display-words 'cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects 2>&1 | grep -E "test result|FAILED|panicked|^error|left:|right:|overflow|signal:|^warning"'
  ```

  When it is green, the whole run, inside ec2.sh t0621-mf-display-words '...' (expected: 0 warnings, 0 failed, golden 3/3 with 0 differ, NIST 5/5):

  ```
L=/tmp/t0621-b.log
cargo check --locked --workspace --tests > $L.check 2>&1; grep -cE "^warning" $L.check; grep -E "^error" $L.check | head
cargo test --locked --no-fail-fast -p cobaltite-core -p cobaltite-grammars -p cobaltite-kg -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp -p cobaltite-java > $L 2>&1
cargo test --locked --no-fail-fast -p cobaltite-cli --test mq_mode >> $L 2>&1
cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages >> $L 2>&1
COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden -- --nocapture > $L.g 2>&1
cargo test --locked --release --no-fail-fast -p cobaltite-cli --test nist -- --nocapture > $L.n 2>&1
awk '/^test result/{n++;p+=$4;f+=$6;i+=$8} END{print "results",n,"passed",p,"failed",f,"ignored",i}' $L
grep -hE "FAILED|panicked|^error|overflow|signal:" $L $L.g $L.n | grep -v "\.\.\. ok" | cut -c1-400 | head -40
echo golden; grep -E "test result|differ|/510|/459" $L.g | tail -8; echo nist; grep -E "test result|Skipped" $L.n | head
rm -rf /home/ubuntu/standard-85/w/t0621-mf-display-words/target/tmp
  ```

  Then commit the 6 files with the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`, and delete target/release of the worktree.
- 2026-12-26 04:30 grammar-engineer: EC2 run green at the first try; committed bafb4c2b1. With the System.Decimal fix switched off, micro_focus_managed_words_as_keywords fails (typedefName 1, expected 0).

## Result

- bafb4c2b1 (review fixes): check --workspace --tests 0 warnings; core, grammars, kg, parser, semantics, interp, java, cli mq_mode, rules manual_pages 2626 passed, 0 failed, 6 ignored; golden full 3/3 (510/510, 459/459, koopa 1/1, koopa_free 1/1). NIST left to the batch.
- 283218fdf: a source which defines an item, file, index or paragraph named NEW, DECIMAL, CREATE, DECLARE, RAISE, AWAIT, END-TRY, END-SYNC, CONDITION-VALUE, CONSTANT, EXCEPTION-OBJECT or BIT is native, and the word is a name throughout. Without such an item the managed syntax parses as before. ILGEN, DOTNET and JVMGEN from outside reserve the words of column MGD, and the message names the directive.
- Cobol.kg: CREATE, DECLARE, SYNC and TRY after a SET are statements (GUID-057A5A55).
- names_elsewhere.tsv: no row left for SX4.0SP1 to 12.0. MF levels 1 to 9 and products before SX4.0SP1 still have other words.
- Tests: micro_focus_managed_words_are_names_in_native_code_hrlhlhares01u005, micro_focus_managed_words_as_keywords_hrlhlhares01u005, interp managed_words_as_names. Docs strict-mode.md en/zh/ja. No spec changed, so no overview.
- Runs: check --workspace --tests 0 warnings; core, grammars, kg, parser, semantics, interp, java, cli mq_mode, rules manual_pages 2624 passed, 0 failed, 6 ignored; golden full 3/3 (510/510, 459/459, koopa 1/1, koopa_free 1/1); NIST sample 5/5.

- Open: a paragraph RAISE., END-TRY. or END-SYNC. that is the only such name in a native source is still read as the statement (in strict-mode.md).

## Notes for others
- 2026-12-26 02:58 grammar-engineer: claims widened by core names.rs and parse.rs, grammars dialects.rs, a new interp test file; no running or review task claims them (checked). T0596 claims interp micro_focus_* tests, so micro_focus.rs is left alone.
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0621-mf-display-words); estimate now 1 h.
- 2026-12-26 03:24 pm: 283218fdf + 7498ede7d seen; review dispatched.

## Review

- 2026-12-26 03:29 rules-reviewer: 283218fdf + 7498ede7d MUST-FIX (3).
  1. crates/cobaltite-grammars/src/dialects.rs:3111-3168 (declared_where, pieces): a managed source is misread as native: pieces splits System.Decimal at the dots, so ". DECIMAL ." counts as a paragraph (only RAISE, END-TRY, END-SYNC exempt). 01 D DECIMAL. ... PROCEDURE DIVISION. DECLARE E AS TYPE System.Decimal. (type system.decimal: BKDBDBDTYPS014 of 7.0). Same for any type name ending in one of the words. A paragraph name needs a real sentence end before it (period + space or line end). Test it.
  2. crates/cobaltite-grammars/words/MF-MANAGED.txt has no versions, but column MGD/NET of HRLHLHARES01U005 changes: 2.1, 2.2U2, 2.3 have no row for CREATE, DECLARE, END-SYNC, LIST, DICTIONARY and 20 more; BYTE from 4.0, ATTACH from 6.0, NULLABLE from 8.0; PARENT (MGD 2.3U1 to 5.0) is missing. MF:2.3U2 JVMGEN 01 BYTE PIC X. and MF:2.3 ILGEN 01 LIST PIC X. are wrongly reserved; 01 PARENT PIC X. on 2.3U2 JVMGEN is not reported. Docs and test comment on CREATE, DECLARE, END-SYNC before 2.3U1 are wrong.
  3. "Off by default" is wrong for ILGEN: HRCDRHCDIRBL of 2.3U2 (also 3.0, 11.0) says default ILGEN"MAIN"; only 2.1 and 2.3 say NOILGEN. Correct strict-mode.md en:213 (zh, ja), dialects.rs:241, tests/dialects.rs comment. The conclusion can stand: ILGEN is for .NET COBOL only and not allowed in $SET.
  Doubts: "defines it, therefore native" rests on the pages only for the MGD words: CONSTANT, EXCEPTION-OBJECT, BIT (ISO2002) and AWAIT (no table) are our inference, say so in the docs; with JVMGEN an item CONSTANT turns off the managed field clause CONSTANT (Cobol.kg:2980); paragraph RAISE./END-TRY./END-SYNC. as the only such name still read as a statement (list as open); Cobol.kg:4682 adds all of verbPhrase for every dialect, only MF after SET tested; DOTNET NOILGEN clears DOTNET and JVMGEN ILGEN NOILGEN loses JVMGEN without a page.
- 2026-12-26 03:29 pm: sent back; code first, no box.
- 2026-12-26 03:35 pm: re-review of the uncommitted fixes dispatched.
- 2026-12-26 03:37 pm: re-review: code accepted, one test (type_at_the_end) sent back; no further review if the EC2 run is green.
- 2026-12-26 03:38 pm: test assertions seen in the tree; ready for the EC2 round of batch 279.
- 2026-12-26 04:30 pm: bafb4c2b1 verified; batch 279.
- 2026-12-26 05:13 pm: the batch found a missing line: MF-MANAGED.txt in LISTS of apps/cobaltite-lsp/src/words.rs; fixed in the merge. A new word list needs the cobaltite-lsp tests too.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
