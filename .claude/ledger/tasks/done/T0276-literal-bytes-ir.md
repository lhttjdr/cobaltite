---
id: T0276
title: "T0273 S2: IR bytes_of uses the recorded codes; interpreter tests"
owner: runtime-engineer
priority: high (Japanese)
size: M
estimate_h: 3.5
actual_min: 22
progress: 100
state: merged
worktree: ../koopa-rs-t0276-literal-bytes-ir
branch: t0276-literal-bytes-ir
depends: [T0275]
claims: [cobaltite-ir lower.rs bytes_of, semantics model hand-over, interp tests]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
updated: 2026-12-23 06:56
finished: 2026-12-23 06:56
commits: [cf3b7dc19]
started: 2026-12-23 06:34
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S2. Keep scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 06:34 → 06:56 runtime-engineer (22 min)

## Log

- 2026-12-23 pm: created from the T0273 design.
- 2026-12-23 06:36 runtime-engineer: started; read T0273 design S2, T0275 Result, T0281 rule.
- 2026-12-23 06:45 runtime-engineer: sem Options/Model `source_bytes: Arc<SourceBytes>` (cli run.rs, reading.rs, java.rs, backend default); Lowerer::bytes_of -> bytes_with_codes (tokens of the node or of with_codes_of: one for one in order, else the single code of the char, else refuse naming both codes); constants/RM VALUE via with_codes_of; national N literal with two-code char refused (HRLHLHCLANU014F003). T0278 decode_checked_kept not needed here (single recorded bytes decoded with decode_strict_with).
- 2026-12-23 06:50 runtime-engineer: new interp tests two_code_literals.rs 5/5 (VALUE, 88, MOVE, compare, ALL, DISPLAY, WRITE, 78; continuation/COPY/REPLACING; text refused; one-node two codes refused; N literal refused). EC2 disk was 100% full: deleted target/ of merge-210/211 (pushed). -p ir semantics interp: 51 binaries, 1135 passed, 0 failed. Docs input.md + compatibility.md en/zh/ja. progress 80% (code, tests, docs done; check/manual_pages/golden full and commit left).

## Result

Done. Commit cf3b7dc19 on t0276-literal-bytes-ir (from t0275 e9f121254).

- Hand-over: `sem::Options::source_bytes` and `sem::Model::source_bytes` (Arc<SourceBytes>); cli run.rs (both readers), reading.rs (check/lint), java.rs pass the parse's codes; backend/LSP default empty (no lowering there).
- IR: `Lowerer::bytes_of` -> `bytes_with_codes` when encode_with fails: codes from `node.tokens_after_preprocessing()` via `SourceBytes::codes_in`, only from files read in the same encoding; if the recorded chars equal the text's unknown chars one for one, each takes its own (one literal may have both codes); else the single code of that char in the node; else refused (two codes named, HRLHLHDBCS0ZU902; or "not read from a file in <enc>"). `with_codes_of(origin, ..)` (RefCell) for constants (operands.rs, cics.rs) and RM VALUE register; error positions stay at the use.
- national.rs: N literal with a two-code char refused (HRLHLHCLANU014F003), kept per PM.
- Tests (EC2): new crates/cobaltite-interp/tests/two_code_literals.rs 5/5; -p cobaltite-ir -p cobaltite-semantics -p cobaltite-interp 51 binaries, 1135 passed, 0 failed; check --workspace --tests 0 warnings; manual_pages 2/2; COBALTITE_GOLDEN=full release golden 3/3. NIST not run (batch).
- Docs: input.md (en/zh/ja) refusal list + new paragraph; compatibility.md (en/zh/ja) new row ◐ (native, Java, EXEC SQL untested -> S3, S5).
- Note: MF fixed format cuts the continued line at column 72 in bytes (≒ counts 2), so the test expects 40 B (parser test layout had 41 chars).
- EC2 disk was 100% full at 06:47; deleted target/ of merge-210 and merge-211 (pushed batches); logged in ec2.md.

## Notes for others
- 2026-12-23 06:34 pm: dispatched from t0275-literal-bytes-reader e9f121254.
- 2026-12-23 pm note (from T0278): core util.rs now has decode_checked_kept (decoder that keeps the recorded codes) on branch t0278-literal-bytes-format; reuse instead of writing another.
- 2026-12-23 06:50 pm note (from T0281): keep the national-literal refusal (HRLHLHCLANU014F003) in this task; T0281 will add names and literal comparison tests after you commit, using sem::Options::source_bytes. EC2 disk was full; cleared.
- 2026-12-23 06:54 pm: verified cf3b7dc19; ready-to-merge. T0277, T0280 branched from it; T0281 resumes.
- 2026-12-23 07:28 pm: merged in batch 214 (main d8963a744, pushed).
