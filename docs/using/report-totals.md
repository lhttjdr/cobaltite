# `GENERATE` with the name of a report

What to know when a report has other totals than with an older version of Cobaltite, or when a program is refused at `GENERATE` with `the report SALES-LIST has more than one DETAIL, and then GENERATE has to name one of them and not the report`. For groups of the same name in two reports see [below](#two-reports-with-the-same-names).

Related: [what runs of the report writer](../dialects/compatibility/execution.md) · [all docs](../README.md)

**`GENERATE` with the name of a report prints no DETAIL, but now does everything else for it: `SUM … UPON` adds, and its `USE BEFORE REPORTING` is performed.** Older versions left out both without a message, so such totals were too small, often 0.

**A report with more than one DETAIL needs the name of one of them.** `MF` and `ISO:1985` refuse such a program before it runs. `IBM` and `GC` run it.

## Who is affected

| The program has | Older versions of Cobaltite | Now | Source |
| --- | --- | --- | --- |
| `GENERATE` of the report, and a `SUM … UPON` its only DETAIL | nothing is added | it is added | HRLHLHRWRI11, general rule 11; X3.23-1985, XIII-58 |
| `GENERATE` of the report, and `USE BEFORE REPORTING` for its only DETAIL | the procedure is not performed | it is performed, after the totals are added | the same |
| `MF`, `ISO:1985`: `GENERATE` of the report, and two or more DETAILs | ran; `SUM` without `UPON` added, `SUM … UPON` did not | refused, also where the totals were right | HRLHLHRWRI11, syntax rules; X3.23-1985, XIII-56 |
| `IBM`: the same | the same | runs, and adds as if there were one `GENERATE` for each DETAIL: an item which is the `SOURCE` of several DETAILs once for each of them. With `USE BEFORE REPORTING` for one of the DETAILs it is refused, as no manual says whether it is performed | COBOL Report Writer Precompiler, SC26-4301-03, p. 214 |
| `GC`: the same | the same | runs, and adds each item once, with `UPON` too | cobc 3.2, measured |
| `IBM`: several DETAILs, and `SUM` without `UPON` of an item which is the `SOURCE` of only some of them | each `GENERATE` of a DETAIL added it | only `GENERATE` of a DETAIL which has it as `SOURCE` adds it | COBOL Report Writer Precompiler, SC26-4301-03, p. 183 |
| `UPON` which names the same DETAIL twice | added once | added twice; `GC` refuses more than one name after `UPON`, as cobc 3.2 does | HRLHLHRWRI10; X3.23-1985, XIII-54 |

Not affected: `GENERATE` with the name of a DETAIL, except for the last two rows, and `SUM` without `UPON` in a report with at most one DETAIL.

## Example

```cobol
       identification division.
       program-id. sales.
       environment division.
       input-output section.
       file-control.
           select list-file assign to "sales.txt"
               organization line sequential.
       data division.
       file section.
       fd list-file report is sales-list.
       working-storage section.
       01 branch       pic 9 value 1.
       01 amount       pic 9(4) value 100.
       report section.
       rd sales-list control is branch.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 type control footing branch line plus 1.
          03 column 1  pic x(6) value "total".
          03 column 8  pic zzz9 sum amount upon sale.
       procedure division.
           open output list-file.
           initiate sales-list.
           generate sales-list.
           move 250 to amount.
           generate sales-list.
           terminate sales-list.
           close list-file.
           goback.
```

`sales.txt` has only the total:

| Older versions of Cobaltite | Now |
| --- | --- |
| `total     0` | `total   350` |

For `IBM`, take the example with a second DETAIL `other` which does not have `amount`, without `upon sale`, and with `generate sale` for the first `generate` and `generate other` for the second: the total was `total   350` and is `total   100` now. With `upon sale other` it is `total   350` again.

## What to do

- **The totals changed**: nothing, the new ones are what the manuals say. Make reports again which an older version printed from such a program.
- **`IBM` adds an item only for some DETAILs, and you want it for all**: write `UPON` with the names of all of them.
- **The program is refused**: write the name of a DETAIL in place of that of the report. If its line must not be printed, suppress it. In the example, with `generate sale` in place of `generate sales-list`, this start of the procedure division gives the same file:

```cobol
       procedure division.
       declaratives.
       hide section.
           use before reporting sale.
       hide-it.
           suppress printing.
       end declaratives.
       main section.
       start-it.
           open output list-file.
```

## Two reports with the same names

**A report-name after `OF` or `IN` tells which report a name is of**, where two reports have a group or a total of the same name: in `GENERATE`, after `UPON`, in `USE BEFORE REPORTING`, and for an item with `SUM` wherever it is used. Without it a statement is refused with `SALE is ambiguous: it has 2 definitions`. Inside a report `UPON sale`, `SUM sold` and `SOURCE sold` mean that of the own report. `GC` refuses `UPON sale` and `SUM sold` there too, and `SOURCE` of an item with `SUM` always, as with cobc 3.2 it has what was printed last. `IBM` refuses `SOURCE sold`, as its manual tells the own report only for `SUM` and `UPON`.

```cobol
       identification division.
       program-id. regions.
       environment division.
       input-output section.
       file-control.
           select north-file assign to "north.txt"
               organization line sequential.
           select south-file assign to "south.txt"
               organization line sequential.
       data division.
       file section.
       fd north-file report is north-list.
       fd south-file report is south-list.
       working-storage section.
       01 amount       pic 9(4) value 100.
       01 shown        pic zzz9.
       report section.
       rd north-list control is final.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 total type control footing final line plus 1.
          03 column 1  pic x(6) value "total".
          03 sold column 8 pic zzz9
             sum amount upon sale of north-list.
       rd south-list control is final.
       01 sale type detail line plus 1.
          03 column 1  pic x(6) value "sale".
          03 column 8  pic zzz9 source amount.
       01 total type control footing final line plus 1.
          03 column 1  pic x(6) value "total".
          03 sold column 8 pic zzz9
             sum amount upon sale of south-list.
       procedure division.
       declaratives.
       last-line section.
           use before reporting total of south-list.
       show-it.
           move sold of south-list to shown
           display "south:" shown.
       end declaratives.
       main section.
       start-it.
           open output north-file south-file
           initiate north-list south-list
           generate sale of north-list
           move 250 to amount
           generate sale of south-list
           generate sale of south-list
           terminate north-list south-list
           close north-file south-file
           goback.
```

It displays `south: 500`. `north.txt` has a sale of 100 and the total 100, `south.txt` two sales of 250 and the total 500.

| Name | `MF`, `ISO:1985` | `IBM` | `GC` |
| --- | --- | --- | --- |
| a group: `sale of north-list` | the report-name | the report-name | none: `is not defined`, as with cobc 3.2 |
| an item with `SUM`: `sold of south-list` | its group, a named line in it, the report-name, or several of them from the inner to the outer one: `sold of total of south-list` | the report-name only | its group, in a `SUM` clause. In a statement it is refused, as with cobc 3.2 it has what was printed last |
| Source | HRLHLHRWRI17, HRLHLHRWRI10, HRLHLHRWRI1C, HRLHLHRWRI0Q; X3.23-1985, XIII-22, 52 and 66 | SC26-4301-03, pp. 51, 168, 213 and 312 | measured |

For `GC`, give the groups different names.

**Who is affected:** older versions refused the names with a qualifier. These programs ran and are refused now:

| The program has | Older versions of Cobaltite | Now | What to write |
| --- | --- | --- | --- |
| `MF`, `ISO:1985`, `GC`: `MOVE sold OF total`, where WORKING-STORAGE has an item `sold` in a group `total`, and a report an item `sold` with `SUM` in a group `total` | took the item of WORKING-STORAGE | `SOLD OF TOTAL is ambiguous: it has 2 definitions` (HRLHLHCLANU045F001) | give the item with `SUM` another name |
| `MF`, `ISO:1985`: `SOURCE sold` in one report, where only another report has the item `sold` with `SUM` | printed the total of the other report | `SOLD is an item with SUM of another report, which SOURCE cannot name` (HRLHLHRWRI0Z; X3.23-1985, XIII-51) | `move sold to carried` before the line is printed, and `source carried` |
| `MF`, `ISO:1985`: `CONTROL IS sold`, an item with `SUM` of another report | ran | `SOLD is an item with SUM, which cannot be a control` (HRLHLHRWRI0N; X3.23-1985, XIII-15) | the same, with `control is carried` |

`IBM` runs all three as before (SC26-4301-03, pp. 158 and 312). Java refuses the third for `IBM`: `move sold to carried` before each `GENERATE`, and `control is carried`.

### A total of what another report prints

**Not yet for `IBM` and `GC`:** a `SUM` or an `UPON` which names another report, as `sum sold of north-list` or `upon sale of north-list` in `south-list`. `IBM` has both (SC26-4301-03, pp. 175 and 282). cobc 3.2 takes them without the report-name, but adds what the item had when it was printed last, and leaves out `UPON`. The program is refused before it runs. For `MF` and `ISO:1985` such a total is an error of the program.

Write in place of it two items of WORKING-STORAGE, here `carried` and `all-sold`, both `pic 9(4) value 0`, and in the total of `south-list` `source all-sold`:

```cobol
       procedure division.
       declaratives.
       add-north section.
           use before reporting total of north-list.
       add-it.
           add sold of north-list to carried.
       south-total section.
           use before reporting total of south-list.
       take-it.
           move carried to all-sold
           move 0 to carried.
       end declaratives.
```

- The second section starts each total at 0, as `SUM` does by itself after it is printed (p. 169). Without it a second group of `south-list` would have the amounts of the first one too.
- In place of `upon sale of north-list`, leave out the first section, and write `add amount to carried` after each `generate sale of north-list`. `GC` takes only this form, as it refuses `sold` in a statement; its groups have different names.
- `IBM`, `sum` of an item without `SUM` in the same report: write its `source` in place of it, and `upon` with the DETAIL (p. 167).
