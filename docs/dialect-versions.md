# Versions of dialects: how it works and where it comes from

For those who work on it. What can be chosen is in the [README](../README.md#versions),
what is supported in [compatibility.md](compatibility.md).

## In the code

- `crates/cobaltite-grammars/src/dialects.rs`: the dialects and their versions, oldest
  first. Without a version a name means the latest.
- `crates/cobaltite-grammars/kg/Cobol.kg`: marks before a part of a rule, such as
  `%only(MF GC)`, `%except(ISO<2002)`, `%only(IBM>=6.1)`. A version after a
  comparison has to be one of the list in `dialects.rs`.
- `crates/cobaltite-grammars/words/*.txt`: reserved words. `WORD 6.1` is reserved since
  that version, `WORD` in all. ISO has a file for each standard.
- `crates/cobaltite-parser/tests/dialects.rs`: tests, such as `versions_of_compilers`.
- Projects: `dialect` chooses the record layouts, and `syntax` the dialect of strict
  mode if it is another one. Layouts do not depend on the version.

Everything is parsed whatever the version; versions only matter for strict mode. A
warning names the version only where versions of that dialect differ.

The grammar has syntax of all dialects, so a word can be a keyword of one and a name
of another: `COLOR` for IBM, for example. A word is taken for a name if

- the source declares it, after a level number, `FD`, `SD`, `SELECT` or `INDEXED BY`, and
- the dialect is known not to reserve it.

Syntax which is marked as that of other dialects cannot start with such a word then. So
`WAIT` is still a statement in sources which have no item of that name, and strict mode
warns about it. A copybook counts only if it is expanded.

## Sources

| Dialect | Source | What it does not tell |
| --- | --- | --- |
| ISO | draft of the standard of 2014 with its list of changes; GnuCOBOL 3.2 with `-std=cobol85`, `2002`, `2014` | 2023: only published lists of new features, no reserved words |
| IBM | Enterprise COBOL language references 4.2, 5.2, 6.1 to 6.4, and the migration guide of 6.4 | 5.1 only by lists of changes. What a PTF added counts as there from the start of its version |
| Micro Focus | table of reserved words of Net Express 6.0 (`lhares01.htm`), with the level of `MFLEVEL` for each | words of levels 13, 14 and 17 to 21 |
| Fujitsu | COBOL文法書 of NetCOBOL V10.2 (B1WD-1361-03Z0), release notes of V12 for Linux | which words came after V10.2, and all of what V13 added |

Known of NetCOBOL: `LOCAL-STORAGE` and `RECURSIVE` came with V10.4, UTF-32 with V11
and `COMP-6` with V12.

Levels of `MFLEVEL`: 10 is COBOL 3.2, 11 Net Express 3.0, 12 Net Express 4.0 to 5.1,
15 Net Express 5.1 with WrapPack 5 and 6.0, 16 Visual COBOL R4, 21 Visual COBOL 7.0
(this last one by a search result only).

Worth knowing before doing more:

- The tables of words in the PDFs of IBM lose their columns unless extracted with
  `pdftotext -table`.
- The table of Micro Focus gives names of SQL types (`CHAR`, `BLOB`, ...) to all
  dialects. They were left out, as they are used as names in the NIST programs.
- The documentation of Visual COBOL at microfocus.com denies access to programs, and
  software.fujitsu.com checks for robots. Both can be read with a browser.
- GnuCOBOL is under the GPL: take facts from it, not its text or code.

## What was compared

With GnuCOBOL 3.2 on the programs of its test suite, before the versions of the
other dialects were added. The numbers are programs.

| Standard | Both accept | Both refuse | Only Cobaltite accepts | Only GnuCOBOL accepts |
| --- | --- | --- | --- | --- |
| 1985 | 364 | 1004 | 191 | 30 |
| 2002 | 811 | 485 | 243 | 48 |
| 2014 | 862 | 476 | 195 | 54 |

The 510 files of the NIST suite for COBOL 85 in strict mode: with `ISO:1985` only
placeholders (`XXXXX`) are reported, with `IBM:4.2` also the communication facility,
and with `FUJITSU:10.2` and `MF:12` nothing.

18 of the 510 files are not parsed completely, none of them for lack of syntax:

- 5 of the 459 programs (`IX302M`, `RL302M`, `SQ302M`, `NC174A`, `NC254A`) have
  placeholders such as `XXXXX053` in place of a clause or a literal, which have to be
  filled in for each compiler.
- 13 of the 51 copybooks are no COBOL on their own: they start or end within a data
  description, a file description or an `IF` (`K101A`, `K1FDA`, `K1P01`, `K1PRC`, `K1W01`,
  `K1W02`, `K1W03`, `K3SML`, `K5SDA`, `K5SDB`, `KP009`), or have nonsense which
  `REPLACING` takes out (`KP004`, `KP010`). In the programs which copy them
  (`--preprocess -I`) all of their text is parsed.

No version of IBM, Micro Focus or Fujitsu was compared with the compiler itself.
