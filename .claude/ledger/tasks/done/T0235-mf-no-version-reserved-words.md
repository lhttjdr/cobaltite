---
id: T0235
title: "MF without a version: rules say 'the last level' but the reserved-word lists give none"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.4
actual_min: 7
progress: 100
state: merged
worktree: ../koopa-rs-t0235-mf-no-version-words
branch: t0235-mf-no-version-words
depends: [T0161]
claims: [crates/cobaltite-rules/src/lib.rs (~524), Dialect::reserves for MF without version]
evidence: [tasks/T0161-lsp-hover-completion.md Log (reviewer 00:48)]
commits: [b627139b0]
updated: 2026-12-23
---

## Brief

From the T0161 pre-review: cobaltite-rules/src/lib.rs:524 treats Micro Focus with no version as "the last level", while `Dialect::reserves` returns None for plain `dialect = "mf"`, so the parser and the LSP use no reserved-word list. Decide from the manuals (MFLEVEL default, the reserved-word pages) which is right, make both agree, test with the page ID, docs en/zh/ja. Start after T0161 is merged (the LSP word cache keys on Dialect).

## Time

- 2026-12-23 01:08 → 01:13 grammar-engineer (5 min)
- 2026-12-23 01:13 → 01:15 grammar-engineer (2 min)

## Log

- 2026-12-23 pm: created from the T0161 pre-review.
- 2026-12-23 01:09 grammar-engineer: premise re-checked by reading code (worktree at 08c978223). `MF` is `versioned(...)` (dialects.rs:657), so `Dialect::from_name("MF")` has version 12.0 → table 11.0, level 24 (`micro_focus_level`), and `reserves` is Some for every word; `MF:24` maps to 12.0 too (MF_LEVELS). Rules: `MF.toml` syntax = "MF", `level_of_micro_focus()` None = "the last level"; every caller treats None as above any bound (`is_some_and(l <= n)` false, options.rs:3449 `is_none_or(level >= 24)`). So rules and parser already agree on 24. Manual: LANGLEVEL page of VC 12.0 (`~E4ZeWhLTSvyOkPcN7EanA`, reference/micro-focus/visual-cobol-12.0-en) and HRCDRHCDIR4E of 11.0: default LANGLEVEL"24", 24 = 11.0 or later.
- 2026-12-23 01:10 grammar-engineer: "MFLEVEL without version → OC4.1 table" is not so: `with_outside`/`with_directives` keep version 12.0 and `reserves_itself` takes `micro_focus_table(version)` = 11.0 file at `word_directives.mf_level`; the OC4.1 fallback in `micro_focus_version` is only for a version that is no product (MF:10 is mapped to OC4.1 by from_name, which is that level's product, as documented). This matches HRCDRHCDIR4E ("enables the reserved words" of the level in the product's table). No code change.
- 2026-12-23 01:11 grammar-engineer: real disagreement found in docs: dialect-versions.md (en/zh/ja) still said levels 23/24 (and `MF`, `MFLEVEL`) take the words of 22 and "there is no version 12.0 here", stale since the English 10.0–12.0 tables were taken (2026-12-18). Rewrote both paragraphs (en/zh/ja). Added test `micro_focus_without_a_version_e4zewhltsvyokpcn7eana` (dialects.rs tests module): MF = MF:24 = 12.0 level 24, reserves IGNORING/CONDITION-VALUE/JSON; MF:10.0 not IGNORING; Rules MF level None, no communication, MF:12.0 level = parser level; MFLEVEL"10" from outside keeps 12.0 and drops JSON/IGNORING/FORMAT while MF:OC4.1 reserves FORMAT. Uncommitted (box not for this task). progress 90% (only the EC2 run and commit left).

- 2026-12-23 01:14 grammar-engineer: EC2 (box up for T0159): check -p cobaltite-grammars --tests no warnings; grammars lib micro_focus 1/1 (new test ok); rules manual_pages 2/2; target/tmp deleted. Committed b627139b0. progress 100%.

- 2026-12-23 01:15 reviewer: b627139b0 pass. LANGLEVEL page (~E4ZeWhLTSvyOkPcN7EanA, main reference/) reads 23 = 10.0, 24 = 11.0 or later, default LANGLEVEL"24"; test matches code (versioned MF -> 12.0/table 11.0, MF_LEVELS 24 -> 12.0, with_outside keeps version, FORMAT absent from 11.0.txt, at 7 in OC4.1.txt); en/zh/ja agree, CJK spacing ok; no other doc keeps the 'words of 22 / no 12.0' claim (grep docs/). No findings.

- 2026-12-23 01:26 merged in batch 206 (merge f4044dd38, main pushed); full merge test green: check 0 warnings, 2677 passed/0 failed in 212 binaries, golden full 0, NIST Java 380/383/382, compiled 392/403/403

## Result

- Decision: rules and parser already agree and match the manual. `MF` without a version = Visual COBOL/ED 12.0 at its default LANGLEVEL"24" (`~E4ZeWhLTSvyOkPcN7EanA` of 12.0, HRCDRHCDIR4E of 11.0); rules' "None = the last level" is that same 24. MFLEVEL without a version takes the 12.0 table up to that level (not OC4.1). No code change.
- Fixed: stale docs in dialect-versions.md en/zh/ja ("23/24 and MF take the words of 22", "no version 12.0").
- Test added: `micro_focus_without_a_version_e4zewhltsvyokpcn7eana` in crates/cobaltite-grammars/src/dialects.rs (tests module). Passed on EC2.
- Committed b627139b0 in t0235-mf-no-version-words: crates/cobaltite-grammars/src/dialects.rs, docs/{,zh/,ja/}dialect-versions.md. compatibility.md: no support change, tables untouched. No grammar/word-table change → golden full not needed.
- EC2 commands (run 01:14, all green):
  - `ec2.sh t0235-mf-no-version-words 'cargo test --locked --no-fail-fast -p cobaltite-grammars --lib micro_focus_without_a_version 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - `ec2.sh t0235-mf-no-version-words 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"'`
  - `ec2.sh t0235-mf-no-version-words 'cargo check --locked -p cobaltite-grammars --tests 2>&1 | grep -E "^(warning|error)" ; rm -rf target/tmp'`
  - committed b627139b0.

## Notes for others
- 2026-12-23 pm: note from T0161 (tasks/T0161-lsp-hover-completion.md Open): with MFLEVEL but no version the parser uses the OC4.1 word table; include in the decision.
- 2026-12-23 pm: T0161 found on EC2 that plain dialect = "mf" does get a reserved-word table in the parser (MF:11.0 offers JSON, MF:OC4.1 not; MFLEVEL"10" removes JSON). Re-check the premise from the T0161 pre-review before working. (src: tasks/T0161-lsp-hover-completion.md Log 00:59)
- 2026-12-23 pm: dispatched (box down for this task; write uncommitted, pre-review, test in the next round).
- 2026-12-23 pm: review passed; ready-to-merge (batch with T0159).
