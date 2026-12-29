# The lines which Pro*COBOL reads

## Purpose and limits

Pro*COBOL reads the source before the compiler does. This area is about its lines: which are of a block of `EXEC SQL`, `EXEC ORACLE`, `EXEC TOOLS` or `EXEC IAF`, and which are refused because no guide tells how the precompiler reads them.

- Users read [the options of Pro*COBOL](../docs/using/input/procobol-options.md).
- Cases of tabs and of finding a block: [cases/procobol-lines.tsv](cases/procobol-lines.tsv). FORMAT, IRECLEN and characters across the end of an area have no rows yet; their tests are named in the guide.

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-cobol/src/sources/compiler_directives.rs` | `exec_after`: where the next line is, by the words of this one; `check_precompiler_line`: hands each line to the check |
| `crates/cobaltite-rules/src/oracle.rs` | `input_line_check`: the rules of a line; `tab_refused`: the point USQ052 |
| `crates/cobaltite-grammars/src/dialects.rs` | `with_formats`: joins the two, where the precompiler is Pro*COBOL |

Run, compiled programs and Java get the source from the same parser, so they refuse alike.

## Steps

1. The columns of the characters of a line are those of their places (`with_columns`): a tab goes to its stop, every 8 columns ([evidence](../docs/evidence/sql.md#procobol-tab-in-sql-text)), a character the bytes of the encoding. MF pads its tabs with spaces before, and GC where USQ052 is accepted (`Dialect::characters_with`); the other dialects keep them.
2. The indicator and the program text are taken by these columns, and the words `EXEC SQL` to `END-EXEC` in it tell whether the line is of a block.
3. A line which ends with `EXEC` waits, with the comment lines behind it. Where the next word starts a block, what the check tells only of a line of a block is told of them too; with another word, such as `CICS`, nothing.
4. IRECLEN counts the bytes of the record, where a tab is one, and not the columns.

## Refusals

- A tab in a literal of a block, and with MF one for which SOURCETABSTOP gives another stop than that of 8 columns, but for one after column 7 of a comment line: `USQ052` ([unspecified behaviour](../docs/unspecified-behaviour.md)), while the lines are read. `unguaranteed` takes both as the compiler does: MF and cobc 3.2 (measured) pad, the others keep x"09".
- A block in a copybook of COPY: `EXEC_IN_COPYBOOK`.
