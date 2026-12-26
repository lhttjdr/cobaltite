---
id: T0761
title: Micro Focus - HRLHLHCOMP02 says a text-name is always converted to upper case; it is looked for as written (HRCDRHCDIR3G)
state: merged
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.8
actual_min: 12
progress: 100
depends: [T0703]
commits: [5d46b222a, 5c9107a1c]
---

## Brief

On UNIX this decides which file is found. Settle by the manuals (directives COPYEXT, FOLDCOPYNAME and others, UNIX and Windows guides, by version) which page holds for a word and for a literal, and which wins. Change nothing without a page; otherwise a registered point.

## Time

- 2026-12-26 20:26 → 20:35 (9 min) runtime-engineer
- 2026-12-27 00:45 → 01:25 (3 min, share of a session of 40) runtime-engineer

## Log

- 2026-12-26 20:24 pm: created from the report of T0703.
- 2026-12-26 20:35 runtime-engineer: settled by the manuals, coded, needs EC2. Nothing compiled or run.
- 2026-12-26 21:18 runtime-engineer: corrections of the review in docs (en, zh, ja) and the page IDs of FOLD-COPY-NAME in the test, in patches/T0703.patch (tree a4ddd8f6). Read by me: the page of 9.0; 10.0 to 12.0 as recorded in T0763. The message with FOLDCOPYNAME"LOWER" and the refusal without a value are in patches/T0760.patch. Time in T0760.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

A page settles it, no registered point. A name without quotation marks (text-name, unquoted file name, library) is converted to upper case while NOFOLDCOPYNAME, the default, is set; a literal is taken as written; FOLD-COPY-NAME converts both.

- Visual COBOL 11.0 and 12.0 in English say it with the directive ("If NOFOLDCOPYNAME is set, ..."); the other editions searched say "always" (HRLHLHCOMP02 and its predecessors), for library names all do. The UNIX guides of HP MPE/iX 5.0 and Server Express 4.0 SP2 (cycomp 6.6) agree. HRCDRHCDIR3G does not say what holds without the directive.
- Against it only the placeholders f1 in the example tables 9-1 and 6-1. Record: docs/evidence/micro-focus.md, "the letters of names in COPY without quotation marks".
- Code: Dialect::fold_copy_name; the message of a missing copybook tells what was looked for and how to name a file in other letters.

Programs which ran and are now refused: Micro Focus, a word in lower or mixed case for a file or library folder that is not in upper case, with platform unix, and without a platform on any machine. On Windows with platform windows nothing changes. Programs which were refused and now run: lower-case words for upper-case files.

It is part of patches/T0703.patch, as the library half of it decides T0703 (same function). The increment over the reviewed T0703: `git diff a5f1a10e a2fc63e5` in the worktree.

Tests to run: parser.issues (new: micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02), and the list of T0703.

Open: EXEC SQL INCLUDE of OpenESQL is left as it was, words as written: its page (HRDBRHESQL0J) calls it the same as COPY, but takes sqlca.cpy for INCLUDE SQLCA.

### Review

2026-12-26 20:53 reviewer: **PASS** (by reading, nothing compiled or run), with corrections of the docs before the commit. The manuals do not contradict each other, so it is no registered point.

Is there a clear page before 9.0? Yes, in every edition searched that has the full COPY statement page:

- "Text-names and unquoted external-file-name-literals are always converted to upper case", and the same for libraries not in quotation marks. UNIX: COBOL for UNIX (HP MPE/iX 5.0, language-reference-71), Object COBOL 4.1 and 4.1.20, Server Express 1.0, 2.0, 2.0.11, 2.2, 4.0 to 4.0 SP2, 5.0 and 5.1, Studio Enterprise Edition 6.0 for UNIX. Also Net Express 3.0 to 5.1 and Mainframe Express.
- HRLHLHCOMP02 in Japanese (常に大文字に変換される): Enterprise Developer 2.1 to 11.0, Visual COBOL 2.3 Update 2 to 11.0. In English: Enterprise Developer 2.1, Visual COBOL 7.0.
- So the directive page (from 9.0 on, by the log of T0763; not in reference/ yet, not read by me) only repeats an older rule. No version loses anything without a page.

Does it decide which file is found? Yes:

- System Reference volume 1 of HP MPE/iX 5.0 (system-reference-1-45) "defines how the names used in the COPY statement relate to the physical files": "text-name is always mapped to upper case", "library-name is always mapped to upper case".
- 6.6 of cycomp (Server Express 4.0 SP2, UNIX) has the same purpose: a text-name in upper case and in quotation marks is the same as an external-file-name-literal; the same for libraries. It recommends literals in lower case, which fits.

Against it:

- Tables 9-1 and 6-1 (`COPY f1` looks for f1.cbl): in the same sections as the rule, with placeholders. No contradiction.
- A scan of the COPY examples in reference/micro-focus found no unquoted lower-case name shown with a lower-case file on UNIX. `copy Payroll` (HRLHLHEXAM07) shows no file; `copy "mfunit.cpy"` is in quotation marks.
- COPYEXT, COBCPY and FOLD-COPY-NAME before 9.0 say nothing of it.

Refusal or fallback: the refusal with this message is the better answer. A fallback to the lower-case file would take a file which the manuals say is not looked for. The message names what was looked for and both remedies (a literal, FOLDCOPYNAME). FOLDCOPYNAME"LOWER" lets a whole project with lower-case files run unchanged (HRCDRHCDIR3G).

To correct in the docs (en, zh, ja), no new review:

1. docs/evidence/micro-focus.md: "The page of FOLD-COPY-NAME tells ... not what holds without it" is not true from 9.0 on, by T0763. Add those pages once they are in reference/.
2. The same list, and sources.md: the Japanese editions are 2.1 to 11.0, not 5.0 to 11.0; name 2.3 Update 2. "From Object COBOL 4.1" leaves out HP MPE/iX 5.0.

For the PM: this stops programs which run on main today: a word in lower case with a file in lower case, on platform unix, and with no platform on every machine, Windows too. Tell the user.
- 2026-12-26 20:57 pm: review PASS; two corrections of the docs sent to the author; waits for the EC2 round.
- 2026-12-26 21:08 pm: user guide and message additions sent to the author.
- 2026-12-27 00:33 reviewer: the doc corrections are in patches/T0703.patch (tree a4ddd8f6), right in en, zh and ja: **PASS** stays. The pages of FOLD-COPY-NAME of 9.0 to 12.0 are cited from the log of T0763, not read by me.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:25 runtime-engineer: committed in 5d46b222a, as reviewed; tests green on Linux and Windows (T0703, "EC2 round").
- 2026-12-27 01:24 pm: committed, Linux and Windows green, no change after the review.
