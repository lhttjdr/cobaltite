# The screens of Micro Focus and GnuCOBOL

English · [简体中文](../../zh/dialects/compatibility/screens.md) · [日本語](../../ja/dialects/compatibility/screens.md)

Part of [Versions and what is supported](README.md). Related: [all docs](../../README.md)

## The screen of Micro Focus

`ACCEPT` and `DISPLAY` for the screen, the `SCREEN SECTION`, `CONSOLE IS CRT`, `CURSOR` and `CRT STATUS` are
executed with `--dialect MF`, by the manual of Visual COBOL 8.0. Without a terminal they need the
[keys](../../using/input/README.md#keys) in a description of the input. Nothing of this was compared with a compiler. Compiled programs
(`cobaltite compile`) execute it as well.

Supported are positions by `AT` and `(line, column)`, groups as several fields, the figurative constants which clear
something, colours, and the options after `WITH` but those below. Of the routines which are called by a number only
`X"AF"` with the function 1 is there, which switches function keys on. At first they are off, so
`ACCEPT` refuses them.

`BACK` and `FORE`, as in `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7`, which one program has, are parsed, but strict mode reports
them for all dialects and `run` refuses them: no manual has them. The pages of `ACCEPT` and `DISPLAY` of the directive `MS`
(HRLHLHDMSO01U908 to U911, the same in Visual COBOL and Enterprise Developer 3.0 to 11.0) have only `BACKGROUND-COLOR` and
`FOREGROUND-COLOR`; the tables of reserved words have only `GO-BACK` of ACUCOBOL-GT; Net Express 3.0 to 4.0, Server Express
2.0 and Object COBOL 4.1 have neither word, and leave the syntax of `MS` to a book which is not here ("Language Reference –
Additional Topics", lrasyn of Net Express 3.0). `BCOLOR` and `FCOLOR` are no syntax either: they are words in the value of the
item of a `CONTROL` clause, read when the program runs (HRLHLHPDF509).

The manual does not tell these, and we do what is written here:

| Question | What is done |
| --- | --- |
| The character of `PROMPT` if none is given | a space |
| Where a `DISPLAY` that only clears something ends | where it started |
| `DISPLAY` of a screen item which has only `TO` | it is not shown |
| `DISPLAY` and `ACCEPT` for the console while the screen is used | they go on at the cursor, on the same screen |

These are refused, as it is not known what they do:

- A position without a line, or without a column.
- `SPACE` with `SIZE` in `DISPLAY`: whether it still clears the rest of the screen.
- Text in the item of `CONTROL` which is none of its words (HRLHLHPDF509 only says it has to be some), and `NO`
  before a colour.
- Where in no field the place of `CURSOR` puts the cursor: the next field after it, or else the first one, by the
  Language Reference (HRLHLHPDF205 of Visual COBOL 11.0, lrpdf2 of Server Express 2.0), and the start of the first
  field by the book "Adis" (BKCICIADISS018 of Visual COBOL 11.0, uiadis of Object COBOL 4.1).
- `CRT STATUS` after an `ACCEPT` which ended by going on from its last field, as with `AUTO`: the Language Reference
  gives the character 1 ("PIC 9 DISPLAY"), the book "Adis" the number 1 (BKCICIADISS031, 032).
- A `DISPLAY` of a character below 32, but those which clear something: the book "Adis" shows the character of the code,
  such as a diamond for 7, "or in some environments a space" (BKCICIADISS011).

Each of these refusals, and those of the window syntax and of the buffers of Adis below, is a point of the registry of behaviour no manual settles, `USC003` to `USC046` and `USC048` to `USC054` ([unspecified-behaviour.md](../../unspecified-behaviour.md)). The message keeps its text and adds the code and what was searched. No level of `[unspecified]` or `--unspecified` accepts them, but `USC051` to `USC054` below, as none has a source or a recorded choice; `USC053` and `USC054` go on by default, with a warning (tests in `crates/cobaltite-interp/tests/unspecified_screens.rs` and `crates/cobaltite-rules/tests/unspecified_screens.rs`).

Both disagreements are inside one version, not between versions. Object COBOL 4.1 and Server Express 4.0 SP2 each have them in their own
Language Reference (lrpdf2; in Japanese for 4.0 SP2) and book of Adis (uiadis), and so do Visual COBOL 8.0 and 11.0 (HRLHLHPDF205 and
BKCICIADISS018, 032). The Language Reference of Visual COBOL and Enterprise Developer 3.0 to 11.0, Net Express 3.0 to
4.0 and Server Express 2.0 and 2.2 SP1 says the same. The
English pages of microfocus.com for Visual COBOL 2.3 to 5.0 agree with these. The search was done with
"Micro Focus "CRT STATUS" "auto-skip" last field key-code-1 value 1" and "Micro Focus "CURSOR IS" ACCEPT
position "does not correspond" input field "next such field" Adis "first field"". It found no page that settles
either point.

The book "Adis" (Visual COBOL 11.0, BKCICIADISS001 to 067) adds: a place of `CURSOR` on a character of a numeric
edited field which cannot be typed goes on to the next one which can, or else to the first field (BKCICIADISS018).
Its examples of numbers typed in fixed format are tests of the runtime.

The book "Adis" agrees with what `run` does in four more points, and tests pin them (`crates/cobaltite-interp/tests/screens.rs`):

- An item of the `SCREEN SECTION` has a work area. Only `DISPLAY` fills it from the data and only `ACCEPT` moves it back to the data, and it keeps what it has, so a second `ACCEPT` without a `DISPLAY` between them starts from what the first one left (BKCICIADISS017).
- In a group each elementary item is a field of its own, and a `FILLER` only takes up its positions: what is on the screen there stays (BKCICIADISS013, 015).
- A place of `AT` off the screen moves the screen up by one line, and lines of a group which go past the screen are lost (BKCICIADISS021).
- An item takes as many columns as it has bytes, except in DBCS encodings such as EUC, where a character can take another size on the screen than in memory. A binary item shows its bytes as they are stored, two for `9(4) COMP`; a `COMP` item with `COMP"UNPACKED"` is refused in a `DISPLAY` on the screen (HRLHLHPDF80D). Only the `DISPLAY` of ANSI makes numbers `USAGE DISPLAY` first (BKCICIADISS008, 009).

The other keys have the default functions of the keys of Adis (BKCICIADISS043 of Enterprise Developer 7.0; no two versions differ in them), in `run` and compiled programs. What each does, and which results differ from those of an earlier Cobaltite: [the guide](../../using/screens.md#where-the-keys-go). The cases are in [design/cases/screens.tsv](../../../design/cases/screens.tsv); Java has no screen.

- Up and Down take the column with them, Backtab goes to the start of the field first, Home to the first field at once, and End to the end of the line, of the field and then to the last field. Undo gives back what the field or line had when the cursor came into it.
- A line of a field over several lines is a field of its own for End, Undo and the clears (uiadis of Server Express 4.0 SP2, General Data Entry).
- The keystrokes differ by system (BKCICIADISS042 for Windows, uiadis for UNIX): insert mode is Insert on Windows and Ctrl+T on UNIX, where Insert is passed over.
- Readings taken where the pages are silent, each with one warning after the run, and refused with `refuse`: with `PROMPT` the last place for a key in a partly filled field is behind its text, at the first prompt character (`USC053`); after Undo the cursor is where it came into the field or line (`USC054`).
- Not there yet, and passed over: Terminate program (Ctrl+K), Change case (Ctrl+F), Retype character (Ctrl+Y; Ctrl+R on UNIX), Insert character (Ctrl+O; Insert and Ctrl+V on UNIX), Restore character (Ctrl+R; Ctrl+U on UNIX), Clear to end of screen and Clear screen (Ctrl+End, Ctrl+Home; Ctrl+D, Ctrl+E on UNIX), Start of field (Ctrl+W on UNIX), and Ctrl+L and Ctrl+O for Backtab and End on UNIX. `X"AF"` cannot give a key another function.

Backspace and Delete use the restore buffer and the overflow buffer of Adis, the last in first out, as the pages describe them (Backspace Character, Delete Character, Insert Single Character and the clears in Standard Adis Key Functions, `uikeyc` of Server Express 4.0 SP2; function 14 in BKCICIADISS043 of Visual COBOL 11.0). Tests pin each rule (`crates/cobaltite-runtime/src/screen.rs`, `crates/cobaltite-interp/tests/screens.rs`).

- Restore buffer: typing over, Delete (not in a number), Clear to End of Field and Clear Field put characters into it. Backspace in replace mode puts back the last one; an empty buffer gives a space, or a zero in a number.
- Typing over fills it because the default of the ADISCTRL option "Auto-restore during backspace in replacement editing mode" restores "previously overtyped characters" (BKCICIADCFS023). Option 2, which gives spaces, is not available: `run` reads no ADISCTRL file.
- Overflow buffer: what Insert Single Character pushes beyond the end of a field goes into it. Delete in both modes, and Backspace in insert mode, move the rest of the field left and fill the end from it.
- Numbers without zero suppression are edited as texts, as "Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields" (`uiadis` of Server Express 4.0 SP2): Backspace puts back the last digit of the restore buffer also to the left of the decimal point, and a clear which takes only digits puts them there.
- Readings taken where the pages are silent: the buffers have no size limit; typing in insert mode puts what it pushes out into the overflow buffer, as the key Insert Single Character does; one character typed over several (a character of two bytes over two of one) puts them in as one entry, which Backspace puts back together; what has more bytes than the place it goes to takes the spaces after it (at the end of the field, before it), and where there are none it does not fit and spaces are put there, as for a character "not valid for the field"; Undo leaves the buffers as they are; the retype buffer is not kept, as no key has Retype Character.
- Not supported, as the pages do not tell whether moving to another field or the end of an `ACCEPT` empties the buffers (only Clear Screen is said to): Backspace or Delete taking a character which went into a buffer before the cursor came into the field, or meeting an empty buffer after an earlier `ACCEPT` left characters in it. Where both readings give a space, the key is executed.
- Not supported in numbers with zero suppression: Backspace to the left of the decimal point other than right after a digit was typed there (the pages only say it acts "slightly different"); taking back elsewhere a digit which made the number one digit longer. In all numbers: taking back what a clear took when it took more than digits, or took it from a number with zero suppression.
- Search record: [evidence.md](../../evidence/micro-focus.md#mf-backspace-replace-mode).

`TIME-OUT AFTER` of `ACCEPT` is executed ([guide](../../using/screens.md); HRLHLHPDF801 of Enterprise Developer 2.1; search record: [evidence.md](../../evidence/micro-focus.md#mf-accept-time-out)):

- The time counts from the start of the `ACCEPT` and runs on while keys are typed. At its end `ON EXCEPTION` or `ON ESCAPE` is executed, and the items have what was typed.
- `X"AF"` with the function 1, `"6"` and the number 14 or 15 sets tenths of a second and a new start at each character (uiadis of Server Express 4.0 SP2). Options 32 and 33 of the ADISCTRL file are not read.
- Not settled by the pages, and refused: two phrases which give a time (`USC048`), `CRT STATUS` when the time is over (`USC049`), and, with a new start at each character, a key which enters none (`USC050`).
- Any phrase of the screen makes the `ACCEPT` one of format 5, also `TIME-OUT` alone without `CONSOLE IS CRT`, as in the example of the page. Strict mode takes it without `WITH`, but not without `AFTER`.

A clause at a group of the `SCREEN SECTION` counts for the items in it which can have it, also when a statement names only one of them, and the innermost of several counts (HRLHLHPDF501; [guide](../../using/other-results.md#clauses-of-a-group-on-the-screen); cases DAT-690 to DAT-727):

- `BLANK WHEN ZERO` counts for numbers without `S` and numeric-edited items (HRLHLHPDF506), `JUSTIFIED` for alphanumeric and alphabetic ones (HRLHLHPDF50G). `BLANK SCREEN` clears the screen once, before anything is shown, wherever the clause is, also as a word in the item of `CONTROL` (HRLHLHPDF505, HRLHLHPDF509).
- While the cursor is in a field, `BLANK WHEN ZERO` does nothing, and the zero is shown (HRLHLHPDF506).
- Refused by default at a group: `BELL`, `ERASE` and `BLANK LINE` (`USC051`), and `SIGN` (`USC052`). Their pages allow them only for elementary items, against HRLHLHPDF501. `unguaranteed` carries the first three out once, when the group is displayed, and leaves `SIGN` out.

And these are not done yet: `SIZE` in `ACCEPT` and in the `SCREEN SECTION`; `PROTECT`, `GRID`, `LEFTLINE`, `OVERLINE`, `TAB` and
`ECHO` in the item of `CONTROL`; `OCCURS` and `GLOBAL` in the `SCREEN SECTION`;
`SECURE` with `USING` or `FROM`; a number with a sign, unless it is `SEPARATE`; options after a screen item in a
statement; screens of the program around a nested one.

The window syntax of ACUCOBOL-GT, which Micro Focus has with the directive `PREPROCESS"window1"` (the book
"ACUCOBOL-GT window syntax" of Visual COBOL 11.0, BKUIUIWNSY, and uiwnsy of Server Express 4.0 SP2), is parsed:
`DISPLAY WINDOW`, `DISPLAY LINE` and `DISPLAY BOX` with their phrases in any order, `CLOSE WINDOW` and `BEFORE TIME`
in `ACCEPT` (BKUIUIWNSY01IMG to 03IMG, BKUIUIWNSYS003F001 to F003). The directive reserves BOX, BOXED, CENTERED,
POP-UP, SCROLL, SHADOW, WINDOW and WRAP, and COLOR with COLOR given to the preprocessor before `ENDP`
(BKUIUIWNSYS002, 004); of the directives for the preprocessor COLOR and NOERRQ are taken, and AUTOCLOSE is refused as not done yet: its page tells that `EXIT PROGRAM` then ends the window subsystem, which the next window statement starts again, showing the background screen and its contents again (BKUIUIWNSYS004), which Cobaltite does not do.
Only Micro Focus has the syntax, so `FLAG` of another dialect reports `DISPLAY WINDOW`, `LINE` and `BOX`: the pages have no icons.

These are executed (BKUIUIWNSYS003F001 to F003, uiwnsy):

- `DISPLAY WINDOW` with `LINE`, `COLUMN`, `SIZE`, `LINES`, `ERASE`, `REVERSED` and `POP-UP AREA`. A place which is
  not given, zero or off the screen is the top line or the first column; a size which is not given or zero goes to the
  edge of the screen. `REVERSED` exchanges the colours of the window and implies `ERASE`. The item of `POP-UP AREA`
  gets "system information": here the number of the window in 10 digits. `TITLE` does nothing without `BOXED`, and
  `NO SCROLL` and `NO WRAP` are documentary.
- The colours of `DISPLAY WINDOW` are those of the window: `ERASE` clears it with them, and its `ACCEPT` and
  `DISPLAY` take them where they give none, and so the intensity of `HIGHLIGHT` or `LOWLIGHT`. A window takes what
  it does not give from the current window. The pages of Micro Focus have the phrases but are silent on what they do,
  so this follows the Reference Manual of ACUCOBOL-GT 8.1.3 (pp. 6-148, 6-149; test
  `window_colours_are_the_defaults_in_the_window_acu_6_148_6_149`).
  - `FOREGROUND-COLOR` and `BACKGROUND-COLOR` are 0 to 7 (BKUIUIWNSYS003F003).
  - A window which gives no colours, in none which does, leaves the colours which are there, as the screen does.
- `REVERSED` exchanges the colours of every `ACCEPT` and `DISPLAY` in the window, those which the statement gives
  too, as it "affects every ACCEPT and DISPLAY statement in the new window" (BKUIUIWNSYS003F003, uiwnsy; p. 6-148;
  test `reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003`).
- `WITH COLOR`, with COLOR given to the preprocessor, by the table of BKUIUIWNSYS003F003 (test
  `window_with_color_bkuiuiwnsys003f003`):
  - the foreground black 1 to white 8, the background black 32 to brown 224, low intensity 2048, high intensity 4096;
  - 0 for "the default system attribute": white for the foreground, black for the background, as "The default
    run-time system attribute is white foreground on black background, unless defined otherwise in the terminfo
    database" (uidatt of Server Express 4.0 SP2; there is no terminfo database here). This page of Micro Focus wins
    over the ACUCOBOL-GT manual, where a colour not given is that of the current window (p. 6-26, rule 3);
  - with `FOREGROUND-COLOR` or `BACKGROUND-COLOR` its colours are ignored and its intensity is taken, as the page
    says.
- `CLOSE WINDOW`: what was under the window is shown again, and the window which was current when it was made is
  current again. An item which no open window put there is an error, as the page gives "undefined results" then.
- `ACCEPT` and `DISPLAY` with a position in the current window count from its corner and keep to it, as it is "a
  virtual terminal screen": text goes on at the next line of the window, and what has no room in it is left out.
  `DISPLAY SPACES UPON CRT` sets the window to spaces and leaves how it looks. `ACCEPT` and `DISPLAY` without a
  position for the console are not in the window.
- `BEFORE TIME`, in hundredths of a second: the `ACCEPT` ends if nothing is typed in time, and the first character
  stops the time. Only with a terminal.

These are refused, as the pages do not tell what happens:

- `DISPLAY LINE`, `DISPLAY BOX`, `BOXED` and `SHADOW`: which characters draw them ("the line-drawing set of the
  terminal", or "equivalent ASCII characters"). The manuals of ACUCOBOL-GT 8.1.3 leave them to the terminal and to
  settings of their own run-time system, DOS_BOX_CHARS and SHADOW-STYLE; search record:
  [evidence.md](../../evidence/micro-focus.md#acu-window-characters).
- In a window with `REVERSED`: `REVERSE-VIDEO`, as no page tells whether it exchanges the colours back; `HIGHLIGHT`,
  `LOWLIGHT` or a colour from 8 on, of the statement or of the window, as no page tells whether the intensity goes
  with the foreground when the colours are exchanged (BKUIUIWNSYS003F003; ACUCOBOL-GT 8.1.3, p. 6-148).
- In `WITH COLOR` (BKUIUIWNSYS003F003, uiwnsy): reverse video 1024 (whether it is `REVERSED`, which also erases the
  window), underline 8192 and blink 16384 (what they do to a window), and a white background, which the page gives
  as 25 where the other backgrounds go up by 32, and the manual of ACUCOBOL-GT 8.1.3 as 256 (p. 6-25). Values which
  are no sum of the table are errors.
- A window which goes past the edge of the screen: the page tells only that it "extends off the screen".
- In a window: `ACCEPT` or `DISPLAY` without a position (its items "do not appear in the windows"), `CURSOR` (whether
  it counts from the corner of the window), and a place below its last line (whether the window goes up, or the
  screen).
- After a window was made, clearing other than `DISPLAY SPACES UPON CRT`: `BLANK`, `ERASE`, `ALL X"01"`, `ALL X"02"`
  and `SPACE` at a place.
- `CLOSE WINDOW` of a window which is not the last open one: the page tells which window is then current, but not what
  is then shown of the windows made after it.
- `BEFORE TIME` with `ON EXCEPTION` or `CRT STATUS` (whether the end by the time is an exception, and which status it
  gives), with keys in a description of the input, and a key which is no character before the time is over.

Strict mode checks the limits of the window syntax when the source is read, if `PREPROCESS"window1"` holds at any
point of the directives (BKUIUIWNSYS004, uiwnsy; tests `micro_focus_window1_*_bkuiuiwnsys004` in
`crates/cobaltite-parser/tests/dialects.rs`):

- `DISPLAY WINDOW`, `DISPLAY BOX`, `DISPLAY LINE`, `CLOSE WINDOW` and `EXIT PROGRAM` each on a line by itself: no other
  statement, paragraph name or other text on any of its lines. It may go on over more lines, as the page speaks of
  literals continued in "any line which includes a windowing statement"; the period after it is no other text.
- No alphanumeric literal continued over the end of a line of these statements.
- Fixed format only: free and variable format are reported once, on their first word.
- Column 73 "must not be used", taken as written: any character but a space from column 73 on is reported, sequence
  numbers in the identification area too.
- No `COPY REPLACING` and no `REPLACE`, with preprocessing or without it.
- ANS85 "is implied" and must not be unset: `NOANS85`, or a directive which sets it such as `DIALECT"OSVS"`, is
  reported on the directive after which both it and the window syntax hold, or on the first word when the directives
  from outside the source set both.

## The screen of GnuCOBOL

With `--dialect GC`, `ACCEPT` and `DISPLAY` for the screen and the `SCREEN SECTION` are executed as cobc 3.2 does it with
curses and its default configuration. Nothing of this is from a manual: more than 400 small programs were compiled with cobc and executed
in a terminal of 25 lines and 80 columns, with keys typed into it. [tools/screens](../../../tools/screens/README.md) has them, the
driver and what was seen: what is on the screen and in which colours, the cursor and the bells after each group of keys,
and then the items, the `CRT STATUS` and the `CURSOR`. A test without a terminal executes the same programs and compares,
and each one either does the same or is refused: most do the same, and a few depend on settings of the environment
such as `COB_SCREEN_ESC`, which are not read. With `GC+IBM` and `GC+MF` it is refused, as cobc shows other things with
`-std=ibm` and `-std=mf`. Compiled programs execute it as well.

- Ctrl+Home, Ctrl+End and Ctrl+T at a terminal ring the bell and only start the time of `TIMEOUT` again, as in cobc 3.2 (cases `w01a` to `w02c`, `timeout-keys.out`). Insert is the key of insert mode on every system.

Supported:

- `DISPLAY` at `AT`, `LINE` and `COLUMN`, with `HIGHLIGHT`, `LOWLIGHT`, `REVERSE-VIDEO`, `UNDERLINE`, `BLINK`, `BELL`, `ERASE EOL`
  and `EOS`, `BLANK LINE` and `SCREEN`, and colours. Several operands go one behind the other.
- `ACCEPT` of an item at a place, alphanumeric, alphanumeric edited, or zoned and numeric edited, with `UPDATE`, `PROMPT`,
  `SECURE`, `NO ECHO`, `AUTO`, `REQUIRED`, `FULL`, `TAB`, `SIZE` with a literal, `TIMEOUT`, `ON EXCEPTION`.
- `SCREEN SECTION` with `USING`, `FROM`, `TO` and `VALUE`, `LINE` and `COLUMN` with `PLUS`, the same options, groups,
  and the keys which go from field to field: Tab, BackTab, Up, Down, Home and End.
- `CRT STATUS` with 4 digits, as a number or with 3 bytes, `CURSOR`, `ACCEPT FROM ESCAPE KEY`, the function keys F1 to F24,
  `CONSOLE IS CRT`, and `DISPLAY` and `ACCEPT` without a place while the screen is used.

What cobc does there, and we do too:

| Question | What it does |
| --- | --- |
| A line or column which is not on the screen | the place where the last one ended |
| `LINE` without `COLUMN`, or `COLUMN` without `LINE` | column 1, or line 1 |
| Line or column 0 | counted from where the last `DISPLAY`, or the last `ACCEPT`, ended: each has its own |
| `DISPLAY` without a place while the screen is used | at line 1, column 1; without `NO ADVANCING` the cursor goes to the next line |
| Colours 8 to 15, and larger ones | 8 to 15 are 0 to 7 with `HIGHLIGHT` for the foreground and `BLINK` for the background; larger ones are none |
| The colours of `ERASE` and `BLANK` | those of the statement; one `DISPLAY` does not take them from the one before |
| Spaces in a field of a screen which is accepted | shown as `_`, but those which were typed |
| Enter while a field is `REQUIRED` and empty, `FULL` and not full, or a number which is not valid | it rings, and the cursor stays |
| `CRT STATUS` | 0000; 1001 to 1012 for F1 to F12, and 1013 on with shift; 2007 and 2008 for Tab and BackTab where they end; 8000 if a screen has no field; 8001 after `TIMEOUT` |
| Numbers in a field of a screen | the digits, with the spaces left out, as an integer; when the cursor leaves the field it is shown again as stored |
| `BEFORE TIME` | the same as `TIMEOUT`, in seconds |
| `UPDATE` with `SIZE` for an unsigned integer | the field has `SIZE` places: the number as shown, cut or with spaces after it |
| `SECURE`, `NO ECHO`, `UPPER` and `LOWER` for an unsigned integer | `*` in every place, nothing shown, and no change |
| `BELL` | once for each entry which has it; in an accepted screen with one field, twice for that field |
| `BLANK` and `ERASE` in a screen which is accepted | `BLANK SCREEN` clears the screen; `BLANK LINE`, `ERASE EOL` and `ERASE EOS` do nothing |
| Backspace and Delete in a number | the rest moves to the left, and a 0 comes in at the end |
| Left at the start of the first field, Right at the end of the last | to the end of the last field, or to the start of the first |

The last seven rows were measured for the rows of GnuCOBOL in the inventory of [behaviour no manual settles](../../unspecified-behaviour.md) (cases `u01a` to `u28e`).

These are refused, each with the reason in the message:

- Things cobc does not take or crashes with: `ERASE` and `BLANK` as phrases of the `ACCEPT` statement (in the `SCREEN SECTION` they are in the table above), `PROMPT`, `UPPER` and `LOWER` in the `SCREEN
  SECTION`, options for an item of the `SCREEN SECTION` in `DISPLAY`, `ACCEPT` with options but without a place.
- Where cobc puts things elsewhere: an `ACCEPT` at a place which is not on the screen, a field which does not end on its line,
  `CURSOR` inside a field, `ACCEPT` or `DISPLAY` after `ON EXCEPTION` of an `ACCEPT`.
- Esc, as curses waits whether more comes after it and takes it together with the next key.
- What depends on more than was measured: pictures other than alphanumeric ones or with digits only in screens which are
  accepted, Backspace and Delete in numbers with spaces in them, inserting into numbers, a sign which is not typed first, Backspace,
  Delete and inserting after a space was typed into a field of a screen, `ZERO-FILL`, `RIGHT-JUSTIFY`, `GRID`, `SCROLL`,
  `CONTROL`, `OCCURS` and `SIZE` in the `SCREEN SECTION`, `NO UPDATE` and `NO ECHO` there, `BELL` in a
  screen which is accepted with no field or more than one, `BLANK WHEN ZERO` with `UPDATE`, `ACCEPT OMITTED`, `ACCEPT FROM CRT`, characters which are not printable ASCII, and the bytes of
  binary and packed numbers.

Without a terminal it needs the [keys](../../using/input/README.md#keys) in a description of the input, and then `TIMEOUT` is refused.
