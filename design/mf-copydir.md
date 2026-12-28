# COPYDIR of Micro Focus

Which folders a copybook is looked for in with COPYDIR (nge1742953117033, Visual COBOL 11.0 and 12.0). What a user sees: [the guide](../docs/using/copybooks.md) and [the compatibility tables](../docs/dialects/compatibility/sources.md). Cases: [cases/mf-copydir.tsv](cases/mf-copydir.tsv).

## Purpose and limits

- COPY, and EXEC SQL INCLUDE of OpenESQL. Pro\*COBOL reads its INCLUDE itself, before the directives of the compiler.
- Micro Focus from 11.0 on. Everything here comes before run, compiled programs and Java part.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-rules/src/options/mf.rs` | Reads the directive: one folder each, NOCOPYDIR, and what is refused in the folder |
| `crates/cobaltite-grammars/src/dialects.rs` | `copy_dirs` of the directives in effect at a line; `copy_later` gives them to the search |
| `crates/cobaltite-cobol/src/copybooks.rs` | `arranged` makes the readings of the order, `agreed` compares what they find, `not_only_in_copy_dirs` is for COPYSEARCH"RM" |
| `crates/cobaltite-cobol/src/sources/is_sql_include_named.rs` | The same for EXEC SQL INCLUDE |
| `apps/cobaltite-cli/src/index_cache.rs` | The key of a unit: the names in the folders searched |

## Data and states

- The list grows with each COPYDIR and is emptied by NOCOPYDIR. A `$SET` counts for the COPY statements after it.
- A reading is a list of folders in one possible order, with the reason why it is not certain. The first one has none.

## Steps

1. The certain part: COPYDIR right before COBCPY or COPYPATH. The place comes from how the list is built, not from comparing folders, as one folder can be a copybook path and in COBCPY too.
2. For each reading of the other folders, two places of COPYDIR (there, or before everything), and with a library two forms (the folder itself, or the library as a folder under it).
3. All readings look for the copybook. The same file, or none, in all of them is the answer; else the COPY is refused.
4. Each folder of COPYDIR looked in is recorded for the key. Programs count only in the listing of such a folder, as a copybook there can have the extension of programs; a program added beside the source leaves the unit as it is.

## Decisions

- **Compare all readings, do not choose one.** No page places COPYDIR against the folder of the program and the copybook paths, nor tells about the library ([search record](../docs/evidence/micro-focus.md#mf-copydir)). Most programs have one copybook of a name, and those run.
- **A place in between is not tried**: it finds what one of the two outer places finds.

## Refusals

- UCB012 (place) and UCB013 (library): at the COPY, naming both files.
- UCB014: with COPYSEARCH"RM", where a folder of COPYDIR has another file than the current folder.
- UCB015: a `$` in the folder, at the directive. A list of folders, or none, is refused there too.

## Known limits

None.
