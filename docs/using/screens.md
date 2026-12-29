# `ACCEPT` with a time limit: `TIME-OUT AFTER`

What to know when a Micro Focus program ends an `ACCEPT` on the screen by the time, or stops at such an `ACCEPT`.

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
