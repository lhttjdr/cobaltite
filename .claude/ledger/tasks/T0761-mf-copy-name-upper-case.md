---
id: T0761
title: Micro Focus - HRLHLHCOMP02 says a text-name is always converted to upper case; it is looked for as written (HRCDRHCDIR3G)
state: blocked
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.8
actual_min: 9
progress: 90
depends: [T0703]
---

## Brief

On UNIX this decides which file is found. Settle by the manuals (directives COPYEXT, FOLDCOPYNAME and others, UNIX and Windows guides, by version) which page holds for a word and for a literal, and which wins. Change nothing without a page; otherwise a registered point.

## Time

- 2026-12-26 20:26 → 20:35 (9 min) runtime-engineer

## Log

- 2026-12-26 20:24 pm: created from the report of T0703.
- 2026-12-26 20:35 runtime-engineer: settled by the manuals, coded, needs EC2. Nothing compiled or run.

## Result

A page settles it, no registered point. A name without quotation marks (text-name, unquoted file name, library) is converted to upper case while NOFOLDCOPYNAME, the default, is set; a literal is taken as written; FOLD-COPY-NAME converts both.

- Visual COBOL 11.0 and 12.0 in English say it with the directive ("If NOFOLDCOPYNAME is set, ..."); the other editions searched say "always" (HRLHLHCOMP02 and its predecessors), for library names all do. The UNIX guides of HP MPE/iX 5.0 and Server Express 4.0 SP2 (cycomp 6.6) agree. HRCDRHCDIR3G does not say what holds without the directive.
- Against it only the placeholders f1 in the example tables 9-1 and 6-1. Record: docs/evidence/micro-focus.md, "the letters of names in COPY without quotation marks".
- Code: Dialect::fold_copy_name; the message of a missing copybook tells what was looked for and how to name a file in other letters.

Programs which ran and are now refused: Micro Focus, a word in lower or mixed case for a file or library folder that is not in upper case, with platform unix, and without a platform on any machine. On Windows with platform windows nothing changes. Programs which were refused and now run: lower-case words for upper-case files.

It is part of patches/T0703.patch, as the library half of it decides T0703 (same function). The increment over the reviewed T0703: `git diff a5f1a10e a2fc63e5` in the worktree.

Tests to run: parser.issues (new: micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02), and the list of T0703.

Open: EXEC SQL INCLUDE of OpenESQL is left as it was, words as written: its page (HRDBRHESQL0J) calls it the same as COPY, but takes sqlca.cpy for INCLUDE SQLCA.
