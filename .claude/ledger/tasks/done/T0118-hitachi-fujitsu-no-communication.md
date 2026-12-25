---
id: T0118
title: "Hitachi and Fujitsu run rules: no ISO communication module (Hitachi CD/SEND/RECEIVE belong to OpenTP1)"
owner: runtime-engineer
state: merged
priority: medium
size: S
estimate_h: 0.8
actual_min: 8
progress: 100
started: 2026-12-23 09:11
finished: 2026-12-23 09:19
worktree: ../koopa-rs-t0118-cd-run-rules
branch: t0118-cd-run-rules
depends: []
claims:
  - crates/cobaltite-rules/rules/{Hitachi,Fujitsu}*-run.toml
  - tests naming the pages
  - docs/{,zh/,ja/}communication.md
evidence:
  - COBOL2002 言語 拡張仕様編 3021-3-605-60 ch. 8
  - OpenTP1 V7 プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0 ch. 3 p. 419
  - NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0 ch. 2
commits: [57187aa46]
updated: 2026-12-23 09:32
---

## Brief

User-approved follow-up of T0072 (tasks/T0072-…, Result, page IDs there): set the run rules so the ISO communication module is refused for Hitachi and Fujitsu, with tests naming the pages. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-23 09:11 → 09:19 runtime-engineer (8 min)
- 2026-12-23 09:20 → 09:32 reviewer (12 min)

## Log

- 2026-12-22 00:48 pm: created
- 2026-12-23 09:12 runtime-engineer: started in koopa-rs-t0118-cd-run-rules (tip 2bffa4228). No HITACHI/FUJITSU run files exist, so `run` is refused as a whole by missing rules. Plan: HITACHI-run.toml and FUJITSU-run.toml with only run.communication = "none" (manual), extended by HITACHI.toml/FUJITSU.toml (+ BUILT_IN in rules lib.rs, needed to load them); tests naming the pages; docs communication.md and compatibility rows. progress 10%.
- 2026-12-23 09:15 code + tests written: rules tests/files.rs `hitachi_and_fujitsu_have_no_communication_module`; interp tests/communication.rs `hitachi_and_fujitsu_refuse_the_communication_module` (whole run refused for missing rules; with GC run rules filled in, the CD is refused by run.communication). EC2 run 1: files.rs `rules_for_executing` failed on the Fujitsu missing count 68 (now 67), fixed at both asserts. progress 70%.
- 2026-12-23 09:17 EC2: `cargo test -p cobaltite-rules` all binaries ok (66+9+16+16+2+4+6+3+7+0, manual_pages 2/2); interp communication 11/11, micro_focus 164/164 (4 ignored), pointers 16/16; `cargo check --locked --workspace --tests` 0 warnings. Docs: communication.md + compatibility.md row (en/zh/ja); todo.md item 877 removed (resolved). Commit 57187aa46. progress 100%.
- 2026-12-23 09:32 reviewer (read only, 12 min): MERGE. Pages checked in reference PDFs: 3021-3-605-60 ch. 8 (8.1 OpenTP1 を対象, 構文解析だけ; CD 一般規則 2), 3000-3-D55-A0 printed p. 419 (DML only with TP1/Server Base; CODASYL 1981 is in the front matter), B1WD-3304-05ENZ0 ch. 2 (ten modules, none for communication). HITACHI64/FUJITSU64 extend HITACHI/FUJITSU, so they inherit; test covers all four. 68->67 right (only run.communication now known); no other expectation changed; cli rules.rs FUJITSU refusal still holds. Docs en/zh/ja, row cites pages. Minor, not blocking: compatibility.md "Executing programs" has an RM bullet but none for Hitachi/Fujitsu run files; OpenTP1 DML execution has no todo line.

## Result

- New `crates/cobaltite-rules/rules/HITACHI-run.toml` and `FUJITSU-run.toml` (only `run.communication = "none"`, evidence manual), extended by HITACHI.toml / FUJITSU.toml, registered in BUILT_IN (rules src/lib.rs). HITACHI64/FUJITSU64 inherit.
- Effect: runs of these dialects are still refused as a whole (66/67 other run rules unknown); the CD can never reach cobaltite-mcs, and is refused by the rule once the other rules are known.
- Tests name 3021-3-605-60 ch. 8, 3000-3-D55-A0 ch. 3 p. 419, B1WD-3304-05ENZ0 ch. 2. These IDs are not matched by manual_pages (T0108 widens the matcher).
- Touched outside the literal claims (needed): HITACHI.toml, FUJITSU.toml, rules src/lib.rs BUILT_IN, docs compatibility.md (en/zh/ja), docs/todo.md.
- Open: the OpenTP1 DML (CD/SEND/RECEIVE/COMMIT/ROLLBACK under HITACHI) is not executed.

## Notes for others
- 2026-12-23 09:10 pm: dispatched from main be2c74869 (more parallel work, user 09:10).
- 2026-12-23 09:20 pm: 57187aa46 verified (trailer, clean tree); sent to rules-reviewer.
- 2026-12-23 09:22 pm: review passed (merge); minors 1-2 go to T0303.
- 2026-12-23 10:07 pm: merged in batch 218b (main 789470cce, 2927/0, NIST unchanged).
