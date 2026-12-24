---
id: T0408
title: "Pro*COBOL: tab in an EXEC SQL line as a registered unspecified point (unguaranteed: compiler tab stops)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 41
progress: 100
state: merged
started: 2026-12-25 02:04
finished: 2026-12-25 03:10
updated: 2026-12-25 03:10
commits: [510b30147, 98e5c29d4, 3145c4a9b, f00d9c708]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0408-sql-tab-point
branch: t0408-sql-tab-point
depends: batch 242 merged (Unspecified.java regenerated there)
claims: crates/cobaltite-parser/src/tokens.rs (tab refusal in EXEC SQL), crates/cobaltite-rules/unspecified/sql.toml, generated Unspecified.java, docs/evidence/README.md + docs/unspecified-behaviour.md + docs/using/input/README.md (en/zh/ja)
---

## Brief

T0405 (tasks/T0405-procobol-tab-and-ambiguous-host.md, Result) found no Oracle page that says how Pro*COBOL counts a tab in an EXEC SQL line; the guides defer to "your COBOL compiler" / system manuals (26 GUID-776F3ADD, GUID-B054DAC4 = 19c p.14-20). Under the unspecified-behaviour policy (design.md, T0356) this is a point no manual settles, so it goes into the central registry instead of a bare refusal: new USQ code, scope SQL, class unknown, `searched` = T0405's record. refuse (default) keeps today's refusal with the code in the message; measured: no allowed source (Oracle Free has no Pro*COBOL) so still refused; unguaranteed: accept, expanding the tab to the Micro Focus SOURCETABSTOP stops (default 8, HRCDRHCDIRCE, docs/using/input/README.md ~101) with a WARN naming the code. Tests drive a program with a tab in an EXEC SQL line to the refusal at default and to acceptance at unguaranteed (and the WARN), naming the pages. Add GUID-B054DAC4 to the existing citation (input.rs:483 per T0405). Search record into docs/evidence/README.md (en/zh/ja). Regenerate Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1); Java: the same point refused/accepted or "not yet" with reason.

## Time
- 2026-12-25 02:04 → 02:32 grammar-engineer (28 min)
- 2026-12-25 02:36 → 02:45 grammar-engineer (9 min)
- 2026-12-25 03:06 → 03:10 grammar-engineer (4 min)

## Log

- 2026-12-25 pm: created from T0405 Result (PM decision under the 12-24 policy, no new user decision needed). Starts after batch 242 merges.
- 2026-12-25 02:04 grammar-engineer: started; read brief and T0405 Result.
- 2026-12-25 02:10 grammar-engineer: refusal is in crates/cobaltite-rules/src/oracle.rs (input_line_check), not tokens.rs; also touching grammars/dialects.rs, pro_cobol.rs, backend/session.rs, project/lib.rs (policy_of), api types (ParserSettings::unspecified_command), cli main/run/reading/java.rs, cli tests/input.rs, unspecified-inventory.tsv, docs/evidence/sql.md and docs/using/input/procobol-options.md (en/zh/ja); none claimed by a running task. T0410 also edits unspecified/*.toml, Unspecified.java and docs/unspecified-behaviour.md: regenerate/merge at batch.
- 2026-12-25 02:14 grammar-engineer: design: USQ052 (scope SQL, unknown), values [compiler-tab-stops], unguaranteed only where the dialect has own tab stops (MF SOURCETABSTOP), else still refused with code; policy reaches the line check via Dialect::with_unspecified (CLI options; session from project [unspecified] + --unspecified); notice via unspecified::note, printed after lowering (run) and after reading (java).
- 2026-12-25 02:22 grammar-engineer: PM: T0412 found nothing on tabs; proceed.
- 2026-12-25 02:26 grammar-engineer: EC2: check --workspace --tests 0 warnings; rules lib oracle 26/26, rules unspecified 19/19, manual_pages 3/3, java unspecified 2/2 (Unspecified.java regenerated), project 44/44, cli input 48/48, mf_tabs 3/3. Docs en/zh/ja written. progress 80 (code+tests+docs done; golden full, sem/interp/backend running).
- 2026-12-25 02:30 grammar-engineer: golden full: cobol85 510/510, cobol85_pp 459/459, koopa 1/1, koopa_free 1/1, 0 differ; semantics+interp+backend 68 binaries ok, 0 failed. Committed 510b30147. progress 100.

- 2026-12-25 02:35 reviewer: review of 510b30147: PASS with nits. Design ok: one policy (cobaltite_project::policy_of shared by rules_of and syntax_of; CLI o.rules.unspecified into Dialect::with_unspecified), registry decide for refuse/measured/unguaranteed; every level driven by a program at its place (run, java, project [unspecified], --unspecified over a project) with code and message, stdout empty on refusal; Unspecified.java row; docs en/zh/ja; evidence in docs/evidence/sql.md. Nits: (1) docs/{,zh/,ja/}unspecified-behaviour.md: USQ052 was spliced into the USQ001-047 paragraph, leaving "`USQ013` is retired. They are refused by default, and no level accepts one yet: none has values" after the USQ052 block, which now reads as if USQ052 had no values; give USQ052 its own paragraph after USQ051 and restore the old sentence. (2) oracle.rs tab_refused: `registry().point(TAB_IN_SQL_LINE)?` returns None, i.e. accepts silently, if the point were missing; make it an expect/internal error. The hand-built text for unguaranteed-without-MF duplicates refusal_text. (3) main.rs format with --project: settings_for gets no unspecified_command, so `format --project . --unspecified USQ052=unguaranteed` still refuses while run/check accept (untested). (4) NOSOURCETABSTOP (Tabs::OneColumn) counts as compiler tab stops; untested. (5) --unspecified travels twice on the project path (settings.unspecified_command and the o.unspecified merge); idempotent, two carriers. (6) "no source may be measured for SQL" is the generic registry wording (Oracle Free is a SQL source for USQ051); pre-existing.
- 2026-12-25 02:44 grammar-engineer: nits 1-4 fixed in 98e5c29d4. (1) USQ052 has its own paragraph after USQ051, old sentence restored (en/zh/ja). (2) tab_refused: expect() for a missing point; refusal_text(..., &[]) for unguaranteed without MF. (3) format --project passes unspecified_command; test: format refuses no point with or without [unspecified], and --unspecified for format exits 2. (4) NOSOURCETABSTOP test: refused by default; under unguaranteed runs with warning, tab kept in the statement text. EC2: check 0 warnings; rules lib oracle 26/26, rules unspecified 19/19, manual_pages 3/3, java unspecified 2/2, cli input 48/48, cli format 39/39. Nits 5-6 left as asked.
- 2026-12-25 03:10 grammar-engineer: red fix. Merged main be5c393f4 (3145c4a9b, no conflicts; Unspecified.java already had USQ052). f00d9c708: tests/unspecified_sql.rs to the registry: 28 points, 19 in scope SQL (last USQ052), USQ052 search record docs/evidence/sql.md, procobol-tab-in-sql-text; USQ052 out of the refused-at-every-level loop like USQ051, new test a_tab_in_a_line_of_exec_sql_guid_776f3add (default Refused, measured NoSource, unguaranteed compiler-tab-stops with notice). Status line docs/{,zh/,ja/}unspecified-behaviour.md 223 -> 224, USQ 27 -> 28 (toml count 224). EC2: check --workspace --tests 0 warnings; cobaltite-rules 15 result lines all ok (unspecified_sql 4/4); cli input 48/48. (EC2 line in ec2.md not written: python missing locally, edit failed; run ~5 min.)

## Result

- Commit 510b30147 (branch t0408-sql-tab-point): the tab refusal (crates/cobaltite-rules/src/oracle.rs tab_refused) is the point USQ052 (sql.toml; SQL, unknown; values [compiler-tab-stops]).
  - refuse (default): the old text plus the registry text and code.
  - measured: refused (no source for SQL).
  - unguaranteed: accepted with the notice only where the dialect has its own tab stops (MF SOURCETABSTOP, HRCDRHCDIRCE); other dialects are still refused, with the code and the reason.
- Plumbing: InputLines.tabs and InputLines.compiler_tab_stops; Dialect::with_unspecified (with_pro_cobol_options keeps the level). CLI options path in main.rs. Project or session path: ParserSettings::unspecified_command plus cobaltite_project::policy_of, which rules_of also uses. CLI run.rs and reading.rs pass --unspecified to the settings. java.rs prints the notices drained after each read (java used to drop notices from the thread sink).
- Tests: oracle.rs tab_in_a_line_of_a_block_is_point_usq052_guid_776f3add_guid_b054dac4; input.rs pro_cobol_tab_in_sql_text_usq052_guid_776f3add_guid_b054dac4. The input.rs test covers refuse, measured and unguaranteed (with and without MF), stops 8 and 4 through literal bytes against the description, a project ([unspecified] and --unspecified), and java at both levels. The existing input.rs:483 comment now names GUID-B054DAC4.
- Runs (EC2): check --workspace --tests 0 warnings; rules lib oracle 26/26; rules unspecified 19/19; manual_pages 3/3; java unspecified 2/2; project 44/44; cli input 48/48; mf_tabs 3/3; golden full 0 differ; semantics+interp+backend 68 result lines ok. Not run: NIST (batch).
- Docs en/zh/ja: evidence/sql.md#procobol-tab-in-sql-text (search record incl. T0412); unspecified-behaviour.md (table row and USQ052 paragraph); using/input/procobol-options.md (the tab bullet). Plus unspecified-inventory.tsv row. Compatibility tables unchanged: support stays refused by default; unguaranteed is opt-in.
- Merge note: T0410 also edits unspecified/*.toml, Unspecified.java and unspecified-behaviour.md. Regenerate Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1) after merging both; the registry table must hold both rows.
- Red fix (f00d9c708, after merging main be5c393f4): rules tests/unspecified_sql.rs counts USQ052 (28 points, 19 SQL) and tests its levels; status line 224 points, USQ 28 (en/zh/ja).

## Notes for others
- 2026-12-25 02:03 pm: batch 242 merged; dispatched from main 6fc7a3406.
- 2026-12-25 02:32 pm: verified 510b30147; review dispatched. Touched project/lib.rs and cli main/run/reading/java.rs — T0415 told.
- 2026-12-25 02:35 pm: review pass w/ nits; 1-4 sent back (doc paragraph, missing point = internal error, format --project policy, NOSOURCETABSTOP test).
- 2026-12-25 02:45 pm: verified 98e5c29d4 (nits 1-4); ready-to-merge (batch 243).
- 2026-12-25 03:06 pm: taken out of batch 243: red on its own. 510b30147 adds USQ052 but tests/unspecified_sql.rs still expects 27 points / 18 in scope SQL / USQ051 only with values (sql_points_and_their_scopes l.27, sql_points_are_refused_at_every_level l.47). Fix on branch after merging main be5c393f4 (status line count now 223 without USQ052).
- 2026-12-25 03:10 pm: verified 3145c4a9b + f00d9c708 (registry tests 28/19, new level test, status 224); ready-to-merge (batch 244).
- 2026-12-25 03:33 pm: merged in batch 244, main 518d98092 (3276 passed, golden 3/3, NIST same, oracle 84, mq 21).
