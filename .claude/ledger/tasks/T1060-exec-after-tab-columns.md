---
id: T1060
title: Pro*COBOL blocks behind a tab missed in IBM and GnuCOBOL
short: 制表符后的 EXEC SQL 可能漏掉
state: review
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1060-exec-tabs
branch: t1060-t0998-on-files-294
depends: [T0957]
claims: [crates/cobaltite-cobol (compiler_directives.rs)]
progress: 95
batch: 294
---

## Brief

Found by reading in T0957: exec_after in compiler_directives.rs counts characters, not columns, so an EXEC SQL block behind a tab may be missed where the dialect keeps tabs (IBM, GC). Try it first with a small program; count by columns as procedure_after does; rows and tests for each dialect.

## Cases

design/cases/procobol-lines.tsv, PCL-001 to PCL-012 (in the patch).

## Log

- 09:10 tried with the old main binary: default dialect, IBM and GC ran a block behind a tab without a word (one line, two tabs, split block, INCLUDE); MF refused it with USQ052, but took `EXEC` alone behind a tab with `SQL` on the next line. Corrected by columns; written, only parsed by rustfmt, not compiled.
- 10:20 review 1 done: sample LOBDEMO1.PCO verified in the pages 11.2 to 26; stops every 8 in every dialect; USQ052 left only for MF (tab in a literal; other stop by SOURCETABSTOP).

## Time

- 2026-12-29 09:05 → 09:10 runtime-engineer
- 2026-12-29 09:22 → 10:20 runtime-engineer (T1060 and T0998 together)

## Result

Commit 5b5bf9356, on the files tree 7f0b5011c; replaces the patch of 09:10 (t1060.patch is the new one). Affected: programs with a block behind a tab in a copybook of COPY, default dialect, IBM and GC, are refused now.


Patch /home/demo/.cobaltite/patches/batch294/t1060.patch, on t0958.patch (tree e61bf2b22 in ../koopa-rs-t1060-exec-tabs). Not compiled, not tested: waits for a machine.

## Notes for others

## Review 1 (RETURN)

Read only, nothing compiled or run; both patches as of 09:10 and 09:19 (the worktree has moved on since). Repository paths are below /home/demo/Workspaces/koopa-rs-t1060-exec-tabs.

**T1060: return.** The column code reads right; the point USQ052 behind it does not hold as written.
1. Must: the search missed vendor evidence. Oracle's sample LOBDEMO1.PCO has tabs inside a block: `/home/demo/Workspaces/koopa-rs/reference/oracle/pro-cobol-19-programmers-guide-ja/large-objects-LOBs.html:1974-1976` (also 12.2, 18, 20, 26): `EXEC SQL`, then `<TAB><TAB>WHENEVER ...`, `<TAB>      END-EXEC.`. The 11.2 page (`pco13lob.htm`) prints the same lines with 16 and 14 spaces, so with stops every 8. With a tab as one column, WHENEVER would start in column 3, the sequence area. `host-tables.html` has `      <TAB>   PERFORM`, which fits 8 too.
   It is an example, not a stated rule, but we would refuse Oracle's own program. My proposal: read tabs by stops of 8, or at least make that the `unguaranteed` value in every dialect. PM to decide; `docs/evidence/sql.md:236` and `searched` of USQ052 need it either way.
2. Must: `crates/cobaltite-rules/src/oracle.rs:538` says only MF gives tab stops. GnuCOBOL documents them: `tab-width: 8` (OpenCOBOL 1.1 Programmers Guide, 7-10) and `-ftab-width=1..12` (GnuCOBOL manual, A.4).
3. Must: the remedy misleads. In the default dialect, IBM and GC the first message ends "accepts it with unguaranteed", and that level is then refused with "give --dialect MF". The default message never says to replace the tabs by spaces.
4. Default dialect: like IBM only in having no compiler page. IBM: I found no tab rule in the 6.4 and 6.5 books I searched. The default dialect already reads by `--tab-length`, 8 unless given, so "no tab stops" is not true of it.
5. Should: the guide does not say that these programs ran before (default, IBM, GC), and the task has no "Affected". `expand -t 8` also changes tabs in literals and can push text past column 72: say so.

**T0998: return**, small. The rule by release agrees with the pages: HRLHLHDRMF01U904, compatibility-guide-102, HRLHLHPDF209 (documentary to 3.0, LINE- and BINARY-SEQUENTIAL from 4.0).
1. Must: `crates/cobaltite-ir/src/files.rs`, message of UFI053: "another page of this version (GUID-DE0AF376)" is wrong for 4.0 to 7.0, 9.0 and 10.0; we hold that page only for 8.0 and 11.0 (ED 12.0 as sjz1742952238557). For 4.0 to 11.0 cite GUID-C343BC7C, which applies the clause under DIALECT"RM". Correct the guide and `unspecified-behaviour.md` in the three languages too.
2. Must: the patch lacks `crates/cobaltite-java/src/Unspecified.java`; the worktree has it now. Put it into the patch.
3. Should: levels 1 to 4, SORT, the other clauses and the 4.0 boundary are tested only by `run` (`mf_organization.rs`) and have no row in `design/cases/files.tsv`, though the task promises one per case. Add rows run in three ways, at least LEVEL-3, LEVEL-4, SORT and VC-4.0.
4. In order: UFI053 and UFI054 are reached at their place at the default and at `unguaranteed`, with rows marked for run, compiled and Java, and decided at lowering, before anything runs. The claim is right: programs from 4.0 on and plain `MF` which ran now stop by UFI053, and the guide says who, why and what to do, with a tested example. BINARY SEQUENTIAL stops nothing that ran.

Line for cases.md: "a point about source text (tabs, columns): search the vendor's samples for the bytes themselves, in every edition, not only for the word".
