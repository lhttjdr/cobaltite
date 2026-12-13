# Semantic rules in files (design draft)

**Status: proposal. Nothing of this is implemented, and no decision is final.**
What has to be decided is under [Decisions](#decisions).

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
| Which operands a statement reads and writes | marks in `.kg` | `access` in [uses.rs](../crates/cobaltite-semantics/src/uses.rs) |
| Sizes and alignment | rule file | [storage.rs](../crates/cobaltite-semantics/src/storage.rs), [layout.rs](../crates/cobaltite-semantics/src/layout.rs) |
| What can be moved to and compared with what | rule file | `can_move`, `can_compare` in [types.rs](../crates/cobaltite-semantics/src/types.rs) |
| What happens at run time | rule file | `Rules` in [rules.rs](../crates/cobaltite-ir/src/rules.rs) |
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

A user of Micro Focus, whose programs are compiled with `IBMCOMP`:

```toml
name = "our-mf"
syntax = "MF:12"                 # for strict mode
extends = ["MF", "MF+IBMCOMP"]   # later ones win

[storage]
address = 8
```

`MF+IBMCOMP` is a file like any other, with only what the option changes:

```toml
name = "MF+IBMCOMP"

[storage.binary]
signed = { 4 = 2, 9 = 4, 18 = 8 }     # up to 4 digits: 2 bytes
unsigned = { 4 = 2, 9 = 4, 18 = 8 }
```

### Principles

1. **The built-in dialects are such files too.** If the format cannot say what we
   need ourselves, it is not good enough.
2. **Unknown stays unknown.** What neither a file nor those it extends say is
   reported as not known, and never guessed. `"unknown"` takes back an inherited
   value.
3. **Mistakes are errors.** An unknown key or value is reported with its line, as in
   `cobaltite.toml`.
4. **A value is replaced as a whole.** Tables such as `signed` above are one value.
   If they were merged, sizes of the parent would remain between the new ones.

### What is a dialect?

Today `Dialect` is a fixed list with variants such as `Fujitsu64`. But what a
program does depends on the compiler, its version, *and* its options. So a rule file
describes one environment: "our Micro Focus 12 with `IBMCOMP`". Options are fragments
to extend.

Syntax remains a separate choice. `syntax` in a rule file names the dialect for strict
mode, and `syntax` in `cobaltite.toml` still overrides it.

### Where a rule comes from

A wrong rule does more harm than a missing one, so a file can say how it is known:

```toml
[evidence]
"storage.binary" = "measured"    # with the compiler
"storage.sync" = "manual"
"move" = "assumed"
```

What follows from an `assumed` rule is reported as uncertain (`Certainty::Unsure`).

### When rules are missing

| Feature | Without the rule |
| --- | --- |
| Layouts | no layout for the item, as today, and the message names the rule |
| Checking types | a remark instead of a problem, as today |
| `cobaltite run` | refuses, and lists the missing rules |
| `cobaltite java` | refuses unless the rules it relies on are those of IBM |

## Marks in grammars

`%only(MF GC)` already marks a part of a grammar without changing what is parsed. The
new marks work the same way, up to the end of the sequence they start:

| Mark | `Access` | The statement |
| --- | --- | --- |
| `%read` | `Read` | uses the value |
| `%write` | `Write` | gives a value which does not depend on the old one |
| `%update` | `Update` | gives a value which depends on the old one |
| `%readwrite` | `ReadWrite` | uses the value, then gives another |
| `%length` | `Length` | only uses the length |
| `%any` | `Any` | may do anything |

- **The innermost mark counts.** In `MOVE A TO B(I)`, `B` is below `%write`, but the
  rule `subscript` has `%read` of its own, so `I` is read.
- **No mark means `Any`**, as for unknown statements today.
- The parser already discards the marks of alternatives which did not match, and
  records the others next to the tree (`Parse::dialect_uses`). These could go the
  same way. `cobaltite_semantics::analyze` only gets the tree today, so it would need
  them as well.

What stays in Rust, as it is not about the place of an operand:

- `CORRESPONDING`, which depends on the items of both groups.
- Effects without a name in the statement: `FILE STATUS`, `SQLCODE`, the length of
  a table. `FILE STATUS` is already set by any statement which names the file, also
  by one which the user added.

## Changing only a part of the grammar

Today `--grammars` takes a copy of the whole folder. Such a copy misses all later
corrections. Rule files have `extends`; grammars need something like it: a file with
only the changed rules, laid over the built-in ones.

Replacing a rule by name is close to what exists, as grammars already inherit that
way. It is not enough for a new statement: that has to be added to the rule
`statement`, which lists all of them. So alternatives must be possible to *add*.

## Checked on paper

### 1. The storage rules of all dialects

The seven dialects of `storage.rs`, in the proposed format. Keys of tables are the
most digits (or characters, or bytes) for which the value holds.

```toml
name = "common"

[storage.usage]
BINARY-CHAR = 1
BINARY-SHORT = 2
SIGNED-SHORT = 2
UNSIGNED-SHORT = 2
NATIVE-2 = 2
BINARY-LONG = 4
BINARY-INT = 4
SIGNED-INT = 4
UNSIGNED-INT = 4
NATIVE-4 = 4
FLOAT = 4
FLOAT-SHORT = 4
FLOAT-BINARY-32 = 4
POINTER-32 = 4
BINARY-DOUBLE = 8
BINARY-LONG-LONG = 8
NATIVE-8 = 8
DOUBLE = 8
FLOAT-LONG = 8
FLOAT-BINARY-64 = 8
FLOAT-DECIMAL-16 = 8
FLOAT-BINARY-128 = 16
FLOAT-DECIMAL-34 = 16
```

```toml
name = "IBM"
extends = ["common"]

[storage]
placing = "slack-before-group"
address = 4
index = 4
procedure-pointer = 8
comp-x = "none"

[storage.binary]
signed = { 4 = 2, 9 = 4, 18 = 8 }
unsigned = { 4 = 2, 9 = 4, 18 = 8 }

[storage.sync]
on-group = "inherited"
binary = { 2 = 2, 8 = 4 }
address = 4
index = 4
procedure-pointer = 8
float = 4
double = 8
```

```toml
name = "MF"
extends = ["common"]

[storage]
placing = "slack-before-group"
address = 4
index = 4
procedure-pointer = 4

[storage.binary]
signed = { 2 = 1, 4 = 2, 6 = 3, 9 = 4, 11 = 5, 14 = 6, 16 = 7, 18 = 8 }
unsigned = { 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 18 = 8 }
native-characters = "one-byte-each"

[storage.comp-x]
digits = { 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 18 = 8 }
characters = "one-byte-each"
```

```toml
name = "FUJITSU"
extends = ["common"]

[storage]
placing = "slack-before-group"
address = 4
index = 4
procedure-pointer = 4
comp-x = "none"
bit = "packed"

[storage.binary]
signed = { 4 = 2, 9 = 4, 18 = 8 }
unsigned = { 4 = 2, 9 = 4, 18 = 8 }

[storage.sync]
on-group = "inherited"
binary = { 2 = 2, 8 = 4 }
address = 1
index = 4
procedure-pointer = 8
float = 4
double = 8
other = { 1 = 4, 2 = 2, 16 = 4 }
```

```toml
name = "FUJITSU64"
extends = ["FUJITSU"]

[storage]
address = 8
index = 8
procedure-pointer = 8
```

```toml
name = "HITACHI"
extends = ["common"]

[storage]
placing = "slack-before-group"
address = 4
index = 4
procedure-pointer = 4
bit = "packed-except-tables"

[storage.binary]
signed = { 4 = 2, 9 = 4, 18 = 8 }
unsigned = { 4 = 2, 9 = 4, 18 = 8 }

[storage.comp-x]
digits = { 2 = 1, 4 = 2, 9 = 4, 18 = 8 }
```

```toml
name = "HITACHI64"
extends = ["HITACHI"]

[storage]
address = 8
index = 8
procedure-pointer = 8
```

```toml
name = "GC"
extends = ["common"]

[storage]
placing = "slack-in-group"
address = 8
index = 4
procedure-pointer = 8
bit = "own-bytes"

[storage.binary]
signed = { 2 = 1, 4 = 2, 9 = 4, 18 = 8 }
unsigned = { 2 = 1, 4 = 2, 9 = 4, 18 = 8 }
native-characters = { 1 = 1, 2 = 2, 4 = 4, 8 = 8 }

[storage.comp-x]
digits = { 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 19 = 8, 21 = 9, 24 = 10, 26 = 11, 28 = 12, 31 = 13, 33 = 14, 36 = 15, 38 = 16 }
characters = { 1 = 1, 2 = 2, 3 = 3, 4 = 4, 5 = 5, 6 = 6, 7 = 7, 8 = 8, more = 15 }

[storage.usage]
COMP-N = "comp-x"
COMP-6 = "two-digits-per-byte"
PROGRAM-POINTER = 8
HANDLE = 4
FLOAT-EXTENDED = 16
SIGNED-LONG = "unknown"          # a long of C: 4 bytes on Windows, mostly 8 elsewhere
UNSIGNED-LONG = "unknown"
BINARY-C-LONG = "unknown"

[storage.sync]
on-group = "ignored"
binary = "size"                  # if that is a power of two, else not aligned
comp-x = "size"
address = "size"
index = "size"
procedure-pointer = "size"
float = "size"
double = "size"
other = "size"
COMP-6 = 1
```

Findings:

- Digits are few, so tables can say what `storage.rs` calculates ("the fewest bytes
  which hold the largest value").
- Not everything is a number. Named choices are needed for `PIC X(n) COMP-X`, for
  `USAGE BIT`, for `SYNCHRONIZED` and for how items are placed.
- **`placing` is the limit in practice.** GnuCOBOL places slack bytes by another
  algorithm, not by other numbers (see [gnucobol-layout.md](gnucobol-layout.md)). A
  compiler with a third way needs Rust.
- Leaving `sync` out for `MF` and `HITACHI` gives what we do today: where aligned
  items are is not known.
- A statement or a usage which the user adds to the grammar needs `storage.usage` for
  its size. Today it has none.

<!-- CHECK -->

### 2. The marks of difficult statements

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

1. `our-mf.toml`, as in the [example](#example): a few lines.
2. `our.kg`, with a notation which does not exist yet:

   ```
   grammar Our extends Cobol.

   add to statement = fetchRateStatement end

   def fetchRateStatement =
       'FETCH-RATE' (%read identifier | literal) INTO (%write identifier)
   end
   ```
3. In `cobaltite.toml`, the names of both files.

Findings:

- Without adding alternatives (`add to`), step 2 would need a copy of `statement`.
- Names in the statement are resolved without more work, as that goes by nodes such as
  `identifier`.
- Control is taken to go on after an unknown statement. One which ends the program,
  or goes to a paragraph, cannot be described. That may need marks as well.

## Run-time rules

`Rules` in `rules.rs` has the right form already, but was made for two compilers:

- `has_gnucobol_files` is three rules in one. It has to be split: whether `ASSIGN` can
  name an item, what a short record leaves in the area, and what `WRITE` without
  `ADVANCING` adds.
- Switches whose "no" is the way of IBM should name both ways, for instance
  `inspect = "by-phrase"` or `"by-position"`.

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
one. Whether results may be published depends on the licence of the compiler.

## Decisions

The first two shape everything else.

1. **What is a dialect?** Proposed: one environment per file, with options as
   fragments to extend.
2. **Is it enough to choose between algorithms we have?** Proposed: yes, and we accept
   that new ones need Rust.
3. **Marks in `.kg` for reading and writing**, instead of paths in a rule file?
   Proposed: yes.
4. **How are grammars extended?** Proposed: replacing rules, and adding alternatives.
   The notation is open.
5. **Evidence**: is it worth having, and do `assumed` rules make results uncertain?
   Proposed: yes to both.
6. **Which features refuse to work** when rules are missing? Proposed: the table
   [above](#when-rules-are-missing).
7. **Compatibility**: do files get a version number for their format? Not discussed yet.

## Order of work

Each step is useful without the next:

1. Storage rules. Right and wrong are clear, and `compare_layouts` can check them.
2. Run-time rules, and the programs to find rules.
3. What can be moved and compared.
4. Extending grammars, then the marks.
