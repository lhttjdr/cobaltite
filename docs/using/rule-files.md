# Your own rule files

How to tell Cobaltite what your compiler does otherwise: a release or patch which it does not list, rules which differ from it on, and directives which it does not know.

Related: [the rules and the format of the files](../execution/semantic-rules.md) · [names of versions](versions.md) · [directives](directives.md) · [all docs](../README.md)

**Put it into a rule file and name the file with `--rules`, or with `rules` in `cobaltite.toml`.** It has the keys of the built-in files, and what it says counts before them.

## Example

`our.toml`, for a Visual COBOL 2.3 Update 2 with patches of one's own:

```toml
format = 1
name = "our compiler"
extends = ["MF"]
vendor = "MF"

[release."VC-2.3-U2-OURS"]
parent = "VC-2.3-U2"
title = "Visual COBOL 2.3 Update 2 with our patches"

[since."VC-2.3-U2-OURS".run]
# Our handbook, page 7.
quote = "apostrophe"

[directive.OUR-TRACE]
page = "our handbook, page 12"

[[directive.OUR-TRACE.form]]
plain = true
nothing = true

[[directive.OUR-TRACE.form]]
value = "FULL"
refused = "as a program which is not here writes the trace"
```

On the command line:

```sh
cobaltite run --rules our.toml --dialect MF:VC-2.3-U2-OURS PROG.cbl
```

In `cobaltite.toml`:

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-2.3-U2-OURS"
rules = ["our.toml"]
```

With it `QUOTE` is an apostrophe, `$SET OUR-TRACE` is passed over, and `$SET OUR-TRACE"FULL"` is refused with the reason given. With `--dialect MF:VC-2.3-U2` and the same file `QUOTE` is a quotation mark.

## What a file can have

| Key | Meaning |
| --- | --- |
| `vendor` | whose releases the file names: `MF`, `IBM`, `FUJITSU` or `ISO`. Needed for the keys below, and it must be the dialect of the rules |
| `[release."<name>"]` | a release of your own. `parent`, which is needed, is the release from which it comes; `title` is its name in full |
| `[since."<release>".<section>]` | rules from that release on, for all which come from it. `level 18` in place of a release is every release of that level or above |
| `[directive.<NAME>]` and `[[directive.<NAME>.form]]` | a directive, only with `vendor = "MF"`: which releases have it, and what each of its forms does |
| `[why]` | texts which `why` of a directive names |

- A release of your own does all that its parent does, except for what your files say of it. It has the level and the reserved words of its parent, so `level`, `words`, `stands-for`, `was` and `checked` are refused.
- Of a directive which Cobaltite does not know, a form can say `rules`, `nothing`, `refused` or `outside-only`. The keys which name code of Cobaltite (`code`, `setting`, `point`, `unsettled`, `default`) are refused.
- Of a directive which Cobaltite knows, a file can only say which releases have it, or one of its values: `has`, `why`, `since` and `set`. To change what it does, give the rules themselves.
- A mistake in a file is an error with its line, and nothing is checked or executed. So is one rule in two spellings, as `COMP-6` and `COMPUTATIONAL-6`, outside `since` or in one release: keep one of the lines.
- All keys are described in [Rules by release](../execution/semantic-rules.md#rules-by-release) and [Directives by release](../execution/semantic-rules.md#directives-by-release).

## Which value counts

- A value of your file counts before a built-in one. Of several files the later one counts; it can name the releases of those before it.
- **Leave `extends = ["MF"]` out of a second file.** With it the file brings the built-in values once more, and they count over those of the file before. Without it the file says only what is in it.
- **A value without `since` holds at every release**, also where it is the one which Cobaltite has for the last release. For a rule that differs by release, put it under `since` if it is not meant for the older ones.
- **`syntax = "MF:NE-3.0"` in a file gives the rules that the file does not name their values at that release.** Check this in a file which names a release there and relied on the values of the last one.
- **If no file extends a dialect, only the rules which the files name are there.** A program which needs another one is refused before the run, with the name of the rule: `there is no rule for run.json-all-suppressed` for [`JSON GENERATE` with `SUPPRESS`](json-null.md#a-rule-file-without-json-all-suppressed), `run.external-record-names` for [an `EXTERNAL` record with `AS`](calls.md#a-rule-file-without-external-record-names), `run.renames-moves` for [a `MOVE` of a level 66 of several items](move.md#a-rule-file-without-renames-moves).
  - Three rules under `[run]` can be left out. This is what holds then:

    | The rule | Without it |
    | --- | --- |
    | `binary-byte-order` | `"big-endian"`: `BINARY`, `COMP` and `COMP-4` have the highest byte first |
    | `stop-with-text` | `"shown"`: `STOP` with a literal shows it |
    | `sign-of-zero` | `"kept"` if the file has `environment = "micro-focus"`, otherwise `"dropped"`: whether a number below zero whose digits are cut to zero keeps its minus sign |

  - A file with `syntax = "HITACHI"` has to name them, as Hitachi COBOL2002 does something else for each. With `"unknown"` a rule is not known, as any other.
  - **A file which extends a dialect has the `sign-of-zero` of that dialect, also if it gives another `environment`.** If yours extends `IBM` and has `environment = "micro-focus"`, add `sign-of-zero = "kept"` for zeros with a minus sign. `FUJITSU` and `common` have none of the three rules, so for a file which extends one of these the table holds.
- An option, such as a directive in the source, counts before all files.
  - `P64` and `INTLEVEL` of Micro Focus only tell how many digits a binary item can have. Sizes of COMP, COMP-5 or COMP-X in your file which are not the built-in ones stay as they are, also for the number of digits. `IBMCOMP` and `NOIBMCOMP` tell the bytes and replace them.

## Patches which are not listed

`MF:VC-2.3-U2-HF07`, `MF:NE-5.1-WP7` and the like, with the letters `HF`, `WP` or `PU` and a number after a listed release, are taken as that release, with a warning, which is also in the [JSON](json.md) of `check`, `lint`, `run` and `test`; the language server does not show it. If the patch changes something, add it with `[release]`: then there is no warning. Any other unknown version is an error.

## Where a value is from

`cobaltite rules` shows the rules of the chosen release. `--why` tells where one is from:

```sh
cobaltite rules --rules our.toml --dialect MF:VC-2.3-U2-OURS --why run.quote
```

- It shows the value, how it is known, the file and the line, the release from which on it holds, the comment of the file beside it, and what it is in place of. For `storage` it also says where the pages of the release were not read.
- The kind of evidence goes with the value: `[evidence]` of your file tells how its own values are known, and that of a rule which it only inherits. A value of a built-in file keeps its own.
- The key is a rule (`run.quote`), a section (`storage`) or a directive of Micro Focus (`CHECKDIV`).
- `--json` gives the same as [JSON](json.md#the-document-of-rules---why). `--project` is refused with it, as the files of a project can have different rules.
- `cobaltite rules` shows the rule files only, not the defaults which a run adds by the platform and the level. So it keeps `any-case` for `run.program-names` on UNIX from level 16 and with `MF` alone, where a run uses `CASE` ([the default on UNIX](program-names.md#the-default-on-unix)).

## Rules which are only assumed

**A program can depend on a rule which no page of the vendor tells. `run`, `compile` and `java` then name it on the error output:**

```text
What the program does may depend on rules which are only assumed: run.moved-floats
```

- It is no error: the program runs or is made, the exit status is the same, and the line is neither in the compiled program nor in the Java code.
- `run` tells it before the first statement, `compile` and `java` when they translate. `test` tells it once, and with `--json` it is an entry of the kind `assumed`.
- With the dialects of IBM it comes for a program which gives a `COMP-1` or `COMP-2` item a number by `MOVE` or `VALUE`, with those of Micro Focus for a program which uses [one of four rules](../execution/semantic-rules.md#assumed-rules-of-micro-focus) where no page tells, such as `CALL`, pointers, `COMP-5` or `DISPLAY` of `COMP`, and with RM/COBOL where the order of the bytes counts. The rules of GnuCOBOL are measured, so it does not come there.
- An earlier Cobaltite did not tell it with `java`. A script which takes any text on the error output for a failure has to look at the exit status instead.
- If you know the value from your handbook or your compiler, put it into a rule file with its evidence, as above. The rule is then not named any more.
