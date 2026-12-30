# CICS: browses, READ and the names in the EIB

Cases: [cases/cics-dli.tsv](cases/cics-dli.tsv), `CDL-001` to `CDL-019` (EIB) and `CDL-100` to `CDL-159` (files). DL/I has [a page](dli.md) and a table of its own. What a user sees: [cics.md](../docs/execution/cics.md).

APR is the Application Programming Reference of CICS TS 5.3 (SC34-7402-00), APG its Application Programming Guide (SC34-7401-00), each with the printed page. CICS/MVS is the Application Programmer's Reference of 2.1.2 (SC33-0512-1, 1991), used only where CICS TS is silent.

## Purpose and limits

- Where a browse goes on, starts anew or ends, and what is searched by `STARTBR`, `RESETBR`, `READNEXT`, `READPREV` and `READ`.
- `EIBRSRCE` of `START` and of temporary storage queues, `EIBRCODE` of terminal control and BMS.
- For every dialect which executes `EXEC CICS`: IBM, Micro Focus, GnuCOBOL, ISO 1985, RM/COBOL. No rule here asks for the dialect. Enterprise Developer 11.0 fully supports the commands and options (HRRHCAPIAR02, HRRHCAPIAS2G) and gives no rules of its own.
- Not here: units of work, `TOKEN`, transient data, `DELETE GENERIC`. Java does not translate `EXEC CICS`.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-description/src/cics/exec/store.rs`: `Browse`, `At`, `start_of_browse`, `read_on`, `first_from`, `file_command` | The browse and what is searched: the only place which answers it | run, compiled |
| `crates/cobaltite-description/src/cics/exec/commands.rs`: `begins`, `RETURN_CODES` | `EIBRSRCE`, `EIBRCODE` | run, compiled |
| `crates/cobaltite-description/src/cics/exec/eib.rs`: `put_text` | A text into a field of the EIB | run, compiled |
| `crates/cobaltite-interp/src/cics.rs`, `crates/cobaltite-native/src/cics.rs` | Storage, and `begins` before the command; nothing of these rules | run; compiled |
| `check`, `lint`, `graph` | Take the names of files and queues, not what a browse gives: nothing changes | |

## Data and states

A `Browse` has the name of the file, the number, a `State` and `failed: Option<Failed>`. A `State` is:

| Field | Content |
| --- | --- |
| `generic: Option<usize>` | With `GENERIC`, the current key length (APR p. 459): that of `STARTBR` or `RESETBR`, then of the last `READNEXT` which changed it. `Some(0)` after `KEYLENGTH(0)` stands for "0 or 1", see [below](#the-key-length-after-keylength0) |
| `is_equal` | `EQUAL` was given, or the file is entry-sequenced |
| `key: Vec<u8>` | The identifier which CICS holds: after a `READNEXT` or `READPREV` that of the record, **whole**, also in a generic browse (APR p. 456). Before the first one what `RIDFLD` had, as far as it counts; after `KEYLENGTH(0)` its first byte as it is in storage, known or not |
| `at` | `Start`, `End` (after X'FF'), `Next`, `Previous`, as now |

`Failed` is there after a `NOTFND` of `READNEXT`, `READPREV` or `RESETBR`: the command which ended so, and the `State` which it would have left: its key length, for `RESETBR` also its options, and as `key` the bytes of `RIDFLD` which it looked for. The first `State` stays that of before.

A command which gives a record changes the `State`. After `ENDFILE`, and after every condition but `NOTFND`, all is as before the command. A condition which the description forces (`cics.conditions`) does nothing to the browse, as the command is not executed.

## Steps

### STARTBR and RESETBR (`start_of_browse`)

1. `wanted_key` as now: kind of `RIDFLD`, `KEYLENGTH` (25, 26, 42).
2. `is_equal` is `EQUAL`, or an entry-sequenced file (`address` is there). `GTEQ` changes nothing for such a file.
3. `GENERIC KEYLENGTH(0)` with `is_equal`: refused, `UCI054`.
4. **The search**, one function for `STARTBR`, `RESETBR` and `READNEXT`, around `first_from`:
   - with `is_equal` only that key or generic key, else the next greater one;
   - in an entry-sequenced file an address of zeros is the start of the file, so the first record, whatever its address;
   - nothing found in an entry-sequenced file is **`ILLOGIC`**, `RESP2` 110: "If no record is found matching the RBA specified in the STARTBR command, the ILLOGIC condition is raised" (CICS/MVS p. 80). Everywhere else it is `NOTFND` 80, or what the step says which searches.
5. A full identifier of X'FF' of which no record is there is `At::End`, in every kind of file; it is looked at before the condition of step 4.
6. `RESETBR` which ends with `ILLOGIC`: see [below](#after-illogic-in-a-browse). `RESETBR` which ends with `NOTFND` leaves the `State` of the browse and sets `failed`; with success the new `Browse`, without `failed`, takes its place.

### READNEXT and READPREV (`browse`, `read_on`)

1. No such browse: `INVREQ` 41 for `READPREV`, 34 for `READNEXT` (APR pp. 464, 474). With `failed`, steps 3 to 8 are done as [below](#after-notfnd-in-a-browse).
2. `UPDATE` (54) and the kind of `RIDFLD` (37) as now.
3. `READPREV` of a generic browse: `INVREQ` 24, whatever `KEYLENGTH` says. So this comes before the check of `KEYLENGTH`.
4. `KEYLENGTH` of a browse without `GENERIC`: 26 if it is not the full length.
5. `KEYLENGTH` n of a generic browse, c being the current key length:

   | n | |
   | --- | --- |
   | below 0 | `INVREQ` 42 |
   | above the full length | `INVREQ` 25 |
   | the full length, c, or none | No change of the length |
   | 0 | With `is_equal` refused, `UCI054`; else the browse starts at the first record of the file, also when c is 0 already |
   | another | The current length is n, and the browse is repositioned |

6. The bytes of `RIDFLD` are asked for (`sent_bytes`) only as far as they count: the full length without `GENERIC`, else the current length, which can be 0. The place for the output is still the full length (`part_of`).
7. The browse is **repositioned** when the length changed, when these bytes differ from the same bytes of `key`, or for a `READNEXT` when `at` is `End` (APR p. 457: after a `STARTBR` or `RESETBR` with a 'last' key it "is treated as though the RIDFLD value has been modified"). The search is that of step 4 above, with the current length; nothing found is its condition: `NOTFND` 80, which sets `failed`, or `ILLOGIC`. A `READNEXT` at `End` is `NOTFND` in an entry-sequenced file too (APR p. 466: "a complete key of X'FF's").
8. Else it **goes on** from `key`, never from `RIDFLD`: `Next` after it, `Previous` with it again, `Start` with the first record of the search. Nothing found is `ENDFILE` 90. `READPREV` stays as it is: `End` gives the last record; at `Start`, and with a changed `RIDFLD`, the identifier has to be that of a record, else `NOTFND` 80, which sets `failed` too, or `ILLOGIC` in an entry-sequenced file.
9. `key` becomes the whole identifier of the record, `generic` the current length, `at` the direction.

The refusals and conditions of steps 1 to 8 leave `INTO` and `RIDFLD` as they were, and of the browse set `failed` only; `ILLOGIC` ends it.

### After NOTFND in a browse

A changed `RIDFLD` repositions the browse (APR pp. 457, 467-468; APG pp. 596, 598), and no page excepts `NOTFND`: only `ILLOGIC` ends a browse (APR p. 463). What no page tells is which identifier, length and options CICS holds then: those of before, or those of the command which failed. So `READNEXT` and `READPREV` work out both, without writing anything:

- **As before**: steps 3 to 8 with the `State`.
- **As the failed command left it**: steps 3 to 8 with the `State` of `failed`, where
  - `RIDFLD` which differs from its `key`, another key length and `KEYLENGTH(0)` reposition, as in step 7;
  - `RIDFLD` as it was: `READNEXT` after a `READPREV`, and `READPREV` after a `READNEXT` or `RESETBR`, are "treated as though the RIDFLD value had been modified" (APR pp. 457, 468), so they reposition too, but not `READPREV` with X'FF', which "cannot be used for repositioning" (APG p. 596). In every other case the result is not known.

Both give the same record or the same condition: it is given, and `State` and `failed` are changed each in its own way; `failed` goes when the two are equal; if only the length or the options differ, it stays as an ordinary `State` which has read this record, and the next command works out both again. A second `NOTFND` leaves the `State` and replaces command, length and `key` of `failed`; its options stay. Else, or if the second is not known: refused, `UCI056`. A refusal of `UCI053` or `UCI054` in one of them is given as it is.

All cases; H is the identifier which the browse held before, X the one which was not found:

| Failed, then | `RIDFLD` other than H and X | X, unchanged | Set back to H |
| --- | --- | --- | --- |
| `READNEXT`, `READNEXT` | repositioned | refused | goes on if H was not the record of the last `READNEXT`: both give H; else refused, H or the one after it |
| `READNEXT`, `READPREV` | repositioned | `NOTFND` again; X'FF': refused | H if the last record came from `READNEXT` or there was none; else refused |
| `READPREV`, `READNEXT` | repositioned | repositioned: with `GTEQ` the next greater one | as in the first row |
| `READPREV`, `READPREV` | repositioned | refused | as in the second row |
| `RESETBR`, `READNEXT` | repositioned | refused | as in the first row |
| `RESETBR`, `READPREV` | repositioned | `NOTFND` again | as in the second row |

| With it | |
| --- | --- |
| `GTEQ` or `EQUAL` | The same table: it only says what a reposition finds |
| Generic browse, the same length | The same table for the bytes which count; `READPREV` is `INVREQ` 24 in each case. Back to H: the next record and the first one of the generic key, refused unless they are one |
| The failed command had another `KEYLENGTH`, the next one has none or the full one | Each with its own length: goes on where the record is the same, else refused |
| The next one has a `KEYLENGTH` of its own | Repositioned. Refused with the length and the bytes which failed; with those of before as in the column "Set back to H" |
| The next one has `KEYLENGTH(0)`, `GTEQ` | The first record of the file |
| The failed `RESETBR` had other options (`GENERIC`, its length, `EQUAL`, `GTEQ`) | Each with its own options: goes on where the record or the condition is the same, else refused. `READPREV` after a failed `RESETBR` with `GENERIC` is refused: the record, or `INVREQ` 24 |

### After ILLOGIC in a browse

- `READNEXT`, `READPREV`: "The browse that is currently in progress is terminated when this condition is raised" (APR pp. 463, 474). The browse is taken out as by `ENDBR`, with its `SET`: the next `READNEXT` is `INVREQ` 34, `ENDBR` 35, and `STARTBR` begins a new one.
- `RESETBR`: its page (APR p. 534) does not have this sentence, so whether the browse goes on is open. The browse is marked, and each later command for it (`READNEXT`, `READPREV`, `RESETBR`, `ENDBR`, `STARTBR` with its `REQID`) is refused, `UCI056`; `SYNCPOINT` and the end of the task end it as ever.
- An `ILLOGIC` which the description forces does nothing to the browse, as every forced condition.

### The key length after KEYLENGTH(0)

It is **zero** by APR pp. 459-460 and **one** by APG pp. 595-597, in 5.2 as in 5.3 and in CICS/ESA 4.1; CICS/MVS is silent. While `generic` is `Some(0)`, `READNEXT` works out what each page gives:

| `KEYLENGTH` of this command | Zero (APR) | One (APG) |
| --- | --- | --- |
| none, or the full length | goes on | goes on; repositioned by one byte if the first byte of `RIDFLD` differs from that of `key` |
| 1 | repositioned by one byte | goes on; repositioned if the first byte differs |
| 0, or 2 and more | the same in both: step 5 of `READNEXT` | |

The same record or the same condition: it is given. Else `UCI053`. So the usual browse, `STARTBR` with `KEYLENGTH(0) GENERIC GTEQ` and `READNEXT` to the end without a change of `RIDFLD`, never meets the point. `generic` is 1 after `KEYLENGTH(1)`, and stays `Some(0)` after a command without it. The first byte is compared as it is in storage (`bytes`, not `sent_bytes`), as its value "is not used" (APG p. 595).

### READ

`GTEQ` counts only for a key-sequenced file:

- relative: "a direct-read GTEQ command specifying an RRN that does not exist will return NOTFND" (CICS/MVS p. 80; APG p. 595, item 7);
- entry-sequenced: "An access to a VSAM ESDS specifying an incorrect RBA, or an RBA where there is no record, will return the ILLOGIC condition" (CICS/MVS p. 80), with `GTEQ` and without. `GTEQ` with `RBA` or `XRBA` is no longer refused (`wanted_number`), as at the address of a record it gives that record. 0 and X'FF' have no meaning of their own for `READ`.

The same with `UPDATE`.

### The EIB

- **`EIBRSRCE`** (`begins`): for `START` the name is that of `TRANSID`, before `QUEUE` ("Interval control: Transaction name", APR p. 904). For `READQ TS`, `WRITEQ TS` and `DELETEQ TS` only its first 8 bytes go there: "Identifiers greater than eight characters in length are truncated". The queue itself keeps its whole name.
  - The cut is by bytes, as the field is `CHAR(8)`: half a character of two bytes can stay.
  - `put_text` is not changed: for every other field and command a longer text is still refused. `begins` cuts before it calls.
- **`EIBRCODE`** (`RETURN_CODES`), after APR pp. 895-898. Byte 0 is the first one.
  - For 04: `EOC` is byte 1 = X'20'. New: ENDINPT C2, SESSIONERR D2, SYSBUSY D3, SESSBUSY D4, NOTALLOC D5, WRBRK E3, RDATT E4, NOPASSBKRD E7, NOPASSBKWR E8, IGREQCD EA, CBIDERR EB, PARTNERIDERR EC, NETNAMEIDERR ED in byte 0; INBFMH 40 in byte 1; NOSTART F6 and NONVAL F7 in byte 3.
  - SESSIONERR has more bytes: "further information is provided in bytes 1 and 2" (note 2, p. 899), and no value of figure 6 is X'0000'. The description does not tell the cause, so the answer is that of SYSIDERR in `ends`: a program which uses `EIBRCODE` (`program_uses`) is refused, any other gets the condition. Its row in the table stays, as `found_row` asks for it. The same for `ILLOGIC` of a file command, raised here or forced: bytes 1 to 4 have the codes of VSAM (note 6, figure 10, p. 901), of which no page of CICS gives the values for an address without a record. SYSBUSY has byte 3 only "on an ALLOCATE command" (note 3), which is not executed here, so byte 0 is all.
  - For 18, new, all in byte 1: PARTNFAIL 02, INVPARTN 04, INVPARTNSET 08, UNEXPIN 20, IGREQCD 40. `EOC` stays byte 2 = X'08'.

## Decisions

- **`ENDFILE` after X'FF' becomes `NOTFND`.** APR p. 466 names just this case. It holds for key-sequenced, relative and entry-sequenced files, and after `RESETBR` too (p. 457).
- **`ILLOGIC` for an address without a record**, also behind the last one, for `READ`, `STARTBR`, `RESETBR` and a changed `RIDFLD`. CICS/MVS p. 80 says it for an entry-sequenced file. CICS TS has only the general text of `NOTFND` 80, "an attempt to position on a record based on the search argument provided is unsuccessful" (APR p. 697), which names no such file; `ILLOGIC` is there for "a VSAM error … not in one of the other CICS response categories" (p. 695). So it does not speak against the older page.
- **An address of zeros is the start of an entry-sequenced file.** APG p. 595, item 1, and p. 596 for a changed `RIDFLD`. In a real data set the first record is at 0; a description can begin elsewhere, and such programs go on. In a file without records 0 is `ILLOGIC`.
- **`READPREV` of a generic browse is always 24.** With another `KEYLENGTH` 26 is true as well, and the page gives no order. The condition, `INVREQ`, is certain; that 24 comes first is our choice, as such a browse cannot go backwards at all (APG p. 596, item 3). The next lines of APG p. 596 speak of `KEYLENGTH` "in your READPREV command", which contradicts item 3; APR p. 474 has 24.
- **`KEYLENGTH` equal to the current length does not start the browse anew**, as APR p. 460 says. CICS/MVS p. 97 has it the other way; the later page wins.

## Refusals

No level accepts the points of CICS. Each is decided at the command, before it changes anything, and only where the pages leave the result open: a program whose result every reading gives goes on.

| Point | Name, class | Where | Words of the place | What to write instead |
| --- | --- | --- | --- | --- |
| `UCI053` | `unspecified.cics.key-length-after-zero`, unknown | `read_on` | `not supported: READNEXT after KEYLENGTH(0), with another first byte in RIDFLD or with KEYLENGTH(1), as the pages of CICS give the current key length then as 0 and as 1, and the next record differs: {command}` | `RESETBR` with the new key |
| `UCI054` | `unspecified.cics.key-length-zero-with-equal`, undefined | `read_on`, `start_of_browse` | `not supported: KEYLENGTH(0) with EQUAL in a browse, whose results are unpredictable: {command}` | `GTEQ`, or `RESETBR` with a key of `LOW-VALUES` |
| `UCI056` | `unspecified.cics.browse-position-after-notfnd`, unknown | `read_on` | `not supported: {READNEXT or READPREV} after NOTFND in the same browse, where the next record depends on what CICS holds then, which no page says: {command}`; after `RESETBR` with `ILLOGIC`: `not supported: {command name} after ILLOGIC of RESETBR in the same browse, as no page says whether that ends the browse: {command}` | `RESETBR` with the key to go on from, or `ENDBR` and `STARTBR`; after `ILLOGIC` of `RESETBR` another `REQID` |

- `UCI054`: APR pp. 459, 694 and the page of `RESETBR` (p. 533) say "unpredictable"; p. 697 adds that `NOTFND` "can also occur". The same with `READ` and `DELETE` is not asked for yet.
- `UCI056`: CICS/MVS p. 95 has "If the NOTFND condition occurs during a browse, you must include a RESETBR command to reset, or an ENDBR command to terminate, the browse". The pages of CICS TS are later and let a changed `RIDFLD` go on, so that wins; the older page is why the rest is not taken for certain.
- **Refused by the same answer as SYSIDERR, no point:** `not supported: ILLOGIC in a program which uses EIBRCODE, as its bytes 1 to 4 have the codes of VSAM (figure 10 of EIBRCODE in the API reference), which are not known here: {command}`, and `not supported: SESSIONERR of the description of the input in a program which uses EIBRCODE, as its bytes 1 and 2 tell the cause (figure 6 of EIBRCODE in the API reference), which the description does not give: {command}`. What to do: test `RESP` or `EIBRESP`.
- `UCI054` is the first point of CICS with the class undefined: `points_of_cics_and_dli_are_these` and `cics_points_are_refused_at_every_level` take the class of each point from their table.

## What changes for programs

| Rule | Who is affected | Before | Now | What to do |
| --- | --- | --- | --- | --- |
| Generic browse | Changes `RIDFLD` behind the generic part between two `READNEXT`, such as `MOVE SPACES` to the rest of the key | The browse went on from the changed key: records were left out or given again | It goes on behind the last record | Change the generic part, or `RESETBR`, to start elsewhere |
| `KEYLENGTH(0)` again | `READNEXT` with it in each turn of a loop | Went on | Starts at the first record each time: such a loop does not end | Leave it out after the first `READNEXT` |
| `KEYLENGTH(0)`, then another key in `RIDFLD` | `STARTBR` with `KEYLENGTH(0)`, then skips by `RIDFLD` | Went on behind that key | Stops, `UCI053`, where the pages give two records | `RESETBR` with the key |
| `KEYLENGTH(0)` with `EQUAL` | `STARTBR` or `RESETBR` | The first record | Stops, `UCI054` | `GTEQ` |
| Another `KEYLENGTH` | `READNEXT` | Stopped | Works, or `INVREQ` 25, 42 | - |
| Entry-sequenced file, browse | `STARTBR`, `RESETBR` or a changed `RIDFLD` with an address where no record begins, with `GTEQ` or not | The next record, or `NOTFND` 80 behind the last one | `ILLOGIC`, `RESP2` 110, abend AEIU; after `READNEXT` and `READPREV` the browse has ended | Give the address of a record, or 0; test or handle `ILLOGIC` |
| Entry-sequenced file, `READ` | The same address | `NOTFND` 80, abend AEIM; with `GTEQ` stopped | `ILLOGIC`, `RESP2` 110; with `GTEQ` the same as without | Test or handle `ILLOGIC` |
| `NOTFND` in a browse | Goes on after it with the same `RIDFLD`, or with the one of before the `NOTFND`; also `READPREV` after X'FF' and `READNEXT`. Not who gives the next key of a list | Went on as before the `NOTFND` | Stops, `UCI056`, where the pages leave the record open | `RESETBR` with the key; after X'FF' begin with `READPREV` |
| X'FF', then `READNEXT` | Tests or handles `ENDFILE` there | `ENDFILE` 90 | `NOTFND` 80 | Handle `NOTFND` too, or begin with `READPREV` |
| `READ` with `RRN` and `GTEQ` | A number without a record | The next record | `NOTFND` 80 | `STARTBR` and `READNEXT` |
| `READPREV` without a browse | Tests `RESP2` | 34 | 41 | Test 41 |
| Names of temporary storage queues | 9 to 16 characters | Stopped | Works | - |
| `EIBRSRCE` | After `START` with `QUEUE` | The queue | The transaction | Test the transaction |
| `EIBRCODE` | Tests it after `EOC` and the conditions above | X'C2', or `EIBRESP` in byte 3 | As the table of APR | Test the new value, or `EIBRESP` |
| The same, `SESSIONERR` in `cics.conditions`, or `ILLOGIC` | The program uses `EIBRCODE` | `EIBRESP` in byte 3; X'02' and zeros | Stops at the command | Test `EIBRESP` |

## To tell with the code

- `docs/execution/cics.md` (en, zh, ja): the table above as a section of its own with an example for each stop; under "Entry-sequenced files" the sentence "A browse starts at the first address from RIDFLD on without `EQUAL`" is wrong and goes, and "`GTEQ` of `READ` with `RBA`" under "Refused" too; in the bullet on names in the encoding of the source, "`EIBRSRCE`, `EIBDS` and `EIBREQID` get the bytes of the name which the command gave" needs "of a temporary storage queue the first 8"; where bytes 1 and 2 of `EIBRCODE` for `SYSIDERR` are told, `SESSIONERR` comes beside it.
- `docs/using/other-results.md`: one line, with a link there. `docs/unspecified-behaviour.md`: three rows, and "`UCI001` to `UCI052`". `docs/unspecified-inventory.tsv`: three rows. `docs/evidence/cics-mq.md`: the search.
- `Unspecified.java` is generated anew.
- The tests `relative_records` (`eee` after `GTEQ`) and `entry_sequenced_files` (a browse from 50, `READ` at 7 with `NOTFND` 80, the refusal of `GTEQ`) pin the old results and take those of the pages.

## Known limits

- An `ILLOGIC` which the description forces for `READNEXT` or `READPREV` does not end the browse, though APR p. 463 says it of the condition: a forced condition only tells the program its number. Not yet.
- A record which the program deletes or adds during its own browse: "unpredictable results" (APG p. 597). The browse goes on with the next identifier, as before.
- `RIDFLD` changed to X'FF' before `READPREV` gives the last record, though X'FF' "cannot be used for repositioning" (APG p. 596). Not yet a point.
- `EOF` has two rows for 04, X'04' and X'C1', and no page says which is when: X'04' stays.
- The further bytes of `EIBRCODE` in notes 4 to 7, but for ILLOGIC, of APR pp. 898-901 (INVREQ and LENGERR of 04, IOERR of files, INVMPSZ) are X'00' as before, without a word (CDL-017). Not yet: INVREQ and LENGERR come from commands which are executed here, so each command needs its own value and not a refusal.
