# Dialects of the mainframe in Micro Focus

Cases: [cases/mf-mainframe-dialects.tsv](cases/mf-mainframe-dialects.tsv). For users: [the guide](../docs/using/directives.md#dialects-of-the-mainframe) and [what is done with each directive](../docs/dialects/compatibility/option-effects.md#dialects-of-the-mainframe-which-run).

## Purpose and limits

`DIALECT"VSC23"`, `"VSC24"`, `"COBOL370"` to `"COBOL372"`, `"ENTCOBOL"` and `"OS390"` run with the directives of their page (HRCDRHCDIRB3, B5, B9, BC), from product 2.1 on; only `FCDCAT` is left out, as it works through the catalog of Enterprise Server (GUID-9803B53C). The effect of each directive belongs to that directive; this area is what the dialects need together: their lists, the directives which only they set or which count only with them (`INDD`, `OUTDD`, `DISPSIGN`, `STICKY-LINKAGE` without a value, the default of `PRESERVECASE`), and the places which refuse.

## Parts

| Part | What it does | Used by |
| --- | --- | --- |
| `crates/cobaltite-rules/directive-sets/MF.toml` | the list of each dialect in each product | all commands |
| `crates/cobaltite-rules/directives/MF.toml` | the forms of `INDD`, `OUTDD` and `DISPSIGN`, and the release each came with | all commands |
| `options/mf.rs`, `options/settings.rs` of cobaltite-rules | from directives to `Effect`, from `Effect` to `Settings` and rules | all commands |
| `functions.rs`, `lower.rs`, `statements.rs` of cobaltite-ir | the refusals | run, compiled programs, Java, `check --for` |
| `Shown` in `run.rs` of cobaltite-rules, `Style` in `moves.rs` of cobaltite-runtime | how `DISPLAY` shows a number | run and compiled programs |
| `texts.rs`, `functions.rs` of cobaltite-java | the same for Java | Java |

## Data and states

- `Settings::indd`, `outdd`: the directive as it was given, `None` with `NOINDD` and `NOOUTDD`. `StatementFile` reads its parts.
- `Settings::links_untold`: `STICKY-LINKAGE` came without a value. Any form with a value, or `NO`, ends it.
- `Settings::display_sign`: the value of `DISPSIGN`, `Compat` at the start, `Sep` or `Rocket`. It is kept without a mainframe dialect too, and counts when one comes later.
- `Settings::preserve_case_given`: whether the program or the user gave `PRESERVECASE` or its `NO`. If not, the dialect decides.
- The rule `run.display-numbers`: `micro-focus`, `micro-focus-compat` or `micro-focus-sep`, and two more before `DISPSIGN` came ([mf-display-numbers.md](mf-display-numbers.md)). Each part which shows numbers reads this rule, not the dialect.

## Steps

1. Directives apply in the order in which they come. `DIALECT` applies its whole list at its place, so what was given before it is set again, and what comes after it holds.
2. When a directive changes what the dialect, the release and `DISPSIGN` give together, `Settings::show_signs` sets `run.display-numbers`. `Settings::shown_before_dialect` keeps the value from before, which may be that of a rule file, and it holds again without the dialect. The order of `DISPSIGN` and `DIALECT` therefore does not count.
3. Lowering to the IR refuses each `DISPLAY` which would write records of `R` to the file of `OUTDD`, also in code which is not reached, unless `UDI030` is `unguaranteed`. Nothing has run then.

## Decisions

- `ACCEPT` reads the file of `INDD`: [mf-indd.md](mf-indd.md). `DISPLAY` writes that of `OUTDD`: [mf-outdd.md](mf-outdd.md). Its records of `R` are refused at the statement and not at the directive: a program which only uses `UPON CONSOLE` has no need of them (HRCDRHCDIR4Z).
- `DISPSIGN` counts only with a dialect of the IBM mainframe and is `"COMPAT"` by default (GUID-D16C5A95). It came with 4.0 (Cumulative Changes from Server Express to Visual COBOL 12.0, p. 63). At 3.0 an included sign of `USAGE DISPLAY` is shown as it is stored (release notes of 3.0, 2879364), before that as a separate one (HRLHLHPDF80D): [mf-display-numbers.md](mf-display-numbers.md).
- `"ROCKET"` came with 11.0 and gives `micro-focus`, the sign by the data definition: [mf-display-numbers.md](mf-display-numbers.md).
- `"COMPAT"` is the option `DISPSIGN(COMPAT)` of IBM, so it shares the way of showing stored signs of the IBM dialects.
- `PRESERVECASE` is the default with `ENTCOBOL` up to 2.3, whatever comes first, as its page tells of a default (HRCDRHCDIRC9).
- Levels 11 to 15 are refused by name: some of their directives are in no list which is carried out, and a list of a later product would be a guess.
- Ruled out: leaving `INDD` and `OUTDD` out of the lists with a warning. `DISPLAY` would then go to another place than the page says.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| `DISPLAY` which writes records of `R` to the file of `OUTDD` | `functions.rs` of cobaltite-ir | `UDI030` |
| a program with parameters and `STICKY-LINKAGE` without a value | `lower.rs` of cobaltite-ir | `UDI075` |
| `"COMPAT"` of a number with a sign which is not separate, of any usage, with `SIGN"ASCII"` | `statements.rs` of cobaltite-ir | `UDI076` |
| `"SEP"` of `SIGN TRAILING SEPARATE` | `statements.rs` of cobaltite-ir | `UDI077` |
| the dialects at levels 11 to 15 | `MAINFRAME_DIALECT_BEFORE_16` in `options/mf.rs` | none |
| `ARITHMETIC"ENTCOBOL"` and `"OS390"` in Java | `rules.rs` of cobaltite-java | none |
| a number with a sign and `"SEP"` in Java | `texts.rs` of cobaltite-java | none |

`UDI030` is refused by default and has a value for `unguaranteed`. The other three have none, so every level of the policy refuses them.

## Known limits

- `OSVS`, `DOSVS`, `VSC21`, `VSC22` and `MVS`: not yet, as other directives of their lists are not supported.
- Java: not yet with `CHARSET"EBCDIC"`, `MAPNAME`, `NOTRUNC`, `SIGN"EBCDIC"` and the arithmetic of 31 digits. With the directives which take these back a number with a sign is shown before 4.0, except `COMP-3` (`UDT078`); from 4.0 on if the sign is separate, and from 11.0 on also with `DISPSIGN"ROCKET"`.
