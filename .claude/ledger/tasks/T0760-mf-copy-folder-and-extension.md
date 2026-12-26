---
id: T0760
title: Micro Focus - COPY "SUB/BOOK.cpy" (folder and extension in the text-name) seems not to be found
state: blocked
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.6
actual_min: 7
progress: 90
depends: [T0703]
---

## Brief

Found by reading in T0703. HHBUCHCOMP0D allows such names. First prove it with a test; then fix for / and \\, literal and with OF library, with COPYEXT, on every platform.

## Time

- 2026-12-26 20:24 → 20:26 (2 min) runtime-engineer
- 2026-12-26 20:35 → 20:40 (5 min) runtime-engineer

## Log

- 2026-12-26 20:24 pm: created from the report of T0703.
- 2026-12-26 20:40 runtime-engineer: coded, needs EC2. Nothing compiled or run, so the defect is shown by reading only: locate_from gave a name with an extension to by_name_in, which compares the whole text with the names of files in a folder. The new test covers it.

## Result

- Micro Focus: a name with a folder is found with its extension, or by COPYEXT without one, as a literal and under a library, for unix, windows and no platform. `/` parts folders everywhere, `\` on Windows only.
- Also a defect: the period of a folder was taken for an extension, so `COPY "../copy/BOOK"` was not found.
- It is looked for only in that folder (HHBUCHCOMP0D, all 28 editions; cycomp 6.6.1 and 6.6.2 of Server Express 4.0 SP2, where COBCPY has no effect), from the current folder of the compiler or that of the main source program (cycomp 6.6).

Programs which ran and are now refused: `COPY "SUB/BOOK"` without an extension which only a copybook path or COBCPY has (the message names the file); one of which the current folder and that of the program have different files; `\` without a platform.

Patch: patches/T0760.patch, on top of patches/T0703.patch (tree a2fc63e5 to 860c370a).

Tests to run: -p cobaltite-cobol, -p cobaltite-parser --test issues (new: micro_focus_copybook_names_with_folders_hhbuchcomp0d), -p cobaltite-backend, -p cobaltite-cli --test copybooks, -p cobaltite-rules --test manual_pages. Windows: parser.issues, cli.copybooks.

Open:

- The other dialects whose names are not compared by the platform (Fujitsu, Hitachi, ISO and so on) use by_name_in too, so by reading they do not find `COPY "SUB/BOOK.cpy"` either. Needs their pages.
- A name which ends with a period (`COPY "BOOK."`): HRCDRHCDIR27 tries the list of COPYEXT, cycomp 6.6 of Server Express takes the extension as blank; Cobaltite adds the extension after the period. Not changed.
