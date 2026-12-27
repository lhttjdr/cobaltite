---
id: T0813
title: Micro Focus - default of DBCS on Windows up to level 10 is taken as "3" with no page behind it; the pages of levels 9 and 10 give NODBCS
state: merged
priority: medium
owner: manual-researcher
size: S
estimate_h: 0.4
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0798-joined
branch: t0798-joined
depends: [T0799]
claims: [UDI007]
actual_min: 33
commits: [55f6f4f1e]
---

## Brief

The same contradiction as on UNIX (page of DBCS: NODBCS, "Environment: All"; default MF"9"/MF"10" sets DBCS"3"). Either find a page that settles Windows, or extend UDI007 to it as T0799 did for UNIX, with the guide. It refuses programs that run today without a DBCS directive: say so in the guide and to the user.

## Time

- 2026-12-27 08:50 → 09:06 manual-researcher
- 2026-12-27 09:09 → 09:10 manual-researcher
- 2026-12-27 10:40 → 10:45 manual-researcher
- 2026-12-27 10:12 → 10:28 runtime-engineer (16 min)

## Log

- 2026-12-27 08:49 pm: created from the report of T0799.
- 2026-12-27 09:06 manual-researcher: research done, patch written, not compiled or tested (box off).
- 2026-12-27 09:10 manual-researcher: review points done: both Microsoft help files out of the patch, message and tests for level 11 without a platform, test of a plain program. Old patch kept as T0813-with-45-help.patch. Applies to the state after T0799-guide.patch (overlay copy); not compiled.

- 2026-12-27 09:11 pm: the patch no longer rests on the two helps, so it waits only for the box. The user's answer concerns the files and the places main already has.
- 2026-12-27 10:28 runtime-engineer: committed. The new test plain_program_on_windows_… asked for UTF-8 literals and expected Shift_JIS: flag corrected. List of T0799 685 passed, 1 failed (that test); after the fix all of interp, options dump and java unspecified: 1578 passed, 0 failed; workspace check without warnings.

- 2026-12-27 10:40 pm: user decision: the helps of 4.5 and 5.0 are kept, here and in the private S3 bucket; citations on main stay; their source is being traced.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

No page settles DBCS"3" on Windows up to level 11. Proposal, done in `C:/Users/lhttjdr/.cobaltite/patches/T0813.patch` (after T0799-guide.patch; 23 files):

- Levels 1 to 7: refused on every platform, not to be accepted. Later pages (B2433-90046, cyadir of Object COBOL 4.1): MF"7" sets DBCS"2", nothing below it sets DBCS.
- Levels 8 to 10: UDI007 on every platform. B2433-90046 and cyadir of Object COBOL 4.1: NODBCS, "Environment: All", MF above 7 sets DBCS"3". Level 8 rests on these pages alone, as MF"8" is above 7.
- Level 11 on Windows: UDI007 (beyond the brief). mcdire of Net Express 3.0 and 3.1: NODIALECT, all defaults those of Object COBOL 4.0. Level 11 on UNIX stays NODBCS. Without a platform the message says to give DBCS"3" in the program.

Effect: a program with PIC N, PIC G or a DBCS literal and neither DBCS nor NODBCS, run for Windows at MF:1 to MF:11 (3.2, OC4.x, NE3.x), runs today and is refused. DBCS"3" in the program or project ends it. MF without version, level 12 to 15 and from 5.0 on are not affected.

On EC2, with the list of T0799: regenerate `options_dump/hashes.tsv` once after all patches (only the `(none) dbcs_level_noticed()` rows of mf may change by this task); `-p cobaltite-rules` (lib micro_focus_dbcs_levels, unspecified, manual_pages), `-p cobaltite-interp --test micro_focus_dbcs` (new: plain_program_on_windows_before_level_12_…), `-p cobaltite-java --test micro_focus dbcs_default`, `-p cobaltite-cli --test guide_directives`.

### Sources

The user's decision (2026-12-27, through the PM): keep both helps, here and in the private S3 bucket, never in the repository.

**Traced 2026-12-27 10:45** (web pages and catalogues only; no disk image or program fetched):

- 5.0 help. Known:
  - The site is the project `fragglet/dos-help-files` of Simon Howard (GitHub, since 2023-03; the two addresses serve the same pages). The repository has the converter, no .hlp files and no licence. It does not say where the .hlp files come from; asked for the originals (issue 2, 2023-06-25) he answered only "A secret is revealed!". Nothing about permission was found.
  - The file names itself (`x_at_L8003.html`): "COBOL On-line Reference Version 1.3.01", "Copyright (C) Micro Focus Ltd 1984, 1992", "Copyright (C) Microsoft Corporation 1984, 1992". So the text is Micro Focus' and Microsoft's together.
  - Likely only: that it is from Microsoft COBOL 5.0. No page read names the product; it rests on MF"8" = COBOL v3.0 as the default and on the years (WinWorld and archive.org date 5.0 to 1993).
- 4.5 help. Known:
  - `10.iso` is disc 10 of "立人软件大补贴" (Liren Large Software Subsidy, 1994), https://archive.org/details/liren-large-software-subsidy, which calls it a "Chinese warez CD set": a third party's collection, not a Microsoft medium. First uploaded 2019-03-24 by 独鹤与飞, again 2022-09-02.
  - Its catalogue has "L360 6H | Microsoft COBOL 4.5": six floppy images, `1.ddi` to `6.ddi`. Beside COBOL.@LP on 2.ddi are ADIS, COBAPI, COBLIB, LCOBOL and others, dated 1991-04 to 1991-06; on 1.ddi README.DOC (1991-08-05), CBL-CMPT.DOC, PACKING.LST (1991-07-02), SETUP.EXE.
  - The file names itself "COBOL On-line Reference Version 1.0.19", with the same two copyright lines, 1984, 1991.
- Official or licensed publication of the same texts: none found that can be read freely.
  - Best substitute, already in `reference/`: Micro Focus' own later directive pages, cyadir of Object COBOL 4.1 and System Reference Volume 2 (B2433-90046). They have nearly the wording of the help, but differ where it matters: they add what MF sets, and make the default of DBSPACE depend on MF.
  - Micro Focus COBOL for DOS, Windows and OS/2 (1993), nine volumes with the System Reference: https://archive.org/details/microfocuscobolf00micr, lending only, not read.
  - Printed Microsoft manuals of 4.5 (Operating Guide, Language Reference 1 and 2, Pocket Guide, …) are only catalogued: Computer History Museum 102778296; Open Library has the Operating Guide of 4.0 (OL18931222M).
  - Bitsavers: under `pdf/microsoft/` only older Microsoft COBOL (COBOL-80); no Micro Focus folder. archive.org has disk images of 4.5 and 5.0 by private uploaders, without a licence; not opened. MSDN discs of 1993 are there too, not opened. No Knowledge Base article found by web search.
- Same text? DBCS, DBSPACE, MF Details and DBSPACE Details of our 5.0 copy are byte for byte what both sites serve now. 4.5 against 5.0: DBSPACE and its details have the same words; DBCS differs in "1 or 2" / "1, 2 or 3" and the text for 3; MF in "7" / "8" and the lines for v3.0. No official copy was there to compare with.

The patch rests on neither. `T0813-with-45-help.patch` is the version which cites both. The files stay in `reference/microsoft/cobol-4.5-help/` and `cobol-5.0-help/` and in S3, without a README row or a line in SHA256SUMS.

- Help of Microsoft COBOL 4.5 (level 7): `COBOL.@LP` of disk 2, from the disk image `10.iso` on discmaster.textfiles.com (`/view/30129/10.iso/l/l360/2.ddi/COBOL.@LP`). Also read there, not filed: README.DOC, CBL-CMPT.DOC, MFCOMPAT.DOC, OPTIMIZE.DOC, PACKING.LST, COBOL.INI.
- Help of Microsoft COBOL 5.0 (level 8): `cobol2.hlp` as HTML, from https://dos-help.soulsphere.org/cobol2.hlp/ (the same pages at https://fragglet.github.io/dos-help-files/cobol2.hlp/). A third party's copy of Microsoft's help files, "purely for historical purposes"; the pages fetched name no permission of Microsoft. Same kind as 4.5 for our purpose, though it is the help text only and no copy of the product.
- What they say: both NODBCS as the default; 4.5 has only DBCS"1" and "2"; the topic MF of both names no DBCS.

Already on main, not changed:

- 4.5 and 5.0: `docs/dialects/compatibility/national-dbcs.md:341-345`, zh and ja `:216-217`; `crates/cobaltite-ir/src/functions.rs:114-120`; `crates/cobaltite-interp/tests/programs.rs:1855-1857`. The function lists of levels 7 and 8 rest on them.
- Named as searched: `docs/evidence/micro-focus.md:84-85`, zh `:82-83`, ja `:121-122`.
- 5.0, a page filed on 2026-12-17: `reference/README.md:65`, `SHA256SUMS`, `reference/micro-focus/web/cobol2.hlp-x_at_L81df.html` (VSC2 Details, from fragglet.github.io).

## Notes for others

- DBSPACE at level 8: the help of Microsoft COBOL 5.0 gives NODBSPACE as the default; `Settings::new` takes DBSPACE above level 7 (test at MF:8 in `micro_focus.rs`). Not changed here.
- Help of COBOL 3.2, Workbench and COBOL/2 for DOS and OS/2 exists only inside unauthorised copies on discmaster.textfiles.com; listed, not downloaded. The 4.5 help came from a disk image on the same site.

### Review

- 2026-12-27 09:08 reviewer, by reading only: **RETURNED**, for the 4.5 help and one message. The rule itself is right at every level; nothing was compiled or run.
- Level 11 on Windows is really open: mcdire (3.0, 3.1) has no default dialect, so nothing turns MF off, and the defaults are those of Object COBOL 4.0, whose successor 4.1 has NODBCS against MF"10" -> DBCS"3". UNIX differs only by its default ANS85 with NODBCS and NOMF. Levels 9 and 10: on their own pages.
- Level 8: its own help gives NODBCS and names no DBCS under MF; only the later pages have MF"8" set DBCS"3". Refused by default either way, so UDI007 is acceptable.
- Levels 1 to 7: DBCS"3" would be wrong. A point of its own with "2" is possible for level 7 (NODBCS against MF"7" -> DBCS"2"), but helps only PIC G; PIC N stays refused. No page for 1 to 6. No condition: DBCS"3" can be given in cobaltite.toml or by --directives, without touching the program.
- To fix 1: the Microsoft COBOL 4.5 help comes from a disk image on the site whose Micro Focus copies this task calls unauthorised and did not read. The result stands without it (the later pages have MF"7" set DBCS"2"). Take it out of the message, comments, docs (en, zh, ja) and reference/ unless the user clears the source.
- To fix 2: MF:11 without a platform still gets "the default of DBCS is DBCS"3" on Windows and NODBCS on UNIX", now wrong at level 11: whoever sets Windows is refused again. Say there "give DBCS"3" in the program", with a test.
- Only PIC N, PIC G and DBCS literals ask for the level (micro_focus_dbcs); NCHAR, and programs without them, are not touched. A plain program at an old level on Windows is not in the new tests; add one. Both levels are tested in run and Java, guide and zh/ja are equal.

- 2026-12-27 10:30 reviewer, second look, commit 55f6f4f1e as a whole, by reading only; nothing compiled or run: **PASS**. Nothing rests on the helps of Microsoft COBOL 4.5 and 5.0: not in messages, comments, reference/ or SHA256SUMS; the evidence only says that such third-party copies exist and are not used. MF:11 without a platform says to give DBCS"3" in the program, tested in the interpreter and the guide. The plain program at old levels on Windows is tested from MF:5 to MF:11 with no warning.
- The dump rows of ibm, gc and iso change only by the text of UDI007 in the notice: the dump calls dbcs_level_noticed() for every family. In programs its only caller is micro_focus_dbcs, whose callers all need an MF syntax (national.rs:398, 466, 543), so no program of those dialects gets there.
- Cosmetic: the comment over pic_n_without_dbcs_udi007_… in guide_directives.rs still tells the rule before T0813 (UNIX only at levels 8 to 10, NODBCS at level 11).
