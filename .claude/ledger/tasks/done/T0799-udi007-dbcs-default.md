---
id: T0799
title: Micro Focus - UDI007, default of DBCS: the English rhcdir2i of REUZE gives DBCS 3 (Dialect), new evidence
state: merged
priority: medium
owner: manual-researcher
size: S
estimate_h: 0.4
progress: 100
actual_min: 44
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0798-joined
branch: t0798-joined
depends: [T0396]
claims: [UDI007]
commits: [c1c800a4d, 8d9e70bbe]
---

## Brief

HRCDRHCDIR2I: Japanese 2.1 to 4.0 give NODBCS, English REUZE gives DBCS"3" (Dialect). See whether the point can be settled for some versions.

## Time

- 2026-12-27 04:33 → 04:41 manual-researcher (8 min)
- 2026-12-27 08:25 → 08:32 manual-researcher (7 min)
- 2026-12-27 08:33 → 08:42 manual-researcher (9 min)
- 2026-12-27 08:43 → 08:47 manual-researcher (4 min)
- 2026-12-27 08:48 → 08:49 manual-researcher (1 min)
- 2026-12-27 09:56 → 10:12 runtime-engineer (15 min)

## Log

- 2026-12-27 04:21 pm: created from the report of T0396.
- 2026-12-27 08:32 manual-researcher: pages read and filed, evidence, registry text and one test written; not compiled, not committed. Needs EC2.
  To run: `-p cobaltite-rules --lib micro_focus_dbcs_levels`, `-p cobaltite-rules --test unspecified --test manual_pages`, the test that compares Unspecified.java with the registry (edited by hand, regenerate if it differs), `-p cobaltite-interp --test micro_focus_dbcs dbcs_default`.
- 2026-12-27 08:42 manual-researcher: decision of the pm done: UDI007 also on UNIX. Code, tests, docs and guide written; not compiled, not committed. Nothing was run but `git apply --check`.
- 2026-12-27 08:47 manual-researcher: UNIX up to level 11 done by the pm's decision, but for levels 1 to 7 (see Result). Both patches refreshed; not compiled, not committed.
- 2026-12-27 08:49 manual-researcher: review points done: message of levels 1 to 7, its row in the guide, level 7 in the Windows tests, "no page settles" for Windows up to level 10 in the guide, zh term. Both patches refreshed. Blocked: needs EC2 (list in Result); not compiled, not committed.
- 2026-12-27 10:28 runtime-engineer: committed. In the guide the program no longer uses FUNCTION LENGTH of a DBCS item, which 3.2 does not allow, and dialect = "MF" in cobaltite.toml is now "mf", the only spelling taken. Options dump: beside mf also ibm, gc, iso (none) dbcs_level_noticed() Unguaranteed Unix; no program of these dialects gets there (its callers ask for Micro Focus first). Tests of the Result green: 648 passed; guide_directives 4/4.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

UDI007 stays for 2.1 to 4.0 on every platform and now also holds on UNIX for levels 8 to 10, 12 to 15, from 5.0 on and for `MF` without a version. Refused by default; `unguaranteed` takes DBCS"3" with a warning. No page speaks for NODBCS but that of DBCS itself; the reason is in the registry.

| Release | Platform | Page of DBCS | Code |
| --- | --- | --- | --- |
| Server Express 4.0 to 5.1 WP2 (level 12), rhcdir2i | UNIX | NODBCS | UDI007 |
| Net Express 5.1 WP1 (12), REUZE 6.0d (14), rhcdir2i | Windows | DBCS"3" | DBCS"3" |
| 2.1 to 4.0, HRCDRHCDIR2I | not told | NODBCS | UDI007 |
| 5.0 on, HRCDRHCDIR2I | Windows / UNIX | DBCS"3" / NODBCS | DBCS"3" / UDI007 |
| level 11, cyadir of Server Express 1.0 to 2.2 SP1 | UNIX | NODBCS, as DIALECT"ANS85", the default | NODBCS: DBCS items refused for that, not the point |
| levels 8 to 10, System Reference Volume 2 (B2433-90046) and cyadir of Object COBOL 4.1 | UNIX | NODBCS, but the default MF"9" / MF"10" sets DBCS"3" | UDI007 |
| up to level 7 | UNIX | no page here | refused at every level of the policy, not the point |

Level 11: no reason against NODBCS found. ANS85 has NOMF too, so the default MF"10" with its DBCS"3" does not count. PIC N stays refused, now with "NODBCS is in effect, the default on UNIX at level 11 …: give DBCS"3" in the program".

Levels 1 to 7 are not in UDI007, against the order "up to level 10, same value": MF"7" sets DBCS"2" by the pages of level 9 and 10, and nothing below sets DBCS, so DBCS"3" would be wrong. The way through is DBCS"3" in the program.

Patches:

- `patches/T0799.patch`: after T0396, T0791, T0491, T0801.
- `patches/T0799-guide.patch`: the section of `docs/using/directives.md` (en, zh, ja), its test in `guide_directives.rs`, and the links to it. That page is new in T0797/T0798, so this goes after `T0796-T0798-joined.patch` and T0799. In two tests there `&rows[3..]` becomes `&rows[3..6]`, as the table has five more rows.
- The joined patch does not apply cleanly on top of this worktree's patches. Of its conflicts, row 412 of `docs/unspecified-inventory.tsv` is that of UDI007: take the text of T0799.

On EC2:

1. `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump`: `hashes.tsv` changes in the row `(none)` of `dbcs_level_noticed()` for MF; no row of an option may change by this task. Commit it.
2. `-p cobaltite-rules --lib micro_focus_dbcs_levels`; `-p cobaltite-rules --test unspecified --test unspecified_sql --test manual_pages --test docs_contents --test dialect_questions`.
3. `-p cobaltite-interp --test micro_focus_dbcs --test micro_focus --test national --test two_code_literals --test two_code_comparisons --test ebcdic`.
4. `-p cobaltite-java --test unspecified --test micro_focus --test two_code_literals --test names_in_source_encoding --test messages_in_source_encoding` (`Unspecified.java` was edited by hand and compared with the registry text by a script).
5. After the joined patch: `-p cobaltite-cli --test guide_directives --test unspecified`.

Existing tests on UNIX: read, not run. Without DBCS in the program they expect a refusal with "give DBCS or NODBCS in the program", which stays; the others give DBCS or NCHAR.

Open (T0813): on Windows up to level 10 the code takes DBCS"3" without a page: those of levels 9 and 10 give NODBCS with "Environment: All". Net Express 3.0 and 3.1 (level 11, Windows) have no book of directives here. Not changed, as it would refuse programs which run now. A lead: `national-dbcs.md` cites the disks of Microsoft COBOL 4.5 (level 7) and the help of 5.0 (level 8), Windows and DOS products; they are not in `reference/`, and were not read for DBCS.

The name `dbcs-default-2x` was kept, as users may have it in their settings.

## Notes for others
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.

### Review

- 2026-12-27 08:48 reviewer, by reading only: **RETURNED**, for one message. The rest is in order; nothing was compiled or run.
- To fix: the message up to level 7 (options.rs, `l < 8`) says only "give DBCS or NODBCS in the program". NODBCS leads to the next refusal, so add 'DBCS"3" if it is to have PIC N, PIC G and DBCS literals', as UDI007 has. Check it in options.rs and guide_directives.rs, and add the row to the message table of the guide (en, zh, ja): it has none for these levels.
- Level 11 is true on the pages: cyadir of Server Express 1.0, 2.0, 2.0.11 SP1 and 2.2 SP1 each have Default NODBCS, Default DIALECT"ANS85", and NODBCS and NOMF in ANS85. Levels 9 and 10: the contradiction is on the pages too (system-reference-2-34 and -38).
- UDI007: refused at the default and `measured`, DBCS"3" with a warning at `unguaranteed`, tested in run and Java; not asked with DBCS or NODBCS; 2.1 to 4.0 keep their result; the Windows branch is unchanged.
- Small: the guide's table gives DBCS"3" for Windows at level 7, and no test in the patch runs it (add "7" to the Windows loop). zh directives.md, table row: "DBCS 文字" should be "DBCS 字面量", as in the section.
- For a task of its own: Windows up to level 10 takes DBCS"3" silently, though the pages of levels 9 and 10 give NODBCS for "Environment: All", the same contradiction as UDI007, and MF"7" sets DBCS"2". Not of this patch, but the guide's table now states it as a fact.

2026-12-27 10:30 reviewer, the guide as committed (8d9e70bbe, 55f6f4f1e), by reading only: **PASS**. `dialect = "mf"` with unix.toml and DBCS"3" in cobaltite.toml is run by the test, and without the directive the message comes; en, zh and ja are equal.
