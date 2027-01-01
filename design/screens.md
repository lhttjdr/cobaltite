# The screen of Micro Focus: the keys of ACCEPT

What each key does while an `ACCEPT` on the screen is executed: where the cursor goes, what is in the field afterwards, and which keys are refused. Cases: [cases/screens.tsv](cases/screens.tsv). The end by the time is in [accept-time-out.md](accept-time-out.md).

## Purpose and limits

- Dialect MF, formats 4 and 5 of `ACCEPT` (HRLHLHPDF801, ED 7.0 en), with `run` and compiled. Java refuses the statement. Check, lint and graph say nothing about keys, as they are known only when the program runs.
- GnuCOBOL has fields and keys of its own (`screen/gnucobol.rs`, measured) and is not part of this page. It shares the enum `Key`, the names in a description, and `key_of`, which turns what a terminal sends into a `Key` and knows no dialect. The one change there, Ctrl+Home and Ctrl+End, is right for both: they are not Home and End. `key_of` gives `Key::Unused` for them, which Micro Focus passes over and for which GnuCOBOL rings the bell, as cobc 3.2 does (`tools/screens/gnucobol.out`, `w01a` to `w02c`).
- Not part of this page yet: where fields stand, colours, `DISPLAY`, `CRT STATUS`, the user function keys. They are off until `X"AF"` switches them on, which is right for DOS, Windows and OS/2; on UNIX they are on at first (uiadis, OC 4.1), which is not done yet. The page leaves out too what Backspace and Delete take from the buffers of Adis ([the screens in the compatibility tables](../docs/dialects/compatibility/screens.md)).
- No program can change the function of a key (`X"AF"` function 3), and ADISCTRL is not read: the default functions count.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-runtime/src/screen.rs` | `Field`: contents, cursor within the field, typing and erasing. `Form`: the fields of one `ACCEPT` and `Form::key`, the only place that answers what a key does |
| `crates/cobaltite-description/src/screens.rs` | `accept_on_screen`: makes the form, gives it the keys, rings, refuses, moves the contents to the items. `run` and compiled programs both execute it |
| `crates/cobaltite-ir/src/screens.rs` | The options of a field, from `WITH` and from the clauses of the Screen Section |
| `crates/cobaltite-console/src/lib.rs` | `key_of`: which key of a terminal is which `Key`, for all dialects and systems. Home and End with Ctrl give `Key::Unused` |
| `crates/cobaltite-rules/unspecified/screens.toml` | The points `USC053` and `USC054` |
| `crates/cobaltite-rules/src/unspecified.rs` | The default of a point, see "A point whose default goes on" |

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
| End | 10 | 10 | the first of these where the cursor is not yet: the last character of the line, the last of the field, the first of the last field. With `PROMPT` see below |
| Backspace | 14 | 14 | as before; it never leaves the field |
| Delete | 17 | 17 | as before |
| ClearToEnd | 19 | 19 | clears from the cursor to the end of the line; the cursor stays |
| ClearField | 20 | 20 | clears the line; the cursor goes to its start |
| Insert, and Ctrl+T at a terminal of UNIX | 23 | 58 | changes between typing over and inserting; it does nothing in numbers |
| Undo | 25 | 25 | the line is again as it was when the cursor last came into it |
| Esc, F1 to F12, PgUp, PgDn | user keys | none | end the `ACCEPT` if they are switched on, else refused |

"Line" is the part of a field on one line of the screen. A field which fits on one line is one line.

The keystrokes differ by system, in uiadis (SE 4.0 SP2, UNIX) and BKCICIADISS042 (ED 7.0 en, Windows); the System Reference of COBOL for UNIX 5.0 has both side by side. The arrows, Home, End, Tab, Backtab, Enter, Backspace, Del, Ctrl+A, Ctrl+X and Ctrl+Z are the same on both, and so they are here. These are not:

| Adis key | Windows | UNIX | Here |
| --- | --- | --- | --- |
| 0 Terminate `ACCEPT` | none | Ctrl+J, KEY_ENTER | none: it has no function by default |
| 1 Terminate program | Ctrl+K | Ctrl+K | not yet |
| 9 Backtab, 10 End | Backtab, End | also Ctrl+L, Ctrl+O | not yet with Ctrl |
| 11, 12 Next, Previous field | none | Ctrl+N, Ctrl+P | none: they have no function by default |
| 13 Change case | Ctrl+F | Ctrl+F | not yet |
| 15 Retype character | Ctrl+Y | Ctrl+R | not yet |
| 16 Insert character | Ctrl+O | Insert (KEY_IC), Ctrl+V | not yet: Insert at a terminal of UNIX is passed over |
| 18 Restore character | Ctrl+R | Ctrl+U | not yet |
| 21, 22 Clear to end of screen, Clear screen | Ctrl+End, Ctrl+Home | Ctrl+D, Ctrl+E | not yet; the keys are passed over |
| 23 Set insert mode | Insert | Ctrl+T, KEY_IL | the same: Insert on Windows, Ctrl+T on UNIX |
| 24 Set Replace mode, 27 Move to mouse | none | none | none |
| 26 Start of field | none | Ctrl+W | not yet |

"Not yet": these functions are more than places of the cursor, or need to know the system. A key which is not here is passed over without the bell, and does not start a time-out again.

- Keys 0, 11, 12 and 24 are mapped to 255, "Undefined", in both tables of mappings, so passing over what belongs to them is right and no gap.
- Insert and Ctrl+T have to stay two keys, as each means something else by dialect and system. `key_of` gives `Key::Insert` for the one and a new `Key::InsertMode` for Ctrl+T, on every system. One function in `crates/cobaltite-description/src/screens.rs` says what a key of a terminal is, with the dialect and whether the system is UNIX (`cfg!(unix)`, handed in, so that a test can ask for both):

| Key of a terminal | Micro Focus, UNIX | Micro Focus, Windows | GnuCOBOL |
| --- | --- | --- | --- |
| `Insert` | passed over | as it is | as it is |
| `InsertMode` | as it is | passed over | rings the bell, as in cobc 3.2 |
| `Unused`: Ctrl+Home, Ctrl+End | passed over | passed over | rings the bell, as in cobc 3.2 |
| any other | as it is | as it is | as it is |

- It is asked at each of the three places where a key comes from a terminal: `terminal_key`, `waited`, and `typed_for_gnucobol` with a time. Passed over means to wait again for what is left of the time, counted from the start of the wait, also with `BEFORE TIME`.
- For `Form::key` of Micro Focus `InsertMode` is `Insert`. In the forms of GnuCOBOL it and `Unused` ring the bell and do nothing else, and start the time of `TIMEOUT` again as each key does there (`tools/screens/timeout-keys.out`). Where the time of `TIME-OUT` starts again it is a key which enters no character, `USC050`, as Insert is. A description has no name for it: `{Insert}` is there.
- `{Insert}` in a description is key 23 on every system, so that a description gives the same everywhere.

Function 26 is not that of Home, though BKCICIADISS043 calls it "Home": key 26 is "Start of field", and key 7 is mapped to function 7, "Move to start of screen".

## Data and states

**The cursor is on a character of the field, never outside.** `Field::cursor` tells which.

- After the last place of a text or number was typed and the cursor could not go on, it is on that last character (BKCICIADCFS023, VC 11.0 ja, "End of field effects"). That it was typed is kept (`position` is behind the end), but for Backspace alone, which then does not move first (function 14). Left goes to the character before the last one, and ClearToEnd takes the last one.
- In a numeric edited field with a decimal point the cursor is on the point while the digits before it are typed, and at the start if all of them are suppressed (uiadis, OC 4.1). The point is the character before the last decimal digit places, if it is the decimal point of the program. Without a point character, as in `9(3)V99`, it is on the first decimal digit. In `ZZ9` the place of the point is behind the last digit (HRLHLHPDF50D): the cursor is shown on the last digit, and while places are free Left goes to the last digit, as it does from a point. Once all places are filled the cursor is on the last digit, and Left goes to the one before.

**A place of `CURSOR` in a number** which is on a suppressed digit or an inserted character is at "the first available character to the right" (BKCICIADISS018, VC 11.0 ja). That is the first digit there which is not suppressed: in `ZZ9.99` with 12.34 the decimal point is an inserted character, and the place is the digit behind it. While all digits before the point are suppressed, the point is a place itself: the examples of uiadis (OC 4.1) show the cursor on it, and a digit typed there comes before it. So in `ZZZ.99` with zero it is the first available character, for `CURSOR` as for an `ACCEPT` without it, and for Up and Down. With nothing to the right it is the next field. A picture without a point character, as `ZZZV99` with zero, has this place on its first decimal digit, so a digit typed there comes before the decimals too, as at the start of the `ACCEPT`.

**First character** of a field: that of a text, or the first digit which is not suppressed, or the decimal point if all before it are.

**Last character** of a field: that of a text, or the last digit. With `PROMPT` see below.

**Protected places** are insertion characters, the decimal point, signs and suppressed digits. Left and Right pass over them. Up and Down onto one go to the first digit to the right of it in the field, or else to its last digit (functions 5 and 6); while all digits before the decimal point are suppressed the point counts as `CURSOR` has it above.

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

A character typed into the last place goes on to the first character of the next field if the field has `skips`, as before: each field of a group but the last one, and a field with `AUTO`, with which the last one ends the `ACCEPT`. Else the cursor is on the last character.

## PROMPT: the end of what was typed

HRLHLHPDF50N: with `PROMPT` on "you cannot move the cursor past the end of the field, which is marked by prompt characters. An attempt to do so moves the cursor to the next field". The field has z places, and what was typed or was there has n characters: up to its last character which is no space, or up to the last place typed into, if that is further. So a space typed at the end counts: the prompt is for places "into which you have not yet entered data" (uiadcf, SE 4.0 SP2, option 3). A key which takes characters away (Backspace, Delete, the clears) sets n back to the last character which is no space, Undo to what it was. What is shown stays as it is: prompt characters for all spaces at the end.

**The last place for a key is the first prompt character, n**; in a full field its last character. Typing and an empty field put the cursor there too. A place of `CURSOR` in a text is taken as it is, also behind n.

| Key | In a field which is partly filled, 0 < n < z | Empty, n = 0 |
| --- | --- | --- |
| Right | up to n; from n, or from a place behind it, to the next field, in the last field refused | to the next field |
| End | to n, or to the end of the line if n is on a later line; at n it stays, as the cursor is behind the last character and not on it | there is no last character: to the start of the last field |
| Tab in the last field | to n, and refused | to its start, and refused |
| Left from the field behind | to n | to the start |
| Up, Down onto a place of another field behind n | to n of that field, which functions 5 and 6 name | to its start |
| Up, Down onto a place of the same field behind n | that line is passed over, and the search goes on; with nothing further on it is refused | the same |

The end is that of the item, not of each line, in a field of several lines: only the spaces at the end of the item are shown as prompt characters.

## After Undo

The cursor goes to the place where it came into the field or line, as the page has "its state when the cursor last moved into it". Mostly that is the start; it is another one after Left, Up, Down or `CURSOR`.

## A point whose default goes on

No page tells the place n, nor that of Undo, in so many words. They are the points `USC053` and `USC054`. By default both are taken, and the run warns once for each point after what the program wrote. Only who chooses `refuse` has the run end there.

1. A point can have a `default` in its file, here `default = "unguaranteed"`. `Policy::level_of` takes it where neither the command line nor the project says anything: a `default = "refuse"` of the project comes before it. It is allowed only for a point with a choice, and the reader of the file checks that. Every other point keeps `refuse`. The record area after a failed `READ` needs the same.
2. What carries levels to run time does not lose a chosen `refuse`: `Levels::of` in `screen/program.rs` keeps the levels which are not the default of the point; `sql_levels` in `cobaltite-ir` leaves a level out only if it is `refuse` and the point has no other default, as Java reads a missing one as `refuse`. Both points belong to `RUNNING`.
3. `Form` has `doubt`, a point or none. It is set when End or Tab left the cursor at n, or Left, Right, Up or Down moved it there, in a partly filled field; when Up or Down passed over a line of the same field, partly filled or empty, also if the search then ends refused, but not if it is refused with the cursor at n already (at the start, n = 0, in an empty field), as every reading has it there; and by Undo, unless the cursor was at the start of the field or line and came in there.
4. The next key uses the place, but for Home, Enter and a function key. Home never does, as it goes to the first field from anywhere (function 7), so what `CURSOR` gets at the end does not depend on the place either. Enter and a function key use it if there is a `CURSOR` item. The end by the time counts as Enter. Then `accept_on_screen` asks `decide` before the key is carried out: accepted, the notice is noted (`unspecified::note`) and the key goes on; refused, the run ends with the text, and no item has been changed. Then `doubt` is empty again. A key which does not use the place and leaves the cursor there, as Home where `FULL` keeps the cursor in the field, leaves `doubt` as it is.
5. `run` and compiled programs print the notices after what the program wrote, one line for each point with how often it was reached; `run --json` has them in `unspecified`. `Doubt::decided` in `screen.rs` decides these two; `unsettled` in `screen/program.rs` is for the points which nothing can accept.

| | `USC053` | `USC054` |
| --- | --- | --- |
| Name | `unspecified.screens.end-with-prompt` | `unspecified.screens.cursor-after-undo` |
| What | the last place to which a key moves the cursor in a field with PROMPT which is partly filled | where the cursor is after Undo |
| Value | `behind-last` | `where-it-came-in` |
| Why | the first prompt character marks the end of the field, and typing puts the cursor there | the page has the state when the cursor last moved into the field |
| Text at `refuse` | `not supported: a key from the end of a partly filled field with PROMPT, as the pages (HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0) do not tell whether the cursor is on its last character or behind it` | `not supported: a key after Undo, as the pages (BKCICIADISS043 of Enterprise Developer 7.0, uikeyc of Server Express 4.0 SP2) do not tell where the cursor is then` |

Searched for both: BKCICIADISS042 to BKCICIADISS046, HRLHLHPDF50N, uiadis, uikeyc and uiadcf in the versions named above; the example of `PROMPT` in uiadis (SE 4.0 SP2), which has no result; the tutorial ciadtu of Reuze Developer; docs.rocketsoftware.com and Yahoo! JAPAN, in English and Japanese. Google, Bing and DuckDuckGo gave no answer that could be read. For the other reading of `USC053`: the Japanese page in NE 3.0, NE 4.0 and ED 2.1 has 終端まで, "up to the end"; VC 11.0 ja has 末尾を超えて, "past the end", as the English one.

## Decisions

- **Home goes to the first field at once.** The key table names key 7 "Home", and "in general" a key has the function of its name (BKCICIADISS045), which would be function 26. The two tables of mappings are exact and have 7.
- **The first and the last field are those in the order of the description**, not by their place: function 22 calls "the first unprotected character of the first field" the home position, and function 11 has the "last field" at the end of the order of Tab.
- **A line of a long field is a field of its own for End, Undo and the clears**, as "it is split into separate subfields" (uiadis, SE 4.0 SP2, General Data Entry). So the cursor after ClearField is at the start of the line. `REQUIRED`, `FULL`, Tab, BackTab and the end with `PROMPT` are about the whole item.
- **Undo in a line brings back that line only** ("the current field (or line)"). Whether something was typed is then as it was when the cursor came into the line, unless another line has changed since.
- **Tab does not end an `ACCEPT` with `AUTO`.** HRLHLHPDF502 ends it when the last place is keyed; the "next field" key ends it only by an option which is off (BKCICIADCFS023, VC 11.0 ja, ACCEPT の終了).
- **Right from the last digit before the point goes to the first one behind it.** Insertion characters are "automatically skipped over as the cursor is moved backward and forward" (uiadis, OC 4.1).
- **End stays behind the text of a partly filled field, also when it is pressed twice.** Read strictly, "in the order" would take End to the last field right after a text was typed, and the next character with it. The cursor is behind the last character then, not on it, so the step still holds. Tab and Right leave the field.
- **Neither point stops by default.** Left, Right to the end and typing on is usual editing and gives what it gave before.

## Refusals

| What | Where | Code | What to do |
| --- | --- | --- | --- |
| A key which uses the place behind a text, if `refuse` is chosen | at that key | `USC053` | take the `refuse` away, or go to the start with Home first |
| A key which uses the place after Undo, if `refuse` is chosen | at that key | `USC054` | the same |
| `HOST-NUMMOVE`: `FROM` or `USING` of a number of `USAGE DISPLAY` whose characters are no number ([moves which another statement makes](move-arithmetic.md#moves-which-another-statement-makes)) | `move_to_screen` of `ir/src/screens.rs`: at `DISPLAY`, and at `ACCEPT` with `ACCEPTREFRESH`, before the screen shows anything of it | none | correct the digits, or send the group around the item |

Of the keys nothing which ran before stops by default.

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
| `ab{End}Z`, Screen | A `ab  Z` | A `abZ`, and the warning `USC053` |
| `abc{Left}{Right}d`, Screen | A `abcd` | the same, and the warning `USC053` |
| `abc{Undo}Z`, over `vwxyz` | `Zwxyz` | the same, and the warning `USC054` |
| `123{Left}9`, ZZ9 | `129` | `193` |
| `abcde{Left}Z`, one field | `abcdZ` | `abcZe` |
| `1{Enter}23`, ZZ9.99 with `FULL` | not accepted | `123.00` |
| `ab{Enter}cde`, one field with `FULL` | not accepted | `abcde` |
| `abcde{ClearToEnd}`, one field | `abcde` | `abcd` |
| `{Right}{ClearToEnd}`, a field of three lines | all behind the cursor was cleared | the rest of the line |

| Who | Before | Now |
| --- | --- | --- |
| `keys` in a description, or somebody at a terminal, with one of the keys above | the results in state `defect` | those of the table |
| a text in a field with `PROMPT`, or Undo, and then another key | no word | one warning for each point after the run |
| Ctrl+Home and Ctrl+End at a terminal | as Home and End | Micro Focus: passed over; GnuCOBOL: the bell |
| Ctrl+T at a terminal, GnuCOBOL | passed over | the bell |
| Insert at a terminal of UNIX, Micro Focus | changes the mode of typing | passed over; Ctrl+T changes the mode |
| what `CURSOR` gets after digits were typed into a number up to its decimal point | the column behind the point | the column of the point |
| `CURSOR` on the decimal point of a number with a digit before it | what was typed came before the point | it comes behind it |

The guide ([docs/using/screens.md](../docs/using/screens.md#where-the-keys-go)) tells who is affected, these examples, both warnings, how to choose `refuse`, and the keys which are not there yet; [other-results.md](../docs/using/other-results.md) has a row for Micro Focus and one for GnuCOBOL.

## Known limits

- The keys marked "not yet" in the table of keystrokes.
- `X"AF"` with the function 3, or with section `"2"`, is refused: no key gets another function yet.
- Free format, for numbers over 32 characters, is not done.
