# `GENERATE` with the name of a report

What to know when a report has other totals than with an older version of Cobaltite, or when a program is refused at `GENERATE` with `the report SALES-LIST has more than one DETAIL, and then GENERATE has to name one of them and not the report`.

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
