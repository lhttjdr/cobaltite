---
id: T0792
title: Micro Focus - data names over 30 characters at levels 10 and 11 without a level directive are not refused, although the page cuts them
state: merged
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.6
progress: 100
depends: [T0786]
claims: [names]
commits: [b0bfca94a]
---

## Brief

The default there is MF"10" (cyadir). T0786 refuses such names only where the directive is written. Read which result the page gives, then carry it out or refuse.

## Time

- 2026-12-27 03:47 → 2026-12-27 03:57 runtime-engineer (within T0786, time counted there)
- 2026-12-27 04:02 → 2026-12-27 04:13 runtime-engineer (within T0786, time counted there)

## Log

- 2026-12-27 03:34 pm: created from the report of T0774 and T0786.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 04:40 runtime-engineer: tested on EC2 and committed as b0bfca94a (all four tasks). rules, semantics, grammars, cobol, ir, interp, parser; java micro_focus, pointers, unspecified; cli compile, guides, unspecified; golden full 3/3; check without warnings.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

In `patches/T0786.patch`, nothing compiled. The page of the products of the levels 10 and 11 (cyadir) has no cut, and their language reference lets a word have 31 characters (lrclan): names are taken, with `MF"10"` written as well. The cut stays with the products from level 12 on (rhcdir4e, HRCDRHCDIR4E). Test `names_of_31_characters_by_the_level_hrcdrhcdir4e_cyadir_lrclan` (cobaltite-interp).

### After the review

This takes the place of what is said above on level 10. The products up to level 10 (OC4.1, 3.2, MF:1 to MF:10) refuse every name over 30 characters, also of files and procedures, with and without a directive ("not more than 30 characters", lrclan of Object COBOL 4.1; language-reference-6 of COBOL for UNIX for HP MPE/iX). Level 11 keeps 31. Comment, tests, option-effects, evidence and guide corrected; the guide says that such programs stop. Nothing compiled.

### Review

2026-12-27 04:01 cobol-reviewer, by reading only: **RETURNED**, for Object COBOL 4.1.

- Right for level 11 and Server Express 1.0: cyadir has no cut, and lrclan of Net Express 3.0 and 3.1 and Server Express 1.0, 2.0 and 2.2 SP1 has "The character-string may contain 31 characters".
- Confirmed: that sentence is not in lrclan of Object COBOL 4.1, 4.1.20 for UNIX, Developer Suite 4.1.40 and 4.2. There a word is "a character-string of not more than 30 characters". The comment of `cuts_data_names` (`options.rs:2138`), option-effects.md, the evidence (three languages) and the tests with MF:OC4.1 say the opposite. A name of 31 characters is outside that book, and no page tells what its compiler does: refuse it with that page or register it, with and without MF"10". It runs today, so the guide has to say so.
- Not run: any test.

2026-12-27 04:14 cobol-reviewer, last look, by reading only: **PASS**. Up to level 10 a name of more than 30 characters is refused with any directives, also of a procedure or a file (lrclan of Object COBOL 4.1); level 11 takes 31. Tested with MF:OC4.1, MF:3.2 and MF:9, 30 characters still run; in the guide with its message. Not run: any test.

## Notes for others
