---
id: T0786
title: Micro Focus - run refuses the directives MF"n", MFLEVEL"n" and LANGLEVEL"n" except LANGLEVEL"24"
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
progress: 100
depends: [T0781]
claims: []
commits: [b0bfca94a]
---

## Brief

By reading only: the grammar carries out the words of these directives (HRCDRHCDIR4E), yet run refuses every n except LANGLEVEL"24". Valid Micro Focus code is refused. Settle per release what each n sets; accept what is carried out, refuse with its page only an n whose words or meaning are not. Test each value, accepted and refused; guide and docs in three languages.

## Time

- 2026-12-27 03:11 → 2026-12-27 03:18 runtime-engineer
- 2026-12-27 03:31 → 2026-12-27 03:34 runtime-engineer
- 2026-12-27 03:40 → 2026-12-27 03:57 runtime-engineer (with UDT054 of T0774 and T0792)
- 2026-12-27 04:02 → 2026-12-27 04:13 runtime-engineer (second review, with T0792)
- 2026-12-27 04:16 → 2026-12-27 04:40 runtime-engineer (EC2, for T0781, T0774, T0786, T0792)

## Log

- 2026-12-27 03:11 pm: created from the report of T0781 and T0774.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 04:40 runtime-engineer: tested on EC2 and committed as b0bfca94a (all four tasks). rules, semantics, grammars, cobol, ir, interp, parser; java micro_focus, pointers, unspecified; cli compile, guides, unspecified; golden full 3/3; check without warnings.
- 2026-12-27 04:40 changed after the review: guide says that LANGLEVEL is a directive from 2.1 on, MFLEVEL and MF before; examples with old products need --rules MF; MF:SX1.0 is no release name.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Code, tests and docs written, nothing compiled (box off): `patches/T0786.patch` on T0781.patch and T0774.patch.

- Taken: every level from 1 to that of the release, for MF, MFLEVEL and LANGLEVEL. 7 sets DBCS"2", above it DBCS"3" and DBSPACE; up to 7 NODBSPACE is the default, unless another directive tells DBSPACE.
- Refused: no level of the release; "11" at the levels 10 and 11 (needs EARLY-RELEASE, UDI027; cyadir), but not in the list of DIALECT"MF"; up to "10" a data name of more than 30 characters, which the page cuts.
- Stops programs which run today: a `$SET MF` or `$SET MFLEVEL` without a level after the first line of code ("$SET: Initial"), which had no effect. In the guide.
- Tests: options.rs, mf_directives.rs, interp and java micro_focus, compile case langlevel-10-mf, guide_assign (the example of the new section of using/input).
- On EC2: COBALTITE_WRITE_OPTIONS_DUMP=1 (all three patches), then the tests above and parser dialects.

**After the review** (`T0786.patch` refreshed, on T0781 and T0774; nothing compiled):

1. INITIALIZE follows the level (`Settings::initializes_pointers`; run, java, compile): from 2.1 on NULL from MF15, left below it and with NOMF; INITPTR and NOINITPTR count at every level (GUID-71314EC2 makes the sentence of HRLHLHPDF90B its default). Products of the levels 12 to 14 always (lhpdf90b), up to 11 never (lrpdf9). ISO2002 stays refused as a directive.
2. DIALECT with MF, MF"11" or NOMF in its list drops a level before it.
3. MF alone sets MF"10" with the products of the levels 10 and 11. Elsewhere, searched (folder and web, evidence/micro-focus.md#mf-without-level), then the point UDI070 (refuse; unguaranteed: default-level), asked only after a level, DBCS or DBSPACE which it could change. The test which pinned "keeps" is gone.
4. "11" at NE3.0 and NE3.1: message of its own, both tested. Late NOMF, NOMFLEVEL, NOLANGLEVEL in the guide; option-effects links the section on the level.
5. Found on the way: MF"1" and "2" make ALPHABETIC refuse lower case (compatibility-guide-90 of COBOL for UNIX for HP MPE/iX): carried out.
6. T0792: no cut of names with the products of the levels 10 and 11, with or without the directive.

Changes programs which run today: INITIALIZE no longer makes pointers and object references NULL with a level below 15, with NOMF (so with the mainframe dialects and ANS85) and with products up to level 11. MF without a level after another level, DBCS or DBSPACE is refused. Both in the guide.

Pages which name a level, looked through (all of reference/micro-focus by LANGLEVEL, MFLEVEL, MF"n", "MF1n", "level n"):

- carried out: HRCDRHCDIR4E, 2I, 2J; HRLHLHPDF90B with GUID-71314EC2; compatibility-guide-90 and -91;
- words only: HRLHLHARES01 and the older tables, HRLHLHPDF801 (END-ACCEPT from MF4), compatibility-guide-12 (READ PREVIOUS needs MF"3"), language-reference-33 (LOCAL-STORAGE needs MF), cyadir on COMP-6 (RM or MF"10"), the RM/COBOL pages which advise NOMF;
- directives of their own: OLDBLANKLINE, OLDNEXTSENTENCE (4E), INTLEVEL (pracmp), NOMS (4H); $IF NOMF SET (HRLHLHEXAM09); release notes and tables of the default level; LANGLEVEL of the DB2 pages is another option.

### After the second review

This takes the place of what is said above on the levels of INITIALIZE and on ALPHABETIC. In `patches/T0786.patch` (with T0792), nothing compiled, no test run.

1. INITIALIZE at level 14: UDI071, refused by default; `unguaranteed` sets NULL. Level 13, which has no book and lies between level 12 (sets) and 14 (books disagree), is in it too. The comment is corrected.
2. INITIALIZE of object references up to level 11: UDI072, refused by default; `unguaranteed` leaves them. Pointers there stay unaffected (lrpdf9). Both are asked in `Settings::initialize_asks` for the item and for groups with one, before anything runs, not with REPLACING of other categories.
3. ALPHABETIC without lower case only for `--dialect MF:1` and `MF:2`; the directive does not change it (HRCDRHCDIR18, cyadir).
4. MF without a level: `mf_alone` and `dbspace_by_mf_alone` of cobaltite-rules are asked by the settings, the words and the reading of the source alike.
5. Guide: INITPTR only from MF:2.1 on (it is no directive before); the names over 30 characters and UDI071 with tested examples.

Programs which run on main today and stop: INITIALIZE of a pointer with MF:13 and MF:14, of an object reference with those and with products up to level 11, names over 30 characters with products up to level 10.

### Review

2026-12-27 03:40 cobol-reviewer, by reading only: **RETURNED**.

Confirmed, from code and page:

1. A level changes INITIALIZE too, and that is silently not carried out. HRLHLHPDF90B (Enterprise Developer 2.1 en, 3.0 to 11.0 ja; Visual COBOL 3.0 to 11.0 ja): pointers and object references are excluded as receiving items "except ... when dialect specified is MF15 or ISO2002"; Visual COBOL 12.0 (`4~ZmvUy9Kbl5JXFZLFm~Jg`) has LANGLEVEL"15" or ISO2002. `Effect::MfLevel` (`options.rs:1816`) does not touch `initializes_pointers`, and `strings.rs:157` looks only at INITPTR. So LANGLEVEL"14" (or lower) without ISO2002 and INITIALIZE of a group with a POINTER sets it to NULL. Refused before this patch, wrong data now. Carry it out, or refuse such an INITIALIZE at a given level below 15; run, java and compile; test at 14 and 15, and with ISO2002.
2. DIALECT"MF" after a level does not undo it. MF without a level gives only `NoMf(false)` (`options.rs:5132`), and MF"11" in the list of level 11 is `Effect::None` (`options.rs:1917`), so `cuts_data_names` stays. MF"9" DIALECT"MF" at MF, MF:SX2.0 or MF:SX2.2 refuses a name of 31 characters, while the grammar has gone back to the words of the release (`dialects.rs`, DIALECT sets `mf_level = None`). The comment there says DIALECT"MF" "sets the defaults again, so it is as none". Only DIALECT"MF" alone is tested.
3. MF without a level at the levels 10 and 11. cyadir (OC4.1, SE 1.0, 2.0, 2.2 SP1): without a parameter it "sets MF"10"" unless EARLY-RELEASE is set. Here MF"9" MF keeps 9, in `options.rs:5132` and in the grammar (`dialects.rs` `set`, `("MF" | ..., None)`); after MF"7" DBCS and DBSPACE are wrong too. From level 12 on I found no page on it; the test pins "keeps the one before" (`options.rs`, `of("MF\"9\" MF")`) without a source. Refuse it after another level, or register it.
4. "11" at MF:NE3.0 and NE3.1 (level 11): refusing is right, as nothing is known, but the message cites cyadir of Object COBOL 4.1 and Server Express as if it were their book. Say that no book of the directives of Net Express 3.x was found, as `DIALECT_WITHOUT_BOOK_NE_3` does. The test has neither version. `docs/using/input/README.md` and `option-effects.md` (three languages) too.

Answers:

- Words: 1 to 24 are carried out by the grammar from the table of the release (`reserves_itself`), DBCS and DBSPACE as HRCDRHCDIR4E, long names refused. Besides that HRCDRHCDIR4E names only OLDBLANKLINE and OLDNEXTSENTENCE, which are directives of their own. Not carried out: 1 above. I looked for pages which name a level by MF15, LANGLEVEL or MFLEVEL, not through every page.
- `$SET MF` without a level after the first line of code: yes, a page refuses it. HRCDRHCDIR4E has "$SET: Initial" for the directive as a whole, and its syntax includes the form without a level; cyadir says Initial too. This covers a late NOMF and NOMFLEVEL as well; the guide names only `$SET MF`.

Doubts:

- `--dialect MF:9`, `MF:10` or `MF:OC4.1` without a directive accepts names over 30 characters, while MF"10" given there refuses them. cyadir says nothing of a cut; only the later page does. Say so in the docs or treat both alike.
- `option-effects.md` links `#directives-of-micro-focus`, not the new section on the level.

Good: 0, 25, 256, +7 and X refused and tested; every level runs in a test; names of conditions, indexes and constants tested; java and compile cases; guide example in three languages. Not run: any test.

2026-12-27 04:01 cobol-reviewer, second round, by reading only: **RETURNED**. Findings 2 and 4 of the first round are done.

INITIALIZE, what rests on a page:

- Given level below 15, from 2.1 on: yes, HRLHLHPDF90B with GUID-71314EC2.
- NOMF: yes. GUID-71314EC2 has INITPTR off for the mainframe dialects, and all their lists have NOMF. ANS85 is not named there, but its list has NOMF too, so it is not "MF15 or ISO2002" of HRLHLHPDF90B.
- Products up to level 11: yes for pointers (lrpdf9, "Index and pointer data items ... are not affected"). Object references are not named there: that part is a reading, and `options.rs:2126` and execution.md state it as the page. Register it or refuse it.
- An explicit INITPTR below 15: a sound reading, no point needed. The page of the directive has no condition of level, and "off by default" for the mainframe dialects means that it can be turned on. HRLHLHPDF90B says NULL "requires the INITPTR compiler directive to be set". The evidence says that it is a reading.
- IBM and the other dialects: unchanged. `strings.rs:155` asks only for Micro Focus, Java only for `Pointers::MicroFocus`.

Confirmed:

1. Level 14. "The books of the levels 12 to 14 have no such condition" (`options.rs` `initializes_pointers`, execution.md, evidence, three languages) is wrong: `studio-enterprise-edition-6.0-unix/HRLHLHPDF90B.html`, of level 14, has "when dialect specified is MF15 or ISO2002" and "requires the INITPTR compiler directive". REUZE Developer 6.0d, also 14, has not. So for `--dialect MF:14` two books disagree; the code and two tests ("MF:14" gives NULL) take one of them silently. Register it, or refuse such an INITIALIZE there.
2. ALPHABETIC at the levels 1 and 2. "No later page names it" (evidence, three languages) is wrong: HRCDRHCDIR18 (11.0) and cyadir of Object COBOL 4.1 and Server Express 2.2 SP1 say that ANS85, the default, makes ALPHABETIC take lower case, with no condition of level. By the rule of the project the later manual wins, so LANGLEVEL"1" and "2" with the later products take lower case; today's patch gives a wrong branch silently. compatibility-guide-90 can hold for `--dialect MF:1` and `MF:2`, whose words come from that HP edition. Else register it. `option-effects.md` already cites HRCDRHCDIR18 for NOANS85.
3. MF without a level is done in the settings only.
   - Words: cyadir makes it MF"10", but `WordDirectives::set` sets `mf_level = None`, the words of the release. With MF:SX2.0 and SX2.2 these are those of 11 (29 more in `words/mf/NE3.1.txt`: METHOD, DEFAULT, SHARING ...). `$SET MF"10"` lets METHOD be a data name, `$SET MF` does not.
   - DBSPACE: `characters_by` calls `dbspace_by("MF", [])`, which is None. After NODBSPACE MF (SX2.2, or UDI070=unguaranteed elsewhere) the settings have DBSPACE and the reader of the source still splits double-byte spaces.
   - No test looks at either.

UDI070: right as a point. No page from level 12 on tells it, the search is recorded, and it is tested at refuse, measured and unguaranteed, also through a program. It is asked only where something changes, but for 3.

Minor: the guide says of the products up to level 11 too "Add INITPTR"; it is refused there (up to level 15).
Not run: any test.

2026-12-27 04:14 cobol-reviewer, last look, by reading only: **PASS**.

- UDI071 (levels 13 and 14) and UDI072 (object references up to level 11) are refused before anything runs, for the item, a group and a table, not with REPLACING of other categories; tested at refuse, measured and unguaranteed. The IR refuses, so Java and compile follow.
- ALPHABETIC: by the release only, MF:1 and MF:2; the evidence names HRCDRHCDIR18 and cyadir.
- MF without a level: one rule, `mf_alone`, for settings, words and the reading of the source; DBSPACE tested in both, also through a program.
- Guide: INITPTR only from MF:2.1 on.
- Not run: any test. New rows in Unspecified.java and the options dump are for the EC2 round.

## Notes for others
