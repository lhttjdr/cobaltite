# Programs used for trying things out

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

These were written for Micro Focus. They have no licence, so nothing of them may be copied into this repository.

| Repository | Commit |
|---|---|
| <https://github.com/pingleware/apac-accounting-code> | `bee104c735` |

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

The programs get the options and copybooks which they have in the test suite.
