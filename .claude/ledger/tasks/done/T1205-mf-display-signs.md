---
id: T1205
title: "Micro Focus: DISPLAY of SIGN LEADING, of COMP-3 with a sign and of COMP-X"
short: "Micro Focus：DISPLAY 带符号 COMP-3 等被拒绝"
state: merged
priority: high
size: S
estimate_h: 2.5
branch: t1205-display-signs
depends: []
claims: []
progress: 90
batch: 302
updated: 2026-12-30 17:48
---

## Brief

studies/points-2026-12-30.md, sections 1 and 2 (run.display-numbers) and D1. SIGN LEADING is settled for all versions (sign in front). COMP-3 with a sign and COMP-X: a new registered point, refused by default, unguaranteed = trailing sign (one digit more for COMP-X). Whether it is accepted by default is asked of the user. DISPSIGN ROCKET from 11.0.
- 2026-12-30 pm: the user allows published results of others (forum posts, logs) as evidence. Thread 6381 of the vendor forum settles the trailing sign of COMP-3: runs by default, noted as COMP-5 is. Open point only with mainframe directives (KB 2315).

## Feasibility (designer; the design has the sources)
- SIGN LEADING: in front (Enterprise Developer 11.0 release notes, VCDH-2991). COMP-X: as COMP-5 without a sign ("the only differences between", bhx1742953021833, HRLHLHCLANU943). COMP-X with a sign is not allowed and reaches DISPLAY today: stays refused.
- COMP-3: in front, three printed runs of Micro Focus compilers (Server Express 4.x, COBOL 3.2.50, Microsoft COBOL 4.5), read in the mailbox of points-web. The run with it behind in the same thread is `cobc -std=mf`. Assumed, with the note.
- KB 2487: its blank is a lost `+`; ten digits as with NOTRUNC. Nothing to change in COMP.
- Release notes 3.0 (2879364): with a dialect of the mainframe USAGE DISPLAY shows an included sign as stored from 3.0 on. Main shows it as a separate one at 3.0: a wrong result, corrected in the same function (MDN-067, 068).

## For the implementer
Design `design/mf-display-numbers.md`, table `design/cases/mf-display-numbers.tsv` (60 rows, MDN-001 to 069).
1. `run.rs` (Shown, its choice list, follows_micro_focus, the comment at 479 to 485), `runtime/statements.rs` 723 and `Style`: two new values, `micro-focus-comp-3-compat` and `micro-focus-as-stored`.
2. `options/settings.rs`, `mf.rs` (751, 835), `dump.rs` (190), `directives/MF.toml` (1451 to 1457): `display_sign_separate: bool` becomes `display_sign: DisplaySign { Compat, Sep, Rocket }`, setting `"display_sign" = "compat" | "sep" | "rocket"`. Form ROCKET: `has = false`, `since."VC-11.0" = { has = true }`, and a `why` of its own, as `rocket-came-with-11.0` speaks of a renamed parameter: "which came with Visual COBOL and Enterprise Developer 11.0 (release notes, What's New): the page before has COMPAT and SEP".
3. `Settings::mainframe_words`, a set of names. At the end of `take`, before `show_signs`: a directive of the seven puts its name in, its NO form takes it out, DOSVS puts OSVS in too, `Effect::Dialect` empties it. The lists of the dialects go through `take` too, so it is emptied after the list, where `mf_dialect` is set.
4. `show_signs`: `by_directives` in the order of step 1 of the design. The two new values only where the value from before (`shown_before_dialect`, or the rule now) is `micro-focus`. Evidence Assumed for these and for Rocket. Release 3.0: DISPSIGN is missing and the release is VC-3.0 or later.
5. `can_show`: take out `SignPlace::First` and `Packed` from the last list; `Packed` with a sign and one of the two new values: `decide("UDT078", ..)` as UDT061 does, then the question of UDI076 with the words of the design. COMP-X only with `n.signed`. `is_comp_5` is still needed. UDI076 is not asked for a zoned item with `micro-focus-as-stored`.
6. `display_as`: `Packed` with a sign and one of the two new values: as `MicroFocusCompat`. Zoned with an included sign and `micro-focus-as-stored`: the bytes. Nothing else: `Packed` with `MicroFocus` has its sign in front already, and so has Java (`shown_by_micro_focus`).
7. Java, `shown_as_stored`: zoned with an included sign and `micro-focus-as-stored`: `self.bytes_of(p)?.full`. No code for the form of COMPAT of COMP-3: no program gets it out of Java (UDI076 with SIGN"ASCII", `rules.rs` with SIGN"EBCDIC"). A comment says so; no `unreachable!`, as the statements can be translated although the program is refused.
8. The note in Java: `report_assumed` takes the models and `moves_floats` instead of `&Lowered`; `translated_from` calls it when the translation is made, for `Sink::Text` and not with `unit_test`, as `test` has told it. Tests which compare the error output of `java` whole need the filter which they have for `compile`: `three_ways/ways.rs` 208 to 213 (its comment too), `arithmetic_cases.rs` 355, and of the files with "java" those which a run shows red. `docs/translation/java.md`: a sentence.
9. UDT078 in `unspecified/data.toml` (`unspecified.data.display-comp-3-sign-mainframe-mf`, unknown, MF, values `as-compat`), `Unspecified.java` by COBALTITE_WRITE_UNSPECIFIED=1, `docs/unspecified-behaviour.md` in three languages, inventory. Row UDT019 of the inventory: only COMP2"DECIMAL" and special registers are left. The options dump by COBALTITE_WRITE_OPTIONS_DUMP=1.
10. Tests which pin the state of today and turn: `micro_focus.rs` unknown_rules (S, Q, X) and 1268; `micro_focus_dialects.rs` 471 to 475 (2.2 with ENTCOBOL: UDT078 for K; 3.0: Z and V as stored; "MF": -045); `micro_focus_solaris.rs` 92 to 103; `micro_focus_probes.rs` PROBE45 (now `RULE run.display-numbers shown:-15`; `probe.rs` 388 takes `-15` for "digits-and-sign", so look what `cobaltite rules` makes of it); `options.rs` dispsign_guid_d16c5a95 (ENTCOBOL at 2.1, 2.3 U2 and 3.0); `directive_files.rs` (DISPSIGN ROCKET from VC-11.0); Java `micro_focus.rs` "mf-mainframe-dialect-3-0". `moves.rs` 1031 and 1032 stay.
11. Programs of the table: `directive_cases.txt`, ids `mdn-001` ..., with `release` and `unspecified`. At 3.0 and other releases without storage rules: as `micro_focus_dialects.rs` does it. Then the state of each row.
12. Docs, en, zh, ja: `using/numbers.md` a section "What DISPLAY shows of numbers of Micro Focus" with the table of the design, an example, UDT078 with its remedy, and old and new at 3.0; `using/directives.md` 576 to 589 (ROCKET; before 4.0); `option-effects.md` 1307 to 1317 ("Before 4.0 ... separate" is wrong for 3.0); `execution/semantic-rules.md` 656, 682, 696, 934, 1031; `compatibility/README.md` 845. English only: `docs/evidence/micro-focus.md` 316, 1681 with the sources of the design. Comments: MF-run.toml 205 to 228.

## Affected
- Release 3.0 with DIALECT of a mainframe: DISPLAY of a number of USAGE DISPLAY with an included sign: `012-` before, `01K` now (EBCDIC), `01r` with CHARSET"ASCII". For a separate sign: SIGN IS SEPARATE, or move it to an edited item. The guide says so.
- `cobaltite java` writes one line more on the error output, the note on assumed rules, for each program of Micro Focus.
- No other program which runs today stops or shows another result.
- Refused today, then running: DISPLAY and EXHIBIT of SIGN LEADING, of COMP-3 with a sign, of COMP-X; DISPSIGN"ROCKET" from 11.0.
- Still refused, now with a code and a remedy: COMP-3 with a sign and a dialect of the mainframe before 4.0, or VSC2, OSVS, DOSVS, COBOL370, ENTCOBOL, MVS or OS390 alone at any release (UDT078).

## Notes for others
- DISPSIGN without a dialect of the mainframe: in found.md.
- UDT049 (COMP"UNPACKED") and COMP2"DECIMAL" with a sign: refused at each level; no source found.
- UDI076: the release notes of 3.0 speak for the byte as stored for USAGE DISPLAY, from 4.0 on too (points-web/directives.md). Not in this slice.
- USAGE DISPLAY with spaces in it: we show the characters; Server Express 4.x stopped with 163, or showed 00000+ with `cob -u`.

## Time
- 2026-12-30 13:15 → 2026-12-30 13:40 internal-designer, design (25 min)
- 2026-12-30 13:45 → 2026-12-30 13:57 internal-designer, review 1 of the design
- 2026-12-30 14:10 → 2026-12-30 15:20 coder (70 min)
- 2026-12-30 15:59 → 2026-12-30 16:05 coder, after the break
- 2026-12-30 16:09 → 2026-12-30 17:09 coder, return of the code (much of it waiting for a local place)
- 2026-12-30 17:10 → 2026-12-30 17:48 coder, return 2 and the join in batch302-try (much of it waiting for a local place)

## Log
- 2026-12-30 13:40 design finished, not submitted yet (gate.py: the study waits for its review): 5a3ed2a81 in t1205-display-signs; docs_contents, manual_pages, design_cases 11/11 (selfcheck/T1205-logs/design-docs.log); no code.
- 2026-12-30 14:00 pm: COMP-3 by default stays, with the note; the design words the evidence as weak as it is (thread 6381: the answer does not say which variable). COMP-X without a point: the design review decides by the pages. DISPSIGN"SEP" with DIALECT"MF": line in found.md.
- 2026-12-30 14:20 pm: COMP-3: sign in front (comp.lang.cobol 2008, whole program and output); the earlier decision (behind) is withdrawn.
- 2026-12-30 13:57 design corrected after review 1: 485e4c576 in t1205-display-signs; docs_contents, manual_pages, design_cases 11/11; no code.
- 2026-12-30 14:05 design corrected after review 2 (Java cells): 6a6b36711 in t1205-display-signs; docs tests 11/11; no code. Next: a coder.
- 2026-12-30 14:40 pm, for the coder, from the review of T0377 (which is merged first or with it): `report_assumed` gets the models and `moves_floats` (step 8) AND `unsettled`, or java cannot tell the four rules by use; COMP-X falls into the `Wrapped` arm and is told as run.display-comp-5: meant only for more than one byte; SIGN LEADING falls into `is_in_digit`, COMP-3 with a sign into display-numbers: decide `follows_micro_focus` for the new `Shown` values; design/three-ways.md ("`cobaltite java` does not tell it") and the `n/a` for Java in RAD-070 to 073 change.
- 2026-12-30 14:48 coder: code, tests, docs (en, zh, ja) written; main merged (68abef969). First pool build with the controls behind MUT: rules, interp, runtime, java micro_focus green; found by it: 3.0 needs --rules MF (guide and tests say so), MDN-003 had q05 for -5 (q is 1 with a minus; p05 now, as MDN-068 has it). Java suites run now.
- 2026-12-30 16:05 coder: written, not run as committed: 015a6d457 in t1205-display-signs. The precheck lost its machine (AWS). Before the commit the same tree with the control switches in it, off, was green in the pool (selfcheck/T1205-logs/runs-before-commit.log; controls.log). On the commit itself, here: rules 27 of 27 result lines ok, check of runtime, interp, java and cli without warnings (local.log); precheck commit and text ok (precheck-text-only.log). Not submitted to gate.py.
- 2026-12-30 16:05 coder: the one command which is left, once a machine is up, from the main checkout:
  `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1205-display-signs tools/dev/precheck.sh > ~/.cobaltite/scratch-moved/T1205/precheck.log 2>&1`
  If T0377 is in main by then, merge main first (it merges without a conflict of text, tried with git merge-tree) and do the points of "After T0377" before it.
- 2026-12-30 16:05 coder, After T0377 (3371a7131 read, not merged): (1) `run::assumed` gets the programs already: put its `unsettled` in there, so `java` tells by use too. (2) can_show, arm `Wrapped`: X or 99 COMP-X of one byte is not `uses_unsettled("run.display-comp-5")`, only more bytes (mzy1742953323607). (3) arm `Zoned`: with `MicroFocusAsStored` an included sign rests on the release notes of 3.0: not told; `mf_page_places_included_sign` is false there. (4) COMP-3 with a sign stays told as display-numbers (MDN-063, 064). (5) design/three-ways.md: its new sentence "`cobaltite java` does not tell it" is wrong again; RAD-070 to 073: java `yes` with a test. (6) options_dump/hashes.tsv and Unspecified.java are written anew.
- 2026-12-30 17:09 coder, return of the code, points 1 to 7: e915fbdd8, a second commit in the branch t1205-return-1 (on 015a6d457; the worktree is on it). Written, not run in the pool. Here: rules green, docs green, check of semantics and cli without warnings, precheck commit and text ok (selfcheck/T1205-logs/local-return-1.log).
- 2026-12-30 17:09 coder: the ONE command which is left, in place of the one of 16:05 (whole precheck of both commits, all mdn programs, and the suites which the change meets):
  `~/.cobaltite/scratch-moved/T1205/after.sh`
  Exit code 0 only if all is green; whole log in after.log beside it. After it: `git branch -f t1205-display-signs t1205-return-1`.
- 2026-12-30 17:09 coder, found and left, one task: `COMP (4)`, `BINARY (4)`, `COMP-5 (4)` are not known to other tests of the usage: a text item in a group with `COMP (4)` is refused where one in a group with `COMP` is DISPLAY (build.rs 2310; seen with the build of main); a user function with such a parameter is refused as not yet (user_functions.rs 584); sizes of a call prototype (semantics/prototypes.rs 1253, ir/prototypes.rs 193), types.rs 1853 and calls.rs 1146, 509 tell nothing of them; bitwise operators refuse a level 66 of a COMP-5 item (bitwise.rs, by reading).
- 2026-12-30 17:48 coder: return 2 (words) is 6f4f45e5f in t1205-return-1, submitted. Joined into batch302-try (koopa-rs-b302try): merge 720bb90da, and 181ace7be with the six points "After T0377", done. Here green: all rules tests, docs, check of interp and cli without warnings; hashes.tsv written by its test (52 rows against the tree before, all of T1205). Not run: everything which needs a pool.
- 2026-12-30 17:48 coder: commands of T1205 for the one run of the joined tree: `~/.cobaltite/scratch-moved/T1205/in-join.sh` (its lines run inside the machine). The command of 17:09 (after.sh) is for the branch alone and not needed if the joined tree runs.
