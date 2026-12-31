# Semantic rules in files

The rule files that describe what compilers do differently.

Related: [compatibility](../dialects/compatibility/README.md) · [gnucobol-layout](../dialects/gnucobol-layout.md) · [dialect-versions](../dialects/dialect-versions.md) · [all docs](../README.md)

**Status:** rule files exist for storage, for moves and comparisons, for what happens at
run time, and for a few other things; see [Order of work](#order-of-work). The rest is a
proposal. What is still to be decided is
under [Decisions](#decisions).

## Why

Compilers differ in what programs mean, not only in their syntax. We can only run
GnuCOBOL. What we know of the commercial compilers is from their manuals, and some
of it is missing. Those who have such a compiler can find out, but today they would
have to change Rust code.

Syntax does not have this problem: the grammars are `.kg` files, which anyone can
change without compiling. The rules of meaning should be as open.

## What is opened, and what is not

With a grammar one changes the rules, not the parser. The same here: **rules are
in files, algorithms are in Rust.**

| What | Where | Today |
| --- | --- | --- |
| Which operands a statement reads and writes | marks in `.kg` | `access` in [uses.rs](../../crates/cobaltite-semantics/src/uses.rs) |
| Sizes and alignment | [rule files](../../crates/cobaltite-rules/rules) | the same |
| What can be moved to and compared with what | rule files | the same |
| What happens at run time | rule files | the same |
| Resolving names, placing items, flow of control and data | Rust | Rust |

Reading and writing belongs in the grammar, because it follows from the place of an
operand in the statement. The rest does not depend on any one grammar rule, and
differs per compiler, so tables suit it better.

The limit of this: a file can choose between behaviours we have, and fill in
numbers. A behaviour nobody has thought of still needs Rust.

### Why not an attribute grammar

It could describe nearly all of this. But names need references to far parts of the
tree, and `GO TO` and `PERFORM` make cycles, so it would take a programming language
of our own, with its errors and its debugging. Users want to say "`S9(4) COMP` has
2 bytes". The marks below are the small part of an attribute grammar which is worth
it: a fixed set of attributes, and no computation.

## Rule files

### Example

A user of Micro Focus, whose programs are compiled with the directive `IBMCOMP`,
writes `our-mf.toml`:

```toml
format = 1
name = "our-mf"
syntax = "MF:LEVEL-12"                 # for strict mode
extends = ["MF", "ibmcomp.toml"] # later ones win

[storage]
address = 8
```

`ibmcomp.toml` next to it has only what the option changes:

```toml
format = 1
name = "ibmcomp"

[storage.binary]
signed = { 4 = 2, 9 = 4, 18 = 8 }     # up to 4 digits: 2 bytes
unsigned = { 4 = 2, 9 = 4, 18 = 8 }
```

The numbers in this example have not been checked with Micro Focus, which is why
there is no such built-in file.

`group-bytes` in `[storage.binary]` tells to which items of a group the number in its `USAGE` goes, as in `01 G BINARY (4)`:

- `"binary-items"`: to each binary item without a number of its own. `MF` has it (HRLHLHPDF40Q).
- `"items-without-usage"`: only to the items without a `USAGE` clause which are in no nearer group with one. `RM` has it
  (RM/COBOL Language Reference 12, p. 141), and `DIALECT"RM"` sets it (HRLHLHDRMF01U909).
- Without the rule the length of an item with a `USAGE` and no number in such a group is not known, and neither is that of an item without a `USAGE` clause below it.

What it changes: [the user guide](../using/other-results.md#the-number-of-bytes-of-a-group-with-rmcobol).

To use it: `cobaltite layout --rules our-mf.toml PROG.CBL`, or in `cobaltite.toml`
`rules = ["our-mf.toml"]` under `[source]` or an `[[override]]`. Both also take names of
built-in files, such as `GC, GC+MF`. `cobaltite rules --rules our-mf.toml` shows all rules
which are then in force: the value of each, how it is known, the file it is from, and
which have no value.

`format = 1` is needed in each file. The number goes up if files would mean something
else than before, so that an old file is never read wrongly. A file with a higher number
is refused, with the message that a newer version of Cobaltite is needed.

### Principles

1. **The built-in dialects are such files too.** If the format cannot say what we
   need ourselves, it is not good enough.
2. **Unknown stays unknown.** What neither a file nor those it extends say is
   reported as not known, and never guessed. `"unknown"` takes back an inherited
   value. For three rules under `run` a file which extends no other, or one
   without them as `FUJITSU` and `common`,
   [has a value without naming it](../using/rule-files.md#which-value-counts).
3. **Mistakes are errors.** An unknown key or value is reported with its line, as in
   `cobaltite.toml`.
4. **A value is replaced as a whole.** Tables such as `signed` above are one value.
   If they were merged, sizes of the parent would remain between the new ones. The rows
   in [`move` and `compare`](#moves-and-comparisons) are no values: each pair is a rule.

### What is a dialect?

The built-in dialects are a fixed list with variants such as `FUJITSU64`. But what a
program does depends on the compiler, its version, *and* its options. So a rule file
describes one environment: "our Micro Focus 12 with `IBMCOMP`". Options are fragments
to extend.

Syntax remains a separate choice. `syntax` in a rule file names the dialect for strict
mode, and `syntax` in `cobaltite.toml` still overrides it. A version in it must be one of the
[releases](#releases-of-compilers), in any case. Another one, as `MF:2.4`, or one of a dialect without such a file, as
`GC:3.2`, is an error with its line, also with `--dialect`. It is never taken for the latest version.

`platform = "windows"` or `"unix"` tells the operating system the programs were compiled and
executed on, where a compiler has other defaults for each. No built-in rules set it: without it, what
depends on it is refused. Cobaltite does not take the machine it runs on instead, which need not be
the one the programs were made for. The interpreter, compiled programs and Java follow it alike. For
Micro Focus it decides:

- the defaults of `DBCS` (HRCDRHCDIR2I) and `EOF-1A` (GUID-F58A04C3);
- the separator of file names, `\` or `/` (BKFHFHNAMEU002), and `COPYEXT` (HRCDRHCDIR27), the
  extensions of copybooks;
- how lines of `LINE SEQUENTIAL` files end: x"0D0A" on Windows, x"0A" on UNIX (BKFHFHORGSS005). On
  Windows a line that ends with x"0A" alone is read too; on UNIX a line read with x"0D0A" has a control
  character without a NUL before it, which ends the program as not known. Without `platform`, such a
  file is neither read nor written: the program ends at the first `READ` or `WRITE` of a line, with a
  message that tells how to set it;
- whether the options `-C` of `$COBDIR/etc/cobopt` and of `COBOPT` count: on UNIX alone
  (GUID-BC811861);
- the size of `RETURN-CODE` with `P64` from level 20 on: 8 bytes on UNIX (HRCDRHCDIR5S). On Windows, and without
  `platform`, such programs get layouts but are not run, as the pages disagree there (see `P64` in
  [compatibility.md](../dialects/compatibility/README.md));
- the size of pointers and of `RETURN-CODE` where neither `P64` nor `NOP64` is given: 8 bytes on UNIX, 4 on Windows. Without
  `platform` a program is refused where the size shows ([who is affected](../using/directives.md#the-size-of-pointers-and-return-code)).

Where `platform` is not set:

- Micro Focus programs that read or write `LINE SEQUENTIAL` files end there.
- With `$COBDIR/etc/cobopt` present or `COBOPT` set, even empty, every Micro Focus source is refused
  before it is read, with a message that names the file or the variable and the `platform` setting.

A `RETURN-CODE` of 8 bytes (`RTNCODE-SIZE"8"` of Micro Focus) reaches the system as its low 32 bits. No page
tells what the system gets from 8 bytes, so this is what Cobaltite does, not what a manual states.

- The interpreter, compiled programs and Java all keep the low 32 bits.
- The exit status of the run is then the low byte, as with 4 bytes.
- `run --json` reports these 32 bits as "returned", so a value beyond them shows as another number.

### Where a rule comes from

A wrong rule does more harm than a missing one, so a file can say how its rules are known:

```toml
[evidence]
"storage.binary" = "measured"    # with the compiler
"storage.sync" = "manual"
"move" = "assumed"
```

- The key is a rule, or a section for all in it. The smaller one counts.
- **It is also for what is inherited**, so a file can say that a rule of the parent was
  measured for this environment. If a file changes a rule, what its parent said of that
  no longer counts.
- Evidence for something which has no value is an error.
- What is not mentioned is shown as `-` by `cobaltite rules`, and is used as if it was
  known. So are some rules of the built-in files of which we have not noted the source.
- `"standard"` is for a value from the standard which the vendor's manual says that the compiler has, where that manual itself
  is silent. It counts as `manual` everywhere; only `cobaltite rules` shows the difference.
- `"open"` is for a standard which leaves something to compilers, or a manual which tells that the result
  cannot be foretold: the value is one which is possible. For `layout` and `check` this is the same as `assumed`. `run` does not name these. A value of GnuCOBOL which cobc is measured to do
  otherwise in some cases has it too, with the cases in the file (`run.sign-of-zero`).

What follows from an `assumed` rule is not certain:

| Command | With assumed rules |
| --- | --- |
| `layout` | `!` after the offset of items whose place or length depends on them, or on the length of a currency string with a character of several bytes ([UDT066](../unspecified-behaviour.md#registered-points)) |
| `check` | problems which depend on them are uncertain, and say so |
| `run`, `compile`, `java` | [name](../using/rule-files.md#rules-which-are-only-assumed) those in `storage` and `run`, as each can change what the program does; `run.moved-floats` only if the program gives a `COMP-1` or `COMP-2` item a number by `MOVE`, `VALUE` or the like, and [four rules](#assumed-rules-of-micro-focus) only if it uses them where no page tells |

To find out what depends on them, the program is analysed once more as if they were not
known. What is different then depends on them. So no rule needs code of its own for this.

### Assumed rules of Micro Focus

With Micro Focus `run`, `compile` and `java` name a rule as "only assumed" where the program uses a part of it that no page settles. A program for 11.0 or later (`--dialect MF` is 12.0) which only shows characters, numbers of `USAGE DISPLAY` and the status of files gets no such message.

| Rule | Told for | Not told, as a page has it |
| --- | --- | --- |
| `run.byte-order` | a program with `COMP-5`, `BINARY-LONG` and the like, pointers or `USAGE INDEX`; with `RETURN-CODE` as `COMP-5` (`RTNCODE-TYPE"COMP5"`); with `ADDRESS OF` as an argument of `CALL`; with arguments or parameters `BY VALUE`; with `GIVING` or `RETURNING` of `CALL`, of the header, of `GOBACK`, `EXIT PROGRAM` or `STOP RUN`; with classes and objects (hash values, and numbers passed to methods of the class library); or with SQL that has length or binary fields of its own: `EXEC SQL VAR` with a `VARCHAR` type, SQLDA, `ALLOCATE DESCRIPTOR`, `SQL TYPE`, `GEN-SQLCA`. The machine is taken for x86 or x86-64 | the value on these machines, on Windows and Linux: `prenvi` of Object COBOL 4.1, wsr1742952511382. Others can differ (bhx1742953021833) |
| `run.program-names` | a program with `CALL`, `CHAIN`, `CANCEL`, `SET ... TO ENTRY`, `ADDRESS OF PROGRAM`, `LINK`, `XCTL`, `WHENEVER ... DO CALL` or the class `entryCallback`: letters do not count, which is `NOCASE` | with `platform = "windows"`, with `platform = "unix"` from level 16 and with `MF` alone (the default `CASE`, which matches the page), with the directive `CASE` or `NOCASE`, and up to level 15 (cyadir; the page gives `NOCASE` on every platform). Not for Windows levels 16 and 17, whose page names no platform, nor without a platform at levels 16 and more and with `MF` alone (HRCDRHCDIR1R, [evidence](../evidence/micro-focus.md#mf-case-default)) |
| `run.display-comp-5` | `DISPLAY` or `EXHIBIT` of `COMP-5`, `BINARY-LONG` and the like without a sign, with decimals or with other than 4 or 9 digits; of `COMP-X` with more than one byte or with decimals | `S9(4)` and `S9(9)`: `prh2cp` of Object COBOL 4.1, kft1742952402734, vlkfnvUf_D5mIsajCK~khA. `PIC X COMP-X`: mzy1742953323607 |
| `run.display-numbers` | `DISPLAY` or `EXHIBIT` of a number of another usage: `COMP`, `BINARY`, `COMP-3`, `COMP-6`, `COMP-1`, `COMP-2`, or a special register such as `RETURN-CODE`; before 11.0 also of `USAGE DISPLAY` with a sign which is not `SEPARATE`, but not at 3.0 with a dialect of the mainframe | the rest of `USAGE DISPLAY`: release notes of 11.0 (p. 9), gwe1742953112886_2, HRLHLHPDF80D; `LENGTH OF`, which is `9(9)` (HRLHLHCLANU020) |

If the programs run on Windows, this rule file says so, and the first two are not named any more:

```toml
format = 1
name = "our-machine"
extends = ["MF"]
platform = "windows"

[run]
byte-order = "little-endian"
```

For another machine, see [Micro Focus COBOL 3.2J on Solaris](#micro-focus-cobol-32j-on-solaris). With `platform = "unix"` the names are those of `CASE` from level 16 and with `MF` alone, as the page has it; up to level 15, on Windows and without a platform they are those of `NOCASE` ([the default on UNIX](../using/program-names.md#the-default-on-unix)).

### When rules are missing

| Feature | Without the rule |
| --- | --- |
| Layouts | no layout for the item, and the message names what is missing |
| Checking types | a remark instead of a problem, as today |
| `cobaltite run` | refuses unless all rules in `run` are known |
| `cobaltite java` | refuses unless those in `storage` and `run` are those of IBM |

### Releases of compilers

Which releases of a compiler are told apart is data too: one file for each vendor in
[releases](../../crates/cobaltite-rules/releases). `--dialect MF:VC-2.3-U2` takes its names from there, and so do the marks of the grammars.
A new release of a level which is there already needs only a few lines there. Two things also need a change of Rust:

- a new table of reserved words also goes into the list of `apps/cobaltite-lsp/src/words.rs`, by hand;
- a new level of Micro Focus also goes into the lists of `src/options/dump.rs`, and what differs there in what a directive
  does into `directives/MF.toml`, and, where it computes, `src/options/mf.rs`.

```toml
[release."VC-2.3-U2"]
parent = "VC-2.3-U1"
level = 18
words = "3.0"
title = "Visual COBOL and Enterprise Developer 2.3 Update 2"
```

| Key | Meaning |
| --- | --- |
| `parent` | the release before it on its line; only the first has none |
| `level` | its level of `MFLEVEL` (HRCDRHCDIR4E) |
| `words` | its table of reserved words, a file of `words/mf`; a release with a `level` needs one |
| `title` | the product, as messages name it |
| `stands-for` | only another name for that release, the last one of its level: `MF:LEVEL-18` is `MF:VC-2.3-U2`, and what holds since 2.3 holds for it |
| `was` | the name which the release had before. It is not taken: the message on it says the new one |
| `checked = { storage = "pages" }` | the built-in storage rules of the dialect are known to hold at the release, by these pages. Without it `layout`, `run` and `rules` refuse the release unless `--rules` gives them |

- The parents, not the numbers, tell what came before: Net Express and Server Express both come from Object COBOL 4.1.
- `latest` at the top is what `MF` alone means.
- `patches = ["WP", "HF", "PU"]` at the top: a name such as `NE-5.1-WP7`, a listed release with one of these and a number after it, is taken as that release, with a warning. A patch which changes something gets a release of its own.
- These are errors, with their line (`tests/releases.rs`): an unknown key, a parent which is not above, a name given
  twice, a `vendor` which is not the name of the file, a `level` without `words`, a `was` which is a name of another
  release, and a `stands-for` which is not the last release of its level.

#### Rules by release

A rule file says with `since` what is not the same at all releases. Its `vendor` is the one whose releases it names. The
values above are those of the first release:

```toml
vendor = "MF"

[storage]
bit = "unknown"

[since."level 14".storage]
bit = "packed"

[since."NE-3.0".run]
size-error-bytes = "notrunc-cut"
```

- A key of `since` holds as for [directives](#directives-by-release): from that release on, for all which come from it, up to
  the next one which has the rule; `level 14` is every release of that level or above.
- `MF` alone, and a file which extends `MF`, have the values of the last release.
- A version in `--dialect` or `syntax`, also in `syntax` of a rule file, gives each of these rules its value there. A value which a rule file gives without `since`, or an option, stays.
- These are errors, with their line (tests in `src/file.rs`): `since` without `vendor`, or `vendor` without `since`; an unknown
  release, rule or value; a `since` out of the order of the releases; a rule without a value for the first release; `name`,
  `syntax` or `platform` in it.
- A file of the user can have `since`, `[release]` and `[directive]` too, which count before the built-in ones ([guide](../using/rule-files.md); `tests/user_rule_files.rs`). There a rule needs no value for the first release: without one, what the files before say holds up to the first `since`. Its releases are, for the code and the built-in files, the built-in release from which they come.

#### Rules of the dialect of the source

What follows from whose source it is, and not from how it is executed, is in [dialects](../../crates/cobaltite-rules/dialects):
what `::` or a comma in subscripts is, which currency signs there can be, or whether `ENTRY` is there.

- `common.toml` has each rule with what it means and the value for every dialect which says nothing else; a file for a dialect has only what differs, with the page. `none.toml` is for rules without a syntax.
- With `vendor` and `since` a rule has another value from a release on, as in the rule files.
- They go with `syntax`, not with the rule file: a file which borrows how another compiler executes programs keeps the rules of the dialect of its syntax. So a rule file cannot have them.
- `tests/dialect_rules.rs` compares each rule at every release with the dialect and level it stands for.

#### Directives by release

Which release has which directives and which of their values, where in a source they can be, and the defaults which differ by
release are in [directives](../../crates/cobaltite-rules/directives), one file for each vendor; Micro Focus is the only one so
far. What a form of a directive does is in the same file, except what computes, which names a function of `src/options/mf.rs` by `code`.

```toml
[[SSRANGE.form]]
value = "2"
point = "UDI073"
why = "ssrange-2-untold"
since."VC-3.0" = { has = true }
setting = { part_checks = "inside" }

[[CHECKDIV.form]]
value = "ACOS"
has = false
why = "checkdiv-came-with-4.0"
since."VC-4.0" = { has = true }
rules = { "run.division-by-zero" = "dividend" }

[[ANALYZE.form]]
any = true
outside-only = "in the source, as its page does not let it be in $SET (cyadir of Object COBOL 4.1)"
```

```toml
[COMP5-BYTE-ORDER]
has = false
since."VC-2.1" = { has = true }
since."VC-2.3" = { has = false, why = "comp5-byte-order-gone-with-2.3" }

[[RECMODE.form]]
value = ["ENTCOBOL", "MVS", "OS390", "VSC21", "VSC22", "VSC24"]
has = false
why = "recmode-came-with-level-12"
since."level 12" = { has = true }

[PRESERVECASE]
page = "HRCDRHCDIRC9"
has = false
set = "any"
since."VC-2.1" = { has = true, default = "NOPRESERVECASE" }
since."VC-2.3-U1" = { default = "PRESERVECASE" }

[[SSRANGE.form]]
value = "2"
point = "UDI073"
why = "ssrange-2-untold"
since."VC-3.0" = { has = true }
```

| Key | Meaning |
| --- | --- |
| `has` | whether the first release has it; true if it is not said |
| `since."<release>"` | the same from that release on, for all which come from it, up to the next `since` |
| `since."level 12"` | the same for every release of that level or above, on every line of products |
| `why` | the text of `[why]` which tells why it is refused where it is missing; without it that of `[missing]` for the release |
| `[[<name>.form]]` | a form of a directive: `value` (one or a list), `other-than` (any value but these), `plain = true` (no argument), `empty-parens = true` (no argument in parentheses, told from a plain form), `no-value = true` (no argument, or more than one), `any = true` (any arguments); with `no = true` it is the form with NO (`no = true` alone is the form with NO without a value) |
| `nothing = true` | the form changes nothing |
| `refused = "text"` | the form is refused, with this reason |
| `outside-only = "text"` | the form is taken only from outside the source; the text is why not in `$SET` |
| `unsettled` and `unsettled-why` | the form is there, and this point of `unspecified/*.toml` decides what it does; `unsettled-why` tells what no page says |
| `rules = { "key" = value }` | rules of the rule files; `open = true` gives evidence `open`, else `manual` |
| `setting = { key = value }` | one field of `Settings` of `src/options/settings.rs`, or one of the settings which `src/options/mf.rs` names there |
| `code = "name"` | a function of `src/options/mf.rs`, for what computes |
| `point` | in a form, in place of `has`: no page tells whether the release has it, and this point of `unspecified/*.toml` decides; `why` tells what is not known |
| `page` | the page of the directive |
| `set` | where `$SET` can have it: `any`; `initial` or `first-line`, only before the first line of code, by the word of its page; `before-program`, before the first program where it changes something, which holds if nothing is said; `never` |
| `set-why` | the text of `[why]` for a wrong place, in place of the usual one, which names `page` |
| `default` | the form which holds if none is given, as `"NOFASTINIT"`; false if the file does not tell it |

- A directive of which none of this has to be said needs no entry.
- `set`, `set-why` and `default` can be in a `since` too. What a `since` does not say stays as it was. A form can have `set` and `set-why` of its own, without a `since`.
- A form has at most one outcome, and an outcome can be in a `since` too, so that it changes by release. Where several forms match a directive, the first which says what it does counts.
- Only what is given is checked, not what another directive sets.
- These are errors, with their line (`tests/directive_files.rs`): an unknown key, release or text, a text which nothing uses, a
  `since` out of the order of the releases, one which names a level as a release (`LEVEL-12` is only Net Express 5.1), a
  directive or a form given twice, also with NO (`[NOA]` and `[A]`), a missing form without `why`, a value which is not in
  capitals, a `set` without the page or text which it needs, a `default` which is no form of the directive, more than one outcome of a form, `unsettled` without `unsettled-why` or a point which is not one, an outcome value of another type, `open` or `unsettled-why` without its key, and `plain`, `empty-parens`, `no-value` or `any` with another value than true.

- `tests/directive_files.rs` reads outcomes and selectors of forms, and `src/options/dump.rs` checks that every setting and
  code which the file names is known.

Two tests watch over what differs by release:

- `src/options/dump.rs` compares a hash of what each option does at each release with the one it had. Its heading says
  which combinations of options, platform and policy it leaves out.
- `tests/dialect_questions.rs` has the places in the code which still ask for the dialect. The list may only get
  shorter. It also counts the places which ask for the dialect only for a text which cites a page.

#### Directives which set others

What `DIALECT` sets with each dialect, by release, and what `ACU`, `RM`, `NORM` and `MS` set is in
[directive-sets](../../crates/cobaltite-rules/directive-sets), one file for each vendor; Micro Focus is the only one so far. Its
head tells every key.

```toml
books = ["NE-3.0", "SX-2.0", "...", "VC-5.0", "VC-6.0"]
each-dialect-from = "VC-2.1"

[dialect.ACU]
page = "GUID-04C1CFF2-F851-4315-8425-CD03165272E6"
rules = { "names.keys-qualified-by-file" = true }
sets = '''ACU ACUCOMMENT ACUSYNC ... TRUNC"ACU"'''

[[differs]]
dialects = ["ANS85"]
at = ["VC-5.0"]
remove = '''...'''
add = '''...'''
```

| Key | Meaning |
| --- | --- |
| `books` | the releases from which on the pages of the dialects are others; the book of a release is the last one from which it comes |
| `each-dialect-from` | the first book which has a list of each dialect |
| `other-directives` | directives of the lists which the file in `directives` does not have |
| `[directive.<name>]` | what a directive sets, with its page |
| `[dialect.<name>]` | what a dialect sets by the last book, in the order of its page, as a later item overrides an earlier one |
| `also`, `called` | other names of a dialect: always, or only in some books |
| `rules` | rules which a dialect sets beside its list; any other dialect sets them back to `[without-dialect]` |
| `instead` | the rules which a directive of the list sets there, in place of what it does alone |
| `[[differs]]` | how the lists of some books differ from the last one: `remove` and `add` |
| `[[list]]` | a whole list, for the books before `each-dialect-from`; with `only-grammars = true` only for what the grammars read |
| `[[untold]]` | a dialect which is refused in some books, as no page gives its list, and `why` |
| `[grammars]` | the book whose lists the grammars read where the settings refuse the dialect |

- A new release with other lists needs a new last entry in `books` and `[[differs]]` for the one before it, but no change of Rust.
- These are errors, with their line where one can be named (`tests/directive_sets.rs`): an unknown key, release, rule or value; `books`
  out of the order of the releases; a dialect given twice; `[[differs]]`, `[[untold]]` or `[[list]]` with a dialect which the
  file does not have or a book in which it cannot be; two lists or two reasons for one dialect in one book; a dialect with a `[[list]]`
  for the settings which has neither that nor `[[untold]]` in another book before `each-dialect-from`; a directive which neither the file in
  `directives` nor `other-directives` has, and one of `other-directives` which no list has; a rule which
  `[without-dialect]` does not set back; and an `instead` for a directive which the list does not have.

## Moves and comparisons

Each pair of kinds is a rule, which is `true`, `false` or not known:

```toml
[move]                            # from, then to
decimal = { alphanumeric = true, national = false }

[compare]                         # the order does not matter
pointer = { integer = true }
```

The kinds are `group`, `alphabetic`, `alphanumeric`, `alphanumeric-edited`, `integer`,
`decimal`, `computational-integer`, `computational-decimal`, `floating-point`,
`numeric-edited`, `national`, `pointer` and `index`. The computational ones are binary or
packed: IBM compares numbers of characters with texts, but not these. `decimal` is a number
with decimals.

`false` is a problem. If it is not known, there is a remark that not all compilers can do
it. Four rules in `types` are about literals and `STRING`, see
[IBM.toml](../../crates/cobaltite-rules/rules/IBM.toml).

Those for IBM are from the tables of its Language Reference 6.4. Those for GnuCOBOL were
measured, each pair with `-std=default`, `ibm` and `mf`. The other dialects only have what
these two agree on. Two things were wrong before: a pointer compared with a number was
accepted for all dialects, though neither allows it; and packed numbers compared with texts
were not reported for IBM.

Micro Focus compares an integer of any usage with characters: "The numeric operand is treated as if it were moved to a USAGE
DISPLAY item of the same size" (HRLHLHPDF60C).

- `COMP`, `COMP-3`, `COMP-5` and `COMP-X` items are compared by their digits, without the sign, as `MOVE` to characters gives them (HRLHLHPDFA02).
- A number with decimals is refused, as the operand "must be an integer data item or an integer literal".
- An item of `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` or `BINARY-DOUBLE` is refused, as it can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02).
- The other dialects refuse binary and packed items there.

`MOVE` to and from numbers and numeric-edited items of Micro Focus ([what users have to change](../using/numbers.md)):

- An index-name or an index data item is no operand of `MOVE` (HRLHLHPDFA02): refused before the run.
- An alphanumeric literal of digits is an unsigned integer of up to 38 digits. One which does not represent an integer gives zero, with a warning; `check` has the error `check.moves.not-integer` (HRLHLHPDFA02). Digits with a sign or with spaces are refused ([UAR014](../unspecified-behaviour.md#registered-points)). With `RM` the characters are moved as they are.
- `ALL` with digits is repeated to the character positions of the item and moved as an unsigned integer (HRLHLHCLANU014F004): `ALL "12"` to `PIC 9(3)` gives 121. For a number which is not of `USAGE DISPLAY` or `NATIONAL` it is refused where the result depends on their count ([UAR015](../unspecified-behaviour.md#registered-points)).
- An edited item whose characters do not fit its picture is zero as a number (HRLHLHPDFA02).
- `VALUE` of an edited item with a numeric literal is as a `MOVE` of it, but independent of `BLANK WHEN ZERO`: `VALUE 0` of `PIC ZZ9.99 BLANK WHEN ZERO` is `  0.00`. A level 88 of the item has its number edited in the same way, for `SET` and in conditions; a text is taken as it is (HRLHLHPDFC03). Only `SET` with the literal 0 for an item with `BLANK WHEN ZERO` is refused by default ([UDT061](../unspecified-behaviour.md#registered-points)). A literal with a sign is refused, as only a signed numeric item can have one (HRLHLHPDF40R).

## Marks in grammars

`%only(MF GC)` marks a part of a grammar without changing what is parsed. These work the
same way, up to the end of the sequence they start:

| Mark | `Access` | The statement |
| --- | --- | --- |
| `%read` | `Read` | uses the value |
| `%write` | `Write` | gives a value which does not depend on the old one |
| `%update` | `Update` | gives a value which depends on the old one |
| `%readwrite` | `ReadWrite` | uses the value, then gives another |
| `%length` | `Length` | only uses the length |
| `%any` | `Any` | may do anything |

- **The innermost mark counts.** But in `MOVE A TO B(I)`, `I` is always read, whatever
  the mark of `B` is. So are items in conditions, calculations and arguments of
  functions, and below `LENGTH OF` only the length counts.
- A mark does not reach into other statements, such as those after `ON ERROR`.
- **No mark means `Any`** in statements which users add.
- **The statements in `Cobol.kg` have no marks yet.** What these do is told by a table
  in [uses.rs](../../crates/cobaltite-semantics/src/uses.rs). If there is a mark, it
  counts instead. So a rule which replaces a built-in one only needs marks where it does
  something else.
- The syntax tree keeps the mark in its nodes (`Tree::access`), so
  `cobaltite_semantics::analyze` needs nothing more. They are not in the XML, and
  queries do not see them.

What stays in Rust, as it is not about the place of an operand:

- `CORRESPONDING`, which depends on the items of both groups.
- Effects without a name in the statement: `FILE STATUS`, `SQLCODE`, the length of
  a table. `FILE STATUS` is already set by any statement which names the file, also
  by one which the user added.

## Changing only a part of the grammar

A folder for `--grammars` does not need copies of the built-in files, which would miss
all later corrections. A file with a name of its own extends one of them, and only has
what is different. With `Our.kg` in the folder, a statement of a preprocessor is known:

```
grammar Our extends Cobol.

extend def statement = fetchRateStatement end
extend def verb = FETCH-RATE end

def fetchRateStatement =
    FETCH-RATE ( %read identifier | literal ) INTO ( %write identifier )
end
```

- `extend def` adds to a rule; it is tried before what the rule has itself. `def` with
  the name of a built-in rule replaces that.
- `Our` can extend `Cobol`, `SQL`, `CICS`, `Directives` or `CobolPreprocessing`.
- **No quotes around a new keyword.** Quoted words are not reserved, so in
  `MOVE X TO Y FETCH-RATE A INTO B` without a period, `FETCH-RATE` would be one more item
  which the `MOVE` sets.
- **A new statement also has to be in `verb`**, or else it is not found after another
  one without a period.
- Names in it are looked up as everywhere else. The [marks](#marks-in-grammars) tell
  whether it sets or uses them.

## Trying it out

### 1. The storage rules of all dialects

All seven dialects are rule files now. Sizes and alignment were compared with the
code before, for 144,648 combinations of dialect, usage, picture and sign: no
differences.

The real test was `-std=ibm` and `-std=mf` of GnuCOBOL, which we did not have
before. They are options of a compiler we can run, so they stand for the options
of those we cannot. They are `GC+IBM` and `GC+MF`, and
[compare_layouts.rs](../../crates/cobaltite-semantics/examples/compare_layouts.rs) compares
them with cobc. The other `-std` have files for their layouts only, see
[gnucobol-layout.md](../dialects/gnucobol-layout.md#other-configurations).

Findings:

- **Measuring is needed.** The first version of both files was wrong, although it
  followed the configuration files of cobc. With `-std=ibm` only `COMP` gets other
  sizes, not `COMP-5`, which the format could not even say. With `-std=mf`
  `SYNCHRONIZED` has no effect.
- Digits are few, so tables can say what the code calculated before ("the fewest
  bytes which hold the largest value").
- Not everything is a number. Named choices are needed for `PIC X(n) COMP-X`, for
  `USAGE BIT`, for `SYNCHRONIZED` and for how items are placed.
- **`placing` is the limit in practice.** GnuCOBOL places slack bytes by another
  algorithm, not by other numbers (see [gnucobol-layout.md](../dialects/gnucobol-layout.md)). A
  compiler with a third way needs Rust.
- Leaving rules of `sync` out for `MF` and `HITACHI` gives what there was before:
  where aligned items are is not known.

### 2. The marks of difficult statements

This was only tried on paper. The built-in grammar does not have these marks yet.

`ADD`: what `TO` does depends on `GIVING`. The grammar already has an alternative for
each, so the marks just follow them:

```
where private def format2 =
    %not (CORRESPONDING | CORR)
    (%read identifier | literal)+
    [ to     : %read TO (identifier | literal) ]
    ( giving : GIVING (%write identifier [rounded])+ )
end

where private def format3 =
    %not (CORRESPONDING | CORR)
    (%read identifier | literal)+
    ( to : TO (%update identifier [rounded])+ )
end
```

`STRING` and `UNSTRING`: today the keywords before an operand are searched for
`INTO`, `POINTER` and `TALLYING`. With marks that is not needed:

```
def stringStatement =
    STRING
    ( ( %read identifier | literal )
      [DELIMITED [BY] (SIZE | %read identifier | literal)] )+
    INTO (%write identifier) [[WITH] POINTER (%readwrite identifier)]
    ...

def unstringStatement =
    UNSTRING (%read identifier | %except(IBM ILE TANDEM ISO) literal)
    [ DELIMITED [BY] [ALL] (%read identifier | literal)
      ( OR [ALL] (%read identifier | literal) )* ]
    INTO (
      (%write identifier)
      [DELIMITER [IN] (%write identifier)]
      [COUNT [IN] (%write identifier)]
    )+
    [[WITH] POINTER (%readwrite identifier)]
    [TALLYING [IN] (%update identifier)]
    ...
```

`CALL`: `arg` is the same rule for all three, so its mark has to come from outside:

```
where def byReference =  %any  [[BY] REFERENCE] (modifier | arg)+  end
where def byContent   =  %read [BY] CONTENT     (modifier | arg)+  end
where def byValue     =  %except(ISO<2002) %read [BY] VALUE (modifier | arg)+  end
```

`READ`: `INTO (%write identifier_format2)` and `KEY [IS] (%read qualifiedDataName)`.

`SET`: the names come *before* the word which tells what happens to them. The rule has
to be split into alternatives:

```
( (%update setTarget)+ ( up:   UP   BY (%read identifier | integer)
                       | down: DOWN BY (%read identifier | integer) )
| (%write setTarget)+ ( to: ... )
)
```

Findings:

- All six can be written. `WRITE ... FROM` and `INSPECT` have to be split like `SET`.
- Splitting makes the parser read the names twice. This has to be measured for
  `WRITE` and `INSPECT`, which are frequent.
- A split must not change the syntax tree, as XPath queries of users depend on it. The
  grammar tests can tell.
- Marks only say what is read and written. That an operand must be an integer, for
  instance, stays in `types.rs`. Such marks could follow later.

### 3. A user with an option and a statement of their own

Micro Focus with `IBMCOMP`, and a preprocessor with the statement
`FETCH-RATE currency INTO rate`. They would write:

1. `our-mf.toml`, as in the [example](#example): a few lines. This works now.
2. `Our.kg`, as [above](#changing-only-a-part-of-the-grammar), which works now, with
   the marks:

   ```
   def fetchRateStatement =
       FETCH-RATE (%read identifier | literal) INTO (%write identifier)
   end
   ```
3. In `cobaltite.toml`, the rule file and the folder of `Our.kg`.

Findings:

- The keyword was quoted in the first version, and nothing said why the statement was
  not found. Trying things with a small program is as needed here as for rules.
- Control is taken to go on after an unknown statement. One which ends the program,
  or goes to a paragraph, cannot be described. That may need marks as well.

## Run-time rules

What programs do when they are executed is in the sections `run`, `run.files` and
`run.sort`, such as `inspect = "by-phrase"` or `"by-position"`. Two files have
all of them, [IBM-run](../../crates/cobaltite-rules/rules/IBM-run.toml) and
[GC-run](../../crates/cobaltite-rules/rules/GC-run.toml), which the dialects `IBM` and `GC`
extend. What each rule means is told in
[run.rs](../../crates/cobaltite-rules/src/run.rs).

### Options in the source

Options in the source, such as `CBL TRUNC(BIN)`, change the rules of the program they are for, see
[options.rs](../../crates/cobaltite-rules/src/options.rs). They win over all rule files, and the evidence of the rule is then that of the
option. [This is what they do](../dialects/compatibility/options.md#options-in-the-source). These values are for options of IBM, and can also be
in a file:

- `arithmetic = "limited-31"`: as `limited`, but with 31 digits, for `ARITH(EXTEND)`. `max-digits` should be 31 with it. With both, an intermediate result with more digits loses the first ones, with a warning, and is no size error ([what that changes](../using/other-results.md#more-than-30-digits-on-the-way)).
- `arithmetic = "os-vs"`: the intermediate results of OS/VS COBOL (Appendix D of GC26-3857-3), for `ARITHMETIC"OSVS"` of Micro Focus; see [compatibility.md](../dialects/compatibility/options.md#options-in-the-source). `max-digits` should be 18 with it.
- `display-numbers = "sign-in-front"`: `DISPLAY` shows the sign as a character of its own, for `DISPSIGN(SEP)`.
- `display-numbers = "micro-focus-compat"` and `"micro-focus-sep"`: as `"micro-focus"`, with the sign in the last digit or in front, for `DISPSIGN"COMPAT"` and `"SEP"` of Micro Focus with a dialect of the IBM mainframe (GUID-D16C5A95).
- `display-numbers = "micro-focus-comp-3-compat"` and `"micro-focus-as-stored"`: as `"micro-focus"`, for the directives and dialects of the IBM mainframe without `DISPSIGN`. `COMP-3` with a sign is the point [`UDT078`](../unspecified-behaviour.md#registered-points) with both; with the second, for release 3.0, `USAGE DISPLAY` has an included sign as it is stored (release notes of Visual COBOL 3.0, 2879364).
- `integer-dates = "lilian"`: the day 1 of functions is 15 October 1582, and not 1 January 1601, for `INTDATE(LILIAN)`.
- `quote = "apostrophe"`: what the figurative constant `QUOTE` is, for `APOST`.

Of Micro Focus, the directives from outside the source come first: those of `cobol.dir`, of the options of `cob`, of `cobaltite.toml` and of the command line. A directive of `cobol.dir` which the books of the chosen level do not have is passed over with the remark `PRT002` at Enterprise Developer 2.1 to 2.3 before 2.3 Update 1 and Server Express 4.0 SP2, whose compilers go on without it (HHBUCHCOMP09); at other levels it is refused. A parameter in apostrophes, as `OOCTRL'-W'`, is refused everywhere. [Details](../evidence/micro-focus.md#mf-directive-quotes).

### The COBOL 85 standard

[ISO1985](../../crates/cobaltite-rules/rules/ISO1985.toml) is for `--dialect ISO:1985`, the COBOL 85
standard.

- It has what the standard tells, with the page of each rule in
  [its text](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf), and where that leaves
  something to compilers it extends `GC`, with `open` as evidence.
- The amendment for functions is not in that text.
- This is not the same as `cobc -std=cobol85`. By the programs of `probe` that has only three of the
  rules in `run` otherwise than cobc by default: `independent-segments`, which then is as in the
  standard, `data-without-value` and `files.assigned-name`.
- Four tests of the COBOL 85 test suite [still fail with it](../dialects/compatibility/README.md#the-cobol-85-test-suite).

### Micro Focus

[MF-run](../../crates/cobaltite-rules/rules/MF-run.toml), which `MF` extends, has nearly all of them, most
from the manuals of Visual COBOL 8.0 and with its default directives.

- Each tells the page where it is.
- The others are not known, and the file says why, as for `display-numbers`, which is known only
  in part. Few programs depend on these. They are refused, with the name of the rule, and all
  others are executed.
- Each rule, known or not, is pinned by a test: the programs of `crates/cobaltite-rules/probe` are
  executed with these rules and have to give their values, or be refused where they are not known,
  and `every_rule_of_micro_focus_is_tested` in `crates/cobaltite-interp/tests/micro_focus_probes.rs`
  fails for a rule without a probe or a test, with its page or what was checked.

There are no such rules for Fujitsu. Hitachi COBOL2002 has the rules of [below](#hitachi-cobol2002).

What is still not known for Micro Focus, after all the manuals here were searched:

- Whether a program in another one has its own `SORT-RETURN` (`sort.sort-return`). Only `JSON-CODE` and `JSON-STATUS`
  are told to be `GLOBAL` in the outermost program (HRLHLHCLANU020).
- What `DISPLAY` shows of `COMP` with `COMP"UNPACKED"` and of `COMP-2` with `COMP2"DECIMAL"`, both with a sign: only that they
  get a separate sign (HRLHLHPDF80D).
- How `COMP-1` and `COMP-2` take part in arithmetic of 40 digits, also with exponents which are not integers. They are IEEE numbers of 6 to 7 and of 15 to 16 digits (the Programmer's Guide
  of Object COBOL 4.1, 1.4, and the User Guide of HP MPE/iX), with 2 digits in the exponent only (1.3 of the Programmer's Guide of Server Express 2.0), and the result of an operation in floating point is
  always rounded (Net Express 4.0, lrpdf6), but not with which precision the operations are done. This is the registered point `UAR001`, asked for a receiver only where [it makes a difference](../unspecified-behaviour.md): `--unspecified UAR001=unguaranteed` takes the register of 40 digits with
  the exact value of the item, and rounds a floating-point receiver to the nearest number ([evidence](../evidence/micro-focus.md#mf-floating-items)).
- The precision of the numeric functions is settled by their representation `PIC SV9(39)ES9(4)` for Micro Focus
  (HRLHLHCLANU038, pzm1742953020927); the ten approximations are the point `UAR012` ([guide](../using/strings-functions.md)).

Programs which depend on these are refused. That positive numbers of USAGE `DISPLAY` have a `+` at
the end is concluded from the separate sign, and so done.

`MOVE` of `COMP-1` and `COMP-2`, and `COMPUTE` of one such item alone, are settled and run ([evidence](../evidence/micro-focus.md#mf-move-floating), [guide](../using/floating-moves.md)):

- To a fixed-point item it cuts the exact binary value and does not round: 8.7 gives 8.6 in `PIC 9V9`. `COMPUTE` with `ROUNDED` gives 8.7.
- To a `COMP-1` or `COMP-2` item it stores the nearest binary number, so 1.1 comes back as 1.1.

The manuals searched:

- the Japanese Language References of Visual COBOL and Enterprise Developer 3.0 to 11.0;
- Net Express 3.0, 3.1 and 4.0, and 5.0 with its statements;
- Server Express 1.0, 2.0 with its Programmer's Guide, File Handling and Error Messages, 2.2 SP1,
  all of 4.0 SP2 (Language Reference, Programmer's Guide, File Handling, Error Messages and the
  directives), and 5.0;
- Object COBOL 4.1 with its Programmer's Guide, and 4.1.20 for UNIX;
- COBOL for UNIX on HP MPE/iX 5.0;
- the pages here of Net Express 5.1 and 6.0, Server Express 5.1 and 6.0, Enterprise Developer 2.1,
  REUZE Developer 6.0 and Studio Enterprise Edition 6.0 for UNIX;
- Mainframe Express 2.5 SP1 and 3.0,
  Server Express 2.0.11 SP1, 4.0 and the English 4.0 SP1, the Object COBOL Developer Suite 4.1.40 and
  4.2, Net Express 5.0 WrapPack 3 and 5.1 WrapPack 1, and Enterprise Developer 2.1 in English: they tell
  nothing more ([evidence.md](../evidence/micro-focus.md#mf-old-manuals-download)).

These rules have values which are only for Micro Focus:

- `arithmetic = "40-digits"`: it calculates in decimal floating point with 40 digits.
  - One older book has another number: `ARITHMETIC"MF"` "evaluates each intermediate result using an internal
    floating-point register of 38 decimal digits" in Server Express 2.0.11 SP1 (`lrpdf6.htm`). The 24 other copies of
    the sentence here (Net Express 4.0 to 5.1 WrapPack 1, Server Express 2.2 SP1 to 5.1 WrapPack 2, Mainframe Express
    3.0, Enterprise Developer 2.1 HRLHLPDF603S005, Visual COBOL 11.0 and 12.0) say 40. A fact only: the rules are for 3.0
    and later, and keep 40.
- `files.length-of-record = "micro-focus"`: files with records of different lengths have headers of their own.
- `files.record-contains = "fixed"`: only `RECORD VARYING` and `RECORDING MODE V` make such files.
  - `"by-records"`: as `"all-records"`, but `RECORD CONTAINS` with one number does not give records
    which are described with different lengths the same one (`RECMODE"OSVS"`, HRCDRHCDIR5H).
- `occurs-count`: which values the item after `DEPENDING ON` can have where the length of the group or the whole table is used. With any other value the run ends ([who is affected](../using/occurs-count.md)). A number from 0 to below the first is the point `URR060` with the first two values, so `--unspecified URR060=unguaranteed` lets it be used.
  - `"in-range"`: from the first number of `OCCURS` to the second (Enterprise COBOL 6.4 Language Reference, p. 205; X3.23-1985, VI-27).
  - `"zero-for-one"`: the same, and 0 where the first number is 1 (Micro Focus, HRLHLHPDF40F and the example of abk1742952287635).
  - `"in-range-or-ends"`: as `"in-range"`, where the manual names an error for any other number, so no point (RM/COBOL, LRM p. 121 and error 102 of the User's Guide).
  - `"up-to-maximum"`: from 0 to the second number (GnuCOBOL without `-debug`, measured).
- `initialize-depending`: how many occurrences `INITIALIZE` of a group with `OCCURS DEPENDING ON` sets if the item with their number is outside the group.
  - `"as-receiver"`: as many as `MOVE` to the group, up to the number (GnuCOBOL, measured; RM/COBOL, LRM p. 335; Micro Focus from Net Express 4.0 and Server Express 4.0 SP1 to 6.0, HRLHLHPDF90B). With `ODOSLIDE` of Micro Focus it is refused as `URR059`.
  - `"forbidden"`: refused, for an occurrence of the table too (Micro Focus before that, lrpdf9; X3.23-1985, VI-91).
  - `"forbidden-for-groups"`: refused for a group with such a table in it, but not for an occurrence (Enterprise COBOL 6.4 Language Reference, p. 351).
  - `"all"`: all there can be; with `ODOSLIDE` it is refused (Micro Focus from 7.0 on, HRLHLHPDF90B; [who is affected](../using/initialize-depending.md)).
- `types.computed-subscripts`: what a subscript which is an arithmetic expression can have in it. The result is truncated.
  - `"truncated"`: any numbers (Micro Focus, HRLHLHCLANU045F002; `ISO:1985`).
  - `"of-integers"`: only integers, so an item with decimals is refused (GnuCOBOL, measured).
  - `"none"`: such a subscript is refused (IBM, RM/COBOL, Fujitsu, Hitachi).
- `types.sort-table-by-indexes = true`: `SORT` of a table in another one, without subscripts, sorts the occurrence which the first index of each table around it has (Micro Focus, HRLHLHPDFC04). Otherwise the subscripts have to be written.
- `types.sort-places = "restricted"`: `SORT` and `MERGE` of files are refused in the declaratives and in a procedure of a `SORT` or `MERGE`, and a file named twice in a `MERGE` (Micro Focus, HRLHLHPDFC04 and HRLHLHPDFA01; Enterprise COBOL 6.4 Language Reference, pp. 396 and 453; RM/COBOL, LRM p. 410; X3.23-1985, XI-16). `"any"`: they are not (the other dialects).
- `types.sort-registers`: what `SORT-CONTROL`, `SORT-CORE-SIZE`, `SORT-FILE-SIZE`, `SORT-MESSAGE` and `SORT-MODE-SIZE` are in the data flow of the graph.
  - `"read-by-sort"`: `SORT` and `MERGE` of files read what the program moved to them (Enterprise COBOL 6.4 Language Reference, pp. 21 to 30).
  - `"constant"`: they hold only spaces or zeros, and no statement reads them by itself (Micro Focus, HRLHLHCLANU020).
  - Without a value, as for the other dialects, the graph has them as `unknown`.
- `performs-left`: what becomes of a `PERFORM` which a `GO TO` left, or which is executed again within itself ([guide](../using/control-flow.md)).
  - `"stay-active"`: it stays active, and each execution of `PERFORM … TIMES` has a count of its own (Micro Focus, HRLHLHPDFB01).
  - `"stay-active-with-one-count"`: the same, with one count for all executions (GnuCOBOL, measured).
  - `"any-end-comes-back"`: as that, and the end of the range of any active `PERFORM` comes back (GnuCOBOL with `-std=ibm` and `-std=mvs`, measured).
  - `"end-when-repeated"`: the same `PERFORM` executed again ends it and all since then (IBM and RM/COBOL, whose manuals do not tell it).
- `moved-floats`: what a `COMP-1` or `COMP-2` item gets from a `MOVE` or a `VALUE` of a number which it cannot hold: `"nearest"` (Micro Focus, [guide](../using/floating-moves.md); assumed for IBM) or `"toward-zero"` (GnuCOBOL).
- `types.any-length`: where a parameter of a program can have `ANY LENGTH`, so that its length is that of the argument of each `CALL` (HRLHLHPDF403 of 5.0 and later; lrpdf4 of Net Express 4.0; [guide](../using/any-length.md)).
  - `"contained"`: only in a program which is in another one (Visual COBOL and Enterprise Developer 2.1 to 4.0).
  - `"programs"`: also in an outermost program (Visual COBOL and Enterprise Developer 5.0 and later; Micro Focus without a version).
  - `"not-taken"`: not at all (the other dialects).
- `types.chain`: whose rules the statement `CHAIN` and the header `PROCEDURE DIVISION CHAINING` have: `"micro-focus"` (HRLHLHPDF806, [guide](../using/calls.md#chain)) or `"refused"` (the other dialects).
- `types.unbounded-receiver`: how long a group with `OCCURS UNBOUNDED` is where it receives something and the number of its occurrences is in it.
  - `"actual-length"`: as that number says (Enterprise COBOL 6.5 Language Reference, p. 210).
  - `"not-told"`: a receiver has its maximum length then, and such a group has none (Micro Focus, HRLHLHPDF40F; the other dialects). It is refused as `URR069`, unless that point is accepted.
  - `"beyond-storage"`: refused, as cobc 3.2 writes behind the storage (GnuCOBOL, measured).
- `types.occurs-unbounded`: whether there is `OCCURS UNBOUNDED` (Micro Focus from 3.0 on, HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, p. 209; cobc 3.2, measured). `types.unbounded-byte-length`: whether `FUNCTION BYTE-LENGTH` takes a group with it, as `LENGTH` does (p. 547).
- `types.length-of-element-alone`: whether `LENGTH OF` an element of a table needs no subscript, and is the length of one occurrence (Enterprise COBOL 6.5 Language Reference, p. 23).
- `types.composite-subscripts = true`: the subscripts of an item are checked together, so the place has to be within the table (Micro Focus, HRCDRHCDIR1H). `false`: each has to be from 1 to its number of occurrences (the other dialects).
- `types.inspect-trailing`: whether `INSPECT` has `TRAILING`.
  - `"format"`: a format of its own, one phrase without `BEFORE` and `AFTER`, for a single character (Micro Focus from level 16 on, HRLHLHPDF90C).
  - `"phrase"`: a phrase as `ALL` and `LEADING` (GnuCOBOL, measured).
  - `"none"`: it is refused (the other dialects, and Micro Focus before level 16).
- `types.constant-signs`: what a sign with its digits right after it is where it follows an operand in the `VALUE` of a level 78, as in `10 -1`.
  - `"numbers"`: a second number, so the constant is refused (Micro Focus, HRLHLPDF603S001).
  - `"operators"`: the operator (GnuCOBOL, measured; the other dialects).
- `types.initialize-phrases = true`: `INITIALIZE` takes `WITH FILLER`, `TO VALUE` and `TO DEFAULT` (Micro Focus, HRLHLHPDF90B). `false`: it is refused with them (the other dialects).
- `types.sort-by-ebcdic-alphabet = true`: `COLLATING SEQUENCE` of `SORT` and `MERGE` takes an alphabet which `IS EBCDIC` (Micro Focus, HRLHLHPDF205). `false`: it is refused (the other dialects).
- `types.functions-by-repository = true`: an intrinsic function which the `REPOSITORY` paragraph names is taken without the word `FUNCTION`, and no name of the program can be that of one (Micro Focus from Net Express 3.1 and Server Express 2.0 on, HRLHLHPDF206). `false`: the paragraph changes nothing for `run` (the other dialects and the versions before).
- `types.optional-procedure-division = true`: a program without a Procedure Division runs and does nothing (Micro Focus, HRLHLHPDF601). `false`: it is refused (the other dialects). Divisions before the header of another source unit are refused in the source which starts the run, and no program for a `CALL` in another one (HRLHLHPDF101). Where they take in its `PROGRAM-ID`, they are refused in each.
- `types.programs-named-by-file = true`: the first program of a file has the name of the file if it has no `PROGRAM-ID` (Micro Focus, HRLHLHPDFX01). `false`: it has no name and is refused (the other dialects).
- `types.table-values = true`: `VALUE` with `FROM` and `TO` gives the elements of a table their first values (Micro Focus from level 12 on, HRLHLHPDF40R). `false`: it is refused (the other dialects).
- `types.comp-5-characters`: whether `PIC X(n)` with `COMP-5` is a number for GnuCOBOL and Micro Focus.
  - `"text"`: it is characters (the other dialects, and GC+GCOS where COMP-5 is packed decimal; measured).
  - `"number"`: it is a number of all that its bytes hold, with a level 88 too (Micro Focus, HRLHLHPDF40Q).
  - `"number-without-level-88"`: it is a number, but for an item with a level 88 directly under it, which stays characters (GnuCOBOL, measured with cobc 3.2).
- `types.texts-in-binary-groups = true`: an item in a group with `COMP` or `COMP-3` whose picture is no number is `DISPLAY`, and so is an edited one with `COMP-5` (Micro Focus, HRLHLHPDF40Q). `false`: it has the usage of the group, which its picture does not go with (the other dialects).
- `types.renames-of-renames = true`: a level 66 can rename another one before it (Micro Focus: Server Express from 2.2 on, and all from level 12 on, HRLHLHPDF40L). `false`: it is refused (the other dialects and the versions before).
- `files.into-with-varying`: how `INTO` of `READ` and `RETURN` moves the record if the `FD` or `SD` has `RECORD VARYING`.
  - `"group"`: as a group is moved, without conversion (the standard, X3.23-1985 VII-45; IBM, Enterprise COBOL 4.2 and 6.5).
  - `"group-except-lines"`: the same, but by the rules of `MOVE` for line sequential files, where the clause has no effect
    (Micro Focus, HRLHLHPDFB04, HRLHLHPDF40I).
  - `"move"`: as from a file without the clause (GnuCOBOL, measured with cobc 3.2).
  - GnuCOBOL moves the characters of the record with or without the clause, whatever its description is: `PIC 9(3)V9` with 12.3 is 123 in a number (measured).
- `files.longer-in-indd-outdd`: what becomes of more characters than a record of the files of `INDD` and `OUTDD` has.
  - `"cut"`: they are dropped (Object COBOL 4.1, cyadir, `SYSIN`).
  - `"as-statement"`: `ACCEPT` stops as `READ` does, and `DISPLAY` goes on in the next record (from Net Express 3.0 and Server Express 2.0 on,
    HRCDRHCDIR3O, HRCDRHCDIR4Z, HRLHLHPDF80D). See [ACCEPT from the file of INDD](../dialects/compatibility/option-effects.md#accept-from-the-file-of-indd).
- `files.advancing-names = "as-after-1"`: `ADVANCING` with `C01` to `C12`, `S01` to `S05` or `CSP` acts as
  `AFTER ADVANCING 1 LINE`, also where the statement says `BEFORE`, as on DOS, Windows and OS/2 of Object
  COBOL 4.1 (its Programmer's Guide, `prdevc.htm`).
- `files.same-area = "storage"`: the files of `SAME AREA` share all their storage, and so their records, whatever their
  organization.
- `reports = "micro-focus"`: as in COBOL 85, but a page ends with empty lines up to `PAGE LIMIT` in place of a form
  feed, and nothing comes before the first one.
- `reports = "ibm"`: printed as in COBOL 85. An item after `SUM` without `UPON` which is the `SOURCE` of DETAILs is added only for these,
  and `GENERATE` with the name of a report adds as if there were one for each DETAIL (COBOL Report Writer Precompiler, SC26-4301-03,
  pp. 183 and 214). Only the report-name qualifies an item with `SUM`, not its group (p. 312). See [totals](../using/report-totals.md).
- `reports = "gnucobol"`: as cobc 3.2 prints them. The report-name qualifies nothing, and the group of an item with `SUM` does (measured).
- `json-all-suppressed`: what `JSON GENERATE` writes for the group of `FROM` when `SUPPRESS` leaves nothing of it ([guide](../using/json-null.md#a-group-of-which-suppress-leaves-nothing-micro-focus)).
  - `"null"`: `null` (Micro Focus 3.0, GUID-EA039140).
  - `"empty-object"`: `{}` (Micro Focus from 4.0 on, GUID-EA039140 and bo4qNheOXKz7ZQdSPlaI1g; IBM and GnuCOBOL).
  - A rule file which does not have it is refused only for `JSON GENERATE` with `SUPPRESS`.
- `external-record-names`: whether the letters of the literal after `AS` or `BY` of an `EXTERNAL` record count ([guide](../using/calls.md#capital-and-small-letters-in-external-as)).
  - `"same-case"`: `"rec"` and `"REC"` are two records (Micro Focus, HRLHLHCLANU005).
  - `"any-case"`: they are one (the other dialects).
  - A rule file which does not have it is refused only for an `EXTERNAL` record with such a literal. Files have `files.external-names`.
- `literals-of-add`: what several literals in one operand of an arithmetic statement are for GnuCOBOL. `"together"`: their sum,
  one integer, and an item with the literal 0 behind it is the item; `"apart"` (GnuCOBOL with `-std=acu`): two operands, and
  the result is the absolute value (measured; [guide](../using/other-results.md#a-single-integer-added-to-a-binary-item-of-gnucobol)).
- `renames-moves`: what a level 66 which renames several items, or a group, is for `MOVE`, and one of a group alone wherever a group counts, as in a comparison with a national item or after `GIVING` ([guide](../using/move.md#a-level-66-of-several-items-or-of-a-group)).
  - `"group"`: a group, whose bytes are moved (all dialects but GnuCOBOL; HRLHLHPDF40L).
  - `"alphanumeric"`: an alphanumeric item (GnuCOBOL; measured with cobc 3.2).
  - A rule file which does not have it is refused only where such a level 66 is moved to or from anything but characters and bit data items, or given to `CHAIN USING`, and where one of a group alone is moved to or from a bit data item, compared with a national, DBCS or bit data item, or with characters by `DBSPACE"MIXED"`, stands after `REPLACING BOOLEAN BY`, or after `GIVING` of `STOP RUN`, `EXIT PROGRAM` or `GOBACK`.
- `string-operands = "checked"`: a group as the target of `STRING`, a `POINTER` too small for the text, `DELIMITER IN` and
  `COUNT IN` without `DELIMITED BY`, and a number as the argument of `REVERSE`, `UPPER-CASE`, `LOWER-CASE` or `TRIM` are errors
  (HRLHLHPDFC07, HRLHLHPDFC0B, HRLHLHPDF71A). See [what to change](../using/strings-functions.md).
- `fractional-position = "cut-or-rounded"`: a start or length of a part of an item which is no integer is cut in fixed point
  and rounded in floating point (HRLHLHCLANU045F005). With `"not-supported"` the run stops there.
- `unstring = "any-usage"`: the pieces of `UNSTRING` can go into numbers of any `USAGE` but floating point and into edited items, as by `MOVE`
  (HRLHLHPDFC0B). With `"display-only"` the items need `USAGE DISPLAY`.
- `numval-comma = "exchanged"`: with `DECIMAL-POINT IS COMMA` the comma and the point change places in the argument of `NUMVAL`,
  `NUMVAL-C`, `NUMVAL-F` and their tests (HRLHLHPDF710, HRLHLHPDF711, GUID-5166B535). With `"not-supported"` these are refused then.
- `numval-f-sign = "before-and-in-exponent"`: the exponent of `NUMVAL-F` needs its sign, see
  [NUMVAL-F](../dialects/compatibility/national-dbcs.md).
- `comp-5 = "wraps"`, for `COMP-5` and `COMP-X`: they get negative numbers as the complement of two, even if the
  picture has no sign, and whether there is a size error is by the digits of the picture.
  - Their `VALUE` is limited by the bytes, not the picture: `PIC 9(4) COMP-5 VALUE H"8AE9"` is 35561, stored
    E9 8A in the order of COMP-5 (8A E9 for COMP-X, big-endian).
  - Still refused: a value beyond the bytes (`PIC S9(4) COMP-5 VALUE H"8AE9"`, `PIC 99 COMP-X VALUE 256`), a
    negative value without S, and dropped decimal digits that are not zeros.
  - `COMP`, `BINARY`, `COMP-3` and `DISPLAY` keep the limit of the picture (TRUNC"ANSI", HRCDRHCDIR73).
  - `"wraps"` is only what is stored within the bytes: a result of an arithmetic statement beyond them is undefined,
    see `size-error-bytes` below.
  - Evidence: HRLHLHCLANU943 (the storage, not the 9s, limits COMP-5 and COMP-X, and TRUNC does not apply);
    HRLHLHPDF40R (a VALUE in "the range of values indicated by the PICTURE clause or the USAGE clause"); the
    examples `pic 99 comp-x value 255` and `pic 9(2) comp-x value 126` of Server Express 4.0 SP2 (`uisckb.htm`,
    `uiadis.htm`). Search record in [evidence.md](../evidence/micro-focus.md#mf-comp5-value-storage).
  - Tests `mf_comp5_value_above_picture_fits_storage_hrlhlhclanu943`, `mf_comp5_value_decimal_above_picture_hrlhlhclanu943`,
    `mf_comp5_signed_value_beyond_storage_refused_hrlhlhclanu943`, `mf_compx_value_above_picture_uisckb`,
    `mf_comp_value_above_picture_still_refused_hrlhlhpdf40r` (interpreter, `micro_focus.rs`).
- A binary item of 16 bytes without a sign whose highest bit is set holds 2 ** 127 or more. The number is stored, but
  refused where it is read, also with `ON SIZE ERROR`, as there is no room for its 39 digits. It is never negative.
  - Micro Focus reaches it with `BINARY (16)` and `COMP-5 (16)`: 1 to 16 bytes and at most 38 digits
    (HRLHLHPDF40Q), and with 37 or 38 digits or `X(16)` of `COMP-5` and `COMP-X` (HRLHLHCLANU935). Such an item holds "the largest binary number for which the allocated storage has
    space" (HRLHLHCLANU943).
  - RM/COBOL has 16 bytes for 19 to 30 digits; "the value is always interpreted as a positive number" (User's Guide 12,
    pp. 466-467).
  - GnuCOBOL has 16 bytes only for `COMP-X` of 37 or 38 digits, which is not executed; cobc 3.2 ends with a buffer
    overflow there. IBM has at most 18 digits, in 8 bytes.
  - Tests `sixteen_bytes_without_a_sign_hrlhlhpdf40q` (runtime and interpreter), `sixteen_bytes_without_a_sign`
    (RM/COBOL), `more_than_eight_bytes_hrlhlhpdf40q` (Java), `binary-sixteen-bytes-mf` (compiled).
- `comp-5-moves = "as-others"`: a `MOVE` to a `COMP-5` item stores the number as other statements do.
  - `TRUNC"ACU"` makes it `"picture"`: the number is cut to the digits of the picture, in decimal,
    see [compatibility](../dialects/compatibility/options.md#options-in-the-source).
  - The others have `"as-others"` too.
- `size-error-decimal`, `size-error-binary` and `size-error-bytes = "undefined"`: after a size error without
  `ON SIZE ERROR` the program ends with an error where Micro Focus leaves the value of the target undefined, before
  anything is stored. The three documented cases are executed.
  - The general rule: "When a size error condition occurs, the value of those resultant-identifier(s) affected is
    undefined" (yaGIFm~isanvDJYFRzN45g of Visual COBOL 11.0, HRLHLHPDF60TU902; the same back to Net Express 3.0).
    With `ON SIZE ERROR` the target is unchanged (X~izEPBZ_fizqEGvwTzZCw).
  - `HOSTARITHMETIC` sets `size-error-decimal = "host-arithmetic"`: a `DISPLAY` or `COMP-3` target loses its
    high-order digits when no source is in floating point, there is no `**` and no intrinsic function, and no
    operand or intermediate result has more than 31 digits (HRCDRHCDIR8C). Outside these, and for numeric-edited
    and national targets, which the page does not name, the value stays undefined.
  - Plain `TRUNC` sets `size-error-binary = "cut"`: `COMP`, `BINARY` and `COMP-4` are cut to the picture in
    decimal, `PIC 99 COMP` 13 + 150 gives 63 (HRCDRHCDIR73; e_tGrNvvqQi1SuyfwFUsHw). With `TRUNC"ANSI"`, the
    default, the result is not predicted (HRCDRHCDIR73).
  - With `ON SIZE ERROR`, the picture of a `NOTRUNC` binary item decides, not its bytes: "Regardless of the setting of any
    directive, an arithmetic statement gives the size error condition if the result has more decimal digits than
    specified in the PICTURE" (HRLHLHCLANU939). `PIC 99 COMP` 13 + 150 is a size error and keeps 13. With
    `NOT ON SIZE ERROR` alone the item gets 163, and the phrase is skipped.
  - `NOTRUNC` binary items, `COMP-5` and `COMP-X` keep the whole result while it fits their bytes (163 in the
    table of e_tGrNvvqQi1SuyfwFUsHw; gor1gbCfj_mv7KpGDb7mTQ, HRLHLHCLANU943). Beyond the bytes it is undefined
    ("ADD 250" in the same table, from Net Express 5.0 on). Net Express 3.0 to 4.0 show 7, the byte which fits, so
    `--dialect MF:NE-3.0`, `MF:NE-3.1` and `MF:NE-4.0` keep the bytes of `NOTRUNC` binary items (`size-error-bytes =
    "notrunc-cut"`). The page names `NOTRUNC` `COMP` only, and no page of those versions covers `COMP-5` or `COMP-X`
    beyond their bytes, so those stay refused there.
  - No page gives the value of a floating-point target whose number does not fit: the program stops there without
    `ON SIZE ERROR`.
    With the `COMP` directive, whose overflow is "defined (but nonstandard)" but not described, a number
    which does not fit a binary item is refused when it is stored, before these rules (HRCDRHCDIR1Z).
  - `HOSTARITHMETIC` counts for the whole program wherever its `$SET` is: here for the whole source, the last one
    counting.
  - `not-on-size-error-alone = "no-phrase"`: the page is "ON SIZE ERROR Phrase Not Specified"
    (yaGIFm~isanvDJYFRzN45g), and "any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is
    specified" (X~izEPBZ_fizqEGvwTzZCw). So with `NOT ON SIZE ERROR` alone the target is as without a phrase, and a
    size error skips the phrase. Java does the same, except for DIVIDE, ALL subscripts, `**` and hexadecimal floating
    point, which it refuses.
  - The exception is a `COMP-5` or `COMP-X` target: "When either clause is present [ON SIZE ERROR or NOT ON SIZE
    ERROR], only arithmetic results falling within this range [of the 9s] ... are stored" (gor1gbCfj_mv7KpGDb7mTQ;
    lhclan s043 of Server Express 4.0 SP2). With `NOT ON SIZE ERROR` alone it keeps its value at a size error, which
    the 9s decide, in the interpreter, native code and Java alike. Search record:
    [evidence.md](../evidence/README.md#not-on-size-error-alone).
  - Translation to Java does the same: the generated code throws the same message there (`Cobol.undefined`,
    [java.md](../translation/java.md#numbers-and-arithmetic)); `NOTRUNC` binary items are not translated.
  - The other dialects, each tested in `size_errors.rs` of cobaltite-rules and cobaltite-interp:
    - IBM has `"cut"` (SIZE ERROR phrases, Enterprise COBOL 6.4 Language Reference, p. 296: "truncation rules
      apply"), for statements with no SIZE ERROR phrase. With `NOT ON SIZE ERROR` alone the target keeps its value
      (`"keep"`): IBM COBOL/370 V1R1 was certified with no nonconformities against CCVS85 4.2, whose NC170A
      MPY-TEST-F2-23 expects it (NISTIR 5510 2.7.1, NIST-94/1081; [evidence](../evidence/README.md#not-on-size-error-alone-ibm)).
    - GnuCOBOL has `"cut"`, with `-std=mf` and `-std=ibm` too (GC+MF, GC+IBM); with `NOT ON SIZE ERROR` alone the
      target keeps its value (`"keep"`); measured with cobc 3.2, alike for `-std=default`, `cobol85`, `cobol2002`,
      `cobol2014`, `ibm`, `mf` and `rm`.
    - RM/COBOL has `"undefined"` (LRM p. 202), but `size-error-binary = "bytes"`: `COMPUTE` without the phrase
      stores 32767 into `PIC S9(4) BINARY(2)`, where `MOVE` gives 2767 (LRM pp. 19-20).
    - ISO1985 has `"undefined"` (ANSI X3.23-1985, VI-68). With `NOT ON SIZE ERROR` alone the target keeps its value
      (`"keep"`), though the 1985 text puts that case under "not specified":
      - the next standard says those rules "were not clear" and that "Most implementors interpreted the rules to have
        size error checking done when NOT SIZE ERROR was specified" (ISO/IEC FCD 1989:2001, Annex D.1 item 17, p. 824);
      - the COBOL 85 test suite expects it (NIST NC170A MPY-TEST-F2-23, and NC106A, NC171A to NC173A, NC175A to
        NC177A, NC202A, NC253A).
  - Tests `host_arithmetic_hrcdrhcdir8c`, `host_arithmetic_uncovered_hrcdrhcdir8c`, `size_error_undefined_yagifm`,
    `trunc_decimal_cut_and_ansi_undefined_e_tgrnvvqqi1suyfwfushw_hrcdrhcdir73`,
    `notrunc_binary_e_tgrnvvqqi1suyfwfushw`, `comp_x_comp_5_capacity_gor1gbcfj`,
    `float_arithmetic_refused_before_size_errors` and `comp_directive_overflow_hrcdrhcdir1z` (interpreter,
    `micro_focus.rs`). Search record in [evidence.md](../evidence/micro-focus.md#mf-size-error-without-phrase).
- `screens = "micro-focus"`: `ACCEPT` and `DISPLAY` for places on the screen, and the `SCREEN SECTION`.
  See [what is known of them](../dialects/compatibility/screens.md#the-screen-of-micro-focus).
- `environment = "micro-focus"`: [the command line and the environment](../dialects/compatibility/execution.md#the-command-line-and-the-environment).
- `files.line-sequential = "micro-focus"`: `LINE SEQUENTIAL` files as with its default run-time
  switches, which put a NUL before each control character; tabs which are read become spaces; and
  such files can be opened `I-O`, see
  [compatibility](../dialects/compatibility/execution.md#line-sequential-files-of-micro-focus).
  - The others have `as-bytes`: control characters are data, as the manual of IBM tells.
- `files.missing-for-update = "created"`: `OPEN I-O` and `EXTEND` take a file which is neither
  `OPTIONAL` nor `NOT OPTIONAL` as `OPTIONAL`, and make it with the status 05 if it is not there, as
  the default directive `OPTIONAL-FILE` has it. `EXTEND` makes one with `NOT OPTIONAL` too, as that has an effect for `I-O` only (HRLHLHPDF209).
  - The others have `"error"`, 35 for both, and so has `NOOPTIONAL-FILE` (BKCGCGRMCIS002F015,
    Enterprise Developer 2.3 Update 1).
- `display-numbers = "micro-focus"`: what `DISPLAY` shows of numbers.
  - There is no decimal point.
  - Binary numbers and `COMP-3` have a sign in front if they can have one, also a `+`, and those of USAGE
    `DISPLAY` have it at the end: `12345-`, or in front with `SIGN LEADING` (gwe1742953112886). [Who is affected and what to do](../using/numbers.md#display-signs).
  - `COMP` has the digits of its picture, and `COMP-5` one more: 512 in a `PIC S9(9)` is
    `+000000512` or `+0000000512`. `COMP-X` is shown as `COMP-5` without a sign (HRLHLHCLANU943).
  - `COMP-1` and `COMP-2` have an exponent: ` .15000000E 01`.
  - `PIC X(n) COMP-5` has the digits of the integer item which the USAGE clause makes it the same
    as, "2, 4, 7, 9, 12, 14, 16 or 18 decimal digit positions" for 1 to 8 bytes (lrpdf4 of Net
    Express 3.0 to 4.0, HRLHLHPDF40Q), so `PIC X(4) COMP-5` shows 10 digits, as `PIC 9(9) COMP-5`
    does. The same digits count when the item is moved to characters or compared with them, and
    digits before them are lost: `X(5) COMP-X` with 1099511627775 moved to `PIC X(13)` gives `099511627775 `
    ([evidence](../evidence/micro-focus.md#mf-binary-beyond-picture)). For a numeric picture no page tells it: a value with more
    digits than the picture, of `PIC 9(n) COMP-5` or `COMP-X`, of `COMP` with `NOTRUNC`, or of `COMP` whose bytes were filled through a group, is
    refused at the statement ([UAR013](../unspecified-behaviour.md#registered-points), [what to do](../using/numbers.md)). The item itself holds all that its bytes hold, as a PIC X
    COMP-X item gets the statuses 254 and 255 (pracon of Server Express 2.0). 9 to 16 bytes have 21, 24, 26, 28, 31, 33, 36
    and 38 digits (HRLHLHPDF40Q from 4.0 on). 8 bytes have 18 digits
    up to 3.0; from 4.0 on HRLHLHPDF40Q has both 18 and 19, so a `MOVE` of `PIC X(8) COMP-X` or `COMP-5` to characters or
    a comparison with them is refused before the run ([UAR021](../unspecified-behaviour.md#registered-points)).
- [MF] The sign of a negative number stays when `MOVE` or an arithmetic statement cuts it to zero (HRLHLHDPF60RS005):
  `-0.04` is `0-` in a `PIC S9` and `  -0` in a `PIC ---9`. Items of `DISPLAY`, `NATIONAL` and `COMP-3` with a sign and
  edited items which show signs keep it, binary ones do not. Who is affected: [the user guide](../using/numbers.md#zero-with-a-minus-sign).

The manual tells of the last, that the sign is a separate one, that numbers of USAGE `DISPLAY` have it where the data definition has it (gwe1742953112886_2, from 11.0 on), and the digits of `S9(4)` and `S9(9) COMP-5` (`prh2cp` of Object COBOL 4.1, kft1742952402734). The rest was seen in the vendor's forum, and [MF-run](../../crates/cobaltite-rules/rules/MF-run.toml)
says where. That the sign of `COMP-3` is in front rests on printed runs ([evidence](../evidence/micro-focus.md#mf-display-signs)), so the rule is told as assumed for it. Programs
with a `DISPLAY` of a literal such as `-1.5` are refused. To execute them too, say what is to be shown:

```toml
format = 1
name = "our-run"
extends = ["MF"]

[run]
display-numbers = "digits-and-sign"
display-comp-5 = "as-described"
```

Up to level 12 (`syntax = "MF:LEVEL-12"`) the communication module is there without it; for a program of a later level which needs it, add `communication = "standard"`.

### Hitachi COBOL2002

`HITACHI` and `HITACHI64` execute programs by the values in `HITACHI-run.toml` and `HITACHI.toml`. They come from 使用の手引 手引編 (3021-3-602-50), 言語 拡張仕様編 (3021-3-605-60), and the standard which the manual names (ISO/IEC FCD 1989:2001). The `[evidence]` entries give the kind of each value:

- `manual`: `storage.embedded-sign = "ascii"`, `storage.after-variable-table = "moves"`, `run.division-by-zero = "error"`, `run.remainder = "stored-quotient"`, `run.max-digits = 18`, `run.return-code = "s9(9)-comp-5"`, `run.binary = "bytes"`, `run.comp-5-moves = "as-others"`, `run.size-error-decimal = "cut"`, `run.size-error-binary = "cut"`, `run.size-error-bytes = "cut"`, `run.not-on-size-error-alone = "keep"`, `run.independent-segments = "as-left"`, `run.inspect = "by-position"`, `run.occurs-count = "in-range"`, `run.external-records = "same-length"`, `run.byte-order = "little-endian"`, `run.quote = "apostrophe"`, `run.screens = "not-supported"`, `run.sign-of-zero = "kept-by-move"`, `run.abbreviated-not = "before-any-but-unequal"`, `run.files.variable-contents = "not-used"`, `run.files.missing-for-update = "error"`, `run.files.too-large-length = "error"`, `run.sort.missing-files = "error"`, `run.sort.file-status = "set"`, `run.sort.return-after-end = "error"`, `run.communication = "none"`.
- `standard`: `run.invalid-zoned = "error"`, `run.whole-groups = "if-changed"`, `run.search-varying = "by-one"`, `run.set-condition = "as-value"`, `run.collating-sequence = "inherited"`, `run.fractional-position = "not-supported"`, `run.unstring = "display-and-functions"`, `run.numval-comma = "exchanged"`, `run.string-operands = "no-parts-of-target"`, `run.string-subscripts = "once"`, `run.ord-and-char = "by-sequence"`, `run.initialize-depending = "as-receiver"`, `run.renames-moves = "group"`, `run.integer-dates = "ansi"`, `run.files.external-after-cancel = "open"`, `run.sort.records = "as-released"`, `run.sort.tables = "by-sequence"`.
- `open`: `run.separate-signs-without-value = "as-others"`, `run.zoned-moves = "by-value"`, `run.length-digits = "as-needed"`, `run.performs-left = "end-when-repeated"`, `run.configuration = "none"`.
- `assumed`: `run.data-without-value = "low-values"`. An item without a VALUE has X'00' in each byte, and `run` names this rule once before the output. A number whose bytes are all X'00' adds ` (X'00' is what an item without a VALUE has here: 3021-3-602-50, p. 358, does not tell its content)`.

The rules which differ from the other dialects:

- `binary-byte-order = "big-endian"` is for the files of IBM, Micro Focus, RM/COBOL and GnuCOBOL: `BINARY`, `COMP` and `COMP-4` have the highest byte first. Hitachi COBOL2002 has the lowest byte first on Linux and Windows (3021-3-602-50, p. 824), which no value has; a rule file gives `"big-endian"` for programs compiled with `-BigEndian,Bin`. `byte-order` is that of `COMP-5`.
- `stop-with-text = "shown"` is for the other dialects: `STOP` with a literal shows it on the standard output, and waits for a line of the standard input. For Hitachi COBOL2002 the literal goes to the standard error output with a message (3021-3-602-50, p. 225), which no value has.
- `sign-of-zero = "kept-by-move"` for Hitachi: `MOVE` keeps the minus sign of a number below zero whose digits are cut to zero, an edited item takes the zero as positive, and arithmetic is the point [URR071](../unspecified-behaviour.md#registered-points) (3021-3-602-50, pp. 837 and 838). `"kept"` is Micro Focus (HRLHLHDPF60RS005); `"dropped"` is IBM, RM/COBOL and GnuCOBOL (GnuCOBOL in a `MOVE` between `USAGE DISPLAY` items by `zoned-moves = "by-characters"`; cobc 3.2 keeps the sign in more cases, measured). In a run with programs of two dialects the rule is that of the program with the statement. `-MinusZero` of Hitachi is `"dropped"`.
- `string-operands = "no-parts-of-target"`: as `"no-parts"`, but `UNSTRING` can take a part of an item apart, as `UNSTRING S(4:)`; the target of `STRING` still has no reference modification (ISO/IEC FCD 1989:2001, pp. 542 and 551).
- `abbreviated-not` has three values. `"before-any-operator"` gives NOT to every operator (RM/COBOL, GnuCOBOL), `"before-simple-operators"` only to `GREATER`, `>`, `LESS`, `<`, `EQUAL` and `=` (IBM, Micro Focus), and `"before-any-but-unequal"` to all but `<>` and `UNEQUAL TO` (Hitachi COBOL2002; 3021-3-605-60, pp. 455, 456 and 564, item 4). For Hitachi, `A NOT >= C AND D` and `A NOT >= (B OR C)` belong to the operator, and `A > B AND NOT <> C OR D` has NOT before `<>` as logical.
- `display-numbers` has no value: what `DISPLAY` shows of a number is the point [URR070](../unspecified-behaviour.md#registered-points).
- `files.variable-contents = "not-used"`: the name of a file is taken as written and cut at the first space or X'00' (3021-3-602-50, pp. 124 and 129); no environment variable is read.
- Files are not done yet: `run.files.assigned-name`, `run.files.length-of-record`, `run.files.rest-of-area`, `run.files.status` and `run.files.record-contains` have no value, so a program with a file is refused before it runs.

The keys still without a value are refused by name where a program depends on them, with what the page says: `run.arithmetic`, `run.binary-byte-order`, `run.comp-5`, `run.program-names`, `run.finding-programs`, `run.by-value`, `run.accept`, `run.floating-point`, `run.recursion`, `run.stop-with-text`, `run.pointers`, `run.objects`, `run.debug-item`, `run.debug-subjects`, `run.sort.sort-return`, `run.reports`, `run.files.external-names`, `run.external-record-names`, `run.files.line-sequential`, `run.files.length-of-record`, `run.files.write-without-advancing`, `run.files.lines-of-page`. `run.display-numbers` is the point URR070 and `run.sign-of-zero` is the point URR071 for arithmetic. `files.write-without-advancing` and `files.lines-of-page` are needed only by `ADVANCING`, `LINAGE` and `END-OF-PAGE`.

### The double-byte environment of Micro Focus

`dbcs-environment` tells whether the run is in a double-byte environment, which is the system's and
not the compiler's: `isDBCSEnvironment` of Base "Answer true if we are in a DBCS environment
otherwise return false" (clbase14), which base.cbl of Personal COBOL for Windows 1.1 asks
`CBL_GET_OS_INFO`, and on UNIX the locale is `LANG`, with its codepage (cyaenv of Server Express
4.0 SP2).

- All dialects have `"system"`: then `isDBCSEnvironment` and `DBCSCharacterArray` are refused, and
  the message names the rule.
- With `dbcs-environment = false`, `isDBCSEnvironment` answers false, and `DBCSCharacterArray` is
  still refused: "It is illegal to create instances of DBCSCharacterArray in a single-byte
  environment" (cldbar00), and no page tells what follows.
- With `true`, it answers true; `DBCSCharacterArray` is refused all the same, as a character has
  one byte or two (cldbar0l, cldbar0i) by the code set of the locale, such as Shift-JIS or EUC in
  Japanese (cyswit, lhedbc01), which no page of the class library names, and Personal COBOL 1.1
  has no source of `DBCSCharacterArray`.

Where the class library of Personal COBOL 1.1 does otherwise in a double-byte environment, as
picx.cbl of cobolpicx and chararry.cbl of `CharacterArray` do by `dbcsEnvironmentStatus`:

- `false` executes the single-byte way;
- `true` refuses it;
- `"system"` executes it only where the bytes it reads have none of x"80" or more, which are
  single-byte in every code set, see [cobolpicx](../dialects/compatibility/oo-micro-focus.md#object-oriented-cobol-of-micro-focus).

### Micro Focus COBOL 3.2J on Solaris

Programs of Micro Focus COBOL 3.2 (3.2J in Japan) from Solaris on SPARC need one rule file of
your own: SPARC is big-endian, and the built-in `MF` rules assume Windows on Intel. No new
setting is needed; `platform` and `run.byte-order` cover it.

```toml
format = 1
name = "mf-solaris"
extends = ["MF"]
platform = "unix"

[storage]
address = 4

[run]
byte-order = "big-endian"
```

Give it with `--rules mf-solaris.toml`, or `rules = ["mf-solaris.toml"]` under `[source]` of
`cobaltite.toml`, with `dialect = "mf"`.

- `COMP-5` and `POINTER` are "native format" and "32-bit quantities in native byte format" (COBOL
  for UNIX User Guide, HP MPE/iX 5.0 reprint of 3.2, `user-guide-23.htm`; HRLHLHCLANU943,
  HRLHLHCLANU944). With the file they have the highest byte first, in storage and in records of
  files. `address = 4` keeps the addresses at 4 bytes, where `platform = "unix"` alone gives the 8 of 64-bit UNIX.
- `COMP`, `BINARY` and `COMP-X` have the highest byte first under any rules ("In COBOL, the highest
  order byte is always first", `changes.1` of COBOL 3.2 for Sun).
- `platform = "unix"` gives the copybook extensions and names of UNIX, with their case; lines of
  `LINE SEQUENTIAL` files that end with x"0A" (BKFHFHORGSS005); and the options `-C` of
  `$COBDIR/etc/cobopt` and `COBOPT` (GUID-BC811861). This holds on any machine that runs Cobaltite.
- With the file, `run.byte-order` is no longer reported as only assumed.
- `DISPLAY` shows `COMP-5` as with the default rules, though its bytes are then those of `COMP-X`, which without a sign is shown in the same way.
- Tests: `crates/cobaltite-interp/tests/micro_focus_solaris.rs`; compiled programs are checked against `cobaltite run` with `mf-solaris` in `apps/cobaltite-cli/tests/inline`.
- Tests of the line ends and of `COBOPT` by `platform`: `line_ends_by_the_platform_bkfhfhorgss005` and
  `lines_without_platform_refused_bkfhfhorgss005` in `crates/cobaltite-interp/tests/micro_focus.rs` and
  `crates/cobaltite-java/tests/micro_focus.rs`; `apps/cobaltite-cli/tests/compile/line-ends-{windows,unix,unset}-mf.cbl`;
  `cobopt_and_cobopt_of_the_system` in `crates/cobaltite-rules/src/directives.rs`; and
  `crates/cobaltite-project/tests/platform_cache.rs`.

Not covered by the file:

- The level of 3.2 (`syntax`) and its NCHAR extension are separate work, see
  [dialect-versions.md](../dialects/dialect-versions.md#cobol-32-and-32j).
- The code set of the source, EUC-JP or Shift_JIS, is given with `--encoding` (or `encoding` under
  `[source]` of `cobaltite.toml`); which one 3.2J used is the PTI line of `/cobver` on the machine.

### The screen of GnuCOBOL

`screens = "gnucobol"` is in GC-run: the screen as cobc 3.2 shows it, measured in a terminal with
[tools/screens](../../tools/screens/README.md), see [what is known of it](../dialects/compatibility/screens.md#the-screen-of-gnucobol).

`GC+IBM` and `GC+MF` have `screens = "not-supported"`, as cobc shows other things with `-std=ibm`
and `-std=mf` and these were not looked into.

### Limits of the rules

- Programs are only executed if all rules are known which they depend on, and the message names
  those which are missing. For 12 of the rules it is found out whether a program does, see
  `Run::for_programs`. All programs depend on the others.
- We only compared `GC-run` as a whole with a compiler. Other combinations of rules are
  possible, but some may never have been tried.
- The rules are the differences between IBM and GnuCOBOL which we know. Another compiler
  may differ in something for which there is no rule yet. `files.status` is still several
  in one, as the status codes of keyed files were only found out for these two.

## Finding out the rules

Most users cannot say how their compiler stores `S9(4) COMP` either. So we should give
them programs to compile and execute, and a command which makes a rule file from the
output. There are three kinds:

| To find | How |
| --- | --- |
| Sizes, offsets | one program, which prints them |
| Behaviour at run time | several small programs, as some may end with an error |
| What is accepted | one program per question, as each may fail to compile |

They have to be in plain COBOL 85 and fixed format, and their output has to survive
EBCDIC. GnuCOBOL is the test: the file made with it must be the same as the built-in
one.

**Look at the licence of your compiler first**: whether it permits this, and whether results may be
published. We only execute these programs with GnuCOBOL, also with its `-std=ibm` and `-std=mf`. With the compilers of
IBM, Micro Focus, Fujitsu and Hitachi we [do not](../dialects/compatibility/README.md#compilers-which-are-not-compared), and
the built-in rules for these are only from documents.

The first kind is **done**, for the sizes and the alignment of the usages which most
compilers have. So is the second, for most of the rules in `run`, `run.files` and `run.sort` (not `remainder`, which was measured by hand, `by-value`, `communication`, `pointers`, `environment`, `integer-dates`, `quote`, `objects`, `recursion`, `finding-programs`, `performs-left`, `dbcs-environment`, `files.line-sequential`, `files.variable-contents`, measured by hand too, the four for size errors, `size-error-decimal`, `size-error-binary`, `size-error-bytes` and `not-on-size-error-alone`, and `zoned-moves` and `renames-moves`, measured by hand with cobc 3.2 (see GC-run.toml), and the four for Micro Focus, `comp-5`, `comp-5-moves`, `screens` and `configuration`, `binary-byte-order` and `stop-with-text`, measured by hand with cobc 3.2, `sign-of-zero`, and `json-and-xml`, whose statements were measured by themselves; `pointers` is from the manual of IBM and from running cobc 3.2), and the third, for moves
and comparisons:

```
cobaltite probe -o programs                 writes PROBE01.cbl and so on
cobaltite probe out.txt --dialect GC -o our.toml
```

In between, compile and execute each program with your compiler, and put all they
display into `out.txt`. The file which is made has `measured` as evidence for all that was
measured, also where it is the same in what it extends. One which does not compile uses something the compiler does not
have, or not in all the sizes; the rule file says what was not measured. Those rules are
then as in the file it extends, so look at them. The rules for `SYNCHRONIZED` on a
group, `placing`, `bit`, `COMP-X` with `SYNCHRONIZED` and `usage` are not measured.

The programs which are not called `PROBE` are for what is accepted. They cover the pairs
which the rules for all compilers leave open. Such a program displays that it was accepted.
**If it does not compile, put `RULE MV0603 refused` into `out.txt`**, with its name, as
only you can tell that from a program which was not tried.

The programs from `PROBE13` on are for `run`, with one rule each:

- **Some may end with an error**, such as the one which divides by zero. That is a result
  too, so keep what it displayed before.
- If the compiler does neither of what we know, the rule is `"unknown"` in the file, and
  `cobaltite run` refuses to execute programs with it.
- `PROBE56`, for `debug-item`, needs the switch for debugging when it is executed: `COB_SET_DEBUG=1`
  for GnuCOBOL, the run-time option `DEBUG` for IBM. Otherwise it displays `NOT MEASURED`.
- `PROBE59` is for `after-variable-table` in `storage`, and does not compile where nothing can
  follow a table with `OCCURS DEPENDING ON`. Then the rule is not measured.
- `PROBE58`, for `debug-subjects`, does not compile where `USE FOR DEBUGGING` is only for
  procedures. Put `RULE run.debug-subjects procedures` into `out.txt` then.
- For `max-digits`, only 18, 31 and 38 are tried.
- `PROBE32`, for `accept`, reads one line of input, which has to be `5`.
- `PROBE33` to `PROBE44` are for `run.files` and for `SORT` with files. They make the files
  they need, `PROBEF1`, `PROBEF2` and `PROBEX1`, so execute them in an empty folder.
  `PROBENO` must not exist. Where names have to be assigned to files outside of the
  program, as on z/OS, all but `PROBENO` need that. `PROBEX1` is indexed, with an alternate
  key. `PROBE50` makes `PROBEX1` as well, and names `PROBEX2`, which it does not open.
- `PROBE61`, for `files.missing-for-update`, opens `PROBEN2` for `I-O` and `PROBEN3` for `EXTEND`, which
  must not exist, and so does not need to be assigned to them on z/OS. It makes them where they are
  taken as `OPTIONAL`.
- `PROBE64`, for `files.into-with-varying`, makes `PROBEN4`.
- A program which cannot open its files displays `NOT MEASURED` and the `FILE STATUS`, and
  the rule is then among those which were not measured. This is to be expected of
  `files.length-of-record` and `files.write-without-advancing` on z/OS: their programs read
  a file again as records of one byte, which only works where files are just bytes.
- `files.status` is found from three cases, though it decides more of them: a duplicate
  alternate key when writing and when reading, and `REWRITE` of a record which is not
  there. Codes for records which are too large, or for files which are missing, are not
  tried. `files.external-after-cancel` tries `CANCEL`, and not the end of an `INITIAL` program.

None of this was tried with a compiler other than GnuCOBOL, so what the built-in files for
IBM say about `run` still comes from its manuals.

With cobc 3.2, the files which are made from the output with `-std=default`, `ibm` and
`mf` agree with the built-in rules, whichever rules they extend. This also found two
which were missing: with `-std=ibm` data without a `VALUE` is `LOW-VALUES`, and with
`-std=mf` it is all spaces, even `COMP` and indexes. Later it found a third one: with
`-std=ibm` names in `ASSIGN` are never those of items, and only what follows the last hyphen
counts. `cobaltite run`
finds its own rules as well, with those of `IBM` and `GC`. `PIC X` with `COMP-5`
or `COMP-X` is only tried with up to 8 characters.

## Decisions

The first two shape everything else.

1. **What is a dialect?** Proposed: one environment per file, with options as
   fragments to extend.
2. **Is it enough to choose between algorithms we have?** Proposed: yes, and we accept
   that new ones need Rust.
3. **Marks in `.kg` for reading and writing**, instead of paths in a rule file?
   Proposed: yes. Implemented for what users add.
4. **How are grammars extended?** Files of their own, where `def` replaces rules and
   `extend def` adds to them. Implemented; the notation can still change.
5. **Evidence**: is it worth having, and do `assumed` rules make results uncertain?
   Decided: yes to both. Implemented.
6. **Which features refuse to work** when rules are missing? Proposed: the table
   [above](#when-rules-are-missing).
7. **Compatibility**: do files get a version number for their format? Decided: yes.
   Implemented: `format = 1`, which is needed.

## Order of work

Each step is useful without the next:

1. Storage rules. **Done**, with `names.assign-to-items`, `types.compute-addresses`,
   `calls.numeric-literals`,
   and the program to find them.
2. Run-time rules, and programs to find these too. **Done**.
3. What can be moved and compared. **Done**.
4. Extending grammars and the marks (**done**), then the marks of the built-in
   statements, which is only worth it if the table in Rust gets in the way.
