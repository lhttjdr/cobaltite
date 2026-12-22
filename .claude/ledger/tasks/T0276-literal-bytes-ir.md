---
id: T0276
title: "T0273 S2: IR bytes_of uses the recorded codes; interpreter tests"
owner: runtime-engineer
priority: high (Japanese)
size: M
estimate_h: 3.5
actual_min: 0
progress: 80
state: running
worktree: ../koopa-rs-t0276-literal-bytes-ir
branch: t0276-literal-bytes-ir
depends: [T0275]
claims: [cobaltite-ir lower.rs bytes_of, semantics model hand-over, interp tests]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
updated: 2026-12-23 07:00
started: 2026-12-23 06:34
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S2. Keep scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 06:34 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from the T0273 design.
- 2026-12-23 06:36 runtime-engineer: started; read T0273 design S2, T0275 Result, T0281 rule.
- 2026-12-23 06:50 runtime-engineer: sem Options/Model `source_bytes: Arc<SourceBytes>` (cli run.rs, reading.rs, java.rs, backend default); Lowerer::bytes_of -> bytes_with_codes (tokens of the node or of with_codes_of: one for one in order, else the single code of the char, else refuse naming both codes); constants/RM VALUE via with_codes_of; national N literal with two-code char refused (HRLHLHCLANU014F003). T0278 decode_checked_kept not needed here (single recorded bytes decoded with decode_strict_with).
- 2026-12-23 07:00 runtime-engineer: new interp tests two_code_literals.rs 5/5 (VALUE, 88, MOVE, compare, ALL, DISPLAY, WRITE, 78; continuation/COPY/REPLACING; text refused; one-node two codes refused; N literal refused). EC2 disk was 100% full: deleted target/ of merge-210/211 (pushed). -p ir semantics interp: 51 binaries, 1135 passed, 0 failed. Docs input.md + compatibility.md en/zh/ja. progress 80% (code, tests, docs done; check/manual_pages/golden full and commit left).

## Result

## Notes for others
- 2026-12-23 06:34 pm: dispatched from t0275-literal-bytes-reader e9f121254.
- 2026-12-23 pm note (from T0278): core util.rs now has decode_checked_kept (decoder that keeps the recorded codes) on branch t0278-literal-bytes-format; reuse instead of writing another.
- 2026-12-23 06:50 pm note (from T0281): keep the national-literal refusal (HRLHLHCLANU014F003) in this task; T0281 will add names and literal comparison tests after you commit, using sem::Options::source_bytes. EC2 disk was full; cleared.
