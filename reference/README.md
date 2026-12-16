# Manuals

The manuals which the dialects are checked against. They belong to their vendors, so
Git ignores the files themselves; this list, which is in the repository, tells where each
is from. We take facts from them, never their text.

| File | What it is | From | Fetched |
|---|---|---|---|
| `iso/fips-21-2-ansi-x3.23-1985.pdf` | COBOL 85, the whole text: ANSI X3.23-1985 as FIPS PUB 21-2. ISO 1989:1985 endorses it. | <https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf> | 2026-12-14 |
| `iso/fips-21-4.pdf` | FIPS PUB 21-4, the last edition, which only refers to the standard | <https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-4.pdf> | 2026-12-14 |
| `iso/iso-1989-1985-amd-1-1992-sample.pdf` | Amendment 1 of 1992, the intrinsic functions: a sample, 4 pages | <https://cdn.standards.iteh.ai/samples/6725/d32aedba77f546378f48fdc81a32f320/ISO-1989-1985-Amd-1-1992.pdf> | 2026-12-14 |
| `iso/iso-iec-fcd-1989-2001.pdf` | COBOL 2002: the Final Committee Draft of January 2001 | <http://web.archive.org/web/2002id_/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf> | 2026-12-14 |
| `iso/iso-iec-1989-20xx-cd-1.2-2009.pdf` | COBOL 2014: Committee Draft 1.2 of August 2009. The grammar calls it STD.BK. | `STD.BK.pdf` in <http://web.archive.org/web/20110721193009id_/http://www.cobolstandard.info/j4/files/std.zip> | 2026-12-14 |
| `iso/iso-iec-1989-2014-sample.pdf` | ISO/IEC 1989:2014: a sample, with the contents | <https://cdn.standards.iteh.ai/samples/51416/6e181759f5274336bf4fc7bd98754874/ISO-IEC-1989-2014.pdf> | 2026-12-14 |
| `iso/iso-iec-1989-2023-sample.pdf` | ISO/IEC 1989:2023: a sample, with the contents | <https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf> | 2026-12-14 |
| `micro-focus/visual-cobol-8.0-ja/*.html`, `*.png` | Micro Focus Visual COBOL 8.0 for Eclipse, in Japanese: the whole Language Reference with the pages it links to, and pages of other books which were needed: compiler directives (`HRCDRHCDIR…`), messages (`HRERRHSERR…`, `COBCH…`), OpenESQL and JVM COBOL. `toc.tsv` lists the title of every page. | `https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/<page>` | 2026-12-14, 2026-12-15 |
| `micro-focus/visual-cobol-<v>-ja/*` for 3.0, 4.0, 5.0, 6.0, 7.0, 9.0, 10.0, 11.0 | Rocket (Micro Focus) Visual COBOL for Eclipse, in Japanese: the Language Reference with the pages it links to, and from 5.0 on `toc.tsv` | `https://www.amc.rocketsoftware.co.jp/manuals/VC<v>/Eclipse/<page>`, `<v>` without the point (`VC30` … `VC110`) | 2026-12-15 |
| `micro-focus/enterprise-developer-<v>-ja/*` for 3.0 to 11.0 | Rocket (Micro Focus) Enterprise Developer for Eclipse, in Japanese: the same | `https://www.amc.rocketsoftware.co.jp/manuals/ED<v>/Eclipse/<page>` (`ED30` … `ED110`) | 2026-12-15 |
| `micro-focus/net-express-3.1/*` | Micro Focus Net Express 3.1: chapters of the Language Reference (`lr…`) and of File Handling (`fh…`). [tools/mf-manuals](../tools/mf-manuals/README.md) fetches the rest of it, and the books of Net Express 4.0 to 6.0, Server Express, Mainframe Express and Object COBOL which the Wayback Machine has | `http://web.archive.org/web/<time>id_/https://www.microfocus.com/documentation/net-express/nx31books/<page>`; `sources.tsv` in the folder gives the address of each file | 2026-12-15, 2026-12-16 |
| `micro-focus/net-express-3.0/*` | Micro Focus Net Express 3.0: chapters of the Language Reference (`lr…`), of File Handling (`fh…`) and of Dialog System for character mode (`dc…`) | `http://web.archive.org/web/<time>id_/https://www.microfocus.com/documentation/net-express/nx30books/<page>`; `sources.tsv` | 2026-12-15, 2026-12-16 |
| `micro-focus/net-express-4.0/*` | Micro Focus Net Express 4.0: chapters of the Language Reference (`lr…`) | `http://web.archive.org/web/<time>id_/https://www.microfocus.com/documentation/net-express/nx40/<page>`; `sources.tsv` | 2026-12-16 |
| `micro-focus/object-cobol-4.1/*` | Micro Focus Object COBOL 4.1 for UNIX: chapters of the Language Reference (`lr…`), of File Handling (`fh…`), of the Programmer's Guide (`pr…`), of the Error Messages (`em…`), of the User Interface (`ui…`), and the run-time triggers (`atrwri.htm`) | `http://web.archive.org/web/<time>id_/https://www.microfocus.com/documentation/object-cobol/oc41books/<page>`; `sources.tsv` | 2026-12-15, 2026-12-16 |
| `micro-focus/object-cobol-4.1.20-unix/*` | Micro Focus Object COBOL 4.1.20 for UNIX: chapters of File Handling (`fh…`) and of the Programmer's Guide (`pr…`) | `http://web.archive.org/web/<time>id_/https://www.microfocus.com/documentation/object-cobol/ocu4120/books/<page>`; `sources.tsv` | 2026-12-16 |
| `micro-focus/server-express-1.0/*` | Micro Focus Server Express 1.0: chapters of File Handling (`fh…`), of the Programmer's Guide (`pr…`), of the Error Messages (`em…`) and `cyadir.htm` | `http://web.archive.org/web/<time>id_/https://www.microfocus.com/documentation/server-express/sx10/books/<page>`; `sources.tsv` | 2026-12-16 |
| `micro-focus/server-express-2.0/*` | Micro Focus Server Express 2.0: chapters of the Language Reference (`lr…`), of File Handling (`fh…`), of the Programmer's Guide (`pr…`), of the Error Messages (`em…`), `cyadir.htm` and the migration guide on run-time triggers (`mgrunt.htm`) | `http://web.archive.org/web/<time>id_/https://www.microfocus.com/documentation/server-express/sx20books/<page>`; `sources.tsv` | 2026-12-15, 2026-12-16 |
| `micro-focus/server-express-5.0/*` | Micro Focus Server Express 5.0: pages of the Language Reference | `https://web.archive.org/web/2006id_/http://supportline.microfocus.com/Documentation/books/sx50/<page>` | 2026-12-15 |
| `micro-focus/cobol-for-unix-hp-mpeix-5.0/*` | Micro Focus COBOL for UNIX, reprinted by HP for MPE/iX 5.0: chapters of the User Guide and of the Compatibility Guide | `http://www.3kranger.com/HP3000/mpeix/doc3k/BB243390049.15066/<chapter>.htm`, `BB243390051.15068/12.htm` | 2026-12-15 |
| `micro-focus/dialog-system/ds-cntrl-listing.html` | A question in a newsgroup on COBOL, with the listing of a program in which `DS-CNTRL.MF` of Dialog System 2 is expanded. Not a manual. The values which the chapters on Dialog System of Net Express 3.0 tell are the same, except that these set `ds-no-name-info` like an item, and it is a constant here. | `https://web.archive.org/web/20150603092710id_/http://computer-programming-forum.com/48-cobol/e4ddf5fcd6469416.htm` | 2026-12-15 |
| `micro-focus/cobol-4.0.5-dgux/terminfo.htm` | Micro Focus COBOL 4.0.5 for DG/UX: on terminals | <https://www.typewritten.org/Manual/DG/unbundled/DG:UX/MicroFocus_COBOL_4.0.5/terminfo.html> | 2026-12-15 |
| `fujitsu/b1wd-3304-05enz0.pdf` | NetCOBOL V11.1 Language Reference, February 2017 | <https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf> | 2026-12-14 |
| `fujitsu/b1wd-3304-01enz0.pdf` | NetCOBOL V11.0 Language Reference, March 2014 | <https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf> | 2026-12-14 |
| `fujitsu/b1wd-3477-04enz0.pdf` | NetCOBOL V12.2 Language Reference, May 2020 | <https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf> | 2026-12-14 |
| `fujitsu/b1wd-1361-03z0.pdf` | NetCOBOL V10.2 COBOL文法書 (language reference, in Japanese) | <https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf> | 2026-12-14 |
| `fujitsu/b1wd-1361-06z0.pdf` | NetCOBOL V10.5 COBOL文法書, December 2012 | <https://resources.global.fujitsu/software/manual/b1wd-1361/06z000/b1wd-1361-06z0.pdf> | 2026-12-14 |
| `fujitsu/b1wd-3698-01z0.pdf` | NetCOBOL V13.0 ユーザーズガイド (user's guide, in Japanese), Windows, February 2026 | <https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf> | 2026-12-14 |
| `fujitsu/j2ul-2319-01enz0.pdf` | NetCOBOL V12.0.0 Release Notes, Linux (64) | <https://resources.global.fujitsu/software/manual/j2ul-2319/01enz000/j2ul-2319-01enz0.pdf> | 2026-12-14 |
| `fujitsu/ncintro.pdf` | NetCOBOL, introduction of the product, in Japanese | below <https://docs.fujitsu/documents/> | 2026-12-13 |
| `fujitsu/nclineup.pdf` | NetCOBOL, the products and their versions, in Japanese | <https://docs.fujitsu/documents/002482/netcobol-lineup.pdf> | 2026-12-13 |
| `ibm/enterprise-cobol-6.4-language-reference.pdf` | Enterprise COBOL for z/OS 6.4 Language Reference, SC27-8713-03 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf> | 2026-12-14 |
| `ibm/enterprise-cobol-6.4-programming-guide.pdf` | Enterprise COBOL for z/OS 6.4 Programming Guide, SC27-8714-03 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy6pg40.pdf> | 2026-12-14 |
| `ibm/enterprise-cobol-6.4-migration-guide.pdf` | Enterprise COBOL for z/OS 6.4 Migration Guide, GC27-8715-03: what changed in each version | <https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf> | 2026-12-14 |
| `ibm/enterprise-cobol-6.3-language-reference.pdf` | Enterprise COBOL for z/OS 6.3 Language Reference, SC27-8713-02 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf> | 2026-12-14 |
| `ibm/enterprise-cobol-6.2-language-reference.pdf` | Enterprise COBOL for z/OS 6.2 Language Reference, SC27-8713-01 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf> | 2026-12-13 |
| `ibm/enterprise-cobol-6.2-programming-guide.pdf` | Enterprise COBOL for z/OS 6.2 Programming Guide, SC27-8714-01 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy6pg20.pdf> | 2026-12-13 |
| `ibm/enterprise-cobol-6.1-language-reference.pdf` | Enterprise COBOL for z/OS 6.1 Language Reference, SC27-8713-00 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf> | 2026-12-14 |
| `ibm/enterprise-cobol-5.2-language-reference.pdf` | Enterprise COBOL for z/OS 5.2 Language Reference, SC14-7381-03 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf> | 2026-12-14 |
| `ibm/enterprise-cobol-4.2-language-reference.pdf` | Enterprise COBOL for z/OS 4.2 Language Reference, SC23-8528-01 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf> | 2026-12-14 |
| `ibm/enterprise-cobol-4.2-programming-guide.pdf` | Enterprise COBOL for z/OS 4.2 Programming Guide, SC23-8529-01 | <https://publibfp.dhe.ibm.com/epubs/pdf/igy3pg50.pdf> | 2026-12-14 |
| `ibm/ile-cobol-7.3-language-reference.pdf` | ILE COBOL Language Reference, IBM i 7.3, SC09-2539-09 | <https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf> | 2026-12-14 |
| `ibm/cobol-400-reference-v3r0m5.pdf` | COBOL/400 Reference, Version 3 Release 0 Modification 5, June 1994 | a copy at <https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf> | 2026-12-13 |
| `ibm/cobol-400-users-guide-v3r0m5.pdf` | COBOL/400 User's Guide, the same release | a copy at <https://www.esselware.com.mx/IBMi_en_Espanol/Cobol/Cobol400_Programmers_Guide.pdf> | 2026-12-13 |
| `nonstop/hpe-cobol-tnse-tnsx.pdf` | HPE NonStop COBOL Manual for TNS/E and TNS/X Programs, 862332-003, June 2018 | <https://support.hpe.com/hpesc/public/api/document/a00022741en_us> | 2026-12-14 |
| `acucobol/acucobol-gt-data-sheet.pdf` | Data sheet of ACUCOBOL-GT | <http://www.goodworks.it/pub/acucobol-gt.pdf> | 2026-12-13 |
| `acucobol/acucobol-gt-8.1.3-reference-manual.pdf` | ACUCOBOL-GT 8.1.3 Reference Manual | <http://web.archive.org/web/2022id_/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf> | 2026-12-14 |
| `acucobol/extend-9.0-release-notes.pdf` | extend 9.0 Release Notes | <http://web.archive.org/web/20220927085003id_/https://supportline.microfocus.com/documentation/books/ACU/900/extend900ReleaseNotes.pdf> | 2026-12-14 |
| `acucobol/extend-9.1-release-notes.pdf` | extend 9.1 Release Notes | <http://web.archive.org/web/20220927070154id_/https://supportline.microfocus.com/documentation/books/ACU/910/acu910releasenotes.pdf> | 2026-12-14 |
| `acucobol/extend-10.0-release-notes.pdf` | extend 10.0 Release Notes | <http://web.archive.org/web/20210125082325id_/https://supportline.microfocus.com/documentation/books/ACU/10/Extend_10_Release_Notes.pdf> | 2026-12-14 |
| `acucobol/extend-10.1-release-notes.pdf` | extend 10.1 Release Notes | <http://web.archive.org/web/20230203031203id_/https://supportline.microfocus.com/documentation/books/ACU/1010/Extend_1010_Release_Notes.pdf> | 2026-12-14 |
| `acucobol/extend-10.2-release-notes.pdf` | extend 10.2 Release Notes | <http://web.archive.org/web/20230202012058id_/https://www.microfocus.com/documentation/extend-acucobol/1020/Extend_1020_Release_Notes.pdf> | 2026-12-14 |
| `rm-cobol/rm-cobol-12-language-reference.pdf` | RM/COBOL Language Reference Manual, second edition, for version 12 | <http://web.archive.org/web/20260927113603id_/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf> | 2026-12-14 |
| `rm-cobol/rm-cobol-12.14-supplement.pdf` | RM/COBOL 12.14 Supplement: what changed in that version | <http://web.archive.org/web/20230203043801id_/https://supportline.microfocus.com/documentation/books/Relativity/v12/Supplementv1214.pdf> | 2026-12-14 |
| `ibm-cdra/002501B5.zip` | IBM CDRA conversion tables between EBCDIC CCSID 37 and PC code page 437, both ways: Enforced Subset Match (`S-E0-A1`) and Customized Round Trip, the CDRA default (`S-RC-D`), 256 bytes each, with a description; tables of 1994, package updated December 2013. Visual COBOL installs this table for `MFCODESET` 0437, its default (GUID-3D49EFA4, HHDATHCONF03 of 8.0). Taken out of `Package4.zip` in `cdctables.zip` (SHA-256 983a0e9e…caa5ec2b, Last-Modified 2013-12-19), whose address the page GUID-3D49EFA4 gives | <https://download.boulder.ibm.com/ibmdl/pub/software/dw/java/cdctables.zip> | 2026-12-17 |
| `ibm-cdra/intro.zip` | `readme.txt`, `HINTS.TXT` and `tabindex.txt` of the same package: how the tables are named and made, and which package has which | the same | 2026-12-17 |
| `hitachi/3021-3-605-60.pdf` | COBOL2002 言語 拡張仕様編 (language, extensions; in Japanese), for 04-70 | <https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF> | 2026-12-14 |
| `hitachi/3021-3-605-50.pdf` | The same, for 04-41 and others, 2024 | <https://itpfdoc.hitachi.co.jp/manuals/3021/3021360550/H0360550.PDF> | 2026-12-14 |
| `hitachi/3021-3-605-40.pdf` | The same, for 04-41 and others, 2023 | <https://itpfdoc.hitachi.co.jp/manuals/3021/3021360540/H0360540.PDF> | 2026-12-14 |
| `hitachi/3020-3-d45-q0.pdf` | The same, for 01-02 to 03-05, 2017 | <https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF> | 2026-12-14 |
| `gnucobol/gnucobol-manual.pdf` | GnuCOBOL Manual 3.2-dev, October 2022 | below <https://gnucobol.sourceforge.io/> | 2026-12-14 |
| `gnucobol/opencobol-programmers-guide.pdf` | OpenCOBOL 1.1 Programmer's Guide, first edition, September 2010 | <https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf> | 2026-12-14 |
| `gnucobol/grammar-opencobol.pdf` | The GnuCOBOL Grammar, by Edward Hart: an early version of GnuCOBOL 2 | <https://gnucobol.sourceforge.io/guides/grammar.pdf> | 2026-12-14 |
| `oracle/pro-cobol-26-programmers-guide.pdf` | Oracle AI Database Pro*COBOL Developer's Guide, 26ai, G44201-03, January 2026. Oracle now serves only HTML (G44201-05). | <https://web.archive.org/web/20260923195308id_/https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/cobol-developers-guide.pdf> | 2026-12-15 |
| `oracle/pro-cobol-26-programmers-guide-ja/*` | The same in Japanese, Pro*COBOL 開発者ガイド 26ai, G45628-02 (of G44201-03), January 2026, HTML; `toc.tsv` lists the pages. The PDF of the Japanese library is the English one. | `https://docs.oracle.com/cd/G47991_01/lnpcb/<page>` | 2026-12-15 |
| `oracle/pro-cobol-23-programmers-guide.pdf` | Pro*COBOL Developer's Guide, 23c, F47579-02, September 2023 | <https://web.archive.org/web/20240421162245id_/https://docs.oracle.com/en/database/oracle/oracle-database/23/lnpcb/cobol-developers-guide.pdf> | 2026-12-15 |
| `oracle/pro-cobol-23-release-notes.pdf` | Pro*COBOL Release Notes, 23c, F47580-01, April 2023 | <https://web.archive.org/web/20230407173752id_/https://docs.oracle.com/en/database/oracle/oracle-database/23/pcbrn/cobol-release-notes.pdf> | 2026-12-15 |
| `oracle/pro-cobol-21-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 21c, F31841-01, November 2020 | <https://docs.oracle.com/en/database/oracle/oracle-database/21/lnpcb/cobol-programmers-guide.pdf> | 2026-12-15 |
| `oracle/pro-cobol-21-release-notes.pdf` | Pro*COBOL Release Notes, 21c, F31842-02, June 2021 | <https://docs.oracle.com/en/database/oracle/oracle-database/21/pcbrn/cobol-release-notes.pdf> | 2026-12-15 |
| `oracle/pro-cobol-20-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 20c (a preview release), F15832-01, February 2020, in English although it is in the Japanese library | <https://docs.oracle.com/cd/F32587_01/lnpcb/cobol-programmers-guide.pdf> | 2026-12-15 |
| `oracle/pro-cobol-20-programmers-guide-ja/*` | The same in Japanese, Pro*COBOLプログラマーズ・ガイド 20c, F28419-01, HTML with `toc.tsv` | `https://docs.oracle.com/cd/F32587_01/lnpcb/<page>` | 2026-12-15 |
| `oracle/pro-cobol-20-release-notes-ja/*` | Pro*COBOL Release Notes, 20c, in Japanese, F28420-01 (of F15836-01), February 2020, one page with `toc.tsv` | `https://docs.oracle.com/cd/F32587_01/pcbrn/<page>` | 2026-12-15 |
| `oracle/pro-cobol-19-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 19c, E96466-02, October 2020 | <https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpcb/cobol-programmers-guide.pdf> | 2026-12-15 |
| `oracle/pro-cobol-19-programmers-guide-ja/*` | The same in Japanese, Pro*COBOLプログラマーズ・ガイド 19c, F16159-02, October 2020, HTML with `toc.tsv`. The PDF of the Japanese library is the English one. | `https://docs.oracle.com/cd/F19136_01/lnpcb/<page>` | 2026-12-15 |
| `oracle/pro-cobol-19-release-notes.pdf` | Pro*COBOL Release Notes, 19c, E96464-02, June 2021 | <https://docs.oracle.com/en/database/oracle/oracle-database/19/pcbrn/cobol-release-notes.pdf> | 2026-12-15 |
| `oracle/pro-cobol-19-release-notes-ja/*` | The same in Japanese, F16157-02, June 2021, one page with `toc.tsv` | `https://docs.oracle.com/cd/F19136_01/pcbrn/<page>` | 2026-12-15 |
| `oracle/pro-cobol-18-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 18c, E84342-01, February 2018 | <https://docs.oracle.com/en/database/oracle/oracle-database/18/lnpcb/cobol-programmers-guide.pdf> | 2026-12-15 |
| `oracle/pro-cobol-18-programmers-guide-ja/*` | The same in Japanese, E94614-01, February 2018, HTML with `toc.tsv` | `https://docs.oracle.com/cd/E96517_01/lnpcb/<page>` | 2026-12-15 |
| `oracle/pro-cobol-18-release-notes.pdf` | Pro*COBOL Release Notes, 18c, E84345-01, February 2018 | <https://docs.oracle.com/en/database/oracle/oracle-database/18/pcbrn/cobol-release-notes.pdf> | 2026-12-15 |
| `oracle/pro-cobol-18-release-notes-ja/*` | The same in Japanese, E93913-01, February 2018, one page with `toc.tsv` | `https://docs.oracle.com/cd/E96517_01/pcbrn/<page>` | 2026-12-15 |
| `oracle/pro-cobol-12.2-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 12c Release 2 (12.2), E85815-01, May 2017 | <https://docs.oracle.com/en/database/oracle/oracle-database/12.2/lnpcb/cobol-programmers-guide.pdf> | 2026-12-15 |
| `oracle/pro-cobol-12.2-programmers-guide-ja/*` | The same in Japanese, E89955-02, May 2017, HTML with `toc.tsv` | `https://docs.oracle.com/cd/E82638_01/lnpcb/<page>` | 2026-12-15 |
| `oracle/pro-cobol-12.2-release-notes.pdf` | Pro*COBOL Release Notes, 12c Release 2 (12.2), E85817-01, May 2017 | <https://docs.oracle.com/en/database/oracle/oracle-database/12.2/pcbrn/cobol-release-notes.pdf> | 2026-12-15 |
| `oracle/pro-cobol-12.2-release-notes-ja/*` | The same in Japanese, E85249-03, May 2017, one page with `toc.tsv` | `https://docs.oracle.com/cd/E82638_01/pcbrn/<page>` | 2026-12-15 |
| `oracle/pro-cobol-12.1-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 12c Release 1 (12.1), E53282-01, May 2014 | <https://docs.oracle.com/database/121/LNPCB/E53282-01.pdf> | 2026-12-15 |
| `oracle/pro-cobol-12.1-programmers-guide-ja/*` | The same in Japanese, E48238-02, May 2014, HTML with `toc.tsv` | `https://docs.oracle.com/cd/E57425_01/121/LNPCB/<page>` | 2026-12-15 |
| `oracle/pro-cobol-12.1-release-notes.pdf` | Pro*COBOL Release Notes, 12c Release 1 (12.1), E18407-06, April 2013 | <https://docs.oracle.com/database/121/PCBRN/E18407-06.pdf> | 2026-12-15 |
| `oracle/pro-cobol-12.1-release-notes-ja/*` | The same in Japanese, B72986-02 (of E18407-07), January 2017, one page with `toc.tsv` | `https://docs.oracle.com/cd/E57425_01/121/PCBRN/<page>` | 2026-12-15 |
| `oracle/pro-cobol-11.2-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 11g Release 2 (11.2), E10826-01, July 2009 | <https://docs.oracle.com/cd/E11882_01/appdev.112/e10826.pdf> | 2026-12-15 |
| `oracle/pro-cobol-11.2-programmers-guide-ja/*` | The same in Japanese, E50141-01, July 2009, HTML with `toc.tsv` | `https://docs.oracle.com/cd/E16338_01/appdev.112/e50141/<page>` | 2026-12-15 |
| `oracle/pro-cobol-11.1-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 11g Release 1 (11.1), B28428-03, April 2008 | <https://docs.oracle.com/cd/B28359_01/appdev.111/b28428.pdf> | 2026-12-15 |
| `oracle/pro-cobol-11.1-programmers-guide-ja/*` | The same in Japanese, E05690-02: only the 8 of 20 chapters which the Wayback Machine has (among them the options, `pco14opt.htm`), the contents and the index; `toc.tsv` lists them | `https://web.archive.org/web/<time>id_/http://otndnld.oracle.co.jp:80/document/products/oracle11g/111/doc_dvd/appdev.111/E05690-02/<page>`, snapshots of 2015 to 2017 | 2026-12-15 |
| `oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm` | Pro*COBOL README of 11.1.0.0.0, in Japanese, in the common README E05740-04 | <https://web.archive.org/web/20100212020357id_/http://otndnld.oracle.co.jp:80/document/products/oracle11g/111/generic/E05740-04/procobol_readme.htm> | 2026-12-15 |
| `oracle/pro-cobol-10.2-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, 10g Release 2 (10.2), A96109-03, June 2005 | <https://docs.oracle.com/cd/B19306_01/appdev.102/a96109.pdf> | 2026-12-15 |
| `oracle/pro-cobol-10.2-programmers-guide-ja.pdf` | The same in Japanese, E05652-01, July 2007 | <https://web.archive.org/web/2015id_/http://otndnld.oracle.co.jp/document/products/oracle10g/102/doc_cd/appdev.102/E05652-01.pdf> | 2026-12-15 |
| `oracle/pro-cobol-10.2-getting-started-windows.pdf` | Pro*COBOL Getting Started, Releases 9.2 and 1.8.77 for Microsoft Windows (32-Bit), A96113-04, February 2010 (in the 10.2 library) | <https://docs.oracle.com/cd/B19306_01/win.102/a96113.pdf> | 2026-12-15 |
| `oracle/pro-cobol-10.2-getting-started-windows-ja/*` | Pro*COBOL Getting Started for Windows of 10.2 in Japanese, E05651-01, HTML from the ZIP Oracle published, with `toc.tsv` | <https://web.archive.org/web/20130122124608id_/http://otndnld.oracle.co.jp/document/products/oracle10g/102/doc_cd/win.102/E05651-01.zip> | 2026-12-15 |
| `oracle/pro-cobol-10.1-programmers-guide.pdf` | Pro*COBOL Programmer's Guide, Release 9.2, A96109-03, December 2003, as published in the 10g Release 1 (10.1) library | <https://docs.oracle.com/cd/B14117_01/appdev.101/a96109.pdf> | 2026-12-15 |
| `oracle/pro-cobol-10.1-programmers-guide-ja.pdf` | The same in Japanese, B13657-01, March 2004 | <https://web.archive.org/web/2015id_/http://otndnld.oracle.co.jp/document/products/oracle10g/101/doc_v12/appdev.101/B13657-01.pdf> | 2026-12-15 |
| `oracle/pro-cobol-10.1-getting-started-windows.pdf` | Pro*COBOL Getting Started, Releases 9.2 and 1.8.77 for Windows, A96113-03, December 2003 (10.1 library) | <https://docs.oracle.com/cd/B14117_01/win.101/a96113.pdf> | 2026-12-15 |
| `oracle/pro-cobol-10.1-getting-started-windows-ja.pdf` | The same in Japanese, B13655-01, March 2004 | <https://web.archive.org/web/2015id_/http://otndnld.oracle.co.jp/document/products/oracle10g/101/doc_v12/win.101/B13655-01.pdf> | 2026-12-15 |
| `oracle/pro-cobol-9.2-programmers-guide.pdf` | Pro*COBOL Precompiler Programmer's Guide, Release 9.2, A96109-01, March 2002 | <https://docs.oracle.com/cd/B10501_01/appdev.920/a96109.pdf> | 2026-12-15 |
| `oracle/pro-cobol-9.2-getting-started-windows.pdf` | Pro*COBOL Precompiler Getting Started, Releases 9.2 and 1.8.77 for Windows, A96113-01, March 2002 | <https://docs.oracle.com/cd/B10501_01/win.920/a96113.pdf> | 2026-12-15 |
| `oracle/pro-cobol-9.0-programmers-guide.pdf` | Pro*COBOL Precompiler Programmer's Guide, Release 9.0.1, A89865-01, June 2001 | <https://docs.oracle.com/cd/A91202_01/901_doc/appdev.901/a89865.pdf> | 2026-12-15 |
| `oracle/pro-cobol-9.0-getting-started-windows.pdf` | Pro*COBOL Precompiler Getting Started, Releases 9.0.1 and 1.8.52 for Windows, A90168-01, June 2001 | <https://docs.oracle.com/cd/A91202_01/901_doc/win.901/a90168.pdf> | 2026-12-15 |
| `oracle/pro-cobol-8.1.6-programmers-guide.pdf` | Pro*COBOL Precompiler Programmer's Guide, Release 8.1.6, A76951-01, December 1999; the 8.1.7 library has the same file | <https://docs.oracle.com/cd/A81042_01/DOC/appdev.816/a76951.pdf> | 2026-12-15 |
| `oracle/pro-cobol-8.1.6-getting-started-windows.pdf` | Pro*COBOL Precompiler Getting Started, Releases 8.1.6 and 1.8.51 for Windows, A73024-01, January 2000 (8.1.7 library) | <https://docs.oracle.com/cd/A87860_01/doc/win.817/a73024.pdf> | 2026-12-15 |
| `oracle/pro-cobol-8.1.5-programmers-guide.pdf` | Pro*COBOL Precompiler Programmer's Guide, Release 8.1.5, A68023-01, February 1999 | <https://docs.oracle.com/cd/F49540_01/DOC/server.815/a68023.pdf> | 2026-12-15 |
| `oracle/pro-cobol-8.0.5-programmers-guide.pdf` | Pro*COBOL Precompiler Programmer's Guide, Release 8.0, A58232-01, December 1997 (8.0.5 library; 8.0.4 has the same book) | <https://docs.oracle.com/cd/A64702_01/doc/server.805/a58232.pdf> | 2026-12-15 |
| `oracle/pro-cobol-1.8-supplement/*` | Pro*COBOL Supplement to the Oracle Precompilers, Release 1.8, A42524-1, 1997 (Oracle7 7.3.4 library), HTML with `toc.tsv` | `https://docs.oracle.com/cd/A57673_01/DOC/api/doc/PCO18/<page>` | 2026-12-15 |
| `oracle/precompilers-1.8-programmers-guide/*` | Programmer's Guide to the Oracle Precompilers, Release 1.8, A42525-1, 1997, which the supplement refers to (options among others), HTML with `toc.tsv` | `https://docs.oracle.com/cd/A57673_01/DOC/api/doc/PCC18/<page>` | 2026-12-15 |
| `oracle/sql-language-reference-26.pdf` | Oracle AI Database SQL Language Reference, 26ai, G57157-02, July 2026. Hints are in the chapter on comments. Oracle now serves only HTML. | <https://web.archive.org/web/20260813212701id_/https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/sql-language-reference.pdf> | 2026-12-15 |
| `oracle/sql-language-reference-23.pdf` | Oracle Database SQL Language Reference, 23ai, F47038-26, July 2025 | <https://web.archive.org/web/20250822200926id_/https://docs.oracle.com/en/database/oracle/oracle-database/23/sqlrf/sql-language-reference.pdf> | 2026-12-15 |
| `oracle/sql-language-reference-19.pdf` | Oracle Database SQL Language Reference, 19c, E96310-34, November 2025 | <https://web.archive.org/web/20260203050752id_/https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/sql-language-reference.pdf> | 2026-12-15 |

The published standards of 2002, 2014 and 2023 are sold by ISO and are not here. A draft can
differ from what was published, so say so where a rule is only based on one.

Looked for and not found, or not to be had by a program: IBM Enterprise COBOL 3.x, 4.1, 5.1 and 6.5,
VS COBOL II and OS/VS COBOL, and the programmer's guide of ILE COBOL; COBOL 68 and 74; NetCOBOL V10.4
and the language reference of V13; the old manuals of Micro Focus which the Wayback Machine has not
captured (see [tools/mf-manuals](../tools/mf-manuals/README.md)); ACUCOBOL-GT before
8.1.3; NonStop COBOL for TNS; of Hitachi the standard part of the language and the user's guide;
and of Oracle Pro*COBOL a PDF of the Oracle7 books (1.8), the release notes of 26ai, the Japanese
editions of 9.2 and older and of 21c, and the rest of the Japanese 11.1 guide.

The pages at `software.fujitsu.com` can only be read in a browser; the same manuals are at
`resources.global.fujitsu`.

`SHA256SUMS`, next to this file and in the repository, has the checksum of every file under
`reference/` except itself, as of 2026-12-16 21:40 +09:00 (the download of the old Micro Focus manuals into
`reference/micro-focus` was still going on then, and the file is made again when it has ended).
`cd reference && sha256sum -c SHA256SUMS` tells whether a file was changed or is missing.

A copy of the six old Micro Focus books which were fetched first into the worktree
`koopa-rs-mf-rules` (Net Express 3.0 and 3.1, Server Express 1.0 and 2.0, Object COBOL 4.1 and
4.1.20 for UNIX) is kept outside the repository at
`C:\Users\lhttjdr\.cobaltite\manuals\micro-focus\`, with the same files in each folder.
