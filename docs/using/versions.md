# Names of the versions of Micro Focus

What to write for a version of Micro Focus, and what to change where a setting has a name in the old form, as `MF:2.3U2`.

Related: [differences between the versions](../dialects/dialect-versions.md) · [rule files](../execution/semantic-rules.md#releases-of-compilers) · [all docs](../README.md)

**A setting with an old name is refused, and nothing is checked, translated or executed. Replace the name by the one in the message.** Only names with a version after `MF:` are affected: `MF` alone is the latest version, and the names of the other dialects are as they were.

| Where the name is | The message |
| --- | --- |
| `--dialect` on the command line | `Unknown dialect: MF:2.3U2. It is now called MF:VC-2.3-U2.` |
| `dialect` in `cobaltite.toml`, under `[source]` or `[[override]]` | `unknown version in dialect = "MF:2.3U2", it is now called "MF:VC-2.3-U2"` |
| `syntax` in `cobaltite.toml`, under `[source]` or `[[override]]` | ``unknown syntax `MF:2.3U2`, it is now called `MF:VC-2.3-U2` `` |
| `syntax` in a rule file | `syntax is MF:2.3U2, which is now called MF:VC-2.3-U2` |
| a mark in a grammar of your own (`--grammars`, or `grammars` in `cobaltite.toml` under `[parser]`) | ``unknown dialect `MF<2.3U1`, it is now called `MF<VC-2.3-U1` `` |

- The output has the new names too. A program which reads them needs the same change:
  - the lists of `detect` and `dialects`;
  - `storage_unknown` in the JSON of `export` and of the index, which names the versions whose storage rules are known;
  - the messages which name a version, as those on storage rules which are not known, and on a function which a version does not have.
- In a grammar of your own, the marks for a product have the new names, as `MF<VC-2.3-U1`. Those for a level stay numbers, as `MF>=19`.

## Example

In `cobaltite.toml`:

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-2.3-U2"
```

On the command line:

```sh
cobaltite check --dialect MF:VC-2.3-U2 PROG.cbl
```

## Old and new names

The part before the first hyphen is the product: `OC` Object COBOL, `NE` Net Express, `SX` Server Express, `VC` Visual COBOL and Enterprise Developer. `LEVEL` is a level of the directive `MFLEVEL`. A level stands for the latest product which has it, if there is one: `MF:LEVEL-18` is `MF:VC-2.3-U2`. Upper and lower case are the same.

A patch which is not listed, such as `MF:NE-5.1-WP7` or `MF:VC-2.3-U2-HF07`, is taken as the release before it, with a warning. How to add it with what it changes, or a release of your own: [your own rule files](rule-files.md#patches-which-are-not-listed).

| Product | Old name | New name |
| --- | --- | --- |
| COBOL 3.2 | `MF:3.2` | `MF:COBOL-3.2` |
| Object COBOL 4.1 | `MF:OC4.1` | `MF:OC-4.1` |
| Net Express 3.0 | `MF:NE3.0` | `MF:NE-3.0` |
| Net Express 3.1 | `MF:NE3.1` | `MF:NE-3.1` |
| Server Express 2.0 | `MF:SX2.0` | `MF:SX-2.0` |
| Server Express 2.2 | `MF:SX2.2` | `MF:SX-2.2` |
| Net Express 4.0 | `MF:NE4.0` | `MF:NE-4.0` |
| Server Express 4.0 SP1 | `MF:SX4.0SP1` | `MF:SX-4.0-SP1` |
| Server Express 4.0 SP2 | `MF:SX4.0SP2` | `MF:SX-4.0-SP2` |
| Net Express 5.0 | `MF:NE5.0` | `MF:NE-5.0` |
| Server Express 5.0 | `MF:SX5.0` | `MF:SX-5.0` |
| Net Express 5.1 | `MF:NE5.1` | `MF:NE-5.1` |
| Enterprise Developer 2.1 | `MF:2.1` | `MF:VC-2.1` |
| Visual COBOL and Enterprise Developer 2.2 | `MF:2.2` | `MF:VC-2.2` |
| Visual COBOL and Enterprise Developer 2.2 Update 1 | `MF:2.2U1` | `MF:VC-2.2-U1` |
| Visual COBOL and Enterprise Developer 2.2 Update 2 | `MF:2.2U2` | `MF:VC-2.2-U2` |
| Visual COBOL and Enterprise Developer 2.3 | `MF:2.3` | `MF:VC-2.3` |
| Visual COBOL and Enterprise Developer 2.3 Update 1 | `MF:2.3U1` | `MF:VC-2.3-U1` |
| Visual COBOL and Enterprise Developer 2.3 Update 2 | `MF:2.3U2` | `MF:VC-2.3-U2` |
| Visual COBOL and Enterprise Developer 3.0 | `MF:3.0` | `MF:VC-3.0` |
| Visual COBOL and Enterprise Developer 4.0 | `MF:4.0` | `MF:VC-4.0` |
| Visual COBOL and Enterprise Developer 5.0 | `MF:5.0` | `MF:VC-5.0` |
| Visual COBOL and Enterprise Developer 6.0 | `MF:6.0` | `MF:VC-6.0` |
| Visual COBOL and Enterprise Developer 7.0 | `MF:7.0` | `MF:VC-7.0` |
| Visual COBOL and Enterprise Developer 8.0 | `MF:8.0` | `MF:VC-8.0` |
| Visual COBOL and Enterprise Developer 9.0 | `MF:9.0` | `MF:VC-9.0` |
| Visual COBOL and Enterprise Developer 10.0 | `MF:10.0` | `MF:VC-10.0` |
| Visual COBOL and Enterprise Developer 11.0 | `MF:11.0` | `MF:VC-11.0` |
| Visual COBOL and Enterprise Developer 12.0 | `MF:12.0` | `MF:VC-12.0` |
| A level of `MFLEVEL` | `MF:1` to `MF:24` | `MF:LEVEL-1` to `MF:LEVEL-24` |
