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
- `crates/cobaltite-core/src/parse.rs`: `Node::Literal`, a quoted word of a grammar ([below](#where-a-quoted-word-ends)).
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

## Where a quoted word ends

**A quoted word of a grammar, such as `'PROGRAM'`, matches a whole word of the source, never the first letters of a longer one.** The separation of the tokens parts `C0` into `C` and `0`, and `PROGRAM_X` into `PROGRAM`, `_` and `X`, so the first token alone does not tell. A word without quotes is a keyword, which reads the whole word already.

- **The rule** (`Node::Literal`, once, for all grammars): where the token is the quoted word and that ends in a letter, it matches only if no token `NUMBER` or `WORD` and no `_` stands right behind it. On one line no `WORD` can, as letters are one token; over a continuation it does, as `C` and `ONV` of CONV. Tokens with the tag `SKIPPED`, those of a continuation, are passed over by this look, as `matches_word` of cobaltite-grammars does (KGFILE-022); a space, the end of a line or any other token ends the word. The look consumes nothing. It is `goes_on` of `rest_of_literal`, which has the same question for a quoted word with digits in it, without the hyphen: `PTR->F` has one behind a whole word, and `C-1` is the token `C-`, which is not `C`.
- **`++` behind the word says that something is to stand there**, as in `'E' [++ '+']` of the exponent in `SQL.kg` and `'BINARY' ++ '_'`. `Node::Literal` gets the field `glued`, and a glued word matches as its token alone. `lower` sets it for the words at the end of a part of a sequence, if the next part is `WithOption(NoSkip, _)`, alone or in an `Optional`:
  - in a choice for each alternative, `('E' | 'D') ++ number`; in a sequence, an option or a named node for what stands last in it (KGFILE-024);
  - `++ A ++ B` is one sequence with `NoSkip`, so each part of it but the last is glued: `number ++ 'E' ++ number` (KGFILE-024);
  - not through the name of another rule, which stands in other places too: such a rule has its `++` itself.
  The built-in grammars have none of these beside a digit; grammars of users can.
- **Not needed for a word which ends in a hyphen or a digit:** `'POINT-' ++ (@NUMBER _)` and `'E-'` are followed by a number; `'LOG10'` has the rule already.
- **What it touches.** 1,540 quoted words of the grammars end in a letter and are not glued: 993 in Cobol.kg, 519 in SQL.kg, 16 in CobolPreprocessing.kg, 12 in Directives.kg, none in CICS.kg. It is seen only where a name can stand at the same place, and there the name was cut:

| Place | Before | Rows |
| --- | --- | --- |
| `'C'`, `'PASCAL'`, `'STDCALL'` of `fujitsuLinkage`, behind the literal of ENTRY | the call convention `C0`: incomplete parse | CALLS-1650 to 1653 |
| `'PROGRAM'`, `'PROCEDURE'`, `'FUNCTION'` of `addressOf` | the item `PROGRAM1` or `PROGRAM_X`: refused as `1` or `_X is not defined`, in every dialect; cobc 3.2 takes them ([probes](probes/quoted-words/cobc-3.2.txt)) | PGA-180, 181 |

- **What could parse otherwise:** a source which had a quoted word and a digit without a space between them on purpose. No format of any dialect has one but the exponent.
- **Known limit:** `$`, `#` and `@`, which names of SQL can have, do not count.

## Refusals

Those of the loader and the linker, for files of a user, at the start.

## Known limits

- Linking still takes part of each start.
- A program with the rules of Micro Focus has its directives read (`directives/MF.toml`), also where it has none itself: their defaults are settings.
