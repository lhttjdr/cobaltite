# Versions and what is supported

English · [简体中文](../../zh/dialects/compatibility/README.md) · [日本語](../../ja/dialects/compatibility/README.md)

Which dialects, versions and features are supported, with the source of each cell.

Related: [compatibility-notes](../compatibility-notes/README.md) · [dialect-versions](../dialect-versions.md) · [dialect-history](../dialect-history.md) · [evidence](../../evidence/README.md) · [all docs](../../README.md)

State of 13 December 2026. The [README](../../../README.md) has a summary.

| Sign | Meaning |
| --- | --- |
| ✔ | supported |
| ◐ | in part; for a version: supported, but by the rules of another version or an incomplete list, so it may be off |
| ✘ | not supported |
| – | does not apply |

## Dialects and versions

Look up your compiler and its version. Where the table has a **name**, strict mode
goes by the rules of that version, as with `--dialect IBM:6.2`; without a version
it is the latest. All other versions of a dialect get the same rules, which come
from the versions with a source in the table. A version takes the storage rules of
its dialect only where they are known to hold there: `MF:VC-2.1` to `MF:VC-2.3-U2`, `MF:VC-8.0` to
`MF:VC-12.0`, `IBM:6.4` and `FUJITSU:10.2` ([dialect-versions.md](../dialect-versions.md)), as
`--dialect MF:VC-2.3-U2` or `dialect = "MF:VC-2.3-U2"` in `cobaltite.toml`; at other versions
`layout` and `run` ask for `--rules`, and their layouts are ◐. Programs for versions
which are not listed are parsed all the same, and
text which the grammar does not know is skipped and reported. How old each version is can be found in
[dialect-history.md](../dialect-history.md).

- **Syntax after**: where our knowledge of its syntax comes from; *nothing* if we
  did not look at that version.
- **Strict mode**: warnings about syntax which the dialect does not have.
- **Reserved words**: strict mode also reports names which are reserved. At 9.0 a name which is one of the eight words newly reserved there is also told without strict mode, and strict mode reports every reserved word in the sixteen positions of `defined_names` which 9.0's names use (DECLARE local, FUNCTION-ID, RD and report group, class, interface, method, property, delegate, enum, iterator, valuetype, attribute, prototypes).
- **Layouts**: offset and length of data items.
- **Compared**: with the results of the compiler itself. `–` is where the
  vendor [does not permit that](#compilers-which-are-not-compared), or there is no compiler.
- **Reference**: whether we have a manual of that version, with a link to it: ✔ the whole,
  ◐ a part, a draft, or another kind of document, ✘ none. It can be newer than what the
  syntax was written after. The files and their editions are in [reference](../../../reference/README.md).

| Dialect | Version (name) | Syntax after | Strict mode | Reserved words | Layouts | Compared | Reference |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **IBM** | | | | | | | |
| Enterprise COBOL for z/OS | 3.x, 4.1 | nothing | ◐ | ◐ | ◐ | – | ◐ the language references of [3.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr00.pdf) (SC27-1408-00), [3.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr10.pdf) (SC27-1408-01), [3.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr20.pdf) (SC27-1408-02), [3.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr30.pdf) (SC27-1408-03) and [4.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr40.pdf) (SC23-8528-00); no programming guide. Their diagrams are not transcribed, so the syntax is not after them ([notes](../compatibility-notes/diagrams.md#ibm-diagrams)) |
| `IBM` | 4.2 (`IBM:4.2`) | manual | ✔ | ✔ | ◐ | – | ✔ [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf) |
| | 5.1 (`IBM:5.1`) | lists of changes | ✔ | ✔ | ◐ | – | ◐ the [language reference of 5.1.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr11.pdf) (SC14-7381-02), a later modification level, as supporting evidence, and the [migration guide of 6.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf); none of 5.1.0 (`igy5lr10` answers 404, [evidence.md](../../evidence/README.md#browser-search-t0435)) |
| | 5.2, 6.1, 6.2, 6.3 (`IBM:5.2` ...) | reserved words, lists of changes ¹ | ✔ | ✔ | ◐ | – | ✔ [5.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf), [6.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf), [6.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf), [6.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf) |
| | 6.4 (`IBM:6.4`) | manual, in part; lists of changes ¹ | ✔ | ✔ | ✔ | – | ✔ [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf) |
| | 6.5 | nothing | ◐ | ◐ | ◐ | – | ✔ the [language reference](https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf) (SC27-8713-04, 2026), also [in Japanese](https://web.archive.org/web/20260608225319/https://www.ibm.com/docs/ja/SS6SG3_6.5/pdf/lrmvs.pdf) (2025) and the [migration guide](https://web.archive.org/web/20260607084029/https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/mg.pdf) (GC27-8715-04) ([evidence.md](../../evidence/README.md#ibm-6-5-manuals)) |
| COBOL for OS/390 & VM, COBOL for VSE/ESA | 2.2; 1.1 | nothing | ◐ | ◐ | ◐ | – | ✔ OS/390 & VM 2.2: [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igylr205.pdf) (SC26-9046-04), [programming guide](https://publibfp.dhe.ibm.com/epubs/pdf/igypg205.pdf) (SC26-9049-05), [migration guide](https://publibfp.dhe.ibm.com/epubs/pdf/igymg202.pdf) (SC28-1939-02); VSE/ESA 1.1: [language reference](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268073.pdf) (SC26-8073-02), [programming guide](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268072.pdf) (SC26-8072-02) |
| ILE COBOL | IBM i 7.3 | manual | ✔ | ✔ | ✘ | – | ✔ [language reference](https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf) |
| `ILE` | others | nothing | ◐ | ◐ | ✘ | – | ◐ [COBOL/400 of 1994](https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf); [language reference of V6R1](https://public.dhe.ibm.com/systems/power/docs/systemi/v6r1/en_US/sc092539.pdf) (SC09-2539-06), not yet used for versions |
| OS/VS COBOL, VS COBOL II | | single clauses | ✘ | ✘ | ✘ | – | ◐ OS/VS COBOL: [IBM VS COBOL for OS/VS 2.4](https://mirrorservice.org/sites/www.bitsavers.org/pdf/ibm/370/OS_VS/cobol/GC26-3857-3_IBM_VS_COBOL_for_OS_VS_Rel_2.4_Aug83.pdf) (GC26-3857-3, 1983, scanned); none of VS COBOL II |
| **Micro Focus** | | | | | | | |
| Micro Focus COBOL | levels 1 to 9 (`MF:LEVEL-1` to `MF:LEVEL-9`) ² | reserved words, manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language Reference of LEVEL II COBOL (level 1; 1984 and 1985), the Language Reference of COBOL for UNIX for HP MPE/iX 5.0 (COBOL 3.2, Issue 14 of April 1994; its reserved words give levels 1 to 9) with its Additional Topics, User Guide, Getting Started and Compatibility Guide, and the release notes of COBOL 3.2.20 for Solaris 2.3 and DG/UX ([dialect-versions.md](../dialect-versions.md#cobol-32-and-32j)): see [reference](../../../reference/README.md) |
| `MF` | COBOL 3.2 and 3.2J (`MF:COBOL-3.2`) | reserved words, manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language Reference of 3.2 as HP printed it for MPE/iX 5.0 (Issue 14, April 1994), its System Reference, Volumes 1 and 2 (B2433-90044 and B2433-90046, Issue 2, April 1994: file-name mapping, COBDATA and the run-time configuration file, [execution.md](execution.md#environment-variables-of-files-for-micro-focus), with its 14 run-time tunables, [execution.md](execution.md#tunables-of-cobol-3-2)), and the release notes of 3.2.20 for Solaris 2.3; no manual of 3.2J ([dialect-versions.md](../dialect-versions.md#mf-3-2-version)) |
| | Object COBOL 4.1 (`MF:OC-4.1`, `MF:LEVEL-10`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language Reference and other books of Object COBOL 4.1 and 4.1.20: see [reference](../../../reference/README.md) |
| | Net Express 3.0 (`MF:NE-3.0`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the whole Language Reference and its Additional Topics of the Japanese edition 3.0 J (PDFs, with the diagrams), and 27 pages of the English one without its images; the Japanese diagrams are compared with the grammar where they are those of later versions: see [reference](../../../reference/README.md), [notes](../compatibility-notes/diagrams.md#books-of-levels-11-and-12) |
| | Net Express 3.1, Server Express 2.0 and 2.2 SP1 (`MF:NE-3.1`, `MF:SX-2.0`, `MF:SX-2.2`, `MF:LEVEL-11`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language References, and other books of Server Express 1.0 and 2.0: see [reference](../../../reference/README.md) |
| | Net Express 4.0 (`MF:NE-4.0`) | manual, in part ³, DIALECT sets (`MF`, `ANS85`; inferred from the books before and after it, [rhcdirb7, rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)) | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the whole Language Reference of the Japanese edition 4.0 J (a PDF of 741 pages, with the diagrams), and 26 pages of the English one with 3 of its images; the Japanese diagrams are compared with the grammar where they are those of later versions: see [reference](../../../reference/README.md), [notes](../compatibility-notes/diagrams.md#books-of-levels-11-and-12) |
| | Server Express 4.0 SP1 (`MF:SX-4.0-SP1`) | manual, in part ³, DIALECT sets (`MF`, `ANS85`; inferred from the books before and after it, [rhcdirb7, rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)) | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ the Language Reference, in English and in Japanese: see [reference](../../../reference/README.md) |
| | Server Express 4.0 SP2 (`MF:SX-4.0-SP2`) | manual, in part ³, DIALECT sets (`MF`, `ANS85`; [rhcdirb7, rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)) | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language Reference (in Japanese), pages of those of Server Express 4.0, 5.0 and 5.1: see [reference](../../../reference/README.md) |
| | Net Express 5.0 and 5.1, Server Express 5.0 (`MF:NE-5.0`, `MF:SX-5.0`, `MF:NE-5.1`, `MF:LEVEL-12`) | manual, in part ³, DIALECT sets (`MF`, `ANS85`; [rhcdirb7, rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)) | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language Reference of 5.0, pages of that of 5.0 WrapPack 3, the reserved words of 5.1 WrapPack 1, the Language References of Server Express 5.0 and 5.1 (in Japanese), the Language References of Net Express 5.1 WrapPack 1 and Server Express 5.1 WrapPack 2 (in English): see [reference](../../../reference/README.md) |
| | Net Express 5.1 WrapPack 2 to 6.0 SP1, Visual COBOL R1 (`MF:LEVEL-13` to `MF:LEVEL-15`) | reserved words added at each level, manual, in part ³, DIALECT sets (`MF`, `ANS85`; inferred from the books before and after it, [rhcdirb7, rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)) | ◐ ⁴ | ◐ ⁵ | ◐ ⁶ | – | ◐ pages of the Language References of Net Express 6.0, Server Express 6.0 and Studio Enterprise Edition 6.0: see [reference](../../../reference/README.md) |
| | Enterprise Developer 2.1, Visual COBOL and Enterprise Developer 2.2 (`MF:VC-2.1`, `MF:VC-2.2`, `MF:LEVEL-16`) | reserved words, directive defaults, DIALECT sets, manual ⁷, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References of Enterprise Developer 2.1 (in English, 426 pages, and in Japanese) and 2.2 (in Japanese), and the pages of filename mapping, COBDATA, COBCONFIG_ and SEARCHONCREATE ([execution.md](execution.md#environment-variables-of-files-for-micro-focus)): see [reference](../../../reference/README.md) |
| | 2.2 Update 1 (`MF:VC-2.2-U1`, `MF:LEVEL-17`) | manual ⁷, reserved words, directive defaults, DIALECT sets, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, the reserved words and `MFLEVEL` (in Japanese), and the pages of filename mapping, COBDATA, COBCONFIG_ and SEARCHONCREATE ([execution.md](execution.md#environment-variables-of-files-for-micro-focus)): see [reference](../../../reference/README.md) |
| | 2.2 Update 2 and 2.3 (`MF:VC-2.2-U2`, `MF:VC-2.3`) | manual ⁷, reserved words, directive defaults, DIALECT sets, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, the reserved words and `MFLEVEL` (in Japanese), and the pages of filename mapping, COBDATA, COBCONFIG_ and SEARCHONCREATE ([execution.md](execution.md#environment-variables-of-files-for-micro-focus)): see [reference](../../../reference/README.md) |
| | 2.3 Update 1 (`MF:VC-2.3-U1`) | manual ⁷, reserved words, directives, DIALECT sets, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference and the compiler directives (in Japanese, amc `ED23U1`, found through the index `manuals.asp`), with the pages of its Visual Studio book which differ, and the pages of filename mapping, COBDATA, COBCONFIG_ and SEARCHONCREATE ([execution.md](execution.md#environment-variables-of-files-for-micro-focus)): see [reference](../../../reference/README.md), [dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus) |
| | 2.3 Update 2 (`MF:VC-2.3-U2`, `MF:LEVEL-18`) | manual ⁷, reserved words, directives, DIALECT sets, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References and the compiler directives of Enterprise Developer and Visual COBOL (in Japanese, amc `ED23U2` and `VC23U2`, for Eclipse), with the pages of the Visual Studio 2015 books which differ, and the file handler configuration of Visual COBOL (`extfh.cfg` and its options, [execution.md](execution.md#the-file-handler-configuration-of-micro-focus)), and the pages of filename mapping, COBDATA, COBCONFIG_ and SEARCHONCREATE ([execution.md](execution.md#environment-variables-of-files-for-micro-focus)): see [reference](../../../reference/README.md), [dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus) |
| | 3.0 and 4.0 (`MF:VC-3.0`, `MF:VC-4.0`, `MF:LEVEL-19`) | manual ⁷, reserved words, DIALECT sets, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd), [`null` of `JSON GENERATE` at 3.0 where `SUPPRESS` leaves nothing](../../using/json-null.md#a-group-of-which-suppress-leaves-nothing-micro-focus) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ the Language References, in Japanese, and the environment variables and run-time configuration (COBCONFIG_ on Windows, [execution.md](execution.md#the-run-time-configuration-of-micro-focus)): see [reference](../../../reference/README.md) |
| | 5.0 (`MF:VC-5.0`, `MF:LEVEL-20`) | manual ⁷, reserved words, DIALECT sets, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ the Language References, in Japanese, and the environment variables and run-time configuration (COBCONFIG_ on Windows, [execution.md](execution.md#the-run-time-configuration-of-micro-focus)): see [reference](../../../reference/README.md) |
| | 6.0 and 7.0 (`MF:VC-6.0`, `MF:VC-7.0`, `MF:LEVEL-21`) | manual ⁷, reserved words, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ the Language References, in Japanese: see [reference](../../../reference/README.md) |
| | 8.0 (`MF:VC-8.0`) | manual ⁷, reserved words, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References, in Japanese, of [8.0](https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/): see [reference](../../../reference/README.md) |
| | 9.0 (`MF:VC-9.0`, `MF:LEVEL-22`) | manual ⁷, reserved words, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References, in Japanese: see [reference](../../../reference/README.md) |
| | 10.0 (`MF:VC-10.0`, `MF:LEVEL-23`) | manual ⁷, reserved words, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, in Japanese, pages of the English one (Qualification, Pointer Dereferencing, USAGE, OCCURS, and those on storage) and the reserved words in English: see [reference](../../../reference/README.md) |
| | 11.0 (`MF:VC-11.0`) | manual ⁷, reserved words, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, in Japanese, and the reserved words in English: see [reference](../../../reference/README.md) |
| | 12.0 (`MF:VC-12.0`, `MF:LEVEL-24`; `MF`) | manual ⁷, reserved words of 11.0, [dialects of the mainframe run](option-effects.md#dialects-of-the-mainframe-which-run), [`ACCEPT` from the file of `INDD`](option-effects.md#accept-from-the-file-of-indd), [`DISPLAY` to the file of `OUTDD`](option-effects.md#display-to-the-file-of-outdd) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, in English: see [reference](../../../reference/README.md); [Cumulative Changes 12.0](https://docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf) |
| ACUCOBOL-GT | 6 | manual, in part ³ | ◐ | ✘ | ✘ | – | ✘ |
| `ACU` | 8.1.3 | manual ⁸, its 275 [diagrams](../compatibility-notes/diagrams.md#acucobol-diagrams) | ◐ | ✘ | ✘ | – | ◐ [reference manual](http://web.archive.org/web/2022/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf), without its appendices |
| | 9.0 to 10.2.1 | release notes; as 8.1.3 ([notes](../compatibility-notes/diagrams.md#acucobol-diagrams)) | ◐ | ✘ | ✘ | – | ◐ release notes; what each version added: [dialect-versions.md](../dialect-versions.md); also those of 10.1.1 and 10.2.1, which change no syntax ([evidence.md](../../evidence/README.md#versions-and-iso-t0015)). The Reference Manuals of 9.2.5, 10.0, 10.0.1 and 10.2, with Appendices B (reserved words) and F (intrinsic functions); those of 10.x from help files cut at 5 MiB, whose Reference Manual pages are whole. Not yet compared with the 8.1.3 diagrams, so the syntax stays as 8.1.3. None of 9.0, 9.1, 9.2.0 to 9.2.4 and 10.1 ([evidence.md](../../evidence/README.md#browser-search-t0435)) |
| RM/COBOL, `RM` | 12 ⁹ | manual ⁸ | ✔ | ✔ | ◐ ⁹ | – | ✔ [12](http://web.archive.org/web/20260927113603/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf) |
| **Fujitsu** | | | | | | | |
| NetCOBOL | 10.2 (`FUJITSU:10.2`) | manual ⁹ | ✔ | ✔ | ✔ | – | ✔ [language reference](https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf) |
| `FUJITSU`, `FUJITSU64` | 10.4, 11.0, 11.1, 12 (`FUJITSU:10.4` ...) | reserved words, release notes, syntax diagrams of 11.0, 11.1 and 12.2 | ✔ | ◐ | ◐ | – | ✔ [11.0](https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf), [11.1](https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf), [12.2](https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf), [12.2 COBOL文法書](https://resources.global.fujitsu/software/manual/b1wd-3442/06z000/b1wd-3442-06z0.pdf) (B1WD-3442-06Z0, in Japanese); ✘ 10.4 |
| | 13 (`FUJITSU:13`) | user's guide ⁹ | ◐ | ◐ | ◐ | – | ◐ [user's guide](https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf) and [release information](https://resources.global.fujitsu/software/manual/b1wd-3695/01z000/b1wd-3695-01z0.pdf) (B1WD-3695-01Z0), which lists what V13 added; not the COBOL文法書 of V13, which is read only in the product ([evidence.md](../../evidence/README.md#browser-search-t0435)); the [V13.0.0 Linux(64) software description](https://resources.global.fujitsu/software/manual/j2ul-s566/01z000/j2ul-s566-01z0.pdf) (J2UL-S566-01Z0), 3.1, puts it (cobrxl.pdf) on the product CD-ROM ([evidence.md](../../evidence/README.md#netcobol-acu-hitachi-t0009)) |
| NetCOBOL for .NET | | single clauses | ✘ | ✘ | ✘ | – | ✘ |
| **Hitachi** | | | | | | | |
| COBOL2002, `HITACHI`, `HITACHI64` | not noted ⁹ | manual, syntax diagrams of 拡張仕様編 04-70 | ✔ | ✘ | ✔ | – | ◐ extensions only: [04-70](https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF), [01-02 to 03-05](https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF); their change histories in Japanese ([evidence.md](../../evidence/README.md#versions-and-iso-t0015)); programs execute for the values given, files not yet |
| **HP** | | | | | | | |
| NonStop COBOL | TNS/E | manual | ✔ | ✔ | ✘ | ✘ | ✔ [manual](https://support.hpe.com/hpesc/public/api/document/a00022741en_us) |
| `TANDEM` | TNS, TNS/X | nothing | ◐ | ◐ | ✘ | ✘ | ✔ TNS/X: the same; ✘ TNS |
| **Open source** | | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1, GnuCOBOL 2.0 | manual, in part | ◐ | ◐ | ◐ | ✘ | ◐ [1.1](https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf), [grammar of an early 2.0](https://gnucobol.sourceforge.io/guides/grammar.pdf) |
| `GC` | 3.2 | manual and compiler | ✔ | ✔ | ✔ | ✔ ¹⁰ | ✔ [manual](https://gnucobol.sourceforge.io/), of 3.2-dev |
| | others | nothing | ◐ | ◐ | ◐ | ✘ | ✘ |
| **Standard** | | | | | | | |
| ISO COBOL | 1968, 1974 | nothing | ✘ | ✘ | – | – | ✘ |
| `ISO` | 1985 (`ISO:1985`) ¹¹ | NIST test suite, draft of 2014 | ✔ | ◐ ¹² | ◐ ¹¹ | ◐ ¹³ | ✔ [as FIPS 21-2](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf); the intrinsic functions [as FIPS 21-3](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-3.pdf) |
| | 2002 (`ISO:2002`) | draft of 2014 | ✔ | ✔ | – | ◐ ¹³ | ◐ [draft of 2001](http://web.archive.org/web/2002/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf) |
| | 2014 (`ISO:2014`) | draft | ✔ | ✔ | – | ◐ ¹³ | ◐ [draft of 2009](http://web.archive.org/web/20110721193009/http://www.cobolstandard.info/j4/files/std.zip); [FCD of 2010](https://www.open-std.org/jtc1/sc22/open/ISO-IECJTC1-SC22_N4561_ISO_IEC_FCD_1989__Information_technol.pdf), with the same reserved words and functions |
| | 2023 (`ISO:2023`) | published lists of changes | ◐ | ✘ | – | ✘ | ◐ [sample](https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf), contents only; [new features](https://www.cobol.gr.jp/next_standard/standard006/) without functions and directives ([evidence.md](../../evidence/README.md#versions-and-iso-t0015)) |

`IBM` and the like is what `--dialect` takes.

Manuals used only as supporting evidence, not as versions of a dialect: IBM COBOL for Linux on x86 1.2, Language Reference SC28-3117-01 and Programming Guide SC28-3118-01 (in [reference](../../../reference/README.md)). Its glossary makes a column a byte position (p. 648) and it compiles UTF-8 sources (pp. 201 and 205), which backs the byte columns of a UTF-8 source ([input.md](../../using/input/README.md#the-encoding-of-the-source)). It is not the `IBM` dialect, which is Enterprise COBOL for z/OS.

¹ From the language references and the migration guide, with what updates (PTFs)
added to each version. What came with an update is taken to be there from the start.

² The levels of the directive `MFLEVEL` (`LANGLEVEL` since 11.0; HRCDRHCDIR4E). Each product with a table of
reserved words of its own is a version (`MF:NE-4.0`); a level stands for its latest product (`MF:LEVEL-12` is
`MF:NE-5.1`) or the nearest one. List: [dialect-versions.md](../dialect-versions.md); details:
[compatibility-notes.md](../compatibility-notes/README.md#note-2).

³ The rest is common knowledge, so there are fewer warnings than there should be.

The transcribed syntax diagrams of each dialect, by part of its manual, with the page, the versions, the specification and what strict mode checks of each: [syntax-diagrams.md](../syntax-diagrams.md).

For Micro Focus, the grammar follows the Language References here: for 3.0 to 11.0 every diagram is compared
with the grammar and transcribed into specs which the test `diagrams_of_micro_focus` checks. Before 3.0 the
diagrams are images: those of 2.1 to 2.3 Update 2 are in the same specs, read
one by one (note 7); the versions before 2.1 stay "in part". Which books are here or missing, and what each diagram changed:
[compatibility-notes.md](../compatibility-notes/diagrams.md#micro-focus-diagrams).

The Japanese books of 2.1 to 11.0 come from the index `manuals.asp` of amc, and Cobaltite cites their Eclipse books ([dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus)).

- The Visual Studio books list the same pages; the pages whose text differs, mostly .NET (ILGEN) where Eclipse says JVM, are in `reference/` for the newest IDE of each edition.
- The directives of 2.1 to 2.3 Update 2 follow their own pages where they differ in `DBSPACE"MIXED"`, `NATIONAL`, `COMMAND-LINE-LINKAGE`, `EBC-COL-SEQ`, `cobol.dir`, the defaults of `DBCS`, `PRESERVECASE`, `FASTINIT` and `SOURCE-ENCODING`, the `$SET` of `ARITHMETIC` (not allowed in 2.2 and 2.2 Update 1, nor up to level 15: [table](options.md)) and of `DBSPACE` (in a program from its line on) and the reason which refuses `CHECKREFMOD`. Values which came after 2.3 (of `SIGN`, `RECMODE`, `COMP`, `SOURCETABSTOP`, `DIALECT`, `CHECKDIV` and `PRINT-EXT`, and the parameter `ROCKET` of 11.0) are refused before their product; what `DIALECT` sets and the names `COB370` of `DIALECT`, `RECMODE` and `PERFORM-TYPE` follow the pages of each product from 2.1 to 5.0 ([list](../../evidence/micro-focus.md#mf-amc-ja-editions)). `COMP5-BYTE-ORDER` is taken in 2.1 to 2.2 Update 2 only (HRCDRHCDIRCD); before level 16 `DIALECT"MF"` and `DIALECT"ANS85"` set the lists of the online help of each product (Server Express 4.0 to 5.1, Net Express 5.0 and 5.1, REUZE Developer 6.0d for levels 12 to 15), are refused at level 11 for what the table of cyadir sets, and up to level 10, which has no `DIALECT` ([dialect-versions.md](../dialect-versions.md)). `FILETYPE"21"` is taken from 2.2 Update 2 on, the first product whose page has it (HRCDRHCDIR37; before, 12 to 255 are reserved), and with it only an indexed file or a `FILE STATUS` is refused ([execution.md](execution.md#the-file-handler-configuration-of-micro-focus)). `DIALECT"RM"` is refused before 2.3 Update 1, where it came (GUID-FFB75D4D), and so in Server Express and Net Express; from 2.3 Update 1 on it sets the list of its page of each version (26 directives in 2.3 Update 1 and 2, 27 from 3.0 on): in 2.3 Update 1 `COMP"UNPACKED"` of it is refused, and from 2.3 Update 2 on a program with the dialect is refused before it runs, as what else it changes is not all done here (sjz1742952238557, [option-effects.md](option-effects.md)). `COMP"UNPACKED"`, a value of `COMP` from 2.3 Update 2 on, gives `COMP` items the bytes of RM/COBOL 12, a digit a byte and a sign byte of 0Dh or 0Ch ([options.md](options.md)). `ASSIGN-PRINTER` with its empty value (`()` in every version, `""` from 2.3 Update 1 on) names the file of `ASSIGN TO PRINTER` after its `SELECT`, with the extension of `PRINT-EXT` ([option-effects.md](option-effects.md)); at the default, a clause without a name writes the file `LPT1` on UNIX, mapped by `dd_LPT1`, and is refused on Windows, where it is the device `LST:`.
- With `FILETYPE"21"` the statuses of all files are those of RM/COBOL, 93, 98 and 99 among them, from Enterprise Developer 2.3 on (BKCGCGRMSCS003); 9/007, 9/009, 9/018, 9/021, 9/029, 9/041, 9/042 and 9/129 are the point `UFI061`. `INTEROP=RM` of `extfh.cfg` runs with record sequential files of one record length and is refused for the others (GUID-D5474B13). See [files for RM/COBOL](../../using/rm-files.md).
- `PERFORM-TYPE"OSVS"` and those like it: the ends of a section and of its last paragraph are separate places from Server Express 4.0 SP2 on, 2.1 to 11.0 included, and the same place in the releases before (HRCDRHCDIR53, cyadir; [effects](option-effects.md), [evidence](../../evidence/micro-focus.md#mf-perform-type-section-ends)). `run` and `compile` do both; Java refuses these types.
- `DBSPACE` starts by the product: `NODBSPACE` up to level 8, `DBSPACE` from level 9 on, and `MF"n"` changes it from level 10 on only ([DBSPACE by product](option-effects.md#dbspace-by-product)).
- `LEVEL78-PREC` is taken from 11.0 on, the version which brought it (chq1747658133654): the operators of a level 78 then have the order of arithmetic expressions, and go from left to right without it ([options.md](options.md#level78-prec)). `**`, `B-AND`, `B-OR` and `B-XOR` in a level 78 are worked out from 11.0 on too.
- A constant of level 78 or of `$SET CONSTANT` can be wherever a literal is in the `VALUE` of a condition-name (level 88): alone, in a list, at each end of `THRU` and after `FALSE`; `ALL` with a constant of a text is `ALL` with its literal (HRLHLHCLANU014F005; cobc 3.2 has the same, measured). `run`, compiled programs, Java, `check`, `lint` and the graph take it as the literal.
- `B-AND`, `B-OR`, `B-XOR`, `B-EXOR` and `B-NOT` in arithmetic expressions, those in subscripts included, are executed, by `run`, compiled and in Java, with `COMP-5` and `COMP-X` items of up to 8 bytes without a sign and numeric literals (HRLHLPDF603S002). They came with Server Express 4.0 SP2 and Net Express 5.0; strict mode reports them before. What is refused: [guide](../../using/bitwise.md).
- `COPYDIR` and `NOCOPYDIR` are taken from 11.0 on, the version which brought them (nge1742953117033): folders looked in for copybooks before those of COPYPATH. A `COPY` is refused where the folder of the program or a copybook path has another file of the name, as no page tells which comes first ([sources.md](sources.md#cobcpy-and-copypath)).
- `ODOSLIDE` with boolean data items and a variable-length table in one record is refused where the pages do not allow it, the table after the item from 5.0 on only (GUID-653C3E8B, HRCDRHCDIR4N; [effects](option-effects.md)).
- Values of directives follow the product: `SSRANGE"2"` and `"3"` from 3.0 on, `COMP-6"3"` from 2.2 Update 2 on (HRCDRHCDIR6Q, HRCDRHCDIR21, GUID-338E190E). A project for an earlier product which gives `SSRANGE"3"` is refused, with the page; the other two are the points `UDI073` and `UDI074` there, refused by default and taken with `unguaranteed` ([list](../dialect-versions.md)).
- `HOST-NUMMOVE` and `HOST-NUMCOMPARE` with `"1"` and `"2"`, the values up to level 11 (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1), are taken in every version as the form without a value ([option-effects.md](option-effects.md)).
- `DIALECT"ANS85"` is taken in every version from level 12 on; the `COMS85` which it sets up to 4.0 (HRCDRHCDIRB0) changes nothing from level 13 on, where a program with the communication module is refused ([communication.md](../../execution/communication.md)).
- `COBFSTATCONV` (HRCDRHCDIR1W) is taken in every version; as the module which converts the file statuses is not called, a run is refused where the environment variable `COBFSTATCONV` or `CONVERTSTATUS` of the file handler names one ([option-effects.md](option-effects.md#cobfstatconv)).
- `NATIVE"EBCDIC"` (HRCDRHCDIR4I) is taken in every version: without `CHARSET"EBCDIC"` ASCII data are compared and sorted in the order of EBCDIC (HRLHLHACHA01). ◐ as an alphabet other than `STANDARD-1`, `STANDARD-2` and `ASCII`, `CLASS` with `THRU` or a number and `SYMBOLIC CHARACTERS` without `IN` are not done with it yet, and `UDI084` refuses the order of `[`, `]`, `^`, `|` and bytes above `X"7F"` where it decides; `unguaranteed` takes that of code page 37 ([guide](../../using/directives.md#the-order-of-characters-with-nativeebcdic)).
- `HOSTFD` (HRCDRHCDIR8S) is taken in every version: the record area of a file is there only while the file is open, not for EXTERNAL and SORT files nor for files of `SAME RECORD AREA`. An item of it used while the file is not open is refused by default (`UFI039`), and so are bytes of it which nothing has filled since `OPEN` (`UFI040`) or which are after a shorter record that `READ` gave (`UFI041`); `unguaranteed` uses the area as without `HOSTFD`. See [Option effects](option-effects.md#hostfd) and [record areas of files while open](../../using/input/README.md#record-areas-of-files-while-open-micro-focus).
- Names of files which start a process on UNIX (`>`, `<`, `|`; BKFHFHNAMES012) are executed from Net Express 3.0 and Server Express 1.0 on, 2.3 Update 2 and 11.0 included; for 12.0 this is inferred. They are refused in COBOL 3.2, Object COBOL 4.1 and the levels up to 10. `ASSIGN TO PRINTER-1` without a name is the file `LPT2` on UNIX in every version. `ASSIGN-PRINTER"filename"` names the file of `ASSIGN TO PRINTER` in every version (HRCDRHCDIR1E, cyadir). See [Pipes of Micro Focus](execution.md#pipes-of-micro-focus).
- What is longer than a record of the files of `INDD` and `OUTDD` is dropped in Object COBOL 4.1 (cyadir, `SYSIN`), the first release with the two directives. From Net Express 3.0 and Server Express 2.0 on `DISPLAY` goes on in the next line (HRLHLHPDF80D), and a longer line stops the `ACCEPT`. See [ACCEPT from the file of INDD](option-effects.md#accept-from-the-file-of-indd) and [DISPLAY to the file of OUTDD](option-effects.md#display-to-the-file-of-outdd).
- Two files of a run unit which are open at once on one path get the status 9/065, unless both are open `INPUT`, from Net Express 3.0 and Server Express 1.0 on (HRLHLHCPRO01U019, BKFHFHSHAFS012). In COBOL 3.2, Object COBOL 4.1 and the levels up to 10 this is refused at the `OPEN` (`UFI024`). With `AUTOLOCK`, `FILESHARE`, `MS`, `RM`, `LOCK MODE` or `SHARING` both can have the path open, from Server Express 5.0 and level 13 on with locks for the records and the status 9/068 (HRFLRHEXFH1W, BKFHFHSHAFS012); so can two processes of OpenTP1 in `cobaltite run`, each a run unit of its own (PCBL0114). Sequential files need no locks with `EXTEND`, and line sequential ones never (HRLHLHPDF611). It is refused at the `OPEN` for two files which describe the records in different ways, by two hard links to one file, for an indexed file which something else changed on the disk meanwhile, and in earlier versions. See [Locks for records of Micro Focus](execution.md#locks-for-records-of-micro-focus). `REWRITE` or `DELETE` with sequential access of a record which the other file deleted is refused by default (`UFI028`, `UFI030`). See [Two files of Micro Focus open on one path](execution.md#two-files-of-micro-focus-open-on-one-path).
- `LOCK MODE`, `SHARING`, `OPEN ... WITH LOCK`, the phrases for locks of `READ`, `COMMIT` and `ROLLBACK` are executed (HRLHLHPDF209, HRLHLHPDFA07, HRLHLHPDFB03), in every version but for `SHARING WITH READ ONLY` of the `SELECT`, which 4.0 and later do not have. A file with `LOCK MODE IS EXCLUSIVE`, or with `LOCKING IS EXCLUSIVE` or `NO LOCKING` of `MS` (HRLHLHDMSO01U913, HRLHLHDMSO01U914, HRLHLHPDF61F), is open once also for `INPUT`, but for line sequential files; a second `OPEN` which needs locks for the records is as in the point above. A `READ` which would wait for a record of the same run, `WITH WAIT` or with `RETRYLOCK`, is refused there. `RETRY`, and phrases which the file cannot have (`COBCH0350` to `COBCH0352`), are refused before the run. See [LOCK MODE and SHARING of Micro Focus](execution.md#lock-mode-and-sharing-of-micro-focus).
- `ASSIGN TO` a word which the program does not declare, without `ASSIGN"EXTERNAL"`, is a data item which the program sets, in every version (HRLHLHPDF209, BKFHFHNAMES005). If nothing else in the program has the word, 2.3 Update 1, 2.3 Update 2 and 6.0 open the file of that name (HRCDRHCDIR1D of these), of which `check` and `lint` warn (`PRT004`), and the other versions refuse it by default (`UFI027`). At Micro Focus 9.0 the message of `UFI027` cites the 9.0 pages, says that the compiler makes an item of `PIC X(255)` which the program must set before `OPEN`, and names the three ways out. The levels before 10 refuse such an item by default, as its size is not told (`UFI032`). See [execution.md](execution.md).
- `READ PREVIOUS` is executed for relative and indexed files in every version (HRLHLHPDFB03; [READ PREVIOUS of Micro Focus](execution.md#read-previous-of-micro-focus)). A `READ NEXT` after it found no record before the first one is refused by default (`UFI038`).
- Two runs at the same time which open one file, relative, indexed or sequential: the second `OPEN` has the status 9/065, unless both are `INPUT`, in every version (HRLHLHCPRO01U019, BKFHFHSHAFS012). Where `AUTOLOCK`, `FILESHARE`, `MS`, `RM`, `LOCK MODE` or `SHARING` lets both have it open, several runs can extend one sequential file (HRLHLHPDF611) or have a record sequential, relative or indexed one open `I-O`, with locks for its records and the status 9/068 (BKFHFHSHAFS012), or a `READ` which waits (HRLHLHPDFB03); changes of relative and indexed files are kept in `<name>.cobaltite-records` and the last run which can write puts them into the data file at `CLOSE`. Where no lock can be had, the run goes on, with a warning if it writes. See [Two runs of Micro Focus with one relative or indexed file](execution.md#two-runs-of-micro-focus-with-one-relative-or-indexed-file).
- GnuCOBOL, IBM and ISO 1985, every version: a relative or indexed file which one run writes is opened by no other run, and only `INPUT` goes beside `INPUT`. The `OPEN` has 61 (GnuCOBOL, as cobc 3.2 for relative files) or 93 (IBM, Enterprise COBOL 6.5 Language Reference, p. 312), and with ISO 1985 the run stops. ◐ Sequential files of GnuCOBOL take no lock: not yet. See [the guide](../../using/other-results.md#a-relative-or-indexed-file-which-another-run-has-open).
- IBM and ISO 1985, every version: two `SELECT`s of one run which have one indexed file open share its records, so no change is lost (SC23-6855-02, p. 194; X3.23-1985, IX-33); with other keys the second `OPEN` has 39 while one of the two can write, and with another record length always, of a relative file too, unless it is `OUTPUT` beside `INPUT`. With GnuCOBOL another record length stops the run. Two hard links are one file too, but on drives which do not tell which file a name leads to, and on Windows, where `CLOSE` gives the name a new file and the other link keeps the old records. With GnuCOBOL the `CLOSE` which comes last wins, as with cobc 3.2. See [the guide](../../using/other-results.md#two-selects-on-one-indexed-file).
- An indexed file which a Micro Focus program makes records its keys, and a program with other keys gets 39 (HRLHLHPDF209, HRLHLPDF613U907), in `run`, compiled programs and Java, in every version. A file without that record gives 39 only where its records contradict the keys, else 00: [indexed files and their keys](../../using/indexed-files.md). See `KEYCHECK` in [options.md](options.md).
- `SUPPRESS` of `ALTERNATE RECORD KEY` is executed in every version, in `run`, compiled programs and Java (fhmisc, HRLHLHPDF209), also for records of variable length, for which COBOL/2 1.2 brought it (changes.1 of COBOL 3.2): a record whose key has only the suppressed character is not in the index of the key, and `WRITE` of a second one gives 00. A value of different characters is refused (`UFI057`), and a key without `DUPLICATES` too (`UFI058`): [suppressed values of alternate keys](../../using/sparse-keys.md).
- `OPEN INPUT REVERSED`, `DELETE FILE`, `START WITH SIZE`, split keys, `ASSIGN TO LINE ADVANCING FILE` and `ASSIGN TO DISK` are executed in `run`, compiled programs and Java (HRLHLHPDFA07, HRLHLHPDF80C, HRLHLHPDFC05, HRLHLHPDF209). `REVERSED` is for record sequential files with records of fixed length, `SIZE` for indexed files. `WRITE` of the relative record 0 gives 9/129. What the pages leave open is refused, by default or at every level (`UFI064` to `UFI067`, `UFI069`): [files](../../using/files.md#file-statements-which-end-the-run).
- `IDXFORMAT` and `KEYCHECK` of the file handler configuration file count against the directives by release: the file wins in Server Express and Net Express. For `IDXFORMAT` the directive wins in Enterprise Developer and Visual COBOL, and COBOL 3.2 and earlier and the levels 13 to 15 are not settled (`UFI050`); for `KEYCHECK` no other release is (`UFI051`). In `run`, compiled programs and Java. See [execution.md](execution.md#directives-and-the-file-handler-configuration-file).
- A directive in `$SET` stands where its page has it. Where the page has `$SET: Any`, it may be anywhere, such as `REMAINDER`, `RETRYLOCK` and `SWITCH-TYPE` between two statements (HRCDRHCDIR96, HRCDRHCDIR5P, HRCDRHCDIR6V); in Server Express `REMAINDER` only stands before the first line of code (cyadir). `JVMCLASSPATH` is not in `$SET` at 2.3 to 2.3 Update 2, is treated so before 11.0 and stands first from 11.0 on (GUID-1DEEB8CC); `NLS-CURRENCY-LENGTH` stands first from 2.3 on, and its value forms change nothing and are refused behind the first line (GUID-6508FD4C). Plain `LIST`, `NOLIST`, `PRINT` and `NOPRINT` may stand anywhere; `LIST"filename"`, `LIST()`, `PRINT"filename"` and `PRINT()` may not be in `$SET`, and are taken with `PRT003` (HRCDRHCDIR43, HRCDRHCDIR57). Not yet: statements which use switches on both sides of a `SWITCH-TYPE` with another value. One which has to stand first is refused later, also where it changes nothing; one which cannot be in `$SET` is taken where it changes nothing, with the remark of `check` and the warning `PRT003` of `lint` ([guide](../../using/directives.md#directives-in-the-middle-of-a-program)).
- A full disk has the file status 9/007, at each statement which writes and at `CLOSE`: COBOL for UNIX (MPE/iX), Object COBOL 4.1, Net Express 3.0 and 3.1, Server Express 1.0, 2.0 and 4.0 SP2, Visual COBOL 2.3 Update 2 to 12.0 (system-reference-2-62, fhstat, fhfsta, BKFHFHFSTAS008, hfq1742952287070). The pages here of the other versions do not name it ([which](../../evidence/micro-focus.md#mf-full-disk)), and it is taken over for them. With the directive `WRITETHROUGH` (HRCDRHCDIR7D) or `WRITETHRU=ON` of the file handler (HRFLRHEXFH26) the `WRITE`, `REWRITE` or `DELETE` itself has it: see [the status of a full disk](execution.md#the-status-of-a-full-disk).
- `OPEN OUTPUT` of a folder has 9/021, and `OPEN OUTPUT` in a folder which is not there 9/009, in every version; the pages kept are of Server Express 2.0 and 4.0 SP2 (emrunt), and it is taken over for the others. See [OPEN OUTPUT and folders](execution.md#open-output-and-folders).
- `WRITE BEFORE ADVANCING` for a line sequential file is executed from Object COBOL 4.1 on (HRLHLHPDFC0E), with 1 line, and on UNIX with more; `AFTER`, `PAGE`, 0 lines and on Windows 2 and more are refused by default (`UFI042`). In COBOL 3.2 and earlier such a file must not have the phrase (file.1), and each `ADVANCING` is refused. See [LINE SEQUENTIAL files of Micro Focus](execution.md#line-sequential-files-of-micro-focus).
- `WRITE` without `ADVANCING` beside one with it, in a record sequential file on disk with fixed format, writes the record area alone (HRLHLHPDFC0E; system-reference-2-54 of COBOL for UNIX 5.0). In variable format, on a device and with EBCDIC data it is as `AFTER ADVANCING 1 LINE`, as for a printer, since no page tells it. See [files](../../using/files.md#a-report-which-has-write-with-and-without-advancing).
- `USE` for `INPUT`, `OUTPUT`, `I-O` or `EXTEND` is executed in every version, by X3.23-1985 (VII-51, X-34), as the page of `USE` (HRLHLHPDFC0C) does not tell the files. `SORT` and `MERGE` execute the procedures for the files of `USING` and `GIVING` in every version (HRLHLHPDFC04, HRLHLHPDFA01); what the pages do not tell is refused by default (`UFI043`, `UFI044`, `UFI060`). See [Micro Focus files](../../using/files.md).
- Statuses of files in every version: 37 for `OPEN I-O` or `EXTEND` of a file which may only be read (HRLHLPDF613U907), 9/009 for an `OPEN` which makes a file in a folder which is not there (HRERRHRERR0B), 9/018 for a part record at the end of a file with records of one length and 46 for the `READ` after it (HRLHLPDF613U908). Refused by default: `REWRITE` of a line by a shorter one (`UFI009`) and an `OPEN` which does not make the file in a folder which is not there (`UFI055`). See [file statuses](../../using/file-statuses.md).
- With `NCHAR`, a quoted literal of DBCS characters only is an NCHAR literal up to level 15 and alphanumeric from 2.1, a defect of the old products fixed in Visual COBOL (AMC white paper "Visual COBOL アプリケーション互換性ガイド", 6.1 item 2; [national-dbcs.md](national-dbcs.md)). `FUNCTION LENGTH` of it gives its bytes from 2.1; up to 15 with `NCHAR` it is the point `UNC020`, refused by default, as `LENGTH` of every DBCS and NCHAR literal, while `LENGTH` of DBCS and NCHAR items counts characters ([evidence](../../evidence/README.md#length-nchar-t0443)). Tested: `nchar2_quoted_dbcs_literal_white_paper_6_1_2`, `nchar2_quoted_dbcs_literal_length_white_paper_6_1_2`, `nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`, `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`, `nchar_item_length_characters_lhedbc01_white_paper_074`, `length_dbcs_refused_mf32_language_reference_48`.
- The call convention 1024 (`DEFAULTCALLS"1024"`, `CALL-CONVENTION 1024`), by which the item of `RETURNING` is the first parameter, is executed and compiled from 2.1 (level 16) on (HHMXCHMIXL19, HRCDRHCDIR2M). In the versions before it is refused, as bit 10 is reserved in the pages found; for Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1 that is inferred. A nonnumeric item of `RETURNING` in a header needs a prototype in the source with 1024 (sjz1742952238557). Java refuses it in every version. See [The call convention 1024](execution.md#the-call-convention-1024).
- `>>IF` and `>>EVALUATE` are in the books of levels 11 and 12 up to Server Express 4.0 SP2, and again from 5.0 (level 20) on: strict mode reports them at the other levels before 20 and for `MF:NE-5.0` and `MF:SX-5.0`, and `>>DEFINE` at every level before 20. See [the syntax by the release which brought it](../compatibility-notes/diagrams.md#syntax-by-the-release-which-brought-it).
- A run-time error ends the run with the exit status 255, on Windows 32 (emrunt, 4.2.6, Server Express 2.0), in `run`, compiled programs and Java; what Cobaltite does not do ends with 3 ([guide](../../using/status.md#a-run-time-error-ends-with-255)).
- `__unix` and `__windows` are constants from 9.0 on (HRLHLHCOMP0N; F_OHIvRdNqw_07PRG8U6Yw of 11.0). Without a platform a condition of `$IF`, `>>IF` or `>>EVALUATE` with them is worked out for both, and refused where they differ; before 9.0 they are names which nothing defines. See [conditions](../../using/directives.md#conditions-of-if-and-if).
- Call prototypes (`PROGRAM-ID. X IS EXTERNAL.`, HRLHLHPDFX02), which the books have from COBOL 3.2 (level 10) on, are followed: they are not executed, and a `CALL` with a literal is checked against them and takes from them what it does not say (HRLHLHDPF602, HRLHLHPDF804). A `CALL` with a literal is checked against a program prototype (`IS PROTOTYPE`) too, but takes nothing from it (`UCA037`). The books have program prototypes from level 12 (Net Express 4.0, Server Express 4.0 SP1) on; below it they are read all the same, and only `--strict` refuses them. `CALL ... AS` with them or with `NESTED` is taken from level 12 on; the external repository is not read (HRLHLHPDF206). Of `PROTOTYPE`, `REQUIRED`, `OPTIONAL` and the severity are taken from 6.0 (level 21) on (HRCDRHCDIR7K). See [Call prototypes of Micro Focus](execution.md#call-prototypes-of-micro-focus).
- Functions of the user (`FUNCTION-ID`, HRLHLHPDFX08), which the books have from Net Express 3.1 and Server Express 2.0 on, are executed and compiled where the definition stands in the same source in front of the program (HRLHLHPDF206). `REPOSITORY` has to name them (HRLHLHCLANU013), but for a reference with the word `FUNCTION` in `DIALECT"ENTCOBOL"`, from 9.0 on. What is not taken yet is refused before the run, or at the point where the pages of `EVALUATE` differ ([list](../../using/functions.md#what-is-not-there-yet)); Java refuses the source. Tests: `user_function_cases.rs`.
- The item after `RETURNING` or `GIVING` of a `CALL` with the standard convention need not be a number in any version (HRLHLHPDF804), in `run`, compiled programs and, but for some kinds of items, Java. It can be a part of an item, as `T(2:4)` or `T(J:N)`, also after `RETURNING` of `INVOKE` (HRLHLHCLANU045F005). One of more bytes than the system area has is refused (`UCA022`), and any item where the `CALL` is of a routine of the run-time system, as DL/I or SQLLIB, which gives no value back (`UCA040`). The item of `RETURNING` in the header is the storage of that item, for numbers and `INVOKE` too (HRLHLHDPF602, HRLHLHPDF307), also in the header of a contained program (HRLHLHPDF403). See [BY VALUE and RETURNING](execution.md#by-value-and-returning).
- `EXHIBIT` and `EXHIBIT NAMED` (HRLHLHPDF906) are executed in every version, in `run`, compiled programs and Java: a line as of `DISPLAY`, with the names in upper case and all their groups. `EXHIBIT CHANGED` and `CHANGED NAMED` are executed in `run` and compiled programs, not yet in Java. The name of an item whose groups the statement leaves out is a point (`URR065`), as are that of a subscripted item or a part of one (`URR066`) and `CHANGED` after a `CANCEL` (`URR067`).
- `ASSIGN TO DISK FROM` an item (HRLHLHPDF209) and a currency string which is not in ASCII (HRLHLHPDF205) are executed in `run`, compiled programs and Java: see [option effects](option-effects.md) and [national and DBCS](national-dbcs.md).
- A parameter after `USING` of the header can be a level 01 or 77 of the `WORKING-STORAGE` or `FILE SECTION`, from Object COBOL 4.1 on (HRLHLHDPF602): it gets the contents of the argument before the first statement, and nothing goes back. In an initial program the `WORKING-STORAGE` keeps its first values. `run`, compiled programs and Java have it. Refused: one of `LOCAL-STORAGE`, which is not permitted (HRLHLHPDF306), one below level 01, and, not yet, one with `STICKY-LINKAGE"2"` or in a program for CICS.
- A program whose `PROGRAM-ID` has `AS "literal"` is found by the literal, its name for the operating environment (HRLHLHPDFX02), and not by the program-name: by `CALL`, `CANCEL` and `SET ... TO ENTRY`, in `run`, compiled programs and Java, and in the graph. Refused: `AS` in a program within another one (HRLHLHPDFX02), and a literal which `MAPNAME` would change, as its page does not tell of it (HRCDRHCDIR8X). A `CALL`, `CANCEL` or `SET ... TO ENTRY` with a literal which is the program-name of one program and the `AS` name of another is refused before the run; with the name in an item the run stops there. Two programs with the same program-name, which HRLHLHCLANU008 does not allow, nor HRLHLHPDFX02 for contained ones, and two copies with the same `AS` stop the run only at a statement which names them, in Java too, and `check --for run,compile` warns of it. What changes for existing sources: [the user guide](../../using/program-names.md). For GnuCOBOL (cobc 3.2) the case of the literal counts, and a contained program can have `AS`.
- A program is also found by the name of its source file, in `CALL` and `CANCEL`, if nothing else has that name (`prcall` of Server Express 2.0; HRLHLHPDF804), in `run`, compiled programs, Java, `check`, `lint` and the graph ([guide](../../using/program-names.md#a-program-called-by-the-name-of-its-file)). Of several programs with one `PROGRAM-ID`, `CALL`, `CANCEL` and `CHAIN` take the one in the file of that name (`prcall` 2.1.1.1; [guide](../../using/program-names.md#a-copy-of-a-program)); a copy which is there already stops the run. Refused: a second name for the same program in one run (`UCA083`). ◐ Not yet: `CHAIN` by the name of a file, a folder or an extension in the name, and the name of a file in `find`, `export` and the language server.
- `CASE` and `FOLD-CALL-NAME` (HRCDRHCDIR1R, HRCDRHCDIR3F) are executed in every version, in `run`, compiled programs and Java, alone and together:
  - With `CASE` the letters count for separate programs, `ENTRY` and prototypes, and never for contained programs (HRLHLHPDFX02 of Enterprise Developer 2.1).
  - With `CASE` a `PROGRAM-ID` without quotation marks is as it is written (HRCDRHCDIR1R): a `CALL`, `CANCEL`, `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` of other letters finds no program. A capital letter in `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"` stops the run (`UCA082`, [what to do](../../using/program-names.md#small-letters-with-case)).
  - The default is `NOCASE` on Windows and up to level 15, and `CASE` on UNIX from level 16 and with `MF` alone ([what changes](../../using/program-names.md#the-default-on-unix)); levels 13 and 15 have no page of `CASE` and stay `NOCASE`. Until a rule file names `platform = "unix"` a run uses `NOCASE`. `check`, `lint`, the graph and the diagnostics of the language server join a `CALL` [by the letters of the names](../../using/program-names.md#arguments-with-case). A name in an item counts by its letters too. Not yet, as these take any letters: the rules `SCP003` and `SCP004` of `lint`, `find`, `export` and the search of the language server. `$SET CASE` inside a program is accepted where `CASE` is the default; `$SET NOCASE` inside is refused there. Where the page gives no value or the platform is not known, [the run says so](../../execution/semantic-rules.md#assumed-rules-of-micro-focus).
- The name of a `COMMON` program is not seen in the program itself nor in those within it, unless it is recursive (HRLHLHCLANU008): a `CALL` or `CANCEL` there is of a separate program of that name. A recursive program within another one can call itself without `COMMON`. GnuCOBOL (cobc 3.2) finds the program there in any case. The graph of `analyze` joins a `CALL` by the same scope.
- `CALL ... USING ADDRESS OF` an item which is not a record of the linkage section passes a copy of its address, as `BY CONTENT` does (HRLHLHPDF804): the called program reaches the item, but cannot change its address. In `run` and compiled programs.
- `OMITTED` after `BY VALUE` is 0 `BY VALUE`, of the size of the system area, and what follows it stays `BY VALUE`; a parameter `BY REFERENCE` gets a null address (HRLHLHPDF804). In `run` and compiled programs; Java refuses `OMITTED`.
- `MOVE` of a pointer, of `ADDRESS OF` an item or of `NULL` to pointers and to `ADDRESS OF` does what `SET` does: Micro Focus from Visual COBOL and Enterprise Developer 2.1, level 16 (HRLHLHPDFA02 of Enterprise Developer 2.1), refused below; `AS` with a `TYPEDEF` in it from 10.0 (orn0QZ4XgkL2ETAB_kfGIw). GnuCOBOL has it but not to `ADDRESS OF`; IBM has `SET` alone.
- `SET ... TO ENTRY` takes the name of an `ENTRY` statement as well as that of a program. If there is none of that name the `SET` does not stop: the pointer gets the address of a system error procedure, which is not `NULL`, and a `CALL` of it stops the run, also with `ON EXCEPTION` (HRLHLHPDFC03). So does the `CALL` of a pointer set to a routine of the run-time system, such as `MQCONN`, which no pointer can call ([what to do](../../using/program-names.md#set-to-entry-of-a-routine)). In `run`, compiled programs and Java.
- `ADDRESS OF PROGRAM` gives the address of a separate program, or `NULL` with a warning if it was not given (HRLHLHCLANU045F012), in `SET`, in conditions, in `EVALUATE` and after `BY` of `INITIALIZE`, from level 12 on. In `run`, compiled programs and Java; ◐ not yet as an argument, after `GIVING` and with a prototype, and in Java not with a name in an item within a condition ([guide](../../using/program-names.md#address-of-program)).

The syntax diagrams of the Language References of IBM Enterprise COBOL for z/OS (4.2, 5.2 and 6.1 to 6.4) are transcribed the same way and checked by the test `diagrams_of_ibm`. Transcribed: 298 of 300 (99.3%), all nine parts and the appendixes; the 2 left are `no-rule`. The arguments of `NUMVAL` and `NUMVAL-F`, the assignment-names and the contents of the environment variables of files are checked against the run time. How, and what the grammar took from them: [compatibility-notes.md](../compatibility-notes/diagrams.md#ibm-diagrams).

The formats of "COBOL2002 言語 拡張仕様編" 04-70 (3021-3-605-60) are transcribed the same way and checked by the test `diagrams_of_hitachi`. Transcribed: 348 of 348 (100%), chapters 1 to 25. The book has the extensions only; the standard part, "COBOL2002 言語 標準仕様編", is issued on CD-ROM alone and is not to be had, so its formats are not counted. How, and what the grammar took from them: [compatibility-notes.md](../compatibility-notes/diagrams.md#hitachi-diagrams).

⁴ ✔ from 2.1 on: each version is measured by itself and none has a gap, that is, syntax which it takes though none of its pages has it. ◐ for the versions before 2.1.

- A version is its own dialect (`MF:VC-3.0`); a level (`MF:LEVEL-19`) stands for its latest product, 4.0. Marks of the product tell the versions of one level apart: `MF:VC-11.0` reports what 12.0 added, such as argument-2 and argument-3 of `ULENGTH` (GUID-089C6A29), `TYPE TO` (GUID-BAE7479C) and `CONSTANT` after `BY REFERENCE` in `ENTRY` (HRLHLHPDF902IMG; the test `micro_focus_syntax_by_product`).
- Each version must report the sentences which only the diagrams of later or other versions make, by the versions of the specifications and the lists of changes. What a picture of 12.0 leaves out of 11.0 is no check of 12.0, as Cumulative Changes 12.0 lists nothing which 12.0 no longer supports (p. 148).
- Before level 16 the diagrams are measured in part. At `MF:NE-3.0`, `MF:NE-4.0` and `MF:SX-4.0-SP1` nothing of the pictures which are those of later versions is reported (`diagrams_of_micro_focus_levels_11_and_12_by_the_readings`), and what came with a product of levels 11 and 12 is reported before it (`micro_focus_syntax_by_the_books_of_levels_11_and_12`, [books of levels 11 and 12](../compatibility-notes/diagrams.md#books-of-levels-11-and-12)). Of level 12 nine pictures have specs of their own (`diagrams_of_micro_focus_level_12`, [pictures of level 12](../compatibility-notes/diagrams.md#pictures-of-level-12)).

The test `diagrams_of_micro_focus` prints what each version reports and pins it (`MF_STRICT` in `crates/cobaltite-parser/tests/diagrams.rs`):

| Version | Dialect | Strict mode | Checks reported | Sourced exceptions | Gaps |
| --- | --- | --- | --- | --- | --- |
| 2.1 | `MF:VC-2.1` | ✔ | 583 / 845 (69.0%) | 262 | 0 |
| 2.2 | `MF:VC-2.2`, `MF:LEVEL-16` | ✔ | 572 / 845 (67.7%) | 273 | 0 |
| 2.2 Update 1 | `MF:VC-2.2-U1`, `MF:LEVEL-17` | ✔ | 556 / 846 (65.7%) | 290 | 0 |
| 2.2 Update 2 | `MF:VC-2.2-U2` | ✔ | 499 / 814 (61.3%) | 315 | 0 |
| 2.3 | `MF:VC-2.3` | ✔ | 407 / 660 (61.7%) | 253 | 0 |
| 2.3 Update 1 | `MF:VC-2.3-U1` | ✔ | 394 / 650 (60.6%) | 256 | 0 |
| 2.3 Update 2 | `MF:VC-2.3-U2`, `MF:LEVEL-18` | ✔ | 385 / 645 (59.7%) | 260 | 0 |
| 3.0 | `MF:VC-3.0` | ✔ | 373 / 628 (59.4%) | 255 | 0 |
| 4.0 | `MF:VC-4.0`, `MF:LEVEL-19` | ✔ | 332 / 521 (63.7%) | 189 | 0 |
| 5.0 | `MF:VC-5.0`, `MF:LEVEL-20` | ✔ | 238 / 378 (63.0%) | 140 | 0 |
| 6.0 | `MF:VC-6.0` | ✔ | 199 / 376 (52.9%) | 177 | 0 |
| 7.0 | `MF:VC-7.0`, `MF:LEVEL-21` | ✔ | 183 / 339 (54.0%) | 156 | 0 |
| 8.0 | `MF:VC-8.0` | ✔ | 142 / 301 (47.2%) | 159 | 0 |
| 9.0 | `MF:VC-9.0`, `MF:LEVEL-22` | ✔ | 117 / 282 (41.5%) | 165 | 0 |
| 10.0 | `MF:VC-10.0`, `MF:LEVEL-23` | ✔ | 113 / 273 (41.4%) | 160 | 0 |
| 11.0 | `MF:VC-11.0` | ✔ | 52 / 195 (26.7%) | 143 | 0 |
| 12.0 | `MF:VC-12.0`, `MF` | ✔ | 20 / 95 (21.1%) | 75 | 0 |

- A check is a sentence which the versions of other levels make and those of this level do not; a sentence counts once for each level.
- The checks of each level include 3 sentences which only the pictures of Enterprise Developer 2.1 to 2.3 make (the specs `@2.1-…`, `@2.2U2`, `@2.3`), all sourced exceptions: several type specifiers after INHERITS, FOR interface-name, NUMERIC SIGN IS TRAILING SEPARATE. The 2.x specs write their operands with the names of 3.0 where the text of 2.1 means the same items (HRLHLHPDF60B and 60C), and read the brace of the chapter for RM/COBOL version 2.0 as 3.0 does (the phrases follow identifier-1), so that no check differs by naming or by drawing alone.
- The checks of each level do not include the 6 sentences of the Japanese picture of `ENUM-ID` of 2.1 to 2.2 Update 1 (PARTIAL, FINAL, ABSTRACT, CUSTOM-ATTRIBUTE), as the English page of 2.1 draws the picture of 3.0 (ENUMID2010IMG, Wayback Machine capture of 2013).
- The pictures of the site of 2.1 (ED21) date the syntax of 2.1, and seven specs name 2.1 for them. So the checks of each level do not include the 5 sentences with a cd-name of the Japanese `atdebu04.gif` of 2.1 to 2.3 (`USE FOR DEBUGGING`). At level 19, 17 sentences of `STRING` without `DELIMITED` are sourced exceptions, as the JVM COBOL reference of 2.3 to 4.0 draws them (GUID-F9CE37EA).
- Level 22 need not report `TABLE OF … SIZE (arithmetic-expression)`, as a version of its own draws it: the Japanese page of expressions of 9.0 (GUID-CF8F85BD) shows the picture of 12.0 (GUID-CF0C407E), not GUID-0B8BD1F7.
- A sourced exception is a sentence which the level does not report on purpose, with the page in its `known:` line:
  - `flagged (sourced)`: another page, a rule, an example or a list of changes of the level has the syntax which its drawing lacks (the managed COBOL reference of the same version, Cumulative Changes 12.0, the general rules of `CALL`, HRLHLHPDF804);
  - `flagged (elsewhere)`: the analysis reports it (qualification with `::`, pointer dereferencing), or the program cannot have it without a sentence which is reported (a cd-name, as the communication section is refused).
- No measured version has a gap, that is, syntax which it takes though no page of its versions has it. What strict mode cannot tell:
  - `COMPUTE … EQUALS` before an item or a function alone, at levels 18 and 19: 2.3 Update 2 to 4.0 have `EQUALS` before a boolean expression only (GUID-DAF10DD2), and the operand alone can be either. Before a sign, a number or an operand with an arithmetic operator these levels report it.
- Not counted: the checks of `FLAG`, which are of the dialects of `FLAG`, not of the level.
- Before 2.1 the Language References are here in part and their diagrams are images only, so the levels go by the reserved words, the lists of changes and some marks of the grammar.
- Strict mode is ✔ for a version without a gap. The test fails when a number changes, so this table changes with it. Details: [compatibility-notes.md](../compatibility-notes/strict-mode.md#note-4).

⁵ Each version takes the table of reserved words of its own product (`words/mf`), and `MF"n"` chooses the
words up to that level (HRCDRHCDIR4E). Levels 1 to 9 take the table of Appendix D
of the Language Reference of COBOL for UNIX for HP MPE/iX 5.0, which gives the level of each word; 3.2 that table with what its release notes (`changes.1`) add and take away; 10.0 to 12.0 the English ones
of their Language References, as those of amc for 10.0 and 11.0 are that of 8.0. ◐: 13 to 15 take that of Net Express 5.0 with the words which the guides
"Upgrading to Visual COBOL" list as added at 14 and 15, as no table of their own was found in any manual or archive
checked. Details:
[compatibility-notes.md](../compatibility-notes/strict-mode.md#note-5).

⁶ `THREAD-POINTER` is as long as an address; items with `FUNCTION-POINTER`, `EVENT-POINTER`,
`MONITOR-POINTER`, `MUTEX-POINTER` or `SEMAPHORE-POINTER` are refused, as no manual gives their size. ◐:
levels 1 to 9 and 13 to 15, which have no Language Reference of their own, take the layouts of the nearest one; the Language Reference of 3.2 was not compared for layouts.
Also ◐: the levels other than 2.1 to 2.3 Update 2 and 8.0 to 12.0, whose storage pages were not checked
against MF.toml, so `layout` and `run` ask for `--rules` there ([dialect-versions.md](../dialect-versions.md)). Details:
[compatibility-notes.md](../compatibility-notes/README.md#note-6).

⁷ All diagrams of the Language References of 3.0 to 11.0 are compared with the grammar (see
[compatibility-notes.md](../compatibility-notes/diagrams.md#micro-focus-diagrams)), but for 10 images which are not to
be had (6 of Enterprise Developer 5.0,
one of Visual COBOL 8.0, 3 which are not images).
The pictures of the Japanese Language References of 2.1 to 2.3 Update 2 are read one by one against the specs too. Each family names the version where its page draws the picture; every other family begins with a later version, and its `before:` says what the level of the version does with it, or it ended before the version.

- Families drawn, of 678: 549 in 2.1 and 2.2, 560 in 2.2 Update 1, 566 in 2.2 Update 2, 574 in 2.3, 576 in 2.3 Update 1, 578 in 2.3 Update 2.
- Their pages were asked for on the site, too, where a family does not name a version: the JVM page of PERFORM (GUID-F6C97724) is in 2.1 to 4.0, and the ATTACH and DETACH pages are in 2.3 too.
- Not read: about 20 pictures of the English book of 2.1 (`enterprise-developer-2.1-en`), as the Japanese books are the source. ED23 serves no picture GUID-F6C97724 (404), so 2.3 is named by inference: its page names that picture, and 2.2 Update 2 and 2.3 Update 1 serve it with the bytes of 4.0.
- Ended: the VALUE OF LABEL clause of the chapter for RM/COBOL version 2.0 (`HRLHLHDRMF03IMG`, 2.1 to 2.2 Update 2), which 2.3 dropped with the page.
- The test `diagrams_of_micro_focus` fails on a family which names versions before and after one of 2.1 to 2.3 Update 2 but not it.

6.0 to 12.0 are complete: their levels take every sentence of their diagrams but the sourced exceptions. 2.1 to 5.0 have no gap either; 2.3 and 3.0 to 5.0 have images which the site does not serve. The test `diagrams_of_micro_focus` prints the coverage of each version and pins it (`MF_COVERAGE` in `crates/cobaltite-parser/tests/diagrams.rs`):

| Version | Level | Syntax | Diagrams without a gap | Sentences taken | Sourced exceptions | Gaps | Images missing |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2.1 | `MF:VC-2.1` | ✔ | 544 / 544 | 4056 / 4136 (98.1%) | 80 | 0 | 0 |
| 2.2 | `MF:LEVEL-16` | ✔ | 544 / 544 | 4056 / 4136 (98.1%) | 80 | 0 | 0 |
| 2.2 Update 1 | `MF:LEVEL-17` | ✔ | 555 / 555 | 4235 / 4319 (98.1%) | 84 | 0 | 0 |
| 2.2 Update 2 | `MF:VC-2.2-U2` | ✔ | 561 / 561 | 4241 / 4325 (98.1%) | 84 | 0 | 0 |
| 2.3 | `MF:VC-2.3` | ◐ | 568 / 568 | 4376 / 4460 (98.1%) | 84 | 0 | 1 |
| 2.3 Update 1 | `MF:VC-2.3-U1` | ✔ | 570 / 570 | 4388 / 4472 (98.1%) | 84 | 0 | 0 |
| 2.3 Update 2 | `MF:LEVEL-18` | ✔ | 572 / 572 | 4391 / 4475 (98.1%) | 84 | 0 | 0 |
| 3.0 | `MF:VC-3.0` | ◐ | 588 / 588 | 4487 / 4571 (98.2%) | 84 | 0 | 1 |
| 4.0 | `MF:LEVEL-19` | ◐ | 510 / 510 | 4053 / 4109 (98.6%) | 56 | 0 | 3 |
| 5.0 | `MF:LEVEL-20` | ◐ | 601 / 601 | 4542 / 4625 (98.2%) | 83 | 0 | 6 |
| 6.0 | `MF:VC-6.0` | ✔ | 614 / 614 | 4640 / 4722 (98.3%) | 82 | 0 | 0 |
| 7.0 | `MF:LEVEL-21` | ✔ | 618 / 618 | 4680 / 4762 (98.3%) | 82 | 0 | 0 |
| 8.0 | `MF:VC-8.0` | ✔ | 625 / 625 | 4782 / 4864 (98.3%) | 82 | 0 | 0 |
| 9.0 | `MF:LEVEL-22` | ✔ | 631 / 631 | 4795 / 4876 (98.3%) | 81 | 0 | 0 |
| 10.0 | `MF:VC-10.0` | ✔ | 629 / 629 | 4797 / 4879 (98.3%) | 82 | 0 | 0 |
| 11.0 | `MF:VC-11.0` | ✔ | 687 / 687 | 5560 / 5649 (98.4%) | 89 | 0 | 0 |
| 12.0 | `MF` | ✔ | 647 / 647 | 4917 / 4999 (98.4%) | 82 | 0 | 0 |

- 36 sentences of each version, those of the chapter for RM/COBOL with a phrase of the screen but no `WITH` (`ACCEPT ID1 AUTO`, `DISPLAY ID1 BLINK`; GUID-279929B9, HRLHLHDRMF07IMG), are refused and not counted, as Micro Focus underlines `WITH` (HRLHLHPDF80D, HRLHLHPDF801) and `DIALECT"RM"` is refused.
- A sourced exception is a sentence which the level does not take on purpose, with the page that says why in its `known:` line:
  - syntax which the page gives only with a directive (`OSVS`, `DOSVS`, `VSC2`, `PREPROCESS(BASIS)`, `LIBRARIAN` or `PANVALET`): the test checks that the level takes it after `$SET OSVS`; the BASIS mechanism itself is done with `PREPROCESS(BASIS)` from outside the source, before 5.0 as the point `UDI069` ([input](../../using/input/README.md#the-basis-mechanism));
  - a slip of the drawing which other pages correct, or a sentence which only the drawing makes and a rule forbids (as `INSERT` with its statements on one line, `BASIS`, `DELETE` and `INSERT` in free format, which the BASIS mechanism does not have, or `++INCLUDE` in free format, which has no column 8).
- No gap is left. These are taken too:
  - `STRING` without `DELIMITED` from the product 2.3 (not 2.2 Update 2, also level 18): the JVM COBOL reference of 2.3 to 4.0 draws it (GUID-F9CE37EA), and a level does not tell managed code from native, so 2.3 to 4.0 take what either page has; the native sentences are sourced exceptions of strict mode there;
  - `REWRITE` of a collection `FROM` a literal from level 16, as its `KEY` literal: the example of GUID-54161CCB from 2.1 on, COBCH1644 of 2.2 to 2.2 Update 2 (GUID-CE0C473B) and the picture of 2.3 on (GUID-7FC564F6), told apart by its `KEY`; `REWRITE` of a record keeps no literal at level 19 (lrpdfc02, lrpdfc03);
  - a working-storage entry with neither the header of the data division nor that of its section at levels 20 and 21 (GUID-CDE1F36E), after the identification or the environment division.
- Images missing: those which the site does not serve (404) for 3.0 to 5.0 ([reference](../../../reference/README.md)). The one of 8.0 (GUID-1BC55C38) is here: a flowchart of the Adis key lists, not syntax.
- Not counted: sentences which a rule of their page refuses (`known: … | refused`), and strings given at run time (`check:`). "Images missing" leaves out rows of the lists which name no image (a button, `about:blank`, a script).
- Syntax is ✔ where a version has no gap and no image missing. The test fails when a number changes, so this table changes with it.

⁸ What the manual does not mention is marked as missing. That of ACUCOBOL-GT 8.1.3 has its functions
and reserved words in another book, which we do not have, so there are no warnings about these. Appendices B and F of 9.2.5, 10.0, 10.0.1 and 10.2 give them and are now in [reference](../../../reference/README.md), but are not used yet.
Windows and controls of ACUCOBOL-GT are only understood in part.

⁹ The manuals are:

- RM/COBOL: Language Reference Manual, second edition, and the Syntax Summary of Micro Focus.
- Fujitsu: COBOL文法書 of NetCOBOL V10.2 (B1WD-1361-03Z0) and ユーザーズガイド of V13 (B1WD-3698).
- Hitachi: 言語 拡張仕様編 (3021-3-605-60) and 使用の手引.

Layouts of RM/COBOL are from Appendix C of its User's Guide, second edition (the rules `RM`):

- `COMP` with a digit in each byte and a byte for the sign.
- `COMP-1` of two bytes.
- `COMP-6` with two digits in each byte and no sign.
- The number of bytes of a group, as in `BINARY (4)`, for the items in it without a `USAGE` clause (Language Reference Manual,
  p. 141; test `usage_bytes_cases`). What changes: [the user guide](../../using/other-results.md#the-number-of-bytes-of-a-group-with-rmcobol).
- Items of any usage with `SYNCHRONIZED`, and `INDEX` items, begin on an even byte, with a FILLER byte for an odd length
  (Language Reference Manual, pp. 139-140, 145; test `synchronized_on_even_bytes`). A redefinition of an item with
  `RIGHT` has the byte before it too (p. 139). Refused: four layouts for which no page tells where that byte goes
  (UDT050), `OCCURS` with the clause on an item of an odd length, and a redefinition of such a record with `RIGHT`.

The special registers of RM/COBOL are there (pp. 14-21):

- `COUNT`, `COUNT-MAX` and `COUNT-MIN` of a table.
- `HIGHEST-VALUE` and `LOWEST-VALUE` by the picture, `MAX-VALUE` and `MIN-VALUE` by the bytes.
- `INITIAL-VALUE`. `INITIAL-VALUE` of a group without `VALUE`, and of a numeric-edited item without it, is
  refused: the manual does not tell what it is.
- `PROCEDURE-NAME`, `PROGRAM-ID`.
- `WHEN-COMPILED` ("hh.mm.ssMmm dd, yyyy", the default of p. 334 of the User's Guide; not in `VALUE` clauses).
- `IN` as well as `OF` after `ADDRESS` and `LENGTH`.

The `LIKE` condition of RM/COBOL is there (pp. 209-217):

- With a pattern in a literal or an alphanumeric item, whose trailing spaces are not part of it (User's
  Guide, p. 355).
- Not with one in a pointer, which only `C$CompilePattern` makes, and not in `START ... WHILE`.
- The characters are the Unicode code points 00h to FFh.
- A run ends with an error where the result depends on what the manuals do not tell: whether
  `CASE-INSENSITIVE` takes the letters from 80h to FFh as those of the other case, and which version of
  Unicode gives the categories of A7h, AAh, ADh, B6h and BAh, which changed in Unicode 4.0 and 6.1.

Other syntax and semantics of RM/COBOL which are there (Language Reference Manual, second edition):

- `ASSIGN` with the device types `SORT-WORK`, `CARD-PUNCH`, `CARD-READER`, `CASSETTE`, `DISC`, `PRINTER` and `PRINTER-1`
  (no `PRINTER` with another character; the file access name `"PRINTER?"` is mapped by the default `DEFINE-DEVICE` table,
  User's Guide p. 342), the file name of `SELECT` when a device has no name, a qualified data-name, and the data-name of
  `ASSIGN` assumed as `PIC X(256)` when it is not defined (pp. 79, 80, 88);
- keys of `RECORD KEY`, `ALTERNATE RECORD KEY`, `READ` and `START` of files whose organization is indexed, qualified by
  their file when it is not already their last qualifier; no name in a subscript of a key and no `RELATIVE KEY` of `START`
  is qualified (pp. 86, 380, 416; rdi1742952335634, sxw1742952255288, xha1742952401834);
- the data-names assumed in `CRT STATUS`, `CURSOR`, `RELATIVE KEY`, `FILE STATUS`, `PADDING CHARACTER`, `LINAGE`,
  `RECORD ... DEPENDING ON`, `OCCURS ... DEPENDING ON` and `VALUE OF LABEL` (pp. 69, 70, 78, 81, 83, 105, 107, 120);
- `STOP RUN` with an integer data item of `USAGE DISPLAY` or an integer literal, which sets `RETURN-CODE` (p. 424;
  HRLHLHDRMF01U922).

Symbolic characters of `SYMBOLIC CHARACTERS` (pp. 26, 73) are figurative constants, also after `ALL`, in all dialects:
the character at that place, from 1 on, in the order of the bytes or in the alphabet after `IN`.

¹⁰ With its default configuration, 64-bit. Not with `-std=ibm`, `-std=mf` and
others, which store binary items in other sizes.

¹¹ Programs can be executed by this standard. It leaves layouts to compilers, so they are those of
GnuCOBOL, and `cobaltite layout` marks what depends on that with `!`. The rules, and how each is
known, are in [ISO1985.toml](../../../crates/cobaltite-rules/rules/ISO1985.toml).

¹² Those on which GnuCOBOL and the manual of IBM agree.

¹³ With GnuCOBOL 3.2 and its options `-std=cobol85`, `-std=cobol2002` and
`-std=cobol2014`, on the programs of its test suite. Most of the differences are
syntax which the standard does not have and strict mode does not report.

### Precompilers

How precompilers, compilers, dialects and databases relate is drawn in [precompilers.md](../../execution/precompilers.md).

Pro\*COBOL of Oracle is taken with `--sql oracle` (`sql = "oracle"`); `--sql oracle:8.0.5` (`sql = "oracle:8.0.5"` or `pro-cobol = "8.0.5"`) chooses a version for
strict mode (note ¹⁵), and otherwise the SQL of all versions is taken, so
each row tells how far that version's programs are understood. The columns are those above, and
**Running**: how far `--input` executes its SQL, with answers from a [description](../../using/input/sql.md#sql).

| Precompiler | Version | Syntax after | Strict mode | Reserved words | Running | Reference |
| --- | --- | --- | --- | --- | --- | --- |
| Pro\*COBOL | 1.8 (Precompilers 1.8) | manual, in part ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ supplement and programmer's guide, HTML ([reference](../../../reference/README.md)) |
| | 8.0.3 (Oracle8 8.0.3) | manual of 10.2 ¹⁴; this guide was read only for a tab in SQL text and the CHAR binds of host tables, on which it is silent ([evidence](../../evidence/sql.md#procobol-browser-search-t0424)) | ◐ 8.0.3 is not a version of `--sql oracle:V` (an unknown version is refused, test `sql_with_the_version_of_pro_cobol`); the nearest, `oracle:8.0.5`, reports what came after 8.0.5 ¹⁵ | ◐ those of 8.0.5 ¹⁶; its appendix C, the reserved words, is not archived | ◐ ¹⁷ | ◐ programmer's guide A54659-01, HTML, without the preface, chapter 5 and appendixes C and E ([reference](../../../reference/README.md)) |
| | 8.0.5, 8.1.5, 8.1.6 and 8.1.7 ¹⁸ | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md) |
| | 9.0, 9.2 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md) |
| | 10.1, 10.2 | manual ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md), also in Japanese |
| | 11.1, 11.2 ¹⁸ | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md); in Japanese 11.2, and 8 chapters of 11.1 |
| | 12.1, 12.2 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md), also in Japanese, with release notes |
| | 18, 19 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md), also in Japanese, with release notes |
| | 20, 21 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md); 20 also in Japanese, 21 with release notes |
| | 23 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md), with release notes |
| | 26 | manual of 10.2; this one and its syntax diagrams for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../../../reference/README.md), also in Japanese; three chapters of the Developer's Guide to the Oracle Precompilers 26, read for what COMMIT and ROLLBACK close under MODE=ANSI14 ([evidence](../../evidence/sql.md#procobol-ansi14-close-on-commit-t0574)) |
| COBSQL of Micro Focus (`PREPROCESS(cobsql)`) | Visual COBOL and Enterprise Developer 3.0 to 12.0 | that of Pro\*COBOL | that of Pro\*COBOL | that of Pro\*COBOL | ◐ as Pro\*COBOL with the options between END-C and ENDP (qfm1742952511753); refused: items of USAGE COMP, COMP-4 and BINARY (fcx1742952535182, wsr1742952511382), NOMAKESYN and KEEPCOMP (vue1742952535100), the bytes of the SQLCA, ORACA and SQLDA, and what [COBSQL](#cobsql-of-micro-focus) lists | ✔ pages of Visual COBOL 12.0 ([reference](../../../reference/README.md)) |

¹⁴ The grammar and what is executed follow the Programmer's Guide of 10.2, whose pages the documents cite
(G). Where it is unclear or silent, the other versions were read, and [input.md](../../using/input/README.md)
names them at each point: for example the pseudotypes, `WHENEVER ... DO CALL`, and
`COMMIT ... RELEASE`, which follows the syntax diagram of 26. Precompilers 1.8 was read only for such
points.

¹⁵ With `--strict`, `--sql oracle:V` (`sql = "oracle:V"` or `pro-cobol = "V"` in a `cobaltite.toml`) reports what came after
version V, with the page which says so (the test `versions_of_pro_cobol` of the parser). `--sql oracle` alone is 26.
What is reported:

- The statements, clauses and pseudotypes which the appendix of embedded SQL statements of each guide and
  its lists of new features name.
- `WITH HOLD` of `DECLARE CURSOR` (8.0.5).
- The joins of SQL99 (11.1).
- The forms of SQL99 of the appendix "Oracle and Standard SQL" of the SQL Language Reference 11.1, by the
  SQL Reference of the release which first has each, and `SUBSTRING`, `POSITION` and `AS` before the alias
  of a table in all ([input.md](../../using/input/sql.md#sql99-in-the-sql-of-procobol); test `forms_of_sql99_of_pro_cobol`).
- Oracle's own SQL in the same statements, from `SAMPLE` (8.1.5) to `QUALIFY` (26), and also the name for the table of INSERT (8.1.5), `REGEXP_LIKE` (10.1), the conditions `LIKEC`, `LIKE2` and `LIKE4` (9.0), `MEMBER`, `SUBMULTISET`, `IS A SET`, `IS EMPTY`, `IS NAN` and `IS INFINITE` (10.1) and `IN` with `VALUES` (23), the operator `COLLATE` (12.2), `LISTAGG` (11.2), `CONTAINERS` (12.1), the JSON functions with clauses and `JSON_EQUAL` (12.1, 12.2, 18, 19, 20), `SHARDS` (18), the analytic views (12.2, 18) and `BOOLEAN`, `VECTOR_EMBEDDING` and the vector distance operators (23), by the SQL Reference of the release which first has each ([input.md](../../using/input/sql.md#oracles-own-sql-in-procobol); tests `oracle_sql_of_pro_cobol` and, for INSERT, `a_name_for_the_table_of_insert_by_version`).
- `JSON_VALUE`, `JSON_QUERY` and `JSON_EXISTS` with each of their clauses, by the release whose SQL
  Language Reference first has it, from 12.1 to 23; in blocks of PL/SQL from 12.2.
- In blocks of PL/SQL, what each release of PL/SQL added, from 8.0 (nested tables, VARRAYs, the LOB
  types) to 23 (lists of values in `CASE`, `VECTOR`), and in every version what an anonymous block
  cannot have, as `PIPELINED` or `PRAGMA SERIALLY_REUSABLE`
  ([compatibility-notes.md](../compatibility-notes/procobol.md#blocks-of-plsql-by-version)).
- Every other function of chapter 7 of the SQL Language Reference 26 with clauses of its own, as `EXTRACT`
  (9.0), the XML functions (9.2 to 11.1), the data mining functions (10.2 to 12.2), `IGNORE NULLS` and
  `RESPECT NULLS` (10.1, 11.2), `ON CONVERSION ERROR` (12.2) and `GRAPHQL` (26), by the same rule (same
  test).
- `BOOLEAN` of `VAR` (23), `REQUEST BEGIN` and `REQUEST END` (23.6).
- The built-in data types of Oracle in the columns of `DECLARE TABLE`, by the SQL Reference of the release
  which first has each (`MLSLABEL` only up to 8.0.5).
- Names of database objects longer than 30 bytes before 12.2, 128 from it, also one in quotation marks
  where the grammar takes a string, as in the list of a SELECT ("Delimiters", 2-10 of the guide 10.2; not
  the subprogram of `WHENEVER ... DO CALL`, 8-13; test `names_in_quotation_marks_of_pro_cobol`).

Also:

- Without `--sql oracle` the pseudotypes are reported, whatever the dialect.
- From 11.1 on a join, and a form new in SQL99, is reported without COMMON_PARSER=YES, whose default is NO
  (2-8, 14-13 of the guide 11.1), as `precompiler-options` and `--precompiler-option` give it.
- COMMON_PARSER is refused before 11.1, and in EXEC ORACLE OPTION, where it cannot be (test
  `options_of_pro_cobol_in_strict_mode`).
- ✔: nothing of this note is left to do. Not reported, by decision, as they cannot be told from names or
  functions of the user; the precompiler takes them and the database judges them
  ([input.md](../../using/input/sql.md#oracles-own-sql-in-procobol)):
  - calls of functions with only expressions in their parentheses, which may be functions of the user;
  - `CONNECT_BY_ISCYCLE` and `CONNECT_BY_ISLEAF` before 10.1, and `TRUE` and `FALSE` as values before 23,
    which may be names;
  - `GROUP BY` by an alias or a position (23), whose syntax, a name or a constant, is that of the older
    releases;
  - the call of a SQL macro, which is that of any function. Its declaration, `SQL_MACRO` in a `CREATE
    FUNCTION` which the program embeds, is reported (19, and with `SCALAR` or `TABLE` 21).
- The other SQL/JSON functions and conditions, as `JSON_TABLE` and `IS JSON`, are reported with each of
  their clauses by the release that first has it. In blocks of PL/SQL, also what the PL/SQL Language Reference of the version
  forbids in expressions (2-46 of 12.2 to 3-46 of 21;
  [compatibility-notes.md](../compatibility-notes/procobol.md#the-other-sqljson-functions)).
- SQL which the grammar does not know is skipped and reported, as for other precompilers.

What came with which version: [compatibility-notes.md](../compatibility-notes/procobol.md#note-18).

¹⁶ Checked in all versions ([input.md](../../using/input/sql.md#keywords-of-procobol-as-names)):

- The keywords of Pro\*COBOL (appendix B or C) are not refused as names, as the guides of 8.1.5 to 26 which
  forbid it have host variables with these names themselves.
- The reserved words of PL/SQL of the same release are reported with `--strict` where SQL names a database
  object without double quotes, as Pro\*COBOL refuses them there, also as a column of an expression, though
  not the pseudocolumns which are reserved words, as SYSDATE (SQLCHECK, 14-28 of the guide 10.2; the test
  `reserved_words_of_pro_cobol` of the parser).
- SQLCHECK of `precompiler-options`, `--precompiler-option` and EXEC ORACLE OPTION, from where it is on, is
  followed: with SQLCHECK=NONE of 1.8 and 8.0.5 they are not reported, and NONE is refused from 8.1.5 on,
  which does not have it (7-35 of the guide 8.0.5; 14-28 of 10.2).
- With SQLCHECK=SYNTAX, the default, a block of PL/SQL is reported, as "PL/SQL blocks are not allowed"; with SEMANTICS the tables and columns of SELECT, INSERT, UPDATE, DELETE and the query of a cursor are checked against DECLARE TABLE, and without USERID a table which none declares is reported (14.7.54, GUID-314BF652; D.3.1.2, GUID-5667B44F; [input.md](../../using/input/sql.md#sqlcheck-of-procobol), test `sqlcheck_semantics_of_pro_cobol`).
- The list of PL/SQL 9.0.1, which breaks off after TYPE, has the words of 8.1.6 and 9.2 after it (test
  `options_of_pro_cobol_in_strict_mode`).

¹⁷ The same for each version:

- Queries, cursors, host tables, dynamic SQL, transactions, LOBs, contexts, the SQLCA and ORACA and the
  [options](../../using/input/procobol-options.md#options-of-procobol) are executed with the answers of the description.
- With `--unspecified measured` (or `USQ006` to `USQ008`) the LOB statements no guide settles, OPEN of a LOB or BFILE which is open already and READ or LOAD FROM FILE of a BFILE which was not opened, do what Oracle Database Free 23.26.4 does, with a warning; by default they are refused (13-14, 13-16; [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- LOAD FROM FILE and COPY of an amount of 0 give ORA-21560 and FILE CLOSE ALL in a session in which no BFILE was opened ORA-22289, with the answers as with the database, as DBMS_LOB documents for their equivalents (13-4; PL/SQL Packages and Types Reference 19, DBMS_LOB; [LOBs](../../using/input/sql.md#lobs-of-procobol)). FILE CLOSE ALL after RELEASE is the point below.
- After COMMIT or ROLLBACK ... RELEASE and before CONNECT, each statement which needs a session (all but CONNECT, ALLOCATE, FREE, CONTEXT ALLOCATE and FREE, ENABLE THREADS and the statements of ANSI descriptors) is refused before it is sent, with the answers as with the database, in the interpreter and in Java; with `--unspecified unguaranteed` (or `USQ067`) it ends with ORA-01012 "not logged on" and a warning (10.2, 3-1, 3-11, 3-12; [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- RELEASE also frees the cursors open at its database (AT) in its runtime context and the statements prepared there: after CONNECT, FETCH and CLOSE of such a cursor, EXECUTE and DESCRIBE of such a statement and OPEN of a cursor for it are refused before they are sent, at every level, with the answers as with the database, in the interpreter and in Java, until OPEN or PREPARE again (10.2, 3-11, 3-12, 9-10; [the table](../../using/input/sql.md)).
- CLOSE of a cursor which CLOSE, COMMIT or ROLLBACK closed ends with 0 with MODE=ORACLE or ANSI13 and with SQL-02114 with MODE=ANSI or ANSI14, without the answers or the database (10.2, 14-22; Database Error Messages 19, 154-2). FETCH of a cursor which is not open, and CLOSE of one never opened, are refused before they are sent, with the answers as with the database, in the interpreter and in Java; with `--unspecified unguaranteed` (or `USQ077`) they go on as before, a FETCH with the database ending with ORA-01001, with a warning (10.2, 5-11, E-10; [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- OPEN of an open cursor opens it again with MODE=ORACLE and ends with SQL-02117 with MODE=ANSI, ANSI14 or ANSI13, without the answers or the database, in the interpreter and in Java (10.2, 14-22; Database Error Messages 19, 154-3; Precompilers 1.8, Table 6-4; [the table](../../using/input/sql.md)).
- With MODE=ANSI14 or ISO14 and no CLOSE_ON_COMMIT, the next OPEN, FETCH or CLOSE of a cursor which was open at COMMIT or ROLLBACK is refused in every version, in the interpreter and in Java: the pages disagree whether it is closed (26, 3.6 and 3.7 against Table 14-1 and 14.8.6). With `--unspecified USQ080=unguaranteed` the cursor counts as closed, with a warning. CLOSE_ON_COMMIT=YES or NO settles it ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- COPY and LOAD FROM FILE of more than 0 into a LOB of a table opened READ ONLY, or into one whose row is not locked, give ORA-22294 and ORA-22920 with `--unspecified measured` (or `USQ060`, `USQ061`), as Oracle Database Free 23.26.4 does, with a warning, COPY also from an offset after the end of the source; into a temporary LOB opened READ ONLY they give ORA-24823 (`USQ062`). By default they are refused (13-5, 13-15; [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)). Into a row which another statement of the transaction may have locked they are refused at every level.
- OPEN READ WRITE of a LOB of a table whose row is not locked gives ORA-22292 when no transaction was started, with the answers as with the database (Database Error Messages 19, 84-11; [LOBs](../../using/input/sql.md#lobs-of-procobol)); after a statement which may have locked a row the answers refuse it at every level.
- COPY and LOAD FROM FILE from an offset after the end of the source give ORA-22994, with the answers as with the database (Database Error Messages 19, 84-38; [LOBs](../../using/input/sql.md#lobs-of-procobol)); COPY from the offset 1 of an empty source copies nothing and writes no fillers.
- SQLERRD(1), (2), (4) and (6), which every guide reserves for future use, refuse a program which looks at one of them, before it runs (`USQ057`); with `--unspecified unguaranteed` (or `USQ057=unguaranteed`) each statement leaves 0 in them, with a warning (19 and 23, 8.3.4.5, p. 8-9; [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- SQLERRD(3) after a statement which failed is "undefined", but for the rows before an error of host tables (10.2, 8-9; 23, 8-9), and after CALL, CREATE MATERIALIZED VIEW ... AS SELECT and EXPLAIN PLAN no guide tells it. After CREATE TABLE ... AS SELECT it has the rows processed (README of 10.1 and 11.1, bug 414298), which only an answer gives. Otherwise it is not known then, and a program ends where it looks at it, also a compiled one (`USQ118`, `USQ119`); `--unspecified USQ118=unguaranteed` takes 0, with a warning ([SQLERRD(3) after an error](../../using/input/sql.md#sqlerrd3-after-an-error)).
- SQLERRD(5), the offset of a parse error, is 0 after a statement which Oracle parses and which ends well, the `parse-offset` of the answer after an error, and with a database the offset which it gives where the text went as the program has it; where the guide leaves it open (CONNECT, FETCH, COMMIT and the like; an offset in a text with bind variables; an error without an offset) it is not known after the statement, and a program ends where it looks at it, also in a copy of the SQLCA (`USQ076`), and `--unspecified unguaranteed` (or `USQ076=unguaranteed`) takes the offset of the database, or 0, with a warning (19, 8.3.3.4, p. 8-7, 8-8; 10.2, 8-20; [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)).
- Each option of chapter 14 of the guides has its own decision: those which only change the listing, the generated code, checks at precompile time or speed do nothing; of AUTO_CONNECT, CHARSET_PICX, CHARSET_PICN, DATE_FORMAT, DB2_ARRAY, HOST, MAX_ROW_INSERT, NLS_LOCAL and PICN_ENDIAN only the default is taken; INCLUDE gives the folders of `EXEC SQL INCLUDE` ([INCLUDE](../../using/input/procobol-options.md#procobol-include-option)); every other value, INAME and CONFIG are refused with their reason and page, and so are names which are no option and ambiguous abbreviations, while one which is not ambiguous is the option it stands for, and an option of YES or NO also takes TRUE, FALSE, 1 and 0 (26, 14.3, 14.7, 14.8; [the table](../../using/input/procobol-options.md#options-of-procobol)). The options which do nothing take only the values of their pages (19c, 14.7; test `values_of_the_options_which_do_nothing`).
- Or with an Oracle Database: CONNECT, queries and cursors fetched row by row, DML, COMMIT and ROLLBACK,
  blocks of PL/SQL with cursor variables, dynamic SQL of methods 1 to 4 and the descriptors of ANSI dynamic SQL, in the
  interpreter and compiled programs
  ([A database for Pro\*COBOL](../../using/input/databases.md#a-database-for-procobol)).
- With a database each session has the language and territory of NLS_LANG of the description, or of the instance without it, not those of the process or the JVM (GUID-86A29834, GUID-1344B558). SQLERRMC, SQLERRML and `CALL "SQLGLM"` count bytes of the character set of NLS_LANG (19, 8.3.4.4, 8-11). Cobaltite connects in that set, as OCI does, and sends and gets the bytes of host variables as they are, which a database of the same set keeps (GUID-372A5104); with the interpreter of PL/SQL bytes which would not stay the same there are refused. A first byte of JA16SJIS without its second, which the interpreter of PL/SQL and the answers take as characters, is converted as Oracle converts it through OCI, measured for each of the 55 first bytes: with a byte which cannot follow it one U+FFFD, at the end of the text dropped; one alone is refused, and one before the blanks at the end of a `PIC X` with PICX=VARCHAR2 is at the end, as the blanks are taken away from the bytes first, as Pro\*COBOL does (PICX=VARCHAR2, 14-25), while one before the blanks which CHARF, VARCHAR and LONG send is one U+FFFD with the first blank (4-23) ([input.md](../../using/input/sqlca.md#character-sets)); the same in Java, which sends characters and so refuses one alone also at a database of another set, where Oracle makes it NULL. At a database in AL32UTF8 Java sends them as an oracle.sql.CHAR (also bytes which are no character) and gets them by `getBytes` ([evidence](../../evidence/sql.md#jdbc-bytes)) as `run` does, but refuses those which would change in host variables and host tables of blocks of PL/SQL ([the same character set as the database](../../using/input/sqlca.md#the-same-character-set-as-the-database)). At one in JA16SJIS the JDBC driver converts them, so Java sends characters there and refuses bytes which do not come back from their characters; it gets the CHAR and VARCHAR2 columns of queries as their stored bytes from the server (UTL_RAW.CAST_TO_RAW, GUID-E837A246), the texts of RETURNING and what a block gives back in a host variable or a host table as their bytes too (DUMP, UTL_RAW.CAST_TO_RAW), and refuses characters of more than one code in messages and names of columns; a CLOB and national data come back with Oracle's one code, as in `run` (tests/oracle-sjis). LONG columns and cursor variables come as their bytes in Java too, read through DBMS_SQL (TO_CURSOR_NUMBER, COLUMN_VALUE), up to 32767 bytes of a LONG. Refused in Java: a LONG of more than 32767 bytes, of a scrollable cursor or beside a column of another type than CHAR, VARCHAR2, LONG and NUMBER, CHAR data of a cursor variable beside such a column, a host table which a block uses whole and CALL with a text, which the JDBC driver gives only as characters, from which the server drops a first byte of JA16SJIS at the end (GUID-B53EF51C, [evidence](../../evidence/sql.md#ja16sjis-round-trip)). At such a database a statement is refused whose text has a character of more than one code of the encoding of the source, such as ≒ (X'81E0' and X'8790' of Shift_JIS), as Pro\*COBOL sends the bytes of the source; the same in Java.
- A group is a host variable in `INTO` of `SELECT` and `FETCH` and in `VALUES` of `INSERT` (10.2, 4-17); `FOR` stands before `INSERT`, `UPDATE`, `DELETE`, `EXECUTE`, `FETCH` and an `OPEN` which executes (7-12, E-52), with a literal from release 8.1 on. What Pro\*COBOL does not take is refused before the run: a subscript outside of a block (7-3), `PIC A` and edited items (4-16), a binary item with decimals (4-13) ([groups and FOR](../../using/input/sql.md#procobol-groups-and-for)).
- PICX decides how a `PIC X` host variable is sent: with CHARF, the default, with its trailing blanks, and to a database as a CHAR of the size of the item, which Oracle compares blank-padded with a CHAR; with VARCHAR2 without them, as a VARCHAR2 (Pro\*COBOL Programmer's Guide 10.2, 4-23, 14-25). The elements of a host table go the same; TYPE of an ANSI descriptor and BNDDVTYP of the SQLDA decide it for their values (VARCHAR2 (1) strips the blanks, LONG (8) and CHARF (96) keep them, CHARF as a CHAR). The same in Java (setFixedCHAR; where the bytes go as they are, a cast to `CHAR(n BYTE)` in the text of the statement, refused above 2000 bytes and for bytes ending with a JA16SJIS first byte alone). In a block of PL/SQL a scalar and an element of a host table go as a CHAR of the bytes of the item, a table with as many elements as its OCCURS (19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F, 6.6.1 GUID-FD098D13); a value which the block gives longer than them is `USQ051` (see [unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)). The PL/SQL interpreter (`plsql = "interpreter"`) binds them the same way ([interpreters](../../using/input/interpreters.md)). Java has them in a CHAR and a table of CHAR of the block; not yet a table of CHARF as a whole, a scalar to which a CALL gives a value or of which the database does not tell, and one to which a block may give a value with NLS_LANG in another character set than the database, all refused before the statement ([java.md](../../translation/java.md)). CONNECT takes the user and the password without them. NULL fills a VARCHAR2 with blanks and leaves a CHARF (4-4, 4-8), and STRING and CHARZ get X'00' right behind their text ([texts and NULL](../../using/input/sqlca.md#texts-and-null-in-host-variables)).
- A `PIC N` host variable goes to the database as an NVARCHAR2, as CHARSET_PICN=NCHAR_CHARSET, the default, converts it by the national character set of the server (26, 14.8.5; 12.2, 4.9.6.2, 4-34): each of its characters reaches the database, also one which the set of NLS_LANG does not have, in the interpreter, compiled programs, the interpreter of PL/SQL and Java alike. Refused: a host table of `PIC N` in a block of PL/SQL. What the database gives into `PIC N` comes in the national character set too: SELECT INTO, FETCH, also of a cursor variable at its first FETCH (10.2, 6-25), and RETURNING define the column as national (14.8.5), so no character becomes the replacement of NLS_LANG; refused: a LONG, LONG RAW or CLOB into `PIC N`, a FETCH into `PIC X`, an ANSI descriptor or an SQLDA of a column which another FETCH puts into `PIC N`, a later FETCH of a cursor variable which puts a column otherwise than its first, and CHAR data of an ANSI descriptor by GET DESCRIPTOR into `PIC N` where NLS_LANG lacks characters of the database ([character sets](../../using/input/sqlca.md#character-sets)). Java gives a DATE, RAW, BINARY_FLOAT or BINARY_DOUBLE of a cursor variable the same texts, into `PIC N` and `PIC X`, although the JDBC driver does not define its columns again ([java.md](../../translation/java.md)).
- `CALL "SQLROWIDGET"` also in the default runtime context, as a null address (`NULL` where the dialect allows it, as GnuCOBOL, or `OMITTED`) or 0 `BY VALUE` (G 10.2, 4-27), in the interpreter and compiled programs, not yet in Java ([input.md](../../using/input/sql.md#sqlrowidget)).
- The text of statements goes to the database with its bytes in the character set of NLS_LANG: X'8790' as it is, not as X'81E0' (4-33, GUID-372A5104), for dynamic SQL those of the host variable, for static SQL those of the source. Bytes which are no character are refused; two codes of one character in one text only at a database of the set of NLS_LANG, which keeps them apart. Java does the same where the database has another character set, which converts each code to its character; where it has the set of NLS_LANG, Java refuses a text with such a code, as JDBC takes the text of a statement only as a String ([the same character set as the database](../../using/input/sqlca.md#the-same-character-set-as-the-database)).
- The text of a static statement is not converted from the encoding of the source: with a character other than ASCII it runs only where NLS_LANG has the bytes of the source (JA16SJIS(TILDE) for Shift_JIS, JA16EUC(TILDE) for EUC-JP); it is refused with UTF8 and AL32UTF8 for any source (GUID-E8EED541), with any other set (GUID-50BE1BB8, no page tells what happens) and without NLS_LANG, in the interpreter, compiled programs and Java alike ([input.md](../../using/input/sqlca.md#the-same-character-set-as-the-database)).
- The lines of the source and of the members of `EXEC SQL INCLUDE` (not of copybooks of COPY, GUID-0499C071) are read as FORMAT and IRECLEN of Pro\*COBOL say: with FORMAT=ANSI, the default, only in the format
  FIXED, with FORMAT=VARIABLE (from 11.1 on) in the format VARIABLE, and no text after column IRECLEN; another
  program is not executed. Columns and IRECLEN count bytes of `--encoding` (indirect evidence, decided by the user; an EUC katakana of half width takes two columns, test `pro_cobol_columns_of_euc_and_shift_jis`); a source in UTF-8 has only ASCII from 11.1 on, comments included (GUID-E8EED541). In a block, a character across 6/7, 7/8 or 72/73 and a tab are refused, but not in comment lines after column 7, nor across 11/12 (PCB-00403), nor across 72/73 in an SQL comment (GUID-EA15DD4C; [area ends in a block](../../using/input/procobol-options.md#procobol-block-area-ends)). FORMAT=TERMINAL
  is refused ([COMP5 and FORMAT](../../using/input/procobol-options.md#comp5-and-format); tests `pro_cobol_format_and_ireclen`, `pro_cobol_line_rules_in_include_members` and
  `input_line_problems_by_counting`).
- COMP5=YES, `COMP-5= yes` of the `pcbcfg.cfg` of Oracle on Windows, makes the COMP, COMP-4 and BINARY items which can be host variables COMP-5; COMP5=NO, COMP5 in `EXEC ORACLE OPTION` and scaled binary items with COMP5=YES are refused (Getting Started for Windows 10.2, A96113-04, 2-2; wsr1742952511382; [COMP5](../../using/input/procobol-options.md#procobol-comp5)). The bytes of the SQLCA, ORACA, SQLDA and SQLCODE are refused with COMP5=YES (`UDT053`; cpe1742952510998), and `--unspecified UDT053=unguaranteed` takes COMP-5; with COBSQL they stay COMP. Tests: `comp5_areas_of_sqllib_udt053_cpe1742952510998`, `cobsql_comp5_leaves_the_sqlca_cpe1742952510998`, `comp5_converts_comp_items_a96113_04_2_2`, `comp5_outside_the_declare_section_guid_5ebbe48c`, `comp5_refused_items_wsr1742952511382`, `pro_cobol_configuration_file_of_windows_a96113_04_2_2`.
- The options of the system configuration file (`pcbcfg.cfg`, for 1.8 `pcccob.cfg`, below ORACLE_HOME) and of the file of CONFIG= are read, below those of the project and the command line, in all versions (26, 14.3.1, 14.4.3, 14.8.8; [Configuration files](../../using/input/procobol-options.md#procobol-configuration-files)). Test `pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8`.
- A block of `EXEC SQL` in a copybook of COPY, also of a member, is refused, also one of which [only a part is there or in REPLACING](../../using/input/procobol-options.md#procobol-exec-sql-in-replacing); one which `REPLACE` changes in the program, and a host variable whose entry it changes, are the point `USR013` ([guide](../../using/replace.md#replace-in-exec-sql)). Also refused is a host variable declared there which an SQL statement uses, also one [whose entry is only partly there](../../using/input/procobol-options.md#procobol-host-partly-in-copy), such as `01 name COPY member` with `OLDCOPY` and without it, or in REPLACING, as Pro\*COBOL does not read copybooks; where only VALUE, the period or nothing of the entry is there, that is the point `USQ140`, and a parameter of `WHENEVER ... DO CALL` is no host variable; an item there makes no host name ambiguous where the generated `item IN group` names the entry uniquely for the compiler (README bug 634854; HRLHLHCLANU045F001), and is refused otherwise (GUID-0499C071; 8.1.6, 2-14; 8.0.5, 2-12; [input.md](../../using/input/procobol-options.md#procobol-exec-sql-in-copy), tests `pro_cobol_exec_sql_in_a_copybook_of_copy`, `pro_cobol_host_variables_in_a_copybook_of_copy`).
- An item with `JUSTIFIED` is a host variable from release 12.1 on (release notes of 12.1, bug 9266470), with its text at the left. From 8.0.5 to 11.2 it is refused before the run, with PCB-00214, also in a group which the SQL uses, and as the text of a `VARCHAR` of two items of level 49; 1.8 takes it, as its messages do not have the number ([what to do](../../using/input/sqlca.md#justified-host-variables), test `host_variable_cases`).
- A `COPY` statement in a block of `EXEC SQL` is refused with Db2 too (SC27-8845-02, p. 289), and carried out with OpenESQL (HRLHLHCOMP02; [evidence](../../evidence/sql.md#copy-in-exec-sql)); `COPY` as a word of SQL, as in `LOB COPY`, is no such statement ([guide](../../using/input/procobol-options.md#procobol-exec-sql-in-replacing), test `source_cases`).
- The length field of `EXEC SQL VAR ... IS VARCHAR`, `VARRAW`, `LONG VARCHAR` and `LONG VARRAW` is read and written in the byte order of the machine, as in Method 4 and in the DATA of a `PIC X(n)` of TYPE 9, 15, 94 or 95 in ANSI dynamic SQL (19c, F.1.2, GUID-5EBBE48C); with little-endian rules one in a COMP, BINARY or COMP-4 item is refused (`USQ053`), as is a buffer of `CALL "SQLADR"` beginning with one, and so is a group of another shape than a binary length item followed by the text (`USQ054`, with the rules of IBM and of Micro Focus) ([input](../../using/input/sql.md#exec-sql-var-and-arraylen-of-procobol)).
- With a database a host variable of `EXEC SQL VAR ... IS RAW`, `VARRAW`, `LONG RAW` or `LONG VARRAW` goes as a RAW of its bytes and gets a RAW or LONG RAW column as its bytes, by SELECT INTO, FETCH of a cursor and of a cursor variable, and RETURNING ... INTO, and the bytes which a block of PL/SQL or CALL gives it, also a group of a length item and the data, and so does an item of an ANSI descriptor of TYPE 15, 23, 24 or 95, with DATA or without it, read by GET DESCRIPTOR, and a buffer of an SQLDA of Method 4 of such a SELDVTYP (10.2, Table 4-9 on 4-31; 23, 4.1.2.15, 4.1.2.22), in the interpreter, compiled programs and Java; refused: a FETCH which puts a column into another kind of host variable than another FETCH of the same cursor or cursor variable, one into an ANSI descriptor or an SQLDA from a cursor which another FETCH puts into such a host variable, a host table of `LONG RAW` in a block of PL/SQL, where those of `RAW`, `VARRAW` and `LONG VARRAW` run (Table 6-1 on 6-11; in Java by their elements, not whole), and GET DESCRIPTOR DATA between an item of such a TYPE without DATA and another kind of host variable (`USQ071`) ([input](../../using/input/sql.md#exec-sql-var-and-arraylen-of-procobol)).
- A host table of STRING, VARCHAR or LONG VARCHAR in a block of PL/SQL is a PL/SQL table of VARCHAR2 and one of CHARZ or LONG a table of CHAR (10.2, 6-11, Table 6-1), and a text or element of 32767 bytes comes whole (26, 4.1.2.20). A long element of a table of CHAR with NLS_LANG in another set than the database is refused, and Java refuses a table of CHARZ or LONG. See [interpreters.md](../../using/input/interpreters.md).
- A RAW longer than such a host variable is cut to the bytes which fit, with no error, SQLWARN0 and SQLWARN1 'W', SQLSTATE 01004 and its length in the indicator (10.2, 4-18, 4-19; DBMS=V7 or V8, 7-4), and refused where a text would be (no indicator with MODE=ORACLE, a host table without indicators with DBMS=V7 or V8, a block); a RAW or a text of fewer bytes than a fixed `RAW` or `LONG RAW` is the point `USQ070`, refused at every level (in the interpreter, compiled programs and Java, [input](../../using/input/sql.md#exec-sql-var-and-arraylen-of-procobol)).
- The rest of the data of a `VARRAW` or `LONG VARRAW` after fewer bytes is the point `USQ078`: the interpreter leaves it not known, so a program that uses it ends there; compiled programs and Java refuse the statement. A cut value whose length is too large for the indicator, a 2-byte integer, sets it to -2 (10.2, 4-19, 5-3), and so for an item of an ANSI descriptor (10-12); Java with a database refuses a CHARF bind of more than 32766 characters outside PL/SQL, such as for a LONG, which its JDBC driver does not bind as a fixed CHAR (ORA-17157, measured only for setFixedCHAR). A `VARRAW` group whose length field is 0 is bound in a block in Java as in the interpreter. See [input](../../using/input/sql.md#exec-sql-var-and-arraylen-of-procobol).
- The indicators of Oracle dynamic SQL Method 4 (the addresses in SELDI and BNDDI) are 2-byte integers, 2 bytes apart with `FOR :n`, -2 for a cut length above 32767 (10.2, 5-3, 11-4, 11-8), in the interpreter, compiled programs and Java; one which is a number but no signed 2-byte binary, such as `PIC S9(9) COMP` of the example on 11-18, is refused (`USQ095`), and with little-endian rules one in COMP, which has to be COMP-5 (11-3; `USQ053`) ([input](../../using/input/sql.md)).
- The numbers, indicators and lengths of `SET` and `GET DESCRIPTOR` can be COMP-5 as well as COMP (10.2, 10-4, Table 4-6 on 4-12; 19c, F.1.2, GUID-5EBBE48C), in the interpreter, compiled programs and Java; an item without a sign is refused (4-13) ([input](../../using/input/sql.md#descriptors-of-procobol)).
- A number goes into a COMP-5 host variable by its bytes, not its PICTURE, with the rules of Micro Focus too: 32767 into `PIC S9(4) COMP-5` (10.2, 4-5, 4-31; HRLHLHCLANU943), in the interpreter, compiled programs and Java, and into COMP under NOTRUNC (HRCDRHCDIR73), not in Java; COMP cut to its PICTURE is the point `USQ097`: refused by default, whole with a warning at `unguaranteed`. An item without a sign takes 0 to 65535 in 2 bytes and 0 to 4294967295 in 4 (readme of Pro*COBOL 8.0.5, w28.htm) ([input](../../using/input/sql.md#numbers-in-binary-host-variables-of-procobol)).
- A FETCH of Oracle dynamic SQL Method 4 which cuts a text sets SQLWARN0, SQLWARN1 and SQLSTATE 01004 (10.2, 8-9), in the interpreter, compiled programs and Java; without an address in SELDI it is refused or cut as for a host variable without an indicator (4-20, 5-5, 7-4), and a NUMBER is written shorter, not cut (12.2, 4-8) ([input](../../using/input/sql.md)).
- A VARCHAR which a block of PL/SQL or CALL (INTO too) gives a value longer than its length field was before, within its declared length, is the point `USQ096` (10.2, 6-1, 6-8, 6-16): refused by default, whole with a warning at `unguaranteed`, in the interpreter, compiled programs and Java. Move the declared length to the length field before the statement, as the guide says ([input](../../using/input/interpreters.md)).
- A `CALL` in dynamic SQL gives its values back to the host variables of `USING`, by `EXECUTE`, `EXECUTE IMMEDIATE` and `OPEN`, as that of `EXEC SQL` (10.2, 6-16, 9-22, 11-22), with a database, the interpreter of PL/SQL and answers, in `run`, compiled programs and Java. A host variable which a block or `CALL` only reads, or gives to a parameter IN, keeps its text and its indicator. Not yet: what a `CALL` gives into a descriptor or an SQLDA (9-23), refused before it runs, and in Java a `PIC X` with PICX=CHARF for a parameter OUT; a `CALL` whose text has a function which only SQL has, as `DECODE`, is refused before it runs where the database must tell its parameters, with `CASE` as the remedy ([a prepared CALL](../../using/input/databases.md#procobol-prepared-call)).
- `PREPARE` has the database parse the text: its errors, such as -900 or -942, are those of `PREPARE`, EXECUTE and OPEN after it give -1003, and a data definition statement without place-holders runs at `PREPARE`, a second EXECUTE of it being the point `USQ122`; a statement at another connection than its `PREPARE` is the point `USQ126`, and one which is no query after a COMMIT with MODE=ANSI `USQ127`, and one executed again with RELEASE_CURSOR=YES from 8.1.6 on `USQ129`; EXECUTE of a query is the point `USQ133`, and EXECUTE with host tables beside single items `USQ134`; the host variable without its colon and the statement without quotes work (9-14, E-55) (10.2, 3-6, 9-3, 9-10, 9-4, 9-14; Database Error Messages 19, 72-14; Precompilers 1.8, ch. 10), in the interpreter, compiled programs and Java, where it needs the packages DBMS_SQL and DBMS_UTILITY: [PREPARE](../../using/input/databases.md#prepare).
- Dynamic SQL: `INTO DESCRIPTOR` of `EXECUTE` and `OPEN` gets what `RETURNING` of one row gives, by `REF DATA` (10.2, 10-14, 10-17, 10-18), not yet with `FOR n`; errors of descriptors are SQL-02145 to SQL-02148 and SQL-02150 (Database Error Messages 19, 154-7); DESCRIBE INPUT or OUTPUT above WITH MAX is the point `USQ161`, and a name of Method 4 longer than MAX-VNAMEL is cut, its length table being `USQ160` where CUR-VNAMEL is read; each appearance of a place-holder in a dynamic block takes its own host variable (10.2, 9-22), and another number of them is the point `USQ123`, one host variable for two to which the block gives different values `USQ125`; GET DESCRIPTOR above WITH MAX is the point `USQ124`; `WITH HOLD` of a cursor which `CURRENT OF` names is refused (10.2, 3-16, 3-11); all in the interpreter, compiled programs and Java: [descriptors](../../using/input/sql.md#descriptors-of-procobol).
- `SELECT_ERROR` entered inline holds for the statements after it (10.2, 14-7, 14-27). Refused before the run: a cursor used before its `DECLARE` (5-10), names of cursors with the same first 31 characters (5-9), `WITH HOLD` with `FOR UPDATE` (3-11), `AT` a name without `DECLARE DATABASE` (3-5), `RELEASE` with `ROLLBACK TO` or `FORCE` (3-14, E-57): [what has to be declared first](../../using/input/sql.md#what-has-to-be-declared-first-in-procobol).
- `OPEN` of a cursor of a prepared statement which is no query executes it, as in Sample Programs 10 and 12 (10.2, 11-22), in the interpreter, compiled programs and Java; a FETCH then is refused: [OPEN](../../using/input/databases.md#open-of-a-statement-which-is-no-query).
- With a database an error in a row of host tables leaves the rows before it, counted in SQLERRD(3) (10.2, 7-6, 8-6); a number too large for its host variable is an error, ORA-01455, ORA-01457, ORA-24353 or ORA-01426 by its USAGE and SIGN (4-31, 8-24; [numbers](../../using/input/sqlca.md#numbers)), a text of digits goes into a number, and one which is none, or a DATE, is an error (ORA-03400, ORA-00932; 4-31), and SQLWARN2, SQLWARN3 and SQLWARN5 are set (8-9), in the interpreter, compiled programs and Java. OPEN fetches rows ahead as PREFETCH says, 1 by default from 8.1 on, so that an error of the first row comes at OPEN (10.2, 5-13, 14-26; `USQ121` where the number is not told), but none of a cursor FOR UPDATE (3-16). Single flags after UPDATE and DELETE without WHERE, after a group function in a statement which changes rows and after a block which compiles something with errors are the point `USQ115`; more host variables than columns (`USQ116`) and the FETCH after a number too large (`USQ117`) are refused ([input](../../using/input/sqlca.md#warnings-and-cut-text)).
- A NUMBER of 39 or 40 digits (SQL Language Reference 10.2, 2-10), as 1 / 3 and most results of AVG have, goes into COMP, COMP-5, COMP-3 and DISPLAY as any number with more decimals than the item: cut in COMP, COMP-5, COMP-3 (10.2, 4-5) and DISPLAY with `SIGN LEADING SEPARATE`, rounded in the other forms of DISPLAY (measured with Oracle Database Free 23.26.4), by every way a value comes but a block; into COMP-1 and COMP-2 as the binary number which the client of Oracle makes of it; into `PIC X`, `VARCHAR`, NUMBER and VARNUM it is refused, not supported yet ([numbers](../../using/input/sqlca.md#numbers)), in the interpreter, compiled programs and Java. A block rounds what it gives to COMP-3 and DISPLAY. A number below 0 of a query for a DISPLAY item without a sign is ORA-24355; for COMP-3 it is refused. A DECIMAL of an SQLDA whose format has fewer decimals than the number is the point `USQ128`, refused by default (11-14 against 4-5). A COMP-1 or COMP-2 gets the binary number of the client of Oracle, which is often not the nearest one (measured with Oracle Database Free 23.26.4).
- `CREATE PROCEDURE`, `FUNCTION`, `PACKAGE`, `TRIGGER`, `TYPE` and their bodies run static and by dynamic SQL, in the interpreter, compiled programs and Java. A static `CREATE PROCEDURE`, `FUNCTION`, `PACKAGE` or `PACKAGE BODY` which does not compile gives SQLWARN0 and SQLWARN5 'W' and SQLSTATE 01000, with SQLCODE 0 (10.2, 6-16, 8-9). After another statement with that warning of the database, the dynamic ones included, the program stops unless `USQ120=measured`. `:NEW` and `:OLD` of a trigger go by EXECUTE IMMEDIATE and PREPARE only: [stored subprograms](../../using/input/sql.md).
- ◐: a block of PL/SQL runs by the database, by its answer, or with `plsql = "interpreter"` by the
  [interpreter of PL/SQL](../../using/input/interpreters.md#the-interpreter-of-plsql) of Oracle 19, 21, 23 or 26, which does part of
  the language yet; its statements of SQL go to the database, or get the answers of the description. Some statements
  are [refused](../../using/input/sql.md#statements-of-procobol-which-are-refused).
  It counts the bytes of CHAR and VARCHAR2 in the database character set: AL32UTF8, UTF8, US7ASCII, JA16SJIS, JA16EUC and
  their TILDE forms; a database in another set is refused before a block (PL/SQL Language Reference 23, 3-1, 4-23).
  A text bind variable, and an element of a host table, has the bytes which Oracle Database Free gives PL/SQL at a database in
  AL32UTF8 or JA16SJIS, for each NLS_LANG, by its value and its declared length; a value of more than 32767 bytes, a LONG for
  Oracle, is refused before the block; at a database in another set a block which may give it a value is refused, and a value which Oracle would cut
  without an error is the point USQ056. With `plsql = "database"` a value which comes back as long as a cut one is
  the point too, after the block, in Java as well. With a database a text bind is sized to its value, so a host value longer than 8191
  characters goes to the database and only Oracle's own limits are left, in run and Java; Java refuses as not yet a text of more
  than 32767 bytes in a block or CALL and a PIC N of more than 32764 bytes of UTF-8, and a PIC N of more than 16383
  characters, whose JDBC result depends on whether Oracle shares the cursor, while that of run does not,
  a CHARF of more than 32767 bytes in a block or CALL, and a text which grows over 32767 bytes in the database character set.
  An expression with a text bind has the same limit in Java as in run, inside a block too, but for a few which Java refuses. A CALL given more than PL/SQL has is
  refused as not supported, saying so, in run and Java.
  An element of a host table of VARCHAR2 in a block goes with up to 32767 bytes, in run and Java; a longer one is refused before
  the block. One which comes back as long as a cut one is USQ056 too, and a national bind
  variable so long is the point USQ068, in every character set; Java sizes the local variables of texts in its blocks as
  PL/SQL has them through OCI, also in the same set.

Details: [compatibility-notes.md](../compatibility-notes/procobol.md#note-17).

¹⁸ The versions differ: 8.0.5 has no LOBs, contexts or ANSI dynamic SQL, 8.1.5 no threads (`ENABLE THREADS`
came with 8.1.6), and from 11.1 on `COMMON_PARSER=YES` refuses a host variable without a colon in `INTO`;
FORMAT=VARIABLE came with 11.1 and is refused before it (Programmer's Guide 11.1, 14-17).
An option of a later release is refused: PREFETCH before 8.1 (9.2, xli), CHARSET_PICX and CHARSET_PICN before
10.2, DB2_ARRAY, FILE_ID, IMPLICIT_SVPT, MAX_ROW_INSERT, OUTLINE, OUTLNPREFIX, PICN_ENDIAN, RUNOUTLINE and
STMT_CACHE before 11.1, CWH_SQL99 before 11.2, the PLAN_ options and MEMFORPREFETCH before 12.1 (test
`options_by_release`).
From 11.2 on ROLLBACK closes cursors WITH HOLD too, unless CWH_SQL99=NO; before 11.2 they stay open
(11.2, What's New xxvii; 26, E.14; tests `cwh_sql99_rollback_closes_held_cursor`, `pro_cobol_release_of_the_command_line`).
Details: [compatibility-notes.md](../compatibility-notes/procobol.md#note-18).

OpenESQL, the precompiler of Micro Focus, is chosen with `sql = "openesql"` (`--sql openesql`); its SQL is
parsed whatever `--sql` says.

| Precompiler | Version | Syntax after | Strict mode | Reserved words | Running | Reference |
| --- | --- | --- | --- | --- | --- | --- |
| OpenESQL (Micro Focus) | Visual COBOL 11.0; the diagrams of Visual COBOL 3.0 to 12.0 and Enterprise Developer 2.1 to 12.0 | manual ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ with `sql = "openesql"` or the directive `SQL`, with the answers; ◐ ¹⁹ with a database through ODBC | ✔ 埋め込み SQL 文, Japanese HTML ([reference](../../../reference/README.md)) |

¹⁹ Each statement of 埋め込み SQL 文 (HRDBRHESQLOE01) is parsed with the formats and examples of its pages (test
`openesql`), and with `--strict` checked against their syntax diagrams in every version (87 specs), their keywords reserved as names in SQL
(test `diagrams_of_open_esql`); the statements of other precompilers, as `VAR` and `ARRAYLEN`, are reported
(test `other_precompilers_in_open_esql`). The statement prefixes of Enterprise Developer (omn1742951800388) are parsed: `[NOPLAN]` runs as the statement without it, `[MAINFRAME]` and `[NODIALECT]` are refused, and strict mode reports each (test `statement_prefixes_of_open_esql_omn1742951800388`). With `sql = "openesql"` or the directive `SQL` they are executed with the answers of the
description; what the pages leave open is refused. With the cargo feature `odbc` and `[database]` of an ODBC kind,
CONNECT (bcj1764777205979), DISCONNECT (iij1742952484981), COMMIT, ROLLBACK, AUTOCOMMIT (HRDBRHSQLO06), SELECT INTO, the statements which change rows or definitions, and
forward cursors run on the database, with SQLCODE from the SQLSTATE of the driver (fne1742952527671); checked with
PostgreSQL 16 and psqlODBC (`tools/odbc-test.sh`). The kinds of SQL Server, MySQL and Db2 are read but not checked
against a database, by decision. Changes which no COMMIT ended at the end of a run, at DISCONNECT or at CONNECT RESET are the points
`USQ055` and `USQ058`; what PostgreSQL did not write is no change. The data types `SQL [TYPE] [IS]` of text, dates and times, the `-RECORD` groups included, are host variables ([openesql.md](../../using/input/openesql.md#sql-types-of-text-dates-and-times)), with the points `USQ135` and `USQ136`; a cursor of a prepared statement can have `FOR READ ONLY` or `FOR UPDATE` (vrs1742952484075). Dynamic SQL with host variables runs too (PREPARE jmt1742952515913, EXECUTE xhp1742952515067, EXECUTE IMMEDIATE ezh1742952515167), also calls of stored procedures in braces (cdz1742952471651), with what its pages leave open as the points `USQ063` to `USQ065`, and so do DESCRIBE, its forms SELECT LIST FOR and BIND VARIABLES FOR, DESCRIBE CURSOR (elf1742952514882), PREPARE INTO and USING DESCRIPTOR (HRDBRHESQL0C, HRDBRHESQL18, BKDBDBDATAS019), with the points `USQ074` and `USQ075`; the items behind an SQLDA are COMP-5, or COMP with 8192 and 4096 in SQLTYPE (cck1742952470485; [order of bytes](../../using/input/openesql.md#sqlda-order-of-bytes)); the length for SQLTYPE 448 and 456 (449 and 457 with an indicator) is COMP-5 from Server Express 2.0 on, and is the point `USQ143` before Server Express 2.0, without a release of Micro Focus and with 8192; SQLTYPE 454 and 455 are fixed-length character items as 452 and 453 are. So do `SET CONNECTION` (yfj1742952516683; a name of no connection is the point `USQ072`), `SET OPTION` with all options of its page (zao1742952516965; what it leaves open are the points `USQ098` to `USQ100` and `USQ102`; `HOST` where the driver has a keyword for it, `DETECTDATE SERVER` where the driver has `SQLDescribeParam`), `SET :h = CURRENT CONNECTION` and `CURRENT DATABASE` (dvh1742952516867; `OPTION` is the point `USQ091`), `SET TRACELEVEL`, which writes no trace and warns of it (dkf1742952517148), `GET DIAGNOSTICS` (ykl1742952515265; what its page leaves open are the points `USQ092`, `USQ094` and `USQ101`), and cursors with the type and concurrency of DECLARE CURSOR or BEHAVIOR which the driver takes (with psqlODBC `STATIC` and `KEYSET`, `OPTCC`; where the driver supports several, the choice of `SCROLL` and `OPTIMISTIC` is the point `USQ079`), with `FETCH NEXT`, `PRIOR`, `FIRST` and `LAST` (wyi1742952484157, HRDBRHSQLO08), and positioned `UPDATE` and `DELETE` (bmh1742952517431, fut1742952514698), also in dynamic SQL. So do host tables of INSERT, a searched UPDATE or DELETE, SELECT INTO, FETCH NEXT and EXECUTE of a prepared INSERT, UPDATE or DELETE, with `SQLERRD(3)` the rows of each FETCH (HRDBRHESQL0K, HRDBRHESQL0T, HRDBRHESQL0I, xhp1742952515067, BKDBDBHOSTU002), COMP-1 and COMP-2 as `SQL_REAL` and `SQL_DOUBLE` (hexadecimal ones as `SQL_DOUBLE`) and binary columns (uie1742952528511, GUID-54084BF1), `SQL TYPE VARBINARY` and `LONG-VARBINARY` host variables and a level 49 group which gets a binary column (GUID-B5BE97B5, GUID-03F56450, tvg1742952540748; a binary column gets the bytes of a level-49 group from dynamic SQL and with ALLOWNULLCHAR; from another static statement that is the point `USQ110`, and where the type of the parameter is not known text goes as VARCHAR from a static statement and is the point `USQ113` from the others), and texts cut with `SQLWARN1` (iaf1742952518103), also with `FOR :n`, with what the pages leave open of them as the points `USQ081` to `USQ084` and `USQ086` to `USQ090` (`USQ085` is retired; `USQ086` takes 0 and 00000 at `unguaranteed`; `USQ090`: a host table in USING of OPEN, with a database or without) and `USQ103` (`FOR` of 0 or less). So do `CALL` and `EXECSP` of stored procedures (iaq1742951816041, gmc1742952483983), also with host tables, their result sets by a cursor, with `GET NEXT RESULT SET` (yiw1742952217328, qez1742952484255; a result set without a cursor is the point `USQ112`, `CLOSE` of a call which gives other than one row for what comes back `USQ114`; of several routines of PostgreSQL the one which it chooses by the types), and the connection of `INIT` at the start (ibk1742952485065; one which fails is SQLCODE -1, hqm1742952528237; `INIT` of a later program is the point `USQ111`). `CALL` in dynamic SQL, host tables of other statements, `WHERE CURRENT OF` in dynamic SQL and Java are not yet
([openesql.md](../../using/input/openesql.md#what-runs-through-odbc)). Details:
[compatibility-notes.md](../compatibility-notes/procobol.md#note-19).

<a id="cobsql-of-micro-focus"></a>

#### COBSQL of Micro Focus

`PREPROCESS(cobsql)` (short `P(cobsql)`) is read and its options are checked, and its programs run as programs of Pro\*COBOL, except those listed below as refused. With it the Micro Focus compiler runs Pro\*COBOL itself while it compiles, so that a program of Oracle carries its precompiler in a `$SET` line. The manuals describe most of what running such a program as `sql = "oracle"` needs, but leave some points open. The search and the open points are in [evidence.md](../../evidence/sql.md#mf-cobsql).

What is done (tests in `crates/cobaltite-rules/tests/cobsql.rs` and `crates/cobaltite-interp/tests/cobsql.rs`):

- The directive is split as the page says: options of COBSQL up to END-COBSQL, END-C or END, options of Pro\*COBOL up to ENDP, and directives of the compiler before the directive and after ENDP. Without ENDP COBSQL takes the rest, which then does not reach the compiler. Tests `cobsql_end_markers`, `cobsql_without_endp` (qfm1742952511753).
- `NAME=value` is read in a `$SET`, also with values and names of more than one token (`csqlt=oracle8`, `declare_section=yes`); before, such a line was left out without a word. A `$SET` that the grammar still cannot read is kept as text and refused as not understood, never dropped. Where no PREPROCESS(cobsql) takes `NAME=value`, it is refused as not understood; for GnuCOBOL this is what cobc 3.2 does ("syntax error, unexpected =" with `-std=default` and `-std=mf`, [evidence.md](../../evidence/sql.md#mf-cobsql)). Tests `cobsql_options_with_values_are_read`, `cobsql_values_of_more_tokens`, `unreadable_set_is_refused`, `name_equals_value_in_set_of_gnucobol`.
- The short names CSQLT, CST, CSP, DEB and DIS, with NO where the page of the option has it (`cobsql_short_names`, vso1742952352784).
- COBSQLTYPE: ORACLE, ORACLE8, none, or a wrong value choose Oracle; only the last one counts, and a wrong last one is kept for the remark of CSQL-I-003. ORA and ORA8 count as wrong values, as the page lists only ORACLE, ORACLE8, SYBASE and INFORMIX-NEW, although the example of PREPROCESS(cobsql) writes `csqlt=ora` and Oracle's guide `CSQLT=ORA8`; they still choose Oracle. SYBASE and INFORMIX-NEW are refused, as their precompilers are not here. Tests `cobsql_type_chooses_oracle`, `cobsql_last_type_counts`, `cobsql_sybase_informix_refused` (pbg1742952534367, xqe1742952536056, qfm1742952511753).
- The options between END-C and ENDP are checked as `--precompiler-option` is ([input.md](../../using/input/procobol-options.md#options-of-procobol)), so that COMP5=NO, FORMAT=TERMINAL, unknown options and PREFETCH of 10000 to 65535 are refused; an option of a later release is refused where the release is known. Tests `cobsql_options_reach_pro_cobol`, `cobsql_prefetch_range_and_abbreviations` (qfm1742952511753).
- Options that do nothing here, as they only change listings, messages, debug files or the build: DEBUGFILE, DISPLAY, HSFTRACE (SMFTRACE), KEEPCBL, SQLBGP, SQLDEBUG, STOPCHK, TRACE, VERBOSE, and BELL, BRIEF, CONFIRM, LIST, WARNING. Refused: XAID (Enterprise Server), NO forms that the pages do not have, LIST and WARNING with `=` (ysj1742952534248 shows none), and anything else. MAKESYN and KEEPCOMP are kept for the conversion to COMP-5. Test `cobsql_options_which_do_nothing`.
- CSTOP and CSP are taken on Windows and change nothing there: the module they load rolls back when the program ends abnormally (kzt1742952534548), and every way of running a program here already does that rollback. On UNIX they are refused, in each form, as the Comments of the page say "This directive is not available on UNIX"; where the rules do not tell the platform they are refused too, with how to set it.
  - Oracle rolls back what a program that "terminates unusually" did not commit (Pro\*COBOL Developer's Guide 26, 3.5, 3.6, 3.9). With the database, `run`, compiled programs (ODPI-C) and Java (JDBC) never commit at the end; the description keeps nothing after the run.
  - The platform comes from `platform` in a rule file; `cobsql_cstart_cstop_by_platform` (interp) tests the refusal where the program is checked.
  - Tests: `cobsql_cstop` (rules: Windows, UNIX, no platform); `cobsql_cstop_kzt1742952534548` (`sql/cases.rs`, so Java too, with the description); `cstop_abnormal_end_rolls_back_kzt1742952534548` (CLI `tests/oracle.rs`, with the database and the platform Windows: after a run-time error, a refusal and STOP RUN without COMMIT, in `run`, compiled and Java, the row is gone and the table can be locked at once; after a COMMIT the row stays).
- CSTART and CST are likewise taken on Windows, where they do nothing, as they only change how the program is linked and loaded (zir1742952510930), and refused on UNIX in each form and where the rules do not tell the platform, as the Comments of their page say "This directive is not available on UNIX" (ozg1742952534466). Tests `cobsql_cstart` (rules: Windows, UNIX, no platform), `cobsql_cstart_cstop_by_platform` (interp), `cobsql_cstop_kzt1742952534548` (`sql/cases.rs`, Java too).
- `==` (as in `csqlt==ora`) is refused: the pages show it only in `cob` command lines on UNIX.
- The directive chooses Pro\*COBOL before the source is parsed, as `--sql oracle` does, in the CLI and in projects (`Project::settings_for`, which the desktop application uses too: its editor only shows the file as it is saved; the LSP, see below). Its options between END-C and ENDP become the lowest level of the options for Pro\*COBOL (qfm1742952511753). Tests `cobsql_pre_scan_of_the_start`, `cobsql_chosen_before_parsing`, `cobsql_options_named_twice`, `cobsql_pre_scan_bytes_and_formats`, `cobsql_with_nopreprocess` (rules), `cobsql_chooses_pro_cobol`, `cobsql_conflicts`, `cobsql_in_free_format_by_directives`, `cobsql_of_unsaved_text` (project), `cobsql_chooses_pro_cobol` (CLI `tests/input.rs`), `cobsql_of_unsaved_text` (LSP `tests/server.rs`).
  - Where it is looked for: the directives from outside the source first (`--directives`, `cobol.dir`, `directives` of a project), then the `$SET` lines at the start of the source, as the compiler takes them (GUID-BC811861 of Visual COBOL 8.0). SOURCEFORMAT of the outside directives tells how the first lines are read, and a `$SET` with SOURCEFORMAT how the next ones are; SOURCEFORMAT in a literal counts for nothing. The `$` is in column 7 in fixed and variable format (HHBUCHCOMP08 of Visual COBOL 11.0); in free format only column 1 counts. Columns are bytes, as Micro Focus counts them, so in fixed format the text ends at byte 72.
  - Where the look ends: at the first line that is not blank, a comment, `$SET` or `$DISPLAY`. So a `$SET` in the program, in a copybook, or after `$IF` or `>>` does not choose Pro\*COBOL; such a program is refused where its directives are checked.
  - Refused: `--sql` of another precompiler, `none` too; `sql` of another precompiler than `none` in a project, as `none` is the default there, which a proposed `cobaltite.toml` writes too. An option for Pro\*COBOL named both between END-C and ENDP and in `--precompiler-option` or `precompiler-options`, as no page tells which counts (DEFINE may be in both, as each adds a symbol, Pro\*COBOL 26ai, 14-14). NOPREPROCESS with the directive, before or after it: it cannot be in `$SET` ("$SET: No (with NOPREPROCESS)", HRCDRHCDIR56 of Visual COBOL 11.0, and cyadir of Server Express 2.0), and no page tells what it does with PREPROCESS(cobsql) from outside the source. In the CLI, sources of which some have the directive and some do not, or which pass other options, as the precompiler is chosen once for all sources given (a project chooses it for each file).
  - A project gives such a file settings with the reason in `refused`; reading the file with them fails with it, in the CLI, the LSP and the desktop application alike (`cobaltite_backend::session::options`).
  - The LSP takes the directive from the text in the editor, not from the file as it is saved (`Project::settings_of_text`), so a `$SET P(cobsql)` added or taken out counts before it is saved. Tests `cobsql_of_unsaved_text` (project, LSP).
    - Its lines are taken as the bytes they have in the encoding in which the file is read, so that columns are bytes as in the saved file. That is the encoding of the file's `[[override]]` if it has one, else that of the project, and UTF-8 where the saved file begins with the byte order mark of UTF-8 (GUID-8D8BB85B). Text that begins with U+FEFF while the saved file has no mark is read in the encoding of the file, as it is parsed. In ISO-2022-JP, whose codes depend on the escape sequences before them, the known start of a line is encoded as a whole. A kanji (two bytes of ASCII after ESC $ B) or an escape sequence across columns 72 and 73 is refused, in the saved file and in the editor, as a character across them is in the other encodings (tests `cobsql_pre_scan_in_iso_2022_jp_columns_72_and_73_hhbuchcomp08`, rules; `cobsql_of_unsaved_text`, project). A `COBALTITE_ENCODING` that names no known encoding, where the project gives none, is refused.
    - A character that more than one code of the same length stands for (Ⅰ, ≒ or ∵ in Shift_JIS) is taken as the code its encoder gives, which decodes to it again.
    - A character whose bytes are not known (the U+FFFD an editor shows for bytes that are no character, one the encoding does not have, one whose codes differ in length) is refused only where it changes what is found: in columns 1 to 6 of fixed and variable format, as column 7 is then not known, and in the text of a line of directives up to its end (column 72 in fixed format). In a comment line, after column 72, in the line that ends the look, or in a file without directives it does not count.
- A program with the directive runs as a program of Pro\*COBOL with the options between END-C and ENDP, unless it is refused below: tests `cobsql_without_binary_items_runs` (interp) and `cobsql_runs_with_its_options` (CLI, against a description: END_OF_FETCH=100 gives SQLCODE 100 for no row) and `cobsql_end_of_fetch` (sql/cases.rs, so Java runs it too and gives the same). Refused: an item of USAGE COMP, COMP-4 or BINARY in any section and in copybooks (`cobsql_comp_items_refused`, `cobsql_items_in_copybooks`); NOMAKESYN and KEEPCOMP (`cobsql_keepcomp_nomakesyn_still_refused`); outside SQL statements, the bytes of any item of the SQLCA or ORACA that holds a binary item (the areas, SQLERRM: MOVE, DISPLAY, REDEFINES, reference modification), and any SQLDA, while binary fields are read by value; no page gives a SQLCA of COMP-5 for COBSQL to take instead (`cobsql_sqlca_bytes_refused`). See the next paragraph for why.
- Where the directives of the parsed source are checked, PREPROCESS(cobsql) gets its own reason, in place of the general one, when the look before parsing did not find it: in a copybook, after `$IF` or `>>`, after the first line of the program, or with its `$` elsewhere than in column 7, where "the $ character must be in column 7" (HHBUCHCOMP08 of Visual COBOL 11.0; in free format only column 1 is taken; inside the program it is already refused as a directive allowed only before it, HRCDRHCDIR56). It is refused too where Pro\*COBOL was not chosen. As a check, the directive as the parsed source gives it must be the one read before parsing; both use one rule for the column of the `$` (`cobsql::dollar_column`). COBSQL is set on the first line of the program or outside it (vpw1742952351254). Tests `cobsql_found_late` (interp) and `cobsql_chooses_pro_cobol` (CLI, the copybook).
- Nested programs, classes and methods with the directive are refused: COBSQL does not take object-oriented or nested programs (COBSQL (Known Issues), qzy1742952329320; pda1742952467598). Test `cobsql_refused_programs`.
- Refused with the directive, each with its page (`crates/cobaltite-semantics/src/cobsql.rs`, test `cobsql_refused_items_and_lines`): the format FREE (CSQL-F-047, zak1742952538582); outside copybooks, what Pro\*COBOL 8 and later reject: pointer items, level-88 items, external-form items, the Local-Storage and Thread-Local-Storage Sections (usv1742952511467; only the copybooks of COPY are exempt, as Pro\*COBOL opens the files of EXEC SQL INCLUDE, test `cobsql_items_in_copybooks` of the CLI); in the Data Division, comments starting with `*>` and SQL statements without a period (wsr1742952511382); an embedded SQL statement with text in columns 73-80 and no period, as Pro\*COBOL then comments out the next line (CSQL-W-040, qzy1742952329320). Pro\*COBOL alone ignores columns 73-80 ("columns 73 through 80 are ignored", Pro\*COBOL Programmer's Guide 8.0.5, 3-2), so this last rule holds only with COBSQL. A `cobsql.dir` in the folders of the directives (the current one, then that of the COBOL system) is refused, as it is not read here (vpw1742952351254, test `cobsql_dir`). The "constants in a Value clause" of the same page are not explained; literals cannot be meant, as the host variables of Oracle's guides have VALUE literals, so both names of constants (level 78) in a VALUE clause and level-78 definitions are refused outside copybooks ([evidence.md](../../evidence/sql.md#mf-cobsql), test `cobsql_constant_in_value_refused`).
- A wrong value of the last COBSQLTYPE gives the remark of CSQL-I-003 (xqe1742952536056) as lint rule `SQL007` (`lint.sql.cobsql-type`, [lint.md](../../using/lint.md)); ORA and ORA8 get it too, as the page of COBSQLTYPE (pbg1742952534367) does not list them. Test `cobsql_wrong_type_remark`.

<a id="cobsql-comp-items"></a>
Binary items under COBSQL: no page describes the conversion to COMP-5 exactly enough to implement it, but every page limits it to items of USAGE COMP, COMP-4 and BINARY. So only programs that have such an item are refused, and every other program runs as plain Pro\*COBOL. A converted item is stored in machine order, so the program sees other bytes in REDEFINES, group moves and records. The search is in [evidence.md](../../evidence/sql.md#cobsql-comp-items).

- The pages disagree on what is converted:
  - all COMP and COMP-4 items of Working-Storage (MAKESYN, fcx1742952535182, Visual COBOL and Enterprise Developer 3.0 to 12.0);
  - "all variables (not just host variables) defined as COMP or COMP-4", while the same page gives NOMAKESYN as the default (Server Express 4.0 SP2, `dbcsql.htm`);
  - all COMP, BINARY or COMP-4 items with DECLARE_SECTION=NO (wsr1742952511382); BINARY items with `comp5=yes` (znh1742952511316);
  - "All COMP data items (if they are potential host variables)" with COMP-5=yes (Pro\*COBOL Getting Started for Windows 10.2, A96113-04, 2-2).
- Why the bytes differ: "MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)". Hence the compiler directive `MAKESYN "COMP-5" = "COMP"`, which with COBSQL "is provided automatically" (Pro\*COBOL Developer's Guide 26ai, G44201-03, F.1 and F.1.2).
- Without the conversion (NOMAKESYN, or KEEPCOMP) COMP host variables "are incompatible with the native byte order expected by Oracle" on x86 (wsr1742952511382; vue1742952535100). Such programs are refused too.
- The SQLCA, ORACA and SQLDA copybooks have COMP items (Server Express 4.0 SP2, `dbcsql.htm`). Reading their fields by value gives the same values; a program that uses their bytes has to be refused too.
- No page converts COMP-5 or any other usage. COMP5=YES between END-C and ENDP or in the `pcbcfg.cfg` of Pro\*COBOL is taken and COMP5=NO refused, with COBSQL and without it ([COMP5](../../using/input/procobol-options.md#procobol-comp5)).

What the manuals say (Visual COBOL 12.0 for Visual Studio, in English, unless another is named):

- Syntax: `{PREPROCESS | P}(cobsql) [COBSQL options] END-C [precompiler options] ENDP [compiler directives]`. What is before END-C goes to COBSQL, what is between END-C and ENDP goes through COBSQL to the precompiler, and what is after ENDP to the compiler. END-COBSQL, END-C and END all end the COBSQL options. Without ENDP, COBSQL takes the directives that follow, which then do not reach the compiler (PREPROCESS(cobsql), qfm1742952511753; vso1742952352784). Example: `p(cobsql) csqlt=ora makesyn end-c xref=yes mode=ansi endp list()`.
- The precompiler: `{COBSQLTYPE | CSQLT}={ORACLE | ORACLE8 | SYBASE | INFORMIX-NEW}`, default ORACLE8; ORACLE and ORACLE8 both mean Oracle 8 and later (COBSQLTYPE, pbg1742952534367). A value that is missing, wrong or obsolete makes COBSQL use Oracle. CSQL-I-003 is shown when the last COBSQLTYPE has a wrong value, so only the last one counts (xqe1742952536056). Oracle's own guide writes `CSQLT=ORA8`, and ORACLE or ORA before Pro\*COBOL 8.0 (Pro\*COBOL Developer's Guide 26ai, G44201-03, F.1.4).
- Where it is set: a `$SET` on the first line of the program (column 7 in fixed format), the command line, `cobol.dir` or a user directives file (everything up to ENDP on one line), or `cobsql.dir`, which COBSQL looks for in the current directory and then along COBDIR (Setting the COBSQL Preprocessor and Compiler Directive Options, vpw1742952351254).
- COBSQL options (vso1742952352784), with the short names it gives: COBSQLTYPE (CSQLT), CSTART (CST), CSTOP (CSP), DEBUGFILE (DEB), DISPLAY (DIS), END-COBSQL, HSFTRACE, KEEPCBL, KEEPCOMP, MAKESYN, SQLDEBUG, STOPCHK, TRACE, VERBOSE, XAID. The editions for Eclipse also have SQLBGP, for the background parsing of remote projects (Enterprise Developer 12.0 for Eclipse, oxs1742952535268). The compiler also passes BELL, BRIEF, CONFIRM, LIST and WARNING to COBSQL, wherever they stand (COBOL Directives, ysj1742952534248).
- Binary items: without MAKESYN or NOMAKESYN, all COMP and COMP-4 items of Working-Storage become COMP-5. MAKESYN converts only those in a Declare Section, and NOMAKESYN none. KEEPCOMP keeps COMP and wins over the other two (MAKESYN, fcx1742952535182; KEEPCOMP, vue1742952535100). NOMAKESYN is not to be used on x86 (Migration and Development, wsr1742952511382). The pages leave these points unclear:
  - With DECLARE_SECTION=NO, the default, Oracle converts all COMP, BINARY and COMP-4 items to COMP-5. DECLARE_SECTION=YES or MODE=ANSI limits the conversion to the Declare Section, and so do COMP5=NO with MAKESYN (wsr1742952511382).
  - With `comp5=yes`, BINARY items are converted too (Oracle Considerations, znh1742952511316).
  - Oracle's guide says that with COBSQL the directive MAKESYN "is provided automatically" (Pro\*COBOL 26ai, F.1), while the page of MAKESYN (fcx1742952535182) says that by default neither MAKESYN nor NOMAKESYN is set.
- Programs it does not take: object-oriented and nested programs (COBSQL (Known Issues), qzy1742952329320; Database Access Preprocessors, pda1742952467598), although Migration and Development (wsr1742952511382) tells how to move nested programs to Pro\*COBOL 8; a SOURCEFORMAT other than FIXED, but with Pro\*COBOL also TERMINAL and VARIABLE (CSQL-F-047, zak1742952538582); .NET and JVM code (CSQL-F-048, npw1742952538665).
- Pro\*COBOL 8 and later reject pointers, level-88 items, constants in VALUE clauses, external-form items, and the Local-Storage and Thread-Local-Storage Sections, unless they are in copybooks that Pro\*COBOL does not open (Oracle 8 and Rocket COBOL, usv1742952511467). In the Data Division, SQL statements end with a period, and comments that start with `*>` are not supported (Migration and Development, wsr1742952511382). COBSQL does not expand copybooks itself; the preprocessor CP does, if it is named (cpe1742952510998).
- Run time: modules compiled with CSTART or CSTOP are linked with `csqlsupp.lib`, and `csqlsupp.dll` ships with the application (Building COBSQL Applications, zir1742952510930). CSTART and CSTOP are not available on UNIX (ozg1742952534466, kzt1742952534548).
- Micro Focus recommends COBSQL only for programs that already use it, and OpenESQL for anything else (COBSQL, mwm1742952510851).

### Compilers which are not compared

Some vendors do not permit that their compilers are executed to compare the results with those
of other products. We take this to be so for the compilers of IBM, Micro Focus (with ACUCOBOL-GT and
RM/COBOL), Fujitsu and Hitachi. So Cobaltite was not compared with them, and it will not be. This is
no gap which is still to be closed. What we know of these dialects is from manuals and other
published documents.

GnuCOBOL is free software and can be compared with, also with its options `-std=ibm` and `-std=mf`.
These tell what GnuCOBOL does to be like the other compilers, and not what those do. So a
rule which was measured with them is one of `GC+IBM` or `GC+MF`, and no evidence for `IBM` or `MF`.

### More on record layouts

| | IBM | Micro Focus | Fujitsu | Hitachi | GnuCOBOL |
| --- | --- | --- | --- | --- | --- |
| 32-bit | ✔ (31-bit) | ✔ | ✔ | ✔ | ✘ |
| 64-bit | ✘ | ✔ ²⁰ | ✔ | ✔ | ✔ |
| `SYNCHRONIZED` | ✔ | ✔ ²¹ | ✔ | ✘ ²² | ✔ |
| `USAGE BIT` | – | ◐ ²³ | ✔ | ✔ | ✔ |

²⁰ With `$SET P64` or `--directives P64`: `POINTER`, `PROCEDURE-POINTER` and `PROGRAM-POINTER`
take 8 bytes (HRCDRHCDIR92; HRLHLHCLANU945 of 8.0 to 11.0), `OBJECT REFERENCE` and `INDEX` stay 4 (HRLHLHPDF40Q).
`P64` sets `RTNCODE-SIZE"8"`, a `RETURN-CODE` of 8 bytes: from level 20 on on UNIX alone (HRCDRHCDIR5S), so
programs run with `platform = "unix"` in the rules and get layouts only on Windows or without `platform`; at levels
16 to 19 on any platform; up to level 15 they get layouts only. On 64-bit UNIX `P64` is the default
([evidence](../../evidence/micro-focus.md#mf-p64-default)), and so with `platform = "unix"`; without `platform` a program is
refused before it runs where the size shows: a group with a pointer in it which is moved, displayed or passed, and `RETURN-CODE` as an argument.
The MQOD and MQPMO which `MQOPEN`, `MQPUT` and `MQPUT1` of IBM MQ get need no platform. Set `platform`, or `NOP64` for 4 bytes ([guide](../../using/directives.md#the-size-of-pointers-and-return-code)). Tests: `crates/cobaltite-interp/tests/micro_focus_p64.rs`, `micro_focus_64_bits` in
`crates/cobaltite-semantics/tests/model.rs` and `micro_focus_run_time_directives` in
`crates/cobaltite-rules/src/options.rs`.

²¹ By default (`NOIBMCOMP`) the clause is documentary only (HRLHLHPDF40N); with `IBMCOMP`, `COMP` and
`COMP-5` are aligned on their size. Where no page gives the padding (`IBMCOMP` with pointers, `INDEX`,
`COMP-1`, `COMP-2`; `MFSYNC` with an item not of 1, 2, 4 or 8 bytes), items are uncertain, with no offset. With `ACUSYNC` binary items are aligned on 2, 4 or 8 by their bytes, and a group on its largest boundary, filled to a multiple of it (GUID-363C40C7, BKRFRFDATAS046); `UDI081` refuses what the pages leave open. `MFSYNC` aligns
`COMP`, `COMP-X` and `COMP-5` of 2, 4 and 8 bytes on their size, up to its value (HRCDRHCDIR83). Details:
[compatibility-notes.md](../compatibility-notes/README.md#note-21).

²² Such items are reported as uncertain, and have no offset.

²³ In part: `USAGE BIT` of Micro Focus has a layout from level 14 on, but for some tables and `ALIGNED`, and `run` executes it in part; `java` and `compile` do not execute it yet.

- Bit items and bit groups (`GROUP-USAGE BIT`) follow each other bit by bit at the same level; all other items begin at a byte (HHPFCHPERF1K, HRLHLHPDF40V). `SYNCHRONIZED` does not change that.
- A picture of `1` and a bit group have at most 64 positions (HRLHLHPDF40G, HRLHLHPDF40V).
- Tables: with occurrences of whole bytes from a byte on they have a place. No page tells where the occurrences of others start, so they are refused by default, and they, what follows them and the groups around them have no place ([UDT052](../../unspecified-behaviour.md#registered-points)).
- `ALIGNED`: no page of Micro Focus describes the clause. Unless the item is of whole bytes from a byte on without it too, it is refused by default, in a bit group as well ([UDT054](../../unspecified-behaviour.md#registered-points)).
- Before level 14 the books have neither clause: strict mode warns, and the length is not known.
- `run` executes bit items and bit groups in:
  - `VALUE` and level 88: a boolean literal such as `B"1110"`, `ALL` with one, or `ZERO` (HRLHLHPDF40G, HRLHLHPDF40R); `SET` of a condition-name to `TRUE`;
  - `MOVE`, also `CORRESPONDING`: from and to boolean and alphanumeric items, to alphanumeric-edited items (HRLHLHPDFA02), from the first position on (HHPTCHPTIP05) and with zero filling (HRLHLHPDFA02), so on the right; other characters than `0` and `1` in an alphanumeric item stop the program;
  - relation conditions, only equal and not equal (HHPTCHPTIP05), with another bit item, a boolean literal, `ZERO` or `ALL` with a boolean literal (HRLHLHPDF60A);
  - `INITIALIZE`, also with `REPLACING BOOLEAN` (HRLHLHPDF90B);
  - `DISPLAY`, a character `0` or `1` for each position (HRLHLHPDF80D);
  - boolean expressions with `B-AND`, `B-OR`, `B-XOR`, `B-EXOR` and `B-NOT` in `COMPUTE`, comparisons and conditions (HRLHLHPDF809, HRLHLPDF603S002, HRLHLPDF603U007);
  - an item or expression of one position as a condition, true for `1` (HHPTCHPTIP05), and `EVALUATE` with boolean subjects and objects, without `THRU` (HRLHLHPDF903);
  - `BOOLEAN-OF-INTEGER` (HRLHLHPDF910) in these places, and `INTEGER-OF-BOOLEAN` (HRLHLHPDF911).
- Refused before the program runs, as no page tells them: operands of different lengths in a comparison ([UDT055](../../unspecified-behaviour.md#registered-points)) and in a boolean expression ([UDT070](../../unspecified-behaviour.md#registered-points)), `BOOLEAN-OF-INTEGER` of 0 ([UDT071](../../unspecified-behaviour.md#registered-points); an item is refused when it is 0), bit items together with alphanumeric groups ([UDT056](../../unspecified-behaviour.md#registered-points)) and `INIT-BY-TYPE` ([UDT057](../../unspecified-behaviour.md#registered-points)).
- Not allowed by the known issues of boolean data items (GUID-653C3E8B), and refused: reference modification, `JUSTIFIED`, and `CHARSET"EBCDIC"`.
- `b""` literals are booleans only by `BINLIT`, which an item of `PICTURE 1` sets (GUID-9B910ADC, [Options](options.md)). By default they are numbers: `b"101"` is 5. ◐ as `UDI083` refuses them where the number of digits counts.
- One `MOVE` of a bit item to groups and to other items is refused, as only to the others it is converted (HRLHLHPDFA02).
- Not executed yet, and refused before the program runs: the other functions, `CALL` and the other statements, `PIC 1` with `USAGE DISPLAY`, and a table whose occurrences do not start at a byte.
- `java` and `compile` refuse a program with such an item: "… has USAGE BIT (HRLHLHPDF40Q)". Boolean expressions and the two functions without one run there too.
- Tests: `micro_focus_bit_items_hhpfchperf1k_hrlhlhpdf40v` in `crates/cobaltite-semantics/tests/model.rs` and `crates/cobaltite-interp/tests/micro_focus_bits.rs`. Evidence: [micro-focus.md](../../evidence/micro-focus.md#mf-bit-items).

### What does not depend on the dialect

- Names, flow of control and use of data are found for all dialects.
- Projects and the desktop application offer the dialects with record layouts, and all
  dialects and versions for strict mode.

Programs are executed by the rules of IBM, Micro Focus, Hitachi COBOL2002, GnuCOBOL or the COBOL 85 standard only,
see [below](execution.md#executing-programs). For Micro Focus 60 of the 63 rules are known. Programs which depend on
the others are refused, and a rule file can [add them](../../execution/semantic-rules.md#run-time-rules). Hitachi
COBOL2002 has the rules of [run-time rules](../../execution/semantic-rules.md#hitachi-cobol2002) and refuses by name
where a rule has no value; a program with a file is refused until its file rules have values.

### Numeric literals as arguments of CALL

They are compared with the parameter only where it is known how they are passed:

| Dialect | `CALL 'SUB' USING 5` |
| --- | --- |
| IBM | a remark: its Language Reference allows this only `BY VALUE` |
| GnuCOBOL | `COMP-5` of 4 bytes if it fits, else of 8; always 8 with a decimal point, which is dropped. Measured with cobc 3.2 |
| Micro Focus | an integer of 32 bits without its decimal point, in `COMP-X` if it is not negative and in `COMP` if it is. Also with addresses of 8 bytes: the sentence of HRLHLHPDF804 has no condition, while the one on `BY VALUE` beside it tells 32 and 64 bits apart |
| NetCOBOL | refused: its Language Reference has no numeric literal among the arguments of `CALL` |
| COBOL2002 | `BY VALUE` and `BY CONTENT`, as 4 bytes in binary, compared with the parameter `BY CONTENT`; refused with a decimal point or more than 9 digits, and `BY REFERENCE`, which takes no constant ([below](#constants-as-arguments-of-call-in-cobol2002)) |
| the others | not known: ACUCOBOL-GT, RM/COBOL, HP NonStop COBOL and the ISO standard (1985, 2002, 2014 and 2023) |

### NULL as an argument of CALL

`CALL 'SUB' USING NULL` passes a null address where GnuCOBOL takes it, and is refused elsewhere, as the manuals allow no `NULL` there or do not tell what it passes. Pro\*COBOL passes it for the default runtime context of `SQLROWIDGET`, and gives `BY VALUE` an item of `S9(9) COMP VALUE 0` for compilers which do not allow it (G 10.2, 4-27; [input.md](../../using/input/sql.md#sqlrowidget)). Tests: `null_as_an_argument_of_call` in crates/cobaltite-interp/tests/pointers.rs (every row but Hitachi, which `constants_of_hitachi_call_25_4_5` covers), `sqlrowidget_in_the_default_context_of_pro_cobol`. The rule is `calls.null-arguments`.

| Dialect | `NULL` without `BY VALUE` | `BY VALUE NULL` |
| --- | --- | --- |
| GnuCOBOL | a null address, as `OMITTED`, with or without `BY REFERENCE` or `BY CONTENT`. Measured with cobc 3.2, `-std=default`, `mf`, `mf-strict`, `ibm`, `mvs`, `gcos`, `cobol2002`, `cobol2014`, `bs2000`, `acu`, `realia` and `rm` | refused: cobc 3.2 makes C of it which does not compile, except with `-std=rm` |
| GnuCOBOL with `-std=cobol85`, ISO 1985 | refused: "'NULL' is not defined, but is a reserved word in another dialect" (cobc 3.2, also `-std=xopen`), and COBOL 85 has no figurative constant `NULL` (ANSI X3.23-1985, 4.2.2.2.3, IV-10) | refused, the same |
| Micro Focus | refused: "literal-3, literal-4 and literal-5 cannot be figurative constants" (HRLHLHPDF804, Visual COBOL and Enterprise Developer 4.0 to 11.0), and `NULL` is one (HRLHLHCLANU014F004). `OMITTED` passes a null address | refused, the same |
| IBM | refused: the literal `BY CONTENT` is "a figurative constant (except ALL literal or NULL/NULLS)", and `BY REFERENCE` takes none (Enterprise COBOL 6.4 Language Reference, `CALL`; COBOL for Linux on x86 1.2 the same) | refused: the literal `BY VALUE` is numeric, `ZERO` or one character |
| NetCOBOL | refused: `BY CONTENT` takes only alphanumeric, hexadecimal and national literals (NetCOBOL 12.2 Language Reference, 6.4.6) | refused: `BY VALUE` takes identifiers only |
| Hitachi COBOL2002 | refused: `BY REFERENCE` takes no constant, and the constant `BY CONTENT` is alphanumeric, an integer, floating-point or `ZERO`, not `NULL` (言語 拡張仕様編 of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e)) | a null pointer of the length of addresses: 4 bytes with `HITACHI`, 8 with `HITACHI64`; refused where that length is not known. Not executed yet, as Hitachi has no rule for `run.by-value` ([below](#constants-as-arguments-of-call-in-cobol2002)) |
| RM/COBOL | not supported: `NULL` is allowed "in the USING phrase of the CALL statement" (Language Reference Manual, second edition, p. 26) and passed `BY CONTENT` as literals are (p. 282), as a pointer, "a 24-byte structure" whose fields are implementation-dependent (p. 145), so what the program which is called finds is not told | not in the format of `CALL` (p. 281) |
| the others | not supported: their rules (`--rules`) have no `calls.null-arguments`. ISO 2002 to 2023 allow `NULL` only in the program-prototype format of `CALL` (CD 1.2 of 2009, 8.4.2.10.2) | not supported, the same |

### Constants as arguments of CALL in COBOL2002

Hitachi COBOL2002 takes constants `BY CONTENT` and `BY VALUE`, and none `BY REFERENCE`. Cobaltite checks them by the manual and passes them as the table below says. Hitachi programs execute for the rules which have values; a program with a file is refused until its file rules have values. `NULL BY VALUE` is still not executed, as Hitachi has no rule for `run.by-value`.

- Refused, with 25.4.5 syntax rule 1 as the reason: any constant `BY REFERENCE` or without a phrase; a numeric constant with a decimal point or more than 9 digits; figurative constants other than `ZERO` and `NULL`; other constants, such as national ones; and `NULL` other than `BY VALUE`.
- `BY CONTENT`, the parameter is compared with what is passed: 4 bytes in binary, `COMP-2`, or as many bytes as the alphanumeric constant has.
- `NULL BY VALUE` is a null pointer of the length of addresses: 4 bytes with `HITACHI`, 8 with `HITACHI64`. It is refused where that length is not known or is another one, and is not executed yet, as Hitachi has no rule for `run.by-value`. 17.1.3 names no size for Windows.
- The receiving items of table 17-1 are not checked yet, as `BY VALUE` is not executed for Hitachi.
- Tests: `constants_of_hitachi_call_25_4_5` in crates/cobaltite-semantics/tests/calls.rs (the check) and in crates/cobaltite-interp/tests/pointers.rs (what is passed, run with the run rules of Micro Focus and of IBM, together with Hitachi's rules on `CALL` and its addresses).

| Phrase | Constants allowed | What the program which is called gets |
| --- | --- | --- |
| `BY REFERENCE` | none (the format has `identifier-2` and `ADDRESS OF` only) | |
| `BY CONTENT` | alphanumeric, an integer of up to 9 digits without a decimal point, floating-point, `ZERO` | a parameter `BY REFERENCE`: an alphanumeric constant as an item of its length, a numeric one and `ZERO` as 4 bytes in binary, a floating-point one as `COMP-2` |
| `BY VALUE` | the same, and `NULL` | numbers and `ZERO` as 4 bytes in binary, floating-point as double precision, `NULL` as a pointer of 4 bytes (AIX(32), Linux(x86)) or 8 (AIX(64), Linux(x64)) |

- 言語 拡張仕様編 of 04-70 (3021-3-605-60), 25.4.5 "CALL 文の引数指定の拡張", p. 502: the format has `定数3` under `BY CONTENT` and `定数4` under `BY VALUE`; syntax rule 1, "定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる"; general rule 3 gives the parameter of `定数3`. Transcribed as `lr502a` (test `diagrams_of_hitachi`).
- The same section in every edition here: 25.4.5 of 3021-3-605-40 and -50, 26.4.5 of 3020-3-D45-Q0 (2017, HTML page GD450550), 24.4.5 of 3020-3-D45-J0 (2013, HTML page GD450532).
- 25.1.4 (表意定数（POINTER 項目）), general rule 1 (e): `NULL` can be written as "CALL 文，INVOKE 文の BY VALUE に指定する定数".
- 16.3.2 (C 言語インタフェース機能), syntax rule 3, has no `NULL` and no constant `BY CONTENT`, but 25.4.5 adds them; 16.3.2 general rule 4 sends the receiving side to the user's guides.
- 使用の手引 手引編 (3021-3-602-50, also -30 and -40), 17.1.3 (2), p. 345: the sizes `BY VALUE`, and table 17-1 of which receiving item each constant may have (`NULL`: index, address and pointer items). The page speaks of `BY VALUE` only.
- Table 17-1 (pp. 345-346), read from the rendered pages of 3021-3-602-50, as the text layer of the PDF has no Japanese:
  - ○ "指定できる": a numeric constant and `ZERO` to binary items; an alphanumeric constant to alphabetic, alphanumeric and external decimal items; a floating-point constant to double-precision internal floating-point items; `NULL` to index data, address data and pointer items.
  - blank: "受け渡しできるかどうかはプラットフォームに依存するため，動作保証についてはユーザ責任とする".
  - × "指定してはならない（指定したときの結果は保証しない）": among others, every constant to single-precision floating-point items, every constant but floating-point to double-precision ones, and floating-point constants to every other item.
  - Note ※: a numeric constant and `ZERO` to index data, object reference, address data and pointer items are × but blank on AIX(32) and Linux(x86).
- The CALL statement of the 標準仕様編 (10.8.4) is still not to be had; 25.4.5 says which constants there are, so it is not needed for them. Search record: [evidence.md](../../evidence/README.md#hitachi-call-constants).

### Null-terminated literals of Micro Focus

`Z"…"` is an alphanumeric literal with a null byte `X"00"` after its characters, which `LENGTH OF` counts:
"a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the lietral) by
expressing it as: Z"string"" (lhclan of Server Express 5.1, Net Express 5.0 WS3 and 6.0; HRLHLHCLANU014F001).
The older Language References do not have that sentence, but the books of Server Express 2.0 and 4.0 SP2
use such literals (prenvi, where `strlen` of C measures `z"Hello world"` without the null, and opfwcm), so
they are taken from level 11 on; Object COBOL 4.1, level 10, has none, and below 11 strict mode reports
them (tests `null_terminated_literals` of the parser and the interpreter, and `oo-components-mf` compiled
and in Java). For the other dialects they are refused.

`PROGRAM-ID. z"SUB".` and `ENTRY z"E1"` give the names SUB and E1, and `CALL z"SUB"` calls SUB: the null is no part of a name. A control literal and a hexadecimal one, as `c"SUB"` and `x"535542"`, name a program in the same way (HRLHLHPDFX02, HRLHLHPDF902). A control character in the name, as in `c"SUB\n"`, is refused, and so is a literal without a character of a name, as `x"00"`.

### Literals of Micro Focus without a character

An alphanumeric literal without a character, `""` or the control literal `c""`, is one space, everywhere where such a literal can be:
"Nonnumeric literal has length of zero. One SPACE assumed" (message 1010, `emsynt` of Server Express 4.0 SP2; COBCH1010, qbf1742953214218, and COBCH1178, son1742953227627, of Visual COBOL 12.0).
`check` and `lint` warn (`DAT013`). `G""` and `N""` are not yet accepted. The other dialects refuse `""`.

### Control literals of Micro Focus

`C"…"` or `c'…'` is an alphanumeric literal in which a backslash and the character after it are one character, from Visual COBOL and Enterprise Developer 12.0 on (8kfo6_Dgq24rHRNIhKKfRg); below 12.0 strict mode reports it. `run`, compiled programs and Java take it wherever an alphanumeric literal can be.

| Written | Byte | Written | Byte |
| --- | --- | --- | --- |
| `\'` | `X"27"` | `\b` | `X"08"` |
| `\"` | `X"22"` | `\f` | `X"0C"` |
| `\\` | `X"5C"` | `\n` | `X"0A"` |
| `\0` | `X"00"` | `\r` | `X"0D"` |
| `\a` | `X"07"` | `\t` | `X"09"` |
| | | `\v` | `X"0B"` |

- `LENGTH OF c"\n"` is 1.
- Refused: every other character after a backslash, also `\N`, as the sequences are case sensitive; an escape sequence with `CHARSET"EBCDIC"`, as the codes on the page are those of ASCII (`UDT062`).
- In a literal without the `C` a backslash is itself.
- Tests: `control_literals_8kfo6_dgq24rhrnihkkfrg` of the parser and the interpreter, `control_literals_refused_8kfo6_dgq24rhrnihkkfrg`, and `literals-mf` compiled.

### Hexadecimal literals of characters with an odd number of digits

`X"0"` is `X"00"` for Micro Focus, and `X"142"` is `X"0142"`: "the number of hexadecimal digits may be odd" (HRLHLHCLANU014F001; lrclan from Object COBOL 4.1 on), and one zero is taken before them (message 1080, emsynt of Server Express 4.0 SP2). `check` and `lint` tell it with [`DAT012`](../../using/lint.md).

- With `DIALECT"ACU"` or `ACU` the zero comes after the digits: `X"414"` is `X"4140"` (BKRFRFSTRCRF2.1.2.2).
- For the other dialects such a literal is refused.
- Tests: `odd_hexadecimal_literals_hrlhlhclanu014f001`, `odd_hexadecimal_literals_with_acu_bkrfrfstrcrf2_1_2_2`.

### `< >` with a space, and octal literals of Micro Focus

- `IF A < > B` is `IF A <> B`, as the examples of `FS_STATUS` write it (fhfsha of Object COBOL 4.1.20; test `not_equal_with_a_space_fhfsha`). For the other dialects it is an error.
- `o"52"` is refused (`UDT064`): only pages on managed COBOL have it ([search record](../../evidence/micro-focus.md#mf-octal-literals)). `h"2a"` is the same number.

### Hexadecimal numeric literals of Micro Focus

`H"nn"` is a number, the binary value of its hexadecimal digits: "hexadecimal binary values can be
attributed to numeric literals by expressing literals as: H"nn" ... nn can be repeated up to 8 times, but the
number of hexadecimal digits must be even" (HRLHLHCLANU014F002 of Visual COBOL and Enterprise Developer 3.0 to
11.0; lrclan of Object COBOL 4.1 to Net Express 6.0). So `VALUE H"8AE9"` of a `COMP-5` item is 35561, and 2 to 16
digits, an even number, are taken; others are refused with the page. The manuals before level 10 do not have it
(COBOL for UNIX on MPE/iX 5.0, cobol-4.0.5 of DG/UX, Level II COBOL), so below 10 strict mode reports it. What
`DISPLAY` shows of one the page does not tell, so that is refused. With `ACU`, `H"…"` is a character literal, as
`X"…"` (BKRFRFSTRCRF2.1.2.2), and stays so (tests `hexadecimal_numeric_literals` of the parser and the
interpreter, and `acu_extensions`).

A `VALUE` on `COMP-5` and `COMP-X` may go beyond the 9s of the picture, up to what the bytes hold: `PIC 9(4) COMP-5 VALUE H"8AE9"` runs, with 35561.

- "The value that can be stored is limited to the largest binary number for which the allocated storage has space", and TRUNC does not apply (HRLHLHCLANU943); a VALUE is in "the range of values indicated by the PICTURE clause or the USAGE clause" (HRLHLHPDF40R).
- Refused: a value beyond the bytes (`PIC S9(4) COMP-5 VALUE H"8AE9"`), a negative value without S, dropped decimal digits that are not zeros.
- `COMP`, `BINARY`, `COMP-3` and `DISPLAY` keep the limit of the picture.
- Details and tests: [semantic-rules.md](../../execution/semantic-rules.md) (`comp-5 = "wraps"`); search record in [evidence.md](../../evidence/micro-focus.md#mf-comp5-value-storage).

#### Binary items of 19 to 38 digits of Micro Focus

`COMP`, `BINARY`, `COMP-5` and `COMP-X` with 19 to 38 digits, and `X(9)` to `X(16)` of `COMP-5` and `COMP-X`, have 8 to 16 bytes (HRLHLHCLANU935, HRLHLHCLANU943). Layouts, `run`, compiled programs and Java have them.

| Version | Support | Page |
| --- | --- | --- |
| Object COBOL 4.1 and before | ✘ refused: at most 18 digits | no sentence on more |
| Net Express 3.0 to 5.1, Server Express 2.0 to 5.1, and 2.1 to 2.2 Update 1 | ✔ with `INTLEVEL"4"` or above, given outside the source, or `P64`; refused without them | HRLHLHCLANU943, HRCDRHCDIR3T |
| 2.2 Update 2, 2.3 and its updates | ✔ without a directive | HRCDRHCDIR3T, HRLHLHPDF40G |
| 3.0 | ✔ without a directive: INTLEVEL is not for users and has no values there, though HRLHLHCLANU943 still names `INTLEVEL(4)` | HRCDRHCDIR3T, HRLHLHPDF40G |
| 4.0 and later | ✔ without a directive | HRLHLHCLANU943, HRLHLHPDF40Q |

At Net Express, Server Express and 3.0 to 7.0 `layout` and `run` ask for `--rules` first, as for every item ([dialect-versions.md](../dialect-versions.md)).

- Bytes: signed 19-21 digits 9, 22-23 10, 24-26 11, 27-28 12, 29-31 13, 32-33 14, 34-35 15, 36-38 16; unsigned 19 digits 8, 20-21 9, 22-24 10, 25-26 11, 27-28 12, 29-31 13, 32-33 14, 34-36 15, 37-38 16. With `IBMCOMP` `COMP` and `COMP-5` have 16, but 8 for 19 digits without a sign.
- `COMP` and `COMP-X` have the highest byte first, `COMP-5` the order of the machine. `COMP` is cut to its picture; `COMP-5` and `COMP-X` hold what their bytes hold, and the 9s decide `ON SIZE ERROR`.
- A value with more digits than the 9s, moved to characters or compared with them, is refused at the statement ([UAR013](../../unspecified-behaviour.md#registered-points)), as no page tells which digits count.
- `DISPLAY` shows `COMP-X` as `COMP-5`, with one digit more than its picture; with a sign, which the page does not allow (HRLHLHCLANU943), it is refused.
- Refused: reading 2 ** 127 or more of 16 bytes without a sign; `SYNCHRONIZED` with `IBMCOMP` over 8 bytes (UDT051); `BY VALUE`; a host variable of Pro*COBOL (10.2, 4-5), of OpenESQL (BKDBDBDTYPS008) and, without the options of either, of any `EXEC SQL` (Db2: SC27-8845-02, p. 328); in a number of an `EXEC CICS` command, a value beyond 8 bytes, before the run if it is made of literals.
- Tests: `micro_focus_binary_sizes`, `micro_focus_long_binaries_by_level_hrlhlhclanu943` and `micro_focus_long_binaries_hrlhlhclanu935_hrlhlhclanu943` (layouts), `binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943` (run and Java), `binary-38-digits-mf` (compiled), `binary_items_of_more_than_8_bytes_refused_by_open_esql_bkdbdbdtyps008` (OpenESQL), `numbers_in_items_of_more_than_8_bytes_hrlhlhclanu943` and `literals_of_more_than_8_bytes_are_refused_before_the_run_hrlhlhclanu943` (CICS), `binary_items_of_more_than_8_bytes_refused_without_a_precompiler_sc27_8845_p328` (no precompiler, HiRDB).

#### Zero with a sign, unused half bytes and binary types in MOVE of Micro Focus

| What | Support | Page |
| --- | --- | --- |
| The sign of a negative number which `MOVE` or an arithmetic statement cuts to zero | ✔ kept, in all versions | HRLHLHDPF60RS005, `orj1742953047960` (12.0) |
| `MOVE` of such a zero to a number with a sign | ✔ with the sign | HRLHLHPDFA02 |
| `MOVE` of such a zero to an edited item which shows signs, or from one | ◐ refused at the statement, or zero without a sign: [UAR022](../../unspecified-behaviour.md#registered-points) | no sentence |
| `COMP-3` or `COMP-6` whose unused half byte is not zero ([other compilers](execution.md#the-unused-half-byte-of-packed-numbers)) | ◐ refused at the statement, or left out: [UAR020](../../unspecified-behaviour.md#registered-points) | HRLHLHCLANU942, HRLHLHDPF60RU033 |
| `PIC X(8)` of `COMP-X` and `COMP-5` as characters, up to 3.0 | ✔ 18 digits | HRLHLHPDF40Q |
| The same from 4.0 on | ◐ refused before the run, or 18 digits: [UAR021](../../unspecified-behaviour.md#registered-points) | HRLHLHPDF40Q has 18 and 19 |
| `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` and `BINARY-DOUBLE` to characters or a group | ✔ refused, as the page has it | HRLHLHPDFA02, `ipv1742952255825` (12.0) |

Tests: `arithmetic_cases` (NUM-103, NUM-370 to NUM-383), `binary_types_are_only_moved_to_numbers_hrlhlhpdfa02`, `eight_bytes_by_version_hrlhlhpdf40q`.

### Parameterized sections of Micro Focus

Visual COBOL and Enterprise Developer 9.0 have sections with parameters and a `RETURNING` item (GUID-5F718DAC,
HRLHLHPDF601), which `PERFORM` gives arguments (format 4 in GUID-FF194F09) and which can be used as functions
(GUID-7241BE36). 10.0 and 11.0 have neither these pages nor format 4 of `PERFORM`. The pages are marked MF, so `FLAG` of another dialect reports the parameters, the arguments and `RETURNING`. `check` tells:

- The types of parameters, of the `RETURNING` item and of locals of `DECLARE`: `BINARY-CHAR` and the others of
  `binary-*`, `FLOAT-SHORT`, `FLOAT-LONG`, `POINTER` or a `TYPEDEF` (HRLHLHPDF601, GUID-E7356F19). A local cannot
  have a `TYPEDEF` which is a group (GUID-A509BE56, 9.0 to 11.0).
- Parameters with a default value come last and are `BY VALUE`, and the value has to fit (HRLHLHPDF601).
- A `PERFORM` or a function needs an argument for each parameter without a default, and no more than there are
  parameters. Each argument has to be one which `MOVE` could move to the parameter, `BY CONTENT` needs a parameter
  `BY REFERENCE`, and what is passed `BY REFERENCE` has the `TYPEDEF` of the parameter or the same description,
  except that a `TYPEDEF` of one `PIC X` takes any `PIC X`. The `RETURNING` item has to be one which `MOVE` could move
  to the item after `RETURNING` of the `PERFORM` (GUID-7241BE36, GUID-FF194F09).
- A paragraph in a parameterized section cannot be performed (GUID-4987D1E4).
- What `DECLARE` declares is known from there to the end of its paragraph or section, and so are the parameters in
  their section (GUID-E7356F19, GUID-A3B817EE). The pages call that the innermost block and name paragraphs,
  sections and methods as blocks, but do not tell whether a statement such as `IF` is one as well, in 9.0 to
  11.0; it is taken not to be.

`run` and `compile` execute them:

- `PERFORM` and a function give each parameter `BY VALUE` a copy, which is first moved as `MOVE` would, and
  make a parameter `BY REFERENCE` the argument itself; `BY CONTENT` passes a copy of it. The section's way
  wins over that of the statement, as example 6 of GUID-B798A606 says.
- A parameter without an argument gets its default.
- The `RETURNING` item is moved to the item after `RETURNING` of the `PERFORM`, or is the value of the
  function; functions are performed before their statement, those in arguments first.
- `DECLARE` gives its items their values each time it is executed.
- A section can perform itself, as the Fibonacci example of GUID-5F718DAC does: each `PERFORM` keeps the
  parameters, the `RETURNING` item and the locals of the section, and what its statements use, and gives
  them back after it.
- In a recursive program each call has its own items of `DECLARE` and of parameterized sections, as at
  first, as `DECLARE"2"`, the default, allocates them each time their block is entered, and `DECLARE"1"`
  puts them in `LOCAL-STORAGE` (GUID-E7356F19).
- Control which goes on into a parameterized section ends the program, as HRLHLHPDF601 does not allow it.

The examples of GUID-B798A606 give the output shown there, with these differences:

- That of example 2 has `i0 =` for `i1 =`.
- That of example 6 has one digit less than `BINARY-LONG` has.
- Example 4 writes `b(a(8,9 + c(5)))` with an output for two arguments, while a comma is only a separator
  with a space after it (HRLHLHCLANU904), so `8,9` is a decimal here.

Enterprise Developer 9.0 has the same page; 10.0 and 11.0 have none.

Refused, as GUID-5F718DAC, HRLHLHPDF601, GUID-FF194F09, GUID-7241BE36, GUID-E7356F19, GUID-4987D1E4 and the
examples of GUID-B798A606 of 9.0 do not tell it, and 10.0 and 11.0 do not have the pages:

- A parameter, `RETURNING` item or `DECLARE` without `AS` (the examples leave it out, and no page gives the type),
  and `DECLARE` with `OCCURS`, which GUID-E7356F19 only shows for managed COBOL.
- A section as a function in a statement which can take its value more than once or not at all, such as
  `PERFORM UNTIL`, `PERFORM VARYING` or `EVALUATE`: GUID-7241BE36 does not tell when it is performed there.
- A function with a parameter `BY REFERENCE`.
- An item of the section itself passed to it `BY REFERENCE` or `BY CONTENT`, and `BY CONTENT` from the section
  itself: performing it again would change what the parameter is.
- `PERFORM` of a parameterized section with `THRU`, `TIMES`, `UNTIL` or `VARYING`: GUID-4987D1E4 allows only the
  simple `PERFORM`.
- Java, which does not keep the items of a section for a `PERFORM` within it.

Not told, and not checked: which constants can be passed `BY REFERENCE`, and pointers `BY VALUE`.

### ELSE and WHEN OTHER without statements, and THEN for THAN, of Micro Focus

An `ELSE` or `WHEN OTHER` of Micro Focus without statements is taken as `CONTINUE`, before `END-IF`, `END-EVALUATE` or the period. The diagrams always have statements there (HRLHLHPDF90A), but the compiler assumes `CONTINUE`.

- Message COBCH1113, "Imperative statement missing - CONTINUE assumed" (HRERRHSERRN6 of Enterprise Developer 2.3 and 11.0).
- Tests: `empty_else_and_when_other_and_then_for_than_hrerrhserrn6_hrlhlhpdf60a` of the interpreter and of Java.

`THEN` in place of `THAN` (`GREATER THEN`, `LESS THEN`) is `THAN`.

- "THEN may be used instead of THAN" (HRLHLHPDF60A of Enterprise Developer 2.3 Update 2 and 11.0).
- The compiler names it in message COBCH0676, "THEN used instead of THAN" (HRERRHSERRHC of 2.3 and 11.0); `FLAG` reports it, see [options.md](options.md#more-on-flag-of-micro-focus).

### PERFORM, abbreviated conditions and SET TO TRUE of Micro Focus

Three rules differ from those of other compilers.

- Each `PERFORM` stays active until control reaches the end of its range as the innermost one (HRLHLHPDFB01).
  - A procedure can perform itself, directly or through others. `TIMES` has a count of its own for each `PERFORM`.
  - A `GO TO` out of the range leaves the `PERFORM` active, also when it is executed again. If control comes to that end later, it goes back behind the first one, and the end of an outer `PERFORM` is not recognised until then.
  - 10,000,000 active ones end the run with the text of the error 154. The manuals give no number for machine code. In Java their number depends on the stack, which has 512 MB: when it is full, the run ends with a text for the same error.
- `NOT` in an abbreviated condition is part of the operator only before `GREATER`, `>`, `LESS`, `<`, `EQUAL` and `=`. Before others, such as `>=` and `<>`, it negates that one relation, and the next object takes over the operator without it (HRLHLHPDF60Q): `A = 9 OR NOT >= 5 OR 3` is `A = 9 OR NOT (A >= 5) OR A >= 3`. The same for IBM; for RM/COBOL and GnuCOBOL it is part of each operator.
- `VALUE 1 -1` of a level 88 has two literals in every dialect: an operator has a space before and after it (HRLHLPDF603S001). `VALUE 1 - 1` is an expression, which a level 88 cannot have (HRLHLHPDF40R); `run`, `compile` and `java` refuse it.
- `78 K VALUE 10 -1` of Micro Focus is refused for the same reason; `10 - 1` is 9. GnuCOBOL takes the sign for the operator, so there both are 9. What to do: [the user guide](../../using/value.md).
- `VALUE 1 1` of a data item is refused in every dialect: its format has one literal (HRLHLHPDF40R; SC27-8713-03, p. 245; X3.23-1985, VI-48; RM/COBOL Language Reference 12, PDF p. 162). Not yet: the list after `VALUES ARE` of a table, which GnuCOBOL takes, and the form of BS2000 COBOL.
- A comma with a space behind it ends a `PICTURE` in every dialect: `PIC 99, VALUE 5` is a number (HRLHLHCLANU904; Enterprise COBOL 6.4 Language Reference, p. 50; X3.23-1985, 4.2.1; RM/COBOL Language Reference 12, pp. 6 and 27). GnuCOBOL takes off up to two (cobc 3.2, measured). What changes: [the user guide](../../using/other-results.md#a-comma-behind-a-picture).
  - `PIC 99, .` with a space before the period of the entry: IBM has the comma in the item (p. 794). With ISO from 2002 on and Hitachi it is refused by default ([UDT076](../../unspecified-behaviour.md#registered-points)).
  - Not yet: a comma at the end of the pseudo-text of `REPLACE` and `COPY … REPLACING`. It is dropped.
- `BLANK WHEN ZERO` is only for an elementary item which is numeric without `S`, or numeric-edited without `*`, and whose `USAGE` is `DISPLAY` (with IBM also `NATIONAL`). Micro Focus takes `*` with `BWZSTAR`. Anything else but `*`, and a picture with `S` beside other symbols than `9`, `V` and `P`, is refused before the run in every dialect, in data items, reports and screens (HRLHLHPDF404, HRLHLHPDF40G, HRLHLHPDF40Q; SC27-8713-03, pp. 195 and 218; X3.23-1985, VI-22 and VI-30; RM/COBOL Language Reference 12, pp. 117 and 125; cobc 3.2, measured). `S` with `ISO:1985` is [UDT072](../../unspecified-behaviour.md#registered-points). What to do: [the user guide](../../using/numbers.md#blank-when-zero-with-a-sign-or-a-usage).
  - A group of the Screen Section of Micro Focus can have the clause: it counts for the numbers in it (HRLHLHPDF501; [screens](screens.md#the-screen-of-micro-focus)).
  - Not yet refused: the clause with `*`, as `PIC **9`, in other dialects than Micro Focus. The program runs, and the item is blank when it is zero.
  - Not yet: the compile option S of RM/COBOL; the clause at a screen item of GnuCOBOL which shows a number and has no `PICTURE`.
- `CONSTANT`, `REDEFINES`, `VALUE`, `EXTERNAL` and level 78 of Micro Focus are refused before the run where their pages forbid them, in every version, by `check` too. What to do: [the user guide](../../using/data-descriptions.md).
  - `CONSTANT` is for items of level 01 of the `WORKING-STORAGE` and `LINKAGE SECTION`, not with `COMP-1`, `COMP-2`, `PIC 1`, pointers, `REDEFINES`, `EXTERNAL-FORM`, index-names or `THREAD-LOCAL`, and with `VALUE` (GUID-7F6B6B3B). No statement can name it as an operand which it could change (bfc1742953038379); an item whose elementary `TYPEDEF` has the clause is such a constant (HRLHLHPDF40Q).
  - Between `REDEFINES` and its object no entry has storage of its own (HRLHLHPDF40K).
  - No item which redefines another, and none in it, has a `VALUE`; condition-names have theirs (HRLHLHPDF40K, HRLHLHPDF40R).
  - In a group with a `VALUE` no item has one; condition-names have theirs (HRLHLHPDF40R). Not refused, though the page forbids it: the `VALUE` of a group with items which are not `DISPLAY`, or are `JUSTIFIED` or `SYNCHRONIZED`. Its bytes fill the group, as that page tells.
  - An `EXTERNAL` record, and the records of an `EXTERNAL` file, have no `VALUE`; condition-names have theirs (HRLHLHPDF409, HRLHLHPDF40D).
  - `EXTERNAL` is for a file, and for an item with a name at level 01 of the `WORKING-STORAGE SECTION`, without `REDEFINES` and `THREAD-LOCAL` (HRLHLHPDF402, HRLHLHPDF409, HRLHLHPDF306, HRLHLHPDF304). Not yet refused: a record without a name of a file with `EXTERNAL` or `GLOBAL`, and `EXTERNAL` of the instance data of a class.
  - `LENGTH OF` and `SIZE OF` in a level 78 take a group which a later item has completed, and an item described before (HRLHLHPDF40R). A constant is described before it is used (HRLHLHCLANU014F005).
  - Refused by default, as no page settles it: [UDT073, UDT074, UDT075 and UDT077](../../unspecified-behaviour.md#registered-points).
  - Not yet refused: `CONSTANT` with `REENTRANT"2"`. `INITIALIZE` of a group leaves an item whose type has `CONSTANT` as it is (HRLHLHPDF90B). From level 21 on `01 CONSTANT` is an item without a name, as the word is reserved (fac1742952204520): a statement which names it is refused, and `REMOVE"CONSTANT"` makes it a name.
  - Changed without a message, as no page settles it or the place is not known: a constant changed through a pointer to it, or by a program or method which gets it `BY REFERENCE`; and an item of a type with `CONSTANT` in the record which `READ` fills, through another record of the file, through a part `V(1:n)`, through a redefinition in a table, or through the address of its group.
- `SET` condition-name `TO TRUE` places the literal by the rules of `VALUE`, and `TO FALSE` that of the `FALSE` phrase (HRLHLHPDFC03, HRLHLHPDF40R): from the left in a `JUSTIFIED` item, and unedited in an edited item, unless it is a numeric literal. The same for IBM and RM/COBOL; GnuCOBOL moves it.
  - `VALUE ZERO`, the word, gives zeros in an edited item, also with `SET`: `000` in `PIC ZZ9`, where 0 gives `  0`. This is our reading of HRLHLHPDF40R and HRLHLHPDFA02 ([evidence](../../evidence/micro-focus.md#mf-value-zero-edited)).
  - `TO FALSE` without a `FALSE` phrase is refused (HRLHLHPDFC03).
  - Refused by default: the numeric literal 0 for an item with `BLANK WHEN ZERO` ([UDT061](../../unspecified-behaviour.md#registered-points)).
- `NUMERIC` tests binary, packed and `DISPLAY` items, but not alphabetic ones, and a name of the `CLASS` clause no numeric ones (HRLHLHPDF60H).
  - A binary item is numeric with each value which its `PICTURE` can have. With another one the run stops ([UDT068](../../unspecified-behaviour.md#registered-points)).
- After `WHEN` a class condition can be without its operand: `WHEN NUMERIC`, `WHEN NOT HEX`, `WHEN IS ALPHABETIC` (HRLHLHPDF903).
- `SET` condition-name `TO FALSE` places the literal of the `FALSE` phrase of its `VALUE` clause as `TO TRUE` does the first one; without the phrase it is refused (HRLHLHPDFC03). The same for IBM and RM/COBOL (RM Language Reference Manual, second edition, pp. 406 and 408).

Not yet:

- Refused by `run`, `compile` and `java`, though the page allows it: a class without its operand combined with another condition in one `WHEN`, as `WHEN NUMERIC OR = SPACES` (HRLHLHPDF903); a class condition for a function, such as `IF FUNCTION TRIM(X) NUMERIC` (HRLHLHPDF60H); and the classes `DBCS`, `KANJI` and `JAPANESE` (HRLHLHDBCS0ZU903), after `IF` and after `WHEN`.
- Refused by `java` alone: `PERFORM-TYPE` other than `"MF"` in a program with `DECLARATIVES`, `ENTRY` or parameterized sections, and a `PERFORM` which with it comes back after the one it was executed in (HRCDRHCDIR53).

### Data descriptions of Micro Focus

These forms are taken by `check`, `run`, compiled programs and Java:

| Form | Versions | Page |
| --- | --- | --- |
| `LENGTH OF`, `SIZE OF` and `START OF` a qualified name, or of an element (`T(2)`), in a level 78 | those which have the operand | HRLHLHPDF40R |
| `LENGTH OF` a floating-point literal in a level 78 | from level 20 on | HRLHLHPDF40R |
| No `PICTURE`, with a text as `VALUE` | from level 12 on | HRLHLHPDF402 |
| An alphanumeric or edited item in a group with `COMP` or `COMP-3` | all | HRLHLHPDF40Q |
| `FLOAT-SHORT` and `FLOAT-LONG`, the same as `COMP-1` and `COMP-2` | those which have the words | HRLHLHPDF40Q |
| Level 88 of a `COMP-1` or `COMP-2` item, with floating-point literals; testing it is a comparison with such an item, refused by default (point `UAR001`) | all | HRLHLHPDF40R |
| `RENAMES` of another level 66 | Server Express from 2.2 on (its book has it from 2.0.11 SP1 on; 2.0 forbids it), and all from level 12 on | HRLHLHPDF40L |
| `VALUE` with `FROM` and `TO` for the elements of a table | from level 12 on | HRLHLHPDF40R |
| `THREAD-LOCAL-STORAGE SECTION`, as `WORKING-STORAGE`, in a program; in a method not yet: refused before the run | those which have the section | HRLHLHPDF304 |

External floating-point items (`PIC +9.9(3)E+99`, 1 to 16 digits, actual or assumed point) are taken by `check`, `run`, compiled programs and Java for Micro Focus: their size (HRLHLHPDF40G), a text literal of the external form as `VALUE` (HRLHLHPDF40R), exact `MOVE` to and from numbers, numeric-edited items, `COMP-1`, `COMP-2` and other external floating-point items (HRLHLHPDFA02, HRLHLHCLANU036), group moves as characters, `DISPLAY` of the stored bytes, reference modification as an alphanumeric item (HRLHLHCLANU045F005), and `CALL` `BY REFERENCE` and `BY CONTENT`. `JUSTIFIED` is refused (HRLHLHPDF40B, HRLHLHPDF40G). For Micro Focus, an external floating-point item with an actual point in a program with `DECIMAL-POINT IS COMMA` is refused before the run, while an assumed point (`V`) runs; statements outside arithmetic which take a number (`PERFORM n TIMES`, `GO TO ... DEPENDING ON`, `SET ... UP BY`, `ADVANCING`, a pointer `UP BY`, `ALLOCATE` size, `LINAGE`) are refused with the picture refusal. Not yet: zero, a last digit which would be cut or rounded, an equivalent internal value where `COMP-1` and `COMP-2` differ, an exponent outside ±99 and bytes which are not the form of the picture (refused when the `MOVE` runs); `VALUE` other than the exact external text; an elementary `MOVE` between external floating-point and alphanumeric or alphanumeric-edited data (HRLHLHPDFA02); arithmetic, comparison, `EVALUATE`, testing a level 88, class conditions (HRLHLHPDF60H), `INSPECT`, `SORT` or `MERGE` keys, `INITIALIZE`, `ACCEPT`, `STRING`, `UNSTRING`, `SEARCH`, `CALL BY VALUE`, intrinsic functions, JSON and XML, `EXEC SQL` host variables, screen and report items. IBM and GnuCOBOL keep their refusal of the picture.

`ANY LENGTH` as a parameter `PIC X` of a program is taken by `run` and compiled programs, not by Java: contained programs from 2.1 to 4.0, outermost programs from 5.0 on (HRLHLHPDF403; lrpdf4 of Net Express 4.0; [guide](../../using/any-length.md)).

### Structure of a program of Micro Focus

These forms are taken by `check`, `run`, compiled programs and Java:

- The first program of a file without an Identification Division or `PROGRAM-ID`: its name is that of the file (HRLHLHPDFX01), with `CASE` in the letters of the file (HRCDRHCDIR1R). A later one is refused.
- A program without a Procedure Division, which does nothing (HRLHLHPDF601). One of sentences alone, without the header of its Procedure Division, is not yet executed and is refused. A division before the header of a program or class, which would be such a program without a name, is refused in the source which starts the run and told as a warning in another one, or refused there too if it takes in the `PROGRAM-ID` (HRLHLHPDF101, [sources which execute nothing](../../using/source-units.md)).
- A header behind the program name, on its line or in area B of the next one, in fixed and variable format (HRLHLHCPRO01U984 to U986), in every dialect. With `PROGID-COMMENT` it is a comment (HRCDRHCDIR94). A header in the comment-entry of `AUTHOR` and its like is told, and other text in area A behind it is refused (HRLHLHPDFX01), but not with `OSVS` and `DOSVS` ([guide](../../using/source-units.md#a-header-behind-the-program-name-or-in-a-comment)).
- A `COPY` before the Identification Division or directly before `PROGRAM-ID` whose text is not there: the program behind it is one program, named by its `PROGRAM-ID` or, without one, by its file, and `check` and `lint` tell only that the copybook was not read (HHCLCHCALL17). A prototype (`IS EXTERNAL`, `IS PROTOTYPE`) or a `PROGRAM-ID` after another division keeps the result it had.
- An intrinsic function without the word `FUNCTION`, where the `REPOSITORY` paragraph has it with `INTRINSIC`, or has `FUNCTION ALL INTRINSIC` (HRLHLHPDF206), from Net Express 3.1 and Server Express 2.0 on. A program which gives one of its own names that of a function of the version set is refused.
- A qualified name in `CURSOR IS` and `CRT STATUS IS` (HRLHLHPDF205).

Functions of the user have [a page of their own](../../using/functions.md). `CHAIN` with `CHAINING` runs in `cobaltite run` and compiled programs for Micro Focus (CHAIN USING identifiers BY REFERENCE); Java, the other forms of USING and [the name of a file](../../using/calls.md#chain) are not yet done. Not yet: `EXEC` of a text-name.

### TYPEDEF at level 77 of Micro Focus

`TYPEDEF` on an elementary item of level 77 is taken in every version of Micro Focus, as at level 01, by `check`, `run` and Java; at levels 02 to 49 it is refused (`check.types.typedef-level`).

- The syntax rule says level 01 only (HRLHLHPDF40P of 2.1 to 11.0, and the Language References back to COBOL 3.2).
- The example of call prototypes declares the C base types as "Level 77's that map all the basic C data types to COBOL typedefs" (`sample.cpy` of HRLHLHEXAM02 and HRLHLHEXAM01, lhexam02 of Server Express 4.0 SP2, Additional Topics of COBOL 3.2), and h2cpy writes level-77 typedefs (prh2cp).
- No COBCH message ties `TYPEDEF` to a level, so the example is followed (PM ruling). Search record: [evidence](../../evidence/README.md#mf-typedef-level-77).
- Tests: `micro_focus_typedef_at_level_77_hrlhlhexam02` of `cobaltite-semantics` (`sample.cpy` as written), `typedef_at_level_77_hrlhlhexam02` of the interpreter and of Java.

### Routines of the compiler's library

**A `CALL` of a routine of the library which Cobaltite does not have is named before the first statement, and the run ends where it is reached, also with `ON EXCEPTION`.** What to do: [library routines](../../using/library-routines.md).

| Dialect | List | `run`, compiled, Java | `check`, `lint`, graph |
| --- | --- | --- | --- |
| Micro Focus | the names and numbers in the books of Enterprise Developer 11.0, Visual COBOL 11.0 and Object COBOL 4.1, and a few in older ones, for all versions | ◐ 28 are executed, [see below](#routines-of-micro-focus-which-are-executed); of `X"AF"` (HRCLRHCALL6W) some functions are; the others are named, not executed | ✔ |
| GnuCOBOL | `cobc --list-system` of 3.2, in capitals only | ◐ named, not executed, also if a given program has the name | ✔ |
| IBM | the services which the Programming Guide and the Migration Guide of Enterprise COBOL 6.4 name | ◐ named, not executed | ✔ |
| RM/COBOL, ACUCOBOL-GT | the subprogram libraries of their books | ✘ no `CALL` is executed | ✔ |

- Other names are missing programs: `ON EXCEPTION` is taken.
- A given program of the name takes the place of the routine, but for GnuCOBOL. In Java `[[calls]]` is not taken.
- Not yet: a list for Fujitsu and Hitachi, as none is made from their books.

#### Routines of Micro Focus which are executed

| Routines | Pages (Enterprise Developer 7.0) | `run`, compiled | Java | `check`, graph |
| --- | --- | --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | HRCLRHCALL53, HRCLRHCALL52, BKPPPPLIBRS092 | ◐ but for a character of two bytes whose second byte is a letter, which no page settles (`UCA042`), and `CHARSET"EBCDIC"` (HRCLRHCALL13) | ◐ by a literal | ✔ |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP`, `CBL_NOT` | HRCLRHCALL0E, HRCLRHCALL1E, HRCLRHCALL3I, HRCLRHCALL5H, HRCLRHCALL1T, HRCLRHCALL2Q, HRCLRHCALL3F | ✔ | ◐ by a literal | ✔ |
| `X"F4"`, `X"F5"` | HRCLRHCALL74, HRCLRHCALL75 | ✔ | ◐ by a literal | ✔ |
| `CBL_CREATE_FILE`, `CBL_OPEN_FILE`, `CBL_READ_FILE`, `CBL_WRITE_FILE`, `CBL_CLOSE_FILE`, `CBL_FLUSH_FILE` | HRCLRHCALL1O, HRCLRHCALL3G, HRCLRHCALL3K, HRCLRHCALL57, HRCLRHCALL1K, HRCLRHCALL25, HRCLRHCALL7J | ◐ but for a file in a library (`.lbr`), the locks on bytes, `CHARSET"EBCDIC"` (HRCLRHCALL04), and what no page settles (`UCA051`, `UCA053` to `UCA056`) | ◐ by a literal | ✔ |
| `CBL_CHECK_FILE_EXIST`, `CBL_COPY_FILE`, `CBL_DELETE_FILE`, `CBL_RENAME_FILE` | HRCLRHCALL1I, HRCLRHCALL1M, HRCLRHCALL1S, HRCLRHCALL3R, HRCLRHCALL7J | ◐ but for a file in a library (`.lbr`), a datastore URL, `CHARSET"EBCDIC"` (HRCLRHCALL0A), and what no page settles (`UCA057`, `UCA059`, `UCA060`) | ◐ by a literal | ✔ |
| `CBL_CREATE_DIR`, `CBL_DELETE_DIR`, `CBL_CHANGE_DIR`, `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR` | HRCLRHCALL1N, HRCLRHCALL1R, HRCLRHCALL1H, fhdire (Server Express 4.0 SP2), HRCLRHCALL2C | ◐ but for `CHARSET"EBCDIC"` (HRCLRHCALL0A), and what no page settles (`UCA057`, `UCA058`, `UCA060`, `UCA061`) | ◐ by a literal | ✔ |
| `CBL_SPLIT_FILENAME`, `CBL_JOIN_FILENAME`, `CBL_LOCATE_FILE` | HRCLRHCALL4D, HRCLRHCALL2S, HRCLRHCALL2T | ◐ but for a file in a library (`.lbr`), `CHARSET"EBCDIC"` (HRCLRHCALL0A), and what no page settles (`UCA061` to `UCA065`) | ◐ by a literal | ✔ |
| `CBL_ALLOC_MEM`, `CBL_FREE_MEM` | HRCLRHCALL1B, HRCLRHCALL27 | ◐ but for what no page settles (`UCA069` to `UCA077`) | ◐ by a literal | ✔ |

- The status goes to the item of `RETURNING`, else to `RETURN-CODE` (HRCLRHCALL18): a file status for the byte-stream files, whole files and folders (HRCLRHCALL7J), numbers of their own for `CBL_GET_CURRENT_DIR`, the routines for names and those for memory (157 and 181), 0 for the others. The logic routines leave `RETURN-CODE` as it is (HRCLRHCALL0E).
- In Java also refused: an argument whose length or place depends on `OCCURS DEPENDING ON`, and a length which goes over the end of an item of the `LINKAGE SECTION`.
- `BY VALUE LENGTH OF item SIZE 4` is taken for every `CALL`, as HRCLRHCALL2C has it.

### Products which programs use

| Product | Version | What comes from it |
| --- | --- | --- |
| CICS Transaction Server | 5.2; 5.3 for `DOCUMENT` and `WEB`, browses, the values of EIBFN, EIBRCODE and EIBRSRCE, with pages of 5.4 and 5.5 for media types and CVDAs; the Intercommunication Guide 5.3 (SC34-7415-00) for function shipping; the Application Programming Guide 5.3 (SC34-7401-00) for the translator options | the commands, and those shipped to remote systems |
| CICS/MVS | 2.1.2 (1991), where the pages of CICS TS are silent: CICS-Supplied Transactions (SC33-0511-1), Messages and Codes (SC33-0514-2) and the Application Programmer's Reference (SC33-0512-1) | the chaining of CSPG and its levels; an address without a record in an entry-sequenced file |
| Language Environment | z/OS 1.13 | the symbolic feedback codes |
| Micro Focus Unit Testing Framework | Visual COBOL 11.0, whose pages those of 5.0 to 10.0 and of Enterprise Developer 5.0 to 11.0 repeat; the tutorials CBVCEL00_1100_NAUT and CBVCEL00_1100_01_JVUT | the runner `cobaltite test`, interpreted, compiled (`--compiled`) and in Java (`--java`), `mfunit.cpy`, the unit test routines, the reports, coverage of each test case (`--coverage`, [coverage.md](../../execution/coverage.md#unit-tests)); see [mfunit.md](../../execution/mfunit.md) |
| Hitachi HiRDB | 10 | SQLCA, SQLDA, SQLCSNA |
| Oracle Database, for the interpreter of PL/SQL | 19, 21, 23, 26 (`kind = "oracle:V"` with `plsql = "interpreter"`) | the interpreter of PL/SQL: the texts of 19 and 21 from the 19c and 21c tabs of the error help pages and Database Error Messages 19 and 21, those of 23 and 26 measured on Oracle AI Database 26ai Free 23.26.4; the extended iterators of `FOR` and `OTHERS` of a qualified expression (21c) are refused for 19; the bytes of CHAR and VARCHAR2 in the database character set of each release (3-1, 4-23) ([input.md](../../using/input/interpreters.md#the-interpreter-of-plsql), [evidence.md](../../evidence/plsql.md#plsql-versions)) |
| Micro Focus Dialog System | 2; for character mode that of Net Express 3.0 | the control blocks `DS-CNTRL.MF`, and `DS-CNTRL.ANS` for character mode. The two with the same name have other items. Which one is meant is told by the names in the program itself, such as `DS-SYSTEM-ERROR-NO` or `DS-PANEL-NAME` for character mode. Without any it is the one for graphical screens. `--dialog-system graphical` or `character`, and `dialog-system` in a `cobaltite.toml`, say it. |
| Hitachi OpenTP1 | Version 7: プログラム作成リファレンス COBOL言語編 3000-3-D55-A0 (2024) and プロトコル TP1/NET/TCP/IP編 3000-3-D70-50 (2024) | the `CALL` interface with `[opentp1]` in `cobaltite run`: CBLDCRPC OPEN, CLOSE and synchronous, chained and no-answer CALL to services which the description answers or service programs of the run execute, CBLDCRSV MAINLOOP with the service requests of the description, CBLDCADM COMPLETE, CBLDCTRN, CBLDCLCK, CBLDCLOG PRINT, CBLDCJNL UJPUT, the message calls of CBLDCMCF on TP1/NET/TCP/IP (OPEN, CLOSE, MAINLOOP, RECEIVE, SEND, REPLY, COMMIT, ROLLBACK RTN, CONTEND, TEMPGET, TEMPPUT) in an MHP service group, and CBLDCDAM and CBLDCTAM but for the shutdown and the state of tables, on files of the host, which separate runs have together only while all of them read (with 3000-3-D51-A0, 3000-3-D52-E0 and 3000-3-D53-C0), TPCALL, TPSVCSTART and TPRETURN of XATMI, and all calls of TX; the other programs and request codes are refused with their pages (the asynchronous and conversational calls of XATMI; synchronous and timer calls of MCF), and so is an MHP for an MCF event such as ERREVT3, and an end of an MHP which gives that event or a SEND which asks for SCMPEVT unless `mcf-events = []` says that the system has no such MHP; compiled programs execute the single-process base of `[opentp1]` (no `requests`, service program of RPC or XATMI, MCF or DAM/TAM files) as `run` does and refuse descriptions outside it before the start; Java refuses `[opentp1]`; with the dialects `HITACHI` and `HITACHI64` these calls are refused as every `CALL`, so they need the rules of another one, such as `MF`; see [input.md](../../using/input/README.md#opentp1); the copybooks of XATMI and TX, whose version we did not note |
| IBM MQ | the IBM MQ 9.4.x reference: the pages of the calls and of MQMD, MQOD, MQPMO, MQGMO, MQCNO ([evidence.md](../../evidence/cics-mq.md#ibm-mq-calls)); the C client 9.4.5.1 | the calls of the MQI in the mode "ibm-mq" of `cobaltite run` and of compiled programs, which do the same: 12 made, each tested against a real queue manager both ways, 13 refused with their pages; Java refuses `[mq]` ([communication.md](../../execution/communication.md#ibm-mq-the-mode-ibm-mq)) |
| Db2 for z/OS, Oracle Pro\*COBOL, IBM MQ | we did not note it | copybooks, and what the precompilers make of items |

## Features

| Feature | Command line | Desktop application |
| --- | --- | --- |
| Syntax tree, XML | `parse` | ✔ |
| XPath 1.0 | `query` | ✔ |
| Statistics per file | `batch` | ✔ overview, export to CSV |
| Text which is not known to the grammar | `unknown` | ✔ |
| Syntax which not all dialects have | `dialects` | ✘ |
| For which compiler the sources were written | `detect`, [how](../dialect-versions.md#how-detect-decides) | ✘ |
| Strict mode | `--strict` | ✔ |
| `COPY`, `REPLACE`, `EXEC SQL INCLUDE` | `--preprocess` | ✔; which file a name stands for, by dialect: [sources.md](sources.md#cobcpy-and-copypath); MF: what `REPLACE` changes, and `REPLACE` in `EXEC SQL`, refused: [guide](../../using/replace.md); where `REPLACE` ends, by dialect: [guide](../../using/replace.md#end-of-replace) |
| COBCPY and COPYPATH, in the order of each version, see [sources.md](sources.md#cobcpy-and-copypath) | `--cobcpy`, `cobcpy` in `[copybooks]`, `COPYPATH`, `COPYDIR` | ✔ Micro Focus (HHBUCHCOMP0D, HRCDRHCDIRCQ; COPYDIR from 11.0 on, nge1742953117033) and GnuCOBOL (cobc 3.2); not read for the others, as their compilers do not read it |
| `directives.mf` from 9.0 on, `directives.CONFIG.mf` from 11.0 on, and `set` in `cobopt`, see [options.md](options.md) | the files, `MFCROW_CONFIG`, `MFCROW_DISABLE` | ✔ Micro Focus (yqb1776857029111, chw1776857187575, pby1745568686328 of 12.0; 10.2.2.1.2 of cycobc); what the pages leave open is refused |
| Variables for conditional compilation | `-D` | ✘ |
| Built-in copybooks | `--preprocess`, `--sql` | ✔ |
| Record layouts | `layout` | ✔ |
| The rules of a dialect, and where each is from | `rules` | ✘ |
| Undefined and ambiguous names, wrong data descriptions | `check` | ✔ |
| Code which is never executed | `check` | ✔ |
| Values never used, items without a value | `check` | ✔ |
| Calls between programs, also by `EXEC CICS LINK` and `XCTL`, and by `RETURN TRANSID` and `START` if `[cics.transactions]` in `cobaltite.toml` (or `--transaction`) says which program a transaction starts; with containers and the data of `START`; a container is also compared with the programs to which it is passed on, by a channel named with a literal, an item of known value, or an item which only `ASSIGN CHANNEL` set, the current channel ([cics.md](../../execution/cics.md#storage-and-channels), dfhp3_ch_curif, dfhp4_assign). A call with an item goes to the programs which its `VALUE`, `MOVE` of a literal and `MOVE` from another item of which these are known give, also for a group, whose items give values one after the other (at most 64), and an entry of a table of names, a table in an item which `REDEFINES` one with the names as `VALUE`s (that of a literal subscript, or any of them as candidates); for the others `check` tells why they are not known, such as `ACCEPT` or a parameter, and names the literals the item gets all the same, as candidates: at least these programs | `check` with several files | ✔ in projects |
| Items and constants of the wrong type or length | `check` | ✔ |
| Flow of control | `flow`, as text | ✔ as a diagram |
| Where items are set and used | `uses` | ◐ references, without telling which |
| Flow of data to files, tables, screens and programs, and which program copies which book, by `COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE` | `analyze`, as JSON lines for a graph database ([graph-export](../../ai/graph-export/README.md)) | ✔ as a diagram |
| Definitions, references, search in a project | ◐ `find`, see [below](#exporting-a-project-and-finding-in-it) | ✔ |
| Executing programs | `run`, `ir` | ✔ in a terminal, with a description (`--input`) or arguments; without `--switches`, `--mcs` and `--debugging` |
| SQL which programs put together, found by executing them | `sql` | ✔ in the diagram of data |
| Messages between programs which run at the same time, see [communication.md](../../execution/communication.md) | `mcs`, and `--mcs` for `run` | ✘ |
| Unit tests of the Micro Focus Unit Testing Framework, see [mfunit.md](../../execution/mfunit.md) | `test` | ✘ |
| Translating to Java | ◐ `java` | ◐ the same |
| Compiling to native programs, see [below](#compiling-programs) | ◐ `compile` | ✘ |
| What is legal but doubtful, see [lint.md](../../using/lint.md) | `lint` | ✘ |
| Laying out sources, see [formatter.md](../../using/formatter.md) | `format` | ✘ |
| Coverage of runs, see [coverage.md](../../execution/coverage.md) | `run --coverage`, `coverage` | ✘ |
| Editing sources | – | ✘ |
| Export of calls, external programs and copybooks to CSV, see [below](#exporting-a-project-and-finding-in-it) | `export` | ◐ the overview, export to CSV |

### Exporting a project, and finding in it

`cobaltite export --project DIR -o OUT` indexes the project as the desktop application and the
language server do, with the same index, and writes five CSV files (RFC 4180) to the folder `OUT`.
Paths are relative to the project. `export`, `find` and `analyze` take the settings of the project only: an option such
as `--dialect`, and sources for `export` and `analyze`, are refused.

`export` and `find` keep the index in `.cobaltite/index.json` in the project (`--index FILE` puts it elsewhere,
`--no-cache` keeps nothing), so that the next run indexes only the files for which something changed: the file,
its settings, this program, or what indexing it read besides it. That is what it is told while it reads the file:

- The folders it listed to find copybooks, so that a copybook which now comes before the one found, in an earlier
  folder or by an earlier extension, or one which was missing, makes it indexed again, also when only a file which
  is not the copybook came into such a folder.
- The files it read or looked for, such as copybooks, `cobol.dir`, files of directives and rule files.
- The environment variables it used, and `COBDIR` and `COBOPT`.

A file is written
next to the index and then put in its place, so that it is never half written; one which cannot be read, or which
this program did not write, gives a warning, and all files are indexed again. With `--index`, a file which is no index is
[refused and left as it is](../../using/written-files.md). Add `.cobaltite/` to the ignored
files of a repository.

| File | Columns |
| --- | --- |
| `calls.csv` | `file`, `line`, `caller`, `callee`, `kind`, `name`, `found`, `unknown`, `known`, `within`, `caller within`: one row for each program a call can go to; `found` is the file of that program in the project, empty for an external program and for one which only another program contains, as the call does not reach it; for a call of which the programs are not known, one row with an empty `callee` and why they are not known in `unknown`; `known` is `yes` if all the programs of the call are known, `partly` if only some are, whose rows have the reason in `unknown` (at least these programs), and `no` if none are; `within` is the program around the one which is called, `OUTER` or `OUTER/MID`, empty if it is in none, and `caller within` the one around the caller ([calls of contained programs](../../using/contained-calls.md)) |
| `call-graph.csv` | `caller`, `callee`, `calls`, `known`, `within`, `caller within`: one row for each program which calls another one, with how many calls lead there; programs of one name in programs with different names have rows of their own, told apart by the last two columns as in `calls.csv`, while two files with the same program name around it share a row ([calls of contained programs](../../using/contained-calls.md#what-the-lists-do-not-tell)); `known` is `yes` if one of them is known in full, `partly` if the callee is only a candidate of all of them |
| `external.csv` | `program`, `caller`, `file`, `line`: the calls to programs which are not in the project, or which the call does not reach |
| `missing-copybooks.csv` | `copybook`, `library`, `file`, `programs`, `copied in`, `line`: the copybooks which were not found; `file` is the program's file, `copied in` the file with the `COPY` |
| `copybooks.csv` | `copybook`, `path`, `file`, `programs`, `copied in`, `line`: where each copybook which was found is copied, and by which programs |

`kind` is `static` for a call with a literal and `dynamic` for one with an item. Options of the
compiler which make a call with a literal dynamic, such as `DYNAM` of IBM, are not looked at. The
programs of a call with an item are those which `check` finds: its `VALUE`, `MOVE` of a literal and
`MOVE` from another item of which these are known. Where the item also gets something else, such as by
`ACCEPT`, the literals it gets are kept as candidates, with `partly` in `known`. A group has the values of its
items one after the other, from their `VALUE` and `MOVE` and those of the group, at most 64 of them; with more none
is told. An entry of a table of names, a table in an item which `REDEFINES` one whose items have the names as
`VALUE`s, has that entry's part of them: one entry for a literal subscript, all as candidates for another one.

`cobaltite find --project DIR …` answers with the same index, as CSV on the standard output:

| Form | Answer |
| --- | --- |
| `find callers PROG` | the calls to `PROG`, with the columns of `calls.csv`; `OUTER/PROG` is the one in `OUTER`, here and for `callees`, `path` and `copybooks` |
| `find callees PROG` | the calls from `PROG` |
| `find unresolved` | the calls of which not all programs are known, with the columns of `calls.csv`: `no` in `known` for those of which none is known, `partly` for those with candidates |
| `find path FROM TO` | the shortest chain of known calls (not those which are known only in part) from `FROM` to `TO`: `step`, `program`, `file`, `line` of the call, `within`; it goes from program to program, so not through one which a call does not reach; exit code 1 if there is none |
| `find table NAME [OPERATION]` | `program`, `table`, `operation`, `file`, `line`: the programs which use the table, by its whole name or its last part (`CUSTOMER` finds `SHOP.CUSTOMER`); `OPERATION` is `SELECT`, `INSERT`, `UPDATE`, `DELETE` or `MERGE` |
| `find copies COPYBOOK` | where the copybook is copied, with the columns of `copybooks.csv` |
| `find copybooks PROG` | the other way round: the copybooks which the file of `PROG` copies, also those which were not found (empty `path`), with the same columns |

The tables come from the `EXEC SQL` in the source only, not from dynamic SQL, which only
[`cobaltite sql`](../../using/input/README.md#finding-dynamic-sql) finds. The table a statement changes has the
statement's operation, the tables it reads have `SELECT`; `DECLARE CURSOR` counts as `SELECT`.

- [Source formats and embedded languages](sources.md)
- [Executing programs](execution.md)

## Translating to Java

`cobaltite java` makes a class of each program, for Java 17 or later, and refuses a
program with anything which is not supported. It follows the rules of
`--dialect IBM`, and nearly all of those of `--dialect GC`, `--dialect ISO:1985` and `--dialect MF`. A program which needs another one
is refused with the name of the rule, such as `run.arithmetic = "limited-31"`. Measured by the merge test (`COBALTITE_NIST_JAVA=1` of
`tests/nist.rs`): of the 392, 403 and 403 programs of the COBOL 85 test suite for `IBM`, `GC` and `ISO:1985`,
384, 387 and 386 are translated, and each gives the same report as with `cobaltite run`. No test pins these
counts yet.

Files translated together may have different dialects, rules and encodings (the `[[override]]`s of a project),
as with `cobaltite run` ([how](../../translation/java.md#programs-and-calls)):

- each program follows the dialect and rules of its own file, and its literals have the bytes of the encoding of its own file;
- `RETURN-CODE` goes to the calling program as a number, by a `MOVE` where the dialects describe it otherwise, in `run`, compiled programs and Java, but not yet in Java what a program of Micro Focus gives with `GOBACK GIVING` or `EXIT PROGRAM GIVING`; a program of Micro Focus stops at the `CALL` of one of another dialect ([guide](../../using/calls.md#return-code-of-a-program-of-another-dialect));
- `run.invalid-zoned` and `run.zoned-moves` hold for the whole run, and are those of the program it starts with, as in the interpreter;
- a program which can be reached from two programs that start runs, whose `run.invalid-zoned` or `run.zoned-moves` differ, is refused: what it does would depend on where the run started;
- a class which a program invokes is in the runs of that program (Micro Focus OO COBOL: any class, as an object reference can be of any);
- programs which no program translated with them starts (one with parameters which nobody calls) keep their own `run.invalid-zoned` and `run.zoned-moves`; one which calls another with other ones is refused, as no run can have both.
- Tests: `crates/cobaltite-java/tests/mixed_sources.rs`, against the interpreter; `settings_of_the_project` of `apps/cobaltite-cli/tests/terminal.rs`.

For Micro Focus these are also:

- Data without a `VALUE`, which has spaces, arithmetic with 40 digits, its `DISPLAY` of numbers, and
  `COMP-5` and `COMP-X`, also `BINARY(n)` and `COMP-5(n)`, which keep the last bytes of a number with its sign.
- Its files: records of different lengths with their headers, and `LINE SEQUENTIAL`.
- Constants of level 78, `TYPEDEF`, `FDCLEAR`, `DECLARE`, parameterized sections and pointers are translated too; a parameter `BY REFERENCE` of a section
  is the storage of its argument, also when the section uses that by its own name or gets the same record twice.
- Recursive programs are translated as well.
- `COMP-1` and `COMP-2` of Micro Focus are
  translated as far as `cobaltite run` executes them: moved, shown with an exponent and in groups. A `MOVE` to a fixed-point item cuts the exact binary value, and
  one to `COMP-1` or `COMP-2` stores the nearest number ([floating-moves.md](../../using/floating-moves.md)). `COMPUTE` of one such item alone
  runs. Other computing and comparing with them is refused by both by default (point `UAR001`), but for [receivers which every reading of the pages stores alike](../../unspecified-behaviour.md); with `--unspecified UAR001=unguaranteed` both compute
  them in the register of 40 digits and round a floating-point receiver to the nearest number (`floating_items_unguaranteed_uar001_hrlhlpdf603s005`
  of `crates/cobaltite-java/tests/micro_focus.rs`). Not yet: `java` gives no warning for the point, as it translates all sources in
  one call which does not give back what the lowering accepted (the same for `UDI007`); `run` and `compile` give it.
- Under the directive `NCHAR`, items of class NCHAR (`PIC N`, `USAGE NCHAR` or `JAPANESE`) are refused, as the Java runtime has no
  DBCS items; `cobaltite run` executes them (HRLHLHEDBC0O, HRLHLHEDBC0Y). Without it, items in `USAGE NCHAR` or `JAPANESE` in a group used as a whole are its bytes, as `cobaltite run` refuses all else with them.

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET`, arithmetic with `ROUNDED` and `ON SIZE ERROR` | ◐ exponents only as integer literals from 1 to 100, for IBM also from -100 to -1, and any in floating point. For GnuCOBOL any exponent, for Micro Focus any integer. For Micro Focus a size error without `ON SIZE ERROR` whose value is undefined ends the program, as in `run` ([semantic-rules.md](../../execution/semantic-rules.md#micro-focus)). For Micro Focus an index in `MOVE` is refused, and a text literal which is no integer gives zero with a warning ([numbers](../../using/numbers.md)). Not yet for Micro Focus: a `MOVE` of a function to `RETURN-CODE` and to an edited item with that subscript ([what to write](../../using/move-subscripts.md#what-stops-now)) |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `STOP RUN`, `STOP` with a literal, `DISPLAY`, `SEARCH` | ◐ for Micro Focus not yet some forms of `WHEN` and `PERFORM-TYPE` ([list](#perform-abbreviated-conditions-and-set-to-true-of-micro-focus)). `STOP` with a literal as SC27-8713-03, p. 457 has it; refused in a run which uses the screen |
| `PROGRAM COLLATING SEQUENCE`, `COLLATING SEQUENCE` of `SORT` and `MERGE` | ✔ for comparisons of characters, keys, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN`, and `ORD` and `CHAR` where the rules of the dialect say so |
| `NATIVE"EBCDIC"` of Micro Focus without `CHARSET"EBCDIC"` | ◐ as with `cobaltite run` ([guide](../../using/directives.md#the-order-of-characters-with-nativeebcdic)) |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items, tables, pictures with `P`; `COMP-6` (two digits in each byte, no sign) and items with a digit in each byte (`COMP-2` with `COMP2"DECIMAL"`) | ✔ not `ROUNDED` into an edited item with `P`; not `COMP` with `COMP"UNPACKED"`, also a digit in each byte, whose programs are refused when translated (zms1742952256573). The statement `DISPLAY` shows the sign in front with `DISPSIGN(SEP)` of IBM and `DISPSIGN"SEP"` of Micro Focus |
| `COMP-1`, `COMP-2` | ◐ for IBM, also with floating-point literals, no division in fixed point together with a function in floating point and `ON SIZE ERROR`; with `ARITH(EXTEND)` only where it computes as `ARITH(COMPAT)` (SC27-8714-03, p. 800) |
| `REDEFINES`, `RENAMES`, `IS NUMERIC` | ◐ not yet a group which is used as a whole and has an item that redefines a shorter one, where the program does not name the longer one ([guide](../../using/other-results.md#the-first-value-of-a-group-in-java)) |
| Data without a `VALUE` | ✔ starts with the bytes it has with `cobaltite run`, such as `LOW-VALUES` for IBM. A `DISPLAY` or `COMP-3` number whose bytes are not a number is in a `Cobol.Area` only where it may be used before it is set. A group with a `VALUE` has the characters of it, also where its items are numbers or are redefined. Behind a record of data which a longer one redefines it is the byte of `run.data-without-value`, such as spaces or the byte of `DEFAULTBYTE` (HRCDRHCDIR2L), and X"00" for GnuCOBOL (cobc 3.2), with `run` and compiled too ([guide](../../using/other-results.md#the-first-value-of-a-group-in-java)) |
| Groups used as a whole | ✔ numbers keep the characters which are put into their group, as with `cobaltite run`. Not yet for a record which a nested program reads, and for groups which `CALL` sets: there spaces in a number become zeros, and anything else which is not a number ends the program |
| `CALL`, `CANCEL`, `LINKAGE SECTION`, `LOCAL-STORAGE SECTION` | ◐ for the programs given together, the calling one first: a first program with `RETURNING` in its header is refused, as by `cobaltite run` ([what to do](../../using/calls.md#a-program-with-returning-which-was-given-first)). A program which is recursive (`RECURSIVE`, for Micro Focus also a `LOCAL-STORAGE SECTION`) can be called again before it came back, also through others, also with programs in it, parameterized sections and `DECLARE`, but not one which uses pointers or has parameters `BY REFERENCE` of sections, as the interpreter refuses that; others are refused if they can be. The run ends with the exit status of `cobaltite run`: that of the program with `STOP RUN`, or what a called program gave back. `RETURN-CODE` gets what `GOBACK GIVING` or `EXIT PROGRAM GIVING` gives to a `CALL` without `GIVING` as a `MOVE` (Micro Focus). After a shorter record a `CALL` of a dialect of the IBM mainframe uses the rest of the record only as far as the parameter goes, as with `run`; a longer parameter which the program called uses is not taken yet ([the guide](../../using/other-results.md#a-call-with-a-part-of-a-shorter-record)) |
| `ANY LENGTH` as a parameter of a program | ✘ refused before a class is written: `not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it`; pass the length as one more argument, or use `OCCURS UNBOUNDED` ([guide](../../using/any-length.md)) |
| Pointers, `ADDRESS OF`, `SET ADDRESS OF` | ◐ a pointer is a number, the address which `cobaltite run` gives, so the same addresses are shown ²⁸ |
| `BY VALUE`, `RETURNING` | ◐ items need the same description as the parameters. `RETURNING` also of a contained program; not for IBM, whose page forbids it there (Enterprise COBOL 6.4 Language Reference, pp. 263-264). For GnuCOBOL not `RETURNING` with an item. `OMITTED` ✘, and the conditions `IS OMITTED` (HRLHLHPDF60L) and `IS INSTANCE OF` (HRLHLHPDF60M), which `run` executes, are refused with their pages |
| Functions of the user of Micro Focus, `FUNCTION-ID` | ✘ refused at the line of `FUNCTION-ID` ([functions](../../using/functions.md)) |
| `ENTRY` of Micro Focus | ◐ as `cobaltite run` has it ([mfunit.md](../../execution/mfunit.md#entry)), also with `CALL` of a name in an item; a `CANCEL` makes a new object, whose entry points wait for the next `CALL` of the program. Refused besides: `ENTRY` with `USING`; `ENTRY` in a block of statements in another statement, as in an `IF` without its end, which HRLHLHPDF902 does not allow when translating to JVM COBOL; `NEXT SENTENCE` before an `ENTRY` of the same sentence; a `CALL` of an entry point of a program which can be running then, or which has items after `USING` in its header |
| Names of programs, entry points, methods and files in the encoding of the source (Shift_JIS, EUC-JP) | ◐ as `cobaltite run` reads them (HRLHLHPDF902, HRLHLHOOXT07, BKFHFHNAMEU002): a literal when the program is translated, refused if its bytes are no character; an item when it runs, by a decoder of the WHATWG encoding standard in the runtime (`Cobol.nameOf`), the same as that of `cobaltite run` for every sequence of one and two bytes (`names_in_source_encoding`). Only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII; another encoding is refused where a name is read when the program runs. On UNIX (the machine, not `platform` of the rules) a file name beyond ASCII goes to the file system as the bytes of the program, on Windows as its characters; Java gives it characters in the encoding of file names of the JVM (`sun.jnu.encoding`), so it refuses such a name where those bytes differ, as for a Shift_JIS program on a JVM in UTF-8; it checks the parts which go to the file system after the filename mapping, so a Japanese element which `dd_` maps to a path of ASCII is opened. A name with a character of more than one code (X'ED40' and X'FA5C' of Shift_JIS are both U+7E8A) is refused where the interpreter uses the bytes: a variable which the program sets, a part of a file name, a variable of the system looked up on UNIX. So are the names which the class library takes in data ("respondsTo" clbeha0m, "implements" clbeha0b, a Callback clcalb06, an entryCallback clentr09, a SortedCollection), and the names and values of environment variables which the program sets (`DISPLAY UPON ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE`, HRLHLHPDF80D; `SET ENVIRONMENT` of GnuCOBOL), which the filename mapping reads before those of the system (BKFHFHNAMEU002), and the names of signals, sockets and methods of the component framework (clbase0a); `getMessage` of a Callback gives back the bytes of the program (clentr06). The programs of `run_time_names_*` of the interpreter run in both and are compared (`check_groups`). Spaces and X'00' at the end of the name of a file do not count, in a literal and in an item ([who is affected](../../using/other-results.md#spaces-at-the-end-of-a-file-name-in-java)). Not yet: `ACCEPT` from the arguments, the command line and environment variables, and `DISPLAY UPON ARGUMENT-NUMBER` and `COMMAND-LINE` |
| Nested programs, with `COMMON` and `GLOBAL` | ✔ |
| Classes, methods, `INVOKE`, object references | ◐ for Micro Focus, of classes written in COBOL ²⁹. For IBM ✘: its classes are Java classes on z/OS, and Java code for them would have to fit those, see [Translating to Java](../../translation/java.md) |
| `SEQUENTIAL` and `LINE SEQUENTIAL` files, also with several record layouts | ✔ also `ORGANIZATION RECORD SEQUENTIAL` for Micro Focus, in all versions (fhform, BKFHFHORGSS004), and GnuCOBOL; `BINARY SEQUENTIAL` and `RECORD BINARY SEQUENTIAL` for GnuCOBOL. `BINARY SEQUENTIAL` of Micro Focus is record sequential, and line sequential with `RM"ANSI"` (HRLHLHDRMF01U904); the levels 1 to 3 do not have it. A record which `OCCURS DEPENDING ON` makes shorter gives a file of fixed length [the whole record area](../../using/other-results.md#the-end-of-a-short-record-in-java), in relative and indexed files too. The last record of a file of fixed length can be [cut off](../../translation/java.md): it is read as with `cobaltite run` |
| Files of Micro Focus whose name starts a process on UNIX (`>`, `<`, `\|`; BKFHFHNAMES012) | ✔ as with `cobaltite run`, also what it refuses: see [Pipes of Micro Focus](execution.md#pipes-of-micro-focus) |
| Two files of Micro Focus open on one path (HRLHLHCPRO01U019, BKFHFHSHAFS012) | ◐ 9/065, the locks for records with 9/068, and the refusals are as with `cobaltite run`; see [Two files of Micro Focus open on one path](execution.md#two-files-of-micro-focus-open-on-one-path) |
| Two runs of Micro Focus with one relative or indexed file (HRLHLHCPRO01U019, BKFHFHSHAFS012) | ✔ as with `cobaltite run`, also beside it: 9/065, 9/068, sharing and the same refusals, see [Two runs of Micro Focus with one relative or indexed file](execution.md#two-runs-of-micro-focus-with-one-relative-or-indexed-file) |
| Two runs of GnuCOBOL, IBM or ISO 1985 with one relative or indexed file | ✔ as with `cobaltite run`, also beside it: 61, 93, or the run stops, see [the guide](../../using/other-results.md#a-relative-or-indexed-file-which-another-run-has-open) |
| Two `SELECT`s of one run on one indexed file, IBM and ISO 1985 | ✔ as with `cobaltite run`: the records are shared, see [the guide](../../using/other-results.md#two-selects-on-one-indexed-file) |
| `OPTIONAL` files | ✔ with the statuses of the interpreter, also for missing directories |
| Where files are, with a description of the input (`files`, `other-files`) | ✔ as with `cobaltite run`: `files` places them, and without `other-files` opening a file which it does not place ends the run with the message of `run`; read before the program starts, also without `EXEC SQL` (`files_which_the_description_places_docs_using_input`, [java.md](../../translation/java.md#exec-sql)) |
| A description of the input (`COBALTITE_INPUT`) in every program | ◐ `main` reads it before the program starts whenever one is given, also without `EXEC SQL`, files or STOP with a literal, and refuses there the keys Java does not take (`accept`, `calls`, `switches`, `tick` and the others); a `CALL` of a program which is not given then ends the run as in `run`, also with `ON EXCEPTION`; the date and time are its `now` (stopped, or `"computer"`), and without it asking for them ends the run as in `run`; a program started without that `main` reads it before its first statement (`description_without_sql_files_or_stop_docs_using_input`, `stop_with_a_literal`, [java.md](../../translation/java.md#exec-sql)) |
| Debugging lines of programs `WITH DEBUGGING MODE` | ✔ |
| `USE FOR DEBUGGING` | ◐ left out, as by `cobaltite run` without `--debugging`: there is no switch for debugging in Java. What `run` refuses of it, `java` refuses too |
| `INDEXED` and `RELATIVE` files | ✔ the same files as with `cobaltite run`; `READ PREVIOUS` and `UNLOCK` for GnuCOBOL and Micro Focus |
| `SORT` and `MERGE` for files, `RELEASE`, `RETURN` | ✔ [where they cannot be](../../using/sort-files.md) |
| `RECORD VARYING ... DEPENDING ON` | ✔ |
| `RECORD CONTAINS` with another length than the records have | ✔ as with `cobaltite run`: the record area is as long as the clause, and where all records have its length, `WRITE` of a shorter one gives the file the rest of the area. Not for `SORT` files, which are refused with it (IBM: SC27-8713-03, pp. 186-187; Micro Focus: HRLHLHPDF40J, HRCDRHCDIR5H) |
| Declaratives for errors of files: `USE AFTER ERROR` | ◐ the same as with `cobaltite run`, also `USE GLOBAL` ones of a program around the one of the file. That one is needed again before it has come to its end is only found while it was performed after an error, not while a `PERFORM` executes it |
| `ALTER` | ✔ as with `cobaltite run`, also in independent segments, which it renews where the rules say so. For IBM, ALTER in a program with `RECURSIVE` and in a method is refused before the run (Enterprise COBOL 6.4 Language Reference, p. 317) |
| Reports: `INITIATE`, `GENERATE`, `TERMINATE`, `SUPPRESS`, `USE BEFORE REPORTING` | ✔ as with `cobaltite run`, for GnuCOBOL, IBM by COBOL 85, and Micro Focus |
| `CLASS`, `SORT` for tables, `SORT-RETURN`, `RECORD CONTAINS` with another length than the records have in a `SORT` file, the communication module, `SIGN"EBCDIC"` and `CHARSET"EBCDIC"` of Micro Focus | ✘ |
| Switches | ✔ at first as `cobaltite java --switches` tells, which all programs have together in the class `CobolSwitches` |
| `LINAGE`, `LINAGE-COUNTER`, `WRITE` with `END-OF-PAGE` | ✔ the same pages as with `cobaltite run`, but not `LINAGE-COUNTER` of a file of a program around this one |
| `EXTERNAL` data and files | ✔ all programs share them, as with `cobaltite run`. A program which describes an `EXTERNAL` record longer than a program before it fails when it is first called, also if it does not use the record. An `EXTERNAL` file has to have the same description, `FILE STATUS` or not, and `ADVANCING` or not in all programs which are translated together; for Micro Focus `ADVANCING` can be in only some of them if the file has fixed format in all (on a device with `UFI052`), or with `UFI052` if the programs without it describe fixed format. The programs without it must then only write the file and not have it `GLOBAL`: else Java refuses them before the run, not yet done, while `cobaltite run` and compiled programs write the file, and end at the `OPEN INPUT` of a program without `ADVANCING` which also reads it. For Micro Focus [the letters of the literal after `AS` count](../../using/calls.md#capital-and-small-letters-in-external-as). |
| `JSON GENERATE`, `JSON PARSE`, `XML GENERATE` | ✔ as with `cobaltite run`: the same text, `COUNT`, `JSON-CODE`, `JSON-STATUS`, `XML-CODE` and exceptions, for IBM, GnuCOBOL and Micro Focus, and refused with the same text where it refuses; not with items whose place or length depends on an `OCCURS DEPENDING ON` which is not at the end, nor with a part of a group whose length depends on an item |
| `XML PARSE` | ✘ |
| `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT` | ◐ for GnuCOBOL not `STRING` and `UNSTRING` whose operands move in their course ([guide](../../using/string-subscripts.md)); for IBM `ACCEPT` not with more than 80 characters, except `FROM CONSOLE`; not `STRING` into a number of USAGE DISPLAY, which ISO, IBM, RM/COBOL and GnuCOBOL allow and `cobaltite run` executes; for GnuCOBOL not `STRING` into an edited or `JUSTIFIED` item, nor `UNSTRING` into one in floating point; not yet `ACCEPT ... FROM ENVIRONMENT` (HRLHLHPDF801). Operands which share storage as in `cobaltite run` (`URR061`); on IBM only, also `INSPECT TALLYING` whose inspected item shares storage with a text after `BEFORE` or `AFTER` (identifier-4), though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387). `STRING` and `UNSTRING` look for an operand when they come to it, as `cobaltite run` ([guide](../../using/string-subscripts.md#an-operand-which-is-not-there)), but with `STRING` not yet where the characters of an item are not known |
| `ABS`, `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `CHAR`, `CONCATENATE`, `CURRENT-DATE`, `DATE-OF-INTEGER`, `DATE-TO-YYYYMMDD`, `DAY-OF-INTEGER`, `DAY-TO-YYYYDDD`, `FACTORIAL`, `FRACTION-PART`, `HEX-OF`, `HEX-TO-CHAR`, `INTEGER`, `INTEGER-OF-DATE`, `INTEGER-OF-DAY`, `INTEGER-PART`, `LENGTH`, `LOWER-CASE`, `MAX`, `MIN`, `MOD`, `NUMVAL`, `NUMVAL-C`, `ORD`, `ORD-MAX`, `ORD-MIN`, `RANGE`, `REM`, `REVERSE`, `SECONDS-PAST-MIDNIGHT`, `SIGN`, `SUBSTITUTE`, `SUBSTITUTE-CASE`, `SUM`, `TEST-DATE-YYYYMMDD`, `TEST-DAY-YYYYDDD`, `TRIM`, `UPPER-CASE`, `YEAR-TO-YYYY` | ◐ `ORD` only of a single character, no reference modification of the result of `TRIM` and `SUBSTITUTE`, and not with national characters or the subscript `ALL` for those of characters |
| `MEAN`, `MEDIAN`, `MIDRANGE` | ◐ for IBM and GnuCOBOL; ✔ for Micro Focus (HRLHLHCLANU038, pzm1742953020927) |
| `ANNUITY`, `EXP`, `EXP10`, `LOG`, `LOG10`, `PRESENT-VALUE`, `RANDOM`, `SQRT`, `STANDARD-DEVIATION`, `VARIANCE` | ◐ for IBM and GnuCOBOL; for Micro Focus only where `UAR012` is `unguaranteed` ([behaviour no manual settles](../../unspecified-behaviour.md)) |
| `ACOS`, `ASIN`, `ATAN`, `COS`, `SIN`, `TAN` | ◐ for IBM and GnuCOBOL; ✘ for Micro Focus: their result is COMP-2, which is not implemented yet (HRLHLHCLANU038, pzm1742953020927) |
| `E`, `PI`, `NUMVAL-F` | ✔ for Micro Focus `E` and `PI` have the 18 decimals of their pages |
| The subscript `ALL` | ✔ in `SUM`, `MAX`, `MIN`, `RANGE`, `ORD-MAX`, `ORD-MIN`, `MEAN`, `MEDIAN`, `MIDRANGE`, `VARIANCE` and `STANDARD-DEVIATION`, and for GnuCOBOL also in `PRESENT-VALUE`, for IBM also in floating point and with arguments which are computed |
| `DISPLAY` of a function which gives a number | ◐ for GnuCOBOL, also with the subscript `ALL`; not of `MEDIAN` of `RANDOM` |
| Other intrinsic functions | ✘ |
| `OCCURS DEPENDING ON` for a group used as a whole | ◐ not a comparison with a figurative constant, `STRING INTO` and `ACCEPT` of a group whose number of occurrences is outside it, nor `CALL` with a part of the group |
| Items after a table with `OCCURS DEPENDING ON`, and tables with one in them | ✘ where they move with the number of occurrences; ✔ for items which stay (Micro Focus with `NOODOSLIDE`), and for their group, which has [all occurrences](../../using/occurs-count.md) |
| `OCCURS UNBOUNDED` | ◐ as with `cobaltite run` ([guide](../../using/occurs-unbounded.md)); not two such tables in one record, `SORT` of the table, the subscript `ALL` in a function of characters, a part whose length can be 0 with `SSRANGE"3"`, nor in methods and `INVOKE` |
| `EXEC SQL` | ◐ with a description of the input, as `run --input`, without a database: host variables and indicators (`COMP-1` and `COMP-2` too: hexadecimal by the rules of IBM, binary by those of Micro Focus), SQLCA and SQLSTATE, WHENEVER, statements of one row, cursors, dynamic SQL, the SQLDA of Db2 and of Oracle Method 4, the descriptors of ANSI dynamic SQL, the statements of LOBs and BFILEs, the routines of SQLLIB, and most Pro*COBOL and OpenESQL answers; `[database]` of Pro*COBOL through the Oracle JDBC driver (ojdbc11, tested with 23.26.4.0.0 and Oracle Database Free 23.26.4), with what the driver does otherwise than OCI refused ([java.md](../../translation/java.md#a-database-through-jdbc)); DATE, RAW, BINARY_FLOAT and BINARY_DOUBLE, also of cursor variables, as the texts which the database makes, as in `run`, and RAW and LONG RAW into host variables of EXEC SQL VAR RAW, VARRAW, LONG RAW and LONG VARRAW as their bytes, also as in `run`; at a database of the character set of NLS_LANG the bytes of host variables go as they are (as an oracle.sql.CHAR) and texts of CHAR data come as they are (by `getBytes`, [evidence](../../evidence/sql.md#jdbc-bytes)) at a database in AL32UTF8; at one in JA16SJIS, where the driver converts them, texts go as characters but those of host variables whose bytes the characters would not keep, which go as RAWs in UTL_RAW.CAST_TO_VARCHAR2 in SQL statements (refused in blocks, except in their host tables, in CALL and above 2000 bytes, and a second connection without orai18n.jar, ORA-17056), CHAR and VARCHAR2 columns of queries come as their stored bytes from the server (UTL_RAW.CAST_TO_RAW; refused there: FOR UPDATE of a join and functions of a WITH), texts of RETURNING and what a block gives back in a host variable or a host table as their bytes too (DUMP, UTL_RAW.CAST_TO_RAW), LONG columns and cursor variables through DBMS_SQL, and what would differ from `run` is refused: a LONG of more than 32767 bytes, of a scrollable cursor or beside a column of another type than CHAR, VARCHAR2, LONG and NUMBER, CHAR data of a cursor variable beside such a column, a host table which a block uses whole and CALL with a text, which the driver gives only as characters, from which the server drops a first byte of JA16SJIS at the end (GUID-B53EF51C), and CLOBs and codes in the text of statements where their bytes would change. Not yet: what `NOT_YET` of `crates/cobaltite-java/tests/sql.rs` lists (bytes of parameters which the description does not have, through a MOVE, the blocks of the interpreter of PL/SQL, and the SQLCA which GEN-SQLCA of OpenESQL adds, which has no items of the program). The rules are a second implementation, pure Java (`CobolSql.java`); the tests shared with the interpreter keep the two the same ([java.md](../../translation/java.md#exec-sql)) |

²⁸ Pointers in Java:

- Translated: `SET`, `SET UP BY` and `DOWN BY` (for Micro Focus within the record), all comparisons, `DISPLAY`,
  `MOVE` of a pointer, groups with pointers used as a whole, `INITIALIZE`, also `REPLACING DATA-POINTER`, `CALL`
  with pointers, records of the `LINKAGE SECTION` and of files.
- Parameters whose address the program uses, which are then where the argument is, also when the program which
  calls only passes on its own parameter, copies `BY CONTENT` and `BY VALUE` for them, which have storage of their
  own until the call ends.
- Parameters of parameterized sections, `BY REFERENCE` where the argument is and `BY CONTENT` a copy with storage of
  its own for each argument.
- `GIVING` and `RETURNING ADDRESS OF` of Micro Focus, `ALLOCATE` and `FREE`, and `SET ... TO ENTRY` with `CALL` through the pointer.
- Storage which is gone after `CANCEL`, or for `LOCAL-STORAGE` after the call, ends the program where its address
  is used, as in the interpreter.
- `MOVE` and `STRING` between records which share storage by a pointer do what `cobaltite run` does; for Micro Focus a
  `MOVE` to an item which starts within the sender depends on `BYTE-MODE-MOVE` (HRCDRHCDIR8G).
- Refused: a record where a pointer says passed on to a parameter whose address is used, as Java does not know
  which storage it is in, the address of a program in another one, and `SET ADDRESS OF` a `GLOBAL` item of the
  `LINKAGE SECTION` of a program around this one (HRLHLHPDF40A), and, not yet, a record of LINKAGE which is no parameter
  and gets an address in a method of Micro Focus.

²⁹ Classes of Micro Focus in Java:

- With Base and Behavior of the class library, the NilObject, CharacterArray, ByteArray, Dictionary,
  IdentityDictionary, SystemDictionary, SymbolTable, Association, CobolComp5Association, Bag, Array,
  OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, SignedCobolComp5, cobolcompx, cobolpicx,
  CobolPicX32, PicXToObject, Callback, entryCallback, Filename and the ExceptionManager with "raiseException" of
  Base, whose sort method, method, program and exception handler the runtime has the code call, as `run` has them.
- A method can invoke itself; the WORKING-STORAGE of a method, which all its invocations share; the
  `PROCEDURE DIVISION` of a class; `WITH DATA`; class extensions, which a `CALL` registers.
- Refused: a group or an area in the WORKING-STORAGE of a method, a group, table or redefinition which a class
  inherits `WITH DATA`, the class WORKING-STORAGE or `PROCEDURE DIVISION` of a class extension, "copy" of an object
  whose data has groups or tables, and two methods of one paragraph whose names differ only in case.
- `ON EXCEPTION` of `INVOKE` is not in the format of Micro Focus, and the IR refuses it.

Two things are not defined in COBOL, and can differ from `cobaltite run`: what is in
an item without `VALUE`, and, for dialects other than Micro Focus, GnuCOBOL and ISO:1985, a
`PERFORM` which is executed again before it has come back. A note tells of the second.

## Compiling programs

`cobaltite compile` makes a native program with LLVM ([native.md](../../translation/native.md)), which does what
`cobaltite run` does. A program with anything which is not supported yet is refused with its
position.

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, arithmetic and `COMPUTE`, with `ROUNDED` and `ON SIZE ERROR` | ✔ by the rules of every dialect which `run` has |
| `IF`, `EVALUATE`, `PERFORM` in all its forms, `GO TO`, `GO TO … DEPENDING ON`, `ALTER`, `EXIT`, `STOP RUN`, `GOBACK` | ◐ for Micro Focus not yet a class or sign alone after `WHEN` ([list](#perform-abbreviated-conditions-and-set-to-true-of-micro-focus)). For IBM, ALTER in a program with `RECURSIVE` and in a method is refused before the run (Enterprise COBOL 6.4 Language Reference, p. 317) |
| Tables, `OCCURS DEPENDING ON`, reference modification, edited items, `COMP`, `COMP-3`, `COMP-5`, `COMP-1`, `COMP-2` | ✔ |
| `DISPLAY`, `ACCEPT` from the standard input, of the date, the day and the time | ✔ |
| `ACCEPT` and `DISPLAY` on the screen, the `SCREEN SECTION`, `CALL X"AF"` | ✔ on the terminal, or with the `keys` of a description of the input |
| `INSPECT`, `STRING`, `UNSTRING`, `CLASS`, `PROGRAM COLLATING SEQUENCE` | ✔ |
| Intrinsic functions | ✔ not `EXCEPTION-STATUS` nor `EXCEPTION-FILE` |
| Switches | ✔ with `compile --switches` |
| `CALL` of a literal or of a name in an alphanumeric item, `CANCEL`, `LINKAGE SECTION`, nested programs, `GLOBAL`, `COMMON`, `INITIAL` | ✔ for the programs compiled together, and those which a description of the input tells about, `BY REFERENCE`, `BY CONTENT`, `BY VALUE`, `OMITTED` and `RETURNING`, also with the call convention 1024 of Micro Focus, `RECURSIVE` and `LOCAL-STORAGE`, and through a pointer to a program; the condition `IS OMITTED`, which `run` executes, is refused with its page (HRLHLHPDF60L) |
| `ANY LENGTH` as a parameter of a program | ✔ as with `cobaltite run`, for a program which another calls ([guide](../../using/any-length.md)) |
| Functions of the user of Micro Focus, `FUNCTION-ID` | ◐ as `run` has them: in the same source, in front of the program ([functions](../../using/functions.md)) |
| `ENTRY` of Micro Focus | ◐ as `run` has it, also with `USING`, with the same refusals ([mfunit.md](../../execution/mfunit.md#entry)) |
| Sequential, line sequential, relative and indexed files: `OPEN`, `CLOSE`, `READ` (next, previous, by a key), `WRITE` with `ADVANCING`, `REWRITE`, `DELETE`, `START`, `UNLOCK` | ✔ also `ORGANIZATION RECORD SEQUENTIAL` for Micro Focus, in all versions (fhform, BKFHFHORGSS004), and GnuCOBOL; `BINARY SEQUENTIAL` and `RECORD BINARY SEQUENTIAL` for GnuCOBOL. `BINARY SEQUENTIAL` of Micro Focus is record sequential, and line sequential with `RM"ANSI"` (HRLHLHDRMF01U904); the levels 1 to 3 do not have it; `LINAGE`, records whose length is in an item, declaratives, also `USE GLOBAL` ones of a program around the one of the file, `EXTERNAL` files, files in `INITIAL` programs, and a name, FILE STATUS, RELATIVE KEY or length of records in the `LINKAGE SECTION`, in the `LOCAL-STORAGE SECTION`, moved by `OCCURS DEPENDING ON` or in a record which is where a pointer says, found when they are used, as the interpreter finds them |
| `EXTERNAL` data | ✔ |
| Independent segments, which `ALTER` starts anew where the dialect says so | ✔ |
| Arguments, the command line and the environment (`ACCEPT … FROM ARGUMENT-VALUE`, `ENVIRONMENT` and the like, `SET ENVIRONMENT`) | ✔ the program gets its arguments when it is executed |
| `USE FOR DEBUGGING` | ✔ switched on by `COBALTITE_DEBUGGING=1` when the program is executed, as `run --debugging` does |
| `STOP` with a literal | ✔ |
| `--input` (a description of the input), `--mcs` | ✔ as `COBALTITE_INPUT` and `COBALTITE_MCS` when the program is executed |
| `SORT` and `MERGE` with `USING`, `GIVING`, `INPUT PROCEDURE`, `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`, `SORT-RETURN`; `SORT` of a table | ✔ |
| The report writer | ✔ |
| The communication module | ✔ with the messages of a description of the input, or the system of `COBALTITE_MCS` |
| Pointers, `ADDRESS OF`, `ALLOCATE`, `FREE`, `BASED`, `PROCEDURE-POINTER`, `FUNCTION-POINTER`, `PROGRAM-POINTER`, `SET … TO ENTRY` | ✔ as the interpreter has them, with its addresses |
| `EXEC SQL`, also `PREPARE`, `EXECUTE`, cursors, `DESCRIBE`, an `SQLDA` and `WHENEVER` | ✔ with a description of the input, which has [what it gives](../../using/input/sql.md#sql), as `run --input` |
| `EXEC CICS` | ◐ with a description of the input, as `run --input`; `LINK` ends the run as not supported where a program at the new link level has storage which still has a `COMMAREA` or whose address was given (see [native.md](../../translation/native.md)); the tasks which `START` starts come after the first one, as with `run`; function shipping and the code pages of containers as with `run`. With `CHARSET"EBCDIC"` only the commands whose characters are names and texts which CICS sets run, with the EIB in EBCDIC, and `LINK` and `XCTL` to programs which only the description tells of, whose values are put converted to EBCDIC; the rest is refused ([CHARSET"EBCDIC"](../../execution/cics.md#charsetebcdic)) |
| DL/I | ◐ `EXEC DLI` with a description of the input, as `run --input`, and the PCBs as the parameters of the first program, and `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'`, of whose arguments [only the bytes which the call uses](../../using/input/README.md#an-io-area-which-is-filled-in-part) need a value; `F` and `L` together in `ISRT` are refused where no page tells which counts (`UDL005`) |
| `JSON GENERATE`, `JSON PARSE`, `XML GENERATE`, `XML PARSE` | ✔ as `run` has them |
| Object-oriented COBOL | ◐ for Micro Focus, of classes written in COBOL, with Base and Behavior of the class library and the NilObject, which `NIL` and a null object reference refer to, CharacterArray, ByteArray, the collections and the classes of intrinsic data, class extensions, the `PROCEDURE DIVISION` of a class, which sets the data of its class object, and `WITH DATA`, and SortedCollection, Callback, entryCallback, Filename and the ExceptionManager with "raiseException" of Base, whose sort method, method, program and exception handler the runtime calls, as `run` has them; refused, as by `run`: `STATIC` in the `OBJECT` paragraph, `EXTENSION`, `REDEFINE` and `ASYNC` of `METHOD-ID`, and by default a method with the name of a `PRIVATE` one of a superclass ([list](oo-micro-focus.md#methods-and-invoke), HRLHLHPDFX06); refused when it is executed: an item which is not an object reference after `RETURNING` of "invoke" of a Callback or an entryCallback; refused when compiled: the condition `IS INSTANCE OF`, which `run` executes (HRLHLHPDF60M). For IBM ✘ |

It is tested on Linux and on Windows, see [native.md](../../translation/native.md#windows). On Linux, of the
COBOL 85 test suite, all 392 programs are compiled by the rules of `IBM`, and 395 of 403 by
those of `GC` and of `ISO:1985`, all but the 8 of the communication module, which need a
description of their input; each gives the report which `cobaltite run` gives.

## What it was compared with

| What | With | Result |
| --- | --- | --- |
| Syntax trees | Koopa in Java, on the COBOL 85 test suite | the same, except for noted corrections |
| Strict mode for `GC` | GnuCOBOL 3.2, on its own test suite | objects to 7 of the programs which it compiles |
| Record layouts for `GC` | GnuCOBOL 3.2, 12,266 items of random records | no differences |
| Where items are used | `cobc -Xref`, 423 programs of the NIST suite | about 97 % of 129,223 references the same; the rest was sampled |
| Executing programs for `GC` | GnuCOBOL 3.2, 179 random programs with arithmetic, strings and `SEARCH` | 39,402 lines of output, no differences; leaves out mistakes of GnuCOBOL, see [fuzz_cobc.rs](../../../crates/cobaltite-interp/examples/fuzz_cobc.rs) |
| Indexed and relative files, `SORT` and `MERGE` for `GC` | GnuCOBOL 3.2, 8 programs written for it | the same, except for the mistakes named above and what is not defined |
| Executing programs for `IBM` | GnuCOBOL 3.2 with `-std=ibm`, the same kind of programs | the same where the two have the same rules; not compared with a compiler of IBM |
| Executing programs for `ISO:1985`, `IBM` and `GC` | COBOL 85 test suite (NIST), 403, 392 and 403 programs which test themselves | all are executed to the end, with 9,582 tests passed and none failed for `ISO:1985`, 9,435 and none for `IBM`, 9,546 and 35 for `GC`, where GnuCOBOL does otherwise than the standard. For `IBM` 11 more are left out, for modules which it does not have; [details](#the-cobol-85-test-suite) |
| Translating to Java | `cobaltite run`, 1,300 random programs with arithmetic and `MOVE`, 1,900 with `PERFORM` and `GO TO`, 200 with records, `CALL` and files, 300 with nested programs and shared parameters, 300 with `OCCURS DEPENDING ON`, 300 with records of different lengths; by the rules of `GC` 250 with quotients, 150 with records of different lengths, 100 with files with keys, 8,900 statements with functions which have no exact result (and 8,900 for `IBM`), 500 with extreme values for them, and about 100 each with arithmetic, texts, control flow, records and nested programs | the same; where a `PERFORM` is executed again before it has come back, the same as GnuCOBOL 3.2 |

The messages of the syntax are compared too. "Incomplete parse" is just after the last token which was
matched, as in Koopa, and that can be lines before the text which could not be parsed, such as
the period after the name of a paragraph. The command line therefore adds where that text starts
("The text which could not be parsed starts at 9:5."), and the editor and the language server mark
the error there.

### The COBOL 85 test suite

All the programs of the suite run to their end, and every test which fails is listed with its reason.

- `apps/cobaltite-cli/tests/nist.rs` executes them; how to call it is at its top, and the results are in the tables
  next to it, in `tests/nist`.
- `tests/nist/dialects.tsv` says which programs are for which dialects.
- `tests/nist/failures.tsv` has each test which has to fail, with its reason. The driver compares it with the reports:
  a test which fails and is not there is an error, and so is one which is there and does not fail.

| `--dialect` | Programs | Tests passed | Failed |
| --- | --- | --- | --- |
| `ISO:1985` | 403 | 9,582 | 0 |
| `IBM` | 392 | 9,435 | 0 |
| `GC` | 403 | 9,546 | 35 |

`ISO:1985` is the one for which the suite is made. The other two are compilers, which can do otherwise than the
standard.

With `IBM` 11 programs are left out, as they are for optional modules which its compiler does not have, by the
appendix "Industry specifications" of its Language Reference. `cobaltite` refuses them.

- The 7 programs for the communication module.
- 4 for level 2 of the debug module, where `USE FOR DEBUGGING` is for items (DB201A), files (DB202A, DB203A) or a `CD`
  (DB205A), and not only for procedures.

The 35 tests fail with `GC` because GnuCOBOL 3.2 in its default configuration does not do there what the standard
demands, and `GC` is to do what that does. The same tests fail when compiled with it. With `cobc -std=cobol85` the 31
for segments pass, and the other 4 fail as well.

| Tests | The standard | `cobc -std=default`, and `GC` | Rule |
| --- | --- | --- | --- |
| 31: SG102A 1, SG103A 3, SG201A 23, SG203A 4 | A segment with a number from 50 is as at first each time control comes to it from another one. A `GO TO` which `ALTER` changed goes to its first place again | leaves it as `ALTER` left it | `run.independent-segments` |
| 3: NC204M | `ACCEPT` goes on with more lines until the item, here of 200 characters, is full | reads one line. The next two tests then get lines which were for the first one | `run.accept` |
| 1: SM206A | `REPLACING` of `COPY` is also for the words of debugging lines | takes such a line for a comment before that | none: it depends on the dialect |

In the [text of the standard](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) the first is on page
XVI-2, the second on VI-71 and the third on XII-4.

## Platforms

| | Command line | Desktop application |
| --- | --- | --- |
| Windows 11, x64 | ✔ | ✔ |
| Linux | not tried | not tried |
| macOS | not tried | not tried |
