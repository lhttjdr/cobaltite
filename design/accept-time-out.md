# TIME-OUT of ACCEPT for Micro Focus

`ACCEPT ... TIME-OUT AFTER n` on the screen. The rules of the page and what was searched: [the search record](../docs/evidence/micro-focus.md#mf-accept-time-out). For users: [the guide](../docs/using/screens.md). Cases: [cases/accept-time-out.tsv](cases/accept-time-out.tsv).

## Purpose and limits

- Format 5 of `ACCEPT`, an item on the screen (HRLHLHPDF801, ED 2.1 en). An item of the `SCREEN SECTION` (format 4) and `DISPLAY` do not have the phrase.
- `TIMEOUT` of GnuCOBOL has rules of its own and is not part of this page.
- `BEFORE TIME` of the window syntax has rules of its own too, but the same wait for a key: with 0, a key which waits is read. That is ours, a reading of BKUIUIWNSYS003F001 (VC 11.0 ja): the time is over only "if the user does not enter any data", and the page speaks neither of 0 nor of keys typed before.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-ir/src/screens.rs` | Takes the phrase as an option of `ACCEPT` and refuses it for `DISPLAY` and the `SCREEN SECTION`, and a second phrase with a time |
| `crates/cobaltite-runtime/src/screen/program.rs` | `Form::timeout`, the number, and `Form::is_time_out`, its kind (`TIME-OUT` or `BEFORE TIME`), which run and compiled programs share |
| `crates/cobaltite-runtime/src/screen.rs` | `Terminal::now`, the clock, which a test replaces by its own; `Form::time_is_over`, the end of typing without the rules of FULL and REQUIRED |
| `crates/cobaltite-grammars/kg/Cobol.kg` | Strict mode: `TIME-OUT` without `WITH` is no fault, without `AFTER` it is one |
| `crates/cobaltite-description/src/screens.rs` | The clock, the end by the time, `X"AF"` with 14 and 15; the settings are in `OnScreen` |
| `crates/cobaltite-llvm/src/emit/screens.rs` | The number of the phrase, as for `BEFORE TIME` |
| `crates/cobaltite-console/src/lib.rs` | `key_within`: a key which waits is given also with a limit of zero; the release of a key and a change of the size are passed over, and do not make it wait longer |
| `crates/cobaltite-semantics` | The item is read; the ways of `ON EXCEPTION` are those of each `ACCEPT` |

Java has no screen: the translation refuses the statement.

## Data and states

- Unit: seconds, or tenths of a second. New start: never, or at each character. Both belong to the run, start with the default of Adis (seconds, never), and are changed only by `X"AF"` (uiadis, SE 4.0 SP2).
- The limit of one `ACCEPT`: none (negative value), at once if no key waits (zero), or a moment, start plus value. A value over 2,147,483,647 hundredths of a second is that many.

## Steps

1. At the start of the `ACCEPT` the value is read and the moment is set, before the fields are shown.
2. The fields are shown. For zero the terminal is asked once without waiting: a key ends the time for this `ACCEPT`, no key is a time-out.
3. Each wait for a key has what is left until the moment. With a new start at each character, the moment is set again after each character which was taken; another key which does not end the `ACCEPT` stops the run (`USC050`).
4. At the time-out the fields are left as after Enter, but FULL and REQUIRED are not asked. The items which were changed get their contents, then `CURSOR`.
5. `ON EXCEPTION` or `ON ESCAPE` is executed, or the program goes on.
6. With `CRT STATUS` the run ends at step 4 instead, before an item is changed (`USC049`).

## Decisions

- **The time runs on while keys are typed** and is not cancelled by the first one, as `BEFORE TIME` is (HRLHLHPDF801, ED 2.1 en, the example with `+10`).
- **A character starts the time again** if this is set: the example of the Language Reference has "each time a new character were entered" (HRLHLHPDF801, ED 2.1 en), and so have both books of Adis (uiadis, SE 4.0 SP2; option 33 in BKCICIADCFS023, VC 11.0 ja).
- **Any other key is not settled** then: the rule of the Language Reference has "a new keyboard action", and the books of Adis a character. So Tab, Left, Backspace and a key which is refused stop the run (`USC050`). A key which ends the `ACCEPT` needs no answer.
- **Any phrase of the screen makes the `ACCEPT` one of format 5**, also `TIME-OUT` alone without `CONSOLE IS CRT`. By the syntax rule it is format 1 then, which has no such phrase; the choice is ours.
- **Zero with a key waiting: no time-out in this `ACCEPT`**, also not later (HRLHLHPDF801, ED 2.1 en: "no timeout occurs if characters are waiting"). The Japanese text of the same rule in VC 11.0 can be read the other way round; it is a translation of the English one.
- **`CRT STATUS` stops the run only at a time-out**, not when the program is lowered: a program which has it runs as long as a key ends the `ACCEPT`.
- **Described keys take no time.** When `keys` for an `ACCEPT` end and it has a time-out, the time-out is next. No value at all for the `ACCEPT` (`keys = []`) stays an error. Ruled out: a key for a pause (`{Wait 5}`), as only the new start at each character could show a difference.
- **The file ADISCTRL is not read**, so options 32 and 33 count with their defaults (uiadcf, SE 4.0 SP2). The run does not tell so; the guide does, and sets both with `X"AF"`.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| `CRT STATUS` at a time-out: no page tells its value | at the time-out | `USC049`, at every level |
| A key which enters no character, or is refused, when each character starts the time again | at that key | `USC050`, at every level |
| Two phrases which give a time in one `ACCEPT` | when the program is lowered | `USC048`, at every level |
| A value which is no integer (HRLHLHPDF801, ED 2.1 en) | when the program is lowered | none |
| `X"AF"` with 14 or 15 and a setting other than 0 and 1, or another last byte than 1; other numbers of `"6"` | at the call | none |

## Known limits

- Not yet in Java, which has no screen.
- With a fixed `now` in the description of the input, the time which the program asks for is not moved on by a time-out.
