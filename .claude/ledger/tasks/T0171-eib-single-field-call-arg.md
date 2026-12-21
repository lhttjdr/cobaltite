---
id: T0171
title: "CICS: a single EIB field passed by CALL is refused although its read is already checked by name"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0171-eib-field-arg
branch: t0171-eib-field-arg
depends: [T0119]
claims: [crates/cobaltite-interp/src/cics.rs eib_arguments, crates/cobaltite-native cbl_eib_arguments, apps/cobaltite-cli/tests/compile/cics-*]
evidence: [APR SC34-7402-00 pp. 38-39]
commits: []
updated: 2026-12-22 05:54
---

## Brief

From the T0119 round-4 review (tasks/T0119-cics-translator-options.md Log 05:23): the refusal of an EIB part passed by CALL (1b5ecaecc) also catches `CALL 'Q' USING EIBTRNID`, a whole single EIB field whose read the caller already checks by name. Refusing a valid program is a defect too: allow a whole single field (check it as that field), keep refusing parts not on field boundaries; pin both with tests citing APR pp. 38-39; add a native compile test for the refusal (only the interpreter test covers it now). Docs cics.md en/zh/ja wording "a part of the EIB" made precise. Start after T0119 is merged (batch 194).

## Time
- 2026-12-22 05:54 → (open) runtime-engineer

## Log
- 2026-12-22 05:54 runtime-engineer: started; worktree at 321810759 (origin/main moved to bde770e42, a ledger commit)

## Result

## Notes for others
