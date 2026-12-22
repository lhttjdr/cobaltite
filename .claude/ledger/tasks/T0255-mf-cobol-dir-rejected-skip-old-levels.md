---
id: T0255
title: "MF: skip a cobol.dir directive the compiler rejects, at levels up to ED 2.x / SE 4.0"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0255-mf-cobol-dir-skip
branch: t0255-mf-cobol-dir-skip
depends: [T0246, T0247]
claims: [crates/cobaltite-rules/src/options.rs, crates/cobaltite-rules/src/directives.rs, docs/semantic-rules.md]
evidence: [HHBUCHCOMP09 of ED 2.3 and SE 4.0 SP2 cycobc (continue without the rejected directive); HHBUCHCOMP09 of VC 3.0-11.0 and ED 3.0-11.0 (compilation ends) — fetched into reference/ by T0247]
commits: []
updated: 2026-12-23 05:20
started: 2026-12-23 05:20
---

## Brief

From T0247 (tasks/T0247-…, Result): at MF levels up to ED 2.x / SE 4.0 SP2, a directive in cobol.dir that the compiler rejects is skipped and compilation continues; later versions end the compilation. Cobaltite refuses at every level. Make options.rs tell a compiler rejection (a directive or value the compiler itself does not take, per the manuals) apart from Cobaltite's own refusals (taken by the compiler but not executed by Cobaltite: those stay refusals), and skip the former from cobol.dir at those levels with a diagnostic. Also apply T0254's conclusion on apostrophe-quoted parameters in options.rs settings. Tests name the pages; docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0247 Notes.

## Result

## Notes for others
- 2026-12-23 pm: from T0254 (tasks/done/T0254-…, Result): apostrophes accepted as quotes only in options that pass through cob (-C, COBOPT, cobopt; BKCYCYCOBCUSCO), refused in $SET, DIRECTIVES files and cobol.dir (cyadir/HRCDRHCDIR0X, HHBUCHCOMP08, cycomp 6.5.1); "=" only on the cob command line; APOST/QUOTE do not change directive parsing. Write docs/evidence.md#mf-directive-quotes (en/zh/ja) from T0254 Result; tests per its list.
