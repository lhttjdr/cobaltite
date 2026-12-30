# `ACCEPT` on the screen: a time limit, and where the keys go

What to know when a Micro Focus program ends an `ACCEPT` on the screen by the time (`TIME-OUT AFTER`), or stops at such an `ACCEPT`, and what each key does: [Where the keys go](#where-the-keys-go).

Related: [the screen of Micro Focus](../dialects/compatibility/screens.md#the-screen-of-micro-focus) · [keys in a description of the input](input/README.md#keys) · [all docs](../README.md)

**`TIME-OUT AFTER n` ends the `ACCEPT` n seconds after its start, also if something was typed, and `ON EXCEPTION` is executed.** The item has what was typed until then; `FULL` and `REQUIRED` are not asked. A negative number is no limit. With 0 the `ACCEPT` ends at once, unless a key was typed before (HRLHLHPDF801). `run` and compiled programs do so; Java refuses it, as it has no screen.

## Tenths of a second, and a new start at each character

- Options 32 (unit) and 33 (new start) of the configuration file of Adis, ADISCTRL, are not read. If your ADISCTRL sets one of them, set it in the program with `X"AF"`, as below. Nothing is reported otherwise: the time is in seconds and does not start again.
- `X"AF"` with the function 1, `"6"` and the number 14 or 15 sets them for the rest of the run: 1 is tenths of a second or a new start, 0 is the default again (uiadis of Server Express 4.0 SP2).

```cobol
       identification division.
       program-id. waits.
       data division.
       working-storage section.
       01 name          pic x(10).
       01 af-function   pic 99 comp-x value 1.
       01 af-block.
          03 af-setting pic 99 comp-x value 1.
          03 filler     pic x value "6".
          03 af-number  pic 99 comp-x.
          03 filler     pic 99 comp-x value 1.
       procedure division.
      *    14: tenths of a second. 15: a new start at each character.
           move 14 to af-number
           call x"af" using af-function af-block
           move 15 to af-number
           call x"af" using af-function af-block
           accept name at 0101 with time-out after 20
               on exception
                   display "time-out: " at 0301 name
               not on exception
                   display "name: " at 0301 name
           end-accept
           stop run.
```

If `a` and `b` are typed and then nothing for two seconds, line 3 has `time-out: ab`.

## With `keys` in a description of the input

```toml
format = 1
keys = ["ab"]
```

- Described keys take no time. Where the value for the `ACCEPT` ends and nothing in it ended the `ACCEPT`, the time-out comes next, without waiting: the example shows `time-out: ab`. To end it in time, write `{Enter}`.
- An empty text, `""`, is a time-out at once. A value is still needed for each `ACCEPT`: with `keys = []` the run ends with an error.
- With a negative number, or with 0 and at least one key, there is no time-out, so that a value which does not end the `ACCEPT` is an error.
- `now` stays as it is: the time which the program asks for is not moved on by a time-out.

## When the run stops, or the program is refused

No page tells what happens in these cases, so no level of `--unspecified` accepts them.

| Code | What | What to do |
| --- | --- | --- |
| `USC048` | `TIME-OUT` twice in one `ACCEPT`, or with `BEFORE TIME`; refused before anything runs | keep one of them |
| `USC049` | the time is over in a program with `CRT STATUS`: `not supported: CRT STATUS after the ACCEPT ended by TIME-OUT, …` | take `CRT STATUS` out and use `ON EXCEPTION`; as long as a key ends the `ACCEPT` in time, the program runs |
| `USC050` | with a new start at each character, a key which enters none, such as Tab, Left or Backspace, or one which is refused with the bell: `not supported: Tab in an ACCEPT with TIME-OUT whose time starts again by X"AF", …` | set the number 15 to 0 before this `ACCEPT` |

`--strict` reports `TIME-OUT` without `AFTER`. `run` takes it.

## `BEFORE TIME 0`

`BEFORE TIME` of the window syntax (`PREPROCESS"window1"`) with 0 now reads a key which was typed before the `ACCEPT`; older versions of Cobaltite ended the `ACCEPT` without a look at it. If the program must not read earlier keys, there is no setting for that yet.

## Where the keys go

**Tab, Backtab, the arrows, Home, End and Undo do what the key functions of Adis say (BKCICIADISS043 of Enterprise Developer 7.0). Some of them went elsewhere with an earlier Cobaltite, so what is typed after them comes into another place.** That holds for Micro Focus, at a terminal and with `keys` in a description of the input, with `run` and in compiled programs. GnuCOBOL has keys of its own.

At a terminal of UNIX the Insert key does nothing in an `ACCEPT` of Micro Focus. Press Ctrl+T to change between typing over and inserting. On Windows it is the Insert key. `{Insert}` in a description changes the mode on every system.

| Key | Where the cursor goes |
| --- | --- |
| Tab | the start of the next field; in the last one its last character, with the bell |
| Backtab | the start of the field; from there, the start of the field before |
| Home | the start of the first field, at once |
| End | the last character of the line, then of the field, then the start of the last field |
| Up, Down | the same column on the nearest line above or below which is in a field, also in a field of several lines |
| Left, Right | over the decimal point and the characters which are put in; after the last place was typed, Left goes to the character before the last one |
| Clear to end, Clear field (Ctrl+Z, Ctrl+X) | only the line of the cursor is cleared in a field of several lines, not the lines behind it; after the last place was typed, Clear to end takes the last character |
| Enter which is refused | with `FULL` the cursor stays in a text, and goes to the decimal point in an edited number; with `REQUIRED` it goes to the start |
| Undo | the field, or its line, is again what it was when the cursor came into it, not what it was at the start |

With `PROMPT`, which each item of the Screen Section has, a text ends for the keys where what was typed ends: Right from there goes to the next field (HRLHLHPDF50N).

### Examples

`G` is a group with `A` and `B`, both `X(5)`, at the start of lines 1 and 2.

| Field | Keys | Before | Now |
| --- | --- | --- | --- |
| `G` | `abc{Down}xy{Enter}` | A `abc`, B `xy` | A `abc`, B `   xy` |
| `G` | `abc{Tab}de{BackTab}Z{Enter}` | A `Zbc`, B `de` | A `abc`, B `Ze` |
| `X(5)` | `abc{BackTab}Z{Enter}` | `abcZ` | `Zbc` |
| `X(5)` | `abc{Tab}Z{Enter}` | `abcZ` | `abc Z` |
| `G` | `abc{Tab}de{Home}Z{Enter}` | A `abc`, B `Ze` | A `Zbc`, B `de` |
| `G` | `ab{End}{End}Z{Enter}` | A `ab  Z`, B spaces | A `ab`, B `Z` |
| `G` | `abc{Tab}{BackTab}Z{Undo}{Enter}` | A spaces, B spaces | A `abc`, B spaces |
| `G` in the Screen Section | `ab{Right}c{Enter}` | A `ab c`, B spaces | A `ab`, B `c` |
| `G` in the Screen Section | `ab{End}Z{Enter}` | A `ab  Z`, B spaces | A `abZ`, B spaces, with the warning `USC053` |
| `G` in the Screen Section | `abc{Left}{Right}d{Enter}` | A `abcd`, B spaces | A `abcd`, B spaces, with the warning `USC053` |
| `X(5)` with `vwxyz` | `abc{Undo}Z{Enter}` | `Zwxyz` | `Zwxyz`, with the warning `USC054` |
| `ZZ9` | `123{Left}9{Enter}` | `129` | `193` |
| `X(5)` | `abcde{Left}Z{Enter}` | `abcdZ` | `abcZe` |
| `ZZ9.99` with `FULL` | `1{Enter}23{Enter}` | not accepted: Enter had put the cursor on the first digit | `123.00` |
| `X(5)` with `FULL` | `ab{Enter}cde{Enter}` | not accepted: Enter had put the cursor at the start | `abcde` |
| `X(5)` | `abcde{ClearToEnd}{Enter}` | `abcde` | `abcd` |
| `9(5)` | `12345{ClearToEnd}{Enter}` | `12345` | `12340` |

What to do: read the `keys` in your descriptions with one of these keys, and change them where you want the old result, as `{BackTab}{BackTab}` for the field before from the middle of a field.

`CURSOR` gets the column of the decimal point after digits before it were typed into a number, and not the column behind it. Where `CURSOR` has the decimal point of a number before the `ACCEPT`, and a digit is shown before the point, as in `ZZ9.99` with 12.34, what is typed comes behind the point (BKCICIADISS018). An earlier Cobaltite put it before the point.

At a terminal Ctrl+Home and Ctrl+End are no longer Home and End. With Micro Focus they do nothing. With GnuCOBOL they and Ctrl+T ring the bell and start the time of `TIMEOUT` again, as with cobc 3.2.

### The warnings `USC053` and `USC054`

No page tells whether the cursor is on the last character of a partly filled field with `PROMPT` or behind it (`USC053`), nor where it is after Undo (`USC054`). It is behind the text, so that you can type on, and where it came into the field. The run tells once at its end that a key was typed from such a place. End leads there, and so do Left, Right, Tab, Up and Down where they stop behind a text, or pass over the empty lines of a field:

```cobol
       identification division.
       program-id. edits.
       data division.
       working-storage section.
       01 g.
          03 a      pic x(5).
          03 filler pic x(75).
          03 b      pic x(5).
       procedure division.
           accept g at 0101 with prompt
           display a at 1201
           display b at 1301
           stop run.
```

```toml
format = 1
keys = ["ab{End}c{Down}x{Enter}"]
```

```text
warning: USC053 unspecified.screens.end-with-prompt, unknown: the last place to which a key moves the cursor in a field with PROMPT which is partly filled: its last character, or behind it: behind-last is used, which no manual guarantees (the first prompt character marks the end of the field, and typing puts the cursor there) (reached 1 times)
```

`a` has `abc` and `b` has `x`. To have the run stop at such a key instead, give `--unspecified USC053=refuse`, or write this in `cobaltite.toml`:

```toml
[unspecified]
rules = { USC053 = "refuse", USC054 = "refuse" }
```

```text
not supported: a key from the end of a partly filled field with PROMPT, as the pages (HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0) do not tell whether the cursor is on its last character or behind it
```

To go on without the place, press Home first.

### Keys which are not there yet

They are passed over, without the bell.

| Function | Windows | UNIX |
| --- | --- | --- |
| Terminate program | Ctrl+K | Ctrl+K |
| Change case | Ctrl+F | Ctrl+F |
| Retype character | Ctrl+Y | Ctrl+R |
| Insert character | Ctrl+O | Insert, Ctrl+V |
| Restore character | Ctrl+R | Ctrl+U |
| Clear to end of screen, Clear screen | Ctrl+End, Ctrl+Home | Ctrl+D, Ctrl+E |
| Start of field | none | Ctrl+W |
| Backtab and End by other keys | none | Ctrl+L, Ctrl+O |
