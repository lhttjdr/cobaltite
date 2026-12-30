# T1171, second round (3c5ccdae4): points

Design (a39a8d5ba02dff43f), words and one row:
1. A file without any heading in a copybook folder: `h/SBAD.cbl` (`DISPLAY "A". MVOE 2 TO A. STOP RUN.`), `h/WBAD.cbl` (`WORKING-STORAGE SECTION. 01 A PIC 9. )( BAD.`): status 1 before, 0 now. The rule stays. One sentence in the guide (en, zh, ja) with the way out (write PROCEDURE DIVISION or PROGRAM-ID, or keep it out of the copybook folder), the same possibility in the info, a row.
2. docs/ai/graph-export/README.md:1100 (zh, ja: 684): such a copybook has the information and `incomplete`, not the error.
3. T1171-code.tsv line 2 (P6): format, editor and desktop are changed now. Result of the task: a mistake in entries is not "red in the program".

Code (a801e007f5f37204a), one point, desktop only:
4. `problemsOf` (apps/cobaltite-gui/src/project.ts:20) returns every message whatever its severity; its readers count the information as a problem: overview.ts:31, 57, 86, 88, 125, 130; tree.ts:101, 106, 122. Program: `sources = ["src"]`, `cobcpy = ["src"]`, `src/PART.cbl` = `PIC X(20).`: status Ok, but "1 of 1 programs have problems" with a red 1. An `info` is no problem there, the message stays in the details of the file; a check of the count (or a reason in the row).
5. `detect` of a folder with only such parts says "nothing could be parsed" above the line `Parts`: other words, if it is one line.

Unit (aa848a50ac046b8c1), tests and words:
6. COPYDIR is stated as behaviour (design, comment session.rs:82) without a row: lines in `the_folders_of_copybooks_are_those_of_copy` with COPYDIR(copy): a copybook, and one outside (before VC 11.0 copy_later gives no such folder).
7. STR-272 says "as STR-270", its folder test compares only the status and "Could not parse": is_information / is_not_parsed for COBOPT, COPYPATH and the empty folder, or the row says less. The IBM line belongs into the row.
8. detect: the condition `r.files > r.failed.len() + r.parts.len()` (detect.rs:240) and "Directives and hints count as before" have no test.
9. design/program-structure.md:65: no command `scan`; `batch` counts such a copybook as failed, ends with 1, and is named nowhere. Correct it; parse, query, dialects, batch into STR-277 with test. (batch: is a failure there right? As the others that refuse: yes, say so.)
10. Self-check cites precheck.log for TSC-OK: it stands in the hand-over log.
After it: source_units, design_cases, tsc and the zh/ja texts for the desktop; no suites.
