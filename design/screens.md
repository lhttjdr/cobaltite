# The screen of Micro Focus: fields, colours, keys and statements

What `ACCEPT` and `DISPLAY` on the screen of Micro Focus do: where the fields stand, what the cursor and CRT STATUS hold, what is shown and typed, the colours, and which programs stop. Cases: [cases/screens.tsv](cases/screens.tsv). The keys of `ACCEPT` are in [The keys and their functions](#the-keys-and-their-functions); the end by the time is in [accept-time-out.md](accept-time-out.md).

## Purpose and limits

- Dialect MF, formats 2 to 5 of `DISPLAY` and `ACCEPT` (HRLHLHPDF80D, HRLHLHPDF801, ED 7.0 en), with `run` and compiled programs. Java refuses every screen statement. Check, lint and graph know no screen values: `check --for` reports the refusals of lowering; the graph reads the screen items as uses ([graph-export](../docs/ai/graph-export/README.md)); keys are known only when the program runs.
- GnuCOBOL has fields and keys of its own (`screen/gnucobol.rs`, measured) and is not part of this page. It shares the enum `Key`, the names in a description, and `key_of`, which turns what a terminal sends into a `Key` and knows no dialect. The one change there, Ctrl+Home and Ctrl+End, is right for both: they are not Home and End. `key_of` gives `Key::Unused` for them, which Micro Focus passes over and for which GnuCOBOL rings the bell, as cobc 3.2 does (`tools/screens/gnucobol.out`, `w01a` to `w02c`). None of the Micro Focus rules of this page applies to GnuCOBOL.
- Not part of this page yet: the window syntax of ACUCOBOL-GT except the colours and defaults it gives to statements (its own pages, uiwnsy and BKUIUIWNSYS003F001 to F003; the rest of its design is not yet); the user function keys, off until `X"AF"` switches them on, which is right for DOS, Windows and OS/2; on UNIX they are on at first (uiadis, OC 4.1), which is not done yet; free format numbers longer than 32 characters; the split of a screen item longer than one line into subfields of uiadis (one `Field` spans the wrap today); what Backspace and Delete take from the buffers of Adis ([the screens in the compatibility tables](../docs/dialects/compatibility/screens.md)).
- No program can change the function of a key (`X"AF"` function 3), and ADISCTRL is not read: the default functions count.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-runtime/src/screen.rs` | `Field`: contents, cursor within the field, typing and erasing, prompt characters, alphabetic fields. `Screen`: cells with their colours, the default colours, writing, clearing, scrolling. `Form`: the fields of one `ACCEPT` and `Form::key`, the only place that answers what a key does |
| `crates/cobaltite-description/src/screens.rs` | `accept_on_screen`: where the fields stand, geometry points, `CURSOR`, the form, keys, rings, refuses, writes the items. `display_on_screen`: colours and their defaults, clearing, off-screen characters. `places`: the places of pieces, relative columns. `run` and compiled programs both execute it |
| `crates/cobaltite-runtime/src/screen/program.rs` | The types of the screen operations (`Showing`, `Form`, `Piece`, `FieldOptions`), the levels of points reached at run time (`Levels`), `unsettled` and `decided` |
| `crates/cobaltite-ir/src/screens.rs` | The options of a field, from `WITH` and from the clauses of the Screen Section; one screen item in `DISPLAY`; the refresh of `ACCEPTREFRESH` and `XOPEN`; `MODE IS BLOCK` with `MS` and `RM` |
| `crates/cobaltite-llvm/src/emit/screens.rs` | Copies `Showing`, `Form` and `FieldOptions` for compiled programs; new fields must be copied in `showing` and `piece` |
| `crates/cobaltite-semantics/src/uses.rs` | Graph reads of screen items, with the directive which refreshes before `ACCEPT` (`Settings::refreshes_before_accept`) |
| `crates/cobaltite-console/src/lib.rs` | `key_of`: which key of a terminal is which `Key`, for all dialects and systems. Home and End with Ctrl give `Key::Unused` |
| `crates/cobaltite-rules/rules/MF-run.toml` | The rule `run.screen-colours`: `whole-screen` before VC-4.0, `per-position` from VC-4.0 on |
| `crates/cobaltite-rules/directives/MF.toml` | `XOPEN` and `NOXOPEN`, which set the setting `xopen` |
| `crates/cobaltite-rules/unspecified/screens.toml` | The points of the screen: `USC003` to `USC060`, and the retired ones (`USC025`, `USC040`) |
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

In a fixed-format numeric edited field, `PROMPT` replaces the leading suppressed digit positions with the prompt character, and has no effect on a fixed-format nonedited number or on a numeric edited picture without zero-suppression positions (HRLHLHPDF50N, ED 7.0 en). The positions are found from the zero rendering of the picture: the leading digit slots of the picture before the decimal point which are spaces in it, up to the first slot which is not. `Field` keeps them in `prompt_places`; `shown` replaces those of them which are still spaces, from the left, with `options.prompt` (a space when no character was given: no visible change), and `left` is `shown`. They are suppressed digit positions, protected places: the cursor never stands on them and Left, Right, Up and Down pass over them. `ends_at_prompt` and `first_prompt` stay for a text only. See "PROMPT in numeric edited fields".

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

## Where fields stand: the screen edge, CURSOR and relative columns

The screen being drawn has `screen.columns()` columns and `screen.size()` cells. Its size is that of the terminal at run time, or 25 by 80 when `keys` is in the description of the input (`DESCRIBED_SIZE`, 25 lines of 80 from 1). `AT` and the relative columns below use the same `columns`. HRLHLHPDF508 (VC 9.0 ja) says in its general rules: "The value of identifier-1 or integer-1 is limited by the physical limit of the screen; for example, the limit for Windows is 132" (identifier-1 または integer-1 の値は、画面の物理的限界によって制限される。たとえば、Windows の制限は 132 である), and its syntax rules say the value is greater than 0 and less than 256 (ED 2.1 en, ED 2.3 ja, VC 9.0 ja). No page gives a limit for a terminal or says what is done with a value above it; the general rule of the same page settles any column position off the screen by a wrap to the next or previous line. So a `COLUMN` value within the syntax rules is taken as it is and wrapped by the width of the screen at run time: `COLUMN 133` on 80 columns is at line 2 column 53 (SCR-435), and no separate bound of 132 applies.

**Relative LINE and COLUMN** (HRLHLHPDF508, ED 2.1 en, ED 2.3 ja and VC 9.0 ja: 次（または前）の行, the next or previous line; HRLHLHPDF50I, the LINE clause). A SCREEN SECTION record starts where its `AT` phrase puts it: let `start` be that place on the screen; with `first_line = start / columns` and `first_column = start % columns` the record's relative line 1 and column 1 are screen line `first_line + 1` and screen column `first_column + 1` (for `AT 0205` on 80 columns: `first_line = 1`, `first_column = 4`). In `places` the line and column of a piece are relative to that start: a `LINE` step (`at_line`) and a `COLUMN` step (`at_column`) of the record, where an unsigned `COLUMN n` (`Step::To`) is the column n of the record, a signed `COLUMN + n` / `COLUMN - n` (`Step::By`) counts from the column behind the preceding item (`column - 1 + n`), and without a `COLUMN` step the piece stays at the column behind the preceding item, or column 1 when it has a `LINE` step. This is HRLHLHPDF508's "absolute column number within the screen record", the `AT` phrase positioning the screen record relative to the start of the display screen. The piece's absolute screen line is `first_line + at_line` and its absolute screen column (1-based) is `first_column + at_column`; a column position off the screen wraps in these absolute terms (HRLHLHPDF508: "If a COLUMN position that is specified is off the screen, wraparound is to the next (or previous) line"): while the absolute column is below 1, `columns` is added to it and the absolute line is one less; while it is above `columns`, `columns` is taken from it and the absolute line is one more. With `AT 0205` on 80 columns, `ABC` at relative line 1 column 1 lies on line 2 columns 5 to 7 and `COLUMN -5` after it gives relative column -2, absolute column 2, on screen on line 2 (SCR-430); relative column 77 after `ABC` is absolute column 81, off the screen, and wraps to line 3 column 1 (SCR-431). The place is `(absolute line - 1) * columns + absolute column - 1`, and the next relative column behind an item is `last % columns - first_column + 2` as today. Only a column wraps: a `LINE` step moves the line alone. An absolute line below 1 ends the run with `line {absolute line}, column {absolute column} is not on the screen`, both values absolute (SCR-348, SCR-432, SCR-433); the error text of today prints the relative values, which are the same only at `first_column = 0` (`line 1, column -2` for the program of SCR-430). A line past the bottom stays as today (the place is beyond the screen; fields follow the rules below and a text the point of the last cell). `AT` with a line out of range scrolls the screen up one line and a column out of range wraps by the line length (HRLHLHPDF80D, HRLHLHPDF801, BKCICIADISS021; `Screen::place`, unchanged).

**Fields of an `ACCEPT` behind the end of the screen** (HRLHLHPDF501, ED 2.1 en and VC 11.0 ja; uiadis, SE 4.0 SP2). The field pieces of `Form.fields.pieces` are in Data Division description order. Let `fit = min(length, max(0, size - at))` be the number of its characters which fit on the screen. `{name}` in the texts below is the name of the field's place as `self.item(&input.place).name` gives it in today's `has no room on the screen`: for Format 5 the item named in the ACCEPT (`X`, `B`, `T` for an element of a table, `G` for a group accepted as one field with `MODE IS BLOCK`, `MS` or `RM` by the IR); for an entry of the SCREEN SECTION the data-name of that entry (`S1`), or `(screen)` when it has none; it is not the USING target (`ACCEPT S` with `05 S1 ... USING A` names `S1`, and today's message for that entry says `S1 has no room on the screen`, or `(screen)` without the data-name). In `accept_on_screen`, `fields` and the parallel `inputs: Vec<&Input>` receive an entry together; when step 3 drops a field (ignored, or `fit` 0) it is pushed to neither, so `typing.fields` and `inputs` keep the same length and order and `inputs[typing.current]` is the field the cursor is in (USC059). The checks run in this order; the first refusal stops the run, and nothing of the `ACCEPT` has been drawn, no key read and no accepted item written before it:

1. **The last position** (point `USC058` below): if a field has `at < size` and `at + length >= size` (it uses the last cell of the screen, line 25 column 80 on 25 by 80). Refused: `not supported: ACCEPT of {name}, which uses the last position of the screen`. Accepted (`dropped`): the field goes on to step 3 as it is; a field which does not extend past the last cell is a field as today.
2. **No item within the screen** (point `USC055`): if no field has `at < size`. Refused: `not supported: ACCEPT with no item within the screen`. Accepted (`ends-at-once`): the `ACCEPT` ends at once without a key: no field is drawn and no item changed; with `CRT STATUS` the first byte is `9` (key 1 = 9, error) and the second is 0 (key 2 = 0, no items), written with `put_first(status, &[b'9', 0])`, so the third byte (key 3) is left as it was, as HRLHLHPDF205 calls it undefined; `set_failed(true)` runs `ON EXCEPTION`.
3. **Each field, in description order:**
   - a numeric or numeric edited input or update field (`Kind::Number`, or `Kind::Edited` with `is_numeric`) with `fit < length` is point `USC057`. Refused: `not supported: ACCEPT of {name}, a numeric field which extends past the end of the screen`. Accepted (`ignored`): the field is not a field of this `ACCEPT` (treated as FILLER: not drawn, not typed, its item unchanged); the fields after it which fit stay fields where they stand.
   - an alphanumeric field (`Kind::Text`, `Kind::RightText`, or `Kind::Edited` not numeric) with `fit < length` is point `USC056` (truncation at the first character off-screen, HRLHLHPDF501). Refused: `not supported: ACCEPT of {name}, which extends past the end of the screen`. Accepted (`unchanged`): the `Field` gets the first `fit` characters (`fit` 0: no field, skipped); at the end of the `ACCEPT` only those `fit` bytes are written back with `put_first`, and the bytes beyond keep what the item held. On a Screen Section entry the place (`input.place`) is the entry's own data item and `input.to` is the USING target; after `put_first` on the entry the `move_item` of the whole entry to its target follows as today, so the target gets the whole entry (the `fit` characters typed and, unchanged, what the entry held beyond them; SCR-436, SCR-437).
4. If after step 3 no field remains (all were ignored or had `fit` 0): step 2 again, with its refusal or its end at once and `CRT STATUS` 9 and 0.

A field which fits on the screen runs as before. `CRT STATUS` is written as today when the `ACCEPT` ends normally (Enter, Full, function key) and, when it ends at once in step 2 or step 4, as step 2 says: key 1 `9`, key 2 `0`, key 3 left as it was. `CURSOR` is written only when the `ACCEPT` ends normally, from the cursor's place as today; an `ACCEPT` which ends at once leaves `CURSOR` as it was and writes no field. The refresh of `ACCEPTREFRESH` or `XOPEN` (`refresh`, IR) and the `AT` phrase (`Corner`, through `Screen::place`) happen before the `ACCEPT` operation, in the order of the general rules of HRLHLHPDF801 (AT, BLANK, refresh, BELL, ACCEPT, 2.1 en). A compiled program executes the same `accept_on_screen`.

**CURSOR in no field** (HRLHLHPDF205, ED 2.1 en, 2.3 ja and VC 11.0 ja; the Language Reference wins over the book of Adis, which says the first field). For CURSOR IS, a valid place that does not correspond to an input field goes to the next input field in the order of their descriptions in the Data Division, else to the first such field. `Form.fields` is in that order for both formats: the record order of the Screen Section (Format 4) and the order of `fields_of` and the group's fields with the gaps of FILLER (Format 5). `Form::cursor_to(&mut self, place: usize)` replaces the old refusal (`USC040`, retired) and is called where `typing.go_to(place)` is called today:

- place in a field: `go_to(place)` as today makes that field the current one; if afterwards `cursor() < place` (the place is on a protected character with no digit to its right, so the cursor stayed on the last digit before it), the cursor goes to the next field in description order — `Form.fields[self.current + 1]`, else `Form.fields[0]` — at its first character, with `kept.entered` and `keep` set as `go_to` sets them. Today's code instead goes to the field with the smallest `at` above `place`, else the smallest `at` (screen-position order); that is replaced, and it differs where the description order differs from the screen position (SCR-438, SCR-439).
- place in no field: the first field in `Form.fields` whose `at > place`, else `Form.fields[0]`, at its first character.

A CURSOR value which is no valid place (zero, non-digits, past the screen, a column out of range) is ignored as today, and the cursor goes to the first field. `CURSOR` is written at the end of the `ACCEPT` from the cursor's place as today, and not by an `ACCEPT` which ends at once (above).

## Alphabetic fields

A field whose picture has category `Alphabetic` (`PIC A`) takes only `A` to `Z`, `a` to `z` and space (BKCICIADISS003, VC 11.0 ja; uiadis, SE 4.0 SP2). `FieldOptions` gets `is_alphabetic: bool` (`#[serde(default)]`), set by the IR for each field of an `ACCEPT` from the semantic item of its place (`Category::Alphabetic`, elementary only; a group accepted as one field is not alphabetic, and Format 5 split fields and Screen Section fields get it each from their own item). The emitter copies `FieldOptions` whole.

One predicate answers what a character is: `Field::takes_alphabetic(&self, c)`: the character after the fold of `UPPER` or `LOWER` (`to_ascii_uppercase` or `to_ascii_lowercase`), taken iff it is an ASCII letter (A to Z, a to z) or a space. `Field::type_text` asks it (a character not taken returns false, as any rejected character). In `accept_on_screen`, before a `Key::Character(c)` is given to `Form::key`, when the current field is alphabetic (`typing.fields[typing.current].options.is_alphabetic`) and the character is not taken, the point `USC059` is asked, with `c` the character typed and `{name}` the name of the current field's place, `self.item(&inputs[typing.current].place).name` (the parallel `inputs` of the paragraph "Where fields stand": `S1` or `(screen)` for an entry of the SCREEN SECTION, the item's name for Format 5; SCR-353, SCR-354):

- refused: `not supported: the character {c:?} in the alphabetic field {name}`; the run ends, the character is not taken and nothing of this `ACCEPT` is written to any item;
- accepted (`silent`): the warning is noted and the key is passed over: no character taken, cursor unchanged, no bell; the time of a time-out is not started again (the key is not given to `Form::key`).

So at the default policy a program with an alphabetic field stops at the first character which is not a letter or space, and runs without a word while only such characters are typed; at `unguaranteed` it takes what is allowed and warns. `WITH UPPER` on `abc` with `1a` gives `Abc` (was `1Ac`).

## The directives XOPEN and RM

**`XOPEN`** (HRLHLHPDF801, ED 2.1 en and 2.3 ja, general rules of formats 4 and 5: AT, BLANK, "If either ... ACCEPTREFRESH or XOPEN are specified, the current contents of screen items with the USING phrase are displayed", BELL, ACCEPT; HRCDRHCDIR7E, ED 10.0 ja: XOPEN without a value is XOPEN"4"; XOPEN"4" sets DBCS"3", XOPEN sets RTNCODE-SIZE"4"). `Settings` gets `xopen: bool`, false at first, and one question `Settings::refreshes_before_accept(&self) -> bool` = `accept_refresh || xopen`. Both the IR (`refresh`) and the graph (`uses.rs`, `screen`) ask it:

- `directives/MF.toml`: the forms of `XOPEN` without a value and with 3 or 4 set `setting = { "xopen" = true }`; `NOXOPEN` plain sets `setting = { "xopen" = false }`; other values are refused as today. The `rules` outcome of the forms moves to the directive set `XOPEN` in `directive-sets/MF.toml`, `sets = "RTNCODE-SIZE\"4\""`, which `Effect::Xopen(true)` applies after setting the flag; `NOXOPEN` leaves the return code as today. DBCS"3" by XOPEN"4" stays with `sets_dbcs`. `options/mf.rs` maps `("xopen", Bool)` to `Effect::Xopen`; `settings.rs` applies it; `knows_setting` and `dump.rs` name `xopen`; the hashes of `tests/options_dump` are written anew (`COBALTITE_WRITE_OPTIONS_DUMP=1`).
- `refresh` runs before the `ACCEPT` operation, as ACCEPTREFRESH does. With a screen item with FROM and TO it is refused as ACCEPTREFRESH is today, with `not supported: ACCEPTREFRESH or XOPEN for an item of the screen with FROM and TO, which its page does not name`; a program which ran with `$SET XOPEN` and such an item stops.
- the graph reads the USING items of an `ACCEPT` implicitly with XOPEN as with ACCEPTREFRESH (and only then; `NOXOPEN`, and no directive, do not).

**`RM`** (BKCICIADISS016, VC 11.0 ja; uiadis, "The MODE IS BLOCK Clause": with IBM-MS, MS"1", MS"2" or RM set, all DISPLAY and ACCEPT of group items are as with MODE IS BLOCK). The IR treats a group as one item (is_block) in `display_on_screen` and `accept_on_screen` when `settings.rm.is_some()` beside `settings.ms`. `RM` gives `Some(false)` and `RM"ANSI"` `Some(true)`; `NORM` gives `None`; `DIALECT"RM"` stays refused by `why_not_run`. MS, IBM-MS and PC1 already set `settings.ms` and keep their rules. A group shown or accepted as one item has one piece or one field of its whole length: with a FILLER between named items the whole group is shown (FILLER bytes included, `x-y` where it was `x y`) and typed into (the FILLER positions are typed too). Screen Section items are not changed (`shown_screen`, `typed_screen`). A group of a table, a REDEFINES or a LINKAGE item follows the same rule.

## Colours of the screen

Each cell has its own look (foreground, background, and the other attributes). `Screen.colours` holds the two default colours, used by `BLANK SCREEN` and for a line scrolled into view (`empty`); it is white on black, foreground 7 and background 0, at first (HRLHLHPDF50B, HRLHLHPDF503, ED 2.1 en). The release decides the rule (`run.screen-colours` in `MF-run.toml`: `whole-screen` before VC-4.0, `per-position` from VC-4.0 on):

- **ED/VC 4.0 and later (`per-position`)** (HRLHLHPDF80D, VC 4.0 ja, VC 9.0 ja, `qmo1742952236007` of VC 12.0 en): when displaying to the screen, any previous foreground or background colour at a particular screen position is inherited, unless the clauses FOREGROUND-COLOR and BACKGROUND-COLOR are given again or BLANK SCREEN is used; BLANK SCREEN clears the display and previous colours are no longer inherited.
- **Before VC-4.0 (`whole-screen`)** (HRLHLHPDF80D, ED 2.1 en, ED 2.3 ja, ED 3.0 ja and the Server Express line, `lhpdf80d.htm` of SE 4.0 SP2, SE 5.0 and SE 5.1 WP2): a FOREGROUND-COLOR or BACKGROUND-COLOR option of Format 3 becomes the default if and only if this display clears the entire screen: `WITH BLANK SCREEN`, or the literal is `SPACES` and the DISPLAY starts at line 1 column 1. Without a colour clause, a cell takes the default in force.
- The level does not decide it: level 19 is VC-4.0 and `MF:VC-3.0` old, `MF:SX-4.0-SP2` old, `MF` (the latest) new. Only the rule selects. `--dialect MF` uses the new rule.

`Showing` and `Form.fields` get `per_position: bool` (serde default false), set in the IR from `rules.run.screen_colours` and copied in `crates/cobaltite-llvm/src/emit/screens.rs`; `OnScreen` keeps it for the statement (`display_on_screen`, `accept_on_screen`). `paint` leaves a colour it is not given as `None` under `per-position`, so `Paint::over` keeps the cell's old colour (a window which gave colours uses its own for what the statement does not give, its page p. 6-148/6-149, unchanged; REVERSED as today). Under `whole-screen`, a colour not given is the default in force, `screen.colours()` of the view, as Screen Section items took it before. `clear` (ERASE, SPACES, BLANK LINE, and `What::ClearAll` of `ALL X"02"`) clears cells to `paint.over(cell.look)` under `per-position` and to `paint.over(empty.look)` under `whole-screen`; a clear never changes the defaults by itself.

**BLANK SCREEN** (Screen Section item through `clear_first`, Format 3 `WITH BLANK SCREEN` through `show_piece`; HRLHLHPDF505, 50B, 503 of ED 2.1 en and VC 11.0 ja, HRLHLHPDF501 Table 1). One function `apply_blank` does it:

1. Let the defaults in force be `(fg0, bg0) = screen.colours()`.
2. If the BLANK SCREEN gives no foreground and `fg0 != 7`, or no background and `bg0 != 0`: ask point `USC060`. Refused: `not supported: BLANK SCREEN without a colour after a default colour was set`, and nothing of the statement is shown. Accepted (`white-on-black`): each such colour returns to its initial default (7 for foreground, 0 for background).
3. The defaults become the colours given, else the defaults in force (with step 2's resets).
4. `Screen::clear_all(defaults)` sets `colours` to them and clears every cell to them (no inheritance), cursor 0. This is the "returns to its default foreground and background colours" of HRLHLHPDF505 and the "previous colour settings are no longer inherited" of HRLHLHPDF80D.

So a BLANK SCREEN with one colour sets that colour as default for its own clause and keeps the other default in force, in every edition (HRLHLHPDF50B, 503: each clause its own); a BLANK SCREEN without colour on a screen whose defaults are still white and black sets 7 and 0 (HRLHLHPDF505 with 50B, 503); after an earlier colour clause set a default, the point `USC060` decides. Under `whole-screen`, a Format 3 DISPLAY whose first operand is the literal `SPACES` with a colour clause and which starts at line 1 column 1 (resolved start 0) sets those colours as defaults, as HRLHLHPDF80D says; under `per-position` that sets no default (HRLHLHPDF80D from 4.0 on). A Format 3 `WITH BLANK SCREEN` and a colour sets the defaults in every edition. `ALL X"02"` clearing the screen sets no default in either rule.

**A Format 3 DISPLAY with both colour options ends the defaults.** HRLHLHPDF50B (ED 2.1 en) and HRLHLHPDF503 (VC 11.0 ja) say that the default colour set by a BLANK SCREEN clause stays the default foreground or background colour "until either another screen item with this combination of options is displayed (whether in the same DISPLAY statement or another), or a Format 3 DISPLAY statement with both options is executed" (503 ja: 上記の 2 つの句を含む書き方 3 の DISPLAY 文を実行すること). So before a Format 3 DISPLAY statement which gives both `FOREGROUND-COLOR` and `BACKGROUND-COLOR` is shown, the defaults in force become white on black again (7 and 0): `Showing` gets `format3: bool` (`#[serde(default)]`, copied in `crates/cobaltite-llvm/src/emit/screens.rs`), set by the IR for an operand which is not a screen item; `display_on_screen` asks whether any `Showing` of the statement has `format3` and a piece whose `colours` give both `foreground` and `background`, and if so calls `screen.reset_colours()` (a new method of `Screen`, which sets `colours` to `(7, 0)`; in a window that is the view's, as `clear_all` is) before any operand is shown. The statement's own rule then applies: under `whole-screen` a `SPACES` at 1,1 with both colours clears the screen and sets its colours as defaults; under `per-position` it sets none; a Format 3 `WITH BLANK SCREEN` and both colours sets them through `apply_blank`. So `DISPLAY 'a' AT 0101 WITH BLANK SCREEN FOREGROUND-COLOR 2`, `DISPLAY 'x' AT 0201 WITH FOREGROUND-COLOR 1 BACKGROUND-COLOR 2`, `DISPLAY 'b' AT 0301 WITH BLANK SCREEN` ends with every cell 7/0 on the third statement and no `USC060` (SCR-443), in every edition; and under `whole-screen` `DISPLAY SPACES AT 0101 WITH FOREGROUND-COLOR 1 BACKGROUND-COLOR 2` after an earlier default ends that default and sets 1/2 by HRLHLHPDF80D, so a following BLANK SCREEN without colour asks `USC060` (SCR-444).

In a window the same `paint` gives a window with colours its own where the statement gives none; `take_view` and `put_view` keep `window.marks` (`put_view` writes `window.marks = view.marks()` as today); a BLANK SCREEN after the window syntax is refused by `can_clear` (`USC038`) as today.

## PROMPT in numeric edited fields

In a fixed-format numeric edited field `PROMPT` replaces the leading suppressed digit positions with the prompt character; it has no effect on a fixed-format nonedited number (`Kind::Number`) or on a numeric edited picture without zero-suppression positions (HRLHLHPDF50N, ED 7.0 en). `Field` keeps those positions (`prompt_places`) from the zero rendering; `shown` replaces those which are still spaces, from the left, with `options.prompt`, else a space (`shown` and `left` are one function); `ends_at_prompt`, `first_prompt`, the end of a partly filled field and the two doubt points `USC053`, `USC054` remain for a text: in a number the prompt places are leading suppressed digits, protected places, which the cursor never enters and which Left, Right, Up and Down pass over. In a Screen Section item `PROMPT` is always on, and without a character the default prompt character is a space, so nothing shows. `SECURE` shows no prompt. At the end of the `ACCEPT` `options.prompt` is set to `None` before the last `draw`, so the prompt characters become spaces (HRLHLHPDF50N). With `WITH PROMPT "*"` on `ZZ9.99` with 0 the field shows `**0.00`, with 12.34 `*12.34`, with 123.45 `123.45`; `ZZZ9` with 0 shows `***0`; `9(3)` shows `000` and `99.99` zero shows `00.00`.

## A character at the last position and off the screen

The note of the book of Adis (uiadis, SE 4.0 SP2, "Single Field ACCEPT and DISPLAY Statements"): Adis does not display a character at the last position of the screen (line 25 column 80 on 25 lines), because some terminals scroll then; a character at a position off the screen makes Adis scroll the display so that it is visible; the last position cannot be used as part of an `ACCEPT`. The note is in no book of Enterprise Developer or Visual COBOL from 3.0 to 12.0. No page gives how many lines scroll for a multi-character operand which runs off the screen, and the manuals conflict: HRLHLHPDF501 truncates a screen item too large at the first character off the screen, HRLHLHPDF80D and HRLHLHPDF801 scroll an out-of-range line up one line and reduce an out-of-range column by the line length, uiadis scrolls a character off the screen into view. So the point `USC058` decides it (refused by default, today's behaviour at `unguaranteed`):

- **Display (Format 3, an operand which is not a screen item):** before a piece of `What::Text` with a text of length > 0 (after SIZE and figurative constants, after the check of control characters `USC039`) is written at `at`, if `at + text.len() >= screen.size()` (a character at the last cell or off the screen) the point is asked. Refused: `not supported: DISPLAY of a character at the last position of the screen or off it`; the statement is not shown and nothing is printed. Accepted (`dropped`): `Screen::write` clips at the end of the screen, without a scroll; the last cell is shown. A clearing piece (SPACES, ERASE, BLANK, `ALL X"01"`, `LOW-VALUE`, nothing) displays no character and does not ask. A screen item or group (Format 2) too large is truncated at the first character off the screen (HRLHLHPDF501, clipped as today) and does not ask. An `AT` whose line is off the screen scrolls the screen up one line and its column wraps by the line length, settled by HRLHLHPDF80D and HRLHLHPDF801, and does not ask.
- **Accept:** a field which uses the last cell (`at < size` and `at + length >= size`) is step 1 above: the point is asked before the truncation points `USC056`, `USC057`; refused `not supported: ACCEPT of {name}, which uses the last position of the screen`; accepted (`dropped`) it goes on to step 3, where a field which extends past the last cell asks `USC056` or `USC057`.

## Two screen items in DISPLAY

Format 2 of `DISPLAY` has one screen-name and Format 3 is for an operand which is not a screen-name; no page shows two screen items in one `DISPLAY` (HRLHLHPDF80D, 2.1 en). `display_on_screen` counts the operands which are screen items (`screen_item`); a second one is refused at lowering, after the operand is checked: `not supported: DISPLAY of more than one item of the SCREEN SECTION, as format 2 has one screen-name and no page tells what two do (HRLHLHPDF80D)`. `run`, `compile`, `java` and `check --for run,compile,java` report it; `check` without `--for`, `lint` and the graph report nothing of it. `DISPLAY S S` is refused too. One screen item beside other operands stays as today (`DISPLAY S "x"`): each operand is placed where it is placed, the screen item at its DESCRIPTION places and the other where the statement puts it (`behind` the end of the previous operand). `DISPLAY "a" "b"` with two literals is Format 3 and unchanged.

## A point whose default goes on

No page tells the place n, nor that of Undo, in so many words. They are the points `USC053` and `USC054`. By default both are taken, and the run warns once for each point after what the program wrote. Only who chooses `refuse` has the run end there.

1. A point can have a `default` in its file, here `default = "unguaranteed"`. `Policy::level_of` takes it where neither the command line nor the project says anything: a `default = "refuse"` of the project comes before it. It is allowed only for a point with a choice, and the reader of the file checks that. Every other point keeps `refuse`. The record area after a failed `READ` needs the same.
2. What carries levels to run time does not lose a chosen `refuse`: `Levels::of` in `screen/program.rs` keeps the levels which are not the default of the point; `sql_levels` in `cobaltite-ir` leaves a level out only if it is `refuse` and the point has no other default, as Java reads a missing one as `refuse`. Both points belong to `RUNNING`.
3. `Form` has `doubt`, a point or none. It is set when End or Tab left the cursor at n, or Left, Right, Up or Down moved it there, in a partly filled field; when Up or Down passed over a line of the same field, partly filled or empty, also if the search then ends refused, but not if it is refused with the cursor at n already (at the start, n = 0, in an empty field), as every reading has it there; and by Undo, unless the cursor was at the start of the field or line and came in there.
4. The next key uses the place, but for Home, Enter and a function key. Home never does, as it goes to the first field from anywhere (function 7), so what `CURSOR` gets at the end does not depend on the place either. Enter and a function key use it if there is a `CURSOR` item. The end by the time counts as Enter. Then `accept_on_screen` asks `decide` before the key is carried out: accepted, the notice is noted (`unspecified::note`) and the key goes on; refused, the run ends with the text, and no item has been changed. Then `doubt` is empty again. A key which does not use the place and leaves the cursor there, as Home where `FULL` keeps the cursor in the field, leaves `doubt` as it is.
5. `run` and compiled programs print the notices after what the program wrote, one line for each point with how often it was reached; `run --json` has them in `unspecified`. `Doubt::decided` in `screen.rs` (line 1315) decides these two; `unsettled` in `screen/program.rs` (line 51) is for the points which nothing can accept; a new function beside it in `screen/program.rs`, `pub fn decided<'r>(decision: Decision<'r>, place: &str) -> Result<&'r str, String>`, whose body is `decision.noted().map_err(|r| r.with(place))`, is for a point whose value a statement takes: `Decision::Accept` is noted (`decision.noted()` calls `unspecified::note`) and the value returned, `Decision::Refuse` gives `refusal.with(place)`.

| | `USC053` | `USC054` |
| --- | --- | --- |
| Name | `unspecified.screens.end-with-prompt` | `unspecified.screens.cursor-after-undo` |
| What | the last place to which a key moves the cursor in a field with PROMPT which is partly filled | where the cursor is after Undo |
| Value | `behind-last` | `where-it-came-in` |
| Why | the first prompt character marks the end of the field, and typing puts the cursor there | the page has the state when the cursor last moved into the field |
| Text at `refuse` | `not supported: a key from the end of a partly filled field with PROMPT, as the pages (HRLHLHPDF50N and BKCICIADISS043 of Enterprise Developer 7.0) do not tell whether the cursor is on its last character or behind it` | `not supported: a key after Undo, as the pages (BKCICIADISS043 of Enterprise Developer 7.0, uikeyc of Server Express 4.0 SP2) do not tell where the cursor is then` |

Searched for both: BKCICIADISS042 to BKCICIADISS046, HRLHLHPDF50N, uiadis, uikeyc and uiadcf in the versions named above; the example of `PROMPT` in uiadis (SE 4.0 SP2), which has no result; the tutorial ciadtu of Reuze Developer; docs.rocketsoftware.com and Yahoo! JAPAN, in English and Japanese. Google, Bing and DuckDuckGo gave no answer that could be read. For the other reading of `USC053`: the Japanese page in NE 3.0, NE 4.0 and ED 2.1 has 終端まで, "up to the end"; VC 11.0 ja has 末尾を超えて, "past the end", as the English one.

### The six points of the screen which are refused by default

The search of 2027-01-02 (the anchor mf-screen-open-points of docs/evidence/README.md) found no page for these: each is a point of class `unknown`, scope `MF`, refused by default at the default policy, with no measured value (no allowed source for MF: `--unspecified CODE=measured` refuses with "no source may be measured for MF"), and taken only with `unguaranteed`, which warns and names the recorded choice. All six belong to `RUNNING` in `crates/cobaltite-runtime/src/screen/program.rs`; the levels come with `Levels` of the statement as for `USC053`; the places in `crates/cobaltite-description/src/screens.rs` ask `decided(registry().decide(code, &levels.policy()), &place)` (the function `decided` of item 5 above, its `String` mapped to `Problem::Text`), with the `levels` of the statement (`self.on_screen().levels`, set at the start of `display_on_screen`/`accept_on_screen`, or `form.fields.levels`) or the `Levels` of `Form.fields` as for `Doubt::decided`.

| Code | Name | Value | Why | Asked when |
| --- | --- | --- | --- | --- |
| `USC055` | `unspecified.screens.no-items-within-screen` | `ends-at-once` | HRLHLHPDF205 Table 2 gives key 1 = 9 and key 2 = 0 "No items fall within the screen" and ON EXCEPTION for any key 1 other than 0, which reads as an ACCEPT that ends at once, no key read, its items unchanged | step 2 or 4 of an `ACCEPT` |
| `USC056` | `unspecified.screens.bytes-beyond-truncated-item` | `unchanged` | the characters which fit on the screen are taken and the positions beyond them keep what the item held; no page tells it | an alphanumeric field with `fit < length` |
| `USC057` | `unspecified.screens.numeric-beyond-screen` | `ignored` | uiadis: treated as if FILLER, not a field, ignored; the fields after it stay fields where they fit | a numeric or numeric edited field with `fit < length` |
| `USC058` | `unspecified.screens.off-screen-display` | `dropped` | today: the last position is shown, characters past the screen are dropped without a scroll, an out-of-range `AT` line scrolls one line | a Format 3 text at the last cell or off the screen, or an ACCEPT field using the last cell |
| `USC059` | `unspecified.screens.alphabetic-rejected-bell` | `silent` | the character is rejected and the cursor stays, without the bell; no page says whether the bell rings | a character which is not a letter or space typed into an alphabetic field |
| `USC060` | `unspecified.screens.blank-screen-default-colour` | `white-on-black` | a colour the BLANK SCREEN does not give returns to its initial default (7 or 0), as before; the pages read as keeping the default in force | a BLANK SCREEN without a colour clause for a colour whose default was set earlier |

The places and their texts are: `not supported: ACCEPT with no item within the screen` (`USC055`); `not supported: ACCEPT of {name}, which extends past the end of the screen` (`USC056`); `not supported: ACCEPT of {name}, a numeric field which extends past the end of the screen` (`USC057`); `not supported: DISPLAY of a character at the last position of the screen or off it` and `not supported: ACCEPT of {name}, which uses the last position of the screen` (`USC058`); `not supported: the character {c:?} in the alphabetic field {name}` (`USC059`); `not supported: BLANK SCREEN without a colour after a default colour was set` (`USC060`). The registry adds its text after the place, so the tests compare the place, the code, the `what`, the searched pages and the level line. Each of the six has its entry in `crates/cobaltite-rules/unspecified/screens.toml`, its rows in `docs/unspecified-behaviour.md` (three languages), `docs/unspecified-inventory.tsv`, and `crates/cobaltite-java/src/Unspecified.java` (written by `COBALTITE_WRITE_UNSPECIFIED=1`).

`USC040` (CURSOR in no field) is retired: every edition of HRLHLHPDF205 gives the order of the descriptions in the Data Division, which settles it. Its entry moves to `[retired]` in `crates/cobaltite-rules/unspecified/screens.toml` with the reason, its row goes from the inventory and the docs table, and a policy which names it is refused as a retired point (`code_of` in `crates/cobaltite-rules/src/unspecified.rs`). The two tests which pinned it (`crates/cobaltite-interp/tests/screens.rs` and `crates/cobaltite-interp/tests/unspecified_screens.rs`) and the list `POINTS` of `crates/cobaltite-rules/tests/unspecified_screens.rs` change with it; the six new points enter `POINTS` and `ACCEPTED` there.

## Decisions

- **Home goes to the first field at once.** The key table names key 7 "Home", and "in general" a key has the function of its name (BKCICIADISS045), which would be function 26. The two tables of mappings are exact and have 7.
- **The first and the last field are those in the order of the description**, not by their place: function 22 calls "the first unprotected character of the first field" the home position, and function 11 has the "last field" at the end of the order of Tab.
- **A line of a long field is a field of its own for End, Undo and the clears**, as "it is split into separate subfields" (uiadis, SE 4.0 SP2, General Data Entry). So the cursor after ClearField is at the start of the line. `REQUIRED`, `FULL`, Tab, BackTab and the end with `PROMPT` are about the whole item.
- **Undo in a line brings back that line only** ("the current field (or line)"). Whether something was typed is then as it was when the cursor came into the line, unless another line has changed since.
- **Tab does not end an `ACCEPT` with `AUTO`.** HRLHLHPDF502 ends it when the last place is keyed; the "next field" key ends it only by an option which is off (BKCICIADCFS023, VC 11.0 ja, ACCEPT の終了).
- **Right from the last digit before the point goes to the first one behind it.** Insertion characters are "automatically skipped over as the cursor is moved backward and forward" (uiadis, OC 4.1).
- **End stays behind the text of a partly filled field, also when it is pressed twice.** Read strictly, "in the order" would take End to the last field right after a text was typed, and the next character with it. The cursor is behind the last character then, not on it, so the step still holds. Tab and Right leave the field.
- **Neither point stops by default.** Left, Right to the end and typing on is usual editing and gives what it gave before.
- **Where the manuals differ by release, the later manual wins.** From ED/VC 4.0 on colours are inherited at each screen position and `SPACES` at 1,1 sets no default; before, the old rule of HRLHLHPDF80D holds (the difference is recorded in `docs/dialects/compatibility/screens.md` and the guide). Keyed by release, not level: level 19 is VC-4.0. With `WITH BLANK SCREEN` and a colour the default is set in every edition (50B, 503, 501 Table 1).
- **The last position and off-screen characters: one registered point.** One line per off-screen line and the Server Express note are not pages; the point `USC058` decides, and the settled scroll of an out-of-range `AT` line stands.
- **The manuals are silent on the six points: refused by default, taken only with `unguaranteed`.** No page is guessed; the recorded choice is the reading nearest the pages or today's behaviour, and the warning names it and says that no manual guarantees it.
- **Two screen items in one `DISPLAY` are refused at lowering.** Format 2 has one screen-name; no page shows two. A single screen item beside other operands stays as today.
- **CURSOR in no field goes by Data Division description order** (HRLHLHPDF205, every edition; the book of Adis says the first field and is overruled). `USC040` is retired. The fallback from a protected position of a number uses the same order (the field after the current one, else the first), not today's next field by screen position; that changes programs where the two orders differ (SCR-439).
- **A BLANK SCREEN without colour returns to white and black only while the defaults are still white and black** (HRLHLHPDF505 with 50B, 503, every edition); after an earlier default the point `USC060` decides, and a colour the BLANK SCREEN does give sets its own default.
- **A Format 3 DISPLAY with both colour options ends the defaults a BLANK SCREEN set.** HRLHLHPDF50B (ED 2.1 en) and 503 (VC 11.0 ja) say the default remains "until ... a Format 3 DISPLAY statement with both options is executed"; the defaults then become 7 and 0 and the statement sets defaults again only by its own rule (SCR-443, SCR-444).
- **The wrap of a column is in screen coordinates and `COLUMN` values above 132 wrap too.** HRLHLHPDF508 (ED 2.1, ED 2.3 ja, VC 9.0 ja) speaks of a column position off the screen and of a wrap to the next or previous line, and its `AT` phrase places the screen record on the screen, so the wrap tests the absolute screen column `first_column + at_column` (SCR-430, SCR-431, SCR-432). The 9.0 ja remark that the value is limited by the physical limit of the screen (132 on Windows) names no limit for a terminal and no action above it, while the syntax rules allow values below 256; Cobaltite takes such values and wraps them by the width of the screen at run time (SCR-435).
- **`{name}` in a refusal or a warning is the name of the field's place**, as today's `has no room on the screen` prints it: the named item for Format 5, the SCREEN SECTION entry's own data-name for a screen item (`(screen)` when it has none), never the USING target.
- **The split of a long item into subfields is not part of this page.** uiadis "General Data Entry" splits a field longer than a line into subfields with auto-skip; one `Field` spans the wrap today, and that is a finding of its own, outside this page.

## Refusals

| What | Where | Code | What to do |
| --- | --- | --- | --- |
| A key which uses the place behind a text, if `refuse` is chosen | at that key | `USC053` | take the `refuse` away, or go to the start with Home first |
| A key which uses the place after Undo, if `refuse` is chosen | at that key | `USC054` | the same |
| `HOST-NUMMOVE`: `FROM` or `USING` of a number of `USAGE DISPLAY` whose characters are no number ([moves which another statement makes](move-arithmetic.md#moves-which-another-statement-makes)) | `move_to_screen` of `ir/src/screens.rs`: at `DISPLAY`, and at `ACCEPT` with `ACCEPTREFRESH` or `XOPEN`, before the screen shows anything of it | none | correct the digits, or send the group around the item |
| An `ACCEPT` with no item within the screen, if `refuse` is chosen (the default) | at `ACCEPT` before any key, draw or item | `USC055` | `--unspecified USC055=unguaranteed` or `[unspecified]` in `cobaltite.toml`: it ends at once with CRT STATUS 9 and 0, ON EXCEPTION taken, with a warning |
| An alphanumeric field which extends past the end of the screen, if `refuse` is chosen (the default) | at `ACCEPT` before any key, draw or item | `USC056` | give the item or its position room on the screen, or `USC056=unguaranteed`: it is truncated and the warning says that the bytes beyond keep their value |
| A numeric or numeric edited field which extends past the end of the screen, if `refuse` is chosen (the default) | at `ACCEPT` before any key, draw or item | `USC057` | give it room on the screen, or `USC057=unguaranteed`: it is ignored as FILLER and the warning says so; if no field is left, `USC055` decides |
| A character at the last position of the screen or off it, if `refuse` is chosen (the default) | at `DISPLAY` before it is shown; at `ACCEPT` before any key or draw | `USC058` | keep the text one cell before the end (e.g. `AT 2579` for one character), or `USC058=unguaranteed`: the last cell is shown, the rest dropped, with a warning |
| A character which is not a letter or a space typed into an alphabetic field, if `refuse` is chosen (the default) | at that key, before it is taken | `USC059` | type only A to Z, a to z and space into a `PIC A` item, or `USC059=unguaranteed`: rejected without the bell, with a warning |
| A `BLANK SCREEN` without a colour for a colour whose default was set earlier, if `refuse` is chosen (the default) | at that `DISPLAY` before anything is shown | `USC060` | give the BLANK SCREEN both colours, or set the default to white and black again, or `USC060=unguaranteed`: the colour returns to white or black, with a warning |
| Two or more screen items in one `DISPLAY` | at lowering (`display_on_screen`); `run`, `compile`, `check --for` report it | none | one screen item per `DISPLAY`; show the other alone or as a literal |
| A screen item with FROM and TO while `ACCEPTREFRESH` or `XOPEN` is set | at lowering (`refresh`) | none | remove the directive, or use `USING` as the page names |
| A column whose wrap, or a relative `LINE`, goes above screen line 1 | at run time (`places`) | none | give a line below it |

Of the keys nothing which ran before stops by default, but these programs stop at the default policy which ran before: an `ACCEPT` of a field behind the end of the screen (`USC055`, `USC056`, `USC057`, `USC058`, formerly `has no room on the screen`); a `DISPLAY` of a character at the last position or off the screen (`USC058`); an alphabetic field which takes a character that is not a letter or space (`USC059`); a `BLANK SCREEN` without colour after an earlier default (`USC060`); two screen items in one `DISPLAY`; and `$SET XOPEN` with a FROM+TO screen item. Each has its row in the guide (`docs/using/screens.md`, `docs/using/other-results.md`) with old result, new result and the setting or edit which keeps the old result.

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
| `ACCEPT X(10) AT 2578` on 25 by 80 (it uses the last cell, line 25 column 80), default policy | stops before accepting: `X has no room on the screen` | stops with `USC058`; with `unguaranteed` it runs, stores 3 characters, warns `USC058` and `USC056`, bytes 4 to 10 unchanged |
| `ACCEPT ZZ9.99 AT 2578` on 25 by 80, default policy | stops: `has no room on the screen` | stops with `USC058` (the last cell); with `unguaranteed` the last position is taken (`USC058`), the numeric field is ignored (`USC057`), no field remains, so `USC055` ends the ACCEPT at once: no field drawn, no key read, CRT STATUS 9 and 0, ON EXCEPTION taken, item unchanged, warnings `USC058`, `USC057` and `USC055` |
| `ACCEPT A X(2) AT 0101` beside `B X(5) AT 2601` on 25 by 80, default policy | stops: `B has no room on the screen` | stops with `USC056`; with `USC056=unguaranteed` B is skipped, its item unchanged, warns |
| Screen Section entry `S1 LINE 25 COL 78 PIC X(5) USING A` (A `abcde`, `DISPLAY S` first), default policy | stops: `S1 has no room on the screen` | stops with `USC058`; with `unguaranteed` the field is truncated to 3 characters and the whole entry `S1` (`xyzde`) is moved to A, warnings `USC058` and `USC056` |
| `$SET RM`, `ACCEPT G AT 2578` of a group (A X(5), FILLER, B X(4)), default policy | stops: `A has no room on the screen` (the split fields) | one field G: stops with `USC058` naming `G`; with `unguaranteed` 3 characters are typed and the rest of G is unchanged, warnings `USC058` and `USC056` |
| `ACCEPT A AT 2601` (no field within the screen), default policy | stops: `has no room on the screen` | stops with `USC055`; with `USC055=unguaranteed` ends at once, CRT STATUS 9 and 0, ON EXCEPTION, no key read, warns |
| `ACCEPT X AT 2579` with `X` X(2) (the last cell), default policy | runs | stops with `USC058`; with `USC058=unguaranteed` runs as before and warns |
| `DISPLAY "a" AT 2580 "b"` on 25 by 80, default policy | `a` at 25,80, `b` dropped | stops with `USC058`; with `USC058=unguaranteed` as before and warns |
| `DISPLAY SPACES AT 0101` or `ERASE EOL` at 2579 | clears as today | the same, no point (no character displayed) |
| `DISPLAY "c" AT 2601` | scrolls up one line, `c` at 25,1 | the same, no point |
| `CURSOR` at a valid place in no field (e.g. 0301 after the only field at 0201) | stops with `USC040` | the cursor goes to the next field in description order, else the first |
| `CURSOR` on the trailing CR of A (`PIC 9(3)CR` at line 3, described first) with B at line 1 second and D at line 4 third | the cursor goes to D, the next field by screen position (C `0402`, D `Zdd`) | the cursor goes to B, the next field in description order (C `0102`, B `Zbb`) |
| `COLUMN -5` after `ABC` at line 2 column 1 | stops: `line 2, column -2 is not on the screen` | `Z` at line 1 column 78 |
| `DISPLAY S AT 0205` with `LINE 1 COL 1 "ABC"`, then `COLUMN -5 "Z"` | stops: `line 1, column -2 is not on the screen` | `Z` at line 2 column 2 (absolute column 2 is on screen, no wrap) |
| `DISPLAY S AT 0105` with `LINE 1 COL 1 "ABC"`, then `COLUMN -20 "Z"` | stops: `line 1, column -17 is not on the screen` | stops: `line 0, column 67 is not on the screen` (absolute values after the wrap) |
| `PIC A(5)` with `a1b2` typed, default policy | takes the digits: `a1b2` | stops with `USC059`; with `USC059=unguaranteed` `ab` and warns |
| `PIC A(3)` `abc` WITH `UPPER`, `1a` typed | `1Ac` | stops with `USC059`; with `USC059=unguaranteed` `Abc` and warns |
| `$SET XOPEN`, Screen Section `USING A` with `A` = `abc` then `MOVE "xyz" TO A` before `ACCEPT S` | `abc` shown and kept | `xyz` shown and kept (the USING items are refreshed as with `ACCEPTREFRESH`) |
| `$SET XOPEN` with a FROM+TO screen item | ran | stops at lowering: `ACCEPTREFRESH or XOPEN for an item of the screen with FROM and TO` |
| `$SET RM` or `RM"ANSI"` on `DISPLAY G` / `ACCEPT G` with a FILLER between A and B | `x y` (two items) | `x-y` (one item, the FILLER bytes shown and typed) |
| ED/VC 4.0+ (default `MF`): `DISPLAY SPACES AT 0101 WITH BG 1 FG 6` then `DISPLAY "two" AT 0501 WITH ERASE EOL` | the text and erased rest are 7/0 | the text and erased rest inherit 6/1 |
| ED/VC 4.0+ (default `MF`): a screen item without colours at a position painted 6/1 | 7/0 | inherits 6/1 |
| VC-3.0 or Server Express line (old rule): `DISPLAY "AB" AT 0101 WITH FG 6` then `DISPLAY "C" AT 0101` | `C` 6/0 (cell inherited) | `C` 7/0 (no inheritance: the default in force) |
| `DISPLAY SPACES AT 0101 WITH BLANK SCREEN FOREGROUND-COLOR 2` (both editions) | foreground 7 in the defaults | foreground 2; a background clause alone keeps the foreground default |
| `DISPLAY ... WITH BLANK SCREEN` after an earlier BLANK SCREEN with a colour, default policy | runs, resets both colours to 7/0 | stops with `USC060`; with `USC060=unguaranteed` the ungiven colour returns to white or black and the given one is kept, with a warning |
| `DISPLAY "a" AT 0101 WITH BLANK SCREEN FG 2`, then `DISPLAY "x" AT 0201 WITH FG 1 BG 2`, then `DISPLAY "b" AT 0301 WITH BLANK SCREEN` | runs, clears to 7/0 | the same: the Format 3 DISPLAY with both colour options ended the default, so the last statement asks no `USC060` (SCR-443) |
| `ZZ9.99` with 0 `WITH PROMPT "*"` (or a Screen Section item with `PROMPT "*"`) | `  0.00` | `**0.00` during the `ACCEPT`; spaces again at its end |
| `DISPLAY S T` of two screen items | runs (`a`/`b`, `c` on line 3) | stops at lowering: one screen item in a DISPLAY |
| `DISPLAY S "x"` beside one screen item | runs | the same |

The guide ([docs/using/screens.md](../docs/using/screens.md#where-the-keys-go)) tells who is affected, these examples, the new messages and warnings, the settings (`--unspecified`, `[unspecified]` in `cobaltite.toml`), the release difference of colours, and the keys which are not there yet; [other-results.md](../docs/using/other-results.md) has a row for Micro Focus and one for GnuCOBOL; the compatibility tables and the anchor mf-screen-open-points of docs/evidence/README.md record the pages and the six points.

## Known limits

- The keys marked "not yet" in the table of keystrokes.
- `X"AF"` with the function 3, or with section `"2"`, is refused: no key gets another function yet.
- Free format, for numbers over 32 characters, is not done.
- A screen item longer than one line is one `Field` spanning the wrap, not subfields with auto-skip as uiadis "General Data Entry" says (not yet).
- The rest of the window syntax of ACUCOBOL-GT is not yet designed; here only the colours and defaults a window gives are kept.
- Java refuses every screen statement; the six points and the retired `USC040` appear in its copy of the registry only.

## Interfaces touched

- `description.screens.markup` — consumers description, ir, run, compiled, java, check, graph; tests `test:interp:screens`, `test:interp:unspecified_screens`, `test:cli:screen_cases`; table `design/cases/screens.tsv`.
- `ir.model` — consumers run, compiled, java, check, graph; tests `test:interp`, `test:cli:compile`, `test:cli:screen_cases`; rows SCR-307 to SCR-444.
- `semantics.model` — graph uses with XOPEN; tests `test:semantics`, `test:cli:graph_cases`; row SCR-369 (the XOPEN read; the other rows of XOPEN are IR and runtime, SCR-361 to SCR-368).
- `runtime.core` — `Showing.per_position`, `Showing.format3`, `Screen::reset_colours` and `FieldOptions.is_alphabetic` copied in `crates/cobaltite-llvm/src/emit/screens.rs`; tests `test:runtime`, `test:cli:compile`, `test:cli:screen_cases`.
- `messages.uca` — six points and retired `USC040`; tests `test:rules:unspecified_screens`, `test:java:unspecified`, `test:cli:policy_of_file`, `docs`; `docs/unspecified-behaviour.md` and `docs/unspecified-inventory.tsv`.
- `rules.directives` — `XOPEN` setting and the `XOPEN` directive set; tests `test:rules:options_dump`, `test:rules:mf_directives`; `docs/dialects/compatibility/option-effects.md`.
- `rules.tables` — `run.screen-colours` in `crates/cobaltite-rules/rules/MF-run.toml`; tests `test:rules`; `docs/execution/semantic-rules.md`.
- `analysis.graph` — `docs/ai/graph-export/README.md` (en, zh, ja); tests `test:cli:graph_cases`, `test:semantics`.
- `docs.guide_messages`, `docs.compatibility`, `docs.three_languages` — guide and compatibility pages in en, zh and ja, with tested examples; tests `docs`, `test:cli:screen_cases`.
- `cases.tables` — new rows of `design/cases/screens.tsv`; tests `test:rules:design_cases`.
