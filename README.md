# Koopa COBOL parser, in Rust

A Rust port of [Koopa](https://sourceforge.net/projects/koopa/), an island
parser for COBOL, with a desktop application and a semantic layer on top.

Being an *island* parser, Koopa parses what its grammar knows ("land") and
skips what it does not ("water"). It reads single source files without needing
their copybooks or a compiler, and copes with embedded SQL, CICS and DLI.

## What it does

- Parses fixed, free, variable and TANDEM (HP NonStop) format COBOL into syntax
  trees; writes them as XML; queries them with XPath 1.0.
- Knows the syntax of IBM Enterprise COBOL, ISO 2002, GnuCOBOL, Micro Focus
  (managed code included) and HP NonStop COBOL, all in one grammar.
- Tells which text it had to skip because the grammar does not know it.
- Expands `COPY` (with `REPLACING`), `REPLACE` and `EXEC SQL INCLUDE`, if asked.
- Works out record layouts: the offset and length of every data item, following
  the storage rules of IBM Enterprise COBOL (default), Micro Focus COBOL,
  Fujitsu NetCOBOL or Hitachi COBOL2002.
- Resolves names: what every data, file, section and paragraph name stands for,
  and which are undefined or ambiguous.
- Desktop application: source with outline and parse tree, go to definition,
  find references, layouts, XPath, and an overview of whole folders.

What cannot be known for sure, for instance because a copybook is missing, is
reported as uncertain rather than guessed. The layouts follow the compilers'
documentation; they have not been compared with the output of the compilers.

## Command line

```
cargo build --release -p koopa-cli

koopa parse PROG.CBL                       # syntax tree as XML
koopa query "//paragraphName" PROG.CBL     # XPath
koopa batch -r src/                        # statistics per file
koopa layout --preprocess -I copy PROG.CBL # record layouts
koopa check --preprocess -I copy PROG.CBL  # wrong names, dead code, unused values
koopa check -r src/                        # also calls between these programs
koopa flow --preprocess -I copy PROG.CBL   # PERFORM, GO TO, what falls through
koopa uses --preprocess -I copy PROG.CBL   # where data items are set and used
koopa unknown -r src/                      # text the grammar does not know
koopa dialects -r src/                     # syntax which not all dialects have
koopa check --strict --dialect GC PROG.CBL # also what GnuCOBOL does not have
koopa check --strict --dialect ISO:1985 PROG.CBL # ... or the standard of 1985
koopa help                                 # all options
```

Lines which conditional compilation (`>>IF`, `$IF`) leaves out are skipped;
`-D NAME=VALUE` defines its variables. Tab stops are 8 columns apart and words
at most 63 characters long, unless `--tab-length` and `--word-length` say
otherwise. Managed COBOL usually needs `--format VARIABLE`, as its lines go on
past column 72.

## Desktop application

Built with [Tauri 2](https://tauri.app/); needs Node.js 20 or later.

```
cd apps/koopa-gui
npm install
npm run tauri dev      # run it
npm run tauri build    # make installers, in target/release/bundle
```

The Help button in the application explains its features. How they compare with
those of the Java application is listed in [docs/gui-features.md](docs/gui-features.md).

## Grammars

The grammars are Koopa's `.kg` files, in
[crates/koopa-grammars/kg](crates/koopa-grammars/kg). They are read at run time:
to change them, copy the folder and pass it with `--grammars <folder>`, or set
it as the grammar folder in the application. No compilation is needed.

They are in step with Koopa's own as of 31 October 2026
([4fa7939](https://github.com/krisds/koopa/commit/4fa7939)), plus fixes for
[issue 8](https://github.com/krisds/koopa/issues/8) (`PROCEDURE DIVISION USING`
a `COPY` statement) and [issue 15](https://github.com/krisds/koopa/issues/15)
(`XML GENERATE` phrases, and subscripts in function arguments), and for the
issues in `crates/koopa-parser/tests/issues.rs`. Much syntax was added which
Koopa skips as water; `crates/koopa-semantics/tests/understood` has examples of
it. The syntax of the dialects was taken from their manuals, and has not been
compared with what the compilers accept.

All dialects share the grammar, and everything gets parsed whatever the dialect.
The grammar marks what not all of them have: `%only(MF GC)` or `%except(IBM)`
before a part of a rule. `%except(ISO<2002)` is for what came with the standard of
2002, and `%except(ISO>=2002)` for what that removed. With `--strict` the syntax
which the chosen dialect does not have gets reported, as do names which are its
reserved words (known for all but ACUCOBOL-GT, RM/COBOL, Hitachi and the
standard of 2023). This is not complete: syntax without a mark may be missing
from some dialects too.

Some dialects have versions, and the latest is the default:

| Dialect | Versions | Source |
| --- | --- | --- |
| ISO | `ISO:1985`, `ISO:2002`, `ISO:2014`, `ISO:2023` | a draft of 2014; lists of new features for 2023, which nothing was compared with |
| IBM Enterprise COBOL | `IBM:4.2`, `5.1`, `5.2`, `6.1`, `6.2`, `6.3`, `6.4` | language references and migration guide. Each with what its updates (PTFs) added |
| Micro Focus | `MF:1` to `MF:12`, `MF:15`, `MF:16`, `MF:21` | these are the levels of the directive `MFLEVEL`: 12 is Net Express 4.0 to 5.1, 16 Visual COBOL R4, 21 Visual COBOL 7.0. Few of the words which came after level 12 are known |
| Fujitsu NetCOBOL | `FUJITSU:10.2`, `10.4`, `11`, `12`, `13` | reserved words of V10.2 and release notes; nothing is known which V13 added |

The names of the dialects are in `crates/koopa-grammars/src/dialects.rs`.

## Source encoding

Sources are read as UTF-8. For others pass `--encoding` (`GBK`, `Shift_JIS`,
`windows-1252`, ...), or choose the encoding in the settings of the application.

## Crates

| Crate | Contents |
| --- | --- |
| `koopa-core` | Tokens, sources, trees, the parsing machinery |
| `koopa-kg` | Reads `.kg` grammars |
| `koopa-grammars` | The grammars |
| `koopa-cobol` | COBOL source formats, lexing, text replacement |
| `koopa-parser` | The COBOL parser with preprocessing: start here to use Koopa as a library |
| `koopa-xpath` | XPath 1.0 on syntax trees |
| `koopa-semantics` | Data items, record layouts, name resolution |
| `koopa-stage` | Runs the grammar tests (`.stage` files) |
| `koopa-cli` | The `koopa` command |
| `koopa-api`, `koopa-backend` | What the desktop application talks to |

## Tests

```
cargo test
KOOPA_GOLDEN=full cargo test --release     # the whole COBOL 85 test suite
```

Many tests compare results with the Java version, and need its sources: in a
folder `koopa` next to this one, or in the folder `KOOPA_JAVA` names. Where
Java's result was a defect, the expected result has been corrected. Koopa's
grammar tests are in `testdata/koopa`.

## License

BSD, as the original: see [LICENSE.md](LICENSE.md).
