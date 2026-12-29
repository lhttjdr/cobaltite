---
id: T1086
title: What IBM, ISO, RM and GnuCOBOL say about fractional positions, UNSTRING phrases, commas of NUMVAL and operands of STRING
short: IBM 等方言：4 条字符串规则未查手册
state: review
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1086-b295
branch:
depends: [T0892]
claims: [crates/cobaltite-rules/rules]
progress: 85
batch: 295
---

## Brief

run.fractional-position, run.unstring, run.numval-comma and run.string-operands are set for Micro Focus only; for IBM, ISO, RM and GnuCOBOL their manuals were not looked up (open). Look them up (GnuCOBOL by measuring), set the rules, rows and tests.

## Log

- 2026-12-29 11:06 runtime-engineer: started, code only. Worktree is the stack T1046, T1054, T1084 merged with 1d73ae95a (T0892), where the four rules are; cobc 3.2 measured (~/.cobaltite/scratch-moved/t1086/).

2026-12-29 11:32 runtime-engineer: code, tests, rows, points UAR023/UAR024, guide and compatibility tables (en, zh, ja) written; nothing compiled or tested. Patch `~/.cobaltite/patches/batch295/4-t1086.patch`, onto the three of the stack merged with 1d73ae95a and the research files of 53a7b067f (commit f9bea585f, worktree koopa-rs-t1086-b295). On a machine: `COBALTITE_WRITE_OPTIONS_DUMP=1` and `COBALTITE_WRITE_UNSPECIFIED=1`, then cli `strings_dialects`, `strings_cases`, `string_subscripts`, interp, semantics, rules, java, native, NIST.

## Time

- 2026-12-29 11:06 → 11:32 runtime-engineer

## Result

## Notes for others
- STF-360: GnuCOBOL keeps the last digits of a POINTER which gets too small; the run stops here with "P is too small for 11".

### Research, 2026-12-29

Commit 53a7b067f on t0997-mf-research. Rows STF-320 to 359 (design/cases/rules-to-code.tsv), page design/rules-to-code.md, evidence docs/evidence/README.md#string-rules-of-other-dialects.

Values for the TOML files (then "manual", GnuCOBOL measured):

- IBM-run: fractional-position = cut-or-rounded; numval-comma = exchanged; unstring = new value (USAGE DISPLAY receivers, functions as sender); string-operands = new value (as checked, but a group may be the receiver of STRING).
- ISO1985: fractional-position = not-supported; the other three as IBM.
- RM-run: not-supported, display-only, not-supported; string-operands = as IBM, without the size of the POINTER of UNSTRING.
- GC-run: fractional-position = new value (each operand cut, floating point too; literals and COMP/COMP-3/COMP-5 with decimals refused); unstring = any-usage, floating point included; numval-comma = exchanged, a point passed over; string-operands = not-checked.

Tests in cobaltite-interp/tests/micro_focus.rs (positions_with_decimals_, unstring_into_any_usage_, numval_with_decimal_comma_, string_operands_) and micro_focus_probes.rs use IBM and GnuCOBOL as the refusing dialects: they change with this.

Nothing is coded; no cargo was run.
