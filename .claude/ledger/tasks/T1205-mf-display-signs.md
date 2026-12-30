---
id: T1205
title: "Micro Focus: DISPLAY of SIGN LEADING, of COMP-3 with a sign and of COMP-X"
short: "Micro Focus：DISPLAY 带符号 COMP-3 等被拒绝"
state: running
priority: high
size: S
estimate_h: 2.5
branch: t1205-display-signs
depends: []
claims: []
progress: 25
batch: 302
updated: 2026-12-30 13:40
---

## Brief

studies/points-2026-12-30.md, sections 1 and 2 (run.display-numbers) and D1. SIGN LEADING is settled for all versions (sign in front). COMP-3 with a sign and COMP-X: a new registered point, refused by default, unguaranteed = trailing sign (one digit more for COMP-X). Whether it is accepted by default is asked of the user. DISPSIGN ROCKET from 11.0.
- 2026-12-30 pm: the user allows published results of others (forum posts, logs) as evidence. Thread 6381 of the vendor forum settles the trailing sign of COMP-3: runs by default, noted as COMP-5 is. Open point only with mainframe directives (KB 2315).

## Feasibility (2026-12-30, designer)
- SIGN LEADING: settled, and firmer than the study has it: Enterprise Developer 11.0 release notes, VCDH-2991 (`reference/micro-focus/visual-cobol-11.0-en/enterprise-developer-eclipse-110-release-notes.pdf`): "depending on whether the data definition specified a leading or trailing sign".
- COMP-X: settled by the pages: "the following are the only differences between" COMP-X and COMP-5 (bhx1742953021833, HRLHLHCLANU943, lrclan of Object COBOL 4.1), none about DISPLAY. PIC S9 COMP-X is not allowed there and must stay refused: today it reaches DISPLAY.
- COMP-3: no vendor page prints one (72,409 pages searched for a number with a sign near COMP-3; `00001+ 00002-` of IXNUMKEY, cyadir and HRCDRHCDIR3X, is a stored key). Thread 6381: the answer on COMP-3 is about the missing point and does not say which of the two variables; the one printed with a sign is `12345-`, USAGE DISPLAY. A report, not a printed line; run.display-numbers therefore stays `assumed`.
- KB 2487: the page has lost its `+` ("either plus ( ) or minus (-)" in the same text), so the blank is a `+`; ten digits as with NOTRUNC (tried: +0000000152 -0000000813). Nothing to change in COMP.
- KB 2315: point UDT078, reached at 2.1 to 3.0 with a dialect of the mainframe; from 4.0 on DISPSIGN tells it.

## For the implementer
Design `design/mf-display-numbers.md`, table `design/cases/mf-display-numbers.tsv` (MDN-001 to 060). One commit.
1. `options/settings.rs`, `mf.rs` (751, 835), `dump.rs` (190), `directives/MF.toml` (1451 to 1457): `display_sign_separate: bool` becomes `display_sign: DisplaySign { Compat, Sep, Rocket }`, setting `"display_sign" = "compat" | "sep" | "rocket"`. Form ROCKET: `has = false`, `since."VC-11.0" = { has = true }`, and a `why` of its own (`rocket-came-with-11.0` speaks of a renamed parameter, which is not so here): "which came with Visual COBOL and Enterprise Developer 11.0 (release notes, What's New): the page before has COMPAT and SEP".
2. `show_signs`: Rocket gives `"micro-focus"`, by `change` with Evidence::Assumed (that of MF-run.toml), as COMP-3 behind is assumed there too. `Some(MicroFocus)` is another state than None: going to it from None keeps `shown_before_dialect`.
3. `Settings`: a public function which says that the dialect is one of the mainframe and DISPSIGN is missing at the level (`is_mainframe_dialect` and `missing_at_level`, both there). `can_show` asks it only with `Shown::MicroFocus`.
4. `can_show`: take out `SignPlace::First`; `Packed` with a sign: `decide("UDT078", ..)` as UDT061 does, only for 3; COMP-X only with `n.signed`. `is_comp_5` is still needed there. Decimal and special registers stay.
5. `display_as`: `Repr::Packed if style == Style::MicroFocus` pushes the sign. Not for MicroFocusSep, SignInFront, DigitsAndSign, Readable.
6. Java, `shown_by_micro_focus`: for a signed `Packed` the picture begins with `S` instead of `+`; `Cobol.displayDigits` needs no change.
7. UDT078 in `unspecified/data.toml` (`unspecified.data.display-comp-3-sign-mainframe-mf`, unknown, MF, values `trailing`), `Unspecified.java` by COBALTITE_WRITE_UNSPECIFIED=1, `docs/unspecified-behaviour.md` in three languages, inventory. Row UDT019 of the inventory: only COMP2"DECIMAL" and special registers are left. The options dump by COBALTITE_WRITE_OPTIONS_DUMP=1.
8. Tests which pin today's refusal and turn: `micro_focus.rs` unknown_rules (S, Q, X) and 1268; `micro_focus_dialects.rs` 471 to 475 (2.2 and 3.0 with ENTCOBOL: UDT078; "MF": 045-); `micro_focus_solaris.rs` 92 to 103; `micro_focus_probes.rs` PROBE45 (now `RULE run.display-numbers shown:15-`); `moves.rs` 1031 to 1032 (`123+`, `123-`); `options.rs` dispsign_guid_d16c5a95; `directive_files.rs` (DISPSIGN ROCKET from VC-11.0).
9. Programs of the table: `directive_cases.txt`, ids `mdn-001` ..., with `release` and `unspecified`. Java of MDN-040 and 045 needs CHARSET"ASCII" NOMAPNAME TRUNC ARITHMETIC"VSC2" after DIALECT (the COMP of 040 then has 4 digits). Then the state of each row.
10. Docs, en, zh, ja: `using/numbers.md` a section "What DISPLAY shows of numbers of Micro Focus" with the table of the design, the example, UDT078 and its remedy; `using/directives.md` 576 to 589 (ROCKET; UDT078 before 4.0); `option-effects.md` 1307 to 1317; `execution/semantic-rules.md` 656, 682, 696, 934, 1031; `compatibility/README.md` 845 ("Refused: DISPLAY of COMP-X"). English only: `docs/evidence/micro-focus.md` 316 and 1681, with the search record above and section 7 of the study, and the three threads as links (no copy: no licence). Comments: MF-run.toml 205 to 228, run.rs 479 to 485.

## Affected
- Nothing which runs today stops or shows another result, but one list: with CICS, the fields of SEND MAP which Cobaltite prints itself: a COMP-3 with a sign changes from `-005` to `005-` with run.display-numbers = "micro-focus".
- Programs refused today which run: DISPLAY or EXHIBIT of SIGN LEADING, of COMP-3 with a sign, of COMP-X; DISPSIGN"ROCKET" from 11.0.
- Refused as today, now with a code and a remedy: COMP-3 with a sign, a dialect of the mainframe, 2.1 to 3.0 (UDT078).

## Notes for others
- DISPSIGN without a dialect of the mainframe: up to 11.0 "no effect" (GUID-D16C5A95), 12.0 leaves the sentence out and has a default for ROCKET (gwe1742953112886). DISPSIGN"SEP" with DIALECT"MF" shows `005-` today; by the page of 12.0 it may be `-005`. Not in this slice, as it changes programs which run.
- UDT049 (COMP"UNPACKED") and COMP2"DECIMAL" with a sign: the same question as COMP-3 was; still refused at each level.
- `cobaltite java` does not print the note on assumed rules which `run` and `compile` print, for COMP-5 neither.

## Time
- 2026-12-30 13:15 → 2026-12-30 13:40 internal-designer, design (25 min)

## Log
- 2026-12-30 13:40 design finished, not submitted yet (gate.py: the study waits for its review): 5a3ed2a81 in t1205-display-signs; docs_contents, manual_pages, design_cases 11/11 (selfcheck/T1205-logs/design-docs.log); no code.
- 2026-12-30 14:00 pm: COMP-3 by default stays, with the note; the design words the evidence as weak as it is (thread 6381: the answer does not say which variable). COMP-X without a point: the design review decides by the pages. DISPSIGN"SEP" with DIALECT"MF": line in found.md.
- 2026-12-30 14:20 pm: COMP-3: sign in front (comp.lang.cobol 2008, whole program and output); the earlier decision (behind) is withdrawn.
