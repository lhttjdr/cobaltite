---
id: T1103
title: Micro Focus - NOBWZSTAR is the default of Object COBOL 4.1 and Server Express 1.0 to 5.1; external names of a program must differ
short: MF：BWZSTAR 旧版本默认值
state: review
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T1061]
claims: [crates/cobaltite-rules/directives/MF.toml (BWZSTAR), crates/cobaltite-rules/src/options, crates/cobaltite-semantics/src/build.rs (EXTERNAL)]
progress: 70
batch: 295
---

## Brief

BWZSTAR is on for every release here. HRCDRHCDIR1L and the pages of the older releases. HRLHLHPDF409: external names of a program must differ, checked only where IDENTIFIERLEN cuts.

## Cases
design/cases/calls.tsv CALLS-619 to 623; rules `default_of_bwz_star_by_release_hrcdrhcdir1l` (17 releases, each form); semantics `external_names_of_a_program_differ_hrlhlhpdf409` (AS, BY, literal = other name, letters, twice the same record, record and file, two programs, one in the other, GnuCOBOL not); interp `bwz_star_by_release`.

## Log
- 11:40 In the joined tree /home/demo/Workspaces/koopa-rs-join-t1002; the common run is in T1002's Result. CALLS-619 to 623 are CALLS-664 to 668 there; the refusal of T1002 for names which IDENTIFIERLEN makes the same is gone, this check tells it.
- 11:27 The page rhcdir1l of level 12 was fetched for Server Express 4.0, 4.0 SP2, 5.0 and 5.1 (now in reference/): "Default: BWZSTAR". So NOBWZSTAR is the default up to level 11 only, not up to 5.1 as the title says.
- 11:29 Written, not compiled, not committed. ~/.cobaltite/patches/batch295/t1103-uncommitted.patch on 13602f916 (alone), t1061-t1103-together.patch on 13602f916 (both, joined, conflicts resolved).

## Time
- 2026-12-29 11:23 → 11:30 runtime-engineer (code only)

## Result
NOBWZSTAR up to level 11 by default; BWZSTAR refused up to Object COBOL 4.1 (needs EARLY-RELEASE). Two EXTERNAL entries of one Micro Focus program with one external name: error check.data.external-name.

To run: cargo check --locked --workspace --tests; COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump (hashes.tsv), then all of cobaltite-rules; cobaltite-semantics; cobaltite-interp micro_focus, micro_focus_dialects, names_in_source_encoding; cobaltite-cli call_cases, arithmetic_cases, graph, three_ways.

Affected: docs/using/numbers.md (last row of the table), docs/using/calls.md (Two EXTERNAL entries with one external name), en, zh, ja.

## Notes for others
- T1002 has a refusal of its own in ir lower.rs `external()` for names which IDENTIFIERLEN makes the same. With this check the error comes first from semantics. When both are joined: keep one (this one), and give its text the words on the cut.
- Only Micro Focus: other dialects not looked at (question for a task: what IBM and GnuCOBOL say of two EXTERNAL records of one name).
