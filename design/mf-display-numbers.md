# What DISPLAY shows of numbers, for Micro Focus

The characters which `DISPLAY` puts out for a number of Micro Focus: how many digits, and where the sign is. What a user sees: [the rules](../docs/execution/semantic-rules.md) and [the directives](../docs/using/directives.md). Cases: [cases/mf-display-numbers.tsv](cases/mf-display-numbers.tsv). What the dialects of the IBM mainframe set: [mf-mainframe-dialects.md](mf-mainframe-dialects.md).

## Purpose and limits

- `DISPLAY` format 1 and `EXHIBIT`. `DISPLAY` on a screen takes items of `USAGE DISPLAY` and has its own rules.
- `MOVE`, `STRING`, `XML GENERATE` and `JSON GENERATE` of a number do not ask these rules; nor does `EXEC SQL`, which has `Style::Readable`.
- `COMP-1` and `COMP-2` in floating point, literals and functions: [move-arithmetic.md](move-arithmetic.md).
- The other compilers have other values of `run.display-numbers`, which nothing here changes.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/statements.rs`: `can_show` | The one place which says whether an item can be shown | run, compiled, Java, `check --for` |
| `crates/cobaltite-runtime/src/moves.rs`: `display_as` | The characters, by `Style` | run and compiled programs; `EXHIBIT`; the list of fields of a map in `crates/cobaltite-interp/src/cics/terminal.rs` and `crates/cobaltite-native/src/cics.rs` |
| `crates/cobaltite-java/src/texts.rs`: `shown_by_micro_focus` | The picture, and the method: `Cobol.displaySignFirst` for a number with a sign and `micro-focus-sep`; else `Cobol.displayDigits`, which puts the sign in front for a `+` at the start or ` LEADING`, else behind | Java |
| `crates/cobaltite-rules/src/options/settings.rs`: `show_signs` | `run.display-numbers` from the dialect, the directives of the mainframe, the release and `DISPSIGN` | all commands |
| `apps/cobaltite-cli/src/run.rs`: `report_assumed` | The note on assumed rules, from the models of the programs | run, compiled programs, Java, `test` |

`shown_number`, `shown_argument` and `display_computed` have the style only for functions which give a number. `DISPLAY` of these is refused for Micro Focus, so nothing here reaches them.

`flow`, `uses` and the graph have the item as read, whatever it shows.

## Data and states

`run.display-numbers` has five values for Micro Focus:

- `micro-focus`: the sign by the data definition;
- `micro-focus-compat` and `micro-focus-sep`: by `DISPSIGN`;
- `micro-focus-comp-3-compat`: as `micro-focus`, but `COMP-3` with a sign as `micro-focus-compat` has it. `can_show` lets such an item through only with `UDT078`;
- `micro-focus-as-stored`: as `micro-focus-comp-3-compat`, and `USAGE DISPLAY` with an included sign is shown with the characters which are stored.

`Settings::display_sign` has the value of `DISPSIGN`: `Compat` (at the start), `Sep` or `Rocket`. `Settings::mainframe_words` has the directives `VSC2`, `OSVS`, `DOSVS`, `COBOL370`, `ENTCOBOL`, `MVS` and `OS390` which are on. Each `NO` form takes its own out, `DOSVS` puts `OSVS` in too (HRCDRHCDIR4Y), `OSVS` takes `DOSVS` out (HRCDRHCDIR8N; `SETS` of `options/in_effect.rs`, which `$IF` asks, has both), and `DIALECT` empties it, as the dialect itself tells it then.

What `micro-focus` shows. There is never a point, and `P` has no digit:

| Item | Digits | Sign |
| --- | --- | --- |
| `USAGE DISPLAY`, with `S`, without `SIGN` or with `TRAILING` | those of the picture | behind |
| `USAGE DISPLAY`, `LEADING`, from the clause, its group or `SIGN"LEADING"` | those of the picture | in front |
| `USAGE DISPLAY`, `SEPARATE` | those of the picture | where it is stored |
| `COMP-3`, `PACKED-DECIMAL`, and `COMP-6` in the packed form, with `S` | those of the picture | in front |
| `COMP` with `S` | those of the picture, with `NOTRUNC` one more | in front |
| `COMP-5` with `S` | one more than the picture | in front |
| `COMP-5` without `S`, `COMP-X` | one more than the picture; `X(1)` to `X(8)` count as 2, 4, 7, 9, 12, 14, 16 and 18, `X(9)` as 21 (`Number::digits_shown`) | none |
| any other without `S` | those of the picture | none |

The sign is `-` below zero and for a zero with a minus, else `+`. With `micro-focus-sep` it is in front for all; with `micro-focus-compat` it is in a digit, as on the mainframe.

## Steps

1. The directives of the program give `run.display-numbers`; the first line which holds counts:
   - a dialect of the mainframe and a release which has `DISPSIGN`: `Compat` gives `micro-focus-compat`, `Sep` `micro-focus-sep`, `Rocket` `micro-focus`;
   - a dialect of the mainframe at 3.0: `micro-focus-as-stored`;
   - a dialect of the mainframe before 3.0, or something in `mainframe_words`: `micro-focus-comp-3-compat`;
   - else the value from before holds.

   The second and third take only the place of `micro-focus`: another value of a rule file stays. `micro-focus`, `micro-focus-comp-3-compat` and `micro-focus-as-stored` are `assumed`, the two of `DISPSIGN` rest on the page.
2. When the program is lowered, `can_show` looks at each item of `DISPLAY` and `EXHIBIT`, in this order: `UDT049`; `COMP-X` with a sign, before `DISPSIGN`, whose values do not help it; `UDT078`, `UDI076` and `UDI077`; then the other refusals below. The message of `UDI076` names `"ROCKET"` where the release has it. All this is before anything runs or is written.
3. `COMP-3` with a sign with `micro-focus-comp-3-compat` or `micro-focus-as-stored`: `can_show` asks the policy for `UDT078`. Accepted, the warning goes with the program, and `UDI076` is asked as for `COMPAT`: with `SIGN"ASCII"` the form is not known. Else it is shown as with `micro-focus-compat`.
4. `run` tells the note on assumed rules before the first statement; `compile` and `java` tell it when they translate, once, and not for a program which is refused. `java` writes it to the error output, never into the source.
5. When the statement runs, the characters are made. Bytes which are no number: `USAGE DISPLAY` shows its characters as they are, `COMP-3` ends the run with error 163.

## Decisions

- **A leading sign is in front, in all releases.** `DISPLAY` converts "to USAGE DISPLAY with separate sign" (HRLHLHPDF80D), the same since Object COBOL 4.1. The place is told by `gwe1742953112886` of Visual COBOL 12.0, "depending on the data definition", and by the release notes of Enterprise Developer 11.0 (VCDH-2991): "depending on whether the data definition specified a leading or trailing sign". The later book counts where the earlier ones are silent.
- **`COMP-3` has its sign in front.** No page tells it, and three printed runs of compilers of Micro Focus agree. `run.display-numbers` stays `assumed`, so that `run`, `compile` and `java` tell it. No run of Visual COBOL with `COMP-3` was found.
  - Server Express 4.x (comp.lang.cobol, 2008-05-27, `g1hvnj$jol$00$1@news.t-online.com`): `S9(05)`, `S9(03)V9(02)`, `S9(09)` and `S9(11)V9(02)` give `[00000+]` ... in `USAGE DISPLAY` and `[+00000]` ... in `COMP-3`, side by side; without a sign `[00000]`.
  - Micro Focus COBOL 3.2.50, the same program with `SPZERO` or `BLANK WHEN ZERO` (2008-06-01, `xKOdnQ8aLcIAv9_VnZ2dnUVZ_iydnZ2d@posted.mid-floridainternet`): the same.
  - Microsoft COBOL 4.5 by Micro Focus (2008-12-31, `1230742707@f1.n250.z2.fidonet.ftn`; its program 2008-12-16, `bLY1l.352867$6p1.52192@en-nntp-07.dc1.easynews.com`): `S9(3)` and `S9(5)` `PACKED-DECIMAL` give `+246` and `-23000`.
  - In the first thread a run with `[00000+]` for `COMP-3` is one of `cobc -std=mf`, which is no evidence here.
  - So an item converted to `USAGE DISPLAY` has its sign in front, as `COMP` and `COMP-5` have it; "depending on the data definition" speaks of the `SIGN` clause.
- **`USAGE DISPLAY` without a `SIGN` clause has it behind.** The first two runs print it, and the thread [6381](https://community.rocketsoftware.com/rocket-visual-cobol-28/display-wrong-format-in-micro-focus-visual-cobol-6381) for Visual COBOL (2016), with the program: `12345-`. A post of 2003 (`217e491a.0304231342.3bffa80f@posting.google.com`) has `DISPLAY F9 -> +0000000120` for `S9(8)V99` without a clause. It does not count against them: it is a comment beside three statements which explain `DE-EDIT"1"`, with no program, version or directives and no output of a run.
- **A positive number has a `+`,** also `COMP-3`. The sign is a separate one, and "the operational signs for positive and negative are" `+` and `-` (HRLHLHPDF40M). The vendor prints it for `COMP-5`: `+0000000004` (GUID-B798A606); the runs above for `COMP-3`. A blank on a page of the forum is a lost `+`, see KB 2487 below.
- **`COMP-X` is shown as `COMP-5` without a sign.** The sign and the order of the bytes, with what directives do to them, are "the only differences between" the two (bhx1742953021833, HRLHLHCLANU943, and `lrclan` since Object COBOL 4.1). The example of mzy1742953323607 agrees: after its `DISPLAY` a `PIC X COMP-X` with 13 "contains "013"". For more bytes it is the rule "one digit more" of `COMP-5`, which is assumed itself.
- **`COMP-X` with a sign stays refused.** It "must not be signed", so there is no form to show. With the highest byte first (`run.byte-order`) `COMP-5` has the same bytes, so the usage tells them apart: `Usage::is_comp_5`, also with the number of bytes behind the word, as `COMP-5 (4)` (HRLHLHPDF40Q), and through a level 66 of one item.
- **`COMP-3` with a sign is a point, `UDT078`, where a directive or dialect of the mainframe is on and `DISPSIGN` does not tell the sign.** KB 2315 ([17528](https://community.rocketsoftware.com/rocket-net-express-server-express-30/display-of-signed-comp-3-fields-17528), February 2013) says of "mainframe dialect directives (VSC2)" that "the sign is no longer displayed". The books of 2.1 to 3.0 have the separate sign (HRLHLHPDF80D), and neither tells what a number below zero shows.
  - The note names `VSC2`, a directive with no `DIALECT`. The others of its kind reserve the words of a compiler of IBM too, so they count. `DISPSIGN` speaks of dialects, so with these directives alone it does not settle the sign, in any release.
  - `unguaranteed` is the form of `DISPSIGN"COMPAT"`: 2.2 and 3.0 are later than the note, and `COMPAT` is what 4.0 made of it.
  - Only `COMP-3` with a sign: the note names nothing else.
- **At 3.0 a dialect of the mainframe shows an included sign of `USAGE DISPLAY` as it is stored.** The release notes of Visual COBOL 3.0 and Enterprise Developer 3.0 for Eclipse (2879364) say so: "shown exactly as stored, without conversion for readability". So before 3.0 it was converted, to a separate sign. The bytes are shown, so `SIGN"ASCII"` is no question. `COMP` and `COMP-5` are not named and stay in the separate form.
- **`DISPSIGN"ROCKET"` is `micro-focus`.** Its text is that of the sign by the data definition. The value is new in 11.0 and is refused before.
- **KB 2487 does not speak against `COMP`.** Its page ([21853](https://community.rocketsoftware.com/rocket-net-express-server-express-30/mainframe-express-and-mainframe-display-statement-output-differences-21853)) has ` 0000000152` and `-0000000813` for `PIC S9(9) COMPUTATIONAL`. The page has lost each `+`: it also has "either plus ( ) or minus (-)". The ten digits are those of `NOTRUNC`, which the dialects of the mainframe set.
- **`java` tells the assumed rules as `compile` does.** A program shows the same characters in the three ways, so it rests on the same assumptions. `test --java` has told them before it translates and does not do so again.
- Ruled out: the sign behind for `COMP-3`, from its half byte at the end (fsf1742953021737), which tells the storage; a table of values of a third party, which prints nothing.

- **Java puts the sign in front with one method for each form which it has beside it.** The digits and the place of the sign are two questions, as in `display_as` of `moves.rs`, which makes the digits before it looks at the sign. `shown_as_stored` of `java/src/texts.rs` chooses the digits by the family of the style and the place by the style (MDN-080 to 088, HIT-380 to 384, NUM-778 to 782):

  | Style | Digits, as | A number with a sign is written with |
  | --- | --- | --- |
  | `micro-focus-sep` | `micro-focus` (`shown_by_micro_focus`: binary items not cut to their picture have one digit more) | `Cobol.displaySignFirst(value, picture)`, or `displaySignFirstField(field, picture)` for a field which can have other characters |
  | `sign-in-front` (IBM `DISPSIGN(SEP)`, Hitachi `URR070`), `USAGE DISPLAY` | `as-stored`: those of the picture | the same two |
  | `sign-in-front`, packed and binary | `as-stored` (`displayBinary`: all digits of the value if they are more than the picture has) | `Cobol.displayBinarySignFirst(value, picture)` |

  - `displaySignFirst` is `displayDigits` with the sign before the digits, but behind them where the picture ends with `+`, which is `SIGN TRAILING SEPARATE`. `displaySignFirstField` gives the field as it is if it has no digits, without a sign, as `displayDigitsField`. `displayBinarySignFirst` is the sign and `displayBinary` of the value without it. Each has the two forms for `long` and `BigDecimal` which its neighbours have, and `hasMinus(value)` tells the sign, so a zero with a minus shows `-` where the dialect keeps it (Micro Focus, Hitachi) and `+` for IBM.
  - **A separate sign which is neither `+` nor `-` ends the run, as with `run`:** the item has no number, and no sign is made up. So `displaySignFirstField` and `displayDigitsField` read the field with `fromZoned(field, picture)`, by the rule of the program, and not with `true` for its last argument, which asks nothing of a separate sign. This is for each style with a separate sign: `micro-focus` (no dialect, and `ROCKET`), `micro-focus-sep` and `sign-in-front` (MDN-087, 088, HIT-384, NUM-782). `COMPAT` and `as-stored` show the item as it is stored. Characters which are no digits are looked at first and shown as they are (MDN-084).
  - The place is not told by another picture: `picture()` and `form()` are read by many others, and ` LEADING` in one would say where the sign is stored.
  - Unsigned numbers go the way of today: the two arms which refuse ask `n.signed`. So the output of the other styles, and of their methods, is untouched.
  - A number of `USAGE NATIONAL` stays refused: for Micro Focus by the arm for national numbers, which stands before, for IBM as `N, a number with USAGE NATIONAL`, where its field would be made. No arm for it is added.
  - `EXHIBIT NAMED`, `READY TRACE` and `DISPLAY UPON` ask `displayed` too, so they have the same. `RETURN-CODE` is a number of `S9(4)` there (MDN-082, NUM-780).

## Refusals

All in `can_show`, before the run, the same for run, compiled programs and Java:

| What | Words | Level |
| --- | --- | --- |
| `COMP-3` with a sign, `micro-focus-comp-3-compat` or `micro-focus-as-stored` | `not supported: DISPLAY of {name}, COMP-3 with a sign, with a directive or dialect of the IBM mainframe, as the vendor tells that the sign is not shown there (KB 2315), and its book that it is a separate one (HRLHLHPDF80D); MOVE it to an item of USAGE DISPLAY or an edited one and show that` | `UDT078`, `unguaranteed`: `as-compat` |
| the same with `UDT078` accepted and `SIGN"ASCII"` | `not supported: DISPLAY of {name} as with DISPSIGN"COMPAT", which UDT078 takes, and SIGN"ASCII"`, then as `UDI076` goes on; the remedy is `SIGN"EBCDIC"` | `UDI076`, none |
| `COMP-X` with a sign | `not supported: DISPLAY of {name}, COMP-X with a sign, which the page does not allow (HRLHLHCLANU943); leave the S out of its picture, or describe it as COMP-5` | none |
| `COMP-2` with `COMP2"DECIMAL"` and a sign | as it is | none |
| `COMP` with `COMP"UNPACKED"` and a sign | as it is | `UDT049` |

Java refuses more, not yet done and older than this page:

- a dialect of the mainframe with its own directives: `MAPNAME`, EBCDIC data and the limits of `ARITHMETIC`. With `CHARSET"ASCII" NOMAPNAME TRUNC ARITHMETIC"VSC2"` after `DIALECT` it translates;
- `SIGN"EBCDIC"`, in every program;
- a number of `USAGE NATIONAL`.

So the form of `COMPAT` for `COMP-3` never comes out of Java: with `SIGN"ASCII"` `UDI076` stops the program, with `SIGN"EBCDIC"` the translation does. `texts.rs` has no code for it, and a comment there says why. `micro-focus-as-stored` does come out, for ASCII data.

## Known limits

- Java: a number in a group whose characters are no number, put there through a `REDEFINES` of the group, ends the run at `DISPLAY`, where `run` shows them (MDN-086). It is so with every style. An item which itself has the `REDEFINES` is shown (MDN-084). So is one with a separate sign whose sign and digits are all spaces, in a group too (MDN-089).
- `DISPSIGN` without a dialect of the mainframe does nothing. The page up to 11.0 says so (GUID-D16C5A95); that of 12.0 leaves the sentence out and has a default for the dialect `ROCKET`. With `SIGN LEADING` both readings of `"SEP"` show the same.
- Bytes which are no number: no page tells what `DISPLAY` shows. The run of Server Express 4.x above stopped with error 163 at an `S9(05)` of `USAGE DISPLAY` with spaces, and built with `cob -u` it showed `[00000+]`; here the characters are shown.
- With `VSC2` and its like alone at 3.0 and later, `USAGE DISPLAY` has the separate sign: the release notes of 3.0 speak of a dialect.
- `COMP2"DECIMAL"` and `COMP"UNPACKED"` with a sign: no page and no printed result.
