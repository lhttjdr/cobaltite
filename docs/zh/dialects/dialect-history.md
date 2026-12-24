# 各方言及其版本的年代

本文是英文版 [`docs/dialects/dialect-history.md`](../../dialects/dialect-history.md) 的翻译，以英文版为准；译自提交 `78f4056`。

各 COBOL 编译器及其版本的发布时间。

相关：[dialect-versions](dialect-versions.md) · [compatibility](compatibility/README.md) · [文档目录](../README.md#文档目录)

曾有哪些编译器，出现于何时。本文用于判断一个程序或一本手册有多旧，以及哪些版本属于同一时期。它不涉及 Cobaltite 支持什么：那在 [compatibility.md](compatibility/README.md#方言和版本) 中；版本在严格模式中如何起作用，见 [dialect-versions.md](dialect-versions.md)。

本文于 2026 年 12 月根据公开文档整理而成；[来源](#来源)列于文末。带 `~` 的年份不确定：来源说得含糊，或者只说明了计划。

阅读方法：

- 产品从其首个发行版起列出。在它之后出现了另一个产品，并不意味着它的支持就此结束，旧版本也往往仍在使用。
- 编译器的版本不是标准的版本。例如 Hitachi 的 COBOL2002 可以通过选项按 COBOL85 的规则编译。
- **COBOL85** 是标准，也是 Fujitsu 和 Hitachi 产品的名称。**COBOL97** 只是 Fujitsu 的一个产品：并没有 1997 年的标准。

## ISO 标准

| 标准 | 年份 |
| --- | --- |
| COBOL 68 | 1968 |
| COBOL 74 | 1974 |
| COBOL 85 | 1985；修正案 1 于 1989 年，修正案 2 于 1993 年 |
| COBOL 2002 | 2002 年 12 月 |
| COBOL 2014 | 2014 年 6 月 |
| COBOL 2023 | 2023 年 1 月 |

## IBM

### 大型机

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| OS/VS COBOL | 1974 | 1.2（1974） |
| VS COBOL II | 1985 | 1.2（~1986）、1.3（1988）、1.4（1993） |
| COBOL/370 及其后继产品 | 1991 | 1.2（~1995）、2.1（1997） |
| Enterprise COBOL 3 | 2001 | 3.1（2001）、3.4（2005） |
| Enterprise COBOL 4 | 2007 | 4.1（2007）、4.2（2009） |
| Enterprise COBOL 5 | 2013 | 5.1（2013）、5.2（2015） |
| Enterprise COBOL 6 | 2016 | 6.1（2016）、6.2（2017）、6.3（2019）、6.4（2022）、6.5（2025） |

VS COBOL II 于 1984 年初宣布。1984 年 12 月时它计划于 1985 年第一季度推出，1985 年 8 月可以购买。1985 年 9 月的一份错误记录提到了 1.0 和 1.1。Release 2 于 1986 年 9 月宣布，定于 12 月 19 日推出。

### ILE COBOL，随 IBM i 提供

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| ILE COBOL/400 | 1994 | V3R0M5（1994），比 V3R1 早半年 |
| ILE COBOL | 2006 | V5R4（2006）、6.1（2008）、7.1（2010）、7.2（2014）、7.3（2016）、7.4（2019）、7.5（2022）、7.6（2025） |

## Fujitsu

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| COBOL85 | 1986 | 1985 年 11 月宣布，用于大型机（OSIV/F4 MSP），1986 年 2 月起提供 |
| COBOL97 | 1997 | |
| NetCOBOL | 2002 | V7.0（2002）、V10.5（~2012）、V11（2013）、V12（2017）、V13（2023） |
| NetCOBOL for .NET | 2002 | V1.0（2002）、V5.0（2012）、V7.0（2015）、V9.0（2024） |

**NetCOBOL for .NET 有自己的版本号**：它的 V7.0 是 2015 年的，而其他产品的 V7.0 是 2002 年的。

## Hitachi

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| COBOL85 | 1994 | V6（~2000 年 1 月）、V7（~2002） |
| COBOL2002 | 2003 | 首个版本（计划于 2003 年 4 月底）、64 位（2006）、05-10（~2026 年 1 月） |

1994 年来自 Hitachi 自己的历史。COBOL85 在大型机（VOS3）上可能更早，但没有找到年份。其手册为『COBOL85 言語』（6190-3-723）和『COBOL85 使用の手引』（6190-3-725）。V6 和首个 COBOL2002 只找到了计划的月份。

## Micro Focus，现为 Rocket Software

### Micro Focus COBOL

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| Object COBOL | 1994 | 3.2（~1994），16 位的附加组件；3.3（1995 年 2 月），首个完整的编译器 |
| Net Express | 1997 | 3.0J（1999 年 4 月）、3.1（2000 年 5 月）、带 .NET 的版本（2003）、4.0J（2003 年 9 月）、5.0J（2006）、5.1J（2008） |
| Server Express | 1999 | 1.0（1999 年 7 月 19 日）、5.1J（2008） |
| Visual COBOL | 2010 | R3（2011 年 1 月）、2.0（2012）、2.1（2013）、2.2（2014）、2.3（~2016）、3（2017）、4（2018）、5（2019）、6（2020）、7（2021）、8（2022）、9（2023）、10（2024）、11（2025）、12（2026 年 10 月） |

- Net Express 在 1997 年 5 月时仍处于 beta 阶段，7 月初交付。后来的一篇报道说，它从 6 月起在美国销售。
- 带 **J** 的版本是日文版，日期是日本的日期。英文版可能更早。
- Visual COBOL 于 2010 年 4 月随 Visual Studio 2010 推出，日文版于 10 月推出。
- 哪个版本对应 `MFLEVEL` 的哪个级别，见 [dialect-versions.md](dialect-versions.md#来源)。

### ACUCOBOL-GT（extend）

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| ACUCOBOL-85 | 1989 | 2.4 在 1997 年仍有销售 |
| ACUCOBOL-GT | 1996 | 3.0（~1996）、4.0（1998）、8.0（2007）、9.0（~2010）、9.1（2011）、9.2（2013）、10.0（2015）、10.1（2017）、10.2（2018）、10.4（2021）、10.5（2022） |

9.0 至 10.2 按发行说明的日期，10.4 和 10.5 按手册页面上的月份。它们的实际交付可能早或晚几周。没有找到 10.3 的日期。

### RM/COBOL

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| RM/COBOL | 1984 | 1.5（1984） |
| RM/COBOL-85 | 1986 | 2.0（1987）、5.3（~1993）、6.0（1994 年 11 月宣布；DOS 版于 1995 年 4 月） |
| RM/COBOL | 1997 | 6.5（1997 年 6 月或稍早）、7.0（1999 年 5 月）、7.5（~2002）、8.0（2003）、12（2008）、12.12（~2016）、12.15（2018）、12.21（~2026 年 1 月） |

RM/COBOL-85 于 1986 年 8 月通过认证，11 月刊登广告。从 6.5 起，其名称去掉了 `-85`。

## HP NonStop

新型的机器会有自己的编译器：

| 编译器 | 始于 | 用于 |
| --- | --- | --- |
| COBOL85 | 1986 年 5 月 | TNS |
| NMCOBOL | ~1997 | TNS/R；其手册中最早的版本是 D44.01 |
| ECOBOL | 2005 年 7 月 | TNS/E（Integrity） |
| XCOBOL | 2015 年 3 月 30 日 | TNS/X（NonStop X），随 L15.02 |

1986 年 9 月，COBOL85 刚刚通过 COBOL 85 高级别的测试。没有找到 NMCOBOL 的日期：其手册中的一个示例是用 1997 年 4 月的编译器生成的。

## GnuCOBOL

| 产品 | 始于 | 版本 |
| --- | --- | --- |
| OpenCOBOL | 2002 | 0.9（2002）、1.1（2009） |
| GnuCOBOL | 2014 | 1.1（2014）、2.2（2017）、3.1（2020）、3.2（2023） |

## 来源

Computerworld 依据 archive.org 的扫描版。“存档”是指 web.archive.org 上的副本。

**ISO**

- [所有标准和修正案](<https://en.wikipedia.org/wiki/COBOL>)
- [2002](<https://www.iso.org/standard/28805.html>)
- [2014](<https://www.iso.org/standard/51416.html>)
- [2023](<https://www.iso.org/standard/74527.html>)

**IBM，大型机**

- [编译器的名称和版本](<https://www.ibm.com/support/knowledgecenter/en/SS6SG3_6.2.0/migrate/igympreab2.html>)
- [Enterprise COBOL 的版本](<https://en.wikipedia.org/wiki/IBM_COBOL>)
- [VS COBOL II：计划，Computerworld，1984 年 12 月 17 日](<https://archive.org/stream/computerworld1851unse/computerworld1851unse_djvu.txt>)
- [早期用户，1985 年 2 月 25 日](<https://archive.org/stream/computerworld198unse/computerworld198unse_djvu.txt>)
- [交付，1985 年 8 月 26 日](<https://archive.org/stream/computerworld1934unse/computerworld1934unse_djvu.txt>)
- [Release 2，1986 年 9 月 15 日](<https://archive.org/stream/computerworld2037unse/computerworld2037unse_djvu.txt>)
- [错误记录 II02167](<https://www.ibm.com/support/pages/apar/II02167>)

**IBM i**

- [系统的版本](<https://en.wikipedia.org/wiki/IBM_i>)
- [ILE COBOL/400 的第一本手册，1994 年 6 月](<https://www.esselware.com.mx/IBMi_en_Espanol/Cobol/Cobol400_Programmers_Guide.pdf>)

**Fujitsu**

- [NetCOBOL 简介，第 16 页](<https://docs.fujitsu/documents/002482/netcobol-introduction.pdf>)
- [NetCOBOL 的销售历史](<https://www.fujitsu.com/jp/products/software/middleware/business-middleware/middleware/cobol/products/saleslog/>)
- [新闻稿，2002 年 5 月](<https://info.archives.global.fujitsu/jp/news/2002/05/9.html>)
- [日经关于 V7.0 和 .NET V1.0 的报道](<https://xtech.nikkei.com/it/free/NSW/NEWS/20020509/1/>)
- [OSIV/F4 MSP，IPSJ Computer Museum](<https://museum.ipsj.or.jp/computer/os/fujitsu/0010.html>)

**Hitachi**

- [软件事业部的历史](<https://www.hitachi.co.jp/Div/soft/history.html>)
- [COBOL85 V7，存档](<http://web.archive.org/web/20031216230955/http://www.hitachi.co.jp/Prod/comp/soft1/cobol85/history/history.html>)
- [COBOL85 V6 的产品目录](<https://www.hitachi.co.jp/Prod/comp/soft1/download/catalog/pr/cobol85.pdf>)
- [日经关于 COBOL2002 的报道](<https://xtech.nikkei.com/it/free/NSW/NEWS/20021211/3/>)
- [COBOL2002 的新闻](<https://www.hitachi.co.jp/Prod/comp/soft1/cobol/topics/index.html>)
- [关于 64 位的新闻稿](<https://www.hitachi.co.jp/New/cnews/month/2006/02/0202a.html>)

**Micro Focus**

- [Visual COBOL 的版本](<https://endoflife.date/visual-cobol>)
- [11 和 12，依据 Rocket 的生命周期表](<https://github.com/endoflife-date/endoflife.date/issues/11561>)
- [Object COBOL 3.2 和 3.3](<https://www.techmonitor.ai/technology/micro_focus_announces_object_cobol_v33/>)
- [Net Express beta，1997 年 5 月，存档](<http://web.archive.org/web/19970513062236/http://www.microfocus.com/NetExpress/>)
- [Net Express 交付，1997 年 7 月，存档](<http://web.archive.org/web/19970704220900/http://www.microfocus.com/NetExpress/netav.htm>)
- [日经关于 1997 年 6 月起销售以及 3.0J 的报道](<https://xtech.nikkei.com/it/free/NSW/NEWS/backnumber/380/>)
- [Net Express 3.1，comp.lang.cobol](<https://groups.google.com/g/comp.lang.cobol/c/gxGaP3aPpYc>)
- [带 .NET 的 Net Express](<https://esj.com/articles/2003/11/04/micro-focus-unveils-net-express-with-net.aspx>)
- [4.0J，日经](<https://xtech.nikkei.com/it/free/SI/NEWS/20030514/1/>)
- [5.0J，ITmedia](<https://www.itmedia.co.jp/enterprise/articles/0611/01/news109.html>)
- [5.1J，@IT](<https://atmarkit.itmedia.co.jp/news/200809/01/microfocus.html>)
- [Server Express 宣布，1999 年 5 月，存档](<http://web.archive.org/web/19990827135657/http://merant.com/about/news/mf/990503.asp>)
- [Server Express 发布，1999 年 7 月，存档](<http://web.archive.org/web/19991007125531/http://www.merant.com:80/about/news/mf/990719.asp>)
- [安装 Server Express 1.0](<https://www3.software.ibm.com/aix/tools/merant/licensing.html>)
- [Visual COBOL，2010 年 4 月](<https://itbrief.co.nz/story/microsoft-takes-a-micro-focus>)
- [日文版 Visual COBOL，IT Leaders](<https://it.impress.co.jp/articles/-/8190>)
- [Visual COBOL R3](<https://www.computerworld.com/article/1463357/cobol-comes-to-the-cloud-2.html>)

**ACUCOBOL-GT**

- [Acucorp 的历史，存档](<http://web.archive.org/web/20021208085206/http://www.acucorp.com/company/press/presskit/acucorp_history.php>)
- [8.0，存档](<http://web.archive.org/web/20080112191202/http://www.acucorp.com/company/newsletter/eupdate/2007/eupdate_September_2007.html>)
- [发行说明，存档：9.0](<http://web.archive.org/web/20220927085003/https://supportline.microfocus.com/documentation/books/ACU/900/extend900ReleaseNotes.pdf>)
- [9.1](<http://web.archive.org/web/20220927070154/https://supportline.microfocus.com/documentation/books/ACU/910/acu910releasenotes.pdf>)
- [9.2](<http://web.archive.org/web/20230203034701/https://supportline.microfocus.com/documentation/books/ACU/920/Extend-92-Release-Notes=2=PDF-(MF)=en.pdf>)
- [10.0](<http://web.archive.org/web/20210125082325/https://supportline.microfocus.com/documentation/books/ACU/10/Extend_10_Release_Notes.pdf>)
- [10.1](<http://web.archive.org/web/20230203031203/https://supportline.microfocus.com/documentation/books/ACU/1010/Extend_1010_Release_Notes.pdf>)
- [10.2](<http://web.archive.org/web/20230202012058/https://www.microfocus.com/documentation/extend-acucobol/1020/Extend_1020_Release_Notes.pdf>)
- [10.4 和 10.5 的月份，存档](<http://web.archive.org/web/20230202152426/https://www.microfocus.com/documentation/extend-acucobol/>)
- [EDM2](<https://www.edm2.com/index.php/ACUCOBOL-GT>)

**RM/COBOL**

- [通过认证，Computerworld，1986 年 8 月 25 日](<https://archive.org/stream/computerworld2034unse/computerworld2034unse_djvu.txt>)
- [广告，1986 年 11 月 3 日](<https://archive.org/stream/computerworld2035unse13/computerworld2035unse13_djvu.txt>)
- [6.0，1994 年 11 月 14 日](<https://archive.org/stream/computerworld2846unse/computerworld2846unse_djvu.txt>)
- [1997 年 6 月销售的版本，存档](<http://web.archive.org/web/19970629054936/http://www.liant.com/rm/techinfo/versions.html>)
- [7.0，存档](<http://web.archive.org/web/20010509105322/http://www.liant.com:80/news/releases/19990513_version7.php3>)
- [7.5，存档](<http://web.archive.org/web/20021012092842/http://www.liant.com:80/news/releases/20020903_v75.php3>)
- [8.0，存档](<http://web.archive.org/web/20030618042806/http://www.liant.com:80/news/releases/20030516_v8en.php3>)
- [12 的用户指南](<https://supportline.microfocus.com/documentation/books/Relativity/v12/rmcobolug_e02_v12.pdf>)
- [12.21](<https://community.rocketsoftware.com/rocket-rm-cobol-32/rm-cobol-12-21-is-now-available-27764>)
- [EDM2](<https://www.edm2.com/index.php/RM/COBOL>)

**HP NonStop**

- [COBOL85，Computerworld，1986 年 9 月 22 日](<https://archive.org/stream/computerworld2038unse/computerworld2038unse_djvu.txt>)
- [Tandem Systems Review，1986 年 2 月](<https://vtda.org/pubs/Tadem_Systems_Review/TandemSystemsReview_V2N1_Feb86.pdf>)
- [ECOBOL 的手册](<https://www.manualshelf.com/manual/hp/hp-integrity-nonstop-j-series/cobol-manual-for-tnse-programs-h0608-j0603.html>)
- [NMCOBOL 的手册](<https://www.manualshelf.com/manual/hp/hp-nonstop-g-series/cobol-manual-for-tns-and-tnsr-programs.html>)
- [L15.02 和 NonStop X](<https://availabilitydigest.com/public_articles/1005/nonstop_x.pdf>)

**GnuCOBOL**

- [功能和历史](<https://gnucobol.sourceforge.io/further-information.html>)
- [OpenCOBOL 0.9](<https://gnucobol.sourceforge.io/faq/index.html>)
