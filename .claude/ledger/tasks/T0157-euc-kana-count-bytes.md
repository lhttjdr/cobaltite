---
id: T0157
title: EUC half-width katakana counts bytes (drop the T0123 refusal; check the MF fixed-format reader)
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0157-euc-kana-bytes
branch: t0157-euc-kana-bytes
depends: [T0123, T0154]
claims: [crates/cobaltite-rules/src/oracle.rs (EUC half-width kana refusal only), its tests, apps/cobaltite-cli/tests/input.rs (new EUC cases), the MF fixed-format reader only if it does not count bytes, docs/{,zh/,ja/}input.md EUC sentence]
evidence: [docs/evidence.md#euc-halfwidth-kana-columns (T0154, commit e00aea2d7, branch t0154-euc-kana): MF HRCDRHCDIRCH (FLAGEUC message 1092), HRLHLHINTR01U999, glossary HRLHLHGLOS01: a column is a byte; Pro*COBOL indirect evidence also bytes]
commits: []
updated: 2026-12-22
---

## Brief

T0154 found that Micro Focus columns count bytes and Pro*COBOL's indirect evidence agrees, so an EUC half-width katakana (2 bytes) takes 2 columns: byte count and area count never differ. User decision (count bytes of --encoding) applies.

1. Drop the EUC half-width katakana refusal added in T0123 (8203f8dd7; oracle.rs, `moved` / area check) and count its bytes like any other character.
2. Check that the MF fixed-format reader counts bytes of `--encoding` for columns 7/8/72/73; if not, fix it at the source (that may touch grammars/core: say so, merge then needs golden full).
3. Tests naming HRCDRHCDIRCH and HRLHLHINTR01U999: an EUC line whose half-width katakana pushes text past byte 72, so that text is ignored as columns 73–80; the same line in Shift_JIS stays in area B. Both for Pro*COBOL and an MF fixed-format source.
4. Docs en/zh/ja: input.md sentence on EUC half-width kana; cite docs/evidence.md#euc-halfwidth-kana-columns (merge T0154's e00aea2d7 into this branch first, so the anchor exists).

Done: related tests green on EC2, check --tests 0 warnings, committed, state review.

## Time

- pm 2026-12-22: 5 min (brief)
- 2026-12-22 03:45 → (open) procobol-engineer

## Log
- 2026-12-22 03:45 procobol-engineer: started; reading worktree

## Result

## Notes for others
