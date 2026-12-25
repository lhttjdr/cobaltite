# Programs used for trying things out

The public COBOL repositories on which changes are tried before and after.

Related: [performance](../execution/performance.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

Beside the test data of the repository, changes are tried on COBOL programs from
public repositories: 1393 files are checked before and after a change, and every
message which is new or gone is looked at. They are not part of this repository;
each has its own licence. Clone them again when they are needed:

| Repository | Commit |
|---|---|
| <https://github.com/shamrice/COBOL-Examples> | `5c6dc7ceda` |
| <https://github.com/gaessaki/COBOLCalc> | `3e4af9afba` |
| <https://github.com/nuranjanagit/COBOL_TANDEM_CONVERSION-NURANJANA> | `a239740119` |
| <https://github.com/ojunkes/CobolWeb> | `2f49e78311` |
| <https://github.com/shreemithran/Hp-NonStop-Bootcamp> | `bfe7940e68` |
| <https://github.com/IBM/IBM-Z-zOS> | `b92569eeaa` |
| <https://github.com/wenhan-sqs-org/NetCobol-scan> | `797e0d3e5c` |
| <https://github.com/angeloa/TANDEM-COBOL> | `96c386d3f0` |
| <https://github.com/aws-samples/aws-mainframe-modernization-carddemo> | `59cc6c2fd7` |
| <https://github.com/cicsdev/cics-async-api-credit-card-application-example> | `c32c52fcfd` |
| <https://github.com/cicsdev/cics-banking-sample-application-cbsa> | `6727d03718` |
| <https://github.com/cicsdev/cics-genapp> | `f6f3f4b258` |
| <https://github.com/ve3wwg/cobcurses> | `fffa1142c1` |
| <https://github.com/Apress/cobol-VB-on-.net> | `1113fe35af` |
| <https://github.com/neopragma/cobol-check> | `c79624bd28` |
| <https://github.com/openmainframeproject/cobol-programming-course> | `780b1c9624` |
| <https://github.com/neopragma/cobol-samples> | `11ad5f8c9f` |
| <https://github.com/bpdts/cobol-task> | `4e96e4960b` |
| <https://github.com/neopragma/cobol-unit-test> | `8e2c04fc8c` |
| <https://github.com/IBM/dbb-zappbuild> | `796f48dd82` |
| <https://github.com/OlegKunitsyn/fuji-bitwise> | `eb305ac50c` |
| <https://github.com/OCamlPro/gnucobol-contrib> | `789bc95d2d` |
| <https://github.com/debinix/openjensen> | `62cf0e3bc4` |
| <https://github.com/darmin/sample-mainframe-repo> | `61e51d123a` |
| <https://github.com/rsduapitue-del/visual-cobol> | `f35f2820bf` |
| <https://github.com/walmartlabs/zFAM> | `f57e36adec` |
| <https://github.com/IBM/zopeneditor-sample> | `8f9835308d` |

For Micro Focus there is also the dataset [X-COBOL](https://doi.org/10.5281/zenodo.7968845), which has the COBOL files of
84 public repositories. Those of `abrignoli/COBSOFT` are 45 programs written for Micro Focus, with screens and indexed
files. All but one can be parsed: `--dialect MF`, with the folder itself after `-I`.

These were written for Micro Focus, too. The first one is by far the largest, with 4520 files. Not all
of them have a licence, so nothing of them may be copied into this repository.

| Repository | Commit |
|---|---|
| <https://github.com/shujuuu/kello> | `c73a3c9860` |
| <https://github.com/pingleware/apac-accounting-code> | `bee104c735` |
| <https://github.com/ssalvatella/CitaME> | `1ba1cd156b` |
| <https://github.com/RoySpino/InGen_Soda_Machine> | `511b1365e4` |
| <https://github.com/paolopig/cobol_vs> | `e0e86e9793` |
| <https://github.com/petli/VisualCobolCodeExamples> | `2f49a144a5` |
| <https://github.com/10thTARDIS/COBOL_Projects_Spring_2017> | `f056f335ba` |
| <https://github.com/alto4/CobolFinalProject> | `20afc20d64` |
| <https://github.com/smitpatelx/cobol_project> | `f643b5eba6` |
| <https://github.com/kiranhexaware/visual-cobol-qa-2> | `a1dfc46457` |
| <https://github.com/brokenprogrammer/CobolGL> | `ddbbc3660e` |
| <https://github.com/cledirjusto/cobol> | `3a83d6b247` |
| <https://github.com/hpaluch/cobol-demoseq> | `3f6256ad37` |

The programs of `kello` use the vocabulary of Dialog System: statements such as `MOVE-OBJECT-HANDLE`, which
the copybook `DSLANG.CPY` defines with `INVOKED AS`. They can only be parsed with that copybook:
`--preprocess`, and after `-I` the folders `src/copybook_files`, `CPY` and `CPB`. 1414 of the 1417 can be parsed, and the
other 3 are copies of one file, parts of which were overwritten. `DS-CNTRL.MF`, which comes with
Micro Focus COBOL, is built in. Some other copybooks are not in the repository either.

They parse the same at every level of the policy for behaviour no manual settles, but `INVOKED` in a call prototype is the point `UCA017` (see [unspecified behaviour](../unspecified-behaviour.md#registered-points)): `check` refuses the prototypes of `DSLANG.CPY` by default, and `--unspecified UCA017=unguaranteed` accepts them with a warning.

The programs of `apac-accounting-code` are from two times. Of the 717 outside the folder `New Development` 703 can be
parsed. The other 14 have mistakes: words which are misspelt or missing, a period too many, text in the wrong column. In
`New Development` it is 108 of 339: in 211 of the others the text of many lines starts in the wrong column.

How to repeat it:

    cobaltite check --preprocess -I <folder of the file> -I <folders with copybooks> \
        --encoding windows-1252 --format FIXED|VARIABLE|FREE <file>

The format differs from file to file: take the one which leaves the least text
unknown (`cobaltite unknown`). Folders with copybooks are mostly called `cpy`, `copy`,
`copybooks`, `cpy-bms` or `copylib` and are next to the one with the program.
Files which are not whole programs were left out.

The rules of GnuCOBOL are also tried on the programs in its test suite
(`tests/testsuite.src/*.at` in the source of GnuCOBOL 3.2): the parts `AT_DATA`
for which `AT_CHECK` expects the compiler to return 0, 1257 programs. With cobc on
the path, this lists what `check` reports in those which it does compile:

    cargo run -p cobaltite-semantics --example compare_cobc -- --names <folder>/*.at

The programs get the options and copybooks which they have in the test suite. Of the
options, our check takes `-std=ibm` as `--rules GC,GC+IBM`, `-std=mf` as `GC,GC+MF`,
`-fintrinsics` as the rule `names.intrinsics`, `-fhp-octal-literals` as `types.hp-octal-literals`,
`-freserved-words` as `names.reserved-words`, `-fregister` as `names.registers`, and `-freserved` and
`-fnot-reserved` as `[names.words]`. In 16 of the 1255 programs which cobc compiles something is reported
(see [todo.md](../todo.md#data-of-gnucobols-test-suite)). The `long` of C has the size of the computer
which runs cobc: `GC-LP64`, or `GC-LLP64` on Windows.

## Programs from practice (2026-12-19)

**Users ran 263 Micro Focus Pro\*COBOL batch programs of their own: 29% were accepted as they were, and 98% with six local patches.** The programs are not in this repository. What they found is settled by the manuals (Micro Focus, Pro\*COBOL, Oracle) before it changes anything, with a test naming the page, or refused with the manuals checked if they are silent.

- Sources in Shift_JIS, `PIC N` as Shift_JIS DBCS.
- Run with `cobaltite run --dialect MF --encoding Shift_JIS --preprocess --sql oracle:19 --precompiler-option MODE=ORACLE` and the cargo feature `oracle`, against Oracle XE 21c, as a check before their real test environment.
- 96 of 97 programs without CALL and 85 of 98 with CALL ran to the end.
- One batch main program gave the expected error message in 12 of 19 test cycles; one more differed only by finding B1, a blank SQLERRMC after "no data found", which is now set ([input.md](../using/input/README.md), SQLERRMC of "no data found").
- The first check (2026-12-19), against the code and the Pro\*COBOL 12.2 guide (ja), covered 5 of their 17 findings (A1 to A6, B1 to B5, C1 to C6): A1, A6, B1, B2 and the alias and hint parts of C1 held; the no-colon part of C1 did not.
- The memory they measured, about 1.1 KB for each word after COPY, was cut by a quarter: [performance.md](../execution/performance.md#memory-of-a-program-with-many-copy-statements-2026-12-21).
