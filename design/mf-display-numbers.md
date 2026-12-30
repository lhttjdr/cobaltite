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
| `crates/cobaltite-java/src/texts.rs`: `shown_by_micro_focus` | The picture for `Cobol.displayDigits`, which puts the sign in front for a `+` at the start or ` LEADING`, else behind | Java |
| `crates/cobaltite-rules/src/options/settings.rs`: `show_signs` | `run.display-numbers` from the dialect, the release and `DISPSIGN` | all commands |

`flow`, `uses` and the graph have the item as read, whatever it shows.

## Data and states

`run.display-numbers` has three values for Micro Focus: `micro-focus` (the sign by the data definition), `micro-focus-compat` and `micro-focus-sep`. `Settings::display_sign` has the value of `DISPSIGN`: `Compat` (at the start), `Sep` or `Rocket`.

What `micro-focus` shows. There is never a point, and `P` has no digit:

| Item | Digits | Sign |
| --- | --- | --- |
| `USAGE DISPLAY`, with `S`, without `SIGN` or with `TRAILING` | those of the picture | behind |
| `USAGE DISPLAY`, `LEADING`, from the clause, its group or `SIGN"LEADING"` | those of the picture | in front |
| `USAGE DISPLAY`, `SEPARATE` | those of the picture | where it is stored |
| `COMP-3`, `PACKED-DECIMAL` with `S` | those of the picture | behind |
| `COMP` with `S` | those of the picture, with `NOTRUNC` one more | in front |
| `COMP-5` with `S` | one more than the picture | in front |
| `COMP-5` without `S`, `COMP-X` | one more than the picture; `X(1)` to `X(8)` count as 2, 4, 7, 9, 12, 14, 16 and 18, `X(9)` as 21 (`Number::digits_shown`) | none |
| any other without `S` | those of the picture | none |

The sign is `-` below zero and for a zero with a minus, else `+`. With `micro-focus-sep` it is in front for all; with `micro-focus-compat` it is in a digit, as on the mainframe.

## Steps

1. The directives of the program give `run.display-numbers`. With a dialect of the mainframe and a release which has `DISPSIGN`: `Compat` gives `micro-focus-compat`, `Sep` `micro-focus-sep`, `Rocket` `micro-focus`. Else the value from before holds.
2. When the program is lowered, `can_show` looks at each item of `DISPLAY` and `EXHIBIT`, in this order: `UDT049`, `UDI076` and `UDI077` as they are; then the refusals below. All this is before anything runs or is written.
3. For `UDT078` `can_show` asks the policy. Accepted, the warning goes with the program, and the item is shown as any `COMP-3`.
4. When the statement runs, the characters are made. Bytes which are no number: `USAGE DISPLAY` shows its characters as they are, `COMP-3` ends the run with error 163.

## Decisions

- **A leading sign is in front, in all releases.** `DISPLAY` converts "to USAGE DISPLAY with separate sign" (HRLHLHPDF80D), the same since Object COBOL 4.1. The place is told by `gwe1742953112886` of Visual COBOL 12.0, "depending on the data definition", and by the release notes of Enterprise Developer 11.0 (VCDH-2991): "depending on whether the data definition specified a leading or trailing sign". The later book counts where the earlier ones are silent.
- **`COMP-3` has its sign behind.** No page of the vendor prints one. It rests on two things together, and `run.display-numbers` stays `assumed`, so that `run` and `compile` tell it:
  - its sign is "held in a separate trailing digit" (fsf1742953021737);
  - the thread [6381](https://community.rocketsoftware.com/rocket-visual-cobol-28/display-wrong-format-in-micro-focus-visual-cobol-6381) (Visual COBOL, 2016) prints `12345-` for `PIC S9(3)V9(2)` with -123.45, and an answer says: "Defining the variable with comp-3 gives the same result". The answer is about the missing point and does not name which of the two variables, so it is a report and no printed line.
  - Against it stands only that `COMP` has its sign in front.
- **A positive number has a `+`,** also `COMP-3`. The sign is a separate one, and "the operational signs for positive and negative are" `+` and `-` (HRLHLHPDF40M). The vendor prints it for `COMP-5`: `+0000000004` (GUID-B798A606). No positive `COMP-3` was found printed. A blank on a page of the forum is a lost `+`, see KB 2487 below.
- **`COMP-X` is shown as `COMP-5` without a sign.** The sign and the order of the bytes, with what directives do to them, are "the only differences between" the two (bhx1742953021833, HRLHLHCLANU943, and `lrclan` since Object COBOL 4.1). The example of mzy1742953323607 agrees: after its `DISPLAY` a `PIC X COMP-X` with 13 "contains "013"".
- **`COMP-X` with a sign stays refused.** It "must not be signed", so there is no form to show.
- **`COMP-3` with a dialect of the mainframe before `DISPSIGN` is a point, `UDT078`.** KB 2315 ([17528](https://community.rocketsoftware.com/rocket-net-express-server-express-30/display-of-signed-comp-3-fields-17528), 2013) says that "the sign is no longer displayed" there since a recent change, without the release or the directive. The books of 2.1 to 3.0 have the separate sign. From 4.0 on `DISPSIGN` tells it.
  - `unguaranteed` is the sign behind, as in the books of these releases and as the other items there.
  - Only `COMP-3` with a sign: the note names nothing else.
- **`DISPSIGN"ROCKET"` is `micro-focus`.** Its text is that of the sign by the data definition. The value is new in 11.0 and is refused before.
- **KB 2487 does not speak against `COMP`.** Its page ([21853](https://community.rocketsoftware.com/rocket-net-express-server-express-30/mainframe-express-and-mainframe-display-statement-output-differences-21853)) has ` 0000000152` and `-0000000813` for `PIC S9(9) COMPUTATIONAL`. The page has lost each `+`: it also has "either plus ( ) or minus (-)". The ten digits are those of `NOTRUNC`, which the dialects of the mainframe set.
- Ruled out: the sign in front for `COMP-3`, by likeness to `COMP`; a table of values of a third party, which has the same form for `COMP` too and prints nothing.

## Refusals

All in `can_show`, before the run, the same for run, compiled programs and Java:

| What | Words | Level |
| --- | --- | --- |
| `COMP-3` with a sign, `micro-focus`, a dialect of the mainframe, a release without `DISPSIGN` | `not supported: DISPLAY of {name}, COMP-3 with a sign, with a dialect of the IBM mainframe before 4.0, as it is not known in which releases the sign is shown; MOVE it to an item of USAGE DISPLAY or an edited one and show that` | `UDT078`, `unguaranteed`: `trailing` |
| `COMP-X` with a sign | `not supported: DISPLAY of {name}, COMP-X with a sign, which the page does not allow (HRLHLHCLANU943)` | none |
| `COMP-2` with `COMP2"DECIMAL"` and a sign | as it is | none |
| `COMP` with `COMP"UNPACKED"` and a sign | as it is | `UDT049` |

Java refuses `micro-focus-sep` with a sign and EBCDIC data for all items, not yet done; both are older than this page.

## Known limits

- `DISPSIGN` without a dialect of the mainframe does nothing. The page up to 11.0 says so (GUID-D16C5A95); that of 12.0 leaves the sentence out and has a default for the dialect `ROCKET`. With `SIGN LEADING` both readings of `"SEP"` show the same.
- `COMP2"DECIMAL"` and `COMP"UNPACKED"` with a sign: no page and no printed result.
