# Dialects and their versions by year

When each COBOL compiler and version came out.

Related: [dialect-versions](dialect-versions.md) · [compatibility](compatibility/README.md) · [all docs](../README.md)

Which compilers there have been, and when. This is to find out how old a program or a manual
is, and which versions belong together. It says nothing of what Cobaltite supports: that is in
[compatibility.md](compatibility/README.md#dialects-and-versions), and how versions work in strict mode
is in [dialect-versions.md](dialect-versions.md).

It was put together from published documents in December 2026; the [sources](#sources) are at the
end. A year with `~` is not certain: the source is vague, or only tells what was planned.

How to read it:

- A product is listed from its first release. That another one came after it does not mean that its
  support ended then, and old versions are often still in use.
- A version of a compiler is not a version of the standard. COBOL2002 of Hitachi can compile by the
  rules of COBOL85 with an option, for example.
- **COBOL85** is the standard, and also the name of products of Fujitsu and Hitachi.
  **COBOL97** is only a product of Fujitsu: there is no standard of 1997.

## ISO standard

| Standard | Year |
| --- | --- |
| COBOL 68 | 1968 |
| COBOL 74 | 1974 |
| COBOL 85 | 1985; amendments 1 in 1989 and 2 in 1993 |
| COBOL 2002 | December 2002 |
| COBOL 2014 | June 2014 |
| COBOL 2023 | January 2023 |

## IBM

### Mainframe

| Product | From | Versions |
| --- | --- | --- |
| OS/VS COBOL | 1974 | 1.2 (1974) |
| VS COBOL II | 1985 | 1.2 (~1986), 1.3 (1988), 1.4 (1993) |
| COBOL/370 and its successors | 1991 | 1.2 (~1995), 2.1 (1997) |
| Enterprise COBOL 3 | 2001 | 3.1 (2001), 3.4 (2005) |
| Enterprise COBOL 4 | 2007 | 4.1 (2007), 4.2 (2009) |
| Enterprise COBOL 5 | 2013 | 5.1 (2013), 5.2 (2015) |
| Enterprise COBOL 6 | 2016 | 6.1 (2016), 6.2 (2017), 6.3 (2019), 6.4 (2022), 6.5 (2025) |

VS COBOL II was announced at the start of 1984. In December 1984 it was planned for the first quarter of
1985, and in August 1985 it could be bought. A record of an error from September 1985
names 1.0 and 1.1. Release 2 was announced in September 1986, for 19 December.

### ILE COBOL, with IBM i

| Product | From | Versions |
| --- | --- | --- |
| ILE COBOL/400 | 1994 | V3R0M5 (1994), half a year before V3R1 |
| ILE COBOL | 2006 | V5R4 (2006), 6.1 (2008), 7.1 (2010), 7.2 (2014), 7.3 (2016), 7.4 (2019), 7.5 (2022), 7.6 (2025) |

## Fujitsu

| Product | From | Versions |
| --- | --- | --- |
| COBOL85 | 1986 | announced for the mainframe (OSIV/F4 MSP) in November 1985, available from February 1986 |
| COBOL97 | 1997 | |
| NetCOBOL | 2002 | V7.0 (2002), V10.5 (~2012), V11 (2013), V12 (2017), V13 (2023) |
| NetCOBOL for .NET | 2002 | V1.0 (2002), V5.0 (2012), V7.0 (2015), V9.0 (2024) |

**NetCOBOL for .NET has version numbers of its own**: its V7.0 is of 2015, the V7.0 of the others of 2002.

## Hitachi

| Product | From | Versions |
| --- | --- | --- |
| COBOL85 | 1994 | V6 (~January 2000), V7 (~2002) |
| COBOL2002 | 2003 | first version (planned for the end of April 2003), 64-bit (2006), 05-10 (~January 2026) |

1994 is from Hitachi's own history. COBOL85 may be older on the mainframe (VOS3), for which no year was
found. Its manuals are 『COBOL85 言語』 (6190-3-723) and 『COBOL85 使用の手引』 (6190-3-725).
For V6 and the first COBOL2002 only the planned months were found.

## Micro Focus, now Rocket Software

### Micro Focus COBOL

| Product | From | Versions |
| --- | --- | --- |
| Object COBOL | 1994 | 3.2 (~1994), an addition for 16 bits; 3.3 (February 1995), the first complete compiler |
| Net Express | 1997 | 3.0J (April 1999), 3.1 (May 2000), with .NET (2003), 4.0J (September 2003), 5.0J (2006), 5.1J (2008) |
| Server Express | 1999 | 1.0 (19 July 1999), 5.1J (2008) |
| Visual COBOL | 2010 | R3 (January 2011), 2.0 (2012), 2.1 (2013), 2.2 (2014), 2.3 (~2016), 3 (2017), 4 (2018), 5 (2019), 6 (2020), 7 (2021), 8 (2022), 9 (2023), 10 (2024), 11 (2025), 12 (October 2026) |

- Net Express was still in beta in May 1997, and delivered at the start of July. A later report says it
  was sold in the USA from June.
- Versions with a **J** are the Japanese ones, with the dates of Japan. The English ones may be older.
- Visual COBOL came with Visual Studio 2010 in April 2010, and in Japanese in October.
- Which version has which level of `MFLEVEL` is in [dialect-versions.md](dialect-versions.md#sources).

### ACUCOBOL-GT (extend)

| Product | From | Versions |
| --- | --- | --- |
| ACUCOBOL-85 | 1989 | 2.4 was still sold in 1997 |
| ACUCOBOL-GT | 1996 | 3.0 (~1996), 4.0 (1998), 8.0 (2007), 9.0 (~2010), 9.1 (2011), 9.2 (2013), 10.0 (2015), 10.1 (2017), 10.2 (2018), 10.4 (2021), 10.5 (2022) |

9.0 to 10.2 are by the dates of the release notes, and 10.4 and 10.5 by the months on the page with the
manuals. They may have been delivered some weeks earlier or later. No date was found for 10.3.

### RM/COBOL

| Product | From | Versions |
| --- | --- | --- |
| RM/COBOL | 1984 | 1.5 (1984) |
| RM/COBOL-85 | 1986 | 2.0 (1987), 5.3 (~1993), 6.0 (announced in November 1994; for DOS in April 1995) |
| RM/COBOL | 1997 | 6.5 (June 1997 or a little earlier), 7.0 (May 1999), 7.5 (~2002), 8.0 (2003), 12 (2008), 12.12 (~2016), 12.15 (2018), 12.21 (~January 2026) |

RM/COBOL-85 was certified in August 1986, and advertised in November. Its name lost the `-85` with 6.5.

## HP NonStop

A new kind of machine gets a compiler of its own:

| Compiler | From | For |
| --- | --- | --- |
| COBOL85 | May 1986 | TNS |
| NMCOBOL | ~1997 | TNS/R; the oldest version in its manual is D44.01 |
| ECOBOL | July 2005 | TNS/E (Integrity) |
| XCOBOL | 30 March 2015 | TNS/X (NonStop X), with L15.02 |

COBOL85 had just passed the tests for the high level of COBOL 85 in September 1986. The date of NMCOBOL was not
found: an example in its manual was made with a compiler of April 1997.

## GnuCOBOL

| Product | From | Versions |
| --- | --- | --- |
| OpenCOBOL | 2002 | 0.9 (2002), 1.1 (2009) |
| GnuCOBOL | 2014 | 1.1 (2014), 2.2 (2017), 3.1 (2020), 3.2 (2023) |

## Sources

Computerworld is as scanned by archive.org. "Archived" is a copy at web.archive.org.

**ISO**

- [All standards and amendments](<https://en.wikipedia.org/wiki/COBOL>)
- [2002](<https://www.iso.org/standard/28805.html>)
- [2014](<https://www.iso.org/standard/51416.html>)
- [2023](<https://www.iso.org/standard/74527.html>)

**IBM, mainframe**

- [Names and versions of the compilers](<https://www.ibm.com/support/knowledgecenter/en/SS6SG3_6.2.0/migrate/igympreab2.html>)
- [Versions of Enterprise COBOL](<https://en.wikipedia.org/wiki/IBM_COBOL>)
- [VS COBOL II: planned, Computerworld, 17 December 1984](<https://archive.org/stream/computerworld1851unse/computerworld1851unse_djvu.txt>)
- [early users, 25 February 1985](<https://archive.org/stream/computerworld198unse/computerworld198unse_djvu.txt>)
- [delivered, 26 August 1985](<https://archive.org/stream/computerworld1934unse/computerworld1934unse_djvu.txt>)
- [release 2, 15 September 1986](<https://archive.org/stream/computerworld2037unse/computerworld2037unse_djvu.txt>)
- [error record II02167](<https://www.ibm.com/support/pages/apar/II02167>)

**IBM i**

- [Versions of the system](<https://en.wikipedia.org/wiki/IBM_i>)
- [First manual of ILE COBOL/400, June 1994](<https://www.esselware.com.mx/IBMi_en_Espanol/Cobol/Cobol400_Programmers_Guide.pdf>)

**Fujitsu**

- [Introduction to NetCOBOL, page 16](<https://docs.fujitsu/documents/002482/netcobol-introduction.pdf>)
- [Sales history of NetCOBOL](<https://www.fujitsu.com/jp/products/software/middleware/business-middleware/middleware/cobol/products/saleslog/>)
- [Press release, May 2002](<https://info.archives.global.fujitsu/jp/news/2002/05/9.html>)
- [Nikkei on V7.0 and .NET V1.0](<https://xtech.nikkei.com/it/free/NSW/NEWS/20020509/1/>)
- [OSIV/F4 MSP, IPSJ Computer Museum](<https://museum.ipsj.or.jp/computer/os/fujitsu/0010.html>)

**Hitachi**

- [History of the software division](<https://www.hitachi.co.jp/Div/soft/history.html>)
- [COBOL85 V7, archived](<http://web.archive.org/web/20031216230955/http://www.hitachi.co.jp/Prod/comp/soft1/cobol85/history/history.html>)
- [Catalogue of COBOL85 V6](<https://www.hitachi.co.jp/Prod/comp/soft1/download/catalog/pr/cobol85.pdf>)
- [Nikkei on COBOL2002](<https://xtech.nikkei.com/it/free/NSW/NEWS/20021211/3/>)
- [News of COBOL2002](<https://www.hitachi.co.jp/Prod/comp/soft1/cobol/topics/index.html>)
- [Press release on 64 bits](<https://www.hitachi.co.jp/New/cnews/month/2006/02/0202a.html>)

**Micro Focus**

- [Versions of Visual COBOL](<https://endoflife.date/visual-cobol>)
- [11 and 12, after the lifecycle table of Rocket](<https://github.com/endoflife-date/endoflife.date/issues/11561>)
- [Object COBOL 3.2 and 3.3](<https://www.techmonitor.ai/technology/micro_focus_announces_object_cobol_v33/>)
- [Net Express beta, May 1997, archived](<http://web.archive.org/web/19970513062236/http://www.microfocus.com/NetExpress/>)
- [Net Express delivered, July 1997, archived](<http://web.archive.org/web/19970704220900/http://www.microfocus.com/NetExpress/netav.htm>)
- [Nikkei on sales from June 1997, and 3.0J](<https://xtech.nikkei.com/it/free/NSW/NEWS/backnumber/380/>)
- [Net Express 3.1, comp.lang.cobol](<https://groups.google.com/g/comp.lang.cobol/c/gxGaP3aPpYc>)
- [Net Express with .NET](<https://esj.com/articles/2003/11/04/micro-focus-unveils-net-express-with-net.aspx>)
- [4.0J, Nikkei](<https://xtech.nikkei.com/it/free/SI/NEWS/20030514/1/>)
- [5.0J, ITmedia](<https://www.itmedia.co.jp/enterprise/articles/0611/01/news109.html>)
- [5.1J, @IT](<https://atmarkit.itmedia.co.jp/news/200809/01/microfocus.html>)
- [Server Express announced, May 1999, archived](<http://web.archive.org/web/19990827135657/http://merant.com/about/news/mf/990503.asp>)
- [Server Express released, July 1999, archived](<http://web.archive.org/web/19991007125531/http://www.merant.com:80/about/news/mf/990719.asp>)
- [Installing Server Express 1.0](<https://www3.software.ibm.com/aix/tools/merant/licensing.html>)
- [Visual COBOL, April 2010](<https://itbrief.co.nz/story/microsoft-takes-a-micro-focus>)
- [Visual COBOL in Japanese, IT Leaders](<https://it.impress.co.jp/articles/-/8190>)
- [Visual COBOL R3](<https://www.computerworld.com/article/1463357/cobol-comes-to-the-cloud-2.html>)

**ACUCOBOL-GT**

- [History of Acucorp, archived](<http://web.archive.org/web/20021208085206/http://www.acucorp.com/company/press/presskit/acucorp_history.php>)
- [8.0, archived](<http://web.archive.org/web/20080112191202/http://www.acucorp.com/company/newsletter/eupdate/2007/eupdate_September_2007.html>)
- [Release notes, archived: 9.0](<http://web.archive.org/web/20220927085003/https://supportline.microfocus.com/documentation/books/ACU/900/extend900ReleaseNotes.pdf>)
- [9.1](<http://web.archive.org/web/20220927070154/https://supportline.microfocus.com/documentation/books/ACU/910/acu910releasenotes.pdf>)
- [9.2](<http://web.archive.org/web/20230203034701/https://supportline.microfocus.com/documentation/books/ACU/920/Extend-92-Release-Notes=2=PDF-(MF)=en.pdf>)
- [10.0](<http://web.archive.org/web/20210125082325/https://supportline.microfocus.com/documentation/books/ACU/10/Extend_10_Release_Notes.pdf>)
- [10.1](<http://web.archive.org/web/20230203031203/https://supportline.microfocus.com/documentation/books/ACU/1010/Extend_1010_Release_Notes.pdf>)
- [10.2](<http://web.archive.org/web/20230202012058/https://www.microfocus.com/documentation/extend-acucobol/1020/Extend_1020_Release_Notes.pdf>)
- [Months of 10.4 and 10.5, archived](<http://web.archive.org/web/20230202152426/https://www.microfocus.com/documentation/extend-acucobol/>)
- [EDM2](<https://www.edm2.com/index.php/ACUCOBOL-GT>)

**RM/COBOL**

- [Certified, Computerworld, 25 August 1986](<https://archive.org/stream/computerworld2034unse/computerworld2034unse_djvu.txt>)
- [advertised, 3 November 1986](<https://archive.org/stream/computerworld2035unse13/computerworld2035unse13_djvu.txt>)
- [6.0, 14 November 1994](<https://archive.org/stream/computerworld2846unse/computerworld2846unse_djvu.txt>)
- [Versions sold in June 1997, archived](<http://web.archive.org/web/19970629054936/http://www.liant.com/rm/techinfo/versions.html>)
- [7.0, archived](<http://web.archive.org/web/20010509105322/http://www.liant.com:80/news/releases/19990513_version7.php3>)
- [7.5, archived](<http://web.archive.org/web/20021012092842/http://www.liant.com:80/news/releases/20020903_v75.php3>)
- [8.0, archived](<http://web.archive.org/web/20030618042806/http://www.liant.com:80/news/releases/20030516_v8en.php3>)
- [User's guide of 12](<https://supportline.microfocus.com/documentation/books/Relativity/v12/rmcobolug_e02_v12.pdf>)
- [12.21](<https://community.rocketsoftware.com/rocket-rm-cobol-32/rm-cobol-12-21-is-now-available-27764>)
- [EDM2](<https://www.edm2.com/index.php/RM/COBOL>)

**HP NonStop**

- [COBOL85, Computerworld, 22 September 1986](<https://archive.org/stream/computerworld2038unse/computerworld2038unse_djvu.txt>)
- [Tandem Systems Review, February 1986](<https://vtda.org/pubs/Tadem_Systems_Review/TandemSystemsReview_V2N1_Feb86.pdf>)
- [Manual of ECOBOL](<https://www.manualshelf.com/manual/hp/hp-integrity-nonstop-j-series/cobol-manual-for-tnse-programs-h0608-j0603.html>)
- [Manual of NMCOBOL](<https://www.manualshelf.com/manual/hp/hp-nonstop-g-series/cobol-manual-for-tns-and-tnsr-programs.html>)
- [L15.02 and NonStop X](<https://availabilitydigest.com/public_articles/1005/nonstop_x.pdf>)

**GnuCOBOL**

- [Features and history](<https://gnucobol.sourceforge.io/further-information.html>)
- [OpenCOBOL 0.9](<https://gnucobol.sourceforge.io/faq/index.html>)
