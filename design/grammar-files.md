# Grammar files and rule files at the start

How the rules of the `.kg` files, and those of the dialects, get into a program. What a user sees: [changing a part of the grammar](../docs/execution/semantic-rules.md#changing-only-a-part-of-the-grammar). Cases: [cases/grammar-files.tsv](cases/grammar-files.tsv).

## Purpose and limits

A program does not parse the grammar files it was built with: the build step does. Files of a user are parsed at each start. Linking the rules into one set of grammars is done at each start for both, as the rules of a user can change any of them.

## Parts

- `crates/cobaltite-kg/src/loader.rs`: the text of a grammar file to its rule definitions (`GrammarDef`), for the build step and the start.
- `crates/cobaltite-kg/src/stored.rs`: `write` and `read`, a definition as bytes and back; `of_text`, what the build step does with a file.
- `crates/cobaltite-grammars/build.rs`: parses the files of `kg` and writes `<file>.stored`.
- `crates/cobaltite-grammars/src/lib.rs`: `EMBEDDED` holds text and stored definition of each file; `define_grammars` reads or parses, lays the extensions over, and defines the rules.
- `crates/cobaltite-core/src/grammar.rs`: `GrammarsBuilder::finish` links and optimizes.
- `crates/cobaltite-rules/src/lib.rs`: `Rules::of`, the rules of each dialect, kept for the process. `crates/cobaltite-rules/src/file.rs`: `load` and `Lines`.
- `Cargo.toml` of the workspace: the level of optimisation of what the build step uses.

## Data and states

- The stored form has a table of all texts, then the definition with the places of the texts in it. Numbers have a variable length, so the bytes do not depend on the platform and a cross build can use those of its host.
- It has no version: the crate which writes it is the one which reads it.
- The line of each rule is stored too. The text itself stays embedded, for the grammar view and to be compared.

## Steps

1. Build: each file of `kg` is parsed and stored. An error in a file fails the build with the file, line and rule. Cargo does this again when a file of `kg`, the loader or `cobaltite-core` changes.
2. Start: a source whose name and text are those of an embedded file is read from the stored form. Any other is parsed, with the errors of the loader.
3. Extensions are laid over the definitions, then all grammars are linked. Whether a node can match nothing, which the optimizer asks again and again, is worked out once for each node and kept for the parse.
4. The rules of a dialect are read from its files when they are first asked for. The lines of a file are found once, for all its values.

## Decisions

- Name and text decide, not a flag beside the text: the fields of `GrammarSource` are public, and a flag would be wrong after a change of the text.
- No cache in the user's home: it can go stale.
- The linked grammars are not stored: they hold functions (`Native`), and extensions need the definitions.
- What the loader never makes of a file (`Native` and others) is an internal error of the build step, not something left out.
- The work of a start is held down by counts of the parsed texts (`cobaltite_kg::texts_parsed`) and of the rule files read (`cobaltite_rules::files_read`), not by time.
- The built-in rule files are read as text at the start, not stored as the grammars are: a file of a user extends them, and `rules --why` tells the line and comment of each value. An error in one of a dialect which a run does not ask for is found by the tests, which read them all.
- The build step's crates have the level of optimisation of the program, so Cargo builds them once for both when it does not cross-build.

## Refusals

Those of the loader and the linker, for files of a user, at the start.

## Known limits

- Linking still takes part of each start.
- A program with the rules of Micro Focus has its directives read (`directives/MF.toml`), also where it has none itself: their defaults are settings.
