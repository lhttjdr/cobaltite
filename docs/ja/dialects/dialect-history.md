# 年ごとの方言とそのバージョン

この文書は英語版 [`docs/dialects/dialect-history.md`](../../dialects/dialect-history.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

各 COBOL コンパイラとそのバージョンがいつ出たかを示します。

関連：[dialect-versions](dialect-versions.md) · [compatibility](compatibility/README.md) · [文書の目次](../README.md#文書の目次)

どのようなコンパイラが、いつあったか。プログラムやマニュアルがどれくらい古いか、どのバージョンが互いに対応するかを知るためのものです。Cobaltite が何をサポートしているかについては何も述べていません：それは [compatibility.md](compatibility/README.md#方言とバージョン) に、厳格モードでバージョンがどう働くかは [dialect-versions.md](dialect-versions.md) にあります。

2026 年 12 月に公開文書からまとめました。[出典](#出典)は末尾にあります。`~` の付いた年は確かではありません：出典があいまいか、予定しか述べていないものです。

読み方：

- 製品は最初のリリースから載せています。その後に別の製品が出たことは、そのときにサポートが終わったことを意味しません。古いバージョンが今も使われていることはよくあります。
- コンパイラのバージョンは規格のバージョンではありません。たとえば Hitachi の COBOL2002 は、オプションを付ければ COBOL85 の規則でコンパイルできます。
- **COBOL85** は規格であり、Fujitsu と Hitachi の製品の名前でもあります。**COBOL97** は Fujitsu の製品だけです：1997 年の規格はありません。

## ISO 規格

| 規格 | 年 |
| --- | --- |
| COBOL 68 | 1968 |
| COBOL 74 | 1974 |
| COBOL 85 | 1985。追補 1 は 1989 年、追補 2 は 1993 年 |
| COBOL 2002 | 2002 年 12 月 |
| COBOL 2014 | 2014 年 6 月 |
| COBOL 2023 | 2023 年 1 月 |

## IBM

### メインフレーム

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| OS/VS COBOL | 1974 | 1.2（1974） |
| VS COBOL II | 1985 | 1.2（~1986）、1.3（1988）、1.4（1993） |
| COBOL/370 とその後継 | 1991 | 1.2（~1995）、2.1（1997） |
| Enterprise COBOL 3 | 2001 | 3.1（2001）、3.4（2005） |
| Enterprise COBOL 4 | 2007 | 4.1（2007）、4.2（2009） |
| Enterprise COBOL 5 | 2013 | 5.1（2013）、5.2（2015） |
| Enterprise COBOL 6 | 2016 | 6.1（2016）、6.2（2017）、6.3（2019）、6.4（2022）、6.5（2025） |

VS COBOL II は 1984 年の初めに発表されました。1984 年 12 月には 1985 年の第 1 四半期に予定されており、1985 年 8 月には購入できました。1985 年 9 月のエラーの記録は 1.0 と 1.1 を挙げています。リリース 2 は 1986 年 9 月に、12 月 19 日向けとして発表されました。

### IBM i の ILE COBOL

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| ILE COBOL/400 | 1994 | V3R0M5（1994）。V3R1 の半年前 |
| ILE COBOL | 2006 | V5R4（2006）、6.1（2008）、7.1（2010）、7.2（2014）、7.3（2016）、7.4（2019）、7.5（2022）、7.6（2025） |

## Fujitsu

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| COBOL85 | 1986 | メインフレーム（OSIV/F4 MSP）向けに 1985 年 11 月に発表、1986 年 2 月から提供 |
| COBOL97 | 1997 | |
| NetCOBOL | 2002 | V7.0（2002）、V10.5（~2012）、V11（2013）、V12（2017）、V13（2023） |
| NetCOBOL for .NET | 2002 | V1.0（2002）、V5.0（2012）、V7.0（2015）、V9.0（2024） |

**NetCOBOL for .NET は独自のバージョン番号を持ちます**：その V7.0 は 2015 年のもので、ほかの製品の V7.0 は 2002 年のものです。

## Hitachi

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| COBOL85 | 1994 | V6（~2000 年 1 月）、V7（~2002） |
| COBOL2002 | 2003 | 最初のバージョン（2003 年 4 月末の予定）、64 ビット（2006）、05-10（~2026 年 1 月） |

1994 年は Hitachi 自身の沿革によります。メインフレーム（VOS3）の COBOL85 はもっと古いかもしれませんが、その年は見つかりませんでした。そのマニュアルは『COBOL85 言語』（6190-3-723）と『COBOL85 使用の手引』（6190-3-725）です。V6 と最初の COBOL2002 については、予定の月しか見つかりませんでした。

## Micro Focus（現在は Rocket Software）

### Micro Focus COBOL

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| Object COBOL | 1994 | 3.2（~1994）、16 ビット用の追加；3.3（1995 年 2 月）、最初の完全なコンパイラ |
| Net Express | 1997 | 3.0J（1999 年 4 月）、3.1（2000 年 5 月）、.NET 対応（2003）、4.0J（2003 年 9 月）、5.0J（2006）、5.1J（2008） |
| Server Express | 1999 | 1.0（1999 年 7 月 19 日）、5.1J（2008） |
| Visual COBOL | 2010 | R3（2011 年 1 月）、2.0（2012）、2.1（2013）、2.2（2014）、2.3（~2016）、3（2017）、4（2018）、5（2019）、6（2020）、7（2021）、8（2022）、9（2023）、10（2024）、11（2025）、12（2026 年 10 月） |

- Net Express は 1997 年 5 月にはまだベータ版で、7 月の初めに出荷されました。後の報告によれば、米国では 6 月から販売されていました。
- **J** の付いたバージョンは日本語版で、日付は日本のものです。英語版はもっと古いかもしれません。
- Visual COBOL は 2010 年 4 月に Visual Studio 2010 とともに登場し、日本語版は 10 月に出ました。
- どのバージョンが `MFLEVEL` のどのレベルを持つかは [dialect-versions.md](dialect-versions.md#出所) にあります。

### ACUCOBOL-GT（extend）

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| ACUCOBOL-85 | 1989 | 2.4 は 1997 年にもまだ販売されていた |
| ACUCOBOL-GT | 1996 | 3.0（~1996）、4.0（1998）、8.0（2007）、9.0（~2010）、9.1（2011）、9.2（2013）、10.0（2015）、10.1（2017）、10.2（2018）、10.4（2021）、10.5（2022） |

9.0 から 10.2 はリリースノートの日付により、10.4 と 10.5 はマニュアルのページにある月によります。実際の出荷は数週間前後しているかもしれません。10.3 の日付は見つかりませんでした。

### RM/COBOL

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| RM/COBOL | 1984 | 1.5（1984） |
| RM/COBOL-85 | 1986 | 2.0（1987）、5.3（~1993）、6.0（1994 年 11 月に発表；DOS 用は 1995 年 4 月） |
| RM/COBOL | 1997 | 6.5（1997 年 6 月かその少し前）、7.0（1999 年 5 月）、7.5（~2002）、8.0（2003）、12（2008）、12.12（~2016）、12.15（2018）、12.21（~2026 年 1 月） |

RM/COBOL-85 は 1986 年 8 月に認定され、11 月に広告が出ました。6.5 でその名前から `-85` がなくなりました。

## HP NonStop

新しい種類のマシンには、それ専用のコンパイラができます：

| コンパイラ | 開始 | 対象 |
| --- | --- | --- |
| COBOL85 | 1986 年 5 月 | TNS |
| NMCOBOL | ~1997 | TNS/R。そのマニュアルにある最も古いバージョンは D44.01 |
| ECOBOL | 2005 年 7 月 | TNS/E（Integrity） |
| XCOBOL | 2015 年 3 月 30 日 | TNS/X（NonStop X）、L15.02 とともに |

COBOL85 は、1986 年 9 月に COBOL 85 の上位水準のテストに合格したばかりでした。NMCOBOL の日付は見つかりませんでした：そのマニュアルの例は 1997 年 4 月のコンパイラで作られています。

## GnuCOBOL

| 製品 | 開始 | バージョン |
| --- | --- | --- |
| OpenCOBOL | 2002 | 0.9（2002）、1.1（2009） |
| GnuCOBOL | 2014 | 1.1（2014）、2.2（2017）、3.1（2020）、3.2（2023） |

## 出典

Computerworld は archive.org がスキャンしたものです。「アーカイブ」は web.archive.org にある複製です。

**ISO**

- [すべての規格と追補](<https://en.wikipedia.org/wiki/COBOL>)
- [2002](<https://www.iso.org/standard/28805.html>)
- [2014](<https://www.iso.org/standard/51416.html>)
- [2023](<https://www.iso.org/standard/74527.html>)

**IBM、メインフレーム**

- [コンパイラの名前とバージョン](<https://www.ibm.com/support/knowledgecenter/en/SS6SG3_6.2.0/migrate/igympreab2.html>)
- [Enterprise COBOL のバージョン](<https://en.wikipedia.org/wiki/IBM_COBOL>)
- [VS COBOL II：予定、Computerworld、1984 年 12 月 17 日](<https://archive.org/stream/computerworld1851unse/computerworld1851unse_djvu.txt>)
- [初期の利用者、1985 年 2 月 25 日](<https://archive.org/stream/computerworld198unse/computerworld198unse_djvu.txt>)
- [出荷、1985 年 8 月 26 日](<https://archive.org/stream/computerworld1934unse/computerworld1934unse_djvu.txt>)
- [リリース 2、1986 年 9 月 15 日](<https://archive.org/stream/computerworld2037unse/computerworld2037unse_djvu.txt>)
- [エラーの記録 II02167](<https://www.ibm.com/support/pages/apar/II02167>)

**IBM i**

- [システムのバージョン](<https://en.wikipedia.org/wiki/IBM_i>)
- [ILE COBOL/400 の最初のマニュアル、1994 年 6 月](<https://www.esselware.com.mx/IBMi_en_Espanol/Cobol/Cobol400_Programmers_Guide.pdf>)

**Fujitsu**

- [NetCOBOL の紹介、16 ページ](<https://docs.fujitsu/documents/002482/netcobol-introduction.pdf>)
- [NetCOBOL の販売履歴](<https://www.fujitsu.com/jp/products/software/middleware/business-middleware/middleware/cobol/products/saleslog/>)
- [プレスリリース、2002 年 5 月](<https://info.archives.global.fujitsu/jp/news/2002/05/9.html>)
- [V7.0 と .NET V1.0 についての日経の記事](<https://xtech.nikkei.com/it/free/NSW/NEWS/20020509/1/>)
- [OSIV/F4 MSP、情報処理学会コンピュータ博物館](<https://museum.ipsj.or.jp/computer/os/fujitsu/0010.html>)

**Hitachi**

- [ソフトウェア事業部の沿革](<https://www.hitachi.co.jp/Div/soft/history.html>)
- [COBOL85 V7、アーカイブ](<http://web.archive.org/web/20031216230955/http://www.hitachi.co.jp/Prod/comp/soft1/cobol85/history/history.html>)
- [COBOL85 V6 のカタログ](<https://www.hitachi.co.jp/Prod/comp/soft1/download/catalog/pr/cobol85.pdf>)
- [COBOL2002 についての日経の記事](<https://xtech.nikkei.com/it/free/NSW/NEWS/20021211/3/>)
- [COBOL2002 のニュース](<https://www.hitachi.co.jp/Prod/comp/soft1/cobol/topics/index.html>)
- [64 ビットについてのプレスリリース](<https://www.hitachi.co.jp/New/cnews/month/2006/02/0202a.html>)

**Micro Focus**

- [Visual COBOL のバージョン](<https://endoflife.date/visual-cobol>)
- [11 と 12、Rocket のライフサイクル表による](<https://github.com/endoflife-date/endoflife.date/issues/11561>)
- [Object COBOL 3.2 と 3.3](<https://www.techmonitor.ai/technology/micro_focus_announces_object_cobol_v33/>)
- [Net Express のベータ版、1997 年 5 月、アーカイブ](<http://web.archive.org/web/19970513062236/http://www.microfocus.com/NetExpress/>)
- [Net Express の出荷、1997 年 7 月、アーカイブ](<http://web.archive.org/web/19970704220900/http://www.microfocus.com/NetExpress/netav.htm>)
- [1997 年 6 月からの販売と 3.0J についての日経の記事](<https://xtech.nikkei.com/it/free/NSW/NEWS/backnumber/380/>)
- [Net Express 3.1、comp.lang.cobol](<https://groups.google.com/g/comp.lang.cobol/c/gxGaP3aPpYc>)
- [.NET 対応の Net Express](<https://esj.com/articles/2003/11/04/micro-focus-unveils-net-express-with-net.aspx>)
- [4.0J、日経](<https://xtech.nikkei.com/it/free/SI/NEWS/20030514/1/>)
- [5.0J、ITmedia](<https://www.itmedia.co.jp/enterprise/articles/0611/01/news109.html>)
- [5.1J、@IT](<https://atmarkit.itmedia.co.jp/news/200809/01/microfocus.html>)
- [Server Express の発表、1999 年 5 月、アーカイブ](<http://web.archive.org/web/19990827135657/http://merant.com/about/news/mf/990503.asp>)
- [Server Express のリリース、1999 年 7 月、アーカイブ](<http://web.archive.org/web/19991007125531/http://www.merant.com:80/about/news/mf/990719.asp>)
- [Server Express 1.0 のインストール](<https://www3.software.ibm.com/aix/tools/merant/licensing.html>)
- [Visual COBOL、2010 年 4 月](<https://itbrief.co.nz/story/microsoft-takes-a-micro-focus>)
- [日本語版 Visual COBOL、IT Leaders](<https://it.impress.co.jp/articles/-/8190>)
- [Visual COBOL R3](<https://www.computerworld.com/article/1463357/cobol-comes-to-the-cloud-2.html>)

**ACUCOBOL-GT**

- [Acucorp の沿革、アーカイブ](<http://web.archive.org/web/20021208085206/http://www.acucorp.com/company/press/presskit/acucorp_history.php>)
- [8.0、アーカイブ](<http://web.archive.org/web/20080112191202/http://www.acucorp.com/company/newsletter/eupdate/2007/eupdate_September_2007.html>)
- [リリースノート、アーカイブ：9.0](<http://web.archive.org/web/20220927085003/https://supportline.microfocus.com/documentation/books/ACU/900/extend900ReleaseNotes.pdf>)
- [9.1](<http://web.archive.org/web/20220927070154/https://supportline.microfocus.com/documentation/books/ACU/910/acu910releasenotes.pdf>)
- [9.2](<http://web.archive.org/web/20230203034701/https://supportline.microfocus.com/documentation/books/ACU/920/Extend-92-Release-Notes=2=PDF-(MF)=en.pdf>)
- [10.0](<http://web.archive.org/web/20210125082325/https://supportline.microfocus.com/documentation/books/ACU/10/Extend_10_Release_Notes.pdf>)
- [10.1](<http://web.archive.org/web/20230203031203/https://supportline.microfocus.com/documentation/books/ACU/1010/Extend_1010_Release_Notes.pdf>)
- [10.2](<http://web.archive.org/web/20230202012058/https://www.microfocus.com/documentation/extend-acucobol/1020/Extend_1020_Release_Notes.pdf>)
- [10.4 と 10.5 の月、アーカイブ](<http://web.archive.org/web/20230202152426/https://www.microfocus.com/documentation/extend-acucobol/>)
- [EDM2](<https://www.edm2.com/index.php/ACUCOBOL-GT>)

**RM/COBOL**

- [認定、Computerworld、1986 年 8 月 25 日](<https://archive.org/stream/computerworld2034unse/computerworld2034unse_djvu.txt>)
- [広告、1986 年 11 月 3 日](<https://archive.org/stream/computerworld2035unse13/computerworld2035unse13_djvu.txt>)
- [6.0、1994 年 11 月 14 日](<https://archive.org/stream/computerworld2846unse/computerworld2846unse_djvu.txt>)
- [1997 年 6 月に販売されていたバージョン、アーカイブ](<http://web.archive.org/web/19970629054936/http://www.liant.com/rm/techinfo/versions.html>)
- [7.0、アーカイブ](<http://web.archive.org/web/20010509105322/http://www.liant.com:80/news/releases/19990513_version7.php3>)
- [7.5、アーカイブ](<http://web.archive.org/web/20021012092842/http://www.liant.com:80/news/releases/20020903_v75.php3>)
- [8.0、アーカイブ](<http://web.archive.org/web/20030618042806/http://www.liant.com:80/news/releases/20030516_v8en.php3>)
- [12 のユーザーズガイド](<https://supportline.microfocus.com/documentation/books/Relativity/v12/rmcobolug_e02_v12.pdf>)
- [12.21](<https://community.rocketsoftware.com/rocket-rm-cobol-32/rm-cobol-12-21-is-now-available-27764>)
- [EDM2](<https://www.edm2.com/index.php/RM/COBOL>)

**HP NonStop**

- [COBOL85、Computerworld、1986 年 9 月 22 日](<https://archive.org/stream/computerworld2038unse/computerworld2038unse_djvu.txt>)
- [Tandem Systems Review、1986 年 2 月](<https://vtda.org/pubs/Tadem_Systems_Review/TandemSystemsReview_V2N1_Feb86.pdf>)
- [ECOBOL のマニュアル](<https://www.manualshelf.com/manual/hp/hp-integrity-nonstop-j-series/cobol-manual-for-tnse-programs-h0608-j0603.html>)
- [NMCOBOL のマニュアル](<https://www.manualshelf.com/manual/hp/hp-nonstop-g-series/cobol-manual-for-tns-and-tnsr-programs.html>)
- [L15.02 と NonStop X](<https://availabilitydigest.com/public_articles/1005/nonstop_x.pdf>)

**GnuCOBOL**

- [機能と沿革](<https://gnucobol.sourceforge.io/further-information.html>)
- [OpenCOBOL 0.9](<https://gnucobol.sourceforge.io/faq/index.html>)
