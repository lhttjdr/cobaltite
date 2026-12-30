# The screen of Micro Focus: the keys of ACCEPT

What each key does while an `ACCEPT` on the screen is executed: where the cursor goes, what is in the field afterwards, and which keys are refused. Cases: [cases/screens.tsv](cases/screens.tsv). The end by the time is in [accept-time-out.md](accept-time-out.md).

## Purpose and limits

- Dialect MF, formats 4 and 5 of `ACCEPT` (HRLHLHPDF801, ED 7.0 en), with `run` and compiled. Java refuses the statement. Check, lint and graph say nothing about keys, as they are known only when the program runs.
- GnuCOBOL has fields and keys of its own (`screen/gnucobol.rs`, measured) and is not part of this page. Only the enum `Key` and the names in a description are shared, and they stay.
- Not part of this page yet: where fields stand, colours, `DISPLAY`, `CRT STATUS`, the user function keys (off until `X"AF"` switches them on), and what Backspace and Delete take from the buffers of Adis ([the screens in the compatibility tables](../docs/dialects/compatibility/screens.md)).
- No program can change the function of a key (`X"AF"` function 3), and ADISCTRL is not read: the default functions count.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-runtime/src/screen.rs` | `Field`: contents, cursor within the field, typing and erasing. `Form`: the fields of one `ACCEPT` and `Form::key`, the only place that answers what a key does |
| `crates/cobaltite-description/src/screens.rs` | `accept_on_screen`: makes the form, gives it the keys, rings, refuses, moves the contents to the items. `run` and compiled programs both execute it |
| `crates/cobaltite-ir/src/screens.rs` | The options of a field, from `WITH` and from the clauses of the Screen Section |
| `crates/cobaltite-console/src/lib.rs` | `key_of`: which key of a terminal is which `Key`, the same on UNIX and Windows. Home and End with Ctrl are no longer Home and End |
| `crates/cobaltite-rules/unspecified/screens.toml` | The points `USC053` and `USC054` |

## The keys and their functions

The function of a key is that of the default configuration: GUID-405EF5D3 (ED 7.0 en) prints the whole table for another configuration, which changes keys 5, 6 and 20 (its number for key 25 is a misprint, the name beside it is right), and the picture of "Map Adis Keys" in uiadcf (SE 4.0 SP2) shows the default. The words of the functions are those of BKCICIADISS043 (ED 7.0 en). They say the same in COBOL for UNIX 5.0, uikeyc (SE 4.0 SP2), VC 11.0 ja and Visual COBOL 12.0: no two versions differ in what a function does. The keystrokes differ between UNIX and Windows, see below.

| Key here | Adis key | Function | What it does |
| --- | --- | --- | --- |
| Enter | 2 | 0 | ends the `ACCEPT`, if the field may be left |
| Left | 3 | 3 | the character before; from the first one, the last character of the field before; at the first of all, refused |
| Right | 4 | 4 | the next character; from the last one, the first of the next field; at the last of all, refused |
| Up, Down | 5, 6 | 5, 6 | the nearest place in the same column on a line above or below which is in a field, the current one included; none: refused |
| Home | 7 | 7 | the first character of the first field, at once |
| Tab | 8 | 11 | the first character of the next field; in the last field its last character, and refused |
| BackTab | 9 | 12 | the first character of the field; from there, the first of the field before; at the first of all, refused |
| End | 10 | 10 | the first of these where the cursor is not yet: the last character of the line, the last of the field, the first of the last field |
| Backspace | 14 | 14 | as before; it never leaves the field |
| Delete | 17 | 17 | as before |
| ClearToEnd | 19 | 19 | clears from the cursor to the end of the line; the cursor stays |
| ClearField | 20 | 20 | clears the line; the cursor goes to its start |
| Insert | 23 | 58 | changes between typing over and inserting; it does nothing in numbers |
| Undo | 25 | 25 | the line is again as it was when the cursor last came into it |
| Esc, F1 to F12, PgUp, PgDn | user keys | none | end the `ACCEPT` if they are switched on, else refused |

"Line" is the part of a field on one line of the screen. A field which fits on one line is one line.

The keystrokes differ by system, in uiadis (SE 4.0 SP2, UNIX) and BKCICIADISS042 (ED 7.0 en, Windows); the System Reference of COBOL for UNIX 5.0 has both side by side. The arrows, Home, End, Tab, Backtab, Enter, Backspace, Del, Ctrl+A, Ctrl+X and Ctrl+Z are the same on both, and so they are here. These are not:

| Adis key | Windows | UNIX | Here |
| --- | --- | --- | --- |
| 0 Terminate `ACCEPT` | none | Ctrl+J, KEY_ENTER | Enter |
| 1 Terminate program | Ctrl+K | Ctrl+K | not yet |
| 9 Backtab, 10 End | Backtab, End | also Ctrl+L, Ctrl+O | not yet with Ctrl |
| 11, 12 Next, Previous field | none | Ctrl+N, Ctrl+P | not yet |
| 13 Change case | Ctrl+F | Ctrl+F | not yet |
| 15 Retype character | Ctrl+Y | Ctrl+R | not yet |
| 16 Insert character | Ctrl+O | Insert (KEY_IC), Ctrl+V | not yet; Insert is key 23 on both |
| 18 Restore character | Ctrl+R | Ctrl+U | not yet |
| 21, 22 Clear to end of screen, Clear screen | Ctrl+End, Ctrl+Home | Ctrl+D, Ctrl+E | not yet; the keys are passed over |
| 23 Set insert mode | Insert | Ctrl+T, KEY_IL | Insert |
| 24 Set Replace mode, 27 Move to mouse | none | none | none |
| 26 Start of field | none | Ctrl+W | not yet |

"Not yet": these functions are more than places of the cursor, or need to know the system. A key which is not here is passed over without the bell. `{Insert}` in a description is key 23 on every system.

Function 26 is not that of Home, though BKCICIADISS043 calls it "Home": key 26 is "Start of field", and key 7 is mapped to function 7, "Move to start of screen".

## Data and states

**The cursor is on a character of the field, never outside.** `Field::cursor` tells which.

- After the last place of a text or number was typed and the cursor could not go on, it is on that last character (BKCICIADCFS023, VC 11.0 ja, "End of field effects"). That it was typed is kept (`position` is behind the end), but for Backspace alone, which then does not move first (function 14). Left goes to the character before the last one, and ClearToEnd takes the last one.
- In a numeric edited field with a decimal point the cursor is on the point while the digits before it are typed, and at the start if all of them are suppressed (uiadis, OC 4.1). The point is the character before the last decimal digit places, if it is the decimal point of the program. Without a point character, as in `9(3)V99`, it is on the first decimal digit.

**First character** of a field: that of a text, or the first digit which is not suppressed, or the decimal point if all before it are.

**Last character** of a field: that of a text, or the last digit. With `PROMPT` it is less, see below.

**Protected places** are insertion characters, the decimal point, signs and suppressed digits. Left and Right pass over them. Up and Down onto one go to the first digit to the right of it in the field, or else to its last digit (functions 5 and 6).

**What the field was** (for Undo): contents, digits, sign and whether something was typed. It is kept when the `ACCEPT` starts and after each key which brought the cursor into another field, or into another line of its field. A field which is left is first changed as when it is left (`JUSTIFIED`, `ZERO-FILL`).

**`PROMPT` is on** (HRLHLHPDF50N, ED 7.0 en) for a text field, not for a number, when none of its words takes it away:

| Field | On |
| --- | --- |
| Screen Section | always; not with `NO PROMPT` in the item of `CONTROL` |
| `ACCEPT` of an item | with the phrase, with or without a character; and with the directive `MS` (HRLHLHDMSO01U909, VC 11.0 ja) |
| `SECURE` | never |

The options of a field get a flag of their own for it (`has_prompt`), as `prompt` is only the character shown and is `None` where no character was given. It is made false by `Control::Prompt`, and asked only for a text without `is_secure`.

## Steps

`Form::key`, for each key:

1. The new place is found by the table of keys, from the place where the cursor is shown.
2. If it is in another field, the current one has to satisfy `REQUIRED` and `FULL`, as each key validates by default (BKCICIADISS040, GUID-405EF5D3, ED 7.0 en). If it does not, the key is refused and the cursor stays. A place in the same field is not asked: BackTab, Home and End within a field work while it is incomplete.
3. The field which is left is changed as when it is left, and the count for the buffers is set (`Buffers::entered`), as before.
4. The cursor goes there. What the field was is kept anew if field or line changed.

"Refused" is `Reaction::Refused` as before: nothing changes, and the bell rings. The one exception is Tab in the last field, which moves the cursor and is refused.

Enter:

- A refused Enter in a numeric edited field with `FULL` puts the cursor on the decimal point, or behind the last digit where the picture has none, so that more digits before it can be typed (HRLHLHPDF50D, ED 7.0 en).
- With `REQUIRED` it goes to the first character (HRLHLHPDF50O, ED 7.0 en).
- In a text with `FULL` it stays: HRLHLHPDF50D says only that the key is rejected.

Down, in full: from the place shown, go down by one line at a time in the same column. The first place which is in a field is taken, with the rule for protected places. It can be in the current field, if that has more lines. Fields in another column are passed over. Up is the same upwards.

## PROMPT, and what two pages leave open

HRLHLHPDF50N: with `PROMPT` on "you cannot move the cursor past the end of the field, which is marked by prompt characters. An attempt to do so moves the cursor to the next field". So a key never puts the cursor into the prompt characters behind the end. Typing still goes on through the field, and a place of `CURSOR` is taken as before.

The text is what is in the field without the spaces at its end; it has n characters in a field of z.

- **n = z, or n = 0: nothing is open.** The last character is that of the field, or its first place. Right in an empty field goes to the next field; in the last field it is refused.
- **0 < n < z: the end is open**, the point `USC053`. Function 10, 11 and 3 have "the last character of the field". Three readings:

| Reading | The last place for a key | End |
| --- | --- | --- |
| `behind-last` | the first prompt character, n | as in the table of keys |
| `on-last` | the last character of the text, n - 1 | as in the table of keys |
| `next-field` | n - 1 | goes to the next field, as an attempt to go past the end; in the last field it stays. This holds for n = 0 too |

Up and Down onto a place behind the last place go to the last place of that field. Functions 5 and 6 name the field, HRLHLHPDF50N forbids the place, and for a place which cannot be had the page takes the last one of the field.

After Undo no page tells where the cursor is, the point `USC054`: at the start (`start`), where it was (`stay`), or where it came into the line (`entry`). Function 20 names a place and function 19 says that it stays; function 25 says neither.

**How the readings are carried out.** The form keeps the state of the fields once for each pair of readings, three times three, all equal at the start. Each key is given to all of them.

1. After each key the contents, digits, signs, "typed" and buffers of all are compared, and whether the `ACCEPT` ended. The place of the cursor and the current field are not compared.
2. All equal: go on. What is shown, and the reaction, are those of `behind-last` with `start`.
3. Different: the reaction is `Unsettled`, with `USC053` if the states with `start` differ among each other, else `USC054`. `accept_on_screen` asks the policy. Refused: the run ends. Accepted: the warning is noted, the states with another value of this point are dropped, and the comparison is made again with those left.
4. At the end of the `ACCEPT`, also by the time: if a `CURSOR` item is to be set and the places differ, the same question is asked, before any item is changed.
5. If the states end in different fields, the place where the `ACCEPT` ended is open. That is kept in `OnScreen` as the point, twice: for `ACCEPT` with a zero in its place, until the next `ACCEPT`; and for what goes on at the cursor (`Corner::Cursor`, `print_on_screen`, `line_on_screen`), until a `DISPLAY` on the screen. Who takes such a place asks the policy first.

So a program stops only where its result depends on the open reading: `{End}{Enter}`, `{Undo}{Home}Z` and every key in an empty or a full field run.

A throwaway model of these rules gave one result for each row of a text that expects one, and two for each row that is refused.

## Decisions

- **Home goes to the first field at once.** The key table names key 7 "Home", and "in general" a key has the function of its name (BKCICIADISS045), which would be function 26. The two tables of mappings are exact and have 7.
- **The first and the last field are those in the order of the description**, not by their place: function 22 calls "the first unprotected character of the first field" the home position, and function 11 has the "last field" at the end of the order of Tab.
- **A line of a long field is a field of its own for the keys**, as "it is split into separate subfields" (uiadis, SE 4.0 SP2, General Data Entry). So the cursor after ClearField is at the start of the line. `REQUIRED`, `FULL`, Tab and BackTab are about the whole item.
- **Undo in a line brings back that line only** ("the current field (or line)"). Whether something was typed is then as it was when the cursor came into the line, unless another line has changed since.
- **Tab does not end an `ACCEPT` with `AUTO`.** HRLHLHPDF502 ends it when the last place is keyed; the "next field" key ends it only by an option which is off (BKCICIADCFS023, VC 11.0 ja, ACCEPT の終了).
- **Right from the last digit before the point goes to the first one behind it.** Insertion characters are "automatically skipped over as the cursor is moved backward and forward" (uiadis, OC 4.1).
- **All readings are run, and not one with a list of exceptions.** A list would refuse End or Down where nothing depends on it, or miss a key. Ruled out too: to refuse only at Enter, as the screen would show one reading as if it was certain.
- **`behind-last` and `start` are the choices of `unguaranteed`.** The first lets a text be continued after Left and Right; the second is the place which function 20 has.

## Refusals

| What | Where | Code | What to do |
| --- | --- | --- | --- |
| Contents or the `CURSOR` item depend on the place behind a text in a field with `PROMPT` | at the key which makes them differ, or at the end of the `ACCEPT` | `USC053` | go to the start with BackTab and type the field again, or `unguaranteed` |
| The same for a place taken from the end of such an `ACCEPT` | at the statement which takes it | `USC053` | give the statement a place |
| Contents or the `CURSOR` item depend on the place after Undo | as the first | `USC054` | press Home or BackTab after Undo, or `unguaranteed` |

The text begins as those of `USC031` to `USC035`:

- `USC053`: `not supported: a key after the cursor was moved to the end of a text in a field with PROMPT, as the pages (HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0) do not tell whether the cursor is then on the last character, behind it, or in the next field`
- `USC054`: `not supported: a key after Undo, as the pages (BKCICIADISS043 of Enterprise Developer 7.0, uikeyc of Server Express 4.0 SP2) do not tell where the cursor is then`

Their entries, scope `MF`, class `unknown`, one value each: `unspecified.screens.end-with-prompt` (`behind-last`) and `unspecified.screens.cursor-after-undo` (`start`). Both belong to `RUNNING`. Searched, for both: the pages of this design in each version named; the example of `PROMPT` in uiadis (SE 4.0 SP2), which has no result; the tutorial ciadtu of Reuze Developer; the search of docs.rocketsoftware.com and Yahoo! JAPAN in English and Japanese, which gave only these pages. Google, Bing and DuckDuckGo gave no answer that could be read.

Points of the screen could so far not be accepted while a program runs. `unsettled` in `screen/program.rs` says so in its comment and refuses an accepted value; for these two the caller takes `Decision::Accept` before it, and notes the warning (`unspecified::note`).

## What changes for programs which run

Examples, with fields X(5) at the start of lines 1 and 2, and Enter at the end; "Screen" is the Screen Section:

| Keys | Old | New |
| --- | --- | --- |
| `abc{Down}xy` | B `xy` | B `   xy` |
| `abc{Tab}de{BackTab}Z` | A `Zbc`, B `de` | A `abc`, B `Ze` |
| `abc{BackTab}Z`, one field | `abcZ` | `Zbc` |
| `abc{Tab}Z`, one field | `abcZ` | `abc Z` |
| `abc{Tab}de{Home}Z` | A `abc`, B `Ze` | A `Zbc`, B `de` |
| `ab{End}{End}Z` | A `ab  Z` | A `ab`, B `Z` |
| `abc{Tab}{BackTab}Z{Undo}` | A spaces | A `abc` |
| `ab{Right}c`, Screen | A `ab c` | A `ab`, B `c` |
| `ab{End}Z`, Screen | A `ab  Z` | `USC053` |
| `abc{Undo}Z`, over `vwxyz` | `Zwxyz` | `USC054` |
| `abcde{Left}Z`, one field | `abcdZ` | `abcZe` |
| `1{Enter}23`, ZZ9.99 with `FULL` | not accepted | `123.00` |


| Who | Before | Now |
| --- | --- | --- |
| `keys` in a description, or somebody at a terminal, with one of the keys above | the results in state `defect` | those of the table |
| the same behind a text with `PROMPT`, or after Undo, and then a character | one reading | `USC053`, `USC054` |
| `CURSOR` after typing into a number with a decimal point | the column behind the point | the column of the point |

The guide (`docs/using/screens.md`, en, zh, ja) tells it with the code: who is affected, these examples, both messages and what to do. The compatibility page of the screens has the lists of points and the sentence on Undo.

Tests which hold the old result: BackTab in `crates/cobaltite-interp/tests/screens.rs`, `typing`, and in `apps/cobaltite-cli/tests/compile/screens-accept-mf.toml` (`x{Tab}1{BackTab}z{Enter}` needs `{BackTab}` twice for the same result), and `undo_and_then_backspace_bkciciadiss043` in `crates/cobaltite-runtime/src/screen.rs`, whose Backspace after Undo is `USC054` now. The lists of points in `crates/cobaltite-rules/tests/unspecified_screens.rs` get two more.

## Known limits

- In a picture without a decimal point, as `ZZ9`, no page tells whether the cursor is on the last digit or behind it while places are free. Left goes to the last digit (SCR-139). Not decided yet.
- `X"AF"` with the function 3, or with section `"2"`, is refused: no key gets another function yet.
- Free format, for numbers over 32 characters, is not done.
