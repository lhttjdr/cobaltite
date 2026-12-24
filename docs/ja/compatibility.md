# バージョンとサポート範囲

[English](../compatibility.md) · [简体中文](../zh/compatibility.md) · 日本語

この文書は英語版 [`docs/compatibility.md`](../compatibility.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `ba59da53` です。

どの方言、バージョン、機能をサポートしているかを、各セルの出典とともに示します。

関連：[compatibility-notes](compatibility-notes.md) · [dialect-versions](dialect-versions.md) · [dialect-history](dialect-history.md) · [evidence](evidence.md) · [文書の目次](README.md#文書の目次)

2026 年 12 月 13 日時点の状態です。[README](README.md) に概要があります。

| 記号 | 意味 |
| --- | --- |
| ✔ | サポートしている |
| ◐ | 一部をサポート。バージョンについては：サポートしているが、別のバージョンの規則または不完全な一覧によるため、ずれることがある |
| ✘ | サポートしていない |
| – | 該当しない |

## 方言とバージョン

お使いのコンパイラとそのバージョンを探してください。表に**名前**がある場合、厳格モードはそのバージョンの規則に従います。`--dialect IBM:6.2` のように指定し、バージョンを省くと最新のものになります。方言の他のバージョンはすべて同じ規則になり、その規則は表で出典があるバージョンから来ています。レコードレイアウトはバージョンに依存しません。一覧にないバージョン向けのプログラムも同じように構文解析され、文法が知らないテキストは読み飛ばされて報告されます。各バージョンがどれほど古いかは [dialect-history.md](dialect-history.md) でわかります。

- **構文の出典**：その構文についての知識がどこから来ているか。そのバージョンを調べていない場合は*なし*。
- **厳格モード**：方言にない構文についての警告。
- **予約語**：予約されている名前も厳格モードが報告する。
- **レイアウト**：データ項目のオフセットと長さ。
- **比較**：コンパイラ自身の結果との比較。`–` はベンダーが[それを許可していない](#比較していないコンパイラ)か、コンパイラがない場合です。
- **資料**：そのバージョンのマニュアルが手元にあるか。リンク付きです：✔ 全体、◐ 一部、草案、または別の種類の文書、✘ なし。構文の出典より新しいことがあります。ファイルとその版は [reference](../../reference/README.md) にあります。

| 方言 | バージョン（名前） | 構文の出典 | 厳格モード | 予約語 | レイアウト | 比較 | 資料 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **IBM** | | | | | | | |
| Enterprise COBOL for z/OS | 3.x、4.1 | なし | ◐ | ◐ | ◐ | – | ◐ [3.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr10.pdf)（SC27-1408-01）、[3.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr30.pdf)（SC27-1408-03）、[4.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr40.pdf)（SC23-8528-00）の言語解説書。3.1 と 3.3 のもの、プログラミング ガイドはなし |
| `IBM` | 4.2（`IBM:4.2`） | マニュアル | ✔ | ✔ | ✔ | – | ✔ [言語解説書](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf) |
| | 5.1（`IBM:5.1`） | 変更点の一覧 | ✔ | ✔ | ◐ | – | ✘、[6.4 の移行ガイド](https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf)のみ |
| | 5.2、6.1、6.2、6.3（`IBM:5.2` ...） | 予約語、変更点の一覧 ¹ | ✔ | ✔ | ◐ | – | ✔ [5.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf)、[6.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf)、[6.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf)、[6.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf) |
| | 6.4（`IBM:6.4`） | マニュアルの一部；変更点の一覧 ¹ | ✔ | ✔ | ✔ | – | ✔ [言語解説書](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf) |
| | 6.5 | なし | ◐ | ◐ | ◐ | – | ◐ [日本語の言語解説書](https://web.archive.org/web/20260608225319/https://www.ibm.com/docs/ja/SS6SG3_6.5/pdf/lrmvs.pdf)（2025）と[移行ガイド](https://web.archive.org/web/20260607084029/https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/mg.pdf)（GC27-8715-04）。英語の言語解説書はなし（[evidence.md](evidence.md#ibm-6-5-manuals)） |
| COBOL for OS/390 & VM、COBOL for VSE/ESA | 2.2、1.1 | なし | ◐ | ◐ | ◐ | – | ✔ OS/390 & VM 2.2：[言語解説書](https://publibfp.dhe.ibm.com/epubs/pdf/igylr205.pdf)（SC26-9046-04）、[プログラミング ガイド](https://publibfp.dhe.ibm.com/epubs/pdf/igypg205.pdf)（SC26-9049-05）、[移行ガイド](https://publibfp.dhe.ibm.com/epubs/pdf/igymg202.pdf)（SC28-1939-02）。VSE/ESA 1.1：[言語解説書](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268073.pdf)（SC26-8073-02）、[プログラミング ガイド](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268072.pdf)（SC26-8072-02） |
| ILE COBOL | IBM i 7.3 | マニュアル | ✔ | ✔ | ✘ | – | ✔ [言語解説書](https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf) |
| `ILE` | その他 | なし | ◐ | ◐ | ✘ | – | ◐ [1994 年の COBOL/400](https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf) |
| OS/VS COBOL、VS COBOL II | | 個々の句 | ✘ | ✘ | ✘ | – | ◐ OS/VS COBOL：[IBM VS COBOL for OS/VS 2.4](https://mirrorservice.org/sites/www.bitsavers.org/pdf/ibm/370/OS_VS/cobol/GC26-3857-3_IBM_VS_COBOL_for_OS_VS_Rel_2.4_Aug83.pdf)（GC26-3857-3、1983、スキャン）。VS COBOL II のものはなし |
| **Micro Focus** | | | | | | | |
| Micro Focus COBOL | レベル 1 から 9（`MF:1` から `MF:9`）² | 予約語、マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ LEVEL II COBOL の言語リファレンス（レベル 1、1984 年と 1985 年）、HP MPE/iX 5.0 版 COBOL for UNIX（COBOL 3.2、1994 年 4 月の Issue 14、その予約語がレベル 1 から 9 を与える）の言語リファレンスと、その Additional Topics、User Guide、Getting Started、Compatibility Guide、Solaris 2.3 版と DG/UX 版 COBOL 3.2.20 のリリースノート（[dialect-versions.md](dialect-versions.md#cobol-32-and-32j)）：[reference](../../reference/README.md) を参照 |
| `MF` | COBOL 3.2 と 3.2J（`MF:3.2`） | 予約語、マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ HP が MPE/iX 5.0 向けに再版した 3.2 の言語リファレンス（1994 年 4 月の Issue 14）と Solaris 2.3 版 3.2.20 のリリースノート。3.2J のマニュアルはなし（[dialect-versions.md](dialect-versions.md#mf-3-2-version)） |
| | Object COBOL 4.1（`MF:OC4.1`、`MF:10`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ Object COBOL 4.1、4.1.20 の言語リファレンスとほかの本：[reference](../../reference/README.md) を参照 |
| | Net Express 3.0（`MF:NE3.0`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 言語リファレンス：[reference](../../reference/README.md) を参照 |
| | Net Express 3.1、Server Express 2.0、2.2 SP1（`MF:NE3.1`、`MF:SX2.0`、`MF:SX2.2`、`MF:11`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 言語リファレンスと、Server Express 1.0、2.0 のほかの本：[reference](../../reference/README.md) を参照 |
| | Net Express 4.0（`MF:NE4.0`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 言語リファレンス：[reference](../../reference/README.md) を参照 |
| | Server Express 4.0 SP1（`MF:SX4.0SP1`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス、英語と日本語：[reference](../../reference/README.md) を参照 |
| | Server Express 4.0 SP2（`MF:SX4.0SP2`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 言語リファレンス（日本語）、Server Express 4.0、5.0、5.1 の言語リファレンスの一部のページ：[reference](../../reference/README.md) を参照 |
| | Net Express 5.0、5.1、Server Express 5.0（`MF:NE5.0`、`MF:SX5.0`、`MF:NE5.1`、`MF:12`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ 5.0 の言語リファレンス、5.0 WrapPack 3 の言語リファレンスの一部のページ、5.1 WrapPack 1 の予約語、Server Express 5.0 と 5.1 の言語リファレンス（日本語）、Net Express 5.1 WrapPack 1 と Server Express 5.1 WrapPack 2 の言語リファレンス（英語）：[reference](../../reference/README.md) を参照 |
| | Net Express 5.1 WrapPack 2 から 6.0 SP1、Visual COBOL R1（`MF:13` から `MF:15`） | 各レベルで追加された予約語、マニュアル（一部）³ | ◐ ⁴ | ◐ ⁵ | ◐ ⁶ | – | ◐ Net Express 6.0、Server Express 6.0、Studio Enterprise Edition 6.0 の言語リファレンスの一部のページ：[reference](../../reference/README.md) を参照 |
| | Enterprise Developer 2.1、Visual COBOL と Enterprise Developer 2.2（`MF:2.1`、`MF:2.2`、`MF:16`） | 予約語、マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ Enterprise Developer 2.1（英語、426 ページ、および日本語）と 2.2（日本語）の言語リファレンス：[reference](../../reference/README.md) を参照 |
| | 2.2 Update 1（`MF:2.2U1`、`MF:17`） | 予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス、予約語と `MFLEVEL`（日本語）：[reference](../../reference/README.md) を参照 |
| | 2.2 Update 2 と 2.3（`MF:2.2U2`、`MF:2.3`、`MF:18`） | 予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス、予約語と `MFLEVEL`（日本語）：[reference](../../reference/README.md) を参照 |
| | 3.0 と 4.0（`MF:3.0`、`MF:4.0`、`MF:19`） | マニュアル ⁷、予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）：[reference](../../reference/README.md) を参照 |
| | 5.0（`MF:5.0`、`MF:20`） | マニュアル ⁷、予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）：[reference](../../reference/README.md) を参照 |
| | 6.0 と 7.0（`MF:6.0`、`MF:7.0`、`MF:21`） | マニュアル ⁷、予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）：[reference](../../reference/README.md) を参照 |
| | 8.0（`MF:8.0`） | マニュアル ⁷、予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ [8.0](https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/) の言語リファレンス（日本語）：[reference](../../reference/README.md) を参照 |
| | 9.0（`MF:9.0`、`MF:22`） | マニュアル ⁷、予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）：[reference](../../reference/README.md) を参照 |
| | 10.0（`MF:10.0`、`MF:23`） | マニュアル ⁷、予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）、英語版の一部のページ（Qualification、Pointer Dereferencing、USAGE、OCCURS）、予約語（英語）：[reference](../../reference/README.md) を参照 |
| | 11.0（`MF:11.0`） | マニュアル ⁷、予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）、予約語（英語）：[reference](../../reference/README.md) を参照 |
| | 12.0（`MF:12.0`、`MF:24`。`MF`） | マニュアル ⁷、11.0 の予約語 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（英語）：[reference](../../reference/README.md) を参照。[Cumulative Changes 12.0](https://docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf) |
| ACUCOBOL-GT | 6 | マニュアルの一部 ³ | ◐ | ✘ | ✘ | – | ✘ |
| `ACU` | 8.1.3 | マニュアル ⁸、その 275 の[構文図](compatibility-notes.md#acucobol-diagrams) | ◐ | ✘ | ✘ | – | ◐ [リファレンスマニュアル](http://web.archive.org/web/2022/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf)、付録を除く |
| | 9.0 から 10.2 | リリースノート；8.1.3 と同じ（[注](compatibility-notes.md#acucobol-diagrams)） | ◐ | ✘ | ✘ | – | ◐ リリースノート。各版で加わったものは [dialect-versions.md](dialect-versions.md)。10.1.1 と 10.2.1 のものは見つからない |
| RM/COBOL、`RM` | 12 ⁹ | マニュアル ⁸ | ✔ | ✔ | ◐ ⁹ | – | ✔ [12](http://web.archive.org/web/20260927113603/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf) |
| **Fujitsu** | | | | | | | |
| NetCOBOL | 10.2（`FUJITSU:10.2`） | マニュアル ⁹ | ✔ | ✔ | ✔ | – | ✔ [言語解説書](https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf) |
| `FUJITSU`、`FUJITSU64` | 10.4、11.0、11.1、12（`FUJITSU:10.4` ...） | 予約語、リリースノート、11.0、11.1、12.2 の構文図 | ✔ | ◐ | ◐ | – | ✔ [11.0](https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf)、[11.1](https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf)、[12.2](https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf)；✘ 10.4 |
| | 13（`FUJITSU:13`） | ユーザーズガイド ⁹ | ◐ | ◐ | ◐ | – | ◐ [ユーザーズガイド](https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf) |
| NetCOBOL for .NET | | 個々の句 | ✘ | ✘ | ✘ | – | ✘ |
| **Hitachi** | | | | | | | |
| COBOL2002、`HITACHI`、`HITACHI64` | 記録なし ⁹ | マニュアル、拡張仕様編 04-70 の構文図 | ✔ | ✘ | ✔ | – | ◐ 拡張仕様のみ：[04-70](https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF)、[01-02 から 03-05](https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF) |
| **HP** | | | | | | | |
| NonStop COBOL | TNS/E | マニュアル | ✔ | ✔ | ✘ | ✘ | ✔ [マニュアル](https://support.hpe.com/hpesc/public/api/document/a00022741en_us) |
| `TANDEM` | TNS、TNS/X | なし | ◐ | ◐ | ✘ | ✘ | ✔ TNS/X：同じもの；✘ TNS |
| **オープンソース** | | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1、GnuCOBOL 2.0 | マニュアルの一部 | ◐ | ◐ | ◐ | ✘ | ◐ [1.1](https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf)、[初期の 2.0 の文法](https://gnucobol.sourceforge.io/guides/grammar.pdf) |
| `GC` | 3.2 | マニュアルとコンパイラ | ✔ | ✔ | ✔ | ✔ ¹⁰ | ✔ [マニュアル](https://gnucobol.sourceforge.io/)、3.2-dev のもの |
| | その他 | なし | ◐ | ◐ | ◐ | ✘ | ✘ |
| **規格** | | | | | | | |
| ISO COBOL | 1968、1974 | なし | ✘ | ✘ | – | – | ✘ |
| `ISO` | 1985（`ISO:1985`）¹¹ | NIST テストスイート、2014 年の草案 | ✔ | ◐ ¹² | ◐ ¹¹ | ◐ ¹³ | ✔ [FIPS 21-2 として](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) |
| | 2002（`ISO:2002`） | 2014 年の草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2001 年の草案](http://web.archive.org/web/2002/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf) |
| | 2014（`ISO:2014`） | 草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2009 年の草案](http://web.archive.org/web/20110721193009/http://www.cobolstandard.info/j4/files/std.zip) |
| | 2023（`ISO:2023`） | 公開されている変更点の一覧 | ◐ | ✘ | – | ✘ | ◐ [サンプル](https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf)、目次のみ |

`IBM` などは `--dialect` に指定する値です。

方言のバージョンとしてではなく、補強の根拠としてだけ使うマニュアル：IBM COBOL for Linux on x86 1.2 の Language Reference SC28-3117-01 と Programming Guide SC28-3118-01（[reference](../reference/README.md) にあります）。その用語集は桁をバイト位置としており（648 ページ）、UTF-8 のソースをコンパイルします（201、205 ページ）。これが UTF-8 のソースの桁をバイトで数える裏付けになります（[input.md](input.md#ソースのエンコーディング)）。`IBM` 方言ではありません。`IBM` 方言は Enterprise COBOL for z/OS です。

¹ 言語解説書と移行ガイドによるもので、各バージョンに更新（PTF）で追加されたものを含みます。更新で加わったものは、最初からあったものとみなします。

² 指令 `MFLEVEL`（11.0 からは `LANGLEVEL`）のレベルです（HRCDRHCDIR4E）。自分の予約語の表を持つ製品はそれぞれ一つのバージョンです（`MF:NE4.0`）。レベルはその最新の製品を表し（`MF:12` は `MF:NE5.1`）、製品のないレベルは最も近い製品を使います。一覧：[dialect-versions.md](dialect-versions.md)。詳細：[compatibility-notes.md](compatibility-notes.md#note-2)。

³ 残りは一般的な知識によるため、警告は本来あるべきものより少なくなります。

各方言の転記した構文図を、マニュアルの部ごとに、ページ、版、仕様、厳格モードが確かめることとともに一覧にしています：[syntax-diagrams.md](syntax-diagrams.md)。

Micro Focus では、文法はここにある言語リファレンスに従います。3.0 から 11.0 はすべての構文図を文法と突き合わせ、テスト `diagrams_of_micro_focus` が確かめる仕様に書き写しました。3.0 より前は「一部」のままです：言語リファレンスは一部しかなく、構文図もすべて画像で、まだ書き写していません。どの本があるか、何が足りないか、各構文図が何を変えたか：[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)。

IBM Enterprise COBOL for z/OS の言語解説書（4.2、5.2、6.1 から 6.4）の構文図も同じ方法で書き写し、テスト `diagrams_of_ibm` が照合します。書き写したもの：300 のうち 298（99.3%、2026-12-18）、九つの部すべてと付録。残る 2 は `no-rule` です。`NUMVAL` と `NUMVAL-F` の引数、assignment-name、ファイルの環境変数の内容は実行時ライブラリーと照合します。方法と、文法がそこから取り入れたものは [compatibility-notes.md](compatibility-notes.md#ibm-diagrams) を参照してください。

「COBOL2002 言語 拡張仕様編」04-70（3021-3-605-60）の形式も同じ方法で書き写し、テスト `diagrams_of_hitachi` が照合します。書き写したもの：348 のうち 348（100%、2026-12-18）、1 章から 25 章。この本は拡張仕様だけを載せています。標準の部分「COBOL2002 言語 標準仕様編」は CD-ROM でしか発行されず手に入らないので、その形式は数えません。方法と、文法がそこから取り入れたものは [compatibility-notes.md](compatibility-notes.md#hitachi-diagrams) を参照してください。

⁴ すべての版で ◐ です。厳格モードはレベルごとに分かれます。構文図のテストが測るのは、レベル 19 から 22（3.0 から 9.0）と、10.0 から 12.0 の最新のレベル `MF` です。10.0 だけが持つレベル 23 は別には測りません。各レベルは、仕様の版と変更一覧に従い、後の版や他の版の構文図だけが作る文を報告しなければなりません。3.0 から 12.0 のどのレベルも、まだすべては報告しません。テスト `diagrams_of_micro_focus` は各レベルが報告する数を出力し、固定します（`crates/cobaltite-parser/tests/diagrams.rs` の `MF_STRICT`、2026-12-22）。

| 版 | レベル | 厳格モード | 報告された検査 | 出典のある例外 | 欠落 |
| --- | --- | --- | --- | --- | --- |
| 3.0、4.0 | `MF:19` | ◐ | 296 / 542（54.6%） | 169 | 77 |
| 5.0 | `MF:20` | ◐ | 216 / 389（55.5%） | 100 | 73 |
| 6.0、7.0 | `MF:21` | ◐ | 165 / 350（47.1%） | 140 | 45 |
| 8.0、9.0 | `MF:22` | ◐ | 107 / 296（36.1%） | 152 | 37 |
| 10.0、11.0、12.0 | `MF` | ◐ | 26 / 106（24.5%） | 71 | 9 |

- 検査とは、他のレベルの版は作れてこのレベルの版は作れない文です。一つの文はレベルごとに一度だけ数えます。
- 2026-12-22（T0102）から、各レベルの検査には Enterprise Developer 2.1 から 2.3 の図だけが作る 3 つの文が入ります（仕様 `@2.1-…`、`@2.2U2`、`@2.3`）。すべて出典のある例外で、INHERITS の後の複数の型指定子、FOR interface-name、NUMERIC SIGN IS TRAILING SEPARATE です。2.x の仕様は、2.1 の本文が同じ項目を指す場合は 3.0 の被演算子名を使い（HRLHLHPDF60B と 60C）、RM/COBOL バージョン 2.0 の章の波括弧を 3.0 と同じく読みます（句は identifier-1 の後に続く）。そのため、名前や描き方だけで異なる検査はありません。
- 出典のある例外は、レベルが意図して報告しない文で、その `known:` 行にページを記しています。
  - `flagged (sourced)`：そのレベルの別のページ、規則、例、変更一覧に、図にない構文があります（同じ版のマネージ COBOL リファレンス、Cumulative Changes 12.0、`CALL` の一般規則 HRLHLHPDF804）。
  - `flagged (elsewhere)`：分析が報告します（`::` による修飾、ポインターの逆参照）。または、報告される文を書かずにはプログラムに書けません（cd-name。通信節は拒否されます）。
- 欠落（未解決の項目は [todo.md](../todo.md)）は、レベルが受け付けるのに、その版のどのページにもない構文です。
  - 12.0 または 9.0 の JVM COBOL リファレンスだけが描くマネージ構文（`PERFORM … UNTIL EXIT`、`PERFORM USING`）を、それより前のレベルで。
  - 7.0 の `INSPECT … BEFORE x OR y` を、レベル 19 と 20 で。
  - 3.0 と 4.0 だけが（ANS85 の枠の中に）描く `TO` なしの `ADD` を、レベル 20 以降で。
  - `OBJECT` の `IMPLEMENTS` のピリオドなし（12.0）と、`XML GENERATE` の suppress 指定の `CONTENT`（IBM）を、それより前のレベルで。
  - 5.0 が描く構文を、レベル 19 で：`COMPUTE … EQUALS`、`NAMED` なしの `EXHIBIT`、`EVALUATE` の真理値の選択主体、`ENTRY` の呼び名、`OF` なしの `GOBACK GIVING ADDRESS`、`XML GENERATE` の `WHEN` なしの `SUPPRESS` identifier-8。またファイル記述の `STATIC` と `VOLATILE`。
- 数えないもの：`FLAG` の検査（レベルではなく `FLAG` の方言のもの）、部分的な版のレベル 16 から 18。
- 3.0 より前は言語リファレンスが一部しかなく、構文図もすべて画像なので、レベルは予約語、変更一覧、文法の一部の印に従います。
- 欠落のないレベルで厳格モードは ✔ です。数が変わるとテストが失敗するので、この表もそれに合わせて変わります。詳細：[compatibility-notes.md](compatibility-notes.md#note-4)。

⁵ 各バージョンは自分の製品の予約語の表を使い（`words/mf`）、`MF"n"` はそのレベルまでの語を選びます（HRCDRHCDIR4E）。レベル 1 から 9 は HP MPE/iX 5.0 版 COBOL for UNIX の言語リファレンスの付録 D の表を使います。この表は各語のレベルを示しています。3.2 はこの表に、そのリリースノート（`changes.1`）が加え、外す語を反映して使います。10.0 から 12.0 はその言語リファレンスの英語の表を使います。amc の 10.0 と 11.0 の表は 8.0 のものだからです。◐：調べたどのマニュアルとアーカイブにも自分の表が見つからないため、レベル 13 から 15 は Net Express 5.0 の表に、ガイド「Upgrading to Visual COBOL」が 14 と 15 で追加されたとする語を加えて使います。詳細：[compatibility-notes.md](compatibility-notes.md#note-5)。

⁶ `THREAD-POINTER` はアドレスと同じ長さです。`FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER` を持つ項目は、大きさを示すマニュアルがないため拒否します。◐：レベル 1 から 9 と 13 から 15 には自分の言語リファレンスがないため、最も近いバージョンのレイアウトを使います。3.2 の言語リファレンスはレイアウトについてまだ照合していません。詳細：[compatibility-notes.md](compatibility-notes.md#note-6)。

⁷ 3.0 から 11.0 の言語リファレンスの構文図はすべて文法と照合済みです（2026-12-17、[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)を参照）。ただし手に入らない 10 枚を除きます（Enterprise Developer 5.0 の 6 枚、Visual COBOL 8.0 の 1 枚、画像でない 3 枚）。

9.0 から 12.0 は完全です。そのレベルは、出典のある例外を除き、構文図から作る文をすべて受け付けます。3.0 から 8.0 にはまだ欠け（自分の構文図から作る文のうちそのレベルが受け付けないもの）か、欠けている図があります。テスト `diagrams_of_micro_focus` が各バージョンのカバー率を出力し、固定しています（`crates/cobaltite-parser/tests/diagrams.rs` の `MF_COVERAGE`、2026-12-22）。

| バージョン | レベル | 構文 | 欠けのない構文図 | 受け付ける文 | 出典のある例外 | 欠け | 欠けている画像 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.0 | `MF:19` | ◐ | 584 / 586 | 4479 / 4578 (97.8%) | 84 | 15 | 1 |
| 4.0 | `MF:19` | ◐ | 507 / 509 | 4061 / 4132 (98.3%) | 56 | 15 | 3 |
| 5.0 | `MF:20` | ◐ | 600 / 601 | 4573 / 4658 (98.2%) | 83 | 2 | 6 |
| 6.0 | `MF:21` | ◐ | 613 / 614 | 4671 / 4755 (98.2%) | 82 | 2 | 0 |
| 7.0 | `MF:21` | ◐ | 617 / 618 | 4711 / 4795 (98.2%) | 82 | 2 | 0 |
| 8.0 | `MF:22` | ◐ | 625 / 625 | 4815 / 4897 (98.3%) | 82 | 0 | 1 |
| 9.0 | `MF:22` | ✔ | 631 / 631 | 4827 / 4908 (98.3%) | 81 | 0 | 0 |
| 10.0 | `MF` | ✔ | 629 / 629 | 4830 / 4912 (98.3%) | 82 | 0 | 0 |
| 11.0 | `MF` | ✔ | 687 / 687 | 5593 / 5682 (98.4%) | 89 | 0 | 0 |
| 12.0 | `MF` | ✔ | 647 / 647 | 4950 / 5032 (98.4%) | 82 | 0 | 0 |

- 出典のある例外は、レベルがわざと受け付けない文で、その `known:` 行に理由を述べるページを添えています。
  - ページが指令（`OSVS`、`DOSVS`、`VSC2`、`PREPROCESS(BASIS)`、`LIBRARIAN` または `PANVALET`）があるときだけ持つとする構文：テストは `$SET OSVS` の後でレベルが受け付けることを確かめます。
  - ほかのページが正している図の誤り、または図だけが作り規則が禁じる文（文を同じ行に書いた `INSERT`、BASIS 機構にない自由形式の `BASIS`、`DELETE`、`INSERT`、8 桁目のない自由形式の `++INCLUDE` など）。
- 欠け（[todo.md](todo.md) で未解決）：
  - 3.0 と 4.0、15 文：マネージ COBOL のリファレンスが描く `DELIMITED` のない `STRING` と、リテラルを `FROM` に書く `REWRITE`（GUID-F9CE37EA、GUID-7FC564F6）。厳格モードはレベルで決まり、マネージコードとネイティブを区別できません。
  - 5.0 から 7.0、2 文：データ部の見出しも節の見出しもない作業場所節の記述項（GUID-CDE1F36E）。
- 数えないもの：そのページの規則が拒否する文（`known: … | refused`）と、実行時に与える文字列（`check:`）。「欠けている画像」には、一覧のうち画像でない行（ボタン、`about:blank`、スクリプト）を含めません。
- 欠けがなく画像の欠けもないバージョンは「構文」が ✔ です。数が変わるとテストが失敗するので、この表も合わせて変わります。

⁸ マニュアルに記載のないものは、ないものとして扱います。ACUCOBOL-GT のマニュアルは関数と予約語が別の冊子にあり、それが手元にないため、これらについての警告はありません。ACUCOBOL-GT のウィンドウとコントロールは一部しか理解しません。

⁹ マニュアルは次のとおりです。

- RM/COBOL：Language Reference Manual 第 2 版、および Micro Focus の Syntax Summary。
- Fujitsu：NetCOBOL V10.2 の COBOL文法書（B1WD-1361-03Z0）と V13 のユーザーズガイド（B1WD-3698）。
- Hitachi：言語 拡張仕様編（3021-3-605-60）と使用の手引。

RM/COBOL のレイアウトは User's Guide 第 2 版の付録 C によります（規則 `RM`）。

- `COMP` は 1 バイトに 1 桁で、符号は別の 1 バイト。
- `COMP-1` は 2 バイト。
- `COMP-6` は 1 バイトに 2 桁で符号なし。
- `SYNCHRONIZED` のある項目は拒否します。どの用途の項目も偶数長に埋めますが（Language Reference Manual、pp. 139–140）、規則ではそれを表せないためです。

RM/COBOL の特殊レジスタはあります（pp. 14–21）。

- 表の `COUNT`、`COUNT-MAX`、`COUNT-MIN`。
- ピクチャによる `HIGHEST-VALUE` と `LOWEST-VALUE`、バイトによる `MAX-VALUE` と `MIN-VALUE`。
- `INITIAL-VALUE`。`VALUE` のない集団項目と数字編集項目の `INITIAL-VALUE` は拒否します：マニュアルがそれが何かを述べていないためです。
- `PROCEDURE-NAME`、`PROGRAM-ID`。
- `WHEN-COMPILED`（「hh.mm.ssMmm dd, yyyy」、User's Guide p. 334 の既定の形式。`VALUE` 句の中のものは除きます）。
- `ADDRESS` と `LENGTH` の後の `OF` に加えて `IN`。

RM/COBOL の `LIKE` 条件もあります（pp. 209–217）。

- パターンは定数か英数字項目で、項目の後ろの空白はパターンに含めません（User's Guide、p. 355）。
- ポインタの中のパターン（`C$CompilePattern` だけが作ります）と `START ... WHILE` の `LIKE` はサポートしません。
- 文字は Unicode のコード・ポイント 00h から FFh です。
- 結果がマニュアルの述べていないことに依存する場合、実行はエラーで終了します：`CASE-INSENSITIVE` が 80h から FFh の英字を他方の大文字・小文字とみなすかどうか、および A7h、AAh、ADh、B6h、BAh のカテゴリがどの版の Unicode によるか（Unicode 4.0 と 6.1 で変わりました）です。

`SYMBOLIC CHARACTERS` の記号文字（pp. 26、73）は、すべての方言で表意定数です。`ALL` の後でも同じです。バイトの順序、または `IN` の後のアルファベットで、1 から数えたその位置の文字です。

¹⁰ 既定の構成、64 ビットでのものです。`-std=ibm`、`-std=mf` などでは 2 進項目を別の大きさで格納するため、これらは対象外です。

¹¹ この規格に従ってプログラムを実行できます。規格はレイアウトをコンパイラに任せているので、レイアウトは GnuCOBOL のものになり、`cobaltite layout` はそれに依存する箇所に `!` の印を付けます。規則と、それぞれがどのようにわかったかは [ISO1985.toml](../../crates/cobaltite-rules/rules/ISO1985.toml) にあります。

¹² GnuCOBOL と IBM のマニュアルが一致するもの。

¹³ GnuCOBOL 3.2 とそのオプション `-std=cobol85`、`-std=cobol2002`、`-std=cobol2014` で、そのテストスイートのプログラムについて比較しました。違いの大部分は、規格にはないが厳格モードが報告しない構文です。

### プリコンパイラ

プリコンパイラ、コンパイラ、方言とデータベースの関係は [precompilers.md](precompilers.md) の図にあります。

Oracle の Pro\*COBOL は `--sql oracle`（`sql = "oracle"`）で扱います。`--sql oracle:8.0.5`（`sql = "oracle:8.0.5"` または `pro-cobol = "8.0.5"`）で厳格モードのバージョンを選べます（注 ¹⁵）。選ばなければ全バージョンの SQL を受け付けるので、各行はそのバージョンのプログラムがどこまで理解されるかを示します。列は上の表と同じで、さらに **実行**：`--input` が[記述](input.md#sql)の答えで SQL をどこまで実行するかを示します。

| プリコンパイラ | バージョン | 構文の根拠 | 厳格モード | 予約語 | 実行 | 参考資料 |
| --- | --- | --- | --- | --- | --- | --- |
| Pro\*COBOL | 1.8（Precompilers 1.8） | マニュアル（一部）¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ Supplement と Programmer's Guide、HTML（[参考資料](../../reference/README.md)） |
| | 8.0.5、8.1.5、8.1.6、8.1.7 ¹⁸ | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md) |
| | 9.0、9.2 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md) |
| | 10.1、10.2 | マニュアル ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md)、日本語版も |
| | 11.1、11.2 ¹⁸ | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md)。日本語版は 11.2 と、11.1 の 8 章 |
| | 12.1、12.2 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md)、日本語版とリリース・ノートも |
| | 18、19 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md)、日本語版とリリース・ノートも |
| | 20、21 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md)。20 は日本語版も、21 はリリース・ノートも |
| | 23 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md)、リリース・ノートも |
| | 26 | 10.2 のマニュアル。一部はこの版とその構文図 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../reference/README.md)、日本語版も |
| Micro Focus の COBSQL（`PREPROCESS(cobsql)`） | Visual COBOL と Enterprise Developer 3.0 から 12.0 | Pro\*COBOL と同じ | Pro\*COBOL と同じ | Pro\*COBOL と同じ | ◐ END-C と ENDP の間のオプションで Pro\*COBOL として実行 (qfm1742952511753)。拒否：USAGE COMP、COMP-4、BINARY の項目 (fcx1742952535182, wsr1742952511382)、NOMAKESYN と KEEPCOMP (vue1742952535100)、SQLCA、ORACA、SQLDA のバイト、[COBSQL](#cobsql-of-micro-focus) に挙げたもの | ✔ Visual COBOL 12.0 のページ（[reference](../reference/README.md)） |

¹⁴ 構文と実行する内容は 10.2 の Programmer's Guide に従い、文書が引くページ（G）はこの本のものです。それが不明確か何も述べていないところでは、ほかの版を読み、[input.md](input.md) がその箇所ごとにどれを読んだかを記しています：たとえば疑似型、`WHENEVER ... DO CALL`、26 の構文図に従う `COMMIT ... RELEASE` です。Precompilers 1.8 はそうした箇所でだけ読みました。

¹⁵ `--strict` のとき、`--sql oracle:V`（`cobaltite.toml` では `sql = "oracle:V"` または `pro-cobol = "V"`）はバージョン V より後に加わったものを、根拠のページとともに報告します（パーサーのテスト `versions_of_pro_cobol`）。`--sql oracle` だけなら 26 です。報告するもの：

- 各版のガイドの埋込み SQL 文の付録と新機能の一覧が挙げる文、句、疑似型。
- `DECLARE CURSOR` の `WITH HOLD`（8.0.5）。
- SQL99 の結合（11.1）。
- SQL Language Reference 11.1 の付録「Oracle and Standard SQL」の SQL99 の形（それぞれを最初に持つリリースの SQL Reference による）、すべてのバージョンでの `SUBSTRING`、`POSITION` と表の別名の前の `AS`（[input.md](input.md#procobol-の-sql-における-sql99)。テスト `forms_of_sql99_of_pro_cobol`）。
- 同じ文の中の Oracle 独自の SQL、`SAMPLE`（8.1.5）から `QUALIFY`（26）まで、および `REGEXP_LIKE`（10.1）、`LISTAGG`（11.2）、`CONTAINERS`（12.1）、独自の句を持つ JSON の関数と `JSON_EQUAL`（12.1、12.2、18、19、20）、`SHARDS`（18）、分析ビュー（12.2、18）、`BOOLEAN`、`VECTOR_EMBEDDING`、ベクトルの距離演算子（23）（それぞれを最初に持つリリースの SQL Reference による。[input.md](input.md#procobol-における-oracle-独自の-sql)。テスト `oracle_sql_of_pro_cobol`）。
- `JSON_VALUE`、`JSON_QUERY`、`JSON_EXISTS` の各句（それぞれを最初に持つリリースの SQL Language Reference による。12.1 から 23 まで。PL/SQL のブロックでは 12.2 から）。
- PL/SQL のブロックでは、各リリースの PL/SQL で入ったもの、8.0（ネストした表、`VARRAY`、LOB 型）から 23（`CASE` の値のリスト、`VECTOR`）まで。また、どのバージョンでも無名ブロックに書けないもの、`PIPELINED` や `PRAGMA SERIALLY_REUSABLE` など（[compatibility-notes.md](compatibility-notes.md#blocks-of-plsql-by-version)）。
- SQL Language Reference 26 の第 7 章で独自の句を持つほかの関数。たとえば `EXTRACT`（9.0）、XML の関数（9.2 から 11.1）、データ マイニング関数（10.2 から 12.2）、`IGNORE NULLS` と `RESPECT NULLS`（10.1、11.2）、`ON CONVERSION ERROR`（12.2）、`GRAPHQL`（26）。規則は同じです（同じテスト）。
- `VAR` の `BOOLEAN`（23）、`REQUEST BEGIN` と `REQUEST END`（23.6）。
- `DECLARE TABLE` の列の Oracle の組込みデータ型（それぞれを最初に持つリリースの SQL Reference による。`MLSLABEL` は 8.0.5 まで）。
- 12.2 より前は 30 バイト、12.2 からは 128 バイトを超えるデータベース・オブジェクトの名前。文法が文字列とする箇所（SELECT のリストなど）で二重引用符に囲まれた名前も同じです（10.2 のガイドの「Delimiters」、2-10。`WHENEVER ... DO CALL` のサブプログラムは除く、8-13。テスト `names_in_quotation_marks_of_pro_cobol`）。

また：

- `--sql oracle` がなければ、方言にかかわらず疑似型を報告します。
- 11.1 からは、COMMON_PARSER=YES（既定は NO。11.1 のガイド 2-8、14-13）がなければ結合と SQL99 で加わった形を報告します。このオプションは `precompiler-options` と `--precompiler-option` で与えます。
- 11.1 より前の COMMON_PARSER と、EXEC ORACLE OPTION の中の COMMON_PARSER（そこには書けない）は拒否します（テスト `options_of_pro_cobol_in_strict_mode`）。
- ✔：この注で残っている作業はありません。決定により報告しないのは、名前や利用者の関数と区別できない書き方です。プリコンパイラが受け付け、データベースが判断します（[input.md](input.md#procobol-における-oracle-独自の-sql)）：
  - 括弧の中が式だけの関数の呼出し。利用者の関数であることもあります。
  - 10.1 より前の `CONNECT_BY_ISCYCLE` と `CONNECT_BY_ISLEAF`、23 より前の値としての `TRUE`、`FALSE`。名前でありえます。
  - 別名か位置による `GROUP BY`（23）。構文（名前か定数）は前のリリースと同じです。
  - SQL マクロの呼出し。ほかの関数の呼出しと同じです。その宣言、つまりプログラムが埋め込む `CREATE FUNCTION` の `SQL_MACRO` は報告します（19。`SCALAR` か `TABLE` を伴うものは 21）。
- ほかの SQL/JSON 関数と条件（`JSON_TABLE`、`IS JSON` など）は、各句とともに、それが初めて現れるリリースによって報告します。PL/SQL のブロックでは、そのバージョンの PL/SQL Language Reference が式の中で禁じるものも報告します（12.2 の 2-46 から 21 の 3-46。[compatibility-notes.md](compatibility-notes.md#the-other-sqljson-functions)）。
- 文法が知らない SQL は、ほかのプリコンパイラと同じく飛ばして報告します。

各バージョンで加わったもの：[compatibility-notes.md](compatibility-notes.md#note-18)。

¹⁶ すべてのバージョンを確認しました（[input.md](input.md#名前としての-procobol-のキーワード)）：

- Pro\*COBOL のキーワード（付録 B か C）は名前として使っても拒否しません。それを禁じる 8.1.5 から 26 のガイド自身が、その名前のホスト変数を持っているからです。
- 同じリリースの PL/SQL の予約語は、SQL が二重引用符なしでデータベース・オブジェクトの名前にしたとき `--strict` で報告します。Pro\*COBOL がそこで拒否するからです。式の中の列も同じですが、SYSDATE のような予約語の擬似列は除きます（SQLCHECK、10.2 のガイド 14-28。パーサーのテスト `reserved_words_of_pro_cobol`）。
- `precompiler-options`、`--precompiler-option`、EXEC ORACLE OPTION（そこから）の SQLCHECK に従います：1.8 と 8.0.5 の SQLCHECK=NONE のときはそれらを報告せず、8.1.5 からは NONE がないので拒否します（8.0.5 のガイド 7-35、10.2 の 14-28）。
- SQLCHECK=SYNTAX（既定）では PL/SQL ブロックを報告します。"PL/SQL blocks are not allowed" だからです。SEMANTICS では SELECT、INSERT、UPDATE、DELETE、カーソルの問合せの表と列を DECLARE TABLE と照合し、USERID がなければ宣言されていない表を報告します（14.7.54、GUID-314BF652。D.3.1.2、GUID-5667B44F。[input.md](input.md#procobol-の-sqlcheck)、テスト `sqlcheck_semantics_of_pro_cobol`）。
- PL/SQL 9.0.1 の一覧は TYPE の後で切れており、その後は 8.1.6 と 9.2 の語を使います（テスト `options_of_pro_cobol_in_strict_mode`）。

¹⁷ どのバージョンも同じです。

- 問合せ、カーソル、ホスト表、動的 SQL、トランザクション、LOB、実行時コンテキスト、SQLCA と ORACA、[オプション](input.md#procobol-のオプション)を、記述の答えで実行します。
- ガイド第 14 章の各オプションにはそれぞれの決定があります。リスト、生成されるコード、プリコンパイル時の検査、速度だけに関わるものは何もしません。AUTO_CONNECT、CHARSET_PICX、CHARSET_PICN、DATE_FORMAT、DB2_ARRAY、HOST、MAX_ROW_INSERT、NLS_LOCAL、PICN_ENDIAN は既定値だけを受け付けます。INCLUDE は `EXEC SQL INCLUDE` のフォルダーを与えます（[INCLUDE](input.md#procobol-include-option)）。ほかの値と INAME、CONFIG は理由とページを付けて拒否し、オプションでない名前とあいまいな省略形も同じで、あいまいでない省略形はそれが表すオプションで、YES か NO をとるオプションは TRUE、FALSE、1、0 も受け付けます（26、14.3、14.7、14.8；[表](input.md#procobol-のオプション)）。何もしないオプションはそのページの値だけを受け付けます（19c、14.7、テスト `values_of_the_options_which_do_nothing`）。
- または Oracle Database で実行します。データベースでは CONNECT、1 行ずつ取り出す問合せとカーソル、DML、COMMIT と ROLLBACK、PL/SQL ブロックとそのカーソル変数、方法 1 から 4 の動的 SQL、ANSI 動的 SQL の記述子を、インタプリタでもコンパイルしたプログラムでも実行します（[Pro\*COBOL のデータベース](input.md#procobol-のデータベース)）。
- データベースがあるとき、各セッションの言語と地域は記述ファイルの NLS_LANG のもの、それがなければインスタンスのものになり、プロセスの環境や JVM のものにはなりません（GUID-86A29834、GUID-1344B558）。SQLERRMC、SQLERRML と `CALL "SQLGLM"` は NLS_LANG の文字セットのバイトで数えます（19、8.3.4.4、8-11）。Cobaltite は OCI と同じくその文字セットで接続し、ホスト変数のバイトをそのまま送り、そのまま受け取ります。同じ文字セットのデータベースはそれをそのまま保存します（GUID-372A5104）。PL/SQL インタプリタを使うときは、そこで変わってしまうバイトは拒否します。第 2 バイトのない JA16SJIS の第 1 バイト（PL/SQL インタプリタと応答は文字として受け取ります）は、Oracle が OCI 経由で変換するとおりに扱い、55 個すべての第 1 バイトについて測りました：後に続けられないバイトとあわせて 1 つの U+FFFD、テキストの末尾では落とします。単独のものは拒否し、PICX=VARCHAR2 の `PIC X` の末尾の空白の前のものは、Pro\*COBOL と同じくバイトから空白を先に取り除くので末尾になります（PICX=VARCHAR2、14-25、T0342）（T0335、[input.md](input.md#文字セット)）。Java も同じですが、文字として送るため、ほかの文字セットのデータベースでも、Oracle が NULL にする単独のものを拒否します（T0337）。AL32UTF8 のデータベースでは、Java は `run` と同じくバイトを oracle.sql.CHAR で送り（T0292、文字でないバイトも、T0323）、`getBytes` で受け取ります（T0314、[根拠](evidence.md#jdbc-bytes)）。ただし PL/SQL ブロックのホスト変数とホスト表では変わってしまう場合に拒否します（[データベースと同じ文字セット](input.md#データベースと同じ文字セット)）。JA16SJIS のデータベースでは JDBC ドライバがバイトを変換するので、Java はそこでは文字として送り、文字から戻らないバイトを拒否します。問い合わせの CHAR と VARCHAR2 の列は格納されたバイトとしてサーバーから受け取り（UTL_RAW.CAST_TO_RAW、GUID-E837A246、T0337）、RETURNING のテキストとブロックがホスト変数やホスト表に返す値もそのバイトとして受け取り（DUMP、UTL_RAW.CAST_TO_RAW、T0353、T0358）、メッセージと列名の複数のコードを持つ文字を拒否します。CLOB と各国語データは Oracle の一つのコードで戻り、`run` と同じです（T0293、T0323、tests/oracle-sjis）。LONG の列とカーソル変数は Java でも DBMS_SQL でそのバイトとして受け取ります（TO_CURSOR_NUMBER、COLUMN_VALUE、T0357、LONG は 32767 バイトまで）。Java で拒否：32767 バイトを超える LONG、スクロール可能なカーソルの LONG や CHAR、VARCHAR2、LONG、NUMBER 以外の型の列と並ぶ LONG、そのような列と並ぶカーソル変数の CHAR データ、ブロックが返すホスト表、テキストを持つ CALL。JDBC ドライバは文字としてしか返さず、サーバーが末尾の JA16SJIS の第 1 バイトを落とすためです（GUID-B53EF51C、T0328、T0353、[根拠](evidence.md#ja16sjis-round-trip)）。そのようなデータベースでは、ソースのエンコーディングで複数のコードを持つ文字（≒ は Shift_JIS の X'81E0' と X'8790'）を文に含むと拒否します。Pro\*COBOL はソースのバイトを送るためです。Java も同じです。
- PICX が `PIC X` のホスト変数の送り方を決めます。既定の CHARF は末尾の空白ごと送り、データベースへはデータ項目と同じ大きさの CHAR として送り、Oracle は CHAR とは空白を補って比較します。VARCHAR2 は空白を取り除いて VARCHAR2 として送ります（Pro\*COBOL Programmer's Guide 10.2、4-23、14-25、T0352）。ホスト表の要素も同じです。ANSI 記述子の TYPE と SQLDA の BNDDVTYP はその値の送り方を決めます（VARCHAR2（1）は空白を取り除き、LONG（8）と CHARF（96）は残し、CHARF は CHAR として送られます）。Java も同じです（setFixedCHAR。バイトをそのまま送るところでは文の中で `CHAR(n BYTE)` にキャストし、2000 バイトを超えるものと JA16SJIS の第 1 バイトだけで終わるものは拒否します）。まだそうなっていないもの：PL/SQL ブロックではスカラーが空白ごと、ただし VARCHAR2 として送られます（todo.md）。CONNECT のユーザー名とパスワードは空白なしで使います。
- `PIC N` のホスト変数は NVARCHAR2 としてデータベースに送ります。デフォルトの CHARSET_PICN=NCHAR_CHARSET がサーバーの各国語文字セットに従って変換するためです（26、14.8.5、12.2、4.9.6.2、4-34）。その文字はどれもデータベースに届き、NLS_LANG の文字セットにない文字も届きます。インタプリタ、コンパイルしたプログラム、PL/SQL インタプリタ、Java で同じです。拒否するもの：PL/SQL ブロックの中の `PIC N` のホスト表。データベースが `PIC N` に入れる値も各国語文字セットで来ます。SELECT INTO、FETCH（カーソル変数ではその最初の FETCH で、10.2、6-25）、RETURNING が列を各国語文字として定義するため（14.8.5）、NLS_LANG の置換文字になる文字はありません。拒否するもの：`PIC N` への LONG、LONG RAW または CLOB、別の FETCH が `PIC N` に入れる列の `PIC X`、ANSI 記述子または SQLDA への FETCH、カーソル変数の後の FETCH で最初の FETCH と違う入れ方をする列、NLS_LANG がデータベースの文字を欠くときの GET DESCRIPTOR による ANSI 記述子の CHAR データから `PIC N` への受け取り（[文字セット](input.md#文字セット)、T0282、T0324、T0332）。カーソル変数の DATE、RAW、BINARY_FLOAT、BINARY_DOUBLE は、`PIC N` にも `PIC X` にも Java で同じテキストになります。JDBC ドライバはその列を定義し直しませんが、同じ変換をします（[java.md](java.md)、T0344）。
- `CALL "SQLROWIDGET"` は既定の実行時コンテキストでも使えます。null アドレス（方言が認める場合の `NULL`（GnuCOBOL など）か `OMITTED`）か `BY VALUE` の 0 です（G 10.2、4-27）。インタープリタとコンパイル済みプログラムで動き、Java はまだ対応していません（[input.md](input.md#sqlrowidget)）。
- 文のテキストは、NLS_LANG の文字セットでのバイトのままデータベースへ送ります。X'8790' は X'81E0' にならずそのまま送ります（4-33、GUID-372A5104）。動的 SQL はホスト変数のバイト、静的 SQL はソースのバイトです。文字でないバイトは拒否します。1 つのテキストで 1 つの文字が 2 つのコードを持つものは、それを区別する NLS_LANG と同じ文字セットのデータベースでだけ拒否します。データベースが別の文字セットなら、各コードをその文字に変換するので Java も同じです。NLS_LANG と同じ文字セットのデータベースでは、JDBC は文のテキストを String でしか受け取らないので、Java はそのようなコードを持つテキストを拒否します（[データベースと同じ文字セット](input.md#データベースと同じ文字セット)）。
- 静的な文のテキストはソースのエンコーディングから変換しません。ASCII 以外の文字があるときは、NLS_LANG のバイトがソースのバイトと同じ場合だけ実行します（Shift_JIS なら JA16SJIS(TILDE)、EUC-JP なら JA16EUC(TILDE)）。UTF8 と AL32UTF8 ではソースによらず拒否し（GUID-E8EED541）、ほかの文字セットでも拒否し（GUID-50BE1BB8、どうなるかを述べたページがない）、NLS_LANG がないときも拒否します。インタープリター、コンパイル後のプログラム、Java で同じです（[input.md](input.md#データベースと同じ文字セット)、T0301）。
- ソースと `EXEC SQL INCLUDE` のメンバーの各行（COPY の登録集は除く、GUID-0499C071）は Pro\*COBOL の FORMAT と IRECLEN のとおりに読みます。FORMAT=ANSI（既定値）なら FIXED 形式だけ、FORMAT=VARIABLE（11.1 から）なら VARIABLE 形式で、IRECLEN 桁より後にテキストは置けません。そうでないプログラムは実行しません。桁と IRECLEN は `--encoding` のバイトで数えます（根拠は間接的で、ユーザーが 2026-12-22 に決定。EUC の半角カタカナは 2 桁、テスト `pro_cobol_columns_of_euc_and_shift_jis`）。UTF-8 のソースは 11.1 からコメントも含めて ASCII だけです（GUID-E8EED541）。ブロック内で 6/7、7/8、72/73 をまたぐ文字とタブは拒否しますが、コメント行の 7 桁目より後、11/12 をまたぐ文字（PCB-00403）、SQL のコメントの中で 72/73 をまたぐ文字は除きます（GUID-EA15DD4C；[ブロック内の領域の境目](input.md#procobol-block-area-ends)）。FORMAT=TERMINAL と COMP5 は拒否します（[COMP5 と FORMAT](input.md#comp5-と-format)；テスト `pro_cobol_format_and_ireclen`、`pro_cobol_line_rules_in_include_members` と `input_line_problems_by_counting`）。
- COPY の登録集にある `EXEC SQL` のブロックは、メンバーの中の登録集でも拒否します。そこで宣言され SQL 文が使うホスト変数も拒否します。Pro\*COBOL は登録集を読まないからです。生成される `item IN group` がコンパイラにとってその記述項を一意に指す場合、そこにある項目はホスト変数名をあいまいにせず、そうでなければ拒否します（README のバグ 634854；HRLHLHCLANU045F001）（GUID-0499C071；8.1.6、2-14；8.0.5、2-12；[input.md](input.md#procobol-exec-sql-in-copy)、テスト `pro_cobol_exec_sql_in_a_copybook_of_copy`、`pro_cobol_host_variables_in_a_copybook_of_copy`）。
- ◐：PL/SQL のブロックはデータベースか答えで実行し、`plsql = "interpreter"` なら Oracle 19、21、23、26 の [PL/SQL インタープリター](input.md#plsql-インタープリター)が実行します。インタープリターが実装しているのは、まだ言語の一部です。ブロック内の SQL 文はデータベースに渡すか、記述の答えを受け取ります。一部の文は[拒否します](input.md#拒否する-procobol-の文)。

詳細：[compatibility-notes.md](compatibility-notes.md#note-17)。

¹⁸ バージョンによって異なります。8.0.5 には LOB、実行時コンテキスト、ANSI 動的 SQL がなく、8.1.5 はマルチスレッドをサポートしません（8.1.6 で `ENABLE THREADS` が加わりました）。11.1 からは `COMMON_PARSER=YES` が `INTO` のコロンのないホスト変数を拒否します。FORMAT=VARIABLE は 11.1 で加わり、それより前では拒否します（Programmer's Guide 11.1、14-17）。後のリリースのオプションは拒否します。PREFETCH は 8.1 より前（9.2、xli）、CHARSET_PICX と CHARSET_PICN は 10.2 より前、DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE、STMT_CACHE は 11.1 より前、CWH_SQL99 は 11.2 より前、PLAN_ のオプションと MEMFORPREFETCH は 12.1 より前です（テスト `options_by_release`）。11.2 以降は、CWH_SQL99=NO でない限り ROLLBACK が WITH HOLD のカーソルも閉じ、11.2 より前は開いたままです（11.2、What's New xxvii；26、E.14；テスト `cwh_sql99_rollback_closes_held_cursor`、`pro_cobol_release_of_the_command_line`）。詳細：[compatibility-notes.md](compatibility-notes.md#note-18)。

Micro Focus のプリコンパイラ OpenESQL は `sql = "openesql"`（`--sql openesql`）で選びます。`--sql` が何であっても、その SQL を解析します。

| プリコンパイラ | バージョン | 構文の根拠 | 厳格モード | 予約語 | 実行 | 参考資料 |
| --- | --- | --- | --- | --- | --- | --- |
| OpenESQL（Micro Focus） | Visual COBOL 11.0。構文図は Visual COBOL 3.0〜12.0 と Enterprise Developer 2.1〜12.0 | マニュアル ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ `sql = "openesql"` か指令 `SQL` で | ✔ 埋め込み SQL 文、日本語 HTML（[参考資料](../../reference/README.md)） |

¹⁹ 埋め込み SQL 文（HRDBRHESQLOE01）の各文を、各ページの書き方と例のとおりに解析します（テスト `openesql`）。`--strict` があればすべてのバージョンの構文図（87 個の仕様）と照合し、そのキーワードを SQL の中の名前として予約します（テスト `diagrams_of_open_esql`）。`VAR` や `ARRAYLEN` のようなほかのプリコンパイラの文は報告します（テスト `other_precompilers_in_open_esql`）。`sql = "openesql"` か指令 `SQL` があれば、これらの文を記述の答えで実行します。ページが述べていないものは拒否します。詳細：[compatibility-notes.md](compatibility-notes.md#note-19)。

<a id="cobsql-of-micro-focus"></a>

#### Micro Focus の COBSQL

`PREPROCESS(cobsql)`（短縮形 `P(cobsql)`）は読み取り、そのオプションも検査しますが、これを持つプログラムは、下に拒否として挙げたものを除き、Pro\*COBOL のプログラムとして実行します。これがあると Micro Focus のコンパイラはコンパイル中に Pro\*COBOL を自分で動かすので、Oracle のプログラムはプリコンパイラを `$SET` 行に書いておけます。そのようなプログラムを `sql = "oracle"` として実行するのに要ることの多くはマニュアルに書かれていますが、書かれていない点もあります。残りは [todo.md](../todo.md)、探した記録と書かれていない点は [evidence.md](evidence.md#mf-cobsql) にあります。

できていること（テストは `crates/cobaltite-rules/tests/cobsql.rs` と `crates/cobaltite-interp/tests/cobsql.rs`）：

- 指令はページのとおりに分けます：END-COBSQL、END-C か END までは COBSQL のオプション、ENDP までは Pro\*COBOL のオプション、指令の前と ENDP の後はコンパイラ指令です。ENDP がなければ残りはすべて COBSQL が取り、コンパイラには届きません。テスト `cobsql_end_markers`、`cobsql_without_endp`（qfm1742952511753）。
- `$SET` の `NAME=value` を読むようにしました。値や名前が複数のトークンからなる場合も同じです（`csqlt=oracle8`、`declare_section=yes`）。以前はそのような行が黙って読み飛ばされていました。それでも文法が読めない `$SET` はテキストとして残し、理解できないオプションとして拒否します。読み飛ばすことはありません。PREPROCESS(cobsql) が `NAME=value` を受け取らない場所では、理解できないオプションとして拒否します。GnuCOBOL では cobc 3.2 と同じです（`-std=default` でも `-std=mf` でも "syntax error, unexpected ="、[evidence.md](evidence.md#mf-cobsql)）。テスト `cobsql_options_with_values_are_read`、`cobsql_values_of_more_tokens`、`unreadable_set_is_refused`、`name_equals_value_in_set_of_gnucobol`。
- 短縮名 CSQLT、CST、CSP、DEB、DIS と、オプションのページにある NO 形式（`cobsql_short_names`、vso1742952352784）。
- COBSQLTYPE：ORACLE、ORACLE8、指定なし、誤った値はどれも Oracle を選びます。最後のものだけが有効で、最後のものが誤っていれば CSQL-I-003 の注意のために残します。ページには ORACLE、ORACLE8、SYBASE、INFORMIX-NEW しかないので、ORA と ORA8 は誤った値として扱います。PREPROCESS(cobsql) の例は `csqlt=ora`、Oracle のガイドは `CSQLT=ORA8` と書いていますが、これらも Oracle を選びます。SYBASE と INFORMIX-NEW は、そのプリコンパイラがここにないので拒否します。テスト `cobsql_type_chooses_oracle`、`cobsql_last_type_counts`、`cobsql_sybase_informix_refused`（pbg1742952534367、xqe1742952536056、qfm1742952511753）。
- END-C と ENDP の間のオプションは `--precompiler-option` と同じように検査します（[input.md](input.md#procobol-のオプション)）。そのため COMP5、FORMAT=TERMINAL、知らないオプション、10000 から 65535 の PREFETCH は拒否します。後のリリースのオプションは、リリースがわかるところで拒否します。テスト `cobsql_options_reach_pro_cobol`、`cobsql_prefetch_range_and_abbreviations`（qfm1742952511753）。
- リスト、メッセージ、デバッグファイル、ビルドだけを変えるので、ここでは何もしないオプション：CSTART、DEBUGFILE、DISPLAY、HSFTRACE（SMFTRACE）、KEEPCBL、SQLBGP、SQLDEBUG、STOPCHK、TRACE、VERBOSE と、BELL、BRIEF、CONFIRM、LIST、WARNING。拒否するもの：XAID（Enterprise Server）、ページにない NO 形式、`=` 付きの LIST と WARNING（ysj1742952534248 にはその形がありません）、それ以外のすべて。MAKESYN と KEEPCOMP は COMP-5 への変換のために残します。テスト `cobsql_options_which_do_nothing`。
- CSTOP と CSP は拒否します：プログラムが異常終了したときに、どの実行方法（Rust の ODPI-C、Java の JDBC、記述ファイル）でもロールバックすることを示すテストがまだありません（kzt1742952534548）。テスト `cobsql_cstop`。
- `==`（`csqlt==ora` など）は拒否します：ページでは UNIX の `cob` のコマンド行にしか出てきません。
- この指令はソースの解析前に Pro\*COBOL を選びます。`--sql oracle` と同じで、CLI でもプロジェクト（`Project::settings_for`、LSP とデスクトップアプリも使います）でも同じです。END-C と ENDP の間のオプションは Pro\*COBOL のオプションのいちばん下のレベルになります（qfm1742952511753）。テスト `cobsql_pre_scan_of_the_start`、`cobsql_chosen_before_parsing`、`cobsql_options_named_twice`、`cobsql_pre_scan_bytes_and_formats`、`cobsql_with_nopreprocess`（rules）、`cobsql_chooses_pro_cobol`、`cobsql_conflicts`、`cobsql_in_free_format_by_directives`（project）、`cobsql_chooses_pro_cobol`（CLI `tests/input.rs`）。
  - 探す場所：まずソース外の指令（`--directives`、`cobol.dir`、プロジェクトの `directives`）、次にソースの先頭の `$SET` 行です。コンパイラが処理する順序と同じです（Visual COBOL 8.0 の GUID-BC811861）。ソース外の指令の SOURCEFORMAT が先頭の行の読み方を決め、SOURCEFORMAT を持つ `$SET` がその後の行の読み方を決めます。リテラルの中の SOURCEFORMAT は数えません。固定形式と可変形式では `$` は 7 桁目（Visual COBOL 11.0 の HHBUCHCOMP08）、自由形式では 1 桁目だけを見ます。桁は Micro Focus と同じくバイトで数えるので、固定形式のテキストは 72 バイト目で終わります。
  - 探すのをやめる場所：空行、注記、`$SET`、`$DISPLAY` のどれでもない最初の行です。そのため、プログラムの中、コピーブックの中、`$IF` や `>>` の後の `$SET` は Pro\*COBOL を選びません。そのようなプログラムは指令を検査するところで拒否します。
  - 拒否するもの：別のプリコンパイラを指す `--sql`（`none` も）。プロジェクトでは `none` 以外のプリコンパイラを指す `sql`。プロジェクトでは `none` が既定値で、提案される `cobaltite.toml` にも書かれるためです。END-C と ENDP の間と `--precompiler-option` や `precompiler-options` の両方にある Pro\*COBOL のオプション。どちらが効くかを書いたページがないためです（DEFINE は両方にあってもかまいません。DEFINE はそれぞれ記号を 1 つ加えるためです。Pro\*COBOL 26ai、14-14）。この指令と一緒の NOPREPROCESS（前でも後でも）。`$SET` には書けず（「$SET: No (with NOPREPROCESS)」、Visual COBOL 11.0 の HRCDRHCDIR56、Server Express 2.0 の cyadir）、ソース外で PREPROCESS(cobsql) に何をするかを書いたページがないためです。CLI では、指令を持つソースと持たないソース、または違うオプションを渡すソースを一緒に与えること。プリコンパイラは与えたソース全体で 1 回だけ選ぶためです（プロジェクトはファイルごとに選びます）。
  - プロジェクトはそのようなファイルに、理由を `refused` に入れた設定を返します。その設定でファイルを読むとその理由で失敗します。CLI、LSP、デスクトップアプリのどれでも同じです（`cobaltite_backend::session::options`）。
- この指令を持つプログラムは、下で拒否するものを除き、END-C と ENDP の間のオプションで Pro\*COBOL のプログラムとして実行します。テスト `cobsql_without_binary_items_runs`（interp）と `cobsql_runs_with_its_options`（CLI、記述ファイルに対して：END_OF_FETCH=100 で行がないときの SQLCODE は 100）と `cobsql_end_of_fetch`（sql/cases.rs。Java でも実行し、同じ結果になります）。拒否：どの節でもコピーブックの中でも USAGE が COMP、COMP-4、BINARY の項目（`cobsql_comp_items_refused`、`cobsql_items_in_copybooks`）、NOMAKESYN と KEEPCOMP（`cobsql_keepcomp_nomakesyn_still_refused`）、SQL 文の外で、SQLCA か ORACA の中の 2 進項目を含む項目（領域全体、SQLERRM）のバイトの使用（MOVE、DISPLAY、REDEFINES、部分参照）と SQLDA。2 進のフィールドを値として読むのは実行します。代わりに使える COBSQL 用の COMP-5 の SQLCA を示すページはありません（`cobsql_sqlca_bytes_refused`）。理由は次の段落にあります。
- 解析したソースの指令を検査するとき、解析前の探索で見つからなかった PREPROCESS(cobsql)（コピーブックの中、`$IF` や `>>` の後、プログラムの最初の行より後、または `$` が 7 桁目にないもの：「$ 文字を 7 桁目に記述する必要があります」、HHBUCHCOMP08。自由形式では 1 桁目だけ）は、一般的な理由ではなく固有の理由で拒否します（プログラムの中では、プログラムの前にだけ置ける指令としてすでに拒否されます、HRCDRHCDIR56）。Pro\*COBOL が選ばれていないときも拒否します。検査として、解析したソースが与える指令は解析前に読んだものと同じでなければなりません。`$` の桁は両方で同じ規則（`cobsql::dollar_column`）を使います。COBSQL はプログラムの最初の行かソースの外で設定します (vpw1742952351254)。テスト `cobsql_found_late`（interp）と `cobsql_chooses_pro_cobol`（CLI、コピーブック）。
- この指令を持つ入れ子のプログラム、クラス、メソッドは拒否します。COBSQL はオブジェクト指向のプログラムと入れ子のプログラムを受け付けません（COBSQL (Known Issues)、qzy1742952329320。pda1742952467598）。テスト `cobsql_refused_programs`。
- この指令があるとき、次のものをページ付きで拒否します（`crates/cobaltite-semantics/src/cobsql.rs`、テスト `cobsql_refused_items_and_lines`）：自由形式（CSQL-F-047、zak1742952538582）。コピーブックの外で Pro\*COBOL 8 以降が拒否するもの：ポインター項目、レベル 88 の項目、external-form の項目、Local-Storage 節と Thread-Local-Storage 節（usv1742952511467。例外は COPY のコピーブックだけです。EXEC SQL INCLUDE のファイルは Pro\*COBOL が開くためです。テストは CLI の `cobsql_items_in_copybooks`）。Data Division の `*>` で始まる注記と、後にピリオドのない SQL 文 (wsr1742952511382)。73-80 桁に文字があり後にピリオドのない埋め込み SQL 文。Pro\*COBOL が次の行を注記にしてしまうためです（CSQL-W-040、qzy1742952329320）。Pro\*COBOL 単体は 73-80 桁を無視するので（「columns 73 through 80 are ignored」、Pro\*COBOL Programmer's Guide 8.0.5、3-2）、この規則は COBSQL のときだけです。指令ファイルのフォルダー（現在のフォルダー、次に COBOL システムのフォルダー）に `cobsql.dir` があるときは、ここでは読まないので拒否します（vpw1742952351254、テスト `cobsql_dir`）。同じページの「constants in a Value clause」はページに説明がありません。Oracle のガイドのホスト変数は VALUE にリテラルを持つのでリテラルのことではありえず、コピーブックの外では VALUE 句の中の定数名（レベル 78）とレベル 78 の定義そのものの両方を拒否します（[evidence.md](evidence.md#mf-cobsql)、テスト `cobsql_constant_in_value_refused`）。
- 最後の COBSQLTYPE の値が誤っているとき、CSQL-I-003 のメッセージ (xqe1742952536056) を lint ルール `SQL007`（`lint.sql.cobsql-type`、[lint.md](lint.md)）として出します。COBSQLTYPE のページ (pbg1742952534367) に載っていないので、ORA と ORA8 にも出ます。テスト `cobsql_wrong_type_remark`。

<a id="cobsql-comp-items"></a>
COBSQL での 2 進項目：COMP-5 への変換を実装できるほど正確に書いたページはありませんが、どのページも対象を USAGE が COMP、COMP-4、BINARY の項目に限っています。そのため拒否するのはそうした項目を持つプログラムだけで、ほかのプログラムは通常の Pro\*COBOL として実行します。変換された項目はマシンのバイト順で格納されるので、REDEFINES、集団転記、レコードではプログラムに見えるバイトが変わります。調査の記録は [evidence.md](evidence.md#cobsql-comp-items) にあります。

- 何を変換するかはページによって異なります：
  - Working-Storage の COMP と COMP-4 の項目すべて（MAKESYN、fcx1742952535182、Visual COBOL と Enterprise Developer 3.0 から 12.0）；
  - 「all variables (not just host variables) defined as COMP or COMP-4」。ただし同じページは既定値を NOMAKESYN としています（Server Express 4.0 SP2、`dbcsql.htm`）；
  - DECLARE_SECTION=NO のとき COMP、BINARY、COMP-4 の項目すべて（wsr1742952511382）。`comp5=yes` のときは BINARY の項目も（znh1742952511316）；
  - COMP-5=yes のとき「All COMP data items (if they are potential host variables)」（Pro\*COBOL Getting Started for Windows 10.2、A96113-04、2-2）。
- バイトが変わる理由：「MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)」。そのためコンパイラ指令 `MAKESYN "COMP-5" = "COMP"` が要り、COBSQL ではそれが「自動的に指定される」とされています（Pro\*COBOL Developer's Guide 26ai、G44201-03、F.1 と F.1.2）。
- 変換しないとき（NOMAKESYN または KEEPCOMP）、x86 では COMP のホスト変数が「are incompatible with the native byte order expected by Oracle」です（wsr1742952511382；vue1742952535100）。そうしたプログラムも拒否します。
- SQLCA、ORACA、SQLDA のコピーファイルには COMP の項目があります（Server Express 4.0 SP2、`dbcsql.htm`）。フィールドを値として読めば値は同じですが、そのバイトを使うプログラムは拒否しなければなりません。
- COMP-5 やほかの用途を変換するページはありません。Pro\*COBOL が `pcbcfg.cfg` からどの COMP5 の値を受け取るかは通常の Pro\*COBOL の未解決点で（[input.md](input.md#comp5-と-format)）、COBSQL のものではありません。

マニュアルの記述（ほかの名がなければ英語版 Visual COBOL 12.0 for Visual Studio）：

- 構文：`{PREPROCESS | P}(cobsql) [COBSQL のオプション] END-C [プリコンパイラのオプション] ENDP [コンパイラ指令]`。END-C の前は COBSQL へ、END-C と ENDP の間は COBSQL を通してプリコンパイラへ、ENDP の後はコンパイラへ渡ります。END-COBSQL、END-C、END のどれでも COBSQL のオプションが終わります。ENDP がなければ、続く指令は COBSQL が受け取り、コンパイラには届きません（PREPROCESS(cobsql)、qfm1742952511753；vso1742952352784）。例：`p(cobsql) csqlt=ora makesyn end-c xref=yes mode=ansi endp list()`。
- プリコンパイラ：`{COBSQLTYPE | CSQLT}={ORACLE | ORACLE8 | SYBASE | INFORMIX-NEW}`、既定値は ORACLE8。ORACLE と ORACLE8 はどちらも Oracle 8 以降です（COBSQLTYPE、pbg1742952534367）。値がない、誤っている、または廃止された値なら、COBSQL は Oracle を使います。最後の COBSQLTYPE の値が誤っていれば CSQL-I-003 を出すので、効くのは最後のものだけです（xqe1742952536056）。Oracle 自身のガイドは `CSQLT=ORA8`、Pro\*COBOL 8.0 より前には ORACLE か ORA と書いています（Pro\*COBOL Developer's Guide 26ai、G44201-03、F.1.4）。
- 指定する場所：プログラムの 1 行目の `$SET`（固定形式では 7 桁目）、コマンド行、`cobol.dir` かユーザー指令ファイル（ENDP までを 1 行に）、または `cobsql.dir`。COBSQL は `cobsql.dir` をカレントディレクトリ、次に COBDIR に沿って探します（Setting the COBSQL Preprocessor and Compiler Directive Options、vpw1742952351254）。
- COBSQL のオプション（vso1742952352784。括弧内はその短縮名）：COBSQLTYPE（CSQLT）、CSTART（CST）、CSTOP（CSP）、DEBUGFILE（DEB）、DISPLAY（DIS）、END-COBSQL、HSFTRACE、KEEPCBL、KEEPCOMP、MAKESYN、SQLDEBUG、STOPCHK、TRACE、VERBOSE、XAID。Eclipse 版にはリモートプロジェクトのバックグラウンド解析のための SQLBGP もあります（Enterprise Developer 12.0 for Eclipse、oxs1742952535268）。コンパイラは BELL、BRIEF、CONFIRM、LIST、WARNING も、どこに書かれていても COBSQL に渡します（COBOL Directives、ysj1742952534248）。
- 2 進項目：MAKESYN も NOMAKESYN もなければ、Working-Storage の COMP と COMP-4 の項目はすべて COMP-5 になります。MAKESYN は Declare Section の中の項目だけを、NOMAKESYN はどれも変換しません。KEEPCOMP は COMP のまま残し、前の二つより優先します（MAKESYN、fcx1742952535182；KEEPCOMP、vue1742952535100）。x86 では NOMAKESYN を使ってはいけません（Migration and Development、wsr1742952511382）。次の点はページからははっきりしません：
  - DECLARE_SECTION=NO（既定値）なら、Oracle は COMP、BINARY、COMP-4 の項目をすべて COMP-5 に変換します。DECLARE_SECTION=YES か MODE=ANSI なら変換は Declare Section に限られ、COMP5=NO と MAKESYN でも同じです（wsr1742952511382）。
  - `comp5=yes` なら BINARY の項目も変換されます（Oracle Considerations、znh1742952511316）。
  - Oracle のガイドは、COBSQL では MAKESYN 指令が「自動的に指定される」と述べています（Pro\*COBOL 26ai、F.1）。一方 MAKESYN のページ（fcx1742952535182）は、既定では MAKESYN も NOMAKESYN も指定されないとしています。
- 受け付けないプログラム：オブジェクト指向のプログラムと入れ子のプログラム（COBSQL (Known Issues)、qzy1742952329320；Database Access Preprocessors、pda1742952467598。ただし Migration and Development（wsr1742952511382）は入れ子のプログラムを Pro\*COBOL 8 に移す方法を述べています）、FIXED 以外の SOURCEFORMAT（ただし Pro\*COBOL なら TERMINAL と VARIABLE も可、CSQL-F-047、zak1742952538582）、.NET と JVM のコード（CSQL-F-048、npw1742952538665）。
- Pro\*COBOL 8 以降は、ポインター、レベル 88 の項目、VALUE 句の定数、external-form の項目、Local-Storage 節と Thread-Local-Storage 節を、Pro\*COBOL が開かないコピーブックの中になければ拒否します（Oracle 8 and Rocket COBOL、usv1742952511467）。データ部では SQL 文をピリオドで終え、`*>` で始まる注釈は使えません（Migration and Development、wsr1742952511382）。COBSQL 自身はコピーブックを展開しません。プリプロセッサ CP を指定すれば CP が展開します（cpe1742952510998）。
- 実行時：CSTART か CSTOP でコンパイルしたモジュールは `csqlsupp.lib` とリンクし、`csqlsupp.dll` をアプリケーションと一緒に出荷します（Building COBSQL Applications、zir1742952510930）。CSTART と CSTOP は UNIX では使えません（ozg1742952534466、kzt1742952534548）。
- Micro Focus は、COBSQL をすでに使っているプログラムにだけ COBSQL を、それ以外には OpenESQL を勧めています（COBSQL、mwm1742952510851）。

### 比較していないコンパイラ

一部のベンダーは、自社のコンパイラを実行して他の製品の結果と比較することを許可していません。IBM、Micro Focus（ACUCOBOL-GT と RM/COBOL を含む）、Fujitsu、Hitachi のコンパイラについてはそうであるとみなしています。したがって Cobaltite はこれらと比較しておらず、今後も比較しません。これは今後埋めるべき欠落ではありません。これらの方言についてわかっていることは、マニュアルとその他の公開文書によるものです。

GnuCOBOL はフリーソフトウェアであり、比較できます。オプション `-std=ibm` と `-std=mf` を付けても同様です。これらは GnuCOBOL が他のコンパイラに似せるために何をするかを示すものであり、それらのコンパイラが何をするかを示すものではありません。したがって、これらで測定した規則は `GC+IBM` または `GC+MF` のものであり、`IBM` や `MF` の根拠にはなりません。

### レコードレイアウトの詳細

| | IBM | Micro Focus | Fujitsu | Hitachi | GnuCOBOL |
| --- | --- | --- | --- | --- | --- |
| 32 ビット | ✔（31 ビット） | ✔ | ✔ | ✔ | ✘ |
| 64 ビット | ✘ | ✔ ²⁰ | ✔ | ✔ | ✔ |
| `SYNCHRONIZED` | ✔ | ✔ ²¹ | ✔ | ✘ ²² | ✔ |
| `USAGE BIT` | – | ✘ | ✔ | ✔ | ✔ |

²⁰ `$SET P64` または `--directives P64` で：`POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER` は 8 バイト（HRCDRHCDIR92、8.0 から 11.0 の HRLHLHCLANU945）、`OBJECT REFERENCE` と `INDEX` は 4 バイトのまま（HRLHLHPDF40Q）。`P64` は `RTNCODE-SIZE"8"`、つまり 8 バイトの `RETURN-CODE` を設定します。レベル 20 以降は UNIX でのみなので（HRCDRHCDIR5S）、規則に `platform = "unix"` があればプログラムは実行され、Windows または `platform` がなければレイアウトのみです。レベル 16 から 19 ではどのプラットフォームでも、レベル 15 以下ではレイアウトのみです。テスト：`crates/cobaltite-semantics/tests/model.rs` の `micro_focus_64_bits` と `crates/cobaltite-rules/src/options.rs` の `micro_focus_run_time_directives`。

²¹ 既定（`NOIBMCOMP`）ではこの句は注記にすぎません（HRLHLHPDF40N）。`IBMCOMP` では `COMP` と `COMP-5` がその大きさに整列されます。ページが埋め草を示さないもの（`IBMCOMP` でのポインタ、`INDEX`、`COMP-1`、`COMP-2`、`MFSYNC`、`ACUSYNC`）は不確かで、オフセットを持ちません。詳細：[compatibility-notes.md](compatibility-notes.md#note-21)。

²² そのような項目は不確かなものとして報告され、オフセットを持ちません。

### 方言に依存しないもの

- 名前、制御の流れ、データの使用は、すべての方言について求められます。
- プロジェクトとデスクトップアプリケーションでは、レコードレイアウトについてはそれを持つ方言を、厳格モードについてはすべての方言とバージョンを選べます。

プログラムが実行されるのは IBM、Micro Focus、GnuCOBOL、COBOL 85 規格の規則によるものだけです。[後述](#プログラムの実行)を参照してください。Micro Focus については 63 の規則のうち 60 がわかっています。それ以外に依存するプログラムは拒否（エラーに）され、規則ファイルで[それらを追加](semantic-rules.md#実行時の規則)できます。

### CALL の引数としての数字定数

パラメータとの比較は、どのように渡されるかがわかっている場合にだけ行います：

| 方言 | `CALL 'SUB' USING 5` |
| --- | --- |
| IBM | 注記：その Language Reference はこれを `BY VALUE` でのみ認めている |
| GnuCOBOL | 収まれば 4 バイトの `COMP-5`、収まらなければ 8 バイト。小数点があれば常に 8 バイトで、小数点は取り除かれる。cobc 3.2 で測定 |
| Micro Focus | 小数点を除いた 32 ビットの整数で、負でなければ `COMP-X`、負なら `COMP`。アドレスが 8 バイトでも同じです：HRLHLHPDF804 のこの文には条件がなく、隣の `BY VALUE` についての文は 32 ビットと 64 ビットを区別しています |
| NetCOBOL | 拒否：その Language Reference には `CALL` の引数に数字定数がありません |
| COBOL2002 | `BY VALUE` と `BY CONTENT` で、4 バイトの 2 進数。`BY CONTENT` ではパラメータと比べます。小数点があるか 9 けたを超えると拒否し、定数を取らない `BY REFERENCE` も拒否します（[下記](#constants-as-arguments-of-call-in-cobol2002)） |
| その他 | わかっていない：ACUCOBOL-GT、RM/COBOL、HP NonStop COBOL、ISO 規格（1985、2002、2014、2023） |

### CALL の引数としての NULL

`CALL 'SUB' USING NULL` は、GnuCOBOL が受け付けるところでは null アドレスを渡し、それ以外では拒否されます。マニュアルがそこに `NULL` を認めていないか、何が渡されるかを書いていないからです。Pro\*COBOL は `SQLROWIDGET` のデフォルトの実行時コンテキストにこれを渡し、認めないコンパイラ向けには `S9(9) COMP VALUE 0` の項目を `BY VALUE` で渡す書き方を示しています（G 10.2、4-27、[input.md](input.md#sqlrowidget)）。テスト：crates/cobaltite-interp/tests/pointers.rs の `null_as_an_argument_of_call`（日立以外のすべての行。日立は `constants_of_hitachi_call_25_4_5`）、`sqlrowidget_in_the_default_context_of_pro_cobol`。規則は `calls.null-arguments` です。

| 方言 | `BY VALUE` なしの `NULL` | `BY VALUE NULL` |
| --- | --- | --- |
| GnuCOBOL | `OMITTED` と同じく null アドレス。`BY REFERENCE` や `BY CONTENT` の有無によらない。cobc 3.2 の `-std=default`、`mf`、`mf-strict`、`ibm`、`mvs`、`gcos`、`cobol2002`、`cobol2014`、`bs2000`、`acu`、`realia`、`rm` で測定 | 拒否：cobc 3.2 が生成する C がコンパイルできない（`-std=rm` を除く） |
| GnuCOBOL の `-std=cobol85`、ISO 1985 | 拒否："'NULL' is not defined, but is a reserved word in another dialect"（cobc 3.2、`-std=xopen` も同じ）。COBOL 85 には表意定数 `NULL` がありません（ANSI X3.23-1985、4.2.2.2.3、IV-10） | 拒否、同じ理由 |
| Micro Focus | 拒否："literal-3, literal-4 and literal-5 cannot be figurative constants"（HRLHLHPDF804、Visual COBOL と Enterprise Developer 4.0 から 11.0）、そして `NULL` は表意定数です（HRLHLHCLANU014F004）。`OMITTED` は null アドレスを渡します | 拒否、同じ理由 |
| IBM | 拒否：`BY CONTENT` の定数は "a figurative constant (except ALL literal or NULL/NULLS)"、`BY REFERENCE` は定数を取りません（Enterprise COBOL 6.4 Language Reference、`CALL`。COBOL for Linux on x86 1.2 も同じ） | 拒否：`BY VALUE` の定数は数字、`ZERO`、1 文字のいずれか |
| NetCOBOL | 拒否：`BY CONTENT` は英数字、16 進、日本語の定数だけを取ります（NetCOBOL 12.2 Language Reference、6.4.6） | 拒否：`BY VALUE` は一意名だけを取ります |
| 日立 COBOL2002 | 拒否：`BY REFERENCE` は定数を取らず、`BY CONTENT` の定数は英数字定数、整数、浮動小数点数字定数、`ZERO` のいずれかで、`NULL` ではありません（04-70 の言語 拡張仕様編、25.4.5、構文規則 1。25.1.4、一般規則 1 (e)） | アドレスの長さの null ポインタ：`HITACHI` では 4 バイト、`HITACHI64` では 8 バイト。その長さがわからなければ拒否します。日立には `run.by-value` の規則がないので、まだ実行しません（[下記](#constants-as-arguments-of-call-in-cobol2002)） |
| RM/COBOL | 未対応：`NULL` は "the USING phrase of the CALL statement" で使えます（Language Reference Manual 第 2 版、p. 26）。定数と同じく `BY CONTENT` で渡され（p. 282）、ポインタ、つまり "a 24-byte structure" で、そのフィールドは実装依存です（p. 145）。呼ばれるプログラムが何を受け取るかは書かれていません | `CALL` の形式にありません（p. 281） |
| その他 | 未対応：その規則（`--rules`）に `calls.null-arguments` がありません。ISO 2002 から 2023 は `NULL` を `CALL` のプログラム原型形式でだけ認めています（2009 年の CD 1.2、8.4.2.10.2） | 未対応、同じ理由 |

<a id="constants-as-arguments-of-call-in-cobol2002"></a>

### COBOL2002 の CALL の引数としての定数

日立 COBOL2002 は定数を `BY CONTENT` と `BY VALUE` で取り、`BY REFERENCE` では取りません。Cobaltite はそれらをマニュアルどおりに検査し、下の表のとおりに渡します。日立がプログラムをどう実行するかがわからないので（`HITACHI-run.toml`）、日立のプログラムはまだ実行しません。

- 25.4.5 の構文規則 1 を理由に拒否するもの：`BY REFERENCE` または指定なしの定数すべて、小数点があるか 9 けたを超える数字定数、`ZERO` と `NULL` 以外の表意定数、日本語定数などそのほかの定数、`BY VALUE` 以外の `NULL`。
- `BY CONTENT` では、パラメータを渡されるものと比べます：4 バイトの 2 進数、`COMP-2`、または英数字定数と同じバイト数。
- `NULL BY VALUE` はアドレスの長さの null ポインタです：`HITACHI` では 4 バイト、`HITACHI64` では 8 バイト。その長さがわからないかほかの値なら拒否します。日立には `run.by-value` の規則がないので、まだ実行しません。17.1.3 には Windows での大きさがありません。
- 日立の `BY VALUE` は実行しないので、表 17-1 の受け取り側の項目はまだ検査しません。
- テスト：crates/cobaltite-semantics/tests/calls.rs の `constants_of_hitachi_call_25_4_5`（検査）、crates/cobaltite-interp/tests/pointers.rs の同名のテスト（渡されるもの。Micro Focus と IBM の実行規則に、日立の `CALL` とアドレスの規則を合わせて実行します）。

| 指定 | 書ける定数 | 呼ばれるプログラムが受け取るもの |
| --- | --- | --- |
| `BY REFERENCE` | なし（形式には `identifier-2` と `ADDRESS OF` だけ） | |
| `BY CONTENT` | 英数字定数、小数点のない 9 けた以内の整数、浮動小数点数字定数、`ZERO` | `BY REFERENCE` のパラメータ：英数字定数はその長さの項目、数字定数と `ZERO` は 4 バイトの 2 進項目、浮動小数点数字定数は `COMP-2` |
| `BY VALUE` | 同じもの、および `NULL` | 数字と `ZERO` は 4 バイトの 2 進数、浮動小数点は倍精度、`NULL` は 4 バイト（AIX(32)、Linux(x86)）または 8 バイト（AIX(64)、Linux(x64)）のポインタ |

- 04-70 の言語 拡張仕様編（3021-3-605-60）、25.4.5「CALL 文の引数指定の拡張」、p. 502：形式では `定数3` が `BY CONTENT` に、`定数4` が `BY VALUE` にあります。構文規則 1「定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる」。一般規則 3 が `定数3` のパラメータを示します。`lr502a` として転記済み（テスト `diagrams_of_hitachi`）。
- ここにあるどの版にも同じ節があります：3021-3-605-40 と -50 の 25.4.5、3020-3-D45-Q0（2017、HTML ページ GD450550）の 26.4.5、3020-3-D45-J0（2013、HTML ページ GD450532）の 24.4.5。
- 25.1.4（表意定数（POINTER 項目））、一般規則 1 (e)：`NULL` は「CALL 文，INVOKE 文の BY VALUE に指定する定数」に書けます。
- 16.3.2（C 言語インタフェース機能）の構文規則 3 には `NULL` も `BY CONTENT` の定数もありませんが、25.4.5 がそれらを加えています。16.3.2 の一般規則 4 は受け取り側をユーザーズガイドに任せています。
- 使用の手引 手引編（3021-3-602-50、-30 と -40 も同じ）、17.1.3 (2)、p. 345：`BY VALUE` での大きさと、表 17-1 の、定数ごとに受け取れる項目（`NULL` は指標データ項目、アドレスデータ項目、ポインタ項目）。このページは `BY VALUE` だけを扱います。
- 表 17-1（pp. 345-346）は、PDF のテキスト層に日本語がないため、3021-3-602-50 を描画したページから読みました：
  - ○「指定できる」：数字定数と `ZERO` から 2 進項目へ、英数字定数から英字項目・英数字項目・外部 10 進項目へ、浮動小数点数字定数から倍精度内部浮動小数点数字項目へ、`NULL` から指標データ項目・アドレスデータ項目・ポインタ項目へ。
  - 空白：「受け渡しできるかどうかはプラットフォームに依存するため，動作保証についてはユーザ責任とする」。
  - ×「指定してはならない（指定したときの結果は保証しない）」：とくに、すべての定数から単精度内部浮動小数点数字項目へ、浮動小数点以外のすべての定数から倍精度内部浮動小数点数字項目へ、浮動小数点数字定数からほかのすべての項目へ。
  - 注 ※：数字定数と `ZERO` から指標データ項目・オブジェクト参照・アドレスデータ項目・ポインタ項目へは × ですが、AIX(32) と Linux(x86) では空白です。
- 標準仕様編の CALL 文（10.8.4）は今も入手できませんが、どの定数があるかは 25.4.5 にあるので、定数については不要になりました。検索記録：[evidence.md](evidence.md#hitachi-call-constants)。

### Micro Focus の null 終端定数

`Z"…"` は文字の後に null バイト `X"00"` が付く英数字定数で、`LENGTH OF` はそれを数えます："a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the lietral) by expressing it as: Z"string""（Server Express 5.1、Net Express 5.0 WS3 と 6.0 の lhclan。HRLHLHCLANU014F001）。それより古い Language Reference にはこの文がありませんが、Server Express 2.0 と 4.0 SP2 のマニュアルはこの定数を使っています（prenvi では C の `strlen` が `z"Hello world"` を null を含めずに数えます。opfwcm も）。そのためレベル 11 から受け付けます。レベル 10 の Object COBOL 4.1 にはなく、11 未満では厳密モードが報告します（パーサーとインタープリターのテスト `null_terminated_literals`、および `oo-components-mf` をコンパイルしたものと Java で）。ほかの方言では拒否します。

### Micro Focus の 16 進数値定数

`H"nn"` は数で、その 16 進数字の 2 進値です："hexadecimal binary values can be attributed to numeric literals by expressing literals as: H"nn" ... nn can be repeated up to 8 times, but the number of hexadecimal digits must be even"（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHCLANU014F002。Object COBOL 4.1 から Net Express 6.0 の lrclan）。そのため `COMP-5` 項目の `VALUE H"8AE9"` は 35561 です。2 から 16 桁で偶数個のものを受け付け、それ以外はページを示して拒否します。レベル 10 より前のマニュアルにはありません（MPE/iX 5.0 の COBOL for UNIX、DG/UX の cobol-4.0.5、Level II COBOL）。そのため 10 未満では厳密モードが報告します。`DISPLAY` が何を表示するかはページに書かれていないので、拒否します。`ACU` では `H"…"` は `X"…"` と同じく文字定数で（BKRFRFSTRCRF2.1.2.2）、そのままです（パーサーとインタープリターのテスト `hexadecimal_numeric_literals`、および `acu_extensions`）。

`COMP-5` と `COMP-X` の `VALUE` は PICTURE の 9 の数を超えて、バイトが保持できる値まで書けます：`PIC 9(4) COMP-5 VALUE H"8AE9"` は 35561 として動きます。

- "The value that can be stored is limited to the largest binary number for which the allocated storage has space" で、TRUNC は効きません（HRLHLHCLANU943）。VALUE は "the range of values indicated by the PICTURE clause or the USAGE clause" の中です（HRLHLHPDF40R）。
- 拒否：バイトに収まらない値（`PIC S9(4) COMP-5 VALUE H"8AE9"`）、S のない負の値、ゼロでない小数桁が落ちる値。
- `COMP`、`BINARY`、`COMP-3`、`DISPLAY` は PICTURE の制限のままです。
- 詳細とテスト：[semantic-rules.md](semantic-rules.md)（`comp-5 = "wraps"`）。調査記録は [evidence.md](evidence.md#mf-comp5-value-storage)。

### Micro Focus のパラメーター化セクション

Visual COBOL と Enterprise Developer 9.0 では、セクションがパラメーターと `RETURNING` 項目を持てます（GUID-5F718DAC、HRLHLHPDF601）。`PERFORM` が引数を与え（GUID-FF194F09 の書き方 4）、関数としても使えます（GUID-7241BE36）。10.0 と 11.0 には、これらのページも `PERFORM` の書き方 4 もありません。ページには MF の印があるので、ほかの方言の `FLAG` はパラメーター、引数、`RETURNING` を報告します。`check` は次を調べます：

- パラメーター、`RETURNING` 項目、`DECLARE` のローカル項目の型：`BINARY-CHAR` などの `binary-*`、`FLOAT-SHORT`、`FLOAT-LONG`、`POINTER`、または `TYPEDEF`（HRLHLHPDF601、GUID-E7356F19）。ローカル項目は集団項目の `TYPEDEF` を持てません（GUID-A509BE56、9.0 から 11.0）。
- 既定値を持つパラメーターは最後に置き、`BY VALUE` とし、その値は収まらなければなりません（HRLHLHPDF601）。
- `PERFORM` や関数は、既定値のない各パラメーターに引数を与え、パラメーターの数より多くは与えません。各引数は `MOVE` でパラメーターに転記できるものでなければならず、`BY CONTENT` には `BY REFERENCE` のパラメーターが必要で、`BY REFERENCE` で渡すものはパラメーターの `TYPEDEF` か同じ記述を持たなければなりません。ただし 1 バイトの `PIC X` の `TYPEDEF` には任意の `PIC X` を渡せます。`RETURNING` 項目は、`PERFORM` の `RETURNING` の後の項目へ `MOVE` で転記できるものでなければなりません（GUID-7241BE36、GUID-FF194F09）。
- パラメーター化セクションの中の段落は `PERFORM` できません（GUID-4987D1E4）。
- `DECLARE` が宣言する名前は、そこから段落またはセクションの終わりまで有効で、パラメーターはそのセクションの中で有効です（GUID-E7356F19、GUID-A3B817EE）。ページはそれを最奥の包含ブロックと呼び、段落、セクション、メソッドをブロックとしていますが、`IF` のような文もブロックかどうかは 9.0 から 11.0 のどれも述べていません。ここではブロックではないとします。

`run` と `compile` はこれを実行します。

- `PERFORM` と関数は、`BY VALUE` の各パラメーターに `MOVE` と同じように転記した写しを与え、`BY REFERENCE` のパラメーターを引数そのものにします。`BY CONTENT` はその写しを渡します。GUID-B798A606 の例 6 のとおり、文ではなくセクションの渡し方が優先します。
- 引数のないパラメーターは既定値を取ります。
- `RETURNING` 項目は `PERFORM` の `RETURNING` の後の項目へ転記されるか、関数の値になります。関数はその文より前に実行され、引数の中のものが先です。
- `DECLARE` は実行されるたびに項目へ値を与えます。
- GUID-5F718DAC のフィボナッチの例のように、セクションは自分自身を実行できます。各 `PERFORM` はセクションのパラメーター、`RETURNING` 項目、ローカル項目とその文が使うものを保存し、後で戻します。
- 再帰的なプログラムでは、各呼び出しが `DECLARE` の項目とパラメーター化セクションの項目を初めの状態で自分のものとして持ちます。既定の `DECLARE"2"` はブロックに入るたびにそれらを新たに割り当て、`DECLARE"1"` はそれらを `LOCAL-STORAGE` に置くからです（GUID-E7356F19）。
- 制御がパラメーター化セクションへ進むとプログラムは終わります。HRLHLHPDF601 がそれを許さないからです。

GUID-B798A606 の例はそこに示された出力を出します。違いは次のとおりです。

- 例 2 の出力は `i1 =` を `i0 =` と書きます。
- 例 6 の出力は `BINARY-LONG` より 1 桁少なくなります。
- 例 4 は `b(a(8,9 + c(5)))` と書きながら、出力は 2 つの引数のものです。しかしカンマは直後に空白が続くときだけ分離符なので（HRLHLHCLANU904）、ここでは `8,9` は小数です。

Enterprise Developer 9.0 の同じページも同じで、10.0 と 11.0 にはこのページがありません。

次は拒否されます。9.0 の GUID-5F718DAC、HRLHLHPDF601、GUID-FF194F09、GUID-7241BE36、GUID-E7356F19、GUID-4987D1E4 と GUID-B798A606 の例のどれも述べておらず、10.0 と 11.0 にはこれらのページがないからです：

- `AS` のないパラメーター、`RETURNING` 項目、`DECLARE`（例は省いており、型を述べるページはありません）、および `OCCURS` 付きの `DECLARE`。GUID-E7356F19 はそれをマネージ COBOL についてだけ示しています。
- 値を何回も取るか一度も取らないかもしれない文の中で、セクションを関数として使うこと。`PERFORM UNTIL`、`PERFORM VARYING`、`EVALUATE` など。GUID-7241BE36 はそこでいつ実行されるかを述べていません。
- `BY REFERENCE` のパラメーターを持つ関数。
- セクション自身の項目をそれ自身へ `BY REFERENCE` または `BY CONTENT` で渡すこと、およびセクション自身からの `BY CONTENT`。もう一度実行すると、パラメーターが指すものが変わります。
- `THRU`、`TIMES`、`UNTIL`、`VARYING` 付きのパラメーター化セクションの `PERFORM`。GUID-4987D1E4 は単純な `PERFORM` だけを許します。
- Java。セクションの中の `PERFORM` のためにセクションの項目を保存しません。

述べられておらず、調べないもの：どの定数を `BY REFERENCE` で渡せるか、そして `BY VALUE` のポインター。

### プログラムが使用する製品

| 製品 | バージョン | そこから来ているもの |
| --- | --- | --- |
| CICS Transaction Server | 5.2。`DOCUMENT`、`WEB`、EIBFN の値、`SYSIDERR` の EIBRCODE（図 5）は 5.3、メディアタイプと CVDA は 5.4 と 5.5 のページ。機能シップは Intercommunication Guide 5.3（SC34-7415-00）。トランスレータ オプションは Application Programming Guide 5.3（SC34-7401-00） | コマンドと、リモートシステムにシップされるコマンド |
| CICS/MVS | 2.1.2（1991 年）。CICS TS のページが述べていないところ：CICS-Supplied Transactions（SC33-0511-1）と Messages and Codes（SC33-0514-2） | CSPG のチェーンとそのレベル |
| Language Environment | z/OS 1.13 | 記号フィードバックコード |
| Micro Focus Unit Testing Framework | Visual COBOL 11.0。5.0 から 10.0 と Enterprise Developer 5.0 から 11.0 のページも同じです。チュートリアル CBVCEL00_1100_NAUT と CBVCEL00_1100_01_JVUT | ランナー `cobaltite test`（インタープリター、コンパイル済み `--compiled`、Java `--java`）、`mfunit.cpy`、単体テスト ルーチン、レポート、テスト ケースごとのカバレッジ（`--coverage`、[coverage.md](coverage.md#単体テスト)）。[mfunit.md](mfunit.md) を参照 |
| Hitachi HiRDB | 10 | SQLCA、SQLDA、SQLCSNA |
| Oracle Database（PL/SQL インタープリター用） | 19、21、23、26（`kind = "oracle:V"` と `plsql = "interpreter"`） | PL/SQL インタープリター：19 と 21 の文面は Error Help のページの 19c と 21c のタブおよび Database Error Messages 19・21 から、23 と 26 の文面は Oracle AI Database 26ai Free 23.26.4 で実測。19 では `FOR` の拡張イテレーターと限定式の `OTHERS`（21c）を拒否する（[input.md](input.md#plsql-インタープリター)、[evidence.md](evidence.md#plsql-versions)） |
| Micro Focus Dialog System | 2；文字モードについては Net Express 3.0 のもの | 制御ブロック `DS-CNTRL.MF`、および文字モード用の `DS-CNTRL.ANS`。同じ名前の二つは別の項目を持つ。どちらを指すかはプログラム自身の中の名前、たとえば文字モード用の `DS-SYSTEM-ERROR-NO` や `DS-PANEL-NAME` で判断する。どれもなければグラフィカルな画面用のもの。`--dialog-system graphical` または `character`、および `cobaltite.toml` の `dialog-system` で指定できる。 |
| 日立 OpenTP1 | Version 7：プログラム作成リファレンス COBOL言語編 3000-3-D55-A0（2024）とプロトコル TP1/NET/TCP/IP編 3000-3-D70-50（2024） | `CALL` インタフェース（CBLDC… プログラム、要求コードとステータスコード、XATMI と TX）、調査済み。まだ実行しない。[input.md](input.md#opentp1) を参照。XATMI と TX の登録集（版は記録していない） |
| IBM MQ | IBM MQ 9.4.x のリファレンス：各呼び出しと MQMD、MQOD、MQPMO、MQGMO、MQCNO のページ（[evidence.md](evidence.md#ibm-mq-calls)）。C クライアント 9.4.5.1 | `cobaltite run` とコンパイルしたプログラム（同じ動作）のモード "ibm-mq" での MQI 呼び出し：12 を行い、すべて実際のキュー・マネージャーに対して両方でテスト。13 はページを示して拒否。Java は `[mq]` を拒否（[communication.md](communication.md#ibm-mq-the-mode-ibm-mq)） |
| Db2 for z/OS、Oracle Pro\*COBOL、IBM MQ | 記録していない | 登録集、およびプリコンパイラが項目をどう扱うか |

## 機能

| 機能 | コマンドライン | デスクトップアプリケーション |
| --- | --- | --- |
| 構文木、XML | `parse` | ✔ |
| XPath 1.0 | `query` | ✔ |
| ファイルごとの統計 | `batch` | ✔ 概要、CSV への書き出し |
| 文法が知らないテキスト | `unknown` | ✔ |
| すべての方言が持つわけではない構文 | `dialects` | ✘ |
| ソースがどのコンパイラ向けに書かれたか | `detect`、[判定方法](dialect-versions.md#detect-の判定方法) | ✘ |
| 厳格モード | `--strict` | ✔ |
| `COPY`、`REPLACE`、`EXEC SQL INCLUDE` | `--preprocess` | ✔ |
| 条件付きコンパイルの変数 | `-D` | ✘ |
| 内蔵の登録集 | `--preprocess`、`--sql` | ✔ |
| レコードレイアウト | `layout` | ✔ |
| 方言の規則と、それぞれの出典 | `rules` | ✘ |
| 未定義の名前とあいまいな名前、誤ったデータ記述 | `check` | ✔ |
| 決して実行されないコード | `check` | ✔ |
| 決して使われない値、値を持たない項目 | `check` | ✔ |
| プログラム間の呼び出し。`EXEC CICS LINK` と `XCTL` によるもの、および `cobaltite.toml` の `[cics.transactions]`（または `--transaction`）がトランザクションの開始するプログラムを示していれば `RETURN TRANSID` と `START` によるものも含む。コンテナと `START` のデータも扱う。コンテナは、さらに渡される先のプログラムとも比較する。ただしチャネルが定数、値のわかる項目、または `ASSIGN CHANNEL` だけが設定した項目（現行チャネル）で示される場合に限る（[cics.md](cics.md#記憶域とチャネル)、dfhp3_ch_curif、dfhp4_assign）。データ項目による呼び出しの先は、その `VALUE`、定数の `MOVE`、および先のわかる他の項目からの `MOVE` で決まるプログラムとする。集団項目では従属項目の値を順につなげたもの（最大 64 個）、名前の表（名前を `VALUE` に持つ項目を `REDEFINES` する表）の要素では、定数の添字ならその要素、ほかの添字ならすべての要素を候補とする。それ以外は、`ACCEPT` やパラメータなど、わからない理由を `check` が示し、その項目が受け取る定数はそれでも候補として挙げる：少なくともこれらのプログラム | 複数ファイルでの `check` | ✔ プロジェクト内で |
| 型や長さが誤っている項目と定数 | `check` | ✔ |
| 制御の流れ | `flow`、テキストで | ✔ 図で |
| 項目が設定される場所と使用される場所 | `uses` | ◐ 参照。どちらかは区別しない |
| ファイル、テーブル、画面、プログラムへのデータの流れ | ✘ | ✔ 図で |
| 定義、参照、プロジェクト内の検索 | ◐ `find`、[後述](#プロジェクトの書き出しとその中での検索)を参照 | ✔ |
| プログラムの実行 | `run`、`ir` | ✔ 端末内で、記述（`--input`）または引数を付けて；`--switches`、`--mcs`、`--debugging` はなし |
| プログラムが組み立てる SQL を、実行によって見つける | `sql` | ✔ データの図の中で |
| 同時に動くプログラム間のメッセージ。[communication.md](communication.md) を参照 | `mcs`、および `run` の `--mcs` | ✘ |
| Micro Focus Unit Testing Framework の単体テスト。[mfunit.md](mfunit.md) を参照 | `test` | ✘ |
| Java への変換 | ◐ `java` | ◐ 同じ |
| ソースの編集 | – | ✘ |
| 呼び出し、外部プログラム、登録集の CSV への書き出し。[後述](#プロジェクトの書き出しとその中での検索)を参照 | `export` | ◐ 概要、CSV への書き出し |

### プロジェクトの書き出しと、その中での検索

`cobaltite export --project DIR -o OUT` は、デスクトップアプリケーションと言語サーバーと同じように、同じ索引でプロジェクトの索引を作り、5 つの CSV ファイル（RFC 4180）をフォルダ `OUT` に書き出します。パスはプロジェクトからの相対パスです。

`export` と `find` は索引をプロジェクトの `.cobaltite/index.json` に残します（`--index FILE` でほかの場所に、`--no-cache` で何も残さない）。そのため次の実行では、何かが変わったファイルだけを索引し直します：ファイル自身、その設定、このプログラム、またはそれを索引したときにほかに読んだもの。後者は、ファイルを読む間に記録されたものです：

- 登録集を探すために一覧したフォルダ。これにより、見つかったものより前に来る登録集（前のフォルダや前の拡張子のもの）や、なかった登録集が現れると、索引し直します。そのようなフォルダに入ったのが登録集ではないファイルだけでも同じです。
- 読んだファイルや探したファイル、たとえば登録集、`cobol.dir`、指令のファイル、規則のファイル。
- 使った環境変数と、`COBDIR` と `COBOPT`。

索引はまず隣のファイルに書いてから置き換えるので、半分だけ書かれることはありません。読めない索引や、このプログラムが書いたのではない索引は警告を出し、すべてのファイルを索引し直します。リポジトリの無視するファイルに `.cobaltite/` を加えてください。

| ファイル | 列 |
| --- | --- |
| `calls.csv` | `file`、`line`、`caller`、`callee`、`kind`、`name`、`found`、`unknown`、`known`：呼び出しの行き先になりうるプログラムごとに 1 行。`found` はプロジェクト内のそのプログラムのファイルで、外部プログラムでは空。行き先のプログラムがわからない呼び出しについては、`callee` が空で、わからない理由が `unknown` にある 1 行。`known` は、呼び出しのプログラムがすべてわかれば `yes`、一部だけなら `partly`（その行の `unknown` に理由があり、少なくともこれらのプログラム）、一つもわからなければ `no` |
| `call-graph.csv` | `caller`、`callee`、`calls`、`known`：ほかのプログラムを呼び出すプログラムごとに 1 行で、そこへ至る呼び出しの数も示す。そのうち一つでも完全にわかれば `known` は `yes`、呼び出し先がどの呼び出しでも候補でしかなければ `partly` |
| `external.csv` | `program`、`caller`、`file`、`line`：プロジェクトにないプログラムへの呼び出し |
| `missing-copybooks.csv` | `copybook`、`library`、`file`、`programs`、`copied in`、`line`：見つからなかった登録集。`file` はプログラムのファイル、`copied in` は `COPY` のあるファイル |
| `copybooks.csv` | `copybook`、`path`、`file`、`programs`、`copied in`、`line`：見つかった各登録集がどこで、どのプログラムによって取り込まれるか |

`kind` は、定数による呼び出しでは `static`、データ項目による呼び出しでは `dynamic` です。IBM の `DYNAM` のような、定数による呼び出しを動的にするコンパイラのオプションは見ません。データ項目による呼び出しのプログラムは `check` が見つけるものです：その `VALUE`、定数の `MOVE`、および先のわかる他の項目からの `MOVE` によります。項目が `ACCEPT` などほかからも値を受け取るときは、受け取る定数を候補として残し、`known` を `partly` にします。集団項目の値は、従属項目の値を順につなげたもので、それらの `VALUE` と `MOVE`、および集団項目自身のものから求め、最大 64 個です。それを超えると一つも示しません。名前の表、つまり従属項目が名前を `VALUE` に持つ項目を `REDEFINES` する表の要素は、その要素に当たる部分です：定数の添字なら一つの要素、ほかの添字ならすべての要素が候補です。

`cobaltite find --project DIR …` は同じ索引で答え、標準出力に CSV で出します：

| 形式 | 答え |
| --- | --- |
| `find callers PROG` | `PROG` への呼び出し。`calls.csv` の列で |
| `find callees PROG` | `PROG` からの呼び出し |
| `find unresolved` | プログラムがすべてはわからない呼び出し。`calls.csv` の列で、一つもわからないものは `known` が `no`、候補のあるものは `partly` |
| `find path FROM TO` | `FROM` から `TO` への、わかっている呼び出し（一部だけわかるものは除く）の最短の連鎖：`step`、`program`、`file`、呼び出しの `line`。なければ終了コード 1 |
| `find table NAME [OPERATION]` | `program`、`table`、`operation`、`file`、`line`：そのテーブルを使うプログラム。テーブルは完全な名前でも最後の部分でもよい（`CUSTOMER` で `SHOP.CUSTOMER` が見つかる）。`OPERATION` は `SELECT`、`INSERT`、`UPDATE`、`DELETE`、`MERGE` のいずれか |
| `find copies COPYBOOK` | その登録集がどこで取り込まれるか。`copybooks.csv` の列で |
| `find copybooks PROG` | 逆向き：`PROG` のファイルが取り込む登録集。見つからなかったもの（`path` が空）も含む。同じ列で |

テーブルはソースの中の `EXEC SQL` だけから来ており、動的 SQL からは来ません。動的 SQL は [`cobaltite sql`](input.md#動的-sql-を見つける) だけが見つけます。文が変更するテーブルはその文の操作を持ち、文が読むテーブルは `SELECT` を持ちます。`DECLARE CURSOR` は `SELECT` として数えます。

## ソース形式と埋め込み言語

| | 状態 |
| --- | --- |
| 固定、自由、可変、TANDEM 形式 | ✔ |
| 1 文字が複数バイトのエンコーディングでの固定形式と可変形式の桁 | ◐ MF、IBM、GC、Pro\*COBOL は `--encoding` のバイトで数え、UTF-8 も含みます。登録集も同じです。ほかは Koopa の桁です。UTF-8：IBM ◐。Enterprise COBOL for z/OS は EBCDIC のソースしか読まず（SC27-8714-03、353 ページ）、桁をバイト位置とする直接の根拠（SC28-3117-01、648 ページ）は COBOL for Linux on x86 1.2 のもので、この方言のバージョンではないからです。GC ✔（cobc 3.2、実測）、MF ◐。そのページは自由形式（UTF8 で 256 バイト、`qEqyn_rdUHZxTI1S~ofKyA`）と一般の桁（用語集）についてしか述べていないからです。Pro\*COBOL は 11.1 から ASCII でない UTF-8 を拒否します。タブ位置もこのバイトで数えます（MF ◐：タブについて直接そう述べるページはありません）。実行しないもの：領域の終わりをまたぐ文字、バイト数の分からない文字、桁をバイトで数える場合の UTF-16（[input.md](input.md#ソースのエンコーディング)） |
| 可変形式のプログラムテキストの終わり | ◐ 250 桁目、バイトで数える。GC ✔：その後のテキストは無視（cobc 3.2、実測）。MF ◐：その後のテキストは拒否。ページが上限 "250 single-byte or 125 double-byte characters" しか示さないため（HRLHLHINTR01U999、`OBGYGeKWSP4ZyaeXvNcpBQ`）。IBM：拒否。拡張ソース形式（B 領域は 252 桁目まで、SC28-3117-01、45 ページ）はサポートしないため。`PROCESS` 文や `CBL` 文の `SRCFORMAT` も拒否（SC28-3118-01、284 ページ）。その他の方言は拒否。250 桁目をまたぐ文字は実行しない（[input.md](input.md#ソースのエンコーディング)） |
| マルチバイト文字を含むリテラルの継続 | IBM ✔ 拒否、DBCS リテラルも（SC28-3117-01、48 ページ。DBCS 文字は SC27-8713-03、58 ページ）。MF ✔ 混合リテラルは継続し（HRLHLHDBCS01S015、"This restriction has been removed"）、N リテラルと G リテラルは拒否（HRLHLHDBCS01S012、HRLHLHDBCS01S013）。GC はどれも継続する（[input.md](input.md#ソースのエンコーディング)） |
| リテラルが与える名前（1 文字が複数バイトのエンコーディング） | ◐ `--encoding` におけるリテラルの文字として、プログラム名と同じく変換：ENTRY（HRLHLHPDF902）、EXTERNAL、METHOD-ID（HRLHLHOOXT07）、クラスのファイル、MAP、national リテラルの CALL 名、MAPNAME（HRCDRHCDIR8X。ASCII 以外の文字を含み 8 バイトを超える名前は拒否。文字で数えるかバイトで数えるかを述べたページがないため）。入口点の名前の 127 バイトはそのエンコーディングで数える（HRPGRHPROG03）。文字でないバイトは拒否。`cobaltite run` は実行時の CALL、CANCEL、INVOKE、ASSIGN、環境変数の名前をそのエンコーディングで読み、文字でないバイトを拒否（BKFHFHNAMEU002）。UNIX ではファイル名と環境変数の名前と値をプログラムのバイトのまま、Windows では文字としてシステムに渡す。EXEC CICS のコマンドの名前（`LINK PROGRAM`、`FILE`、`QUEUE`、`MAPSET` など）も同じ（[cics.md](cics.md#値と文字)）。CICS がデータに入れるもの（記述の `cics` のテキスト、`ASSIGN PROGRAM`、`RETRIEVE`、EIB が与える名前）も、そのエンコーディングのバイトで、そこにコードが一つだけない文字は拒否される。記述の次のテキストも同じ（[input.md](input.md#texts-of-the-description)）：`ACCEPT` の値（HRLHLHPDF801）、`parm`、`parameters`、`calls` が CALL（HRLHLHPDF902）と `LINK` で設定するもの、`environment`（HRLHLHPDF80D）、`arguments`、`communication` のメッセージ、`WEB EXTRACT` が与える `cics.web` の要求（HRRHCAPISE0I）、`ims` のテキスト（セグメントとメッセージ）、画面の `ACCEPT` に入力する `keys`。Java も `parm` と `parameters` をそのエンコーディングで入れ、同じ文字を同じメッセージで拒否する。DL/I の名前は ASCII のバイトとして比べ、ほかのバイトは何も指さない（[dli.md](dli.md#仕組み)）。コンパイルしたプログラムも同じ。どちらも CD の領域の名前を同じく扱い（atcomm）、そのエンコーディングで 12 バイトに収まらない名前は拒否。Java も、クラスライブラリがデータから受け取る名前とプログラムが設定する環境変数を含めて同じだが、UNIX で JVM が別のバイトを渡すことになる、ファイル名のマッピングの後そのままファイルシステムに渡る ASCII を超えるファイル名の部分と、バイトが要るところで複数のコードを持つ文字のある名前は拒否する（[Java への変換](#java-への変換)を参照）。Java は CD を持つプログラムをすべて拒否してその CD を示すので、CD の名前をどのエンコーディングでも読まない（atcomm。cobaltite-java の `tests/communication.rs`）。`--started-by` と `COBALTITE_STARTED_BY` は 12 文字で数え、領域に入れるときにそのエンコーディングのバイトで数える（[communication.md](communication.md#プログラムの実行)）。◐ なのは、Java が CD の名前を拒否するだけで実装していないため（[input.md](input.md#ソースのエンコーディング)） |
| リテラル中の、エンコーディングで二つのコードを持つ文字（Shift_JIS の ≒ X'8790'/X'81E0'、纊 X'ED40'/X'FA5C'） | ✔ インタプリタ、コンパイルしたプログラム、Java は英数字リテラル（VALUE、88、MOVE、比較、DISPLAY、WRITE、`ALL`、78 定数）でソースのコードを保ち、継続、COPY、REPLACING をまたいでも同じ。二つのコードは二つの文字（GUID-8D8BB85B、HRLHLHDBCS0ZU902）。`analyze` のグラフではそのような文が `bytes` を持つ（[graph-export.md](graph-export.md#二つのコードを持つ文字)）。拒否：ファイルから読んでいないテキスト、分からないコード、そのような文字を含む国別リテラル（HRLHLHCLANU014F003）。EXEC SQL のテキストだけは ◐：インタプリタとコンパイル後のプログラムはソースのコードを Oracle へ送ります（T0279）が、Java は文字を送り（別の文字セットのデータベースもそのコードをこの文字に変換します）、NLS_LANG と同じ文字セットのデータベースではそのような文を拒否します。JA16SJIS のデータベースでは tests/oracle-sjis でテストしています（static-8790、dynamic-8790。[input.md](input.md#データベースと同じ文字セット)）。`CALL "SQLGLS"` はインタプリタ、コンパイルしたプログラム、Java のいずれでもソースのコードを返します（T0300、Pro\*COBOL Programmer's Guide 10.2, 8-16）。ORACA の ORASTXTC も同じです（T0315、19, 8.4.5.8）。ORASFNMC はファイル名のソースのエンコーディングでのバイトで、名前にそのような文字があれば不明です（T0319、19, 8.4.5.9） |
| その他の形式、たとえば GnuCOBOL の COBOLX | ✘ |
| 条件付きコンパイル：`>>IF`、`>>EVALUATE`、`$IF` | ✔ |
| `$SET`、`$IF`、`$ELSE`、`$END`、`$DISPLAY` の行の `$` | MF ✔ 固定形式と可変形式では 7 桁目、自由形式では 1 桁目。それ以外は拒否（タブの後、コピーブックの中も）（Visual COBOL 11.0 の HHBUCHCOMP08、Enterprise Developer 2.1 の HRLHLHCOMP0J、Visual COBOL 12.0 の qEqyn_rdUHZxTI1S~ofKyA）。GC ◐：固定形式と可変形式ではより右の位置も受理 ✔（cobc 3.2、実測）。自由形式で字下げした行は、`EXEC SQL` ブロックの外では拒否。cobc 3.2 はこれを指令として実行するが、読むにはこれらのブロックを知る指令解析が必要（todo.md）。MF と方言指定なしでもこの行は拒否。[input.md](input.md#micro-focus-の指令) を参照 |
| `PREFIXING`、`SUFFIXING`、`JOINING` 付きの `COPY` | ◐ Micro Focus のマニュアル（Visual COBOL 11.0 の HRLHLHCOMP02）による。コンパイラとは比べていない ²³ |
| Pro\*COBOL の条件付きプリコンパイル：`EXEC ORACLE DEFINE`、`IFDEF`、`IFNDEF`、`ELSE`、`ENDIF` | ◐ それぞれが 1 行に単独で書かれていれば指令として扱います ²⁴ |
| Pro\*COBOL のとき、`EXEC SQL` ... `END-EXEC` の中で 1 桁目が `$` の行（PL/SQL の `$IF` など） | ✔ そのブロックの一部で、Micro Focus の指令ではありません。Pro\*COBOL はコンパイラがプログラムを読む前にブロックを処理するためです（Pro\*COBOL Programmer's Guide 10.2、1-1 ページ）。ブロックの外、および OpenESQL を使うかプリコンパイラを使わないときは、これまでどおり指令です。OpenESQL のページはブロック内について述べていません（テスト `dollar_lines_in_blocks_of_pro_cobol`） |
| `EXEC SQL` | ◐ 一般的な文；それ以外は読み飛ばす ²⁵ |
| `EXEC CICS` | ✔ コマンドとそのオプション；EIB のフィールド |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ データの流れについては他と同じ呼び出し；`--input` 付きで実行される。[dli.md](dli.md) を参照 |
| `EXEC HTML` その他 | ◐ テキストは保持するが、中身は調べない |

²³ `PREFIXING`、`SUFFIXING`、`JOINING` 付きの `COPY`。Visual COBOL 11.0 の HRLHLHCOMP02 による：

- `PREFIXING` と `SUFFIXING` は、その語を次の名前の前と後ろに付ける：レベル番号の直後の名前（`FILLER` を除く）、`REDEFINES` の直後の名前（レベル 01 の記述項を除く）、`RENAMES` の後の名前と修飾子、`OCCURS` の指標名と `KEY IS` の後の名前と修飾子。これらの名前へのその他の参照は変わらない。
- `ADDRESS` を含む登録集は省かれる。そのページはアドレス名にも触れているが、説明していないため（Wayback Machine が 2024-11-11 に保存した Visual COBOL 7.0 の英語のページも "address name" と書いている）。
- そこでもこれらの形式には方言アイコンがないので、`PREFIXING`、`SUFFIXING`、`JOINING`、`DISJOINING` が予約語である所でだけ受け付ける：表にこれらの語がある製品（3.0 から 11.0、HRLHLHARES01U005）では `MF"13"` から。2.3 以前、`NOMF`、`DIALECT"OSVS"` では受け付けない。それ以外では登録集は省かれ、問題が報告される（`crates/cobaltite-parser/tests/micro_focus.rs` のテスト `copy_prefixing`、`copy_joining_names`、`copy_formats_need_their_words`）。
- `DISJOINING` なしの `JOINING w AS PREFIX` は、レベル番号の直後と `REDEFINES` の直後の名前（レベル 01 の記述項を除く）の前に `w-` を、`AS SUFFIX` は後ろに `-w` を付ける；Fujitsu では `XMDLIB` と `XFDLIB` の記述子だけで、レベル 01 も含む（NetCOBOL V11.1 言語リファレンス）。
- `DISJOINING` 付きでは、ハイフンまでの、またはハイフンからの語の部分を置き換える。
- それ以外では登録集は省かれ、問題が報告される。

²⁴ Pro\*COBOL の条件付きプリコンパイル：

- 指令はそれぞれ 1 行に単独で書きます。複数行にわたるものはプログラムを拒否し、SQL プリコンパイラが Oracle でない（`--sql oracle` でない）場合も拒否します。
- シンボルは `EXEC ORACLE DEFINE` または `-D` で定義され、`-D` はプリコンパイラの `DEFINE=` にあたります。
- Pro\*COBOL はインストール先でいくつかのシンボルを自分で定義し、マニュアルが名前を挙げているのは CMS、MVS、UNIX、VMS です。これらは定義されていなければプログラムを拒否します。
- ほかのシンボルは定義されていないものとし、そう扱ったシンボルを注記で示します（G 2-18）。

²⁵ `EXEC SQL`：

- コメント `/* ... */` は Oracle のヒントも含め、その SQL Language Reference のとおりコメントであり、文のテキストには含めない。`--` から行末までも、ヒント `--+` も含めコメントとする（Pro\*COBOL ガイド 12.2、23 の 2.2.6 "Comments"）。ただし `END-EXEC` の後は COBOL なのでコメントではない。
- `DELETE` は表に名前を付けられる（`DELETE FROM T A WHERE A.C = :X`）。同ガイド E.18 "DELETE (Executable Embedded SQL)" の alias である。
- `sql = "oracle"`（`--sql oracle`）では、`SELECT` と `FETCH` の `INTO` にあるコロンのない名前は、データ項目であればホスト変数とする（集団項目で修飾した `GROUP.ITEM` も同じ。ガイド 4.3.2.1 "Group Items as Host Variables"）。Pro\*COBOL がそう扱うためで、Precompilers 1.8 から 26ai までのマニュアルはすべて、FIPS フラガーがこれを Oracle の拡張として挙げている（FIPS オプション）。11.1 以降の統合パーサー（`COMMON_PARSER=YES`）はこれを受け付けず、そのオプション（`--precompiler-option COMMON_PARSER=YES`、input.md を参照）を与えると拒否する。既定値は `NO`。他のプリコンパイラでは扱わない。
- Pro\*COBOL のサンプルにある次の Oracle SQL も理解します：`ROLLBACK [WORK] FORCE 'text'`（ガイド 12.2 の E.52 "ROLLBACK"、E-60 と E-61、3.13、3-19）、セッションのパラメータを指定する `ALTER SESSION SET`（SQL Language Reference 23ai 第 11 章 106 ページ）、日付・タイムスタンプ・間隔のリテラル（第 2 章 66 から 71 ページ）、`TRUE` と `FALSE` およびブール値を単独で条件にする形（第 2 章 34 から 37 ページ）、`MODEL` 句（第 19 章 41、51、52 ページ。セル代入の FOR ループと規則の ORDER BY は含まない）、副問合せの `WITH READ ONLY` と `WITH CHECK OPTION`（第 15 章 205 ページ）、各オプション付きの `CREATE SEQUENCE`（第 15 章 3 ページ）、表の `ORGANIZATION HEAP` または `INDEX`（第 15 章 53 ページ）。テスト `rollback_force_of_pro_cobol`、`alter_session_set_of_oracle`、`datetime_and_boolean_literals_of_oracle`、`sequences_and_organization_of_oracle`、`subquery_restriction_and_model_of_oracle`（crates/cobaltite-parser/tests/issues.rs）。
- `EXEC SQL INCLUDE` の登録集は、Pro\*COBOL のマニュアルの INCLUDE オプションの順に探す：プリコンパイラのカレント フォルダー、INCLUDE= のフォルダーを順に（19c、14.7.24、GUID-FEDE115B；2.3.3.2、GUID-29FE45D4）、登録集のフォルダを順に（Pro\*COBOL ではなく Cobaltite の規則）、最後に標準ファイルのディレクトリに当たる内蔵の登録集。そこではまず `.cob`（ソースファイルの既定の拡張子、"usually COB"、ガイド 12.2 と 23 の 2.3.3.1 "Filename Extensions"）を、次に任意の拡張子を探す。

解析にかかる時間は、テストに使うマシンで `parse_speed time` と `parse_speed time sql` が測ったもので、1 行あたりの µs で示します。1,000 から 30,000 行の架空の COBOL プログラムでは 37 から 44 で、以前と同じです。埋め込み SQL はこれより遅く、サブクエリの入れ子が深いほど遅くなります。`SQL.kg` では括弧の各レベルがそれぞれ自分の `%upto` と `%balancing` を持つためです：

| サブクエリの入れ子 | 1 | 2 | 3 | 4 | 5 | 6 | SQL 2,000 行 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 以前 | 176 | 318 | 481 | 663 | 873 | 1,106 | 581 |
| 現在 | 117 | 197 | 285 | 389 | 514 | 658 | 345 |

遅かった理由：すべてのリミッター（limiter）はトークンごとに試され、すべてのバランサー（balancer）もトークンごとに対の始まりと終わりを探します。その試行が先を読むことで、ほかのものにも試させます。

変えたこと：現在は、試す前に次に来るトークンを位置ごとに一度だけ見て、パーサーがそれで始まりえなければ試しません。これは、試行が読んだトークンをバランサーに知らせない場所でだけ行います：

- バランサー自身の試行の中。
- バランサーのない場所。

それ以外では、バランサーはリミッターの試行中に見つけたものを覚えていて、試さないと木が変わります（`embedded_select_with_a_subquery`）：

- バランサーは対を括弧の直前のトークンに記録し、それを閉じるものを、そのとき有効な制限の下で試します。
- `WHERE X NOT IN ( SELECT Y FROM T2 ) ORDER BY A` では、サブクエリの `%notnested ')'` がその `)` でストリームを止めるので、パーサーが `T2` を読むとき、外側の `WHERE` のバランサーはその `)` が自分の対を閉じることを見つけられません。
- 見つけるのは、`T2` で `WHERE` の `whereBoundary` を試している間（制限が効かないとき）だけで、パーサーがもう一度 `T2` を読むときのためにそれを取っておきます。
- Koopa も同じです：このような一致を取っておくことが、このプログラムに対する Koopa の修正（37fc33c、テストもこれで加わった）ですが、バランサーがなぜ自分でその `)` をもう一度見つけられないのかは、そこには書かれていません。

木は変わっていません：テスト、golden ファイルの全件、および架空の SQL（`parse_speed write-sql`）とテストのプログラムに対する `parse_speed digest` は、以前と同じ結果を出します。

バランサーが聞いている場所でルールの結果を覚えておくこと（バランサーが覚えているもの全部とリミッターの順序で区別し、その後の状態を戻す）は、木は同じでしたが遅くなりました：入れ子 6 レベルで再び使えた一致は 22% だけで、残りはバランサーが覚えているものかリミッターの順序が違っていました（6 レベルで 1 行 939 µs、SQL 2,000 行で 495）。そのため採用していません。

`END-EXEC` のない `EXEC SQL`、`EXEC CICS`、`EXEC DLI` などの `EXEC` 文は、現在は線形時間で解析します。

- 以前：そのような文（固定形式で `END-EXEC` が 72 桁目より後にある場合など）は、そのような文ごとにソースの終わりまで読まれていたため、時間がその数の 2 乗で増えていました：`END-EXEC` のない `UPDATE` を 1 つずつ含む段落 500 個、1,000 個、2,000 個でそれぞれ 10.6 s、35.9 s、138.9 s かかりました（`parse_speed time unterminated`）。
- 現在：`EXEC` 文がまず自分の `END-EXEC`（終わりにどのみち必要なもの）を先読みし、パーサーは、制限なしでバランサーにも尋ねずにキーワードやリテラルを探してソースの終わりまで見つからなかった位置を、それ以降ソースが変更されない限り覚えておきます。現在はそれぞれ 0.21 s、0.45 s、0.88 s です。
- `crates/cobaltite-parser/tests/speed.rs` のテスト `statements_without_end_exec_take_linear_time` はパーサーが読んだ回数を数えるため、マシンの負荷に左右されません。この変更がなければ失敗します（段落 100 個で 4.7 s、400 個で 79.4 s かかっていました）。

木、トークン、メッセージは変わっていません（テスト、golden ファイルの全件、およびそのようなプログラムに対する変更前後の `parse_speed dump`）。例外は 2 つで、どちらも終われない文に SQL のルールを試さなくなったためです：

- プログラムが理解できる場合、最も先まで一致したルール（`final_rule_stack`）は、その文を囲むルールになり、ソースの終わりまで読んでいた最初の `END-EXEC` のない `EXEC` の SQL のルールではなくなります。位置（`final_position`）は、プログラムが一致した最後のトークンになり、それらのルールがその後に読んだもの（最後の行の行末など）ではなくなります。
- そのような文のためにプログラムが理解できない場合、同じ理由で、エラー「Incomplete parse」はその文を囲むルールが取った最後の語（最後の `STOP RUN.` の `RUN` など）にこれらのルールとともに出て、その後のピリオドに SQL のルールとともに出ることはなくなります（テスト `place_of_a_statement_without_end_exec`）。

`check`（および `layout`、`flow`、`uses`）でリポジトリ全体を走査するとき、ファイルは CPU の数だけのスレッドで処理します。`--jobs` があればその数です。表示はスレッドの数によらず同じで、ファイルの順に出ます。

2026-12-20 にテスト用のマシン（128 CPU）で測りました。使ったのは、Micro Focus 向けの Pro\*COBOL プログラム 1,000 本、各 3,000 行の架空のリポジトリです（`parse_speed write-corpus DIR 1000 3000`）：

- 共有の copybook 104 個（レコード 100 個、段落 4 個）、`REPLACING` でコピー
- 全体で 3,004,090 行、103 MB
- `check --dialect MF --sql oracle --preprocess -I copy`

| | 時間 | CPU | メモリーのピーク |
| --- | --- | --- | --- |
| 以前、1 ファイルずつ | 9 min 21 s | 99% | 225 MB |
| `--jobs 8` | 58 s | 785% | 513 MB |
| `--jobs 32` | 16 s | 2,939% | 1.3 GB |
| `--jobs 128`（そのマシンでの既定） | 7.6 s | 9,475% | 4.1 GB |

2026-12-21 に同じコーパスで[メモリーの段](performance.md#リポジトリ全体のスキャンのメモリー2026-12-21)の後に測り直しました：`--jobs 32` 924 MB、`--jobs 128` 2.9 GB（14.4 s と 8.1 s、マシンではほかのテストが動いていました）；出力は同じです。3,000 行の 1 ファイル：`scan_mem` のピーク 30.4 MB（以前は 39.0 MB）。

- 1 スレッドで 1 ファイルに 0.48 s、1 行あたり約 160 µs かかります。そのうち解析（前処理と COPY を含む）が 0.39 s（ファイルの読み込みは 1 ms 未満）、意味モデルが 0.074 s、検査と呼び出しの単位が 0.0004 s です（100 ファイル、`check --jobs 1`）。解析の 0.39 s のうち、元からトークンを読む部分（前処理、COPY と REPLACING、トークン化）が 0.054 s、文法の照合と木の構築が 0.33 s です。
- Micro Focus では意味モデルは 1 回で 0.074 s です：仮定にすぎない規則や開かれた規則は実行時の動作のもので、分析を変えるものはありません（`run.pointers` は GnuCOBOL の値のときだけ分析に影響します）。それらの規則を除いて同じ分析をもう一度行い、依存する結果に印を付ける 2 回目は、分析を変えうる規則があるとき（COBOL 85 標準が開いたままにしている規則など）だけ行い、さらに 0.074 s かかります。1 回のうち、モデルの構築が 0.020 s、参照の解決が 0.017 s、データ項目の使用が 0.015 s、フローが 0.008 s、型が 0.004 s、その他の各段は 0.003 s 未満です。
- 文法は一度だけ作り（0.4 s、約 80 MB）、すべてのスレッドで共有します。各解析は、木に写す名前と印に自分の `Rc` を使い、スレッド間で参照カウントを共有しません：そこで `Arc` を使うと、32 スレッドで 16 s ではなく 52 s かかりました。
- 128 スレッドでの CPU 時間は 615 s、32 スレッドでは 460 s です：128 CPU は 64 コアで、各コアが 2 スレッドです。
- 各スレッドは解析中のファイルの木を持ち、3,000 行で約 20 MB（2026-12-21 の[メモリーの段](performance.md#リポジトリ全体のスキャンのメモリー2026-12-21)の前は 30 MB）なので、メモリーのピークはスレッド数とともに増えます。
- このうち 100 本のプログラム（各 3,000 行）に対する `analyze`（グラフ書き出し、docs/graph-export.md）：

  | | 時間 | CPU | メモリーのピーク | 書き出し |
  | --- | --- | --- | --- | --- |
  | 全量、`--jobs 32` | 29 s | 490% | 12.7 GB | 4.9 GB |
  | 全量、`--jobs 128` | 27 s | 1,532% | 16.8 GB | 4.9 GB |
  | `--base`、1 本を変更、`--jobs 32` | 24 s | 577% | 7.3 GB | 68 MB |
  | `--base`、1 本を変更、`--jobs 128` | 24 s | 1,685% | 11.5 GB | 68 MB |

  出力の大半は `graph.ndjson`（2.5 GB）と各ユニット（2.5 GB、1 本あたり 25 MB）です。CPU の使用は少なく、時間の大半はファイルの書き出し（128 スレッドでシステム時間 299 s）とメモリーです。増分の実行も、変更したものだけでなく全ユニットを読み直します。

- テスト `check_of_a_repository_is_the_same_with_any_number_of_threads`（apps/cobaltite-cli/tests/scan.rs）は、そのような小さいリポジトリを 1、4、32 スレッドで検査し、`tests/scan/check.txt` と比べます。

固定形式では、73 桁目から 80 桁目は識別領域で、プログラムテキストではありません。`END-EXEC` が 72 桁目を越えて続くか、すべて 72 桁目より後にあると、その文には終わりがありません。ソースはもっと長い行を読むコンパイラー向けなのかもしれません。注意だけで、ソースは以前と同じように読まれます。

- 注意はソースごとに一度出て、最初のそのような行、その行数、72 桁目より後にテキストがある行の数を示します。
- Cobaltite に伝える方法を挙げます：`--format VARIABLE`、`cobaltite.toml` の `[source]` の `format = "variable"`、または Micro Focus の指令としての `SOURCEFORMAT"VARIABLE"` で、ソースの先頭の `$SET` に書くか、ソースの外（`--directives`、`cobaltite.toml` の `[source]` の `directives`、`cobol.dir`）から与えます。後述の「ソース中のオプション」を参照してください（テスト `remark_on_end_exec_cut_at_column_72` と `end_exec_past_column_72_and_the_format_of_a_project`）。
- ほかの語は見ません。多くのプログラムでは語が 72 桁目で終わり、すぐに一連番号が始まるからです（COBOL 85 テストスイートの CM103M の `TIME-RECEIVEDCM1034.2`）。

### コピーブックを探す場所

名前にフォルダーを含まないコピーブックは、まず 1 つのフォルダーで、次にコピーブックのパス（`-I`、またはプロジェクトの `paths`）で、最後に組み込みのコピーブックの中で探します。最初にどのフォルダーを探すかは方言によります：

| | 最初に探すフォルダー |
| --- | --- |
| IBM（既定） | プログラムのフォルダーではなく、コンパイラのカレント フォルダー：プロジェクト（`cobaltite.toml`）ではプロジェクトのフォルダー（`cobol.dir` と同じ）、それ以外は Cobaltite を実行するフォルダー（Enterprise COBOL 6.1 と 6.2 の "Copy member search order"、rlcdscopc；4.2 の Programming Guide、SC23-8529-01、283、288、364 ページ："1. In the current directory 2. In the paths you specify with the -I cob2 option 3. In the paths you specify in the SYSLIB environment variable"） |
| Micro Focus | メイン ソース プログラムのフォルダー。コピーブックがコピーするコピーブックでも同じです（HHBUCHCOMP0D；Server Express 4.0 SP2 のコンパイラの章の 6.6.1「検索順序」）。`COPYSEARCH"RM-EXPANDED"` ではカレント フォルダー、次にコピーブックのパス。`COPYSEARCH"RM"`（`DIALECT"RM"` が設定します）ではカレント フォルダーだけを探します。コピーブックのパスにしかないコピーブックは拒否します。`"RM"` がそこを探すかどうかがページに書かれていないためです（GUID-FBE3DF53） |
| GnuCOBOL | コンパイラのカレント フォルダー、次に `-I`。プログラムのフォルダーではありません。cobc 3.2 の実際の動作に従います（下の "GnuCOBOL：最初に探すフォルダー" を参照） |
| その他の方言 | これまでどおりプログラムのフォルダー |
| Pro\*COBOL の `EXEC SQL INCLUDE` | カレント フォルダー：Pro\*COBOL は "searches first in the current directory, then in the directory specified by INCLUDE"（そのガイド 8.0.5 から 26 の INCLUDE オプション）。その後 INCLUDE= のフォルダーを順に、登録集のフォルダーより前に探します（[INCLUDE](input.md#procobol-include-option)）。`COPY` はコンパイラのものです。OpenESQL の `EXEC SQL INCLUDE` は `COPY` と同じように探します |

**既定の方言 IBM と GnuCOBOL では、プログラムの横にあるコピーブックは、そのフォルダーから Cobaltite を実行するか、そのフォルダーがコピーブックのパスの 1 つである場合にだけ見つかります。**

- これは変更点です。以前はすべての方言でプログラムのフォルダーを最初に探していました。
- コピーブックが見つからないか、同じ名前の組み込みのコピーブックを取ったときに、プログラムの横に同じ名前のファイルがあれば、メッセージは探したフォルダーと、そのファイルを取らなかった理由を示します。
- 取る方法も示します：そのフォルダーから Cobaltite を実行する、そのフォルダーをコピーブックのパスに加える（`-I`）、またはプログラムのフォルダーを探す方言を選ぶ（`--dialect`）。

**GnuCOBOL：最初に探すフォルダー。** Cobaltite は cobc 3.2 の実際の動作に従い、ガイドとは異なります。プログラムの実行と同じく、GnuCOBOL ではこれが基準です。

- cobc 3.2.0、2026-12-19、Linux と Windows：`main` の 1 つ上のフォルダーで `cobc -E -I lib main/T.cbl` を実行したところ、`T.cbl` の横のコピーブックは見つからず、カレント フォルダーのものが見つかりました。
- ガイドは "the folder in which the program being compiled resides" としています：OpenCOBOL 1.1 Programmers Guide の 7.1.8、GnuCOBOL Programmer's Guide 3.1 の 10.1.4 "Locating Copybooks"。

**拡張子。** 拡張子のない名前について、各方言は次の順に試します：

- GnuCOBOL：名前そのもの、次にプロジェクトの `[copybooks] extensions` で設定した拡張子（`-ext` の拡張子）、それから `.CPY`、`.CBL`、`.COB`、`.cpy`、`.cbl`、`.cob`。1 つのフォルダーですべて試してから次のフォルダーに進み、ほかの拡張子は取りません。
- IBM：語では `.cpy`、`.CPY`、`.cbl`、`.CBL`、`.cob`、`.COB`、最後に名前そのもの。1 つのフォルダーですべて試してから次のフォルダーに進み、ほかの拡張子は取りません。リテラルはファイル名そのもので、拡張子は試しません（下の "IBM：コピーブックの名前" を参照）。
- Micro Focus：`COPYEXT` の拡張子（HRCDRHCDIR27）。既定では Windows では `cbl,CPY`、UNIX では `,cbl,cpy`。
- その他の方言：書かれたとおりの名前、次にコピーブックの任意の拡張子。

`extensions` を設定しないプロジェクトでは、コピーブックの拡張子は `cpy` と `copy` ですが、`-ext` にはなりません：GnuCOBOL は `X.copy` を取りません。

GnuCOBOL の順序がガイドと異なる点は、cobc 3.2 の実際の動作に従います：

- cobc 3.2.0、2026-12-19、Linux と Windows：`T.cbl` のあるフォルダーで `cobc -E [-ext inc] -I ../lib T.cbl` を実行し、コピーブックはそのフォルダーと `../lib` に置きました。
- ガイドは同じ拡張子を同じ順序で挙げますが、名前そのものを最後に置きます：OpenCOBOL 1.1 Programmers Guide の 7.1.8 "Locating Copybooks at Compilation Time"、GnuCOBOL Programmer's Guide 3.1 の 10.1.4 "Locating Copybooks"。
- `-ext` については "Add default file extension" とだけ書いています（GnuCOBOL 3.2 マニュアルの 2.1.8）。
- Linux でも cobc 3.2.0 はガイドと同じく `.CPY` を `.cpy` より先に試しました。

**名前の大文字と小文字。** GnuCOBOL、Micro Focus と IBM はコピーブックの名前とファイル名を、Cobaltite を実行するコンピューターではなく、規則のプラットフォーム（`platform`、[semantic-rules.md](semantic-rules.md) を参照）によって比べます。

- `platform = "unix"`：名前全体を大文字と小文字を区別して比べます。拡張子も同じです。既定では `COPY x` は `X.cpy` を見つけず、Micro Focus では `COPYEXT` に挙げがない限り `COPY X` も `X.CPY` を見つけません。
- `platform = "windows"`：大文字と小文字を区別しません。そこのファイル システムと同じです。
- プラットフォームなし：両方の比べ方が同じファイルを見つける必要があり、異なればその `COPY` はエラーで、メッセージは両方を示します。
- その他の方言は名前を大文字と小文字を区別せずに比べます。

IBM は z/OS UNIX シェルについて自らこう述べています："Because UNIX is case sensitive, if your file-name is lowercase or mixed case, you must specify it as a literal"（Enterprise COBOL 6.4 Programming Guide の 440 ページ）。

GnuCOBOL の根拠：

- cobc 3.2.0、Linux、2026-12-19、`X.cpy`、`y.cpy`、`Z.CPY`、`z.cpy` のあるフォルダーで `cobc -E T.cbl` を実行したところ、`COPY x` と `COPY Y` は見つからず、`COPY z` は `z.cpy` を取りました。

Micro Focus の根拠：

- COPYEXT は、メインフレームから移行したプログラムでは "both upper and lower case extensions" を設定すると述べ、"(UNIX only)" としています（Visual COBOL 11.0 の HRCDRHCDIR27）。UNIX では名前を大文字と小文字を区別して比べます。
- UNIX での既定は `,cbl,cpy` で、小文字の拡張子です（HRCDRHCDIR27；Server Express 4.0 SP2 の cyadir）。

**FOLD-COPY-NAME。** Micro Focus では、`FOLD-COPY-NAME"UPPER"` または `"LOWER"` が、コピーブックとそのライブラリの名前を、単語でもリテラルでも、探す前にその大文字と小文字に変換します。既定は `NOFOLD-COPY-NAME` です（Visual COBOL 11.0 の HRCDRHCDIR3G；Server Express 4.0 SP2 の cyadir）。

- ハイフンなしの `FOLDCOPYNAME` も使えます。
- メインフレーム方言の `DIALECT` は `FOLDCOPYNAME"UPPER"` を設定し、`DIALECT"MF"` は `NOFOLDCOPYNAME` を設定します（HRCDRHCDIRB0 以降；HRCDRHCDIRB7）。

**IBM：コピーブックの名前。** IBM は z/OS UNIX シェルと同じくコピーブックを探します：語は大文字に変換し、リテラルは書かれたとおりです。

- "User-defined words are folded to uppercase. Literals are not folded."
- リテラルは "is used directly: as a file-name, a relative path name, or an absolute path name" なので、`COPY "MyInc"` はファイル `MyInc` だけを探します。
- 語に "an environment variable of that name is defined" なら、その値をファイル名とし、拡張子は試しません。ライブラリがあれば両者をつなげて `MYLIB/値` とします。
- それ以外の語は "searched for under the following names, in this order"：`.cpy`、`.CPY`、`.cbl`、`.CBL`、`.cob`、`.COB`、最後に名前そのもの。プロジェクトのコピーブックの拡張子は数えません：`COPY X` は `X.copy` や `X.inc` を取りません。
- 出典：Enterprise COBOL 6.4 Programming Guide の 440 ページ "Compiling in the z/OS UNIX shell" の COPY 文、および 283 ページの "text-name"。その Language Reference の "Copy member search order" は、これらの名前を "a z/OS UNIX directory" で試すので、1 つのフォルダーを終えてから次に進みます。

**ライブラリ。** IBM では、`COPY X OF LIB`（または `IN LIB`）のライブラリは z/OS UNIX シェルと同じくフォルダーを示し、探すのはそのフォルダーだけです。フォルダーを示さなければ、その `COPY` はエラーです。

- 語は環境変数で、変数名は大文字です。その値はライブラリのフォルダーで、複数なら `PATH` と同じように区切ります（`:`、Windows では `;`）。
- リテラル `COPY X OF "lib"` はそのフォルダー自体で、カレント フォルダーからの相対パスです。
- コピーブックのパスは探しません：それは "COPY statements in which you have not coded an explicit library-name" のためのものです。
- 変数が設定されていなければエラーです："If the environment variable is not set, an error occurs"。
- 出典：Enterprise COBOL 6.4 Programming Guide の 440 ページ "Compiling in the z/OS UNIX shell" の COPY 文、および 283 ページの "library-name"。

その他の方言では、ライブラリは探す各フォルダーの下にある同じ名前のフォルダーです。

## プログラムの実行

`cobaltite run` は、サポートしていないものを含むプログラムを拒否（エラーに）します。既定の `--dialect IBM`、`--dialect MF`、`--dialect GC`、`--dialect ISO:1985` の規則に従い、その他の方言は拒否します。

- IBM と Micro Focus の規則はそれぞれのマニュアルによるもので、GnuCOBOL の規則は cobc 3.2 が既定の構成で行うものです。規格については[前述](#方言とバージョン)の ¹¹ を参照してください。
- `--dialect RM` には RM/COBOL の記憶の規則と、実行の規則 63 のうちマニュアルによる 36 があります（[RM-run.toml](../../crates/cobaltite-rules/rules/RM-run.toml)）。中間結果が何桁を保つかなど、残りはマニュアルにないため、そのプログラムはこれらの規則の名前とともに拒否されます。
- `--dialect HITACHI` と `--dialect FUJITSU` には、それぞれマニュアルによる実行の規則 `run.communication` が 1 つあります（[HITACHI-run.toml](../../crates/cobaltite-rules/rules/HITACHI-run.toml)、[FUJITSU-run.toml](../../crates/cobaltite-rules/rules/FUJITSU-run.toml)）。どちらにも標準の通信モジュールはありません。Hitachi の `CD`、`SEND`、`RECEIVE` は OpenTP1 のもので、まだ実行されません。ほかの規則はまだ分からないため、そのプログラムはこれらの規則の名前とともに拒否されます。

IBM と GnuCOBOL が異なる点は [run.rs](../../crates/cobaltite-rules/src/run.rs) に一覧があります。無効な数値と範囲外の添字は、どちらでもエラーでプログラムを終了させます。`USING` または `GIVING` のファイルが読み書きできない場合も同様です。開けない場合に限り、GnuCOBOL はそのファイルを除外し、`SORT-RETURN` に 16 を入れます。

`--input` を付けると、入力はそれを記述したファイルから来ます。[input.md](input.md) を参照してください。そこに書かれていないものはエラーです。`--input` がない場合、与えられたソースにないプログラムの `CALL` も、`ON EXCEPTION` がない限りエラーです。

### BY VALUE と RETURNING

これは規則 `by-value` です。IBM のマニュアルや cobc が未定義のままにしている点は推測しません：プログラムは拒否されるか、`CALL` の時点でエラーで終了します。

| | IBM、その Language Reference による | GnuCOBOL、cobc 3.2 の動作 |
| --- | --- | --- |
| `BY VALUE` | 2 進項目、`COMP-1`、`COMP-2`、1 文字（国別文字も含む）、`LENGTH OF`、9 桁までの整数は 4 バイトとして、浮動小数点定数は `COMP-2` として | 任意の数値を、小数点を除いた 8 バイトの整数として：-1.25 は -125 として渡される。`COMP-3` と `DISPLAY` の項目では、そのうち最後の 4 バイトだけが使われる。`COMP-1` と `COMP-2` はそのまま。その他の項目は `BY CONTENT` で渡される |
| パラメータ | 同じく `BY VALUE` で、大きさと種類が同じもの | 同じく `BY VALUE` で、`COMP-5`（短くてもよい）、または同じ `COMP-1` か `COMP-2` |
| `BY REFERENCE` または `BY CONTENT` の数字定数 | 拒否 | 4 バイトの `COMP-5` 項目。小数部がある場合や大きい場合は 8 バイト |
| `CALL ... RETURNING` | 相手のプログラムの見出しの `RETURNING` の後の項目。同じ記述が必要 | 相手のプログラムの `RETURN-CODE` |
| 見出しの `RETURNING` | 呼び出されるプログラムで、入れ子でないもの | 拒否：cobc はその項目に記憶域を割り当てず、使うとクラッシュする |

RM/COBOL について（`by-value = "giving-by-reference"`、RM/COBOL 12 の Language Reference Manual の 189-191 ページと 283 ページ）：`BY VALUE` はありません。`CALL` と見出しの `GIVING` または `RETURNING` は、`USING` の後のもう一つの `BY REFERENCE` の引数です。見出しでは `USING` の前にも書け、その項目は `LINKAGE SECTION` のレベル 01 か 77 で、`REDEFINES` のないものです。`CALL` の `USING` の引数が少なくても、項目は `GIVING` の項目に渡ります。見出しに `GIVING` がなければ `CALL` の項目は変わらず、`CALL` になければ見出しの項目は `ADDRESS OF` の作用対象にしかならず、それは `NULL` です。インタプリタとコンパイルしたプログラムでテストしています（`apps/cobaltite-cli/tests/compile` の `giving-rm`）。Java は RM/COBOL を拒否します。

Micro Focus については、その Language Reference によります：

- システム領域はアドレスの大きさを持ちます：4 バイト、またはアドレスが 8 バイトの規則では 8 バイトです。どちらの大きさも、インタプリタとコンパイルしたプログラムでテストしています（`apps/cobaltite-cli/tests/compile` の `giving-address-mf` と `giving-address-8-mf`。後者はアドレスが 8 バイトの規則を使います）。
- `BY VALUE` は数字定数、`ZERO`、`LENGTH OF` を、システム領域のバイト数の符号付き `COMP-5` として、小数点を除いて渡します。パラメータはその大きさの 2 進項目で、用途と PICTURE は任意です。後に `SIZE` があれば、数字定数はそのバイト数を持ちます。バイト数は 1 から領域の大きさまでです。
- 2 進項目は `COMP-5` として渡します。パラメータは用途を除いて同じ記述を持ち、用途は `BINARY`、`COMP`、`COMP-4`、`COMP-5`、`COMP-X` のいずれかでよく、バイトはその順序で入れられます。
- その他の項目と、システム領域の大きさまでの定数は、そのまま、同じ記述を持つパラメータに渡されます。英数字定数と国別定数は、さらに 8 文字未満でなければなりません。
- 浮動小数点の項目、それより大きい項目、および項目の一部は拒否されます。
- `BY REFERENCE` または `BY CONTENT` で渡される数字定数は、小数点を除いた 32 ビットの整数です：負でなければ `COMP-X`、負なら `COMP` になります。パラメータは同じ記述でなければなりません。アドレスが 8 バイトでも同じです：Visual COBOL と Enterprise Developer 4.0 から 11.0 の HRLHLHPDF804 ではこの文に条件がなく、隣の `BY VALUE` についての文は 32 ビットと 64 ビットを区別しています。Visual COBOL と Enterprise Developer 3.0、Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 では、そこに数字定数はまったく使えません。
- NetCOBOL には `CALL` の引数に数字定数がありません（その Language Reference の 6.4.6、構文規則 8、V11.0 から V12.2。V10.2 の COBOL文法書の 262 ページと V10.5 の 264 ページも同じ規則です）。そのため NetCOBOL はそこで拒否されます。COBOL2002 は数字定数を `BY VALUE` と `BY CONTENT` で 4 バイトの 2 進数として渡し、`BY REFERENCE` では定数を取りません（拡張仕様編の 25.4.5、使用の手引 手引編の 17.1.3）。`BY CONTENT` ではパラメータと比べます（[下記](#constants-as-arguments-of-call-in-cobol2002)）。
- `GOBACK` と `EXIT PROGRAM` は、整数、システム領域の大きさを持つ項目、または項目の `ADDRESS OF` を伴う `GIVING` または `RETURNING` を持つことができます。その値はシステム領域に入り、プログラム自身の `RETURN-CODE` はそのまま残ります。この句がない場合、システム領域には `RETURN-CODE` が、その大きさの `COMP-5` への `MOVE` と同じように入ります。それより小さい項目は拒否されます：Visual COBOL と Enterprise Developer 3.0 から 11.0、および Net Express 3.0 から 4.0 と Server Express 2.0 の EXIT と STOP（HRLHLHPDF907、HRLHLHPDFC06）は、領域に必要な文字位置を持つ項目を求めています。値が領域より小さくてもよいこと（HRLHLHPDF804）は、そのとき領域の残りに何が入るかを示していません。
- `CALL ... GIVING`（または `RETURNING`。`INTO` の有無は問わない）は、相手のプログラムの見出しに `RETURNING` がない場合、システム領域の大きさを持つ項目を必要とし、領域のバイトを受け取ります。`GIVING` がない場合、`RETURN-CODE` は、その大きさの `COMP-5` の `MOVE` として領域を受け取ります。プログラムが戻ったとき、その項目は返されたものの型と用途を持つ必要があります：整数または `RETURN-CODE` については `COMP-5`、`ADDRESS OF` については `USAGE POINTER`、それ以外は `GIVING` の後の項目の型と用途です。数値については用途だけが問題になります。そうでなければ実行はエラーで止まります。`COMP-5` と `COMP-X` はバイトの順序で区別するので、上位バイトが先にあるマシンではできません。数値でない項目は拒否されます：HRLHLHPDF804 は返されたものの型を持つとしていますが、`DIALECT"RM"` を使わない RM/COBOL プログラムについてのページ（Visual COBOL 8.0 の GUID-DE0AF376）は数値でなければならないとしており、ここにあるほかのページはそれ以上を述べていません。`RETURNING` を持つプログラムについては IBM と同じです。
- `CALL ... GIVING ADDRESS OF` は、`LINKAGE SECTION` のレコードのアドレスを、システム領域にあるものに設定します。それはアドレスでなければなりません。
- Java への変換は、システム領域を通してこれらすべてを与え、受け取ります。ただし、整数でないもの（`GIVING` の後の英数字項目など）から `RETURN-CODE` を得ることは拒否します。

`RETURNING` を使うと、`RETURN-CODE` は `CALL` によって変わりません。相手のプログラムが返すものは、そのプログラムが設定するまでは `LOW-VALUES` です。IBM のマニュアルがこれを未定義としているためです。`OMITTED` のパラメータを使うことはエラーです。`IF X OMITTED` でそれを調べることはサポートしておらず、`CALL` の `SIZE` と `UNSIGNED` もサポートしていません。

`SORT` は、キーが同じレコードおよび出現の順序を常に保ちます。cobc 3.2 は表についてはそうせず、`DUPLICATES` があっても同様です。プログラムの二つの `SORT` が同じ作業ファイルを使い、二つ目にだけ `COLLATING SEQUENCE` がある場合、cobc はそれを両方に使います。

次の行に続く定数は、72 桁目までのすべての空白を含みます。エディタが空白を取り除いたためにファイルにそれがない場合でも同様です。VARIABLE 形式では cobc 3.2 と同じく 250 桁目です。その後のテキストはプログラムテキストではなく、GC は無視し、その他の方言は拒否します（[input.md](input.md#ソースのエンコーディング)）。`REPLACING` と `REPLACE` は、IBM のマニュアルに従い、`D` がないものとしてデバッグ行の語を見つけます。GnuCOBOL 以外のすべての方言でも同様です：cobc 3.2 ではこれらの行は注記です。`cobaltite run` と `java` は、プログラムが `WITH DEBUGGING MODE` であればそれらを実行します。cobc では、この句はファイル内でその後に続くすべてのプログラムにも適用されます。`REPLACING` と `REPLACE` が比較する原文では、規格（4.2.1、分離符）と Micro Focus の言語リファレンスのとおり、ハイフンは分離符ではありません：`==AB1234==` は `AB1234-NAME` の中では一致しません。かっことコロンは分離符なので、Micro Focus の部分語置換の例のとおり、`==(TAG)==` のような仮原文は `(TAG)-WEEK` の中で一致します。IBM も同じです："parenthesis can also be used as delimiters, as in (TAG)"（Enterprise COBOL 6.4 Language Reference、SC27-8713-03、693-694 ページ）。そのため IBM 方言でも、`(TAG)-ERR-NO` は `REPLACING ==(TAG)== BY ==X==` で `X-ERR-NO` になります（テスト `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694`）。登録集原文では、部分語置換のためにコロンで囲んだプレースホルダー（`:TAG:-NAME` の `:TAG:`）を置けます（Visual COBOL 11.0 の HRLHLHCOMP02、"The COPY Statement"）：語の一部として扱い、段落名でも同様です（`:TAG:-SQL-ERROR-00.`）。単独で置いた場合は（`:CLAUSES:`）、REPLACING がそこに入れるテキストとして扱います（テスト `placeholder_paragraph_names` と `issue_66_and_54_replacing`、crates/cobaltite-parser/tests/issues.rs）。

`REPLACING` と `REPLACE` は文字ごとに原文を照合し、1 つの文字の 2 つのコードは 2 つの文字です（T0281）。
- 例：Shift_JIS の ≒ は X'8790'（NEC 13 区）と X'81E0'（JIS X 0208）、纊 は X'ED40' と X'FA5C' です。デコードすると各組は Unicode の 1 文字になるので、読み込み時にこうした文字のコードを保持し、一方のコードを含む仮原文・語・定数は、もう一方のコードを含む登録集原文と一致しません。`LEADING` と `TRAILING` も同様です。
- Micro Focus：COPY（HRLHLHCOMP02）と REPLACE（HRLHLHCOMP03）は "if, and only if, ... equal, character for character" のときだけ一致し、1 つの文字の 2 つの表現は等価とみなされません（HRLHLHDBCS01S007）。IBM Enterprise COBOL 6.4 言語リファレンス p.702 も同じです。調査記録は [evidence.md](evidence.md#two-code-characters) にあります。
- ファイルから読み込まれていないテキスト（エディタ）は Unicode の文字しか持たず、異なるエンコーディングで読み込んだファイルのコードは比較できません：その場合はテキストで判断します。
- テスト：crates/cobaltite-parser/tests/two_codes.rs。

利用者語と定数の比較も、この 2 つのコードを区別します（T0281）。
- 名前：データ名、条件名、ファイル名、段落名と節名で、こうした文字のコードだけが異なるものは 2 つの名前です。参照は同じコードで書かれた定義を見つけます。修飾語（`OF`、`IN`）も同じコードで書かれた集団・ファイル・節を見つけます。そのコードの定義がない参照は未定義で、メッセージは同じ文字で別のコードの名前があることを伝えます（HRLHLHDBCS01S007）。
- 定数はソースのコードを保持するので（T0276）、比較条件、`88 VALUE ... THRU`、`EVALUATE` はバイトを比較します：DBCS 定数 `G"..."` はコードの 2 進値で（HRLHLHDBCS0ZU902）、英数字定数は既定の照合順序で（HRLHLHPDF60C）。こうした文字を含む DBCS 定数は、どちらのコードでも DBCS 定数です。
- こうした文字を含む国別定数は拒否します：変換表が示されていないためです（HRLHLHCLANU014F003、テスト `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`）。
- テスト：crates/cobaltite-interp/tests/two_code_comparisons.rs。

`USE FOR DEBUGGING` を持つ節は、`--debugging` を付けた場合にだけ実行されます。GnuCOBOL の `COB_SET_DEBUG=1`、IBM の実行時オプション `DEBUG` に相当します。`cobaltite java` はこれらの節を省きます。Java にはそのようなスイッチがないためです。`DEBUG-ITEM` が持つ内容は規則 `debug-item` です。IBM のマニュアルは、`DEBUG-LINE` が行をどのように持つか、`DEBUG-CONTENTS` の長さがどれだけかを示していません。ここでは行を前ゼロ付きで入れ、`DEBUG-CONTENTS` には 30 文字を入れます。次の場合には cobc 3.2 の動作に従いません。誤りに違いないためです：

- cobc では `LENGTH OF DEBUG-ITEM` が常に 86 で、ある項目について `DEBUG-CONTENTS` がそれより長い場合も同様です。
- `DEBUG-SUB-1` から `DEBUG-SUB-3` と `DEBUG-NAME` の修飾語は、`PERFORM` の中の項目についても設定されます。cobc はそれらを省くか、前の文の添字を入れます。添字がない場合は空白で、`DISPLAY` はそれをそのまま空白として表示します。
- 節がデバッグ用の節の外にある段落を実行した場合、次回も `DEBUG-LINE` は文そのものの行です。cobc ではその段落の中の行になります。
- `ON SIZE ERROR` その他の句は、文そのものに従います。cobc ではデバッグ用の節の中のエラーもそれらに数えられます。
- `WRITE` と `DELETE` の `INVALID KEY` 句の中の文は、他の場所と同じように数えられます。

`DEBUG-SUB-1` と `DEBUG-CONTENTS` は文の後で取得されます。文が自分の添字を変えてそれが表の範囲外になった場合、たとえば `MOVE T (I) TO I` でそうなりうる場合、プログラムはエラーで終了します。

文字は IBM でも ASCII です。したがって `COLLATING SEQUENCE` がない場合の順序は ASCII のものであり、`ALPHABET` 句の数値は ASCII 文字の番号です。

国別項目（`USAGE NATIONAL`、`N"…"`、`NX"…"`、`GROUP-USAGE NATIONAL`）は IBM の規則でだけ実行され、マニュアルのとおり、先頭バイトが先の UTF-16 で表されます。その他の文字は国別文字に変換されるときに UTF-8 とみなされ、再び UTF-8 に戻ります：ASCII と、UTF-8 のソースの定数はもともと UTF-8 です。したがって、EBCDIC のコードページでは 1 バイトである 1 文字が、英数字項目の数バイトを占めることがあります。

- 有効な UTF-8 でないテキストと、サロゲートペアの片方は、プログラムをエラーで終了させます。定数の場合は拒否されます。メインフレームではコードページに依存する置換文字になります。
- `NATIONAL-OF` と `DISPLAY-OF` の第 2 引数は 1208（UTF-8）だけです。
- `DISPLAY` は国別文字を UTF-16 のままで書き出します。マニュアルのとおり、`UPON CONSOLE` の場合だけ変換します。`ACCEPT` は `FROM CONSOLE` の場合に変換し、その他の装置からの場合は拒否されます。
- ソースに `NSYMBOL` がない場合、`USAGE` のない `PIC N` は IBM では国別です。IBM の既定は `NSYMBOL(NATIONAL)` だからです。Micro Focus では DBCS です。そこでは `NSYMBOL"DBCS"` が既定だからです（Visual COBOL 8.0、HRCDRHCDIR8A）。`N"…"` 定数も同様です。
- `HIGH-VALUE` は `NX"FFFF"` です。`PROGRAM COLLATING SEQUENCE` を持つプログラムでは、これと `LOW-VALUE` を国別文字とともに使うと拒否されます。それは国別文字の比較には影響しません。

拒否されるもの：国別文字に対する `ORD`、`SUBSTITUTE`、`CONCATENATE`、`STORED-CHAR-LENGTH`、`HEX-TO-CHAR`、`BIT-TO-CHAR`、`LINE SEQUENTIAL` ファイルと報告書の中の国別項目、および符号付きの国別数字項目に対する `STRING`、`UNSTRING`、`INSPECT`。`USAGE DISPLAY-1` の項目はコードページがわかりません。したがって、長さがそれ以下の他の項目への転記、同じ長さの場合の比較、および集団項目、ファイル、`CALL` の中での使用しかできません：`VALUE`、`DISPLAY`、空白、`G"…"` などの定数は拒否されます。`PIC U` の項目も拒否されます。

GnuCOBOL ではこれらすべてが拒否されます：cobc 3.2 はその国別項目が未完成であると警告し、他の項目からの `MOVE` では 1 バイトの文字を入れますが、`N"…"` からは 2 バイトの文字を入れます。

#### 他の方言の国別項目と DBCS 項目

NetCOBOL と COBOL2002 のマニュアルは、国別項目がどのエンコードをとるかを述べています：翻訳オプションが Shift_JIS と UTF-16（NetCOBOL では UTF-32 も）から選ぶので、プログラムだけではわかりません。Cobaltite はどれも実行しません：`cobaltite run` は NetCOBOL と COBOL2002 のプログラムを丸ごと拒否し（`FUJITSU-run.toml`、`HITACHI-run.toml`）、ACUCOBOL-GT、RM/COBOL、1985 年の規格には国別項目がありません。探した記録は [evidence.md](evidence.md#national-items-of-other-dialects) にあります。

これらの方言のプログラムが、規則ファイルでプログラム実行の規則を補ったために国別項目や DBCS 項目まで進んだときは、拒否のメッセージがその方言のどの規則が欠けているかを述べます（`crates/cobaltite-ir/src/national.rs`、テストは `crates/cobaltite-interp/tests/national.rs`）：

- NetCOBOL：`ENCODING` 句またはオプション `ENCODE`、およびその既定値を決めるプラットフォーム。Cobaltite の規則にはどちらもありません。
- COBOL2002：オプション `-UniObjGen`（と `-UniEndian`）。指定しないときの国別の空白は例でしかわかりません。
- ILE COBOL（構文 `ILE`）：オプション `NTLCCSID`、`NATIONAL`、`NTLPADCHAR`。Cobaltite には ILE COBOL の規則がありません。
- ACUCOBOL-GT（構文 `ACU`）、RM/COBOL 12、1985 年の規格：国別項目も DBCS 項目もありません。ページは下にあります。2002 年以降の規格はエンコードを実装者にゆだねます。

NetCOBOL（Fujitsu）：

- `PIC N` は `USAGE DISPLAY` だけの国別項目で、`USAGE NATIONAL` はありません（Language Reference 12.2、5.4.9、p. 167）。定数は `N"…"`、`NC"…"`、`NX"…"` です（1.2.3.4、pp. 13–14）。
- `ENCODING` 句は項目に SJIS（1 文字 2 バイト）、UTF16（2）、UTF32（4）を、リトルエンディアンかビッグエンディアンで与えます（5.4.4、pp. 159–160；ALPHABET、4.2.3.4、p. 96）。
- この句がなければ翻訳オプション `ENCODE` が決めます。省略値は Windows では ENCODE(SJIS,SJIS) で国別項目は Shift_JIS（ユーザーズガイド V13.0 Windows、6.2.3、p. 67）、Linux(64) では ENCODE(UTF8,UTF16,LE) で UTF-16LE です（ユーザーズガイド V12.2 Linux(64)、6.2.3、p. 60）。オプションがバイト順を指定しなければシステムのバイト順に従います（A.3.14、p. 690）。V11 より前はオプション RCS が選んでいました（A.3.42、p. 704）。
- 国別の空白は Shift_JIS では NX"8140"、Unicode では NX"3000" または NX"00003000"、EUC では NX"A1A1"、EBCDIC-JEF では NX"4040" です（ユーザーズガイド V13.0、M.4.1、p. 958）。NSPCOMP(ASP) では 1 バイトの空白 2 つ（UTF-32 では 4 つ）と等しく比較されます（A.3.36、p. 701）。
- エンコードの異なる項目どうしは比較も転記もできず、`MOVE CONV` が変換します（ユーザーズガイド V13.0、6.3.1 と 6.3.2、pp. 71–72；Language Reference 12.2、6.3.4、p. 259）。

COBOL2002（Hitachi）：

- `PIC N` は暗黙に `USAGE NATIONAL` の日本語項目で、1 文字 2 バイトです（言語 拡張仕様編 04-70、1.6.4 と 1.6.5、pp. 42–44）。
- 既定は Shift_JIS です。翻訳オプション `-UniObjGen` では UTF-16 で、`-UniEndian` が指定しなければ AIX ではビッグエンディアン、Linux ではリトルエンディアンです（1.2、p. 30；使用の手引 手引編 3021-3-602-50、27.1.1 と表 27-2、pp. 621–627）。Linux では `-UniObjGen` が必須で、実行時には `CBLLANG=UNICODE` と `CBLUNIENDIAN` がそれに合っていなければなりません（表 27-3、p. 629）。
- `-UniObjGen` では国別の `SPACE` は U+3000、`ZERO` は U+FF10 です（1.2.1 と表 1-1、pp. 30–33）。
- ◐ 指定しない場合、空白を示すのは例だけです：24.3.5（pp. 467–468）では `PIC N(2) VALUE SPACE` は X'20' を 4 つ持ち、転記と比較も X'20' で補います。`-JPN,V3JPNSpace` ではこの三つとも X'8140' です。AIX の EUC 環境での `PIC N` のエンコードはどのページにもありません（25.5.1 は関数だけを挙げます）。

その他：

- ILE COBOL（IBM i 7.3）。Cobaltite に独自の規則はありません：`USAGE NATIONAL` は UCS-2 で、`NTLCCSID` が 1200 などの別の値を指定しなければ CCSID 13488 です（Language Reference、pp. 7–8 と 10–11）。`PIC N` は PROCESS オプション `NATIONAL` がなければ DBCS（`DISPLAY-1`）で、`N"…"` は `NATIONALPICNLIT` があるときだけ国別定数です（pp. 11 と 34）。`SPACE` は NX"0020" ですが、比較の補充は既定で NX"3000" で、`NTLPADCHAR` が変えます（pp. 34 と 240）。
- ACUCOBOL-GT 8.1.3：国別項目はありません。PICTURE は五つの項類のどれかを与え、国別はその中にありません（Reference Manual、p. 5-52）。`NATIONAL` と `NATIONAL-EDITED` は予約語にすぎません（Appendices、pp. B-10–B-11）。2 バイト文字は英数字項目に入れ、CODE_SYSTEM が `ACCEPT` と `DISPLAY` にそのコード系（SJC、EUC、BIG5、KSC、GB、DBC；p. H-44）を、`LC_ALL` が Windows でロケールを伝えます（p. H-107）。extend 10.1 はプログラムのすべてのデータに対する COBOL_CHARACTER_SET（OEM、ANSI、UTF-8 またはコードページ）を加えました（リリースノート、ECN-4363）。
- RM/COBOL 12：国別項目はありません：項類は五つで（Language Reference、p. 124）、`USAGE NATIONAL` もありません（p. 140）。DBCS 文字は UNIX の端末上だけにあり、`TERM-ATTR DBCS-CHARACTERS` で指定し、既定では先行バイトはありません（User's Guide、p. 374）。
- ISO 2002 と 2014：国別符号化文字集合とそのエンコードは処理系が決めます。どの文字も同じバイト数で、英数字の文字より少なくはありません（FCD 1989:2001 と 2009 年の CD 1.2、8.1.1）。規格だけのプログラムでは国別項目のエンコードは決まりません。

`PIC U` と IBM の DBCS 項目のコードページ：

- `reference/` のマニュアルの中で `PIC U` があるのは Enterprise COBOL 6.4 と、Visual COBOL と Enterprise Developer 6.0 からの Micro Focus です（[Micro Focus](#utf-8-items-of-micro-focus) を参照）。IBM の `PIC U` は CODEPAGE にかかわらず常に UTF-8、CCSID 1208 です（Language Reference 6.4、pp. 7–8；Programming Guide 6.4、p. 353）。上の方言にはどれもありません。
- IBM の `PIC U` 項目と `U"…"` 定数は、これらのページを挙げて拒否します：実行時には三つの形、つまり 1 文字 4 バイトで UTF-8 の空白で埋める `PIC U(n)`（p. 176）、`BYTE-LENGTH`（p. 207）、`DYNAMIC LENGTH`（p. 195）のどれもなく、それらの転記、比較、関数もありません。IBM と Micro Focus 以外の方言では、この二つにだけある項目として拒否します。
- IBM の DBCS 項目（`USAGE DISPLAY-1`）は CODEPAGE の CCSID の DBCS 部分にあり、その CCSID は表 47 の混合 EBCDIC コードページ 930、939、1390、1399、5026、5035、933、1364、935、1388、937 のどれかでなければなりません。既定の 1140 には DBCS 部分がありません（Programming Guide 6.4、pp. 353–354）。Cobaltite は IBM のプログラムを ASCII で実行するので、上の DBCS 項目の拒否はそのままです。

#### Micro Focus の国別項目と DBCS 項目

Micro Focus でも国別項目は次の理由で拒否されます。指令 `DBCS` のもとの DBCS 項目はサポートします（後述）。国別項目についてそのマニュアルが述べていること：

- `USAGE NATIONAL` は UTF-16 です（6.0 以降の HRLHLHPDF40Q；HHNLCHUNIC01）。バイト順はマシンのもので、Intel では下位バイトが先です。ただし指令 `UNICODE"PORTABLE"` を指定した場合は除きます（HHNLCHUNIC03；HRCDRHCDIR8B）。これらの項目は拒否するので、`UNICODE"PORTABLE"` はここでは何も変えません。`NX"…"` はコード単位を上位バイトから与えます（HHNLCHUNIC05）。
- `N"…"` は実行時にロケールのコードページから UTF-16 に変換されます（HHNLCHUNIC02）。既定の `NSYMBOL"DBCS"` ではこれは DBCS リテラルで、`USAGE` のない `PIC N` は DBCS です（HRCDRHCDIR8A）。
- 国別の `SPACE` は `NX"0020"`、`HIGH-VALUE` は `NX"FFFF"`、`QUOTE` は `NX"0022"` です（HRLHLHCLANU014F004、6.0 以降）。右寄せの項目は `NX"0020"` で埋められます（HRLHLHPDF40B）。`NATIONAL"2"` は `USAGE NATIONAL` の数字項目と編集項目を許し、既定は `NATIONAL"1"` です（GUID-485FD903）。

どの版も述べていないこと：

- 国別項目をどう表示し受け取るか（HRLHLHPDF80D、HRLHLHPDF801）。
- どう比較するか、どの照合順序で、英数字項目とどう比較するか（HRLHLHPDF60A、HRLHLHPDF60C）。
- `MOVE` で英数字項目と数字がどう国別になるか。4.0 まではその `MOVE` は許されず、変換もありません。5.0 以降は HRLHLHPDFA02 の表がそれを許しますが、どう変換するかを述べる規則はありません。
- 国別項目の `ZERO` と `LOW-VALUE` は示されていません。
- `PIC N` が何であるかについて二つのページが食い違います：USAGE（HRLHLHPDF40Q）は国別とし、HRLHLHCLANU950 は `DISPLAY-1` とします。これは `NSYMBOL` が決めます。

国別項目どうしの転記だけなら実行できますが、プログラムはそれを表示も比較もできません。

調べたのは Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語マニュアル（Programmer's Guide の Unicode のページ HHNLCHUNIC01 から 05、5.0、8.0、11.0 の指令 `NATIONAL`、`NSYMBOL`、`UNICODE`、`NCHAR`、`DBCS` を含む）、Net Express 3.0 から 4.0、Server Express 1.0 から 5.0、Object COBOL 4.1 です。国別リテラルと `USAGE NATIONAL` を持つのは Net Express 4.0 が最初で、それより前の版には `NATIONAL-OF`、`DISPLAY-OF`、`CHAR-NATIONAL` しかありません。

<a id="utf-8-items-of-micro-focus"></a>

Micro Focus の UTF-8 項目（`PIC U`、`U"…"`、`UX"…"`）は、どのレベルでも拒否します：レベル 21 未満ではその版にないため、レベル 21 からは実行時にその規則がまだないためです。IBM だけの項目ではありません（[evidence.md](evidence.md#mf-pic-u)）。

| レベル | マニュアルの記述 | Cobaltite の扱い |
| --- | --- | --- |
| 20 以下（5.0 以前。COBOL Server 2.3J は 18） | 3.0 から 5.0 の Language Reference に `PIC U`、`BYTE-LENGTH`、UTF-8 定数はない | その版にないものとして拒否：Micro Focus にあるのは 6.0（レベル `MF"21"`）から（HRLHLHPDF40G、HRCDRHCDIR4E） |
| 21（6.0、7.0）以上、および `MF` だけのとき | `PIC U`、`BYTE-LENGTH`、`U"…"`、`UX"…"`、`GROUP-USAGE UTF-8`（6.0 の新機能 GUID-60E2DD1E；PICTURE、HRLHLHPDF40G；レベル、HRCDRHCDIR4E） | 下の規則を挙げ、「not executed yet」として拒否 |
| 22（8.0）以上 | 指令 `DISPLAY-PICU`（GUID-44E3F22D、GUID-D7ABC936） | 効果なしとして受け付ける。[指令](#プログラムの動作を変えるオプション)を参照 |

- 実行時に必要な規則で、拒否のメッセージにそれぞれ挙げるもの：1 文字 4 バイトで x'20' で埋め、文字の境界で切る（UTF-8 データ、GUID-ED574236）；`BYTE-LENGTH n` はちょうど n バイト（HRLHLHPDF40G）；`VALUE` は英数字定数を変換する（HRLHLHPDF40R）；`U` と `UX` の定数は UTF-8 として検査する（GUID-03D75585）；`MOVE` は他の送り出し側を UTF-8 に変換する（HRLHLHPDFA02）；比較は UTF-8 の空白で埋め、照合順序を無視する（HRLHLHPDF60C）；`GROUP-USAGE UTF-8` は `BYTE-LENGTH` の項目だけを持つ（HRLHLHPDF40V）；`LENGTH` は文字数を数える（HRLHLHPDF70O）；`DISPLAY-PICU` は表示のために変換する（GUID-D7ABC936）。
- テスト：`micro_focus_utf8_items_from_level_21_are_refused_with_their_pages` と `micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version`（`crates/cobaltite-interp/tests/national.rs`）。

指令 `DBCS` のもとでは Language Reference の章「DBCS サポート」が適用され（HRLHLHDBCS01）、その項目をサポートします：`USAGE` のない `PIC N`（既定の `NSYMBOL"DBCS"` では DBCS、HRCDRHCDIR8A）または `USAGE DISPLAY-1` の `PIC N`、`PIC G`、そして `N"…"` と `G"…"` の定数です（HRLHLHDBCS0T、HRLHLHDBCS0W）。

どの水準の `DBCS` が適用されるか：

- `DBCS"3"` はそのすべてを、`DBCS"2"` は `PIC G` と G 定数だけを許します（HRCDRHCDIR2I）。
- 水準はプログラムが与えるか、既定のもので、Windows では `DBCS"3"`、UNIX では `NODBCS` です（HRCDRHCDIR2I）。そのため規則が `platform` を示す必要があり（semantic-rules.md を参照）、示さなければこれらの項目は拒否されます。
- UNIX では、プログラムが `DBCS` か `NODBCS` を与えない限り拒否されます。既定の方言 `DIALECT"MF"` が `DBCS"3"` を設定し（HRCDRHCDIR2P、HRCDRHCDIRB7）、そのページと食い違うためです。
- `SAA`、`VSC2"2"`、`VSC2"3"`、`MF"7"` は `DBCS"2"` を、`COBOL370`、`MF"8"` 以上、`XOPEN` は `DBCS"3"` を設定します（HRCDRHCDIR2I）。

文字と空白：

- 文字はソースのコードページのもので、`--encoding` が Shift_JIS か EUC-JP として与えます。与えなければこれらの項目は拒否されます。
- 固定形式と可変形式の桁はそのコードページのバイトで数えるので、EUC の半角カタカナは 2 桁です（FLAGEUC のメッセージ 1092、HRCDRHCDIRCH；HRLHLHINTR01U999）。IBM と GC も同じです（[input.md](input.md#ソースのエンコーディング)）。
- `DBSPACE`（`MF"7"` より上で既定）では、DBCS の空白はシフト JIS で X'8140'、EUC で X'A1A1' です（HRLHLHEDBC0N）。`NODBSPACE` では x"2020" です（HRCDRHCDIR2J）。
- `DBSPACE"MIXED"` は受け付けます（T0228 から）。`DBSPACE` の一形式なので、DBCS 空白と埋め方は `DBSPACE` と同じです。独自の規則は `SPACE` との比較だけです（HRCDRHCDIR2J）。
  - `IF`、`EVALUATE`、`PERFORM UNTIL` での、データ項目と `SPACE` の等しい・等しくないの比較はページのとおりです。PIC G または N の項目は、2 バイトの各組が 2 バイトの空白か 1 バイトの空白 2 つなら `SPACE` と等しくなります。英数字項目（集団項目と部分参照も）は、1 バイトの空白と 2 バイトの空白だけなら `SPACE` と等しくなります。2 バイトの空白はどのバイト位置でもよく、項目の長さの中に収まる必要があります。
  - 長さの違う 2 つのデータ項目は、短い方の長さの中で違いがなく、長い方の残りが上の規則で `SPACE` と等しければ等しくなります。
  - ページはほかの比較を挙げていません：大小（`<`、`>`、`THRU`）、定数、レベル 88、`SEARCH`、ほかの表意定数です。これらは一般の規則のまま実行します。ページの規則では等しく、一般の規則では等しくなく、そのため関係の結果が等しい場合と変わるところだけ、HRCDRHCDIR2J を示すメッセージでプログラムを止めます。
    - X = x"208140208140" のとき、`X >= SPACE`、`SPACE <= X`、`WHEN SPACE THRU "Z"` は実行し、`X > SPACE` と `X <= SPACE` は止めます。
    - `SEARCH ALL` と逐次の `SEARCH` も同じ規則です。`SEARCH ALL` が表を二分するときの大小もそうです。
  - ページの英数字に当たるのは字類が英数字のものだけです：PIC X の項目、集団項目、部分参照。PIC A と英数字編集項目は一般の規則のまま実行し、上と同じく結果が違うところでだけ止めます。
  - 拒否：`CHARSET"EBCDIC"` との組み合わせ（順序を問わず。ページが動作は不定としています）、これより後に依存関係で `DBSPACE` を設定する指令（`NCHAR"2"`、`SAA` など。規則が残るかをどのページも示さないため）、ソースのコードページが与えられていないときのこれらの比較（システムの 2 バイトの空白がそれで決まるため）。後の `DBSPACE` と `NODBSPACE` は規則を解除します。
  - インタプリタ、コンパイルしたプログラム（`cbl_compare_mixed`）、Java（独自の実装 `Cobol.compareMixed`）は同じ結果です。テスト：cobaltite-runtime の `mixed_spaces_hrcdrhcdir2j`、options.rs の `micro_focus_dbspace_mixed_hrcdrhcdir2j`、interp micro_focus_dbcs.rs の `dbspace_mixed_comparisons_hrcdrhcdir2j` と `dbspace_mixed_refusals_hrcdrhcdir2j`、cobaltite-java micro_focus.rs の `dbspace_mixed_hrcdrhcdir2j`、コンパイルするプログラム `dbspace-mixed-mf.cbl`。

文が DBCS 項目に対して行うこと：

- `MOVE`：DBCS 項目は英数字項目、英字項目と混ぜられ、バイトはそのまま、DBCS の受け側は DBCS の空白で埋められます（HRLHLHDBCS16）。拒否されるもの：奇数バイトの埋め、DBCS 以外の項目への DBCS 定数の転記。
- DBCS 項目をより長い英数字項目に `MOVE` するのは `NODBSPACE` のときだけ実行し、x"20" で埋めます（[根拠](evidence.md#mf-dbcs-strictness)）。
  - `NODBSPACE` では DBCS の空白は 1 バイトの空白 2 個、x"2020" です（HRCDRHCDIR2J）。そのため HRLHLHDBCS16 の DBCS の空白と Mixed Data Items の 1 バイトの空白は同じバイトです。
  - `DBSPACE`（`MF"7"` より上の既定）では拒否します。ページ同士が矛盾し（HRLHLHDBCS16 は DBCS の空白、Mixed Data Items は 1 バイトの空白、一般の `MOVE` のページはこの `MOVE` を認めない）、メッセージはそれらを挙げます。
  - 奇数バイトの埋め、つまり DBCS の空白の半分は、示すページがないので拒否します。
  - 固定長でない送り側や受け側（部分参照、可変長）は拒否します。どれだけ埋めるかは実行時にしかわからないためです。
- DBCS 項目の `VALUE` は DBCS 定数か `SPACE` です（HRLHLHDBCS0X、HRLHLHDBCS01U777）。引用符で囲んだ定数は DBCS 文字を含んでいても英数字なので拒否します（HRLHLHDBCS01S015）。引用符の NCHAR 定数は指令 `NCHAR` のもので、`NCHAR` は `DBCS` と相互排他的です（HRCDRHCDIR4J）。
- 英数字項目を使える箇所には DBCS 項目を使えます（HRLHLHDBCS01S010）：`DISPLAY` はそのバイトを表示し、`INITIALIZE` は DBCS の空白で埋めます（HRLHLHDBCS14）。部分参照は DBCS 文字で数えます。
- 英数字定数を使える箇所には DBCS 定数を使えます（HRLHLHDBCS01S014）：`EVALUATE` では関係条件と同じく、`STOP` の後（HRLHLHDBCS18）、`CALL` の引数としてそのバイトを、表の `VALUE` で使え、`DISPLAY` はそのバイトを表示します。`ALL` を付けると表意定数になり（HRLHLHDBCS01S012）、`MOVE` と比較で使えます。`CURRENCY SIGN`、`ALPHABET`、`CLASS` には使えません（HRLHLHDBCS0P）。
- `STRING`、`UNSTRING`、`INSPECT`：一つでも字類 DBCS の項目か定数があれば、ポインタと計数以外はすべてそうでなければならず、ポインタと計数は DBCS 文字で数えます（HRLHLHDBCS19、HRLHLHDBCS1A、HRLHLHDBCS15）。このとき `SPACE` は DBCS 定数です。`UNSTRING` の各部分は `MOVE` のように転記されます（HRLHLHDBCS10）。もう一方の字類の受け側は拒否されます。その転記には HRLHLHDBCS16 が示さない埋めが要ることがあるためです。
- `INITIALIZE ... REPLACING DBCS`、`NATIONAL`、`NATIONAL-EDITED` は DBCS 項目に対するもので（HRLHLHDBCS14）、DBCS 項目は `MOVE` のように DBCS 定数、項目、`SPACE` を受け取ります。これらの範ちゅうを複数指定すると拒否されます。どれが優先するかをページが示さないためです。
- DBCS 項目のレベル 88 の項目の値は DBCS 定数か `SPACE` で、DBCS 定数を持てるのはそのような項目だけです（HRLHLHDBCS0X）。
- 比較は 2 進で、バイトによります。`PROGRAM COLLATING SEQUENCE` は関係なく、短い方の作用対象は DBCS の空白で補われます。各作用対象は DBCS 項目、集団項目、DBCS 定数、`SPACE` のいずれかです（HRLHLHDBCS0ZU902）。英数字項目や引用符の定数は拒否し、メッセージが理由を示します（HRLHLHDBCS01S015）。
- DBCS 文字を持つ `SORT` のキーも同じように比較されます（HRLHLHPDFC04）。

なお拒否されるもの：

- オペレーティングシステムを呼び出す字類条件 `DBCS`、`KANJI`、`JAPANESE`（HRLHLHDBCS0ZU903）。
- 埋め方をページが示さない DBCS 項目への `ACCEPT`（HRLHLHDBCS11）。
- `DBCSSOSI` のもとの DBCS 定数（HRCDRHCDIR8M）。
- `INIT-BY-TYPE` のもとで `VALUE` を持たない DBCS 項目（そのページに挙げられていない、GUID-FC6FFD2F）。
- どのページも説明しない `NODBCS` と `DBCS"1"`。
- コードページの DBCS 文字でない文字を含む DBCS 定数：既定の `DBCHECK` ではエラー 1048 です。`NODBCHECK` では検査されず、そのときのバイトを示すページがないので拒否します（HRCDRHCDIR2H）。

名前、編集、関数：

- DBCS 文字の `PROGRAM-ID` はほかの名前と同じように扱います（HRLHLHDBCS0L）。
- MF がもう禁止していないので、DBCS 定数は `CALL` と `CANCEL` のプログラム名（HRLHLHDBCS12、HRLHLHDBCS13）、`ASSIGN` のファイル名（HRLHLHDBCS0Q）になります：名前はその文字で、それらの文字の英数字定数と同じです。字類 DBCS の項目にある名前は拒否します。末尾の DBCS の空白が名前に含まれるかをページが示さないためです。
- `JUSTIFIED` の DBCS 項目は右から埋められ、左で切られます（HRLHLHDBCS0S）。
- `B` を含む `PIC G` は DBCS 編集項目で、各 `B` には DBCS の空白が挿入されます（HRLHLHDBCS0T）。この項目は `JUSTIFIED` にできず、`STRING` や `UNSTRING` の受け取り側にもなれません。`B` と `N` の組み合わせは、ページに `G` と `B` しかないので拒否します。
- `LENGTH` と `BYTE-LENGTH` は DBCS 定数（HRLHLHDBCS01S014）と DBCS 項目を受け付け、各国文字以外のどの字類の項目とも同じくバイトで数えます（HRLHLHPDF70O）。IBM の `LENGTH` は DBCS 項目を受け付けません（その 6.4 の Language Reference の 583 ページ）。
- ほかの関数は DBCS 定数を受け付けません。文字を 1 バイトずつ取るか 2 バイトずつ取るかをそのページが示さず、`REVERSE` や `UPPER-CASE` にはそれが必要なためです（テストは `micro_focus_dbcs.rs`）。

指令 `NCHAR"2"`（値のない `NCHAR` と `JAPANESE` も）は 2026-12-22 から受け付けます。英数字項目から NCHAR 項目への `MOVE` も実行し、空白以外の 1 バイト文字に出会ったときだけプログラムを止めます。どの版のマニュアルにも「対応する 2 バイト文字」の表がないからです（[evidence.md](evidence.md)）。

- `N` の PICTURE（`B`、`/`、`0` を含む NCHAR-EDITED も。`USAGE` なし）、およびそうした PICTURE を持つ `USAGE NCHAR` または `JAPANESE` は NCHAR 字類の項目で、1 文字 2 バイト、ソースのコードページ（シフト JIS か EUC）です。`SYNCHRONIZED` は無視し、`BLANK WHEN ZERO` は拒否します（HRCDRHCDIR4J、HRCDRHCDIR8V、HRLHLHEDBC0O）。指令がないときの `USAGE NCHAR` は、これらの拡張をその指令が有効にするので拒否します（HRLHLHEDBC01）。
- 「NCHAR と DBCS は互いに排他的な指令です」（HRCDRHCDIR4J）：`NCHAR` と一緒に指定した `DBCS` は順序にかかわらず拒否し（`NODBCS` は数えません）、`PIC G` と G 定数も拒否します。デフォルトの `LANGLEVEL"24"` が同時に設定する `DBCS"3"`（HRCDRHCDIR4E）はプログラムが指定した `DBCS` ではないので、`NCHAR"2"` だけなら Windows でも実行します。
- `NCHAR"2"` は `DBSPACE` を設定するので、DBCS の空白はシフト JIS で X"8140"、EUC で X"A1A1" です（HRCDRHCDIR2J、HRLHLHEDBC0N）。その後の `NODBSPACE` は指令の順序どおり x"2020" に戻します。
- コードセットはロケールのものです。UTF-8 のロケールでは DBCS の空白は 1 バイトの空白として出力され（Rocket ホワイトペーパー MFWPV3-2402-00MFB、4 ページ）、そのとき NCHAR 字類が何かを述べるページはありません：シフト JIS と EUC 以外のエンコーディングは拒否します。
- 実行するもの：`VALUE` のない項目は 1 バイトの空白（lhedbc01.htm「Spaces」）。`VALUE` の N 定数と `SPACE`（HRLHLHEDBC0P）。`SPACE` と `REPLACING` のない `INITIALIZE` は DBCS の空白（Net Express 5.1 WP1 の lhedbc01.htm）。
- `INITIALIZE ... REPLACING NCHAR` または `JAPANESE` は、NCHAR 範疇の項目だけを `MOVE` と同じように初期化します。N 定数と `SPACE` は DBCS の空白で埋め、英数字定数と項目は下の表のとおり変換します。両方を指定すること、`DBCS` や `NATIONAL` と一緒に指定することは、そのページの構文規則によりエラーです（HRLHLHEDBC0W、COBOL 3.2 の additional-topics-49.htm）。`NATIONAL-EDITED` は一緒に指定でき、NCHAR 項目を指しません。`BY` の後の `ZERO`、`QUOTE`、`HIGH-VALUE` と数値は `MOVE` と同じく拒否し、拡張を有効にする指令 `NCHAR` がなければ両方の範疇を拒否します（HRLHLHEDBC01）。テスト `nchar2_initialize_replacing_nchar_hrlhlhedbc0w`。
- 字類条件 `JAPANESE` と、`INITIALIZE` の範疇 `NCHAR` と `JAPANESE` は、水準 10（`MF:10`）からの構文です。COBOL 3.2 の Additional Topics の NCHAR の章にあり（HP が MPE/iX 5.0 向けに印刷した additional-topics-49.htm）、Net Express 5.0（lhedbc0u.htm、lhedbc0w.htm）と Enterprise Developer 2.1（HRLHLHEDBC0U、HRLHLHEDBC0W）にもあります。`DBCS` と `KANJI` は水準 19 からのままです。テスト `nchar_extension_of_cobol_3_2_additional_topics_49`。

`MOVE` は HRLHLHEDBC0Y の表どおりです：

| 送り出し側 | 受け取り側 | 結果 |
| --- | --- | --- |
| NCHAR 項目または N 定数 | NCHAR、NCHAR-EDITED、JUSTIFIED NCHAR | バイトはそのまま、DBCS の空白で埋める（G3、G4、G5） |
| NCHAR 項目または N 定数 | `JUSTIFIED` のない英数字 | バイトはそのまま、切り捨てるか 1 バイトの空白で埋める（G2） |
| 英数字、英字、集団項目 | NCHAR、NCHAR-EDITED | DBCS 文字はそのまま、x"20" は DBCS の空白 1 つになる（G1、G4；HRCDRHCDIR4J）。ほかのバイトはプログラムを止める |
| 英数字定数（16 進を含む）またはそれを持つ `ALL` | NCHAR、NCHAR-EDITED | プログラムを lower するときに同じく変換し、ほかの 1 バイト文字はそのとき拒否する |
| NCHAR 以外のもの | JUSTIFIED NCHAR | エラー（S2） |
| NCHAR-EDITED | どれでも | エラー（S1） |

- 転記される部分だけを変換し、切り捨てられる部分は調べません。DBCS 文字の先頭バイトの後にそれを終えられるバイトがないときもプログラムを止めます。EUC の半角カタカナ（x"8E" と 1 バイト）と 3 バイトの文字（x"8F" と 2 バイト）も、その長さを示してプログラムを止めます。`MOVE CORRESPONDING` も組ごとに同じく調べます。
- NCHAR-EDITED は `B` に X"8140"/X"A1A1"、`0` に X"824F"/X"A3B0"、EUC では `/` に X"A1BF" を入れます（HRLHLHEDBC0N）。拒否するもの：シフト JIS の `/` は、どの版でも x"851E" と印刷されていて、これはシフト JIS の文字ではありません。`NODBSPACE` のときの `B` は、X"8140" とも x"2020" とも読めます（HRCDRHCDIR2J）。
- ネイティブのプログラムも同じランタイムで転記します。Java には DBCS 項目がないので、NCHAR 字類の項目を拒否します。
- 比較はバイトごとで、2 つの NCHAR オペランドの短い方を DBCS の空白で埋めます。長さの違う集団項目は、ページが DBCS オペランドについてしか埋め方を述べないので拒否します（HRLHLHEDBC0T）。`STRING`、`UNSTRING`、`INSPECT` は混在したオペランドを拒否します（HRLHLHEDBC0X、HRLHLHEDBC10、HRLHLHEDBC11）。

拒否のままのものと、それを定めていないページ：

- `VALUE` の DBCS 文字だけの引用符付き定数、および `VALUE` や `MOVE` の `ZERO`、`HIGH-VALUE`、`LOW-VALUE`、`QUOTE`。Net Express 5.1 WP1 はこれらを NCHAR 定数とします（lhedbc01.htm「NCHAR Literals」「Figurative Constants」、値つき）が、Visual COBOL は NCHAR の章の定数を DBCS の章に任せ（HRLHLHEDBC01S010）、そこでは引用符付き定数は英数字で（HRLHLHDBCS01S015）、DBCS 定数になるのは `SPACE` だけです（HRLHLHDBCS01U777）。`VALUE` の英数字定数はエラーです（HRLHLHEDBC0P）。
- `IS JAPANESE`：どのバイトの組が正しい 2 バイト文字かを述べるページがなく、空白だけの項目を Net Express 5.1 WP1 は含め、Visual COBOL は含めません（lhedbc0u.htm、HRLHLHEDBC0U）。
- 形式 1 の `ACCEPT` は変換しませんが、短い行を何で埋めるかを述べるページがありません（HRLHLHEDBC0V）。画面の `ACCEPT` は、同じ欠けた表で 1 バイト文字を変換します（HRLHLHEDBC0V の形式 4 と 5）。NCHAR 項目を持つ集団項目を 1 つのフィールドとして入力する場合（ブロックモード、`MS`）も同じです。
- `INITIALIZE ... REPLACING DBCS`、`NATIONAL`、`NATIONAL-EDITED` は、NCHAR 項目が NCHAR 範疇なので拒否します（HRLHLHEDBC0W）。
- `NCHAR"1"` は、空白の拡張のほかにその規則を述べるページがありません（HRCDRHCDIR4J）。

`USAGE NCHAR` や `JAPANESE` の項目を持つレコードは指令がなくても配置でき、PICTURE の `N`、`B`、`/`、`0` はそれぞれ 2 バイトです（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHEDBC0N、HRLHLHEDBC0O）。まとめて転記し、書き出せます。

「対応する 2 バイト文字」の表を調べたもの：Visual COBOL と Enterprise Developer 3.0 から 11.0 の日本語マニュアル、Net Express 3.0 から 4.0、Server Express 1.0 から 5.0、Object COBOL 4.1。2026-12 に改めて調べました（[evidence.md](evidence.md)）。

`DISPLAY` は IBM の符号付き数値を、そのコンパイラの既定である `DISPSIGN(COMPAT)` と同じように表示します：小数点なしで、符号を最後の桁に含めるので、`-12.2` は `12K` になります。正の数がそのような文字を持つのはゾーン 10 進の場合だけです（`12B`）。ここではゾーン 10 進の数は常にそれを持ちますが、メインフレームでは、符号なしの数字がその集団項目に転記された後には持ちません。読みやすくするには、規則ファイルの `[run]` に `display-numbers = "readable"` を設定してください。これは GnuCOBOL の動作です。`-std=ibm`（`--rules GC,GC+IBM`）では `122-` と表示されます。

規則 `run.byte-order` は、IBM の `COMP-5`、ポインタ、指標がバイトをどの順序で持つかを示します：最上位バイトが先の `big-endian`、または最下位バイトが先の `little-endian` です。IBM は、その Language Reference がすべての 2 進データについて述べているとおり `big-endian` です。cobc 3.2 は Intel と同じく `little-endian` で、`-std=ibm` でも同様です。Micro Focus についてはマニュアルがシステムに任せており、Windows に合わせて `little-endian` とします。`BINARY` と `COMP` は常に `big-endian` です。

`BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` などは、2、4、9、18 桁の `COMP-5` 項目と同じです。cobc 3.2 でも同様です。`ADD` や `SUBTRACT` がこれら、または `COMP-5` の符号なしの項目に 0 未満の数を与える場合、cobc はビットをそのまま保つので、1 バイトでは -1 が 255 になります。`cobaltite run` は、cobc が `COMPUTE` と `MOVE` で行うのと同じく、符号を取り除きます。

GnuCOBOL の規則では、`VALUE` を持たないデータの後に `SYNCHRONIZED` が空ける遊びバイトは、そのデータと同じように、空白または `0` で埋められます。集団項目の表では、cobc 3.2 は最初の出現でそのうちいくつかを別の値で埋めますが、それには従いません。

`-std=ibm` と `-std=mf` では、cobc は `BINARY` と `COMP` の数値を `PICTURE` の桁数に切り詰めません：`COMP-5` と同じく、そのバイト数に収まる任意の数値を持つことができます。これは `[run]` の規則 `binary = "bytes"` です。`COMP-5` について `ADD` と `SUBTRACT` に関して上で述べたことは、これらにも当てはまります。

プログラムは `--rules GC,GC+MF` で、cobc 3.2 の `-std=mf` と同じように実行することもできます。その場合、`VALUE` を持たないすべてのデータは、任意の `USAGE` の数値や指標も含めて、空白で始まります。`SIGN SEPARATE` を持つ項目だけはゼロで、`EXTERNAL` とファイルのレコードは `LOW-VALUES` です。Micro Focus 自身が同じことをするかはわかっていません。レベル 01 または 77 の項目で、別の項目を再定義し、`SIGN SEPARATE` を持つものは、cobc 3.2 では、もう一方が `VALUE` を持っていても最初からゼロです。これは誤りとみなし、従いません。

`SEARCH ALL` は、表の残りの部分を毎回半分にします。表は順に並んでいる必要があり、キーを持つ出現は高々一つでなければなりません。そうでない場合、どれが見つかるか、あるいは見つかるかどうかは定義されていません。何も見つからなかった場合に指標がどこを指すかは、IBM のマニュアルに書かれていません。どちらも cobc 3.2 と同じであり、cobc では指標は最後に調べたものを指します。`WHEN` は GnuCOBOL についても IBM のマニュアルが求める形でなければなりません：cobc は指標以外の添字も受け付け、他のキーより前にあるキーを必要としません。`VARYING` の後の項目は、GnuCOBOL では指標が進むたびにその値を受け取ります。IBM では 1 ずつ増えます。

`COMP-1` と `COMP-2` は、GnuCOBOL では 2 進、IBM では 16 進です：保持できる数値が異なり、バイトも同じではありません。GnuCOBOL の規則では、それらの二つは差が 1000 万分の 1 未満であれば等しく、小数部を持つ数値との比較も同様ですが、整数や式との比較はそうではありません。これは cobc 3.2 と同じです。そこで `ROUNDED` がそれらに対して行うことには従いません：1 / 1000 を 0.001 より少し大きくしてしまいます。

IBM のものはマニュアルのとおりで、メインフレームとは比較していません。結果は常に丸められるので、`ROUNDED` はこれらに何もしません。マニュアルはどのように丸めるかを示していません。ここでは表現できる最も近い数値にするので、最後の 16 進の桁が異なることがあります。固定小数点の数値は `COMP-1` から 9 桁、`COMP-2` から 18 桁を受け取ります。`VALUE` は `1.5E0` のような浮動小数点定数かゼロでなければなりません。

宣言部分が、それ自身でエラーを起こしたために、終わりに達する前に再び必要になった場合も、プログラムはエラーで終了します。COBOL はこれを定義していません。GnuCOBOL はそれを再び実行します。IBM では、そのマニュアルが重大と呼ぶエラーであっても、プログラムは宣言部分の後で続行します。その場合についてマニュアルは何も示していないためです。

IBM の規則では、`SQRT`、`MEAN`、`ANNUITY` のような関数を含む式は、全体が浮動小数点で計算され、Programming Guide のとおり、結果は 16 進 14 桁で丸められます。メインフレームの関数は末尾の桁が異なることがあります。GnuCOBOL の規則ではこれらの関数は 96 桁を持ちます。`DISPLAY` は cobc と同じくそのすべてを表示します。1000000000 から 2147483647 までの結果はすべての桁で表示されますが、cobc 3.2 では最初の桁が失われます。`SQRT(-1)` のような無効な引数は、どちらでもプログラムを終了させます。cobc はゼロを返します。`RANDOM` は独自の数列を持ち、`WHEN-COMPILED` はプログラムが開始された時刻です。

IBM では `NUMVAL` と `NUMVAL-C` もそのような関数です。ただし数値はテキストから正確に得られます：これらは "return long (64-bit) floating-point values" です（Enterprise COBOL 6.4 の Programming Guide、"Converting to numbers (NUMVAL, NUMVAL-C, NUMVAL-F)"、115 ページ。その Language Reference は結果を "a floating-point approximation" と呼んでいます、605 ページ）。したがって式全体が浮動小数点になり（Programming Guide、"Fixed-point contrasted with floating-point arithmetic"、62 ページ）、テキストの数値に最も近い数値を持ちます。

IBM のバージョンが持たない関数：

- Enterprise COBOL 6.4 には `FRACTION-PART`、`CONCATENATE`、`SUBSTITUTE`、`SUBSTITUTE-CASE` がありません。その Language Reference のとおり、これらの名前はその場合利用者の関数の名前になり、プログラムは拒否されます。
- 規則の `syntax` にある IBM のバージョンがまだ持たない関数も、そのバージョンの Language Reference により拒否されます。たとえば `IBM:6.1` での `TRIM` です。6.4 の Migration Guide が 5.1 で変わったことを示しているので、5.1 は 5.2 の関数を持ちます。
- これら以外のバージョンについては関数がわからず、すべて拒否されます。

Micro Focus でも同じく、`syntax` にある `MFLEVEL` のレベル（`syntax = "MF:21"`）により、その Language Reference の関数で判断します（`crates/cobaltite-ir/src/functions.rs` の `OF_MF`）。レベルは IBM のバージョンと同じく、`--dialect` にあればそれ（例：`--dialect MF:12`。`--rules` があっても同じ）、なければ `syntax` のものです。ソースの中のオプションもこれを使います（`FLAGCD`）。レベルはその製品すべての関数を持ちます。どのレベルにもない名前、たとえば `CONCATENATE` は、IBM と同じく拒否されます。

各レベルが持つもの：

- Net Express 3.0、3.1、4.0、Server Express 2.0、Visual COBOL と Enterprise Developer の 3.0 と 4.0（レベル 11 から 19）は同じ 56 の関数を持ちます（`lrpdf7.htm`、`HRLHLHPDF795`）。
- 2.2 Update 2 と 2.3（レベル 18）は、UTF-8 テキストの英字または英数字の引数に対する `ULENGTH`、`UPOS`、`USUBSTR`、`USUPPLEMENTARY`、`UVALID`、`UWIDTH` を加えます（ED22U2 の ULENGTH、GUID-B1074B5A。ED21、ED22、ED22U1 では 404）。その表 HRLHLHPDF795 には載っていませんが、ページはあるので、3.0 から 5.0（19、20）にもあります。6.0 は国別と UTF-8 の引数を加えます（GUID-60E2DD1E）。まだ実行しないものとして、このページを挙げて拒否します（[evidence.md](evidence.md#mf-pic-u)）。レベル 18 未満では、そのレベルにない関数として拒否します。
- 6.0（21）は `BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`HEX-OF`、`HEX-TO-CHAR`、`NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`、およびページはあるが表に行のない `BOOLEAN-OF-INTEGER` と `INTEGER-OF-BOOLEAN` を加えます。
- 同じレベルの 7.0 は `TEST-DATE-YYYYMMDD` と `TEST-DAY-YYYYDDD` を加えます。
- 8.0（22）は `COMBINED-DATETIME`、五つの `FORMATTED-` 関数、`INTEGER-OF-FORMATTED-DATE`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`TEST-FORMATTED-DATETIME`、`UUID4` を加えます。
- 9.0 は `CONTENT-OF` を加えますが、これは 10.0 と 11.0 のマニュアルにはなく、12.0 のものにはまたあります。
- Visual COBOL と Enterprise Developer の 2.1 から 2.3（レベル 16 から 18）も同じ 56 を持ちます（amc.rocketsoftware.co.jp の ED21、ED22、ED22U1、ED22U2、ED23 の HRLHLHPDF795）。Net Express 5.0、5.0 WS3、5.1 WS1 と Server Express 5.1（レベル 12。目次 `lhtocc.htm` と `lrtocc.htm` の「... Function」の項目）も同じです。
- Visual COBOL 12.0 はレベル 24 で（その Directives の `LANGLEVEL` の「11.0 or later」）、その 87 の関数（「Definitions of Functions」の下の「The ... Function」のトピック）は 8.0 のものと同じで、`CONTENT-OF` も含みます。
- レベル 13 から 15（Net Express 5.1 WS2 から 6.0 SP1、Visual COBOL R1、HRCDRHCDIR4E）は、関数の一覧が見つからないため、前後のレベルがともに持つ 56 の関数を持つとみなします。レベル 12 より後に加わった関数（たとえば `TRIM`）は、これらのレベルでは、ないものとしてではなく、あるかどうか分からないものとして拒否されます。
  - アーカイブで切れた Studio Enterprise Edition 6.0 SP1 for UNIX のヘルプはこれと合います：そのディレクトリは Enterprise Developer 2.1 と同じコードの 56 の関数ページを挙げ、まだ完全な 23 ページ（ABS から INTEGER-PART）の名前も同じです。関数の表（`HRLHLHPDF795`）は失われ、MFLEVEL のページはレベル 12 までしか挙げません。
  - 調査の記録：[evidence.md](evidence.md#mf-functions-13-15)。
- Object COBOL 4.1（レベル 10、そのデフォルト）は 56 のうち `YEAR-TO-YYYY`、`DATE-TO-YYYYMMDD`、`DAY-TO-YYYYDDD` を除く 53 を持ちます（`lrpdf7.htm` の 11.9 節）。レベル 10 は、レベルがその製品すべての関数を持つので、Object COBOL 4.1 の 53 を持ちます。
- レベル 9（COBOL 3.1、COBOL Workbench 3.1）も 1989 年の Addendum の 42 を持ち、残りの 11 はレベル 9 では拒否されます（後述）。
- レベル 7 と 8 は 1989 年の Addendum の 42 の関数を持ち、残りの 11 は拒否されます：Microsoft COBOL 4.5（レベル 7、「MF(7)」）はそれらを完全にサポートし（最初のディスクの README.DOC、「Intrinsic Functions」）、デフォルトが `MF "8"` である Microsoft COBOL 5.0 のヘルプ（cobol2.hlp のトピック MF）はこの 42 を挙げます（cobol1.hlp のトピック「Intrinsic Functions」）。
- レベル 7 より前には関数はありません：`FUNCTION` は「when using MF(7)」のときの新しい予約語です（4.5 の CBL-CMPT.DOC、`lrares.htm`）。

レベル 9 もこの 42 を持つ理由（それ自身のマニュアルは見つかりません）：

- HP が MPE/iX 5.0 向けに再版した Micro Focus COBOL の Language Reference（「Copyright (c) 1978-1994 Micro Focus」、3kranger.com の BB243390047.15064、`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-*.htm`）はレベル 10 の本です：MF(10)、「additional features in Micro Focus COBOL Version 3.2」を挙げ（81 ページ）、V3.2 で MF(10) とともに加わった `TYPEDEF`（33 ページ。COBOL 4.0.5 の変更点）と、V3.1 で加わった DBCS と NCHAR の項目を持ちます。
- その組み込み関数はこの 42 だけで（47 から 49 ページ）、レベルは同じ系列の後の製品が持たない関数を持ちません。

この本が見つかる前に調べた記録：[evidence.md](evidence.md#mf-functions-level-9)。

ほかの方言も同じく、そのマニュアルにある関数だけを認めます（`crates/cobaltite-ir/src/functions.rs` の `functions_of`）。`syntax` の方言名により、ISO ではそのバージョンにもよります。ほかの名前は拒否されます：方言に利用者関数があるもの（2002 以降の ISO、GnuCOBOL）では利用者関数として、そうでなければその方言にない関数として拒否します。

COBOL 85 の 1989 年の追補（ISO 1989:1985/Amd 1）の 42 の関数は、COBOL 2002 の最終委員会原案の 76（`iso/iso-iec-fcd-1989-2001.pdf` の 15.6 から 15.81）から、その附属書 D の項目 77 が新しいとする 34 を除いたものです。COBOL 85 そのものには関数はありません（FIPS PUB 21-2）。方言ごとには次のとおりです（2026-12-17 に調査）：

| 方言 | 関数 | 出典 |
| --- | --- | --- |
| `ISO:1985` | この 42 | 追補。文法はこれを COBOL 85 の一部とする。追補そのものはここにないので、42 は 2001 年の Final Committee Draft の Annex D から取っており、根拠は草案である：その見本（`iso/iso-1989-1985-amd-1-1992-sample.pdf`）は関数の前で終わり、FIPS PUB 21-4 はモジュールを挙げるだけで関数は挙げない（2026-12-18） |
| `ISO:2002` | 76：この 42 と附属書 D 項目 77 の 34 | 2001 年の最終委員会原案、15 章 |
| `ISO:2014` | 87：それらと、`TRIM` を含む 11 | 2009 年の委員会原案 1.2、15 章と附属書 D.2 項目 4（855 ページ） |
| `ISO:2023`、`ISO` | 2014 年の 87。ほかの名前はわからない | ISO/IEC 1989:2023 は目次しか手元になく、それは 15 章より前で終わる |
| `GC` | GnuCOBOL 3.2 の 115。実装されていない 12 も含む | GnuCOBOL Manual 3.2-dev の付録 C（66 から 68 ページ）。3.2 の `cobc/reserved.c` の `function_list` と同じで、違うのは `acu.words` だけが有効にする `ABSOLUTE-VALUE` |
| `ACU` | この 42、`ABS`（`ABSOLUTE-VALUE` とも）、`COUNT-LEADING`、`COUNT-TRAILING`、`INTERVAL-TIMER`、`TRIM` | extend 11.0 の付録 F（docs.rocketsoftware.com）。後の四つは 10.2 で加わった（そのリリースノート 31、32 ページの ECN-4487、ECN-4490）。その `TRIM` は第二引数に取り除く文字を取る。使うのはその最初の文字だけで、先頭と末尾から取り除き、何も残らなければ結果は 0 文字になる。それにない `LEADING` と `TRAILING` は拒否される |
| `RM` | なし | RM/COBOL 12 の Language Reference には組み込み関数がない。`FUNCTION` は予約語にすぎない（付録 A、445 ページ） |
| `ILE` | 60：この 42 とほかの 18。`TRIM`、`TRIML`、`TRIMR` と日付・時刻の関数を含む | ILE COBOL Language Reference 7.3（SC09-2539-09）の表 39 と 483 から 519 ページ |
| `TANDEM` | この 42、`TEST-NUMVAL`、`TEST-NUMVAL-C` | NonStop COBOL Manual（862332-003）の表 97 から 100 と 699 から 742 ページ |
| `FUJITSU` | 56：この 42 とほかの 14。`ADDR`、`STORED-CHAR-LENGTH`、.NET の五つなど | NetCOBOL Language Reference V10.2 から V12.2 の 2.7、6.6、12.9。五冊とも同じ |
| `HITACHI` | 拡張仕様編と使用の手引が挙げるもの。1989 年の 42 のうち 40 を含む（`ORD-MAX`、`ORD-MIN` はない）。ほかの名前はわからない | 拡張仕様編（3021-3-605-60）と「COBOL2002 使用の手引 手引編」（3021-3-602-40）。標準の関数は「COBOL2002 言語 標準仕様編」にあるが、手に入らない ²⁶ |

²⁶ `HITACHI` の関数：

- 標準の関数は「COBOL2002 言語 標準仕様編」の 11 章にあるが、これは CD-ROM でしか提供されない（itpfdoc.hitachi.co.jp のマニュアル一覧）。
- 拡張仕様編（3021-3-605-60）は `ADDR`（15.4.3）、OLE2（18.5）と Unicode（25.5）の関数、21.10.2 がけたを拡張するもの（`ANNUITY`、`INTEGER`、`MAX`、`MOD` など）、`TRIM`、`LENGTH`、`CURRENT-DATE`、`WHEN-COMPILED` を挙げる。
- 「COBOL2002 使用の手引 手引編」（3021-3-602-40）は例外を検出する関数（21.8.1 (1)、426、427 ページ）、四つの `EXCEPTION-` 関数（21.7.1、420 ページ）、`STANDARD-DEVIATION` と `VARIANCE`（-PortabilityCheck、723 ページ）を挙げる。
- それらが参照する標準仕様編の節（11.18 `CURRENT-DATE`、11.22 から 11.25 の `EXCEPTION-` 関数、11.32 `LENGTH`、11.72 `WHEN-COMPILED`）は ISO の順ではないので、その一覧は ISO からは導けない。
- 標準仕様編の 11 章には少なくとも 71 の節があり（`WHEN-COMPILED` は拡張仕様編の版により 11.71 か 11.72）、ここで分かっている関数より多いので、ほかの関数もあるが、どれかは分からない。
- 調べたほかのマニュアルは、これら以外の関数を挙げていない。25.5.5 の `NCHARPOS` はデータ項目。

標準仕様編と関数の名前を探した記録：[evidence.md](evidence.md#hitachi-functions)。

したがって `ISO:1985`、`ISO:2002`、`ISO:2014` の関数は草案によるもので、刊行された規格はここにありません（2014 と 2023 の見本は目次の 15.3 で終わります）。拒否のメッセージもそう述べます：`FUNCTION TRIM, which ISO COBOL 2002 does not have, as a function of the user; by its Final Committee Draft (2001), a draft, as the published standard is not here`。

編集用 PICTURE は、`ZZZPP` のようにすべての桁の後に `P` を持つことができ、桁が `9` だけであれば前に持つこともできます。その他のもの、たとえば `VPPZZ` は拒否されます。cobc 3.2 はそれから奇妙なものを作ります。そのような項目には大きすぎる数値についてはサイズエラーになります。cobc がそれを見つけるのは、`P` の数と同じだけ桁が多い場合だけです。

`NUMVAL-C` は第 2 引数の通貨記号、それがなければプログラムの通貨記号を使います。その文字は大文字・小文字が同じでなければなりません。cobc 3.2 は正しい形でないほとんどのテキストからも数値を得ますが、`cobaltite run` はその場合エラーで終了します。また cobc の `TEST-NUMVAL-C` は記号の最初の文字しか認識しません。どちらにも従いません。

`CURRENCY SIGN` の定数は任意の英数字定数でよく、したがって 16 進定数でもかまいません：`X"40"` は `@` で、cobc 3.2 と同じです。`PICTURE SYMBOL` がなければ 1 文字でなければならず、あれば PICTURE 句の記号は `PICTURE SYMBOL` の定数です。16 進定数は 16 進数字の組だけからなる必要があります：`X"+4"` は拒否します。

各コンパイラーが除く文字は拒否します：

- IBM は Enterprise COBOL 6.4 の Language Reference の 129–130 ページにあるこの句の規則。
- Micro Focus は HRLHLHPDF205 の方言 MF の規則（`C` と `R` は使え、`E`、`N`、`G` は使えず、小文字の記号は大文字のものと同じ）。
- GnuCOBOL は cobc 3.2 が拒否するもの（IBM と同じですが `G` と `U` は使えます）。
- `PICTURE SYMBOL` の通貨文字列には数字と `+ - . ,`（Micro Focus と GnuCOBOL では `*` も）を使えず、Micro Focus では 32 バイト以下です。バイトはソースのエンコーディングで数えます：Shift_JIS が X'81E0' と X'8790' の両方に持つ ≒ はどちらでも 2 バイトです。バイトが分からない U+FFFD は拒否します（テスト `currency_string_bytes_in_the_encoding_of_the_source`）。

通貨文字列の編集：

- その文字列が記号そのものでないとき、たとえば `"EUR" WITH PICTURE SYMBOL "@"` では、PICTURE 中のその記号の最初の出現で項目のサイズに文字列の文字数が加わり、後続の出現ではそれぞれ 1 が加わります。編集では、固定挿入でも浮動挿入でも、記号が入る位置にその文字列が入ります。その項目から転記するときはそれを取り除きます（Enterprise COBOL 6.4 の Language Reference の 210 ページと 221–223 ページ、HRLHLHPDF40G）。
- ゼロで項目がすべて空白またはすべて星印になるとき（`BLANK WHEN ZERO`、またはすべての桁が `Z` か `*`、224 ページ）は、文字列が加える位置もそうなります。
- `PICTURE SYMBOL` のない小文字の記号、たとえば `"f"` は、IBM と Micro Focus では書かれたとおりに入れます。IBM では `"F"` と `"f"` は別の記号なので（129–130 ページ）、大文字・小文字だけが違う 2 つの記号は拒否します。ここでは PICTURE を大文字で読むためです（テスト `symbols_in_lower_case`）。
- IBM では、PICTURE の中で通貨記号と大文字・小文字が違う英字はその記号ではありません：記号が `"f"` のとき `PIC FF9.99` は拒否します（"Unlike all other PICTURE clause symbols, currency symbols are case sensitive"、129 ページ）。Micro Focus は同じ記号として扱い（HRLHLHPDF205）、ここでは他の方言も同じです。オプション `CURRENCY('f')` の記号も同様です。
- cobc 3.2 は記号だけを入れ、GnuCOBOL ではそれに従います。
- 第 2 引数がないとき、`NUMVAL-C` は Micro Focus では通貨文字列を（HRLHLHPDF711）、IBM では「the currency symbol specified for the program」を使います（607 ページ）。GnuCOBOL は示さないので拒否します。

ほかに拒否するもの：ASCII にない文字を含む通貨文字列（ここでは数値を ASCII で編集するため）と、記号がそれ自身を表す編集をする Java バックエンドです（cobaltite-interp のテスト `currency_signs`）。

`NUMVAL-F` と `TEST-NUMVAL-F` の引数の符号をどこに置けるかは、規則 `run.numval-f-sign` が決めます。IBM と Micro Focus は `"before"` です。それらのページは符号を数値の前にだけ描いています（SC27-8713-03 の 609 ページ、GUID-5166B535 と GUID-65449310）。そのため `1.5-` や `12CR` はそこでは数値ではなく、`TEST-NUMVAL-F` は符号の位置を返します。GnuCOBOL は `"before-or-after"` で、cobc 3.2 で実測しました（`PROBE63`、`-std=default`、`ibm`、`mf`）。指数がなければ、`NUMVAL` と同じく符号を数値の後に置くことができ、`CR` や `DB` でもかまいません。COBOL 85 規格には `NUMVAL-F` がなく、`ISO1985` は IBM と同じく `"before"` です。

GnuCOBOL では、整数の指数によるべき乗はすべての桁を持ち、その他は 96 桁を持ちます。また `2 ** 3 ** 2` は 2 ** 9 です。IBM では 8 ** 2 であり、小数部を持つ指数は式全体を浮動小数点のものにし、結果は正確な値に最も近いものになります。それ以外の場合は、Programming Guide のとおり、一部の桁が切り捨てられる前の結果はすべての桁を持ちます。除算や `**` を含む指数はそこでは拒否されます。`0 ** 0` や `(-3) ** 0.5` のように結果がない場合はサイズエラーになります。`ON SIZE ERROR` がない場合は、IBM のマニュアルのとおりに続行しますが、そのメッセージは出しません。これは cobc 3.2 と同じです。サイズエラーを含む条件は、GnuCOBOL ではプログラムを終了させます。cobc 3.2 は両方が定数の場合 `3 ** -1` を 9 と計算しますが、これには従いません。

数値に転記される編集済みの数値は、編集される前の数値になります。それは PICTURE の形をしていなければならず、そうでなければプログラムはエラーで終了します。cobc 3.2 は見つかった数字を取ります。cobc は `DB` の符号も失いますが、これには従いません。

符号付きの数値に対する `INSPECT` は、その数字だけを見て、符号はそのまま残ります。数字は他の数字にしか置き換えられません。`INSPECT` の句の中の符号付きの数値は GnuCOBOL では拒否されます。GnuCOBOL は格納されたままのバイトを探すためです。

定数付きの `STOP` はそれを表示し、標準入力から 1 行を待ちます。標準入力が終わりに達していれば、cobc 3.2 と同じくプログラムはすぐに続行します。`accept = "standard-input"` を持たない[入力の記述](input.md)の場合も同様です。

`EXTERNAL` ファイルは、それを持つすべてのプログラムで同じものです。それぞれが自分の `FILE STATUS` を設定し、自分の宣言部分を実行します。cobc 3.2 では `CANCEL` がそのようなファイルを閉じ、`INITIAL` プログラムの終了も同様です。IBM のマニュアルによれば、閉じるのはそれ以外のファイルだけです。IBM のマニュアルは記述が一致することも求めており、`RELATIVE KEY` は `EXTERNAL` でなければなりません。cobc はこれを検査せず、最初のプログラムの記述を、その `DEPENDING ON` の項目とともに使いますが、その `RELATIVE KEY` は使いません；これは拒否されます。プログラムがそのようなファイルに `ADVANCING` 付きで書き出す場合、すべてのプログラムに対して行があります。IBM では、その場合 `ADVANCING` のないプログラムはそのファイルに書き出せません。何が起こるかわからないためです。

索引ファイルと相対ファイルについては、cobc 3.2 のいくつかの動作を誤りとみなし、従いません：相対ファイルの順次の `DELETE` や `REWRITE` が、読み込んだレコードではなく `RELATIVE KEY` に従うこと、`REWRITE` が存在しない相対レコードを作ること、ファイルが副キーを持つ場合に順次の `REWRITE` が 22 で失敗すること、`ACCESS DYNAMIC` の相対ファイルに対して `GIVING` がすべてのレコードを同じ番号に書き出すこと。また、索引ファイルの順次の `REWRITE` が主キーを変更できること（ここでは `FILE STATUS` は 21 になります）、および `ACCESS DYNAMIC` の相対ファイルで、別のレコードに対する `WRITE`、`REWRITE`、`DELETE` が `READ NEXT` の読む位置を動かすことにも従いません。

`READ PREVIOUS` は GnuCOBOL の索引ファイルについて、各キーで、重複キーがあっても使え、`START` の後、ファイルの両端、`READ NEXT` と混ぜた場合に、cobc 3.2 と同じように進みます。相対ファイルについては拒否されます。cobc 3.2 はそこで誤ったレコードを読むためです。

ロックの効果は、同じファイルを開いている別のプログラムにしか見えません。`cobaltite run` は他のプログラムを締め出さず、それらのロックにも気づきません：`LOCK MODE`、`SHARING`、`RETRY`、ロックの句、`UNLOCK` は GnuCOBOL では受け付けられ、何もしません。一つのプログラムの中では cobc 3.2 でも効果は見えません。`ALLOWING`、`MASS-UPDATE`、`FOR LOCK` は拒否されます。他の方言のロックも同様です。Micro Focus には `UNLOCK` が、`MS` のもとでは `LOCKING` もあり、これらも何もしません（Micro Focus の指令を参照）。

`EXCEPTION-STATUS` と `EXCEPTION-FILE` は、cobc 3.2 が `-debug` なしで行うのと同じように、最後の例外を示します。それがどれかわからない場合、たとえば `ON SIZE ERROR` なしで結果が切り捨てられた後や `SORT` の後では、それを問い合わせるとプログラムはエラーで終了します。`MODULE-DATE`、`MODULE-TIME`、`MODULE-FORMATTED-DATE` は、`WHEN-COMPILED` と同じくプログラムが開始された時刻です。次のものはプログラム以外のものに依存するため拒否されます：`EXCEPTION-STATEMENT` と `EXCEPTION-LOCATION` は cobc のオプションに、`MODULE-PATH` と `MODULE-SOURCE` はコンピュータに、`LOCALE-…` はそのロケールに依存します。

報告書については二つは大きく異なります。Enterprise COBOL 自体は報告書を持たず、オプションのプリコンパイラがあるだけで、それは手元にありませんでした。したがって IBM では COBOL 85 の規則に従い、ページの間には改ページを入れます。GnuCOBOL では印刷されるファイルは cobc 3.2 のものです：ページは空行で終わり、ほとんどの場合 `PAGE LIMIT` の指定より 1 行短く、ページがいっぱいかどうかは `GENERATE` の開始時にだけ調べられます。cobc が意味をなさないものを印刷する場合、プログラムは拒否されます：`PAGE LIMIT` のない報告書、行番号付きの `NEXT GROUP`、`LINE PLUS` 付きの `PAGE FOOTING`、`NEXT PAGE` の `CONTROL HEADING`、複数行の、または `NEXT PAGE` の `REPORT FOOTING`、制御用以外の集団に対する `USE BEFORE REPORTING`、`PAGE-COUNTER` の変更、および `PROCEDURE DIVISION` の中の `SUM` を持つ項目です。

cobc 3.2 のいくつかの動作は誤りとみなし、従いません。cobc は `UPON` と `RESET` に従わず、一つの集団に複数の合計がある場合、他の合計を誤って加算します。複数の制御が見出しを持つ場合は見出しを繰り返し、`CONTROL HEADING FINAL` は決して印刷しません。ページを越える `NEXT GROUP`、または `PAGE FOOTING` を越える `LINE PLUS` の後では、次のページの行が誤った位置に置かれます。また、その前に `TERMINATE` のない `INITIATE`、および `INITIATE` のない `GENERATE` や `TERMINATE` の後も続行しますが、ここではプログラムはエラーで終了します。

`LINAGE` を持つファイルについては、`ADVANCING` のない `WRITE` の動作が二つで異なります。IBM では `AFTER ADVANCING 1` と同じです。cobc 3.2 では各レコードがそれぞれ 1 行になり、末尾の空白は除かれます。行数が有効でない場合、GnuCOBOL では `FILE STATUS` が 57 になり、IBM ではプログラムがエラーで終了します。

数値が一つの `RECORD CONTAINS` は、IBM では、プログラムがより短いレコードを記述していても、すべてのレコードの長さを示します：残りはレコード領域にあるものです。GnuCOBOL では各レコードが自分の長さを保ち、数値は最大の長さにすぎません。数値がレコードと一致しない場合、IBM ではプログラムが拒否され、GnuCOBOL では cobc 3.2 と同じくレコードの長さが優先されます。cobc 3.2 は、長さの異なるレコードで記述された空のファイルを開くと `FILE STATUS` 39 も返しますが、これには従いません。

レコード領域より短いレコードを `READ` が返した後、領域の残りは IBM では未定義で、GnuCOBOL では元のまま残ります（`kept`）。

- IBM の根拠：6.4 の Language Reference の "READ statement notes" と "Processing files with variable-length records or multiple record descriptions"、および 6.4 の Programming Guide の "VLR" によります。これは順ファイル、相対ファイル、索引ファイルについて言えます。
- 例外は行順ファイルで、そこでは残りは空白です（6.4 の Programming Guide の "Reading records from line-sequential files"）。これはここでのすべてのコンパイラについて同じです。
- これらのバイトの内容を述べる IBM のマニュアルはありません：1983 年の OS/VS COBOL から Enterprise COBOL 6.4 まで、触れているものはすべて未定義としています。調査の記録は [evidence.md](evidence.md#ibm-rest-of-area) にあり、エラーメッセージもこの調査を示します。
- これらのバイトを使うプログラムは引き続き拒否します：2026-12-22 にユーザーがそう決めました（ANSI X3.23-1985 READ の一般規則 13；ISO/IEC FCD 1989:2001 B.2 の 39；CD 2009 A.2 の 42）。対象の 14 本の NIST プログラムは、どれもこれらのバイトで PASS か FAIL を決めていません。12 本は引き続き拒否され、RL207A と RL209A は下の `MOVE` の規則によって実行されます（表は [evidence.md](evidence.md#ibm-rest-of-area)）。

これは規則 `rest-of-area = "undefined"` です（`crates/cobaltite-ir/src/undefined.rs` にこれらの規則があります）：

- インタプリタ、Java、コンパイルされたプログラムは、何かが入れられる前にそのようなバイトを文が使うと、同じエラーでプログラムを終了させます：`MOVE`、`DISPLAY`、比較、計算、添字と部分参照、および `WRITE` と `REWRITE` が書き出すレコードの部分です。
- 文字から文字への `MOVE` は、転記するバイトを使いません：それらをそのまま各受け取り側の項目に入れ、未定義のバイトはそこでも未定義のままです。後でそれを使ったときだけがエラーです。
  - 根拠：6.4 の Language Reference の "Alignment rules"（p. 174：左から、右側で切り捨てまたは空白で埋める）、"Elementary moves"（p. 403）、"JUSTIFIED clause"（p. 198：右から）、"Group moves"（p. 405：集団転記は英数字から英数字への転記として扱われ、数字項目や編集項目への転記でも同じ）。
  - したがって、NIST IX217A と SQ224A のようにレコード全体を別の項目に `MOVE` してもエラーではありません。切り捨てられた部分は受け取り側の項目に届きません。
  - 基本項目を数字項目や編集項目に転記すると変換が行われ、そのすべてを使います。
  - `WRITE ... FROM`、`REWRITE ... FROM`、`INITIALIZE` も同じように移します（"FROM phrase"、pp. 304、432、473。"INITIALIZE statement"、p. 352）。Java でも同じで、レコードが印を受け取ってから、書かれる部分が検査されます。
  - `RELEASE ... FROM` は `MOVE` に続く `RELEASE` です（"RELEASE statement"、p. 430）。`SORT` を持つプログラムは印を運ばないので、その `MOVE` は送り出し項目を使います。`RELEASE` は記憶域のほかの部分を変更しないので、その後も印は残ります。
  - Java がこうするのはこれらの文だけです。ほかの文の送り出し項目は、使われたものとして検査されます。
- これはメモリを変更するものすべてが見えている間にしか判断できません。`ACCEPT` は値を項目全体に入れるので、その項目の印だけを忘れます。
  - `STRING` は埋める部分だけを変更し（"STRING statement"、p. 461）、`INSPECT` は一部の文字だけを変更し、`UNSTRING` が変更するものも追跡されません。そのため、これらが使うものはすべて（受け取り側の項目も）検査され、その後すべての印が忘れられます。`INVOKE`、`EXEC CICS` などと同じです。
  - そうした文を持つプログラムでは `MOVE` は印を運びません：そこでは未定義のバイトの `MOVE` がエラーになり、未定義のバイトの使用は引き続き拒否されます。
  - 他のプログラムが使う記憶域にも印は運ばれません：`LINKAGE`、`EXTERNAL`、`GLOBAL` の項目です。それらへの未定義のバイトの `MOVE` はエラーです。
  - 呼び出し元に戻れるプログラム（`USING` があるか、`GOBACK`、`EXIT PROGRAM` または手続き部の終わりに到達できるもの）も、実行単位の最初のプログラムでない限り印を運びません。そのプログラム自身の `WORKING-STORAGE` の内容は次の呼び出しまで保たれ、そこへ運んだ印は呼び出しをまたいで保つ必要があります。それは行っていないので、そこでは未定義のバイトの `MOVE` がエラーです。
    - Java では実行単位の最初のプログラムは、クラスが `main` を持つプログラム、つまりほかのどのプログラムからも呼ばれないものです。最初のソースとは限りません（`ksub.cbl kmain.cbl` は `KMAIN` から始まります）。ほかのプログラムから呼ばれるプログラムは決して最初ではありません。
- 追跡されず、何を変更するかもわからない文は、そのプログラム自身の記憶域の印だけを忘れます。その印を付けるのはそのプログラムだけです。そのため、呼ばれたプログラムの `STRING` は、呼び出し元のレコードの未定義のバイトを未定義のまま残します。
- `CALL` は引数を使うので、未定義のバイトを渡すことがエラーで、`CALL` で報告されます。
  - 根拠：`BY REFERENCE` ではその項目は "occupies the same storage area as the data item in the called program" で、`BY CONTENT` では呼ばれたプログラムがその値を受け取ります（"CALL statement"、pp. 320、321）。呼ばれたプログラムは `LINKAGE` 項目の内容を検査しないので、印を運べません。
  - 呼ばれたプログラムはもっと多くに届くので、そのときはレコード全体を使ったものとします：`BY REFERENCE` では引数のレコードの残り（そのアドレスを通しても。`ADDRESS OF` はレコード領域には取れないため、"ADDRESS OF"、p. 19）、および含まれるプログラムが自分のものとして使う `GLOBAL` ファイルのレコードです。そのため、そのようなレコードの一部を `BY REFERENCE` で渡すことや、`GLOBAL` のレコードに未定義のバイトがあるときの呼び出しもエラーです。
  - 実行単位のプログラムが `LINKAGE` 項目のアドレスを取るか設定し、かつ `CALL` がそのようなレコードの項目を `BY REFERENCE` で渡す場合は、実行前に拒否します：呼ばれたプログラムがそのアドレスを保持し、後の呼び出しでレコードを読むことができ、それは追跡できないためです。
  - 追跡するのはプログラム自身のファイルのレコード領域だけです。内部プログラムが外側のプログラムの `GLOBAL` ファイルを、または `EXTERNAL` ファイルを `READ` して短いレコードを得た場合は、未サポートとして実行を終えます；レコード領域と同じ長さのレコードは通常どおり読みます。
  - `INVOKE` と、`COMMAREA` 付きの `EXEC CICS LINK`・`XCTL` も呼び出しです。`INVOKE` は引数を `BY VALUE` で渡す（p. 363）ので、引数は使用され、その印は一つも忘れません；`COMMAREA` は `BY REFERENCE` として渡される（LINK、CICS TS 5.3 Application Programming Reference の 391 ページ）ので、使用され、`LINK` の後にその印を忘れ、上記の保持されたアドレスの拒否にも数えます。
  - その他の `EXEC CICS` コマンド、`EXEC DLI`、`EXEC SQL` もデータを渡すので、送る内容を引数と同様に検査します。どれも前もって印を忘れません：CICS、DL/I、SQL が記憶域に入れた内容は、入れた場所でだけ印を失います。
    - `EXEC CICS`：項目にある名前や数値はコマンドの前に、コマンドがデータ域から送るバイトは取り出す場所で、送るバイトちょうどを検査します：`INTO` 以外のすべてのデータ域（`WRITEQ TS` の `FROM`、「the data to be written to temporary storage」、CICS TS 5.3 Application Programming Reference の 864 ページ；ほかに `WRITEQ TD`、`START`、`SEND`、`WEB SEND`、`PUT CONTAINER`、`WRITE`、`REWRITE`、`RETURN COMMAREA`、`RIDFLD`、`DOCUMENT` のデータ、`SYMBOLLIST` と `VALUE`、`URL`、`HTTPHEADER`）。`LENGTH`、`FLENGTH`、`FROMLENGTH` があると、送るバイトは項目より少ないことも、項目を越えてレコードの終わりまで続くこともあり、添字や部分参照で位置が動きます。`INTO` はデータの長さだけのバイトを受け取り、`QIDERR`、`ITEMERR`、`NOTFND` の後は何も受け取りません；残りは印を保ちます。`SET` とコマンドが設定する `LENGTH` は、受け取ったバイトの印を失います。`cics.mapsets` がないとき、`SEND MAP FROM` はシンボリック・マップのうち名前があり LOW-VALUES でないフィールドだけを送るので（dfhp4_sendmap）、検査するのはそれらのバイトだけで、`FILLER` は検査しません。
    - `EXEC DLI`：名前や数値はコマンドの前に、送るバイトは取り出す場所でちょうどを検査します：`ISRT`、`REPL`、`DLET`、`LOAD` の入出力域にあるセグメント（`SEGLENGTH` がなければ項目を越えることがあります）、`KEYS`、`LOG`、`CHKP`、`SYMCHKP` の域。`INTO` と `KEYFEEDBACK` は受け取りで、`GE` の後は何も入りません。
    - `EXEC SQL`、文が読む場所で：入力ホスト変数とその標識変数（「to pass data to the database」、Pro*COBOL Programmer's Guide 10.2、2-5）、`OPEN` が開くカーソルのホスト変数、`PREPARE` と `EXECUTE IMMEDIATE` のテキスト、`FOR`、`ABSOLUTE`、LOB バッファ、記述子、SQLDA；ホスト表は送る行ごとに `FOR` の行数まで。`VARCHAR` の入力値は長さが覆う文字だけを検査し、動的な文のテキストを持つホスト変数は `VARCHAR` でも全体を検査します。出力ホスト変数は検査せず、何も受け取らないホスト変数（`NULL`、`NOT FOUND`、`COMMIT`）は印を保ちます。
  - `CALL` の後は、`BY REFERENCE` の引数と `RETURNING` の項目の印だけを忘れます：一部だけ渡されたレコードの残りは未定義のままです。
  - `GLOBAL` や `EXTERNAL` のレコード、`GLOBAL` のファイルのレコード、文がアドレスを取るレコードの印も、ほかのプログラムが変更できるとしても残ります：後でその未定義のバイトを使うと、通さずに拒否します。
  - `CALL` を持つプログラムは、引き続き `MOVE` で印を運びません。
  - 呼ばれたプログラムが引数の終わりより後ろ、レコードの残りに入れたものは印を保ちます：後でそのバイトを使うと拒否されます。
- Micro Focus の `ACCEPT ... FROM ENVIRONMENT` が未定義のまま残したものも運ばれません：HRLHLHPDF801 はその項目が未定義だとしか言っていないので、それを `MOVE` することがエラーです。
- 検査するのはレコード領域にあるプログラム自身の項目と、`MOVE` がそのバイトを運んだ先の項目だけで、そこを指す項目は検査しません。また、記述上レコードが領域より短くなりうるファイルだけが対象です。
- バイト自体は空白です。これは、何も指定されていない場合にプログラムが見るものです。`READ ... INTO` は読み込んだレコードだけを転記するので、それを受け取る項目の残りは、`MOVE` が埋めるのと同じく空白になります。
- Java は文の開始時にその位置を検査するので、`FROM` または `BY` がそのような項目を使う `PERFORM VARYING` は変換されません。

GnuCOBOL の規則では、制御文字は `LINE SEQUENTIAL` ファイルに書き出されず、`FILE STATUS` は 71 になります。また、制御文字を含む行を読むと 09 になります。タブとその他いくつかは、読むときにはエラーになりません。IBM では他の文字と同じように書き出され、読み込まれます。

`RECORD DELIMITER`、`PADDING CHARACTER`、`VALUE OF` は何もしません。ブロックもテープもないためです。GnuCOBOL に限り、`RECORD DELIMITER IS LINE-SEQUENTIAL` はファイルを `LINE SEQUENTIAL` にします。

浮動挿入記号を持つ PICTURE には長すぎる数値についても同じことが言えます。cobc 3.2 は -10156.00 を `PIC +(4)9.99` に `-0156.00` として転記します：失われた桁が、それでもゼロ抑制を終わらせるためです。`cobaltite run` はそれを ` -156.00` にします。

### 文字が数字でない数

`USAGE DISPLAY` の数字項目が数字でない文字を持ち、文がそれを数として読むとき（算術、比較、他の用途の数への `MOVE`、添字、`SORT` のキー）、何が起きるかは規則 `run.invalid-zoned` が決めます。対象は各桁、符号を含む文字、および独立した符号です：

- GnuCOBOL は `"low-four-bits"` で、cobc 3.2 により `-std` のすべての値で実測しました（`PROBE62`）。各桁はその文字の最後の 4 ビットで、10 から 15 も含み、エラーにはなりません。`'AB1'` は 121、`' 1 '` は 10、`'1:2'` は 202、`PIC 999` の `'-12'` は 1312 です。符号を含む文字は、ゾーンが負のもののゾーン X'7_' なら負です：`PIC S999` の `'12}'` は -133 です。独立した符号は `-` のときだけ負なので、`'*012'` は 12 です。
- IBM と COBOL 85 標準は `"error"` で、根拠は `open` です：このようなデータの結果は未定義です。標準の VI-70 と XVII-96、および Enterprise COBOL 6.4 の Programming Guide の 53 ページの "Checking for incompatible data"（デフォルトの `NOINVDATA` では結果が `OPTIMIZE` にさえ依存します、377 ページ）を参照してください。プログラムはエラーで終わり、エラーは項目とそのバイトを示します。桁は `0` から `9`、符号を含む文字はその項目の符号のいずれか、独立した符号は `+` か `-` でなければなりません。`INVDATA` と `NUMCHECK` には従いません。
- Micro Focus は `"error-163"` で、そのマニュアルによります：中間コードはデフォルトで実行時エラー 163 で終わります。デフォルトでオンの実行時スイッチ `F` がそれを検査するためです（Visual COBOL 8.0 と 11.0 の HRRTRHRTSW0E、COBRT163 "Illegal character in numeric field"）。`CHECKNUM` なし（デフォルト）のネイティブコードはデータを有効とみなし、結果は未定義です（"Incompatible Data"、HRLHLHDPF60RU033、旧ナレッジベース記事 3791 と 2343）。そのため `cobaltite run` は中間コードと同じように実行します。無効な文字は IBM と同じで、エラーは項目とそのバイトを示し、続けて `(error 163, COBRT163: the characters of a numeric item do not agree with its picture)` を示します。`SPZERO` はデフォルトではないので、空白もゼロではありません（HRCDRHCDIR64）。`CHECKNUM` とスイッチ `-F` には従いません。ソース中の `SPZERO` には従います。下の「SPZERO」を参照。

オンラインの資料でも IBM は open のままで、Micro Focus については上のページが見つかりました（2026-12-17 に検索。ページは `reference/` にあり、その README を参照）：

- IBM：ibm.com/docs の Enterprise COBOL 6.4 の `ZONEDATA` のページ：既定の `PFD` ではすべてのデータが有効とみなされ、`MIG` と `INVDATA(FORCENUMCMP)` だけが比較でゾーンを無視します。IBM Support の technote 531373（無効なデータでは結果は保証されず、`OPT` レベルによっても異なりうる）と APAR PH37328（`NOINVDATA`：プログラムは無効なデータを処理しない）。z/Architecture Principles of Operation SA22-7832-13 の `PACK` はゾーンを無視しますが、コンパイラがそれを使うとは限りません。
- Micro Focus：実行時スイッチ `F`（amc.rocketsoftware.co.jp の Visual COBOL 8.0 と 11.0 の HRRTRHRTSW0E）は中間コードと `CHECKNUM` で生成したコードだけを検査し、それ以外では結果は有効ではありません。旧ナレッジベース記事 3791 と 2343（現在は community.rocketsoftware.com）：`CHECKNUM` なしのネイティブコードはデータを有効とみなし、結果は未定義です。既定でエラー 163 になるのは中間コードだけです（COBRT163、microfocus.com の Reuze Developer 6.0 のヘルプ）。
- 見つからなかったもの：microfocus.com/documentation の Visual COBOL のページは 403 か 444 を返します。Wayback Machine には HRRTRHRTSW0E と HHPFCHPERF0E の写しがなく、HHPFCHPERF0E は amc.rocketsoftware.co.jp にもありません（404）。
- 使った検索語：記録は [evidence.md](evidence.md#invalid-zoned-search-terms) にあります。

字類条件 `NUMERIC` はこの規則に依存しません。Java はこのような数を同じように読みます（`Cobol.fromZoned`）。Micro Focus ではエラー 163 になるのも同じです。コンパイルしたプログラムも、コードが自分で数を読むところを含めて同じです。このような項目から別の `USAGE DISPLAY` の数字項目への `MOVE` には独自の規則があります。次の節を参照してください。

### 文字が数字でない DISPLAY の数の MOVE

GnuCOBOL では、`USAGE DISPLAY` の数字項目から別のそのような項目への `MOVE` は、小数点で位置を合わせて文字を転記します。文字が数字でなくても同じです（`run.zoned-moves = "by-characters"`）。Micro Focus、IBM と規格は `"by-value"` です：数値を転記するので、そのような文字は `run.invalid-zoned` によりプログラムを終了させます。

cobc 3.2 で 2026-12-23 に実測し、`-std` のどの値でも同じでした（`acu` と `acu-strict` は `-fno-console-is-crt` を付けて実行）：

| 送出し側 | 受取り側 | 結果 |
| --- | --- | --- |
| `'12A'`，`PIC 999` | `PIC 9999`、`PIC 99`、`PIC 99V99` | `012A`、`2A`、`2A00` |
| `' 1 '`，`PIC 999` | `PIC 9999`；`PIC 999` | `0010`；` 1 `、バイトはそのまま |
| `'-12'`，`PIC 999` | `PIC S9999 SIGN LEADING SEPARATE` | `+0-12` |
| `'12y'`，`PIC S999`（-129） | `PIC S9999`、`SIGN LEADING`、`TRAILING SEPARATE` | `012y`、`p129`、`0129-` |
| `'12:'`，`PIC S999` | `PIC 9999` | `0120`、送出し側は `120` になる |
| `'-1A2'`，`PIC S999 SIGN LEADING SEPARATE` | `PIC S9999` | `01Ar` |
| `'-12A'`、`'-12 '`、`'-000'`、同上 | `PIC S999` | `12A`、`12p`、`00p` |
| `'1?2'`，`PIC 999`；`'12:'`，`PIC S999` | `PIC 9(4) BINARY` | 252；130 |
| `'12:'`、`'12 '`、`'1A2'`、`'12y'`，`PIC S999` | `PIC XBXXX` | `1 20 `（送出し側は `120` になる）、`1 2  `、`1 A2 `、`1 29 ` |
| `'12:'`、`'1A}'`，`PIC S999` | `PIC X(5)`；`X5(2:3)` | `120  `、`1A0  `、送出し側も同じく変わる；` 120 ` |
| `'*1:'`，`PIC S999 SIGN LEADING SEPARATE` | `PIC XBXXX` | `1 :  `、送出し側は `+1:` になる |
| `'12:'`，`PIC S999` | 集団項目 | `12:  `、バイトのまま、送出し側は変わらない |
| `'45:'`，`ZS(I)`、`PIC S999` | `PIC 9999` | `0450`、`ZS(I)` は `450` になる |

ここから得た規則：

- 記述（桁数、小数部、符号とその位置）が同じなら、バイトをそのまま転記します。
- そうでなければ、受取り側の各桁は送出し側の小数点から同じ位置の文字を受け取り、送出し側にその桁がなければ `0` です。空白と X'00' は `0` になります。
- 送出し側の符号を含む文字は、数字ならその数字、`p` から `y` ならその数字で負、それ以外は `0` です。独立した符号は `-` のときだけ負です。
- 受取り側の独立した符号は `+` か `-` です。桁に含む負の符号は、その文字が何であってもビット X'40' を立てます（`A` は `A` のまま、`?` は X'7F' になる）。正の符号は文字を変えません。
- 送出し側の無効な符号は送出し側で有効に直されます：桁の中なら `0`（空白は除く）、独立した符号なら `+` です。同じ `MOVE` でその後の受取り側は直された送出し側を受け取ります。
- 英数字と英数字編集の受取り側は上のとおり読んだ数字を受け取り、符号の位置の空白は残ります。送出し側は zoned の受取り側と同じく有効に直されます。集団項目の受取り側はバイトをそのまま受け取ります。
- 2 進と浮動小数点の受取り側は `run.invalid-zoned` が読む数値を受け取ります。

次の場合は理由を示して拒否します。cobc 3.2 が文字を転記する規則にまだ従っていないためです：

- 数字編集項目へ：空白は残り、浮動挿入記号は空白の後に来ます（`' 1 '` を `$$$9` へ転記すると `  1$`）。
- パック 10 進項目へ：最後の桁が `-std` によって違います（`'12:'` は `default` で 0120、`ibm` で 012:）。
- 日本語（national）項目と DBCS 項目へ：cobc 3.2 は `USAGE NATIONAL` が未完成だと言い、1 バイトの文字を転記します。
- 送出し側とバイトを共有する項目へ（`REDEFINES` による）。記述が同じ場合は除きます：cobc はゼロか送出し側のバイトを返し、数字でも同じです（`PIC S999` の `123` を重なる `PIC 9999` へ転記すると `0000`、`-123` を `PIC 999` へ転記すると `00p`）。
- 添字、部分参照または `OCCURS DEPENDING ON` を持つ送出し側の符号が無効で、複数の項目へ転記するとき：前の受取り側が送出し側の位置を変えることがあり、そのとき cobc は元の位置で符号を直しません（`MOVE ZS(I) TO I A4`）。
- PICTURE に `P` がある項目から、またはその項目へ。実測していません。

`cobaltite run` とコンパイルしたプログラムはこのとおりに動きます（cobaltite-interp のテスト `zoned_moves`、`zoned_moves_to_characters` と `zoned_moves_refused`、`tests/compile/zoned-moves-gc.cbl`）。Java ができることはそれより少なくなります（cobaltite-java の `zoned_moves`）：

- 文字が数字なら数値を転記します。文字の項目へも同じです。
- 数字でない文字を zoned の項目または文字の項目へ転記するときは Java 独自の文で拒否します。`run` は cobc と同じくそれを転記します（`PIC S999` の `'1A2'` を `PIC XBXXX` へ転記すると `1 A2 `）。
- 負のゼロを符号付きの zoned の項目へ転記するときは Java 独自の文で拒否します。cobc と `run` では負のまま残ります（`-000` は `00p`）。
- 上で拒否する場合は同じ文で拒否します。

### ポインタ

規則 `run.pointers` は、プログラムがどのポインタを持つかを示します：`ibm` は Enterprise COBOL 6.4 の Language Reference によるもの、`gnucobol` は cobc 3.2 の動作、`micro-focus` は Visual COBOL 8.0 の Language Reference によるものです。そのバイトの順序は `COMP-5` のものです（上記を参照）。

| | IBM | GnuCOBOL | Micro Focus |
| --- | --- | --- | --- |
| `USAGE POINTER`、`POINTER-32` | 4 バイト | 8 バイト | 4 バイト |
| `PROCEDURE-POINTER`、`FUNCTION-POINTER`、`PROGRAM-POINTER` | 8、4、✘ | それぞれ 8 | 4、✘ マニュアルにない、4 |
| 送出し側としての `ADDRESS OF` | `WORKING-STORAGE`、`LOCAL-STORAGE`、`LINKAGE` の項目 | `BASED` 項目も | `FILE SECTION` のものも |
| `SET ADDRESS OF` | `LINKAGE` のレベル 01 または 77 のレコード | および `BASED` 項目；他のレコードに再定義されるレコード、および外側のプログラムの `GLOBAL` 項目は不可（cobc がコンパイルしない） | IBM と同じ |
| `SET ... UP BY`、`DOWN BY` | ✘ マニュアルにない | ✔ | ✔ レコードの中で。その外ではエラー |
| 比較 | `=` と `NOT =`、`NULL = NULL` は不可 | `<`、`>` なども | IBM と同じ |
| `MOVE`、`MOVE CORRESPONDING`、`INITIALIZE` | 認められていない；除外される | 転記される；`NULL` に設定される | 認められていない；`REPLACING` なしでは `NULL` に設定される |
| `DISPLAY` | 10 桁；手続きポインタと関数ポインタは不可 | `0x` と 16 進 16 桁 | 認められていない |
| `BY REFERENCE`、`BY CONTENT`、`BY VALUE` | ✔ `ADDRESS OF` も | ✔ ただし `BY VALUE ADDRESS OF` は不可（cobc 3.2 が誤って扱う） | IBM と同じ |
| `ALLOCATE`、`FREE` | ✔ `CHARACTERS` または `LINKAGE` のレベル 01 か 77 のレコード、`INITIALIZED`、`LOC 24` と `31`、`RETURNING` | ✔ `BASED` 項目の。小数部を持つ長さは不可 | IBM と同じ |
| `SET ... TO ENTRY`、ポインタによる `CALL` | ✔ 入れ子プログラムの `ENTRY` は不可 | ✔ 未知の名前は `NULL` になる | IBM と同じ |
| Java | ◐ [Java への変換](#java-への変換)を参照 | ◐ 同左 | ◐ 同左 |

Micro Focus の `USAGE EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER` は拒否されます。`THREAD-POINTER` はアドレスと同じ長さです（注 ⁶）。それ以外の大きさを示すマニュアルはありません：Visual COBOL と Enterprise Developer 3.0 から 11.0 の `USAGE` 句にも、Net Express 3.1、4.0 と Server Express 2.0 のものにもありません。`CBL_EVENT_OPEN` などのルーチンのページは手元にありません。その `OPEN`、`CLOSE`、`SET`、`WAIT` には、実行時システムのスレッドも必要で、`THREAD-POINTER` を使う `START` と `WAIT` も同じです。

アドレスはコンピュータのものではなく、インタプリタのものです：項目のバイトに入った数値なので、集団項目やファイルの `MOVE` で保たれます。

- アドレスが二度割り当てられることはないので、なくなった記憶域へのポインタ、たとえば終了したプログラムの `LOCAL-STORAGE`、取り消されたプログラムの記憶域、`FREE` が返した記憶域へのポインタは、使われた場所でエラーになります。アドレスを持たない `LINKAGE` の項目、`NULL` の `CALL`、`ALLOCATE` が与えたものでないアドレスの `FREE` も同様です。IBM のマニュアルはその場合に何が起こるかは定義されていないとしており、cobc 3.2 は他の記憶域を読むか、クラッシュするか、何もしません。GnuCOBOL についてわかっている違いは、アドレスの数値が異なることを除けば、これだけです。
- `INITIALIZED` のない `ALLOCATE` はゼロを与えます。
- 呼び出し側が渡さなかったパラメータは、IBM ではマニュアルのとおりアドレスを持たず、GnuCOBOL では cobc 3.2 と同じくその `ADDRESS OF` が `NULL` です。

Micro Focus での、ポインタを含む `INITIALIZE`：

- 既定で有効な指令 `INITPTR` によりポインタを `NULL` に設定します。`NOINITPTR` ではそのまま残します。
- `INITIALIZE ... REPLACING DATA-POINTER BY` または `PROGRAM-POINTER BY` と項目を指定すると、その種類の各ポインタを、`SET` と同じようにその項目に設定します。
- 既定で有効な指令 `FASTINIT` では、集団項目の各表で、項目が設定される前に、最初の要素がその `FILLER` 項目とポインタを他の要素に与えます；`OCCURS DEPENDING ON` を持つ表の後、および可変長の項目の中では行いません。`NOFASTINIT` ではそれらをそのまま残します。
- ここにあるマニュアルの `FASTINIT` については HRLHLHPDF90B のその一文しかありません：その指令のページ（GUID-4ADDAE29）は Visual COBOL と Enterprise Developer 5.0 から 11.0 の目次にありますが、ページそのものはないので、上の場合は引き続き拒否されます。
- `REPLACING OBJECT-REFERENCE` は、オブジェクト参照が IBM についてしか実行されないため拒否され、`REPLACING FUNCTION-POINTER` はすべてについて拒否されます。IBM と GnuCOBOL についてのポインタの種類も同様に拒否されます。

`FUNCTION-POINTER` の大きさはどのページも述べていないので、そのような項目は拒否されます：

- Visual COBOL と Enterprise Developer 3.0 から 11.0 では、予約語の表（MF12）、`JSON GENERATE`、`JSON PARSE`、`XML GENERATE` が扱わないもの、そして `PIC S9(9) COMP-5` をそれで再定義する `JSON GENERATE` の例（GUID-7D25F3CC）にしかありません。
- Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 には C の関数ポインタしかありません。

[CICS](cics.md) では、`ADDRESS OF DFHCOMMAREA` は COMMAREA のアドレスであり、`EXEC CICS ADDRESS COMMAREA` が与えるものも同様です。`LINK` が実行したプログラムの記憶域はその後なくなりますが、`GETMAIN` が与えたものはなくなりません。

### Micro Focus の画面

画面に対する `ACCEPT` と `DISPLAY`、`SCREEN SECTION`、`CONSOLE IS CRT`、`CURSOR`、`CRT STATUS` は、`--dialect MF` で Visual COBOL 8.0 のマニュアルに従って実行されます。端末がない場合は、入力の記述に[キー](input.md#キー)が必要です。このいずれもコンパイラとは比較していません。コンパイルされたプログラム（`cobaltite compile`）もこれを実行します。

サポートしているもの：`AT` と `(line, column)` による位置、複数のフィールドとしての集団、何かを消去する表意定数、色、および下記のものを除く `WITH` の後のオプション。番号で呼び出されるルーチンのうち、あるのは機能 1 の `X"AF"` だけで、これはファンクションキーを有効にします。最初は無効なので、`ACCEPT` はそれらを拒否します。

`BACK` と `FORE`（あるプログラムの `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7` のようなもの）は構文解析されますが、厳格モードはどの方言についても報告し、`run` は拒否します：どのマニュアルにもないからです。指令 `MS` の `ACCEPT` と `DISPLAY` のページ（HRLHLHDMSO01U908 から U911。Visual COBOL と Enterprise Developer 3.0 から 11.0 で同じ）には `BACKGROUND-COLOR` と `FOREGROUND-COLOR` しかなく、予約語の表には ACUCOBOL-GT の `GO-BACK` しかありません。Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 にはどちらの語もなく、`MS` の構文はここにない本（Net Express 3.0 の lrasyn にある「Language Reference – Additional Topics」）に任せています。`BCOLOR` と `FCOLOR` も構文ではありません：`CONTROL` 句の項目の値の中の語で、プログラムの実行時に読まれます（HRLHLHPDF509）。

マニュアルが示していないもので、ここに書いたとおりに扱うもの：

| 問題 | 扱い |
| --- | --- |
| 指定がない場合の `PROMPT` の文字 | 空白 |
| 何かを消去するだけの `DISPLAY` が終わる位置 | 開始した位置 |
| `TO` だけを持つ画面項目の `DISPLAY` | 表示しない |
| 画面を使っている間のコンソールに対する `DISPLAY` と `ACCEPT` | 同じ画面上で、カーソルの位置から続ける |

次のものは、何をするかわからないため拒否されます：

- 行のない位置、または桁のない位置。
- `DISPLAY` の中の `SIZE` 付きの `SPACE`：それでも画面の残りを消去するかどうか。
- `CONTROL` の項目の中の、そのどの語でもないテキスト（HRLHLHPDF509 は何らかの語でなければならないとしか述べていない）、および色の前の `NO`。
- `CURSOR` の位置がどのフィールドにもないときにカーソルを置く場所：Language Reference（Visual COBOL 11.0 の HRLHLHPDF205、Server Express 2.0 の lrpdf2）ではその後の次のフィールド、なければ最初のフィールド、"Adis" の本（Visual COBOL 11.0 の BKCICIADISS018、Object COBOL 4.1 の uiadis）では最初のフィールドの先頭です。
- 最後のフィールドから先に進んで終わった `ACCEPT`（`AUTO` など）の後の `CRT STATUS`：Language Reference は文字の 1（"PIC 9 DISPLAY"）、"Adis" の本は数値の 1 としています（BKCICIADISS031、032）。
- 32 未満の文字の `DISPLAY`（何かを消去するものを除く）："Adis" の本では、そのコードの文字を表示します。たとえば 7 はひし形で、"or in some environments a space" です（BKCICIADISS011）。

これらの拒否と、下のウィンドウ構文と Adis のバッファーの拒否は、どれも「マニュアルが決めていない動作」の登録表の点で、`USC003` から `USC046` です（[unspecified-behaviour.md](unspecified-behaviour.md)）。メッセージは元の文を保ち、コードと調べた場所を加えます。どれにも測定元も記録された選択もないので、`[unspecified]` や `--unspecified` のどのレベルでも受け入れません（テストは `crates/cobaltite-interp/tests/unspecified_screens.rs` と `crates/cobaltite-rules/tests/unspecified_screens.rs`）。

この 2 つの食い違いは、バージョンの間ではなく、同じバージョンの中にあります。Object COBOL 4.1 と Server Express 4.0 SP2 では、それぞれ同じバージョンの Language Reference（lrpdf2）と "Adis" の本（uiadis）の間で食い違っており、Visual COBOL 8.0 と 11.0（HRLHLHPDF205 と BKCICIADISS018、032）も同じです。Visual COBOL と Enterprise Developer 3.0 から 11.0、Net Express 3.0 から 4.0、Server Express 2.0 と 2.2 SP1 の Language Reference は同じことを書いています。microfocus.com の Visual COBOL 2.3 から 5.0 の英語ページもこれらと一致します。2026-12-17 に "Micro Focus "CRT STATUS" "auto-skip" last field key-code-1 value 1" と "Micro Focus "CURSOR IS" ACCEPT position "does not correspond" input field "next such field" Adis "first field"" で検索しましたが、どちらかを決めるページは見つかりませんでした。

"Adis" の本（Visual COBOL 11.0、BKCICIADISS001 から 067）はさらに次のことを述べています：数字編集フィールドの打ち込めない文字の上にある `CURSOR` の位置は、その後の打ち込める次の文字へ、なければ最初のフィールドへ進みます（BKCICIADISS018）。固定形式で数値を打ち込む例は、ランタイムのテストになっています。

"Adis" の本は、さらに 4 つの点で `run` の動作と一致しており、テストで固定しています（`crates/cobaltite-interp/tests/screens.rs`）：

- `SCREEN SECTION` の項目には作業領域があります。データからそこへ転記するのは `DISPLAY` だけ、そこから転記するのは `ACCEPT` だけなので、間に `DISPLAY` のない 2 回目の `ACCEPT` は、1 回目が残した内容から始まります（BKCICIADISS017）。
- グループの各基本項目はそれぞれ 1 つのフィールドで、`FILLER` は位置を占めるだけです。画面のその位置にある内容は変わりません（BKCICIADISS013、015）。
- `AT` の位置が画面の外にあると、画面は 1 行上にスクロールします。グループのうち画面を超える行は失われます（BKCICIADISS021）。
- 項目は画面上でバイト数と同じ桁数を占め（EUC などの DBCS エンコーディングで、記憶域と表示のサイズが異なる文字を除く）、2 進項目は格納されたバイトのまま表示されます（`9(4) COMP` は 2 桁）。数字を先に `USAGE DISPLAY` に変換するのは ANSI の `DISPLAY` だけです（BKCICIADISS008、009）。

Backspace と Delete は、ページの記述どおり Adis の復元バッファーとオーバーフロー バッファーを後入れ先出しで使います（Server Express 4.0 SP2 の `uikeyc` の Standard Adis Key Functions にある Backspace Character、Delete Character、Insert Single Character と各クリア機能、Visual COBOL 11.0 BKCICIADISS043 の機能 14）。各規則はテストで固定しています（`crates/cobaltite-runtime/src/screen.rs`、`crates/cobaltite-interp/tests/screens.rs`）。

- 復元バッファー：上書き入力、Delete（数値では除く）、Clear to End of Field、Clear Field が文字を入れます。置換モードの Backspace は最後に入った文字を戻します。バッファーが空ならスペース、数値ならゼロです。
- 上書き入力が文字を入れるのは、ADISCTRL のオプション "Auto-restore during backspace in replacement editing mode" のデフォルトが "previously overtyped characters" を復元するからです（BKCICIADCFS023）。スペースを入れるオプション 2 は使えません：`run` は ADISCTRL ファイルを読みません。
- オーバーフロー バッファー：Insert Single Character でフィールドの末尾から押し出された文字が入ります。両モードの Delete と挿入モードの Backspace は、フィールドの残りを左へ詰め、末尾をここから埋めます。
- ゼロ抑制のない数値は文字と同じように編集します。"Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields"（Server Express 4.0 SP2 の `uiadis`）だからです。Backspace は小数点の左でも復元バッファーの最後の数字を戻し、数字だけを消すクリアはその数字を入れます。
- ページが述べていないところの読み方：バッファーに大きさの上限はありません。挿入モードで打ち込んで押し出された文字も、Insert Single Character キーと同じくオーバーフロー バッファーに入れます。1 文字が複数の文字を上書きしたとき（2 バイトの文字が 1 バイトの文字 2 つを上書き）は、それらを 1 つとして入れ、Backspace はまとめて戻します。戻す先よりバイト数の多いものは後ろのスペース（フィールドの末尾では前のスペース）を使い、スペースがなければ収まらないので、"not valid for the field" の文字と同じくスペースを入れます。Undo はバッファーを変えません。再入力用のバッファーは持ちません。Retype Character の機能を持つキーがないからです。
- サポートしないもの（別のフィールドへの移動や `ACCEPT` の終了でバッファーが空になるかをページは述べておらず、空にすると書かれているのは Clear Screen だけ）：カーソルがそのフィールドに入る前にバッファーに入った文字を Backspace や Delete が取り出すとき、また前の `ACCEPT` が文字を残した後に空のバッファーに当たるとき。どちらの読み方でもスペースになるなら実行します。
- ゼロ抑制のある数値でサポートしないもの：小数点の左での Backspace（そこで数字を打った直後を除く。ページは "slightly different" とだけ述べる）；数値を 1 桁長くした数字を別の位置で取り戻すこと。すべての数値でサポートしないもの：クリアが数字以外も取ったとき、またはゼロ抑制のある数値から取ったときに、それを取り戻すこと。
- 検索の記録：[evidence.md](evidence.md#mf-backspace-replace-mode)。

次のものはまだ実装していません：`ACCEPT` の中の `SIZE`；`TIME-OUT`；`CONTROL` の項目の中の `PROTECT`、`GRID`、`LEFTLINE`、`OVERLINE`、`TAB`、`ECHO`；`SCREEN SECTION` の中の `OCCURS` と `GLOBAL`；`USING` または `FROM` を伴う `SECURE`；`SEPARATE` でない符号付きの数値；文の中で画面項目の後に置かれたオプション；入れ子プログラムを囲むプログラムの画面。

ACUCOBOL-GT のウィンドウ構文（Micro Focus では指令 `PREPROCESS"window1"` があるときに使えます。Visual COBOL 11.0 の書籍 "ACUCOBOL-GT window syntax"、BKUIUIWNSY、および Server Express 4.0 SP2 の uiwnsy）は解析されます：`DISPLAY WINDOW`、`DISPLAY LINE`、`DISPLAY BOX` とその任意の順の指定、`CLOSE WINDOW`、`ACCEPT` の `BEFORE TIME`（BKUIUIWNSY01IMG から 03IMG、BKUIUIWNSYS003F001 から F003）。この指令は BOX、BOXED、CENTERED、POP-UP、SCROLL、SHADOW、WINDOW、WRAP を予約し、`ENDP` の前に COLOR をプリプロセッサに渡すと COLOR も予約します（BKUIUIWNSYS002、004）。プリプロセッサへの指令のうち COLOR と NOERRQ は受け付け、AUTOCLOSE は拒否します。この構文は Micro Focus だけのものなので、ほかの方言の `FLAG` は `DISPLAY WINDOW`、`LINE`、`BOX` を報告します。ページにはアイコンがありません。

次のものを実行します（BKUIUIWNSYS003F001 から F003、uiwnsy）：

- `LINE`、`COLUMN`、`SIZE`、`LINES`、`ERASE`、`REVERSED`、`POP-UP AREA` のある `DISPLAY WINDOW`。指定がない、ゼロ、または画面の外にある位置は、一番上の行または最初の桁になります。指定がないかゼロの大きさは画面の端までです。`REVERSED` はウィンドウの前景色と背景色を入れ替え、`ERASE` を含みます。`POP-UP AREA` の項目には "system information" が入ります。ここではウィンドウの番号を 10 桁で入れます。`TITLE` は `BOXED` がなければ何もせず、`NO SCROLL` と `NO WRAP` は注記にすぎません。
- `DISPLAY WINDOW` の色はウィンドウの色です：`ERASE` はその色でウィンドウを消去し、ウィンドウの中の `ACCEPT` と `DISPLAY` は色を指定しないときその色を使います。`HIGHLIGHT` または `LOWLIGHT` の輝度も同じです。ウィンドウが指定しないものは現行のウィンドウから受け継ぎます。Micro Focus のページにはこれらの指定がありますが、その働きは書かれていないので、ACUCOBOL-GT 8.1.3 の Reference Manual に従います（6-148、6-149 ページ；テスト `window_colours_are_the_defaults_in_the_window_acu_6_148_6_149`）。
  - `FOREGROUND-COLOR` と `BACKGROUND-COLOR` は 0 から 7 です（BKUIUIWNSYS003F003）。
  - 色を指定せず、色を指定したウィンドウの中にもないウィンドウは、画面と同じく、そこにある色をそのままにします。
- `REVERSED` は、ウィンドウの中のすべての `ACCEPT` と `DISPLAY` の色を入れ替えます。文が指定した色も入れ替えます。"affects every ACCEPT and DISPLAY statement in the new window" だからです（BKUIUIWNSYS003F003、uiwnsy；6-148 ページ；テスト `reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003`）。
- COLOR をプリプロセッサに渡したときの `WITH COLOR` は、BKUIUIWNSYS003F003 の表のとおりです（テスト `window_with_color_bkuiuiwnsys003f003`）：
  - 前景は黒 1 から白 8、背景は黒 32 から茶 224、低輝度 2048、高輝度 4096；
  - 0 は "the default system attribute"：前景は白、背景は黒です。"The default run-time system attribute is white foreground on black background, unless defined otherwise in the terminfo database" だからです（Server Express 4.0 SP2 の uidatt。ここには terminfo データベースはありません）。Micro Focus のこのページは、指定のない色を現行のウィンドウの色とする ACUCOBOL-GT のマニュアル（6-26 ページ、規則 3）より優先します；
  - `FOREGROUND-COLOR` または `BACKGROUND-COLOR` があれば、ページのとおりその色は無視し、輝度は使います。
- `CLOSE WINDOW`：ウィンドウの下にあったものをもう一度表示し、そのウィンドウを作ったときに現行だったウィンドウが再び現行になります。開いているどのウィンドウも入れていない内容の項目はエラーです。ページはそのとき "undefined results" としているためです。
- 現行のウィンドウの中の位置付きの `ACCEPT` と `DISPLAY` は、ウィンドウの隅から数え、ウィンドウの中に収まります。ウィンドウは "a virtual terminal screen" だからです：テキストはウィンドウの次の行に続き、ウィンドウに入らない部分は捨てられます。`DISPLAY SPACES UPON CRT` はウィンドウを空白にし、見た目は変えません。コンソールに対する位置なしの `ACCEPT` と `DISPLAY` はウィンドウの中には入りません。
- 100 分の 1 秒単位の `BEFORE TIME`：時間内に何も打たれなければ `ACCEPT` は終わり、最初の文字で時間の計測は止まります。端末があるときだけです。

次のものは拒否します。ページが何が起こるかを述べていないためです：

- `DISPLAY LINE`、`DISPLAY BOX`、`BOXED`、`SHADOW`：どの文字で描くか（"the line-drawing set of the terminal"、または "equivalent ASCII characters"）。ACUCOBOL-GT 8.1.3 のマニュアルも、これを端末と自身のランタイムの設定 DOS_BOX_CHARS と SHADOW-STYLE に任せています。検索記録は [evidence.md](evidence.md#acu-window-characters)。
- `REVERSED` のあるウィンドウの中：`REVERSE-VIDEO`。色を入れ替え直すかどうかを示すページがないためです。文またはウィンドウの `HIGHLIGHT`、`LOWLIGHT`、8 以上の色。色を入れ替えるとき輝度が前景についていくかどうかを示すページがないためです（BKUIUIWNSYS003F003；ACUCOBOL-GT 8.1.3、6-148 ページ）。
- `WITH COLOR` の中（BKUIUIWNSYS003F003、uiwnsy）：反転表示 1024（ウィンドウを消去もする `REVERSED` と同じかどうか）、下線 8192 と点滅 16384（ウィンドウに何をするか）、そして白の背景です。ページはほかの背景が 32 ずつ増えるのに 25 とし、ACUCOBOL-GT 8.1.3 のマニュアルは 256 としています（6-25 ページ）。表の値の和でない値はエラーです。
- 画面の端を越えるウィンドウ：ページは "extends off the screen" としか述べていません。
- ウィンドウの中で：位置なしの `ACCEPT` または `DISPLAY`（その項目は "do not appear in the windows"）、`CURSOR`（ウィンドウの隅から数えるかどうか）、ウィンドウの最後の行より下の位置（ウィンドウが上がるのか画面が上がるのか）。
- ウィンドウを作った後の、`DISPLAY SPACES UPON CRT` 以外の消去：`BLANK`、`ERASE`、`ALL X"01"`、`ALL X"02"`、位置を指定した `SPACE`。
- 最後に開いたものではないウィンドウの `CLOSE WINDOW`：ページはその後どのウィンドウが現行になるかは述べていますが、その後に作られたウィンドウの何が表示されるかは述べていません。
- `ON EXCEPTION` または `CRT STATUS` のある `BEFORE TIME`（時間切れでの終了が例外かどうか、どの状態になるか）、入力の記述にキーがあるときの `BEFORE TIME`、時間内に打たれた文字でないキー。
- ウィンドウ構文の開始時と終了時に何が再表示されるか。これは `AUTOCLOSE` のためのものです。

指令のどこかで `PREPROCESS"window1"` が成り立っていれば、厳密モードはソースを読むときにウィンドウ構文の制限を検査します（BKUIUIWNSYS004、uiwnsy。テストは `crates/cobaltite-parser/tests/dialects.rs` の `micro_focus_window1_*_bkuiuiwnsys004`）：

- `DISPLAY WINDOW`、`DISPLAY BOX`、`DISPLAY LINE`、`CLOSE WINDOW`、`EXIT PROGRAM` はそれぞれ単独の行に置く：その文のどの行にも、ほかの文、段落名、その他のテキストを置けません。ページが "any line which includes a windowing statement" で継続されるリテラルに触れているので、複数行にわたってもかまいません。後ろの終止符はその他のテキストに数えません。
- これらの文の行末を越えて英数字リテラルを継続しない。
- 固定形式のみ：自由形式と可変形式は、最初の語で 1 回だけ報告します。
- カラム 73 は "must not be used"。書かれたとおりに扱い、カラム 73 以降の空白以外の文字はすべて報告します。識別領域の一連番号も同じです。
- 前処理の有無にかかわらず、`COPY REPLACING` も `REPLACE` も使わない。
- ANS85 は "is implied" で、設定解除してはいけません：`NOANS85`、または `DIALECT"OSVS"` のようにそれを設定する指令は、それとウィンドウ構文がともに成り立つようになった指令で報告します。ソースの外の指令が両方を設定するときは、最初の語で報告します。

### GnuCOBOL の画面

`--dialect GC` では、画面に対する `ACCEPT` と `DISPLAY` および `SCREEN SECTION` が、cobc 3.2 が curses と既定の構成で行うのと同じように実行されます。このいずれもマニュアルによるものではありません：413 の小さなプログラムを cobc でコンパイルし、25 行 80 桁の端末で実行して、キーを打ち込みました。[tools/screens](../../tools/screens/README.md) に、それらのプログラム、ドライバ、および観察したものがあります：キーのまとまりごとの画面の内容と色、カーソル、ベル、そしてその後の項目、`CRT STATUS`、`CURSOR` です。端末なしのテストが同じプログラムを実行して比較し、各プログラムは同じ動作をするか拒否されるかのどちらかです：287 が同じ動作をし、117 が拒否され、9 は `COB_SCREEN_ESC` のような環境の設定に依存しますが、それは読み込みません。`GC+IBM` と `GC+MF` では拒否されます。cobc は `-std=ibm` と `-std=mf` では別のものを表示するためです。コンパイルされたプログラムもこれを実行します。

サポートしているもの：

- `AT`、`LINE`、`COLUMN` での `DISPLAY`。`HIGHLIGHT`、`LOWLIGHT`、`REVERSE-VIDEO`、`UNDERLINE`、`BLINK`、`BELL`、`ERASE EOL` と `EOS`、`BLANK LINE` と `SCREEN`、および色を伴うもの。複数のオペランドは順に並べて表示されます。
- 位置を指定した項目の `ACCEPT`。英数字、英数字編集、またはゾーン 10 進と数字編集の項目で、`UPDATE`、`PROMPT`、`SECURE`、`NO ECHO`、`AUTO`、`REQUIRED`、`FULL`、`TAB`、定数付きの `SIZE`、`TIMEOUT`、`ON EXCEPTION` を伴うもの。
- `USING`、`FROM`、`TO`、`VALUE`、`PLUS` 付きの `LINE` と `COLUMN`、同じオプション、集団を持つ `SCREEN SECTION`、およびフィールド間を移動するキー：Tab、BackTab、Up、Down、Home、End。
- 4 桁の `CRT STATUS`（数値として、または 3 バイトで）、`CURSOR`、`ACCEPT FROM ESCAPE KEY`、ファンクションキー F1 から F24、`CONSOLE IS CRT`、および画面を使っている間の位置指定のない `DISPLAY` と `ACCEPT`。

cobc がそこで行い、こちらでも同じようにしていること：

| 問題 | 動作 |
| --- | --- |
| 画面上にない行または桁 | 前のものが終わった位置 |
| `COLUMN` のない `LINE`、または `LINE` のない `COLUMN` | 1 桁目、または 1 行目 |
| 行または桁が 0 | 最後の `DISPLAY` または最後の `ACCEPT` が終わった位置から数える：それぞれ別に持つ |
| 画面を使っている間の位置指定のない `DISPLAY` | 1 行目の 1 桁目；`NO ADVANCING` がなければカーソルは次の行へ移る |
| 色 8 から 15、およびそれより大きい色 | 8 から 15 は、前景では `HIGHLIGHT` 付き、背景では `BLINK` 付きの 0 から 7；それより大きいものは色なし |
| `ERASE` と `BLANK` の色 | その文の色；一つの `DISPLAY` が前の `DISPLAY` から色を引き継ぐことはない |
| 受け付ける画面のフィールド中の空白 | `_` として表示される。ただし打ち込まれた空白は除く |
| フィールドが `REQUIRED` で空のとき、`FULL` で満たされていないとき、または数値が有効でないときの Enter | ベルが鳴り、カーソルはそのまま |
| `CRT STATUS` | 0000；F1 から F12 は 1001 から 1012、Shift 付きは 1013 以降；Tab と BackTab が端に達したときは 2007 と 2008；画面にフィールドがなければ 8000；`TIMEOUT` の後は 8001 |
| 画面のフィールド中の数値 | 数字を、空白を除いて整数として扱う；カーソルがフィールドを離れると格納された形で再表示される |
| `BEFORE TIME` | `TIMEOUT` と同じ。単位は秒 |
| 符号なし整数の `UPDATE` と `SIZE` | フィールドは `SIZE` 桁：表示された数値を、切り詰めるか後ろに空白を補う |
| 符号なし整数の `SECURE`、`NO ECHO`、`UPPER`、`LOWER` | すべての桁に `*`、何も表示しない、変化なし |
| `BELL` | それを持つ項目ごとに 1 回；フィールドが 1 つの受け付ける画面では、そのフィールドは 2 回 |
| 受け付ける画面での `BLANK` と `ERASE` | `BLANK SCREEN` は画面を消去し、`BLANK LINE`、`ERASE EOL`、`ERASE EOS` は何もしない |
| 数値の中での Backspace と Delete | 残りが左へ詰まり、末尾に 0 が入る |
| 最初のフィールドの先頭での Left、最後のフィールドの末尾での Right | 最後のフィールドの末尾へ、または最初のフィールドの先頭へ |

最後の 7 行は、[どのマニュアルも定めない動作](unspecified-behaviour.md)の一覧にある GnuCOBOL の行のために 2026-12-24 に測りました（ケース `u01a` から `u28e`）。

次のものは拒否され、それぞれメッセージに理由が示されます：

- cobc が受け付けないもの、またはクラッシュするもの：`ACCEPT` 文の句としての `ERASE` と `BLANK`（`SCREEN SECTION` の中のものは上の表）、`SCREEN SECTION` の中の `PROMPT`、`UPPER`、`LOWER`、`DISPLAY` の中での `SCREEN SECTION` の項目に対するオプション、位置指定はないがオプションを持つ `ACCEPT`。
- cobc が別の場所に置くもの：画面上にない位置での `ACCEPT`、その行の中で終わらないフィールド、フィールドの内側を指す `CURSOR`、`ACCEPT` の `ON EXCEPTION` の後の `ACCEPT` または `DISPLAY`。
- Esc。curses はその後に続くものがあるか待ち、次のキーと一緒に受け取るためです。
- 測定した範囲を超えるものに依存するもの：受け付ける画面での、英数字以外または数字だけでない PICTURE、空白を含む数値の中での Backspace と Delete、数値への挿入、最初に打ち込まれない符号、画面のフィールドに空白が打ち込まれた後の Backspace、Delete、挿入、`ZERO-FILL`、`RIGHT-JUSTIFY`、`GRID`、`SCROLL`、`CONTROL`、`SCREEN SECTION` の中の `OCCURS` と `SIZE`、そこでの `NO UPDATE` と `NO ECHO`、フィールドがないか複数ある受け付ける画面での `BELL`、`UPDATE` 付きの `BLANK WHEN ZERO`、`ACCEPT OMITTED`、`ACCEPT FROM CRT`、印字可能な ASCII 以外の文字、および 2 進数とパック 10 進数のバイト。

端末がない場合は、入力の記述に[キー](input.md#キー)が必要であり、その場合 `TIMEOUT` は拒否されます。

### XML と JSON

これらの文は、IBM の Language Reference と Programming Guide に従って IBM の規則で実行されます。`GENERATE` は cobc 3.2 の動作にも従います。これらは Micro Focus でも実行します。後述の [JSON](#micro-focus-の-json) と [XML](#micro-focus-の-xml) を参照。その他の方言では、何も調べていないため拒否されます。テキストはすべて UTF-8 で、IBM では国別の項目または集団項目の中にあれば UTF-16 です。その場合 `XML PARSE` は `XML-NTEXT`、`XML-NNAMESPACE`、`XML-NNAMESPACE-PREFIX` を持ち、`RETURNING NATIONAL` の場合も同様です。

二つのコンパイラは、とりわけ次の点で異なります：

| | IBM | cobc 3.2 |
| --- | --- | --- |
| 受取り側でテキストの後にあるもの | そのまま残る | 空白になる |
| 受取り側が小さすぎる場合 | `COUNT` は受取り側の大きさ | `COUNT` はテキスト全体の大きさ。XML では 1 多い |
| 空の要素 | `<A></A>` | `<A/>` |
| `WITH ATTRIBUTES` | すべての集団について | レコード直下の項目についてのみ |
| XML が持てない文字 | 拒否 | 要素 `hex.NAME` の中の 16 進数字。`XML-CODE` は 417 で、例外ではない |
| `XML-DECLARATION` | エンコーディング付き | エンコーディングなしで、改行付き |
| 表 | ✔ | 拒否：cobc は最初の出現しか取らない |

受取り側が小さすぎる場合、IBM では `COUNT` は "the count of character positions that were actually generated" です。これは受取り側の大きさとみなします。

次のものは、コンパイラが何をするかわからないため拒否されます：

- IBM について：
  - 1208 以外のすべての `ENCODING`、および国別のテキストについては 1200 以外。
  - DBCS 文字を持つ項目。
  - 最初の要素の属性を伴う `NAMESPACE`。
  - 国別でない項目に対して `JSON PARSE` が持つ ASCII 以外の文字。
  - `WITH DETAIL`。
  - `VALIDATING`（そのスキーマは z/OS XML System Services の Optimized Schema Representation（OSR、SC27-8714-03 の 634-636 ページ）で、その形式は公開されていません。SA38-0681-40 が示すのはそのアドレスを入れる制御域だけです（210 ページ））。
  - コンパイラオプション `XMLPARSE(COMPAT)` と同じ動作の `XML PARSE`。
- `XML PARSE` に対する整形式でない文書は、プログラムをエラーで終了させます。マニュアルにはわずかな例外のコードしかないためです：一致しない終了タグと、宣言されていない接頭辞のものです。これらは処理手続きに渡されます。
- Micro Focus の XML 構文：`ORGANIZATION IS XML`、`XD`、`IDENTIFIED BY`、`IS ATTRIBUTE`、`COUNT IN`、`NAMESPACE`、`PROCESSING-INSTRUCTION`、およびそのようなファイルの `OPEN`、`READ`、`WRITE`、`REWRITE`、`DELETE`、`START`、`CLOSE`。構文解析はされますが、それを含むプログラムは拒否されます。
  - そのページ（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHXMLS01 から HRLHLHXMLS17、および BKDIDIXMLOS002 と BKDIDIXMLES002 から 009 を含む XML 構文拡張のガイド）には、構文、状態コード、例があります。Net Express、Server Express、Object COBOL 4.1 にはこの構文がありません。
  - プリプロセッサが必要です：`$SET PREPROCESS(PREXML) ENDP`（BKDIDIXMLOS002、BKDIDIXMLEIDBC、HRLHLHXMLS16）。また `XD` には `TYPEDEF`、`EXTERNAL`、`THREAD-LOCAL`、`VALUE`、`ANY LENGTH` を書けません（BKDIDIXMLES004）。どちらも検査します：`PREPROCESS(PREXML)` がないと厳密モードはこの構文を報告し、`XD` にこれらの句があるとエラーになります。
  - HRLHLHXMLS16（「XML プリプロセッサの制約事項」、Enterprise Developer 2.1〜11.0、Visual COBOL 3.0〜11.0）のほかの制限も、「XML プリプロセッサを使用したアプリケーション」で検査します：`PREPROCESS(PREXML)` を指定したとき、または `XD` か `ORGANIZATION IS XML` のあるソース：
    - `XD` で使うレベル 78 はその `XD` で記述していなければならず、`XD` のレベル 78 はその `XD` と手続き部でだけ使えます（`check.data.xd-constant`）。句の中でも、ほかのレベル 78 の値の中でも同じです。このページは `XD` にレベル 78 を置くことを禁じてはいません。
    - XML ファイルの `READ` と `WRITE` の `AT END` と `INVALID KEY` はエラーです（`check.files.xml-phrase`）。ページが挙げていない `NOT AT END` と `NOT INVALID KEY` は拒否します。同じプログラムのほかの編成のファイルではこれらの指定を使えるというのは、「代わりに XML FILE 状態変数を使用する」からのこちらの読み方で、ページの文言ではありません。
    - データ部の `PREXML--` で始まる名前はエラーです（`check.names.prexml`）。
    - テスト：`crates/cobaltite-interp/tests/micro_focus.rs` の `level_78_of_an_xd_stays_in_it`、`xml_files_have_no_at_end_or_invalid_key`、`prexml_names_are_kept_for_the_preprocessor`。
  - そのプログラムを拒否する理由：例では、PIC X(80) の項目の `"Alpha value"` は末尾の空白なしで、PIC 9(18) の 1235 は先行ゼロなしで書かれ（BKDIDIXMLOS002）、`<my_tag>data<?somepi?>data</my_tag>` となります（BKDIDIXMLES006）。符号、小数点、`<` や `&` のような文字、`READ` が要素のない項目に何を残すか、何が切り捨てられるか、どの宣言と改行が書かれるか（`LINE ADVANCING`）、エンコーディングは書かれていません。`WRITE` の状態は書いた大きさなので、これらはすべて正確でなければなりません。
  - `CHECK VALIDITY` にはスキーマが要り、ストリームは URL、パイプ、CGI でもありえます。
- XML 拡張（Visual COBOL 11.0 の書籍 "XML Extensions"、GUID-94C902E2。RM/COBOL と ACUCOBOL-GT のものと同じ）：それらを使うプログラムは、見つからないコピーブックで止まります。
  - `XML INITIALIZE`、`XML EXPORT FILE`、`XML IMPORT TEXT`、`XML TRANSFORM FILE` などの文はコンパイラの構文ではありません。WORKING-STORAGE にコピーするコピーブック `lixmlall.cpy` が、`REPLACE` によってそれらをライブラリ xmlif の呼び出しに変えます（GUID-A1EA9089、GUID-5C5BE432。RM/COBOL XML Extensions User's Guide 12.20 の "source text replacement"、`reference/rm-cobol/rm-cobol-12.20-xml-extensions.pdf`）。
  - どちらの書籍も `lixmlall.cpy` と `lixmlrpl.cpy` のテキストを示さず、`lixmldef.cpy` は項目 `XML-data-group`（GUID-889B3758）だけで、xmlif の入口も示しておらず、読み書きする文書は指令 XMLGEN が作るモデル ファイルに従いますが、その形式は書かれていません（GUID-8813ACAB、GUID-F39B1215）。
  - 探した記録：[evidence.md](evidence.md#mf-xml-extensions)。
- GnuCOBOL について：属性としての `COMP` と `COMP-3` の項目（cobc はそのバイトをそのまま書き出す）、`COMP-1` と `COMP-2`、および有効でない数値。また、`TYPE` `ATTRIBUTE` または `CONTENT` と一緒に `WHEN` を伴う `SUPPRESS`：これがあると cobc 3.2 はディスクがいっぱいになるまで書き続けることがあります。

ページが何も書いていないことによる拒否は、「マニュアルが定めない動作」の登録簿の点です：`UXJ001` から `UXJ028`（[unspecified-behaviour.md](unspecified-behaviour.md#登録済みの点)）。

- メッセージは、プログラムがそこで行うことの後に、コード、点、調べたものを示します。
- `[unspecified]` と `--unspecified` のどのレベルも受け入れません。文に取れる値がないためです。
- 実行中に出会う点は実行前に決まるので、コンパイルしたプログラムも同じ文で拒否します。
- テスト：`crates/cobaltite-interp/tests/unspecified_markup.rs` の `markup_points_are_refused_at_every_level` と、`apps/cobaltite-cli/tests/compile` の `markup-unspecified-mf`。

#### Micro Focus の JSON

Visual COBOL と Enterprise Developer の `JSON GENERATE`（GUID-EA039140、3.0 以降）と `JSON PARSE`（GUID-B0078DBA、5.0 以降）のページとその付録、コード（GUID-199F7690、GUID-77942915）、特殊レジスタ（HRLHLHCLANU020。`JSON-CODE` と `JSON-STATUS` は `S9(9) BINARY`）は IBM のものの翻訳です：数字とテキストの変換とトリミング、名前、エスケープ、`NAME`、`SUPPRESS`、`CONVERTING … BOOLEAN`、`OMITTED`、`COUNT`、`JSON-CODE` 1。そこで IBM の実装を使い、次の点が異なります：

- テキストは UTF-8、国別の受け取り側なら UTF-16 です。`ENCODING`、`INDICATING`、`IGNORING`、`CONVERTING … NULL` はなく、エラーです。国別項目は[拒否されます](#micro-focus-の国別項目と-dbcs-項目)。
- `JSON PARSE` は `CONVERTING` のない `true` または `false` に `JSON-CODE` 105 を（IBM：107）、`SUPPRESS` が除く項目の名前に `JSON-STATUS` 2 を与えます（その付録 E）。その項目がないかのように扱います。
- `JSON-CODE` には 102、103、107、108 がなく、`JSON-STATUS` 4 もありません。そこでプログラムの実行時に次を拒否します：JSON の値の後のテキスト、一つのオブジェクトに二度ある名前、配列である JSON テキスト。数字でない項目への JSON の数（IBM は整数として転記します）と、名前がテキストにない項目の `SUPPRESS`（唯一の例では名前があります）も拒否します。
- `JSON GENERATE` はプログラムの実行時に次を拒否します：出現のない表（文のページは `[]` と書き、その付録 B は表を省くか `null` とします）、何も残さない `SUPPRESS`（3.0 と 4.0 は `null`、5.0 以降は `{}` と書きます）、英数字項目の ASCII 以外の文字（どのコードページから UTF-8 になるかを述べるページがありません）。実行前には `COMP-1` と `COMP-2` を拒否します。付録 C が `COMP-2` に与える PICTURE を自ら無効とし、`COMP-1` の丸め方も述べていないためです。`NAME` の ASCII 以外の名前は文字と同じ理由で拒否します。
- `WITH DETAIL` は IBM と同じく拒否します：実行時のメッセージを書くためです。

#### Micro Focus の XML

指令 `XMLPARSE`（GUID-958A71F1）は Visual COBOL 3.0 から 11.0 で既定が `XMLSS` で、これは「IBM Enterprise COBOL Version 4 の情報とイベント」を返します（GUID-DC36414C）。そのイベントの表（HRLHLHCLANU020）は IBM のものと同じで、`XML-CODE` は `S9(9) COMP`、`XML-INFORMATION` は `S9(9) BINARY` です。`XML GENERATE` のページ（HRLHLHPDFC0G）が述べる数字とテキストの変換とトリミング、エスケープは IBM と同じで、既定の `PRESERVECASE`（HRCDRHCDIRC9）は名前の大文字小文字を保ちます。そこで IBM の実装を使い、次の点が異なります。`XMLPARSE"COMPAT"` は拒否し、`NOPRESERVECASE` では `XML GENERATE` のデータ名を大文字にします（「未定義の場合は起きたときに拒否」を参照）：

- `XML PARSE` は `&` を含む文書をプログラムの実行時に拒否します：参照について `XMLPARSE` のページは、ネイティブコードの `COMPAT` がそれを別のイベントとして返し、JVM の `XMLSS` がテキストとつなげることしか述べておらず、ネイティブコードの `XMLSS` がどうするかは書かれていません。宣言されていない接頭辞も拒否します：IBM はこれに警告を返しますが、XMLSS のコード（HRLHLHAXME01）には戻りコード 0、`C`、10、18 しかありません。一致しない終了タグは IBM と同じく `000C3035` です。
- `XML GENERATE` は XML が持てない文字を、`hex.` に名前を続けた要素にバイトの 16 進で書きます。IBM と同じですが、`XML-CODE` は 0 のままです。400 が唯一のコードだからです。16 進の数字がすべて 0 から 9 のバイトだけをこのように書きます。英字が大文字か小文字か、属性と内容ではどうするかをページが述べていないためです。それ以外はプログラムの実行時に拒否します。
- `ENCODING` は注記にすぎず、テキストは UTF-8 です。国別の項目、`RETURNING NATIONAL`、`XML-NTEXT`、`XML-NNAMESPACE`、`XML-NNAMESPACE-PREFIX` は[拒否します](#micro-focus-の国別項目と-dbcs-項目)。
- ページが述べていないため拒否するもの：`WITH XML-DECLARATION`（エンコーディングは国別の受け取り側についてしか書かれていない）；中身のない要素（`XML GENERATE` がプログラムの実行時に拒否する）；`xml` で始まる名前（数字で始まる名前に `_` が付くことしか書かれていない）；ASCII 以外の文字；JSON と同じく `COMP-1`、`COMP-2`、出現のない表。

Enterprise Developer と Visual COBOL 3.0〜11.0 のページ（`XML GENERATE`、HRLHLHPDFC0G。`XML PARSE`、HRLHLHPDFC0F。`XMLPARSE`、GUID-958A71F1。特殊レジスタ、HRLHLHCLANU020）を読み、これらの点で一致しています。未解決の 4 点はどれにも書かれていません：

1. ネイティブコードでの `XMLSS` の参照。
2. `hex.` 要素の英字の大文字小文字。
3. 空の要素。
4. 各国文字でない受取り側の宣言と `xml` で始まる名前。

Enterprise Developer 3.0 と 4.0 には参照についての文自体がありません。それより古い製品：

- Net Express 4.0（`lrpdfc`）と 5.0（`lhclan`）、Server Express 4.0（`lrclan`）の `XML PARSE` は IBM Enterprise COBOL 3 のイベント、つまり `COMPAT` です。
- Net Express 3.0 と 3.1、Server Express 1.0〜5.0、Object COBOL 4.1 には XML の文がありません。
- Net Express 5.0 の `XML GENERATE`（`lhpdfc0g.htm`、後から取得）は IBM Enterprise COBOL 3 の文章で、`WITH XML-DECLARATION` がなく、4 つの点のどれも述べていません。`hex.` の例は 0 の数字の組だけで、英字の大小はわかりません。浮動小数点数の変換は Visual COBOL のページと同じです。
- Net Express の既定の `COMPAT`（GUID-DC36414C）は Visual COBOL のものではありません。

4 つの点はウェブでも検索し（2026-12-17）、Enterprise Developer と Visual COBOL の 2.1 から 2.3 のページ（3.0〜11.0 と同じ文章で、`GUID-958A71F1` のページはありません）、Net Express 5.1 WS1 と 6.0、Server Express 5.1 と 6.0 でも再度調べましたが、決め手になるものはありません。見つかったもののうち、Visual COBOL 4.0 の「XML considerations」（GUID-FC9A4AF5）は XML Extensions についてで、この構文のものではありません。探した記録は [evidence.md](evidence.md#mf-xml-four-points) にあります。したがって拒否はそのままで、それぞれテスト `xml_of_micro_focus` で固定されています。

### IBM のオブジェクト指向 COBOL

IBM では、COBOL で書かれたクラスとメソッドが、Enterprise COBOL 6.4 の Language Reference と Programming Guide の記述どおりに実行されます。z/OS ではそのようなクラスは Java のクラスであり、`java.lang.Object` がそれらすべての根です。ここでは Java は実行されません：実行のクラスは、その実行に与えられたファイルのいずれかにあるものであり、`java.lang.Object` は根にすぎず、Programming Guide が名前を挙げているメソッド `equals` と `NEW` を持ちます。

- `INHERITS` と一つの親を持つ `CLASS-ID`、外部名付きまたは外部名なしの `REPOSITORY` 段落（外部名がなければマニュアルのとおりに導出する）、`FACTORY` と `OBJECT` およびその `WORKING-STORAGE`：ファクトリデータはクラスごとに一つ、インスタンスデータはオブジェクトごとに一つ、継承したものも含めて持ちます。
- `USING BY VALUE` と `RETURNING` を持つ `METHOD-ID`、`LOCAL-STORAGE`、`EXIT METHOD`、`GOBACK`。メソッドは再帰的です。多重定義されたメソッドはシグニチャで区別されます：パラメータの Java の型は Programming Guide の表により、定数の型はその規則によります。たとえば 9 桁以下の整数は `int`、浮動小数点定数は `double` です。
- オブジェクト、クラス、`SELF`、`SUPER` の `INVOKE`。メソッド名は定数で、または汎用オブジェクト参照については項目で指定します。`RETURNING` 付きの `NEW`；`ON EXCEPTION` と `NOT ON EXCEPTION`。`ON EXCEPTION` がない場合、存在しないメソッドはプログラムを終了させます。
- `VALUE NULL` を持つ、汎用またはクラスの `USAGE OBJECT REFERENCE`；それらの `SET`（`NULL` と `SELF` へのものも含む）、およびそれらの比較（`NULL` との比較も含む）。型付きの参照は、そのクラスまたはそれを継承するクラスのオブジェクトにしか設定できません。
- `RECURSIVE` プログラム。クラスのクライアントはそうでなければなりません。その `WORKING-STORAGE` はすべての呼び出しで同じであり、その `LOCAL-STORAGE`、パラメータ、および呼び出すプログラムのための `BY CONTENT` と `BY VALUE` のコピーは呼び出しごとに独自のものです。前の呼び出しが戻る前に来た呼び出しでも同様です。

次のものは拒否されます：

- `java.lang.String` のような Java のクラス：それらの `INVOKE`、およびそれを継承するクラス。プログラムが名前を挙げるだけの場合も同様です。`REPOSITORY` 段落の `jobjectArray`、および `JNIENVPTR`。JNI のサービスは Java のものだからです。
- `USING` 付きの `NEW`（Java のクラスにしか使えない）、および `BY REFERENCE` または `BY CONTENT` の引数。
- `MOVE`、`DISPLAY`、`INITIALIZE` の中のオブジェクト参照。マニュアルではそれらは `SET`、`INVOKE`、`CALL`、条件の中にしか出てこないためです。集団項目の `INITIALIZE` はそれらをそのまま残します。
- ポインタを使うプログラムまたはメソッドの再帰呼び出し。

オブジェクトは決して解放されませんが、プログラムにはそれがわかりません。

GnuCOBOL はオブジェクト指向を持たないので、これらは拒否されます。Micro Focus は独自のものを持ちます。[後述](#micro-focus-のオブジェクト指向-cobol)を参照してください。

### Micro Focus のオブジェクト指向 COBOL

Micro Focus については、ネイティブの OO COBOL を Server Express 2.0（1999）の『OO Programming with Object COBOL』とそのクラスライブラリのリファレンスの説明どおりに実行します。構文は HRLHLHOOXT01 から 08 によります。Visual COBOL 3.0 から 11.0 のクラスライブラリは、そのリファレンス（nxrclr.chm）がここにないため確認できませんでした。テストは `crates/cobaltite-interp/tests/objects.rs` の `micro_focus_*` です。

#### クラスとオブジェクト

- `OBJECT SECTION` の `CLASS-CONTROL`。各クラスのファイルを指定し、クラスはその名前で実行のファイルの中から探されます。
- `INHERITS FROM` と `DATA IS PROTECTED`、`PRIVATE`、`RESTRICTED` 付きの `CLASS-ID`。
- `INHERITS` のないクラスは独自の階層の根です。そのクラスオブジェクトにはメタクラス Behavior の `new` がありますが、そのオブジェクトには Base のメソッドがありません（11.3）。
- `CLASS-CONTROL` のクラス名を値として、`INVOKE` の `USING` の後と `SET` で："It creates a data item for each class named. At run-time, these data items hold an object handle to the class object"（5.1.2）。クラスのオブジェクト参照へは設定できません。

クラスとオブジェクトのデータ：

- クラスの `WORKING-STORAGE`。そのすべてのオブジェクトが共有します（11.5.2）。
- `CLASS-OBJECT` とその `OBJECT-STORAGE`。クラスオブジェクトは階層の各クラスについて 1 つずつ持ちます（11.4.1）。
- `OBJECT` とその `OBJECT-STORAGE`。オブジェクトごとに 1 つ、継承したものも同じです（11.3.2）。

#### クラスの初期化

クラスの `PROCEDURE DIVISION`。"class initialization code" を、メソッドの前に文として持ちます（11.4.1）："it is only ever executed once during an application run"、そして "a class is guaranteed to be loaded and initialized by the time it receives its first message"（11.4.2）。

- そのクラス、そのオブジェクト、またはそれを継承するクラスへの最初のメッセージの直前に実行します。継承元のクラスのものが先です。各クラスはそれらのデータのコピーを持つからです。
- クラスがいつロードされるかはマニュアルが "you can't predict" としているので、出力がそれに依存するプログラムの結果はマニュアルが示していません。
- クラス拡張のものは拒否されます。いつ実行されるかをマニュアルが述べていないからです：クラスは "is guaranteed to be loaded and initialized by the time it receives its first message"（Server Express 4.0 SP2 の opclap）ですが、拡張はメッセージを受け取りません。

#### WITH DATA

`INHERITS` と `EXTEND` の後の `WITH DATA`。継承元または拡張するクラスのデータを名前で使うためのものです。

- "the WITH DATA clause causes the Checker to look for two files: a.cls and a.ins"、つまりクラスオブジェクトのデータとインスタンスのデータの定義のコピーファイルで、Checker はそれを "inserts ... at the start of the Object-Storage Sections" します。
- `DATA IS PROTECTED`（または `RESTRICTED`）のクラスがそれを作り、"with all the definitions for inherited data" で始まります（Server Express 2.0 の "OO Programming with Object COBOL" 11.3.2.1）。それは "generated by the Compiler from the Object-Storage Sections" で、そのクラスが先にコンパイルされます（15.2.1）。
- こうしてそのデータは継承元のクラスのデータです："the data item that gets updated is instanceItemA held in instance object B1's storage"（11.3.2.2）。
- 定義はそのクラスのソースから書かれたとおりにコピーします。`VALUE` も `REDEFINES` もです。そのソースは実行の中で前にあります。ファイルがどんなテキストを持つかはどのマニュアルにもありません（Object COBOL 4.1、Net Express 3.0、3.1、4.0 の lrooxt と Visual COBOL 11.0 の HRLHLHOOXT02 には規則だけがあり、HRCDRHCDIR4U の OOCTRL L はディレクトリ位置のコメントを加えます）。レイアウトと値が、実行から見えるそのすべてです。
- レベル 78 の定数もそれとともにコピーされます。クラスオブジェクトの Object-Storage Section の定数は、その後でクラスメソッド、インスタンスデータ、インスタンスメソッドでも使えます。"a constant-name may be used wherever a literal appears in a format"（Visual COBOL 11.0 の GUID-286A88B5）、"your COBOL system replaces each reference to a constant-name by its value"（Object COBOL 4.1 の lrpdf4 8.1.1）だからです。定数はデータではなく、データは "may only be accessed in class methods"（Object COBOL 4.1 の lrooxt 17.9.1）です。Personal COBOL 1.1（1996）のクラスライブラリもそうしています：`base.cbl` の `maxNumberBytes` と `objectReferenceSize` を、WITH DATA でそれを継承するクラスが使います。値が 16 進数値リテラル（`H"0FFFFFFF"` など）の定数は、`PICTURE` と `OCCURS` ではその数になります（HRLHLHCLANU014F002）。定数名はデータ項目の `VALUE` にもなります。`bag.cbl` の `VALUE objectReferenceSize` がその例です。
- クラスライブラリの Base は、実行の中にソースがなくてもかまいません。実行には Base が組み込まれています。Base から直接、またはそうして継承したクラスを経て `WITH DATA` で継承するクラスは、その 2 つの定数 `maxNumberBytes`（`H"0FFFFFFF"`）と `objectReferenceSize`（4）を得ます。これが Base のデータのすべてです。Personal COBOL 1.1 の `base.cbl` は 2 つの Object-Storage Section にほかに何も持たず、Server Express 4.0 SP2 のクラスライブラリリファレンスも Base のデータを挙げていません。このライブラリの `dependnt.cbl`、`callback.cbl`、`exptnmgr.cbl` がそう継承しています（テスト `micro_focus_with_data_of_base_pcw`）。

マニュアルのとおり拒否するもの：

- データが private のクラス、つまり `DATA IS PRIVATE` または `DATA` 句がないもの（HRLHLHOOXT02）。
- それを継承するクラスの後に来るクラス。
- クラス拡張の Object-Storage Section のデータ（17.3）。
- OOCTRL(+W) のときのオブジェクトの WORKING-STORAGE。ファイルに書かれるのは Object-Storage Section だけだからです。

ISO2002 では "OBJECT-STORAGE は .cls/.ins ファイルに書き込まれません"（HRCDRHCDIR3V）が、ISO2002 そのものが拒否されます。

#### クラス拡張

クラス拡張、`CLASS-ID. extension-name-1 EXTEND class-name-1`（Object COBOL 4.1 と Server Express 2.0 の lrooxt の 17.3、HRLHLHOOXT03）を実行します：

- "a COBOL call statement to extension-name-1"、`CLASS-CONTROL` にあるそのファイルの名前によるものが、そのメソッドを登録します。以後それらは class-name-1 のもの、したがってそれを継承するすべてのクラスのもの（"existing and new"）になります。その中の `SUPER` は class-name-1 のものです。
- どの `CALL` も登録していない拡張のメソッドを呼び出すと、実行は終わります。マニュアルがその `CALL` は "must be executed before" としているからです。
- それ自身の WORKING-STORAGE。空の Object-Storage Section のほかに "the only other sections that may be specified in the Data Division of a Class Extension are the Working-Storage Section and the Linkage Section" だからです（17.3）。
- OOCTRL(-W) のときはその CLASS-OBJECT と OBJECT 段落の WORKING-STORAGE も。それは "cannot declare new class or instance data of its own, although it can declare its own working storage" だからです（Server Express 4.0 SP2 の opmfdi）。それぞれ一つで、そのメソッドが使います（テスト `micro_focus_class_extensions`、およびコンパイルしたものと Java での `oo-extension-data-mf`）。
- +W では段落のものはその Object-Storage Section になり、それは空なので誤りです。

拒否するもの：

- `USING` または `RETURNING` 付きのその `CALL`。
- 拡張そのものへのメッセージ。
- クラスが拡張とあわせて同じ名前のメソッドを二つ以上持つ場合。マニュアルはどれが実行されるかを述べていないからです（調べたもの：Object COBOL 4.1 の lrooxt の 17.3、Server Express 4.0 SP2 の opmfdi、Visual COBOL 11.0 の HRLHLHOOXT03、ウェブ。拡張は "adds methods" もので、効果は "as if you had changed and recompiled class A" ですが、同じ名前のメソッドを二つ持つクラスがどうなるかはどのページも述べていません）。

#### OOCTRL

OOCTRL のオプション（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR4U）：

- +F（メソッド名は大文字小文字を区別しない）と -G、すべてのページが同じく示す既定値で。A、L、Q はここでは何も変えません。
- +P は COM のためにパラメーター型をランタイムシステムに渡すもので、ここでは何も変えませんが、"the number of parameters in any method called or declared is limited to 31, plus an optional return value"（Server Express 4.0 SP2 の optrbl）なので、31 個より多いパラメーターで宣言または呼び出すメソッドは拒否します（テスト `micro_focus_parameter_types`）。
- W は記録されます：
  - +W ではオブジェクトやクラスオブジェクトの WORKING-STORAGE がそのオブジェクト記憶域で、オブジェクトごとに一つです（"the Working-Storage Section is treated as the Object-Storage Section"、Server Express 2.0 の lrooxt、HRLHLHOOXT01）。-W ではメソッドの WORKING-STORAGE は呼び出しの間で値を保ちます（HRLHLHOOXT07）。
  - -W ではオブジェクトやクラスオブジェクトの WORKING-STORAGE は "as a Working-Storage Section" と読まれ、その "scope ... is restricted to the factory (class object) or instance object in which the section appears" で、Object-Storage Section と並びます（Server Express 4.0 SP2 の opmfdi）：一つだけで、そのすべてのオブジェクトが共有します（テスト `micro_focus_working_storage_of_objects`、およびコンパイルしたものと Java での `oo-shared-data-mf`）。

どちらが既定値かはマニュアルによって異なります：

- Visual COBOL の指令のページと Server Express 4.0 SP2 の OO の手引き（"The default is OOCTRL(+F-G-P+Q+W)"、optrbl）では +W。
- Visual COBOL のネイティブ OO COBOL のリファレンス（HRLHLHOOXT01）、Object COBOL 4.1、Net Express 3.0、3.1、4.0、Server Express 2.0 の lrooxt、Server Express 1.0、2.0、2.2 の指令（cyadir）では -W。

したがって：

- レベル 11 まで（Object COBOL 4.1、Net Express 3.0 と 3.1、Server Express 1.0 から 2.2）はすべてのページが -W を示すので、そこではそれが既定値です（`micro_focus_working_storage_of_objects` の MF:11 と MF:SX2.0）。
- レベル 12 からは同じ版のページどうしが一致しない（Server Express 4.0 SP2 の optrbl と cyadir、Visual COBOL 8.0 と 11.0 の HRCDRHCDIR4U と HRLHLHOOXT01）ので、そこではオブジェクトやクラスオブジェクトの WORKING-STORAGE に OOCTRL(+W) か (-W) が必要です。
- メソッドの WORKING-STORAGE は -W では値を保ち（HRLHLHOOXT07）、+W では "Working-Storage to mean Local-Storage in methods" です（Server Express 1.0、2.0、2.2 SP1、4.0 SP2 の cyadir。Visual COBOL のものは述べていません）。そのため呼び出しのたびにその VALUE から始まります（`oo-local-data-mf` をコンパイルしたものと Java で）。レベル 12 からは OOCTRL W がなければ拒否します。
- +W のときは "a Local-Storage Section or Object-Storage Section, respectively, must not be specified"（Server Express 2.0 の cyadir、HRCDRHCDIR4U も同じ）なので、それと並ぶ OBJECT-STORAGE SECTION は誤りです。

拒否するもの：

- OOCTRL(-F)。プログラムが呼び出すメソッド名の大文字小文字をそのままにするもので、"for Java"、Java のメソッド名は "are case-sensitive" だからですが、COBOL のメソッド名の大文字小文字についてはどのページも述べていません（INVOKE は "must contain the method-name contained in the METHOD-ID paragraph"、Object COBOL 4.1 の lrooxt）。
- OOCTRL(+G)。インスタンスに対してクラスデータをグローバルにするもので、Object COBOL 4.1 以降どのページも "not recommended" とし、それ以上、名前の探し方もサブクラスのオブジェクトがどのコピーに届くかも述べていません（調べたもの：Object COBOL 4.1 の lrooxt、Server Express 2.0 の cyadir、4.0 SP2 の optrbl、Net Express 5.0 の lhooxt01、Visual COBOL 11.0 の HRCDRHCDIR4U と HRLHLHOOXT01）。
- レベル 12 から、OOCTRL(+W) も (-W) もないときのオブジェクトやクラスオブジェクトの WORKING-STORAGE。同じ版のページどうしが一致しないためです。したがってメソッドのものも同じです。

#### メソッドと INVOKE

- 名前がリテラルまたは語の `METHOD-ID`。`USING`（`BY VALUE` も）と `RETURNING` は呼ばれるプログラムと同じです（11.6.1、lrpdf9 の 13.1.13）。`LOCAL-STORAGE`、`EXIT METHOD`。
- クラス、オブジェクト参照、`SELF`、`SELFCLASS`、`SUPER`、`NIL` の `INVOKE`。メソッド名はリテラルまたは項目の中。
- `USING` `BY REFERENCE`、`BY CONTENT`、`BY VALUE`。`SELF`、`SELFCLASS`、`NIL`、クラス名も引数にできます。`RETURNING` と `GIVING`。
- ISO2002 と違い、Micro Focus では `BY CONTENT`、`BY VALUE`、項目の中のメソッド名はどのオブジェクト参照にも使えます（lrpdf9 の 13.1.13、HRLHLHPDF90D）。
- 引数は `INVOKE` が実行されたときの項目です（HRLHLHPDF90D）。SELF の `OBJECT-STORAGE` の項目を別のオブジェクト（同じクラスのものも）のメソッドに渡すと、メソッドが受け取るのは SELF の項目で、`BY REFERENCE` で変わるのもそれです（テスト `micro_focus_object_storage_passed_to_another_object`、およびコンパイルしたものと Java での `oo-object-storage-arguments-mf`）。
- メソッドは名前で、大文字小文字を区別せずに（OOCTRL(+F) が名前を畳むため）、そのクラスと継承元のクラス、クラスオブジェクトならさらに Behavior、そして Base の順に探されます。

どこにもなければ Base が "doesNotUnderstand" をそのオブジェクトに送り返します（11.3.1）：

- クラスが自分で持つその名前のメソッドは、パラメーターも `RETURNING` もなければ実行され、プログラムは `INVOKE` の後から続きます。なければ実行が終わります。
- メッセージは Base の "whatdidntIUnderstand" で得られます。"Return the message this object did not understand. This should only be called for a user defined exception handler for the doesnotunderstand message otherwise, you may get unpredictable results"（Server Express 2.0 と 4.0 SP2 の clbase25）：まだ実行中のそのようなメソッドのうち最も内側のものについて、オブジェクトが同じならメッセージの入った CharacterArray を返し、そうでなければ実行が終わります。
- +F はリテラルの中の名前を小文字に畳みますが、項目の中の名前を畳むかはどのページも述べていないので、大文字を含むメッセージは拒否します（テスト `micro_focus_what_was_not_understood`、およびコンパイルしたものと Java での `oo-not-understood-mf`）。

拒否するもの：

- クラスメソッドの中の `SELFCLASS`。それはメタクラス Behavior です。
- クラスが自分で持つ、パラメーターまたは `RETURNING` のある "doesNotUnderstand"、または `RETURNING` のある `INVOKE` でそこに至る場合。マニュアルがそれに何が渡されるかを述べていないためです（メッセージは "whatdidntIUnderstand" で得られます、clbase25）。また、Base のないクラスのオブジェクトに対する、そのメソッドのないメッセージ。
- `INVOKE` の `ON EXCEPTION`：調べた Micro Focus の形式のどれにもありません。Server Express 2.0 の図（lrooxt14）と Enterprise Developer、Visual COBOL 3.0 から 11.0 の図（lrpdf922、HRLHLHPDF922）です。これらと Object COBOL 4.1（lrooxt）、Net Express 3.0、3.1、4.0（lrpdf9、lrooxt）の INVOKE の本文も exception や overflow に触れていません。調査の記録は [evidence.md](evidence.md#mf-oo-invoke-on-exception) にあります。

#### NIL と null のオブジェクト参照

- `NIL`、つまり "an object reference referencing a nil object"。Checker が各プログラムに挿入します（11.7）。"An object handle with value x"0000" always refers to the NilObject"（14.2.1）なので null です。
- Visual COBOL では予約語ではない（HRLHLHARES01U005）ので、その名前の項目があればそちらが使われます。
- オブジェクト参照は最初は `NULL` です。ほかのデータが空白になる場合も同じです："A data item of class object is initialized to null"（lrpdf4、HRLHLHPDF40R）。
- `INITIALIZE` はそれらをポインタと同じように設定します（HRLHLHPDF90B）。INITPTR なら `NULL`、`REPLACING OBJECT-REFERENCE` なら identifier-2 にし、FASTINIT はそれらをコピーします。

null のオブジェクト参照、したがって `NIL` へのメッセージは NilObject、つまり "the object invoked whenever you try to invoke an object with a null object reference"（clnill00、10.6.1）に送られ、次を実行します：

- その `equal`、"Return true if anObject is equal to NULL" を 1 か 0 で（clnill06）。
- `NULL` を返す `shallowCopy`、`copy`、`deepCopy`、`finalize`（"Cannot finalize this class. Return Null"）（clnill0a、clnill03、clnill04、clnill07）。
- PIC 9(9) COMP-5 で "Return NULL"、つまり 0 を返す `asParameter`（clnill01）。
- POINTER に `NULL` を返す `getAddress`（clnill08）。
- Base の `display` と同じく改行せずに "nil" を表示する `display`（clnill05）。
- "as there can be no instances of NULL" 例外を起こす `new`（clnill09）。

`equal` と `shallowCopy` 以外のページは、Rocket Software の Server Express 4.0 SP2 のクラスライブラリリファレンスの写し（amc.rocketsoftware.co.jp/manuals/SE40SP2）にあり、Wayback Machine の Server Express 2.0 の写しにはありません。それが持たない名前では、実行は "doesNotUnderstand" で終わります（10.6.1）。

NilObject のうち拒否するもの（clnill02）：

- `storingObjects`。そのページ（clnill0b）は NilObject に対して何を返すかを述べていません。intrinsic と Association のものと同じ文章、"whether this static structure contains objects or not"（clintr0p、classn0t）で、NilObject はそのような構造ではありません。Server Express 2.0 のページも同じです。調査の記録は [evidence.md](evidence.md#mf-oo-nilobject-storingobjects) にあります。
- Base と Behavior のメソッド。NilObject がそれらをどう扱うかをリファレンスは述べていません。

#### Base と Behavior のメソッド

クラスライブラリのうち：

- Behavior の `new`。Behavior の `initializeClass`、つまり "Empty initialization method for classes"（clbeha0c）。
- `isClass`。
- `finalize`。オブジェクトを破棄して `NULL` を返し、その後それに対して呼ばれたメソッドは実行を終わらせます。
- `class`、つまりクラスオブジェクト。
- `copy` と `basicCopy`、浅いコピー。
- `equal`、同じオブジェクトかどうかを 1 か 0 で（17.2.1）。
- `hash`、"the object reference to the object"（17.3）、ここでは Cobaltite 独自の番号です。

オブジェクトに対する Base のメソッド。クラス名の小文字形を名前とし、CheckAccount なら "checkaccount" です（17.4.1）：

- `className`、その名前を CharacterArray で返します（clbase06）。
- `description`、"an instance of the class checkaccount" を CharacterArray で返します（clbase0j、17.4.1）。
- `display`、その記述を表示します（clbase0m）。

Shift_JIS、EUC-JP などのエンコーディングで読むソースでは、クラスライブラリはこれらの名前をそのエンコーディングで返します。プログラムのほかの名前と同じで、UTF-8 ではありません。ファイル "口座Α" の `口座α` は Shift_JIS で X'8CFB8DC083BF'、EUC-JP で X'B8FDBAC2A6C1' です。

- Behavior の `Name`（clbeha0i）、`displayRecursion`、クラスオブジェクトの記述、システム例外ハンドラーが表示するもの、`whatdidntIUnderstand` が返すメッセージ（clbase25）も同じです。
- 小文字にした名前に、そのエンコーディングにない文字や複数のコードを持つ文字があれば拒否します。プログラムがどのバイトを受け取るか分からないためです。ファイル "Å"（オングストローム記号 U+212B）を小文字にした `å` は Shift_JIS でも EUC-JP でも拒否します。
- Shift_JIS の外字（ユーザー定義文字）X'F040' から X'F9FC' は U+E000 から U+E757 として読み、ここでもソースの文字をバイトに戻すすべての場所でも（cobaltite-core の `encode_with`）、その唯一のコードに戻します（CP932 の対応）。
- `whatdidntIUnderstand` はメッセージの大文字を文字で調べるため、`飛ぶα` もそのまま返します（clbase25）。
- テスト：`run_time_names_class_names_in_the_encoding_of_the_source_clbase06`、コンパイルした `class-names-shift-jis-mf` と `class-names-euc-jp-mf`、Java の `class_names_in_the_encoding_of_the_source_clbase06`。

Behavior の `respondsTo`（clbeha0m）：CharacterArray にある名前のメソッドをクラスオブジェクトが持つかどうか。そのクラス、継承元のクラス、Behavior、Base のメソッドを含み、大文字小文字を区別せず末尾の空白を除くのは `INVOKE` と同じです。1 か 0 を返します。ページは "Return true if this class responds to the message lnkMessage" と述べていますが（Server Express 2.0 と 4.0 SP2 の clbeha0m）、Personal COBOL for Windows 1.1 の Behavior のソースはそのクラスと継承元の各クラスに `implements` を送り、そのインスタンスのメソッドを問います。両者が食い違うため、ページに従います。したがってインスタンスだけにあるメソッドは 0 を返します（テスト `micro_focus_character_array`）。

Base と Behavior のほかのメソッドは、それぞれのページのとおりです：

- `basicnew`、"Return an instance of the receiver"、`new` と同じ（clbeha05）。`Name`、"Return the name of this class"、`className` と同じく CharacterArray で（clbeha0i）。この二つのページは Server Express 4.0 SP2 の写しにあります。
- 受け手がクラスライブラリのある種のオブジェクトかを答える述語 `isBitmap`、`isColor`、`isDesktop`、`isIcon`、`isMenu`、`isMenubar`、`isMenuParent`、`isPopUp`、`isPrinter`、`isProcessItem`、`isSequenced`、`isSubMenu`、`isWindow`、`isDBCSCharacterArray`（"Answer true if the receiver is a bitmap, else answer false"、clbase0z など）は、COBOL で書いたクラスのオブジェクトとそのクラスオブジェクトに 0 を返します。
- `isComp5` と `isCompX` は "Return 0"（clbase12、clbase13）。
- `isMetaClass` は Base では 0、Behavior では 1（clbase1b、clbeha0e）。
- `doIdleProcessing` は何もせず 1 を返します（clbase0p）。
- `prepareToBeSaved`、`readyForApplicationStart`、`initializeClassExtension` は何もしません（clbase1o、clbase1p、clbeha0l）。
- `species` は `class` と同じ（clbase22）。
- `baseClass` はクラス自身で、クローンではありません（clbeha04）。
- `superclass` は継承元のクラスのクラスオブジェクトで、Base を直接継承するクラスでは拒否します（clbeha0o）。
- `isTypeOf`、`isSubclass`、`isimmediatesubclass` は COBOL で書いたクラスのクラスオブジェクトを受け取ります（clbase1j、clbeha0f、clbeha0n）。

テスト：`micro_focus_other_methods_of_base_and_behavior`、および `oo-base-methods-mf` をコンパイルしたものと Java で。

これらのページで足りないところは、Personal COBOL for Windows 1.1 のクラスライブラリのソース（"Copyright (c) Micro Focus Ltd 1991, 1996"）で決まります：

- `size` と `sizeInBytes` は PIC 9(9) COMP-5 で 4、その `objectReferenceSize` を返します（clbase20、clbase21）。
- `containsCharacters` と `containsDBCSCharacters` は 0 を返します（clbase0c、clbase08）。
- クラスオブジェクトの `description` と `display` は "the class " とクラス名で、Behavior の `Description` によります。
- `displayRecursion` は "...recursive reference to "、記述、"..." を改行せずに表示します（clbase0n）。
- `implements` はクラス自身にその名前のインスタンスメソッドがあれば 1 を返し、大文字小文字を区別せず、継承したメソッドは含みません（clbeha0b）。
- `malloc` は指定の大きさ（0 なら 1 バイト）の新しいメモリのアドレスを返し（clbase1m）、CBL_ALLOC_MEM はその内容を初期化しないので（prcblr）プログラムは内容に頼れません。メモリがなければ例外 89 を発生させます。`dealloc` はそれを解放します（clbase0f）。
- `CompatibilityError` は例外 10 を発生させ、例外ハンドラが返すものを返します（clbase09）。

テスト：`micro_focus_methods_of_base_from_its_source`、および `oo-base-source-mf` をコンパイルしたものと Java で。

Base と Behavior のほかのメソッドは拒否します：

- クラスオブジェクトに対する `className`。Base は受け手のクラスの名前を返し（Personal COBOL for Windows 1.1 の Base のソース）、クラスオブジェクトでそれが何かをどのページも述べていないためです。
- CLASS-ID の小文字形が CLASS-CONTROL の与えるファイル名と異なるクラスのオブジェクトに対する `className`、`description`、`display`、`displayRecursion`。実行時にどちらの名前でクラスを呼ぶかをマニュアルが述べていないためです（11.2）。
- 登録したクラス拡張が拡張するクラスの `implements`。Behavior のソースはクラスのメソッド辞書を探し、そこにクラス拡張のメソッドがあるかをどのページも述べていないためです。
- `malloc` が返していないアドレスの `dealloc`。"This memory must have been allocated using malloc method" のためです（clbase0f）。
- イベントのメソッド（`dispatchEvent`、`doEvent`、`setEvent`、`translateEvent`、`translateEventToSignal`）、GUI クラスライブラリのクラスのものです。
- 残りはそれぞれ、ページの記述が足りないため拒否し、エラーがそのページを示します：
  - スパイ（`addSpy`、`addSpyCallback`、`removeSpy`、`removeSpyCallback`：clbase01、clbase02、clbase1s、clbase1t）。
  - `getSignalHandlers`（clbase0v）、`disconnectSignal`（clbase0k）、`removeSignalDependant`（clbase1v）、`duplicatesNotOK`（clbase0r）。
  - `copyContents`（clbase0e）、`deepCopy`、`deepfinalize`、`deepfinalizeWithDepth`、`reallydeepfinalize`（clbase0g、clbase0h、clbase0q、clbase1q）。
  - `getTraceLevel` と `setTraceLevel`（clbase0w、clbase1z）。
  - 規則 `run.dbcs-environment` がないときの `isDBCSEnvironment`（clbase14。Base のソースは CBL_GET_OS_INFO に問い合わせます。下の DBCSCharacterArray を参照）。
  - `registerBaseMessageFile`（clbase1u）。
  - `allClasses`、`allInstances`、`allmethods`、`immediatesubclasses`（clbeha01、clbeha02、clbeha03、clbeha0g）。
  - `getFileName`（clbeha08）、`GetNumberOfObjects`（clbeha09）、`handlefromfilename` と `handlefromfilenameAndClassName`（clbeha0a、clbeha0h）、`newIndexedInstance`（clbeha0k）。

#### コンポーネントフレームワーク

コンポーネントフレームワーク、"an alternative mechanism for objects to communicate"（"OO Programming with Object COBOL" の第 21 章、opfwcm）を実行します：

- `makeComponent` はオブジェクトをコンポーネントにします（clbase1l）。
- `defineOutSignal` はそれが送るシグナルを、`defineInSocket`（clbase0i。章では `declareSocket`）は入力ソケットを定義し、`defineInSignal` はソケットのシグナルをメソッドに対応づけます。
- `connect` は入力コンポーネントとソケットで（21.2.3）、または出力コンポーネントも加えて（clbase0a）、`connectTo` は（clbase0b）それらを接続します。
- `signal` は名前と、あれば一つのオブジェクトで、そのシグナルを認識するソケットのメソッドを "in the order that the components were connected together" 呼び出してそのオブジェクトを渡し、認識しないソケットはそれを無視します（21.2.4）。
- `isOutputSignal` と `isInputSignal` は 1 か 0 を返し（clbase1d、clbase17）、`duplicatesOK` の後は再定義したシグナルを無視します（clbase0s）。
- 名前は null で終わり、"up to 32 characters long" です（21.2.1、21.2.2）。メソッド名と同じくソースのエンコーディングで厳密に読み、同じバイトが同じ名前です。

`defineOutSignal`、`defineInSignal`、`declareSocket`、`signal` は Base のページにありませんが（clbase00）、その章と `connect` のページがこれらをコンポーネントに送ります。Personal COBOL for Windows 1.1（1996）のクラスライブラリのソースも調べましたが、まだコンポーネントフレームワークはありません。

拒否するもの（そのときどうなるかをどのページも述べていないためです）：

- 再定義した名前（`duplicatesOK` のないシグナル、ソケット、ソケット上のシグナルのメソッド）。
- コンポーネントが定義していないシグナル。
- 同じソケットに二度接続したコンポーネント。
- オブジェクト付きのシグナルに対してパラメータのないメソッドやその逆、RETURNING のあるメソッド。
- `finalize` が破棄したコンポーネント。
- 前の名前と同じ文字で別のバイトの名前。X'ED40' の後の X'FA5C'（Shift_JIS ではどちらも U+7E8A）などです。各ページは名前が null で終わることしか述べず、そのような二つが同じ名前かを述べないからです。エンコーディングの文字でないバイトも拒否します。

テスト：`micro_focus_components`、`run_time_names_component_signals_in_japanese_clbase0a`（Shift_JIS と EUC-JP、Java でも）、および `oo-components-mf` をコンパイルしたものと Java で。

#### 委譲先

Base の `setDelegate`、"Specify an object (aDelegate) that acts as the delegate for this object if the message is not understood"（clbase1x）、および `removeDelegate`、"Remove any delegate for this object"（clbase1r）を実行します：

- オブジェクトのクラスにも Behavior と Base にもないメッセージは、`INVOKE` のパラメータと `RETURNING` とともに委譲先に送られます。DelegateManager は "used internally by the class library" で、"whether a message should be forwarded on (delegated to) another object, when the original receiver has not understood the message" を決めるとあるとおりです（cldelg00）。
- 委譲先は COBOL で書かれたオブジェクト（そのときはその "doesNotUnderstand" がメッセージを受けることがあります）でも、クラスライブラリのオブジェクトでもかまいません。

ページにないので拒否するもの：

- null での `setDelegate`。
- クラスが自分の "doesNotUnderstand" を持つオブジェクトの委譲先。
- `SUPER` へのメッセージ。
- 元のオブジェクトに戻ってくる委譲。
- 委譲先を持つオブジェクトの `copy`。

#### becomes

Base の `becomes`、"Change references to this object to point to lnkObject and vice versa"（clbase04）：二つのオブジェクトが場所を入れ替え、一方への参照はどれも、データとクラスとともにもう一方を指すようになります。このページは Server Express 2.0 と 4.0 SP2 で同じです。

ページはそれ以上を述べず、"It is not advised to send this message to a class or to send a class as a parameter" とあるので、次のものは拒否します：

- クラスオブジェクト。
- null のパラメータ。
- 委譲先や依存物を持つか依存物であるオブジェクトや ExceptionManager がハンドラを登録したオブジェクト。
- どちらかのオブジェクトのメソッドが実行中のときの `becomes`。そのメソッドの SELF とデータが実行中に変わってしまうからです。

#### 依存物

Dependent を継承する COBOL で書かれたクラス。`Dependent is class "dependnt"` は "an abstract class" で、スーパークラスは Base です："To use the dependency mechanism, subclass Dependent"（cldepn00）。これらのクラスは Base のメソッドと Dependent のメソッドを持ちます。依存物が受けるパラメータをページが述べていないので、Personal COBOL for Windows 1.1 の Dependent のソース（dependnt.cbl、1996）のとおりに実行します：

- `addDependent` は依存物を一度だけ加え、Dependent のメソッド "addAssociate" を送ります。そのため Dependent を継承しないオブジェクトでは実行が止まります（cldepn01）。
- `changed` と `deleted` は "Send the changed message to all the Dependents of this object"（cldepn02、cldepn04）で、自分のパラメータを付けて送ります。そのため同じ名前のメソッドを持たない依存物は、自分の依存物にさらに送ります。
- `removeDependent` はあればそれを、`removeDependencies` はすべてを取り除きます（cldepn07、cldepn06）。
- `finalize` は "Cleans up the dependency links before finalizing this object"。

クラスオブジェクトはこれらのメッセージを理解しません。"The notification scheme only works for instances and not classes"（cldepn00）だからです。

Dependent のソースが実行の中にあるとき（`dependnt.cbl` そのものなど）は、それがファイル `dependnt` のクラスで、そのメソッドが実行されます。Base と `base.cbl` も同じです。インタプリタ、コンパイルされたプログラム、Java への変換がそうします（テスト `micro_focus_dependent_of_the_run_pcw`、`oo-dependent-source-mf`、cobaltite-java の `dependent_of_the_run_pcw`）。Base と `base.cbl` も同じコードによりますが、テストはインタプリタでクラスライブラリそのものを使うものだけです（`class_library_classes_run_pcw`）。

Personal COBOL 1.1 のクラスライブラリのうち 5 つのクラスがそのまま実行されます。それぞれに、よりどころのページを挙げたドライバがあります：delegate、recurset、text、event、dependnt（cobaltite-interp のテスト `class_library_classes_run_pcw`）。

- ソースは `reference/` か COBALTITE_PCW が指すフォルダから読みます。ソースはリポジトリにないので、なければ "Skipped" と出します。
- ライブラリの残りがまだ当たる問題は [todo.md](../todo.md) の "Executing whole programs of the references" にあります。

拒否するもの：

- 二つ以上の依存物への `changed` と `deleted`。IdentitySet の順で届き、その順をどのページも述べていません。
- パラメータなしの `changed` と `deleted`。依存物は null を受けます。
- 送り出したオブジェクトに戻ってくるメッセージ。
- `getDependents`。"a list of dependents"（cldepn05）のクラスをどのページも述べず、dependnt.cbl にもありません。
- 依存物を持つか依存物であるオブジェクトの `copy`。

Dependent を継承するクラスライブラリのオブジェクトも同じメソッドを持ちます：コレクション（CharacterArray と ByteArray を含みます、clcoll00、clarry00）と Callback、entryCallback（clentr00）。Filename のスーパークラスは Base で（clflnm00）、依存物ではありません。それらについて拒否するもの：

- 依存物を持つか依存物であるとき、Personal COBOL 1.1 のクラスライブラリのソースでオブジェクトをコピーするメソッド：
  - `copy` と `basicCopy`、base.cbl。
  - `do`、`select`、`collect`、`detect`、`reject` などコピーの上で繰り返すメソッド、sequence.cbl、bag.cbl、valueset.cbl、dictinry.cbl。
  - `asArray`（clcoll03）など `withAll` を送る変換、collectn.cbl。
  - OrderedCollection と SortedCollection の `copyWith` と `display`、dynarray.cbl。
- 依存物を持つ引数をコピーするメソッド（`addAll`（clcoll02）、`removeAll`、`withAll`、`addAllFirst`、`removeAllAssociations` はそれに `do` などを送り、`resetValue` は `copy` を送ります）。
- そのような要素を持つコレクションの `deepCopy`（clcoll0g）。

浅いコピー（clbase03）は元のオブジェクトと同じ依存物と関連物のリストを持ち、コピーの `finalize` がそれを空にして破棄します（dependnt.cbl）。そのことをどのページも述べていません。これらのページは Server Express 2.0 と 4.0 SP2 で同じで、ここにあるほかのマニュアルは依存物について述べていません。

テスト：`micro_focus_dependent`、およびコンパイルしたものと Java での `oo-dependent-library-mf`。

#### CharacterArray と ByteArray

CharacterArray（`CharacterArray is class "chararry"`、clchar00）と ByteArray（`ByteArray is class "bytearry"`、clbyar00、"stores strings as objects"）を実行します。どちらも Array のサブクラスで、これらのメソッドについてページは同じことを述べています。

作るもの：

- `withLengthValue` と `withByteLengthValue`、項目の指定バイト数から（clchar1f、clchar1h、clbyar1e、clbyar1g）。
- `withAll`、同じクラスの別のもののコピー（clchar1d。Server Express 1.0 の clbyar1c）。
- `withValue`、null で終わる文字列から（clchar1g、clbyar1f）。
- `withSpaceOrNullTerminator`（clchar1i、clbyar1h）と `fromBuffer`、空白でも null でもない最後の文字まで（clchar0n、clbyar0m）。ByteArray のこれらのページは Server Express 4.0 SP2 の写し（amc.rocketsoftware.co.jp/manuals/SE40SP2）にあり、2.0 と 1.0 の写しにはありません。
- `ofReferences` は例外を起こします（clchar15、clbyar14）。
- `new` と `withLength` は、大きさを指定した "contents are undefined" のインスタンスを作ります（clchar14、clchar1e、clbyar13、clbyar1d）：`setValue`、`moveValue`、`resetValue` が文字を与えるまでは、これらと大きさ、`containsCharacters`、`finalize`、`isClass` だけを実行します。

インスタンスのもの：

- `display`、その文字を表示（clchar0k）。
- `getValue`、少なくとも同じ長さの項目へ（clchar0p）。
- `getValueZ` と `asParameter`、後に null を付けて（clchar0r、clchar07）。
- `getValueWithSize`、大きさまで（clchar0q）。
- `setValue`、"the same number of bytes ... as the current size" を読みます（clchar19）。
- `moveValue`、大きさに合わせて切るか空白で埋めます（clchar12）。
- `resetValue`、"also resets the size"（clchar18）。
- `PIC X` の文字の `atPut` とそうした文字への `at`、1 から大きさの外では例外（clchar0b、clarry01）。
- `sizeInBytes` と `size`（clchar1a、clseqn11）。
- `equal`、1 か 0（clchar0l）。`equalsIgnoreCase`（clchar0m）、ASCII の英字について。
- `containsCharacters`（clchar0h）。
- 数字だけのときの `asCOMP5`（clchar02）。
- その中の位置からの `indexOfSubCollection`（clchar13）。
- 新しいものを作る `concat`（同じクラスの別のものか cobolpicx のインスタンスと、clchar0f）、`concatZ`（clchar0g）、その範囲内の `copyFromTo`（clchar0i）、ASCII の `asLowercase` と `asUppercase`（clchar06、clchar0a）、両端の引用符かアポストロフィを取る `asInternalFilename`（clchar05）、`trimBlanks`（clchar1c）、`reverse`（clseqn0x）、`asCharacterArray` と `asByteArray`（clchar01、clbyar01）。
- `asArrayOfSubStrings` は x"20" 以下の文字で分けた Array を（clchar1b）、`asSeparateLines` は x"0A" で分けた OrderedCollection を作ります（clchar09）。
- `asPicX`、その長さの cobolpicx の複製のインスタンス（clchar08）。`asCOMP5Object`、`asCOMP5` の値を COBOLComp5 のインスタンスに入れたもの（clchar03）。
- 1 から 8 桁の 16 進数字の `asHEX`、PIC 9(9) COMP-5 で（clchar04、clbyar04）。
- CharacterArray の `copy`、同じ文字を持つ新しいものを作ります。chararry.cbl が Base の `basicCopy` を呼ぶからです（clbase0d、clbase03）。その `basicCopy` も実行します。
- Base の `finalize` と `isClass`。

ページにないところは、CharacterArray のソースである Personal COBOL for Windows 1.1（1996）の chararry.cbl によります：

- `compareTo`（-1、0、1）、`lessThan`、`greaterThan`、`lessThanOrEqual`、`greaterThanOrEqual`、`GreaterThanbyLengthValue`、`lessThanbyLengthValue`（clchar0e、clchar0z、clchar0s、clchar10、clchar0t、clchar0v、clchar11）は、ページに順序がありませんが、英数字項目として、短い方の後に空白を補って比べます。相手は CharacterArray、ByteArray、cobolpicx のインスタンスです。`equal` も同じく、`equalsIgnoreCase` と `equalsIgnoreCasebyLengthValue`（clchar17、ページは途中で切れています）は大文字にして比べます。
- `hash`（clchar0x）は、空白でない最後の文字から最初の文字へ、それまでの値の 47 倍にその文字を足します。途中で 9 桁を超えると拒否します。
- `description`（clchar0j）は、その文字を引用符で囲んだもの。
- `isCompatible`（clchar0y）は、どのコレクションでも 1。
- `withSpaceTerminator`（clchar1j）は、ページには null とありますが、最初の空白まで。
- `ofValues`（clchar16）は `new` が作るもの。
- `growTo`（clchar0u）は、chararry.cbl が SequencedCollection（クラス "sequence"）から継承するもので、文字の後を low-values で埋め、受け手を返します。
- `asSeparateLines` は長さ 0 の行を作りません。

Personal COBOL には ByteArray のソースがありません。ByteArray は、picx.cbl も同じことをするところで chararry.cbl のとおりに実行します。"The CobolPicx class provides the same functionality as ByteArray"（clbyar00）だからです：比較、`equal`、`hash`、`asSeparateLines`、`growTo`。`isCompatible` は ByteArray とだけ。

クラスライブラリの "display" は行を終えません：コレクションの "display" は各要素に "display" を送ってすべての要素を "between parentheses" に表示し（17.4.1）、コレクションのチュートリアルでは CharacterArray の "display" の後に `display " "` があります（7.1）。

##### 2 バイト環境で

規則 `run.dbcs-environment` によります（下の DBCSCharacterArray を参照）。chararry.cbl は "if not isSBCSEnv" のとき別のことをします：

- `withValue`、`withSpaceTerminator`、`withSpaceOrNullTerminator` は仕事全体を DBCSCharacterArray に渡します（130、157、185 行）。
- `withByteLengthValue` はそれに "isDBCSStringByteLengthValue" を問い合わせ（85 行）、`atPut` は文字の "charLengthInBytes" を（773 行）、`setValue` は "isDBCSStringLengthValue" を問い合わせます（487 行）。`withLengthValue` は `setValue` を送り（64 行）、`concat`、`asLowercase`、`asUppercase`、`asSeparateLines`、`trimBlanks`、`description`、`equalsIgnoreCasebyLengthValue` もそれを通して送ります（574、658、746、694 と 714、849、1077、438 行）。

規則の値によって実行するもの：

- `false` では 1 バイトのやり方を実行します。
- `true` ではこれらを DBCSCharacterArray と同じく拒否します。
- `"system"` では、仕事全体を DBCSCharacterArray に渡すメソッドは、それが何を返すかをどのページも述べていないので拒否し、ほかのメソッドはそこで読むバイトがどれも x"80" 未満のときだけ実行し、そうでなければ規則の名前を示して拒否します。

`moveValue` と `concat` は引数にも "containsDBCSCharacters" を問い合わせます（1014、548 行）。CharacterArray や cobolpicx ではこれは Base のメソッドで、false を返します（base.cbl）。1 バイト環境と同じです。そのため `moveValue` はどの値でも実行し、分岐しない `fromBuffer`、`withAll`、`copy` も同じです。ByteArray はソースがなく、分岐しません。インタプリタ、コンパイルしたプログラム、Java で同じ動作です。

##### 拒否する CharacterArray と ByteArray のメソッド

CharacterArray と ByteArray のほかのメソッドは拒否します。その中に：

- `new`、`withLength`、`ofValues` が作ったインスタンスの内容を、`setValue`、`moveValue`、`resetValue` が文字を与える前に読むもの。内容が未定義だからです（clchar14、clchar1e、clbyar13、clbyar1d）。chararry.cbl は "oopsnewindexedinstance" と "initialize" でそれを作り、どちらも内容を設定しません。
- `getValueWithSizeAtPosition`。オフセットが 0 から数えるか 1 から数えるかをページが述べておらず（clchar0w、clbyar0v、Server Express 2.0 も同じ）、chararry.cbl にもこのメソッドがありません。
- `getAddress`（clchar0o、clbyar0n）。クラスライブラリのオブジェクトの文字は、実行中にポインタが指せる記憶域にないためです。
- `charLengthInBytes`。どの文字が 2 バイトかはコードページによります（clchar0c）。
- ほかの内容の `asHEX`（Server Express 2.0 と 4.0 SP2 で同じ、DBCSCharacterArray の cldbar06 も。chararry.cbl には `asHEX` がありません）。
- 途中で 9 桁を超え、chararry.cbl の COMPUTE に収まらない `hash`。
- 受け手のクラスを取るところで二つのクラスを混ぜること、`equal` の引数でもコレクションの中でも。
- 項目の終わりを越えて読み書きすること。
- CharacterArray を継承するクラス。

ByteArray のうち、chararry.cbl と picx.cbl が異なるか picx.cbl にないもの：

- `description`（clbyar0i）。chararry.cbl では受け手のクラス、picx.cbl では CharacterArray。
- 末尾の空白だけが異なる長さの違う文字列の `equalsIgnoreCase` と `equalsIgnoreCasebyLengthValue`。chararry.cbl では true、picx.cbl では false。
- 名前とページ（clbyar1i）が食い違う `withSpaceTerminator`。
- `ofValues`（clbyar15）。
- ほかのクラスとの `isCompatible`。
- `copy` と `basicCopy`。ByteArray のソースがなく、独自の `copy` を持つかどうかわからないからです。

Server Express 4.0 SP2 の写しにだけあり chararry.cbl にないメソッド：

- `getDBCSClass` と `getSBCSClass`、"the class used for dbcs environments"（clchar1k から clchar1n）、`asDBKatakana`、`asDoubleByte`、`asHiragana`、`asSBKatakana`、`asSingleByte`（clchar1o から clchar1s）。何が実行を 2 バイト環境にするかをどのページも述べていないためで、dbcspicx と DBCSCharacterArray と同じです。
- `AsUnicode`。エンコーディングもクラスもページが述べていません（clchar1t）。
- `fromResource`、`ToOEM`、`ToOEMInLine`。システムのリソースと OEM 文字セットに関わります（clchar1u、clchar1w、clchar1x）。
- `initializeClassExtension`。そのページにはほかのメソッドの文章があります（clchar1v）。

これらのメソッドの Server Express 2.0 と 4.0 SP2 のページは 2026-12-17 に読み直しましたが、それ以上のことは述べていません。ここにはこれらを使うほかの本もありません。Personal COBOL for Windows 1.1 には CharacterArray のソースがありますが、ByteArray、Filename、DBCSCharacterArray のものはありません（後者はコンパイル済みの DBCSARRY.GNT だけです）。

#### DBCSCharacterArray

DBCSCharacterArray は、規則 `run.dbcs-environment` によって拒否します。これは実行が 2 バイト環境にあるかどうかを示します。何が実行を 2 バイト環境にするのかを、クラスライブラリのリファレンス（`isDBCSEnvironment`、clbase14）も言語リファレンスの DBCS の章（lhdbcs01、lhedbc01、コンパイラ指令のもの）も述べていません：

- Personal COBOL for Windows 1.1 の Base のソースはこれを CBL_GET_OS_INFO が返す DBCS サポートのビット 0 とし（base.cbl）、UNIX ではロケールが LANG とそのコードページです（cyaenv）。
- 1996 年の chararry.cbl と picx.cbl は EXTERNAL の項目 dbcsEnvironmentStatus を読みますが、それらのソースのどれもそれを設定しません。

規則の値：

- 方言は `"system"` です：そのとき `isDBCSEnvironment` と DBCSCharacterArray は拒否され、規則の名前が示されます。
- `false` では `isDBCSEnvironment` は 0 を返し、DBCSCharacterArray は拒否されます："It is illegal to create instances of DBCSCharacterArray in a single-byte environment"（cldbar00）で、その後どうなるかはどのページも述べていません。
- `true` では 1 を返し、DBCSCharacterArray はやはり拒否されます。何をするかをページが明らかにしていないからです：
  - どのバイトが 1 バイトまたは 2 バイトの文字になるか（`charLengthInBytes`、cldbar0l。`atAndByteLength`、cldbar0i）は、ロケールの文字集合、たとえば日本語の Shift-JIS や EUC（cyswit、lhedbc01）、中国語や韓国語の文字集合（gsfeat）によりますが、クラスライブラリのページはそれを示していません。
  - `at` と `atAndByteLength` は文字を GROUP で返し（cldbar0g、cldbar0i）、その大きさも、1 バイトの文字がその中のどこに入るかも、どのページも述べていません。
  - EUC には 3 バイトの文字があり、"1 バイトか 2 バイト"（cldbar0l）はそれを含みません。
  - `asUppercase` と `asLowercase`（cldbar0e、cldbar09）は、2 バイトの英字が変わるかどうかを述べていません。

Personal COBOL 1.1 には DBCSCharacterArray のソースがなく（そのクラスライブラリで環境にかかわるのは base.cbl と guibase.cbl で、ほかに DBCSCharacterArray を呼ぶ chararry.cbl と picx.cbl があります）、Server Express 2.2、5.0、5.1 のページも同じです（amc のサイトの SE22、SE50、SE51）。ここにある Net Express のマニュアルにはクラスライブラリのページがなく、amc のマニュアルは Server Express からです。インタプリタ、コンパイルしたプログラム、Java で同じ動作です。

#### Filename

Filename（`Filename is class "filename"`、Server Express 4.0 SP2 の写しの clflnm00）、つまり "an operating system filename" を実行します。

作るもの：

- `withValue`、null で終わる文字列から（clflnm13）。
- `withName`、CharacterArray から（clflnm12）。
- `withLengthValue`、項目のその数のバイトから（clflnm11）。
- `withBufferLengthValue`、末尾の空白を除いて（clflnm14）。

インスタンスのもの：

- `getValue`、名前を少なくとも同じ長さの項目へ（clflnm0l）。
- `getValueZ` と `asParameter`、後ろに null を付けて（clflnm0m、clflnm04）。
- `size` と `sizeInBytes`、名前の長さ、PIC 9(9) COMP-5 で（clflnm0y、clflnm0z）。
- `copy`（clflnm09）。
- ほかの Filename との `equal` と `equalsIgnoreCase`、CharacterArray と同じく（clflnm0a、clflnm0b）。
- `asExternalFilename`、名前を引用符で囲んだ CharacterArray（clflnm02）。
- `containsCharacters`、1（clflnm08）。
- `exists`、`IsDirectory`、`sizeOfFile`、その名前のファイルについて、名前をそのまま使い、ないときは 0（clflnm0c、clflnm0n、clflnm10）。
- `setPathZ`、`setBasenameZ`、`setExtensionZ`、例にあるような名前、つまり c:\dos\fred.txt のようにパスが "\" で終わり、その後に点が一つある名前について（clflnm0x、clflnm0t、clflnm0v）。同じことを CharacterArray で行う `setPath`、`setBasename`、`setExtension`。CharacterArray は `withName` が名前として受け取るオブジェクトのクラスです（clflnm0w、clflnm0s、clflnm0u、clflnm12）。
- Base の `finalize`（clflnm0g）と `isClass`。

拒否するもの（clflnmzz）：

- `basename`、`extension`、`path`、`filenameWithOutDir`。返すオブジェクトのクラスが CharacterArray か Filename（パスも Filename の一つです）かをページが述べていません（clflnm05、clflnm0e、clflnm0r、clflnm0f）。
- CharacterArray でないクラスのオブジェクトを渡す `setBasename`、`setExtension`、`setPath`。
- ほかの形の名前の部分を設定するメソッド。
- `fullfilename`。ページが `basename` の返すものを書いています（clflnm0j）。
- `AppendDir`。例が c:\dos のあった所に c:\windows\tmp を置いています（clflnm01）。
- `expandWildcards`、`findFirst`、`findNext`。どんなワイルドカードがあるかもファイルの順序もページが述べていません（clflnm0d、clflnm0h、clflnm0i）。
- `containsDBCSCharacters`。ページが `containsCharacters` のすることを書いています（clflnm07）。
- `IsHidden`、`IsReadOnly`、`IsSystemFile`。システムのどのファイルがそれに当たるかをページが述べていません（clflnm0o、clflnm0p、clflnm0q）。
- `asInternalFilename`、"Return the internal filename"（clflnm03）。
- `getAddress`。アドレスを OBJECT で返します（clflnm0k）。
- ディレクトリや 999999999 バイトを超えるファイルの `sizeOfFile`。
- コレクションの中の Filename。

Server Express 2.0 にも `withLengthValue` と `withName` 以外は同じページがあり、Server Express 2.2、5.0、5.1 のページも一字一句同じです（調査の記録は [evidence.md](evidence.md#mf-oo-filename) にあります）：2.2 と 5.0 のクラスの概要（clflnm00）は `basename`、`extension`、`path`、`filenameWithOutDir`、`fullfilename` が返すものを "lnkPath" と呼びますが、そのクラスは述べていません。Personal COBOL for Windows 1.1 には Filename のソースがありません。その Base の `containsDBCSCharacters` は false を返しますが（base.cbl）、自分のページを持つ Filename のものが何を返すかはそこからわかりません。ここにある Visual COBOL と Enterprise Developer の本にはクラスライブラリがなく、Filename を使う本もありません。

#### クラス event

event（`event is class "event"`、Server Express 4.0 SP2 の写しの clevnt00）、つまり "contains information about an event raised by an object"：

- `withObjectEventId`、"Create a new event object for lnkObject and lnkEventId"（clevnt05）、null でもよいオブジェクト参照と PIC 9(9) COMP-5 の項目を取ります。
- インスタンスの `getId`（clevnt02）と `setId`（clevnt04）、PIC 9(9) COMP-5 で。
- `getObject`、"the object that received the event"（clevnt03）、つまり作ったときのオブジェクト。
- Base の `finalize` と `isClass`。

拒否するもの：

- Base の `new`。そのような event のオブジェクトと id をどのページも述べていないためです。
- イベントを送る Base の `dispatchEvent` と `setEventTo` は実行しません。

#### 辞書

Dictionary（`dictionary is class "dictinry"`、cldict00）の "ofValues"。Association クラスそのもの（`Association is class "associtn"`、classn00）をテンプレートとし、キーとデータはオブジェクトです（7.3）：

- `atPut`、`at`、`atOrNil`、`includesKey`、`removeKey`、データについての `includes` と `occurrencesOf`、`size`（clbagg0d）、`isEmpty`（clcoll0s）、`finalize`。
- キーとデータはコレクションと同じく "equal" で比べます（7.1）：Base のもの（オブジェクト参照を比べる）、NilObject のもの、CharacterArray のもの。
- 持たないキーの `at` と `removeKey` は例外を起こし、ハンドラが登録されていないので実行が終わります（20.2.6）。

IdentityDictionary（`identitydictionary is class "idictnry"`、clidic00）の "ofValues"。Association をテンプレートとし、上の Dictionary と同じですが、キーを見つけるのは "only if the dictionary contained the same object reference" のときです。固有データのキーはバイトで比べ、`includes` と `occurrencesOf` ではデータを "equal" で比べます。ページが述べていないところは Personal COBOL for Windows 1.1 のクラスライブラリのソース（idictnry.cbl、dictinry.cbl、1996）によります。

##### "ofAssociations" の辞書

Dictionary または IdentityDictionary の "ofAssociations"。"will actually store instances of assocTemplate" です（cldict0r）："the actual dictionary only stores the object handles to the associations"（opfwcl）。そのため、ある association に `setData` で格納したデータが `at` の返すデータです。

- そのテンプレートのインスタンスの `add`："If the dictionary already contains this association then it is not added"（cldict01）。
- `atPut`、キーの association にデータを格納するか、新しい association を作ります（cldict07）。
- `associationAt`（cldict02）、持っている association の `includesAssociation` と `removeAssociation`（cldict0p、cldict0y）。
- "ofValues" の Dictionary と同じ `at`、`atOrNil`、`includesKey`、`removeKey`、`size`、`isEmpty`。
- `finalize` は先に association を破棄します（cldict0h）が、そのキーとデータは破棄しません（clcoll0n）。

Personal COBOL 1.1 の dictinry.cbl は association を "equal" で探します。association の "equal" は Intrinsic のもので、キーを比べます（intrnsic.cbl、associtn.cbl）：

- そのため、持っている association と同じキーの別の association は追加されず、含まれているとされ、その `removeAssociation` は持っているほうを取り除きます。
- 持っていないキーの association の `removeAssociation` は例外 12、"The element searched for does not exist" を起こします（oocobol.err）。
- `includes` と `occurrencesOf` はデータを探します。

ページにないので拒否するもの：ほかのテンプレートのインスタンス。

##### 両方の種類の辞書のメソッド

両方の種類の Dictionary と IdentityDictionary のメソッド。ページと、ページが述べていないところは dictinry.cbl によります：

- 一度だけ持っているデータの `keyAtData` とオブジェクトの `keyAtDataByIdentity`（cldict0k、cldict0o）、持っていないデータには例外を起こします。
- 固有データの辞書が持たないキーの `atOrNil` は low-values を返します（cldict06）。
- `keys`、辞書の大きさのキーの ValueSet（cldict0l）。
- 項目が一つか無い辞書の `data` と `associations`、および各項目のデータがすべて同じときの `data`、OrderedCollection です（cldict0c、cldict03。項目が一つの "ofValues" の辞書の `associations` は拒否します。dictinry.cbl は association のテンプレートで値を作るからです）。
- 項目が一つか無い辞書、または各項目の表示がすべて同じ辞書の `display` と `displayKeysAndData`（clcoll0i、clcoll0j）。collectn.cbl と dictinry.cbl のとおり、"(" を表示し、各項目についてデータ、またはキー、"->"、データをそれぞれの `display` で表示し（CharacterArray、ByteArray、cobolpicx のデータはその文字、null は "nil"、clnill05）、空白を一つ表示し、最後に ")" を表示します。改行はしません。
- `copy` と `basicCopy`、浅いコピー（cldict0a、cldict08）。
- `deepCopy`、キーとデータの組の浅いコピー、"ofAssociations" では各 association の copy（cldict0d、collectn.cbl）。
- `copyEmptyWithSize`（cldict0b）。
- `grow`（cldict14）。
- 深さ 1 以上の `deepFinalizeWithDepth`、association か、オブジェクトであるキーとデータを finalize し、それから辞書を finalize します（cldict0g、clcoll0m）。
- 別の "ofAssociations" の Dictionary の association による `removeAllAssociations`（cldict10）、もう一方の種類の Dictionary には例外 10、"Collections are incompatible" を起こします。
- `ofValuesAuto` と `ofAssociationsAuto`、キーとデータのテンプレートから association のテンプレートを作ります（cldict0v、cldict0s）。

`remove`、`ofReferences`、`withAll` は例外 16、"Class should not implement this method" を起こします（cldict0x、cldict0t、cldict13、base.cbl）。

##### 辞書のイテレータ

Dictionary と IdentityDictionary のイテレータメソッド。項目が一つか、ない辞書に限り、Personal COBOL 1.1 の dictinry.cbl に従います：

- `do` と `doWithOutCopy` はデータを渡します（cldict0e、cldict0f）。`keysdo` はキーを（cldict0n）、`keysAndDatado` はキー、それからデータを渡します（cldict0m）。それぞれオブジェクト参照か、そのテンプレートのデータです。
- `select` と `reject` は、残した項目を持つ同じ種類の新しい辞書を返します（cldict11、cldict0w）。"ofAssociations" の辞書では同じ association です。
- `associationsDo` と `associationsDoWithOutCopy` は "ofAssociations" の辞書の association を渡します（cldict04、cldict12）。

項目が二つ以上でもデータがすべて同じなら `do` と `doWithOutCopy` も、メソッドがすべての項目に同じ値を返すなら `select` と `reject` も実行します。渡すものと返すものから順序は見えないからです。インタプリタ、コンパイルしたプログラム、Java で同じ動作です。

拒否するもの：

- そのほかの、項目が二つ以上の辞書。Dictionary は ValueSet で、"stores non-ordered elements" です（cldict00、clvalu00）。項目を渡す順序をどのページも示していません（dictinry.cbl はキーのハッシュの表の順に渡します。下を参照）。
- メソッドが一部の項目には 1 を返し、すべてには返さない `select` と `reject`。各項目に送った後で拒否します。新しい辞書がどの項目を持つかがその順序によるからです。
- 項目のある "ofValues" の辞書の `associationsDo` と `associationsDoWithOutCopy`。Association のインスタンスを持たず、dictinry.cbl は格納したとおりにキーとデータを渡すからです。
- `reverseDo`、`collect`、`detect` など、ValueSet から継承するイテレータ。dictinry.cbl にはなく、格納したとおりに項目を渡すことになるからです。

テスト：`micro_focus_iterators_of_dictionaries` と `micro_focus_order_of_dictionaries`、およびコンパイルしたものと Java での `oo-dictiter-mf` と `oo-dictionary-order-mf`。

##### キーの位置

Dictionary のキーの位置と、COBOL で書かれた "equal" と "hash" を持つキー。ページが述べていないところは Personal COBOL 1.1 の dictinry.cbl と valueset.cbl によります：

- Dictionary は作られたときの大きさと同じ数の位置を持ちます（cldict0u、cldict0r）。
- `findKey` はキーに "hash" を送り（clbase0x）、それを容量で割った余りの位置から始めて、各位置のキーに探すキーを引数として "equal"（clbase0t）を送り、どれかが 1 を返すか空の位置に来るまで続けます。
- `atPut` と `add` は、容量の十分の七が大きさ以下のとき、まず (容量 + 5) × 2 の位置に大きくし、位置の順に項目を入れ直します。そのとき "hash" をもう一度送り、"equal" を加えるキーに（"ofValues"、Association の "equalbyLengthValue" による）または位置にあるキーに（"ofAssociations"、Intrinsic の "equal" による）送ります。
- `removeKey` と `removeAssociation` はその後ろの項目を位置に入れ直し（fixCollisionsFrom）、"hash" と "equal" を送ります。
- `grow`（cldict14）も入れ直し、"ofAssociations" の `deepCopy` は大きさと同じ容量の辞書にコピーを加えます。
- 組み込みデータのキーはそのクラスのハッシュを使います。IdentityDictionary はどちらも送りません（idictnry.cbl）。
- インタプリタ、コンパイルしたプログラム、Java がメソッドを呼び出し、"equal" は PIC X COMP-5 で 1 か 0、"hash" は PIC S9(9) COMP-5 を返します。
- Dictionary "ofAssociations" が持つ association の `setkey` と `setValue`（classn0r、classn0s）は新しいキーを入れ、association は元の位置に残ります。`findKey` がそれを新しいキーで見つけるのは、その位置かその前から始めるときだけです（associtn.cbl）。

ページにないので拒否するもの：

- 自分の "equal" を持ち、"hash" は Base のもの（オブジェクトハンドル）のキー。
- COBOL の "hash" を持たないキーの辞書に持つキーを入れること、またはその逆。位置が保持しないクラスライブラリのハッシュによるからです。
- 負のハッシュ。
- 入れ直すときに持っている二つのキーが等しいとする "equal"。
- association の位置か新しいキーのハッシュがわからないときの `setkey` と `setValue`、および IdentityDictionary のもの。オブジェクトハンドルのハッシュは保持しないからです。
- そのようなメソッドを持つキーの辞書の `select`、`reject`、`collect`。

##### 項目の順序

Dictionary のうち、項目の順序が見えるところでその順序に依存するものは拒否します。どのページもその順序を述べていないからです。Personal COBOL 1.1 の dictinry.cbl はキーのハッシュの表の順ですが、Dictionary は ValueSet で "stores non-ordered elements" であり（cldict00、clvalu00）、"In non-indexed collections, elements are not stored in a defined order"（opfwcl）なので、頼れる順序はありません。このクラスのページとオブジェクト指向プログラミングガイドで、順序、または順序によらない使い方を探しました。調査の記録は [evidence.md](evidence.md#mf-oo-dictionary-order) にあります。

したがって拒否するもの：

- 各項目の表示が同じでない `display` と `displayKeysAndData`。
- 項目が二つ以上のとき、キーか association を渡すイテレータと、すべて同じではないデータを渡すイテレータ（上を参照）。
- 項目が二つ以上でデータがすべて同じではない `data`、項目が二つ以上の `associations`。
- 二度以上持っているデータの `keyAtData`。"the first occurrence"（cldict0k）はその順序での最初のものであり、各項目のキーは決して同じではないからです。
- 辞書とそれ自身の `removeAllAssociations`。

Dictionary のうち、ほかに拒否するもの：

- キーかデータが CharacterArray、ByteArray、cobolpicx のデータ、null のどれでもない `display` と `displayKeysAndData`。
- 同じテンプレートの "ofValues" の二つの辞書の `removeAllAssociations`。互換かどうかはそれらを作った Association のクラスによるからです。
- 深さ 0、または深さ 2 以上でコレクションの要素がある `deepFinalizeWithDepth`。
- 自分の "equal" や "hash" を持つクラスのデータ。そのようなメソッドを送るのはキーの位置だけで（上を参照）、データの比較はそれを拒否します。ほかのコレクションは "equal" を送ります（[Collection のメソッド](#collection-のメソッド)）。
- CharacterArray と別のクラスのオブジェクトとの比較。

#### SystemDictionary、SymbolTable、CobolComp5Association

SystemDictionary（`systemDictionary is class "systemd"`、clsyst00）、"Enables you to store objects associated with 32 character keys"：

- 32 文字のキーの `at`、`atPut`、`removeKey` と、null で終わるキーの `atz`、`atzPut`、`removeKeyz`。Personal COBOL 1.1 の systemd.cbl はこのキーを空白で埋めます（clsyst01 から clsyst08）。
- `new` は例外 16 を起こします（clsyst06）。

拒否するもの：

- "MFCL" で始まるキー。"all class library keys" がこれで始まりますが、ここのクラスライブラリは自分のキーを持たないからです。
- 33 文字の中に null のないキー。"a maximum of 32 bytes" より長いからです。
- null で終わる空のキー。systemd.cbl は長さ 0 の部分参照を転記するからです。

SymbolTable（`SymbolTable is class "symbtab"`、clsymb00）：`new`（clsymb04）、"a null-terminated string which can be up to 32 characters long" のキーの `atPut` と `atOrNil`（clsymb02、clsymb01）、`size`、`isEmpty`、`finalize`。拒否するもの：

- 空白で終わるキー。空白を除いたキーなのかどうかページにないからです。
- ほかのメソッド。このようなキーで何をするかページにないからです。Server Express 2.0、4.0 SP2、5.1 で同じで、Personal COBOL 1.1 にはそのファイル symbtab.cbl のソースがありません。

CobolComp5Association（`CobolComp5Association is class "compasoc"`、clcmpa00）、"maps pic x(4) comp-5 items to object references"：Personal COBOL 1.1 の compasoc.cbl が作るとおり、COBOLComp5 のキーとオブジェクトのデータの Association の複製として。

#### Bag と集合

Bag（`Bag is class "bag"`、clbagg00）の "ofReferences"、つまり "a collection which stores non-ordered elements"。上と同じく "equal" で比べます：`add`、`addwithOccurrences`、`includes`、`occurrencesOf`、持っている要素の `remove`、`size`、`isEmpty`、`isIndexed`（0）、`finalize`。

Bag のうち拒否するもの：持たない要素の `remove`（ページが述べていません）、null の要素。その `copy`（clbagg04）とイテレータ（clbagg05）は実行します。[Collection のメソッド](#collection-のメソッド)と[コレクションのイテレータ](#コレクションのイテレータ)を参照してください。

ValueSet（`ValueSet is class "valueset"`、clvalu00）の "ofReferences"。"Duplicates are not allowed" で、上と同じく "equal" で比べます。IdentitySet（`IdentitySet is class "iset"`、cliset00）は "compares object references instead of values"：

- `add`、`includes`、`occurrencesOf`（1 か 0、clvalu0b）、`RETURNING` なしの `remove`（ないときは例外、clvalu0f）、`size`、`hash`（大きさ、clcoll0o）、`isEmpty`、`capacity`、`grow`、`copy`（浅いコピー、clvalu05）、Bag、Array、OrderedCollection または集合との `concat` と `minus`（clvalu04、clvalu0a）、`finalize`。
- "equal" は、"findElement" が hash の位置から探す位置の要素にだけ送られます（下を参照）。
- すでにある要素と等しい要素は加えられません。`concat` でも同じです："If you attempt to add a duplicate element, it is ignored"（Server Express 1.0 の clvalu01。2.0 の写しには ValueSet の `add`、`do`、`includes` のページがありません）。チュートリアルは "will cause an exception" とも "will not be added a second time" とも言っていますが（opcolu）、クラスのページに従います。

拒否するもの：

- `remove` は戻り値のパラメータを挙げていないのに要素を返すと言うので、`RETURNING` 付きは拒否されます。
- 比べ方の違うコレクションとの `minus` も拒否されます。どちらの比べ方を使うか、どのページにもないからです。

ValueSet と Bag は valueset.cbl と bag.cbl のとおり位置で要素を探すので、COBOL で書かれた "equal" と "hash" を持つ要素は実行します（テスト `micro_focus_collections_send_equal`）：

- ValueSet は探す要素に "hash" を送り、容量で割った余りの位置から始めて、各位置の要素に "equal" を送ります。どれかが true を返すか空の位置に来るまでです（valueset.cbl の "findElement"）。
- `add` は、容量の 10 分の 7 が大きさ以下のとき、まず (容量 + 5) × 2 の位置に大きくし、要素を位置の順に入れ直します。`grow` も同じで、その後の `capacity` は新しい大きさを返します。
- `remove` はその位置を空にし、後ろの要素をそれぞれの位置に入れ直します（"fixCollisionsFrom"）。
- Bag は要素とその数の Dictionary を持つので（bag.cbl）、`add`、`occurrencesOf`、`remove` はその中で要素を探します。bag.cbl が "includesKey" の後に "associationAt" や "at" を送るところでは 2 回探します。

自分の "equal" を持ち、"hash" は Base のもの（オブジェクトハンドル）である要素は拒否します。その位置はどのページにもないからです。IdentitySet はオブジェクト参照を比べ、どちらも送りません。

#### Array と OrderedCollection

Array（`Array is class "array"`、clarry00）の "ofReferences"、つまり "an indexed collection of objects" で、添字は "range in value between 1 and the size of the array"：

- `atPut` と `at`、その外では例外を起こします（clarry01、clarry02）。
- `first` と `last`（clseqn0g、clseqn0o）。`size`、`includes`、`occurrencesOf`（clseqn0r）。
- `RETURNING` なしの `growTo`（clseqn0k）。
- 例外を起こす `add`（clarrd01）。
- `finalize`。

`atPut` が格納しなかった要素が何を持つかはどのページにもないので、それを使うと拒否されます。

OrderedCollection（`OrderedCollection is class "ordrdcll"`、clordc00）の "ofReferences"。`add`、`addFirst`、`addLast`、`addAfter`、`addBefore`、`addAfterIndex`、`addBeforeIndex` の順に並びます：

- `at`、追加済みの要素への `atPut`（7.1）、`after`、`before`、`first`、`last`。
- `remove`、`removeAtIndex`、`removeFirst`、`removeLast`。
- `size`、まだ大きくなっていないときの `capacity` と `clear`（どれだけ大きくなるかはどのページにもありません）。
- `includes`、`occurrencesOf`、`isEmpty`、`finalize`（cldyar、clseqn）。

ページが例外とするものは実行を終わらせます。例外ハンドラーが登録されていないからです（20.2.6）。コレクションを別のコレクションの要素にすると拒否されます。その "equal" は要素を比べるからです（clseqn0d）。

Array と OrderedCollection の、そして SortedCollection のうちその順序を保つもの：

- 2 つの添字の間の `firstIndexOf`、`lastIndexOf`、`firstIndexOfIdentity`。要素がなければ 0 を返します（clseqn0h、clseqn0p、clseqn0i）。
- `isatIdentity`（clseqn0m）。
- ある添字からの `indexOfSubCollection`。Array、OrderedCollection、SortedCollection がなければ 0 を返します（clseqn0q）。
- OrderedCollection の `isat`（cldyar0i）。
- Array と OrderedCollection の `atAllPut`（clseqn01）と 2 つの添字の間の `replaceAll`（clseqn0w）。
- OrderedCollection の `addAllFirst` と `addAllLast`。Array、OrderedCollection、SortedCollection の要素を加えます（clordc03、clordc04）。`addSubCollectionFirst` と `addSubCollectionLast` はその一部を加え、ほかのオブジェクトでは例外を起こします（clordc0a、clordc0b）。

ページにないので拒否するもの：

- 範囲外または逆順の添字。
- 空の部分コレクション。
- 順序のないコレクションの要素。
- "ofValues" の要素の同一性による比較。

OrderedCollection と SortedCollection の `removeFirstandFinalize` と `removeLastandFinalize`、"Remove and destroy the first aNumber of elements. Raise an exception if there are fewer than aNumber of elements"（cldyar0r）、後者は "the last"（cldyar0s。Server Express 2.0 と 4.0 SP2 で同じ）。どう破棄するかはページにありません。Personal COBOL for Windows 1.1（1996）の dynarray.cbl と同じく：

- "ofReferences" のコレクションの各要素が最初から、または最後から順に "finalize" を受け取ります：引数なしの COBOL で書かれた自分のメソッド、なければ Base のメソッドで、これはクラスライブラリのオブジェクトと同じく要素を破棄します。
- "ofValues" のコレクションの要素は受け取りません。

拒否するもの：

- クラスオブジェクトへの "finalize"。そのときどうなるかを述べるページがないためです。
- 要素が "finalize" を受け取っている間のそのコレクションへのメッセージ。ここでは最初に全部を取り除くが、dynarray.cbl は各要素をその "finalize" の後で取り除くためです。

##### 同じ species の新しいコレクション

Array、OrderedCollection、SortedCollection の、同じ species の新しいコレクションを作るメソッド。新しいコレクションは Array か OrderedCollection です。"Return OrderedCollection as the species of SortedCollections" だからです（clsrtd0d）：

- `copyFromTo`（clseqn05、cldyar0c）、`copyReplace`（clseqn06、cldyar0d）、`copyReplaceAll`（clseqn07、cldyar0e）、`copyWith`（clseqn08、cldyar0f）、`copyWithOut`（clseqn09、cldyar0g）、`reverse`（clseqn0x、cldyar0q）。
- Array と OrderedCollection の `insertAllAfter`（clseqn0l、clordc0c）、`concat`（clseqn04）、`copyEmpty` と `copyEmptyWithSize`（clcoll0e、clcoll0f）。
- コレクション自体を変える `replaceSubCollection`（clseqn0z）。

ページにないところは Personal COBOL for Windows 1.1（1996）のクラスライブラリと同じです：

- `concat` は引数の species のコレクションを作り、引数に `insertAllAfter` を送ります（sequence.cbl）。そのため引数が SortedCollection なら clsrtd08 の例外を起こします。
- Array の `copyReplaceAll` は前の出現の後から次の出現を探します（sequence.cbl）。
- 新しい OrderedCollection の容量は dynarray.cbl が与えるもので、`copyReplaceAll` ではコレクションの大きさの 2 倍です。
- fromSource からの要素が 2 つの添字の間の数より少ないと、`replaceSubCollection` は例外 4 "Size of the replacement collection does not match size indicated by indices" を起こします（sequence.cbl、oocobol.err）。SortedCollection では `atPut` の例外を起こします（clsrtd05）。
- SortedCollection の `copyWith` は `copy`（ソートメソッドを保ちます）を送り、複製に `add` を送ります（dynarray.cbl）。そのため複製は SortedCollection で、要素は `add` が置く位置に入ります（srtdclln.cbl）。その間に COBOL で書かれたソートメソッドを呼ぶことがあります。

拒否するもの：

- OrderedCollection の `copyReplaceAll` で重なり合う出現（dynarray.cbl は前の出現の次の位置から探します）。
- 空の置き換え対象。
- 範囲外または逆順の添字。
- 引数としての順序のないコレクション。

テスト：`micro_focus_copies_of_sequenced_collections`、`micro_focus_sorted_collection`、およびコンパイルしたものと Java での `oo-sorted-mf`。

#### SortedCollection

SortedCollection（`sortedcollection is class "srtdclln"`、Server Express 4.0 SP2 の clsrtd00）の "ofReferences" と "ofValues"：`add`、`addAll`、`addNoSort`、`reSort` は要素をソートメソッドの順に並べます（clsrtd01 から clsrtd03、clsrtd0a）。

- 既定ではオブジェクトの要素に "lessThanOrEqual" を送ります。COBOL で書かれたメソッド（"There is no default method for this in Base" だからです、opfwcl）か、CharacterArray または ByteArray のそのメソッド（clchar10、clbyar0z）です。
- `setSortMethod` は COBOL で書かれたオブジェクトのメソッドを指定します。このメソッドは 2 つの要素を受け取り、1 つ目が先なら 1、そうでなければ 0 を PIC X COMP-5 で返します（clsrtd0c、opfwcl、rhclex05）。
- これらのメソッドは INVOKE から入り、戻ると INVOKE が続きます。クラスの初期化の後と同じです。
- "ofValues" の要素はテンプレートの "lessThanOrEqualByLengthValue" で比べます。COBOLComp5 と cobolcompx は符号なしの 2 進数として（clintr0g）、SignedCobolComp5 は符号付きで（clscm506）、cobolpicx は COBOL が文字を比べるとおりに（picx.cbl）比べます。

どの要素をどの順に比べるか、等しい要素をどこに置くかはページにありません（2026-12-17 にローカルのマニュアルとウェブで調べました。Object COBOL 4.1、Server Express 2.0、REUZE 6.0d の opfwcl は "duplicates allowed" としか言っていません）。Personal COBOL for Windows 1.1（1996）の srtdclln.cbl に従います：

- `add` は二分法で位置を探し、ソートメソッドがその要素より前に置く要素の後に置きます（"indexForInserting"）。したがって "lessThanOrEqual" では等しい要素の後になります。
- `addAll` は要素を末尾に加え、`reSort` と `setSortMethod` は要素をそのままにして、どれもそのクイックソート（"sort"）で全体を並べます。そのため `setSortMethod` はすでにある要素も並べ直します。
- `withAllandSortMethod`（clsrtd0e）は aCollection のテンプレートとサイズでコレクションを作り、`setSortMethod` と `addAll` を送ります。
- SortedCollection、OrderedCollection、Array、Bag、ValueSet、IdentitySet の `withAll` は "Creates a new instance of a collection with the same members as aCollection"（clcoll14、clarrd03）で、aCollection のテンプレートとサイズでコレクションを作り、`addAll` と同じように要素を加えます（collectn.cbl）。Array には順に 1 つずつ入れます（arrayed.cbl）。

テスト：`micro_focus_sorted_collection_by_its_source`、およびコンパイルして Java でも実行する `oo-sorted-mf`。

`atPut` と `insertAllAfter` は例外を起こします（clsrtd05、clsrtd08）。順序を保つ OrderedCollection のメソッドは上と同じです。SortedCollection の `atAllPut`（clsrtd04）も実行します。その後、要素はすべて等しいので順序どおりです。`finalize`（clsrtd07）は、ほかのコレクションのものと同じくそれを破棄します。

拒否するもの：

- "ofValues" のコレクションの `setSortMethod` と `withAllandSortMethod`（メソッドはオブジェクト参照を受け取ります）。
- Bag、ValueSet、IdentitySet を渡す Array や OrderedCollection の `withAll`。その順序はどのページにもないからです。
- `setSortEntry`。そのページは持たないパラメーターを挙げています。
- `addNoSort` の後、`reSort` の前のほかのメソッド。これは "has undefined behavior" です（clsrtd03）。
- 並べ替えている最中のコレクションへのメッセージ。
- SortedCollection の `replaceAll`（clsrtd09）。新しい要素をソートメソッドの位置に置くかどうかページにないためです。

#### Collection のメソッド

Bag、ValueSet、IdentitySet、Array、OrderedCollection、SortedCollection が継承する Collection のメソッド：

- `asBag`、`asValueSet`、`asIdentitySet`（clcoll04、clcoll08、clcoll05）、`asArray` と `asOrderedCollection`（clcoll03、clcoll12）。Bag、ValueSet、IdentitySet では要素が 1 つ以下のときだけ実行します。その順序を述べるページがないからです（Personal COBOL 1.1 の dependnt.cbl がその依存オブジェクトについて呼び出します。テスト `micro_focus_unordered_with_one_element_or_none_pcw`、`oo-unordered-one-mf`）。
- テンプレートで判定する `isCompatible`（clcoll0r）。
- 各要素に `add` または `remove` を送る `addAll` と `removeAll`（clcoll02、clcoll0y、cldyar02）。そのため Array は clarrd01 と clseqn0v の例外を起こします。
- `indexOf`（要素がなければ 0、clcoll0q）。
- `isIndexed`（Bag 以外は真、clcoll0t、clbagg08）。
- cobolpicx のコレクションの `containsCharacters`（clcoll0c）。
- `display`（"("、各要素と空白、")"、clcoll0i）。
- `AsSeparatedString` と `As0ASeparatedString`（clcoll06、clcoll0z）。
- Array と Bag の `capacity`（その大きさ、clcoll09）。
- さらに Bag の `copy`（clbagg04）、`at` と同じことをする OrderedCollection の `atNoGC`（cldyar05）、Array の `grow`（大きさに 10 を足した数の 2 倍になります、clseqn0j）と例外を起こす `remove`（clseqn0v）。

ページにないところは Personal COBOL for Windows 1.1 の collectn.cbl、sequence.cbl、bag.cbl と同じです。

メソッドが PIC S9(9) COMP-5 で返す数（`size` など）は、0 以上なら符号のない 4 バイトの 2 進項目（dependnt.cbl の `pic x(4) comp-5` など）にも入ります。RETURNING の後の項目は、呼び出されるプログラムと同じく、メソッドが結果を置く場所で（HRLHLHOOXT07）、バイトは同じだからです。インタプリタ、コンパイルされたプログラム、Java がそうします（テスト `micro_focus_unordered_with_one_element_or_none_pcw`、`oo-unordered-one-mf`）。0 未満は拒否します。その項目ではバイトが別の数になり、メソッドがそれを返すと述べるページはないからです。

コレクションは、持っている要素に、渡された要素を引数として "equal" を送ります。COBOL で書かれた "equal" は実行します（collectn.cbl と dynarray.cbl の isat の "invoke anelement2 as object "equal" using anelement"、OO Programming with Object COBOL 7.1、clbase0t）。Array、OrderedCollection、SortedCollection は、そのソースと同じ回数、同じ順序で送ります（テスト `micro_focus_collections_send_equal`）：

- `includes`、`firstIndexOf`、`indexOf`、`remove`、`after`、`before`、`addAfter`、`addBefore`：最初の要素から、どれかが true を返すまで。
- `lastIndexOf`：最後の要素から逆向きに、どれかが true を返すまで。
- `occurrencesOf`、`copyWithOut`、`replaceAll`：各要素に 1 回ずつ。
- `indexOfSubCollection` と `copyReplaceAll`：各位置で、部分コレクションの要素に順に、どれかが false を返すまで。

インタプリタ、ネイティブ・コード、Java への変換はこのとおりです。これらはハッシュを使わないので、"hash" は送りません。Bag と ValueSet はハッシュを使います（[Bag と集合](#bag-と集合)）。Dictionary のデータは、自分の "equal" や "hash" を持つ要素を引き続き拒否します。どの要素に "equal" をどの順序で送るかが、そのエントリの順序で決まるからです。

拒否するもの：

- Bag、ValueSet、IdentitySet の要素の順序によるもの（`asArray`、それらを引数とする OrderedCollection の `addAll`、`display`）。
- 添字の位置を持たないそれらの `indexOf`。
- 固有データの `asIdentitySet`。
- ほかのコレクションの `containsCharacters`（collectn.cbl はテンプレートに尋ねますが、その答えはどのページにもありません）。
- CharacterArray、ByteArray、cobolpicx のデータ以外の要素の `display`。
- CharacterArray 以外の要素または空のコレクションの `AsSeparatedString`。
- RecursiveSet、"a private class which is used by the class library to prevent recursive display of collections"（clrcrs00、clrcrs02 から clrcrs09）。ここではコレクションの `display` はコレクションを表示せず、`getSet` が返す集合のクラスはどのページにもないためです。

Collection 自身の `add`、`remove`、`doWithOutCopy`、"Raise an exception as this should be implemented by a subclass"（clcoll01、clcoll0x）または "in a subclass of Collection"（clcoll0l）は、どのコレクションも自分のものを持つので使われません。

#### コレクションのイテレータ

Array、OrderedCollection、SortedCollection、Bag、ValueSet、IdentitySet のイテレータメソッド。各要素を、Callback が指す COBOL で書かれたメソッドに渡します。"To use any of the iterator methods you need to provide a Callback object. The Callback is passed each element of the collection as a parameter in turn"（opfwcl）。メソッドは、Callback の `new` が格納したパラメータ（clcalb05）の後に要素を受け取ります。要素はオブジェクト参照で、"ofValues" のコレクションではそのデータです：

- `do`、`doWithOutCopy`、`reverseDo`（clcoll0k、clseqn0b、clseqn0c、clseqn0y、clbagg05、clvalu06、clvalu07、clvalu0g）。
- `keysAndDatado`。要素の前に、PIC S9(9) COMP-5 の添字を渡します（clseqn0n）。
- `withDo`。要素の後に、もう一方のコレクションの対応する要素を渡します（clseqn12）。大きさの異なるコレクションでは例外を発生させます。
- `select` と `reject`。メソッドは PIC X COMP-5 で 1 か 0 を返します（clcoll11、clcoll0w、clseqn10、clseqn0u、cldyar0t、cldyar0k）。
- `collect`。メソッドは新しい要素を返します（clcoll0b、clseqn03、cldyar0b）。
- `detect`（clcoll0h）。見つからなければ例外を発生させます。
- `findFirst`、`findLast`（clseqn0e、clseqn0f）、`removeAllSuchThat`（cldyar0m）、`quitIteration`（clcoll0v）。

`select`、`reject`、`collect` の新しいコレクションは、このコレクションと同じ species です。SortedCollection では OrderedCollection です（clsrtd0d）。ページに記述のない点は、Personal COBOL for Windows 1.1 の collectn.cbl、sequence.cbl、dynarray.cbl、bag.cbl、valueset.cbl に従います：

- `do`、`reverseDo`、`keysAndDatado`、`withDo`、`collect`、`detect` は、コピーの要素を渡します。そのため、メソッドはコレクションを変更できます。
- `removeAllSuchThat` は、メソッドが 1 を返すと、その要素をすぐに削除します。
- 反復がないときの `quitIteration` は何もしません。`findFirst`、`findLast`、`removeAllSuchThat` はそれを見ません。
- 例外は oocobol.err の 6 と 12 です。

インタプリタ、コンパイルしたプログラム、Java で同じ動作です。

拒否するもの：

- `doWithOutCopy`、`findFirst`、`findLast`、`removeAllSuchThat`、Array の `select` と `reject` は、コレクションそのものを読みます。その間にメソッドがコレクションを変更した場合です。そのとき渡す要素を、どのページも示していないからです。
- 等しくない要素を二つ持つ Bag や集合。"stores non-ordered elements" だからです（clbagg00、clvalu00）。
- RETURNING を持つ `do` のメソッド。そのインタフェースには RETURNING がありません（opfwcl）。
- "ofValues" のコレクションの `withDo`。
- entryCallback。
- 最も内側の反復が別のコレクションのものであるときの `quitIteration`。ページは "this collection" と書いていますが、collectn.cbl はどの反復でも終了させます。
- Java での cobolpicx データの `collect`。

#### 並べ替えたコピー、深いコピー、深い finalize

同じコレクションの：

- `asSortedCollection` と `asDefaultSortedCollection`（clcoll07、clcoll10）。要素を持つ SortedCollection を作り、既定のソートメソッドで並べます。`asSortedCollectionWithSort`（clcoll13）は、`setSortMethod` と同じく lnkReceiver と lnkMessage が示すメソッドで並べます。新しいコレクションはこのコレクションのテンプレートと大きさを持ちます。Personal COBOL for Windows 1.1 の collectn.cbl が SortedCollection に `withAll` を送るからです。
- `deepCopy`（clcoll0g、clseqn0a、cldyar0h）は、このコレクションと同じ species、同じ大きさのコレクション（SortedCollection では OrderedCollection、clsrtd0d）を作り、collectn.cbl、sequence.cbl、dynarray.cbl のとおり各要素に `copy` を送ります：
  - CharacterArray は文字ごと複製します（chararry.cbl での Base の `basicCopy`、clbase03）。
  - Bag、ValueSet、IdentitySet、Filename はそれぞれの `copy` のとおりに複製します（clbagg04、clvalu05、clflnm09）。
  - COBOL で書かれたオブジェクトは自身の `copy` メソッドで複製し（複製を作る前に問い合わせます）、そのメソッドがないものは Base の `copy`（clbase0d）、つまり同じデータを持つ新しいインスタンスで複製します。
  - ValueSet は自身の等価性で複製を加えます。
  - "ofValues" のコレクションでは `copy` を返します。
- `deepFinalizeWithDepth`（clcoll0m、clbagg0e）は、collectn.cbl の `deepfinalize` のとおり、各要素に `finalize`（COBOL で書かれたメソッドか Base のもの）を送り、次にコレクションに送ります。lnkDepth が 2 以上なら、コレクションである要素は一段浅い `deepFinalizeWithDepth` を受けます。

テスト `micro_focus_deep_copy_of_objects_written_in_cobol`、Java のテスト `deep_copy_of_objects_written_in_cobol`、コンパイルする `oo-deep-copy-mf` がこれを固定します。インタプリタ、コンパイルしたプログラム、Java で同じ動作です。

拒否するもの：

- クラスライブラリのほかのクラスのオブジェクトを要素とする `deepCopy`。ここでのクラスライブラリにはその `copy` がありません。
- 要素自身の `copy` が null を返すときの `deepCopy`。コレクションは null の要素を持たないからです。
- クラスオブジェクトを要素とする `deepCopy`。クラスオブジェクトの `copy` が何を作るかをどのページも述べていません。
- 自身の `copy` がなく delegate を持つオブジェクトを要素とする `deepCopy`。複製もそれを持つかをどのページも述べていません。
- "ofValues" の SortedCollection の `deepCopy`。ページは新しいコレクションを OrderedCollection としていますが、dynarray.cbl は SortedCollection を返します。
- "ofValues" のコレクションの `asSortedCollectionWithSort`。`setSortMethod` と同じです。
- lnkDepth が 0 の `deepFinalizeWithDepth`（ページが述べていません）、同じオブジェクトを二度以上持つコレクションの `deepFinalizeWithDepth`（もう一度破棄するかをページが述べていません）、lnkDepth の段の中の Dictionary。
- `displayKeysAndData`（clcoll0j）。collectn.cbl は各添字を COBOLComp5 の `display` で表示しますが、comp5.cbl にはそのメソッドがなく、Base のものがデータを表示することになり、それはどのページも述べていません。

#### 値のコレクションと固有クラス

"ofValues" のコレクション、"intrinsic data instead of object handles" を格納します（7.2）。次を実行します：

- テンプレートによる Bag、Array、OrderedCollection、ValueSet（clbagg0b、clseqn0t、clvalu0d）。
- Association の複製による Dictionary または IdentityDictionary（7.3）。

ValueSet の `privatenew` は "PRIVATE. Method to create a ValueSet of any type"（clvalu0e）で、`ofValues` と `ofReferences` が作るものを作ります。この 2 つはテンプレートのデータの長さかオブジェクト参照の長さを付けてこれを送ります（valueset.cbl）。ほかの長さは拒否します（テスト `micro_focus_collection_pages`）。

テンプレート：

- テンプレートはクラスライブラリの固有クラス COBOLComp5（`COBOLComp5 is class "comp5"`、clcmp500）、cobolcompx（`cobolcompx is class "compx"`、clcmpx00）、cobolpicx（`cobolpicx is class "picx"`、clpicx00）で、それぞれ 4、4、1 バイトの長さを "can store data"。あるいは `newClass` がほかの長さのために作る複製です："only data of the same length can be stored in collections"（18.2.1、clintr0j）。
- COMP-X の項目は 8 バイトまでで（18.3.1）、COMP-5 も同じです。どのページも述べていませんが、Personal COBOL for Windows 1.1 のクラスライブラリのソース（comp5.cbl、1996）で COBOLComp5 の `maximumSize` は 8 を返します。
- Association の `newClass` はキーとデータのテンプレートを取り、オブジェクトの部分には null を使います（7.3）。

##### Association

Association とその複製のインスタンスは "store key/data pairs"（classn00）：

- `keyData` と `key` が作り、`key` はデータを "low values or NULL" にします（classn0l、classn0k）。
- `getkey`、`getData`、`setkey`、`setData`（classn0e、classn0b、classn0r、classn0q）。
- テンプレートを持つ部分について、`keySize`、`dataSize`、`getkeySize`、`getDataSize` はその長さを PIC 9(9) COMP-5 で、`keyType`、`dataType`、`getkeyTemplate`、`getDataTemplate` は固有クラスまたは複製を返します（classn0m、classn04、classn0f、classn0c、classn0n、classn05、classn0g、classn0d）。
- `baseClass`（classn02）。
- `storingObjects` は部分にオブジェクトがあるかを返します（classn0t）。
- `hash`、固有のキーのハッシュです（classn0j、associtn.cbl）。
- キーの長さでのキーの `equalbyLengthValue`、`lessThanbyLengthValue`、`GreaterThanbyLengthValue`（classn0a、classn0o、classn0i）、オブジェクトのキーの `equalbyLengthValue` は "equal" によります。
- 固有の部分の `getValue` と `setValue`、キーとそれからデータのバイトです（classn0h、classn0s、intrnsic.cbl）。
- `displayKey` と `displayData`、その部分の "display" です（classn08、classn07）。
- 同じテンプレートの数の `asCharacterArray`、"("、キーの数字、"->"、データの数字、")" です（classn01。associtn.cbl はデータをキーのテンプレートで記述します）。
- `deepFinalizeWithDepth`（classn09）。

拒否するもの：

- オブジェクトの部分の大きさと型（ページにありません）。
- オブジェクトのキーの `hash`。
- バイトがオブジェクトハンドルであるオブジェクトの部分の `getValue` と `setValue`。
- ほかの部分の `asCharacterArray`。
- `deepCopy`。そのページは Server Express 2.0、4.0 SP2、5.0、5.1 のどれでもほかのメソッドの文で、Personal COBOL 1.1 にもありません（associtn.cbl、intrnsic.cbl、base.cbl）。

##### 値のコレクションのメソッド

コレクションのメソッドは上と同じで、要素を取るところや返すところはテンプレートの長さのデータです："Because a data item is returned, we can show it using the display verb"（7.2）。同じテンプレートのデータはバイトが同じなら等しいとします。

拒否するもの：

- 固有クラスへのほかのメッセージ（下のものを除きます）。
- "ofValues" の IdentitySet。比べるオブジェクト参照がないからです。
- 一つのコレクションにオブジェクトとデータを混ぜること。"You can't mix objects and intrinsics inside a single collection" だからです（7.2）。

##### INVOKE ... AS

`INVOKE 項目 AS クラス`："You can send a message to COBOL intrinsic data by using INVOKE...AS"、これは "uses the data item as an instance of the cloned class"（opfwin、18.2.2）。クラスは COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32（`CobolPicX32 is class "picx32"`、"equivalent to sending the "newClass" message to CobolPicX and specifying a 32 character length"、clpi3200）、またはオブジェクト参照にあるその複製です。Server Express 4.0 SP2 のページが述べていないところは、Personal COBOL for Windows 1.1 のクラスライブラリのソース（1996：intrnsic.cbl、comp5.cbl、compx.cbl、picx.cbl）によります。両者が違うときはページによります。

実行するもの：

- `size` と `sizeInBytes`（clintr0l、clintr0n）。
- `isComp5` と `isCompX`、自分のクラスなら true（clcmp50a、clcmpx09）、ほかのクラスなら Base と同じく false（clbase12、clbase13）。
- true を返す `isIndexed` と false を返す `isComponent`（clintr0b、clintr0a）。
- パラメータから "the current size of the Intrinsic" のバイトを読んで項目に設定する `setValue`（clintr0k）。
- 4 バイトの `getValue`（clintr06）。ページが PIC 9(9) COMP-5 を返すからです。
- 比較 `equalbyLengthValue`、`lessThanbyLengthValue`、`GreaterThanbyLengthValue`、`lessThanOrEqualByLengthValue`、`greaterThanOrEqualByLengthValue`（clintr04、clintr0e、clintr09、clintr0g、clintr0f、clcmp50b、clcmp508、clcmpx0a、clcmpx07、clpicx0k、clpicx0h、clpicx0l）。項目とパラメータの長さとデータを比べます。数は符号なしで COMP-5 または COMP-X のバイト順、1 から 8 バイト、文字は COBOL の比較で短いほうの後ろに空白を補います（comp5.cbl、compx.cbl、picx.cbl）。結果は 1 バイトの真理値です。
- `hash`（clcmp509、clcmpx08、clpicx0i）。数ならその数、文字なら空白でない最後の文字から先頭へ、それまでの値の 47 倍にその文字を足します（picx.cbl）。
- `asCharacterArray` と数の `description`、"with no leading zeroes" の数字の CharacterArray（clcmp501、clcmpx01、clintr02）、または文字の CharacterArray（clpicx01）。
- cobolpicx の `description`、その文字の CharacterArray の `description`（clpicx0e、picx.cbl）、つまり文字を引用符で囲んだもの（chararry.cbl）。

cobolpicx ではさらに：

- `display`（clpicx0f）。
- `at` と `atPut`（clpicx06、clpicx07）、データの外の添字は例外を発生させます。
- true を返す `containsCharacters`（clpicx0c、clpicx0d）。
- `equalsIgnoreCasebyLengthValue`（clpicx0m）、長さが違えば false、そうでなければ大文字にして比べます（picx.cbl）。
- `asUppercase`、`asLowercase`、`asPicX`、`trimBlanks`（clpicx05、clpicx02、clpicx03、clpicx0o）、`INVOKE ... AS` では "a static will be returned"、項目と同じ長さのデータで、`trimBlanks` は空白を除いた文字の後ろに空白を補います。

クラスへのメッセージ：

- `size` と `sizeInBytes`。
- 数のクラスの `maximumSize` は 8（clintr01、clcmp50c、clcmpx0b、comp5.cbl、compx.cbl）、cobolpicx のそれは intrinsic のもので h"0FFFFFFF"（clintr0h。intrnsic.cbl の maxnumberbytes、base.cbl に "Limit is 256Meg"）。
- false を返す `storingObjects`。
- COBOLComp5 の `isComp5`（clcmp507）。
- cobolpicx の `containsCharacters`（clpicx09）。
- `baseClass`。

PicXToObject（`PicXToObject is class "picxtoob"`）は Association の "newClass" が "with CobolPicX32 as key and a null object reference as data" で返すクラスです（clpixt00）。

##### 固有クラスのインスタンス

インスタンスを作るもの：

- `new`。ページは "an undefined value" としか述べていません（clintr0i）：low-values にします。根拠は Personal COBOL for Windows 1.1 のソース picx.cbl（1996）で、そこでは `withLength` が "newClass" のあとの `new` であり、`withLength` のページは値を "low-values" と述べています（clpicx0p）。
- `withValue`（clintr0q）。
- cobolpicx の `withLength` と `withLengthValue`（clpicx0p、clpicx0q）。

インスタンスは上のメソッドに応じ、`setValue` と `atPut` はインスタンスを変え、文字を返すメソッドは新しいインスタンスを返します。インスタンスにも `INVOKE ... AS` にも実行するもの：

- ほかのインスタンスと比べる `equal`、`lessThan`、`greaterThan`、`lessThanOrEqual`、`greaterThanOrEqual`（clintr03、clintr0c、clintr07、clintr0d、clintr08）。その大きさと値により、結果は PIC 99 COMP-5 です。
- `asCOMP5` と `asCompX`。自分のクラスのインスタンスならそれ自身、そうでなければ値と大きさが同じ新しいインスタンス（clcmp502、clcmp503、clcmpx02、clcmpx03）。
- 数の `asPicX`、数字のインスタンス（clcmp505、clcmpx04）。
- cobolpicx の `compareTo`、-1、0、1 のどれか（clpicx0a）、`equalsIgnoreCase`（clpicx0g）、`indexOfString`、データの外の添字は例外を発生させます（clpicx0j）、`concat`（clpicx0b）、`asSeparateLines`、改行の間の空でない部分ごとにインスタンスを持つ OrderedCollection（clpicx04）。
- Base の `finalize` と `isClass`（clbase0u、clbase10）。

ページにないので拒否するもの：

- 長さがクラスと違う項目。そのときインスタンスがどのバイトを持つかをマニュアルが述べていないからです。
- その大きさより短い `setValue` のパラメータ。末尾を越えて読むことになるからです。
- ほかの長さの `getValue`。ページは 4 バイトを、ソースはデータのバイトを返すからです。
- 途中で 9 桁を超える hash。ソースが述べていません。
- 空白だけの `trimBlanks`。ソースは長さ 0 の部分を取ることになります。
- `asHEX`（clcmp504）。その形をページもソースも述べていません。
- `getAddress`（clintr05）。
- インスタンスを取るところで固有クラスのインスタンスでない引数。
- 固有クラスのほかのメソッド。
- `AS OBJECT` 以外の一意名のオブジェクトビュー。Object COBOL のマニュアルはそれについて何も述べていません。

`INVOKE item AS OBJECT`（HRLHLHPDF922IMG）は、データ項目の中のオブジェクト参照が指すオブジェクトにメソッドを呼び出します。オブジェクト参照への `INVOKE` と同じです。Personal COBOL 1.1 のクラスライブラリは、テンプレートのない "ofReferences" のコレクションの要素にこれを使います（associtn.cbl、dictinry.cbl、collectn.cbl）。テスト：`micro_focus_invoke_as_object`。

##### 2 バイト環境での固有データ

規則 `run.dbcs-environment` によります（上の DBCSCharacterArray を参照）。picx.cbl は "if not isSBCSEnv" のとき別のことをし、DBCSCharacterArray に問い合わせます：

- "...byLengthValue" の比較の値の "StringLengthInBytes"（clpicx0h、clpicx0k、clpicx0l。123、192、268、304 行）。intrnsic.cbl の `equal`、`lessThan` などがこれらを送ります。
- `atPut` の文字の "charLengthInBytes"（clpicx07。451 行）。
- `setValue` の値の "isDBCSStringLengthValue"（859 行）。`withValue` と `withLengthValue` がこれを送り（intrnsic.cbl。picx.cbl の 67 行）、インスタンスの新しい cobolpicx データを作るメソッド（`concat`、`asUppercase`、`asLowercase`、`trimBlanks`、`asSeparateLines`、`equalsIgnoreCasebyLengthValue`。165、353、544、712、755、811、829 行）、数値と CharacterArray の `asPicX`（comp5.cbl の 326 行、compx.cbl の 279 行、chararry.cbl の 816 行）も同じです。
- `asCharacterArray` と `description` は "withLengthValue" で CharacterArray を作り、その "setValue" も同じことを問い合わせます（chararry.cbl の 64、487 行）。

Dictionary はテンプレートのあるキーとデータをテンプレートの "equalbyLengthValue" で比較し（dictinry.cbl の 954 行）、"ofValues" のほかのコレクションはデータをそのまま比較します（collectn.cbl の 269 行。valueset.cbl、dynarray.cbl）。

- `false` では 1 バイトのやり方を実行します。
- `true` ではこれらを DBCSCharacterArray と同じく拒否します。
- `"system"` ではそこで読むバイトがどれも x"80" 未満のときだけ実行します。そのようなバイトはどの文字集合でも 1 バイト文字だからです（cyswit、lhedbc01、gsfeat）。そうでなければ規則の名前を示して拒否します。

インタプリタ、コンパイルしたプログラム、Java で同じ動作です。Java はもともと x"80" 以上のデータを受け付けません。

##### SignedCobolComp5 と dbcspicx

SignedCobolComp5（`SignedCobolComp5 is class "scomp5"`）、"stores a signed COBOL pic x(n) comp-5"（clscm500）、COBOLComp5 のサブクラスで、データは 4 バイトです。テンプレートとして、`INVOKE ... AS` で、インスタンスで使えます：

- 上の COBOLComp5 のメソッドを実行しますが、自分の `lessThanbyLengthValue` と `GreaterThanbyLengthValue` は符号付きで比べます（clscm506、clscm505）。そのため `lessThan`、`greaterThan`、"or equal" の比較、値の SortedCollection の順序も符号付きです。
- `asCOMP5` は SignedCobolComp5 のインスタンスを返します（comp5.cbl）。
- `maximumSize` は 8、そして `isComp5`（clscm504）。

拒否するもの：

- 長さが違い一方が負の数の "equal"。その `equalbyLengthValue` は COBOLComp5 のもので（clscm5zz）、符号なしで比べるからです（comp5.cbl）。
- 負の数の `asCharacterArray`、`description`、`asPicX`。ページは "no leading zeroes" を述べますが符号の表し方を述べていません（clscm501、clscm502）。
- 負の数の `asCompX`（clcmp503）。

dbcspicx（`dbcspicx is class "dbcspicx"`、cldbpi00）は拒否します：その `size` は "the length in characters"（cldbpi0c）で、2 バイト環境によりますが、何がランを 2 バイト環境にするかをどのページも述べていません（clbase14、lhdbcs01、lhedbc01）。

#### Callback と entryCallback

Callback（`Callback is class "callback"`、clcalb00）と entryCallback（`entryCallback is class "entrycll"`、clentr00）を実行します：

- Callback の `new` は受け手、メッセージ名、六つまでのオブジェクト参照を取り、"addresses ... are stored"（clcalb06）。entryCallback の `new` はエントリポイント名とオブジェクト参照を取ります（clentr09）。
- 名前は空白で終わります。`getMessage` がそれを 81 文字で、"includes the space terminator" として返すからです（clentr06）。返すのはプログラムが与えたバイトで、その文字の UTF-8 ではありません。メソッドはその文字で探します（テスト `run_time_names_get_message_gives_the_bytes_of_the_program_clentr06`、Java でも）。
- `invoke` は格納した引数をそのときの値で、自分の引数の前に置いて受け手のメソッドかそのプログラムに渡し、その返す値を返します（clcalb05、clentr08）。`new` に六つ、`invoke` に九つを超える引数を渡すと例外が起きます。

ほかに実行するもの：

- `getReceiver`（clcalb04）、`getParameter`（clentr07）。
- `equal`（受け手と大文字小文字を区別しないメッセージ名、またはエントリポイントで比べます、clcalb02、clentr04）。
- `active`（受け手のメソッドかそのプログラムが実行中か、clentr01）。
- `finalize`（clcalb03、clentr05）。

依存物のメソッドはコレクションと同じく Dependent のものです。

拒否するもの：

- null やクラスライブラリのオブジェクトである受け手と、Base か Behavior だけが答えるメッセージ。COBOL で書かれたメソッドだけを呼ぶからです。
- 30 文字を超える名前。"The maximum message length is 30 characters" で、より長いときどうなるかをページが述べていないからです。x"00" を含む名前も同じです。
- BY VALUE の引数と、`new` の BY CONTENT の引数。
- 四つから九つの引数の entryCallback の `invoke`。そのページは "The maximum number of parameters that can be passed with the invoke call is three" と言いながら九つを挙げているからです。
- 格納した引数の外の `getParameter`。
- entryCallback と Callback の `equal` と、大文字小文字だけが違う名前の `equal`。
- プログラムが実行中の entryCallback の `finalize`。ページは "if it is not on the stack" のとき破棄するとしか述べていません。
- entryCallback の `description`。PIC X(81) で "a description for this instance" を返しますが（clentr03）、それが何かをどのページも述べていません。
- Callback の `prepareToBeSaved`、"Reset the cache. Not valid on a second run"（clcalb07）。どのキャッシュか、2 回目の実行とは何かをどのページも述べていません。

Personal COBOL for Windows 1.1 には entryCallback がなく、その callback.cbl には `prepareToBeSaved` がありません。これらのページは Server Express 2.0 と 4.0 SP2 で同じで（clentr03 と clcalb07 は 5.0 と 5.1 でも同じ）、ここにあるほかのマニュアルにはクラスライブラリのリファレンスがありません。

ThreadedCallback（`ThreadedCallback is class "mcallbck"`、clmclb00）は、メッセージを受けると拒否します。"The ThreadedCallback instance starts a new thread for each "invoke" message you send it"（clmclb02）とあり、スレッドは実行しないからです。

#### ExceptionManager

ExceptionManager（`Exceptionmanager is class "exptnmgr"`、clexpt00）：

- `register` は Callback を、COBOL で書かれたクラスのオブジェクトやクラスオブジェクトの例外ハンドラとして格納します（clexpt06、20.2.3）。
- `cancel` はそれを除いて 1 を、登録がなければ 0 を返します（20.2.4）。型は PIC 99 COMP-5 です（clexpt01）。

`raiseException`（20.2.2、Base のページには載っていません）と Base の `raiseExceptionWithTextCollection`（clbase1n）は、そのオブジェクトに、なければそのクラスに登録されたハンドラを呼びます（20.2.2）。引数はそのオブジェクト、PIC X(4) COMP-5 の例外番号、後者ではさらに null か CharacterArray の OrderedCollection で、これは "is optional" です（clexpt06）。その後 INVOKE はハンドラの返す値を受け取り、プログラムはその次から続きます（20.2.2、8.3）。

- 引数の順はクラスのページに従います。
- チュートリアルは番号を先に（8.3）、フレームワークの章とクラスのページはオブジェクトを先にしています（20.2.5、clexpt06）。

登録されたハンドラがなければ、例外はシステムのハンドラに渡されます：

- `getSystemHandler` はそれを返し（clexpt04）、`setSystemHandler` は別のものを設定して前のものを返します（clexpt09）。
- それまでは ExceptionManager の "DefaultHandler" の Callback で、システムのハンドラが null のときや、呼ばれるはずのハンドラが "active" のときもこれが呼ばれます。Personal COBOL for Windows 1.1 の exptnmgr.cbl のとおりです。
- このハンドラは "displays the error number and message, then terminates the application"（20.2.2）で、その版の base.cbl の "defaultHandler" のとおりに、空白一つの行、オブジェクトの "description" を含む "Exception: 18 not trapped by an instance of the class guard."、メッセージがあれば `errorMessage` のメッセージを含む `Description: "Cannot create instances of NIL" `、そして "Hit enter to terminate program." を表示し、一行読んでから STOP RUN のように実行を終えます。
- 例外 23 には "23 not trapped instance not created" を表示します。

拒否するもの：

- そこでの例外 24（base.cbl が記述しないデータ項目を表示するからです）、`errorMessage` が拒否する番号、クラスオブジェクトの例外と、クラスが独自の "description" を持つオブジェクトの例外。
- Callback でないか entryCallback であるシステムのハンドラ。
- プログラムが独自のシステムのハンドラを設定した後のクラスライブラリの例外。その番号はどのページも示しません。
- オブジェクトのクラスの祖先のクラスにだけ登録されたハンドラ。
- 一つのオブジェクトへの二度目の `register`。
- ハンドラとしての entryCallback。
- クラスライブラリのオブジェクトのハンドラ。クラスライブラリの例外はまだハンドラに渡されません。

例外のメッセージ：

- `errorMessage` はクラスライブラリの例外のメッセージを CharacterArray で返します。10,000 未満の番号では "it looks in the file OOCOBOL.LNG" だからです（clexpt03）。メッセージは Personal COBOL for Windows 1.1（1996）の oocobol.err のセット 1 のとおりで、そのクラスライブラリは Server Express 4.0 SP2 のものより古く、番号は 1 から 92、つまり "approximately ninety exception conditions"（8.1）です。たとえば 18 は "Cannot create instances of NIL" です。10,000 未満のほかの番号では、その版の exptnmgr.cbl と同じく文字のない CharacterArray を返します。
- `querymessagefile` は 0 を返します。"If the file has not been registered, zero is returned"（clexpt05）で、登録されたファイルはないからです。

拒否するもの：

- 10,000 以上の番号の `errorMessage`（これは USERDF.LBR\USER.LNG か登録されたファイルにあります）と、ページが述べない負の番号のもの。
- `registermessagefile` と `registermessagestring`。メッセージファイルをどう読むかも、どのオフセットや番号を返すかもどのページも述べておらず（clexpt07、clexpt08）、Personal COBOL for Windows 1.1 のクラスライブラリにもないためです。
- MessageFileHandler（`MessageFileHandler is class "msgfh"`、clmsgf00）の十のメソッドすべて：`getMessage` は National Language のファイル（clmsgf04）、つまり mfmsg が .err のファイルから作る .lng のファイル（opfwex）を読みますが、その形式はどのページも述べていません。それがなければ MessageFileHandler は名前を持つだけで、`getLanguageLibrary` と `getLanguageFilename` はどのページもクラスを述べていないオブジェクトでそれを返します（clmsgf03、clmsgf05）。Personal COBOL for Windows 1.1 のクラスライブラリにはこのクラスはありません。

#### クラスライブラリのほかのクラス

クラスライブラリのほかのクラスは拒否します。プログラムが `CLASS-CONTROL` で `"<file>"` として指定したそのクラスにメッセージを送ると、その名前のクラスがないので実行が終わります。

### コマンドラインと環境

`--dialect GC` と `MF` では、`cobaltite run PROG.cbl -- one "two 2"` のように `--` の後に来るもの、およびコンピュータの環境変数がプログラムに渡されます。`--input` を付けると、どちらも[記述の中](input.md)にあります。

| | GnuCOBOL | Micro Focus |
| --- | --- | --- |
| `ACCEPT ... FROM ARGUMENT-NUMBER`、`ARGUMENT-VALUE`、`COMMAND-LINE`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `DISPLAY ... UPON ARGUMENT-NUMBER`、`COMMAND-LINE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `ACCEPT ... FROM ENVIRONMENT "X"` | ✔ | ✔ `ACCEPT` の書き方 6（Enterprise Developer 4.0 から 11.0 の HRLHLHPDF801）。名前はリテラルでなく英数字データ項目に入れ、受け取り側も英数字項目とする。`DISPLAY ... UPON ENVIRONMENT-NAME` と `ENVIRONMENT-VALUE` で設定した値が優先される。環境変数が存在しないときは `ON EXCEPTION` を実行し、受け取り側の値は不定となる（Visual COBOL と Enterprise Developer 4.0 から 11.0。3.0、Net Express、Server Express、Object COBOL にはこの書き方がない）。ここでは受け取り側を変えず、それを読む `ON EXCEPTION` の文は拒否する。その後、何かを入れる前に使うとプログラムは終了する。規則は `READ` が未定義のまま残すバイトと同じ（`cobaltite run` とコンパイルしたプログラム。Java はこの文を実行しない） |
| `SET ENVIRONMENT` | ✔ | ✘ マニュアルにない |
| 変数に設定する値の末尾の空白 | 切り取られる | 値の一部になる |
| 引数が存在しない番号の `DISPLAY ... UPON ARGUMENT-NUMBER` | 例外 | マニュアルでは未定義なので、プログラムはエラーで終了する |

GnuCOBOL についてはこれが cobc 3.2 の動作です。Micro Focus についてはそのマニュアルによるものですが、マニュアルは次の三点を示していないので、GnuCOBOL と同じように扱います：`COMMAND-LINE` はプログラム名を除いた引数を、間に空白を一つ入れて持つこと；それ以上引数がなければ項目はそのまま残ること；そのような変数がなければ空白を受け取ること。プログラム名（引数 0）はサポートしていません。プログラムが設定したものはそのプログラム自身にだけ有効で、そのファイルを見つけるためにも使われます。

### ソース中のオプション

ソースの中にあるコンパイラのオプションは、それが対象とするプログラムに適用されます。`check`、`layout`、`java` でも同様です：IBM では `CBL` と `PROCESS`、Micro Focus では `$SET`、GnuCOBOL ではこれらと `>>SET` に対して cobc 3.2 が行うことです。これらは `--dialect`、`--rules`、プロジェクトのオプションの後に適用されるので、ソースの指定が優先されます。`CBL` または `PROCESS` のカードは IBM がそれを置く場所でだけ受け付けます："before the IDENTIFICATION DIVISION header of an outermost program"、"before any comment lines or other compiler-directing statements"、カードは続けて（Enterprise COBOL 6.4 Language Reference 第 113 章 PROCESS(CBL) statement、686 ページ）。つまりソースの先頭か `END PROGRAM` の後で、間にあってよいのは空行だけです。それ以外の場所ではこれらの語は名前で、プログラムの `PROCESS SECTION.` がそうです。そのようなカードのない Micro Focus のプログラムでも同じです（テスト `where_cards_are`）。

CICS トランスレータのオプションは [cics.md](cics.md#トランスレータ-オプション) にあります：IBM の `CBL XOPTS(...)` と `CBL CICS('...')`、Enterprise Developer の `CICSECM(...)` です。後者はソースの外からだけ受け付けます（HRCDRHCDIR9K）。

- `LINKAGE` と `NOLINKAGE`、`LINKAGE=YES` と `LINKAGE=NO`（HRCORHCPRE04）はそのとおりに実行します。
- `DLI` と `EXECDLI`（GUID-32A6B455）は受け付けます。
- `OPT` と `NOOPT` は効果なしで受け付けます（CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1、1991、15 ページ）。
- `NOLINKAGE` では、パラメータを持つプログラムは CICS が入るときに拒否します。`CALL` は引数をそのまま渡します。プログラムが自分のレコードを通して EIB のどこを読むかは、EIB の中の位置で判定します（CICS TS 5.3 Application Programming Reference SC34-7402-00、38-39 ページ）。
- `NOLENGTH` を実行します：`LENGTH` を省き、データ域を持つコマンドは拒否します（CICS TS 5.3 Application Programming Guide SC34-7401-00、91 ページ；Application Programming Reference SC34-7402-00、10 ページ）。
- `FUNCTION=NOOP` のとき、Enterprise Developer がサポートしないコマンドは何もしません。`FUNCTION=ABEND` のときは `FUNC` で異常終了します（HRCORHCPRE02、HCOMCMDEVES009）。`OPTION` は効果なしで受け付けます（HRCORHCPRE05）：サポートされるコマンドのオプションで対象となるものを挙げたページはありません。Micro Focus では、Enterprise Developer のページにない API リファレンスのオプション（`DEQ` の `UOW`、`BYTEOFFSET`、`EXECUTABLE`、`READNEXT`、`READPREV`、`REWRITE` の `NOSUSPEND`）を拒否します。有効でない（COBEC1210E）のかサポートされない（COBEC1213E）のかを示すページがないためです。
- `SYSEIB`、`EXCI`、`CPSM` は、それぞれのページを挙げて拒否します（`EXCI=YES` は HRCORHCPRE07）。
- テスト：`crates/cobaltite-rules/tests/cics_translator.rs`、`crates/cobaltite-interp/tests/cics_options.rs`、`crates/cobaltite-semantics/tests/calls.rs`。

Micro Focus では、指令はソースの外からも来ます。順序はそのマニュアル（Visual COBOL 8.0 の GUID-BC811861）のとおりです。これらは Micro Focus の方言のときだけで、ほかの方言では拒否されます。プロジェクトでは、現在のフォルダはプロジェクトのフォルダです。形式をどう設定するかは下に述べます。

1. `cobol.dir`（現在のフォルダ、なければ `COBDIR` の `etc` にあるもの。`NOCOBOLDIR` のときは読みません）。
2. UNIX のみ（規則の `platform` による）、`$COBDIR/etc/cobopt` と `COBOPT` の `-C` オプション。`cobol.dir` と次のものの間に効きます。`platform` がなければ、どちらかがあるとエラーになります。
3. `--directives` で与えたもの（例：`--directives 'IBMCOMP USE"proj"'`）または `cobaltite.toml` の `[source]` の `directives`（例：`directives = ["IBMCOMP", 'USE"proj"']`）。
4. `$SET`。

**Micro Focus のソースの形式。** `SOURCEFORMAT` と `DIALECT` は、ソースの外でも `$SET` でも、ソースを読む形式を決めます。

- 順序：まず `--format` または `cobaltite.toml` の `format`、次に上の順序で各指令、最後に `$SET` です。
- `SOURCEFORMAT` はどこでも与えられます（HRCDRHCDIR63）。
- `DIALECT` は ACU、RM、SAA1、SAA2 以外はすべて FIXED にします（HRCDRHCDIR2P。RM は GUID-FFB75D4D。HRCDRHCDIR63 は ENTCOBOL を挙げています）。同じ行では `SOURCEFORMAT` と書かれた順に効きます。
- `$SET DIALECT` は COBOL のコードの第 1 行目の前でだけ許され、それより後では、設定を何も変えない場合でも拒否します：
  - そのページには「$SET：初期」とあります（HRCDRHCDIR2P）；
  - 「Initial」は、COBOL のコードの第 1 行目の前の `$SET` 文でのみ使用可能という意味です（Object COBOL 4.1 と Server Express 2.0 の cyadir）。
- コマンドラインでは、`--format` にこれらの指令と違う形式を指定することはできません。
- TERMINAL はここでは読めません。ソースを別の形式で読むのではなく、拒否します（`$SET` でも同じです）。

テスト：`source_format_from_outside_the_source`、`source_formats_which_are_not_read`、`micro_focus_dialects`。

指令ファイルと `cob` のオプション：

- `DIRECTIVES`、`DIR`、`USE` は、それがある所で指令ファイルを読みます：1 行に 1 つ以上の指令を書き、行頭の `&` は注釈です。ファイルは現在のフォルダ、なければ `COBDIR` で探し、名前に拡張子がなければ先に `.dir` を試します（HHBUCHCOMP09、0A）。
- IDE のプロジェクトの `DIALECT` は読みません。
- `cob` のオプションのうち、これらのファイルにある `-C` だけを読み、その文は `$SET` の後と同じです（Visual COBOL 11.0 の HRCDRHCDIR13）：単一引用符、二重引用符、または引用符なしで書けます（Visual COBOL 11.0 の HRCDRHCDIR13、4C、50、BT、8.0 の GUID-5A026D58、Server Express 2.0 の cyadir と prprep）。
- `-CNOMF` のように文と続けた `-C` はどのマニュアルにもなく、読みません。そこにあるほかのオプションが何を設定するかは述べられていません（Visual COBOL と Enterprise Developer 3.0 の BKCYCYAENV、Net Express 3.0 の fhname にもありません）。
- これらのファイルはソースのエンコーディング（`--encoding`、たとえば Shift_JIS や EUC-JP）で読みます。その文字でないバイトはエラーです。単一引用符で囲んだファイル名（`USE'name'`）は拒否します。調べたページは二重引用符かかっこしか認めていないためです（HRCDRHCDIR0X）。単一引用符で囲んだほかのパラメータ（`OOCTRL'-W'` など）も拒否し、`cob` の `-C` のテキストの中でも同じです。`cob` の `-C name=value` は `name(value)` として読みます（cycomp 6.5.1、[evidence.md](evidence.md#mf-directive-quotes)）。選んだレベルのマニュアルにない `cobol.dir` の指令は、Enterprise Developer 2.1 ～ 2.3 と Server Express 4.0 SP2 では注意 `PRT002` を出して飛ばします。これらのコンパイラはそれを飛ばしてコンパイルを続けるからです。ほかのレベルでは拒否します（HHBUCHCOMP09、[evidence.md](evidence.md#mf-directive-files)）。

Micro Focus の指令の書き方（Visual COBOL 11.0 の HRCDRHCDIR0X と HHBUCHCOMP08）：

- パラメータは引用符か括弧に入れ、どちらも同じです。括弧の中には空白を入れられません。
- 指令名の前に `/` を付けられ（例：`/NOTRUNC`）、ほかの方言ではこれは解されません。
- 固定形式と可変形式では `$SET` の `$` は 7 桁目、自由形式では 1 桁目です（それ以外は拒否。[input.md](input.md#micro-focus-の指令) を参照）。`$SET` の行はピリオドで終われません。
- `CONSTANT name` は括弧に入れた 0 か正の整数、または引用符に入れた文字を取ります。
- `DEFINE name` は括弧に入れた符号付きでもよい整数、`TRUE` か `FALSE`、または引用符に入れた文字を取り（GUID-57C303C9）、その値を `>>DEFINE name AS PARAMETER` に与えます。値は `$SET` からでも、ソースの外の指令からでも来ます。このとき `TRUE` と `FALSE` は `B'1'` と `B'0'` です。
- `CONSTANT` や `DEFINE` 自身の括弧に名前を書いたもの、名前がないもの、値が括弧にも引用符にも入っていないものは拒否します。
- ページに挙がっていても、ここにそれを行う規則がない値は、理由を付けて拒否します：`SEQUENTIAL"ADVANCING"` と `"ANSI"`（HRCDRHCDIR5X はそのようなファイルの名前しか述べていません）。

Visual COBOL 11.0 で構文図のある 369 の指令（同義語を含めて 376 の名前、430 ページ中 371 ページ、HRCDRHCDIR01）を 1 つずつ、名前、`NO` の形、パラメータの値でここのオプションと照らし合わせました。そのうち 103 には当時（2026-12-17）規則がなく、既定の形が効果なしで受け入れられる場合を除き、未知の指令として拒否していました：62 は .NET と JVM のコード用（`IL…`、`JVM…`、`JAVA-…`、`DOTNET`、`MANAGED-FNC-PARAM-BY`）で、Cobaltite はそのようなコードを生成しません。残りは 41 で、まだ規則のないものは todo.md に挙げています。

**すべての指令を 1 つずつ実測（2026-12-19）。** Visual COBOL 11.0 日本語マニュアルにページがある 277 個の指令のうち、180 個は受け付け、32 個は一部を拒否、65 個は全体を拒否します（`ARITHMETIC"OSVS"` は 2026-12-22 から受け付けます。`LIBRARIAN` と `PANVALET` も同様で、`HOSTARITHMETIC`、`NATIVE-FLOATING-POINT`、`SSRANGE"3"`（下記の再監査を参照）も同様です。`NCHAR` と `JAPANESE` もレベル 1 以外は同様です。`PARAMCOUNTCHECK` と `PRESERVECASE` はその時から全体を受け付けます。「未定義の場合は起きたときに拒否」を参照。`KEYCHECK` と `STICKY-LINKAGE` も同様です。「実行時の指令、第 2 弾」を参照。`RWHARDPAGE` も同様です。「報告書のページと Initial の指令」を参照。`DIRECTIVES-IN-COMMENTS` も同様です。「注記行の指令」を参照。`DBSPACE"MIXED"` も同様です。「Micro Focus の国別項目と DBCS 項目」を参照）。拒否される形式にはすべて理由が付きます。理由なしで拒否されるのは、ページが許さない形式だけです（下記参照）。

テストの方法：

- 各指令を小さなプログラムに対して `cobaltite check --dialect MF --directives "…"` で与え、`$SET` でも与えました。どちらも結果は同じでした。
- テストした形式は、値なしの形式、`NO` 形式、典型的な値 1 つ、およびページのパラメーターに挙げられたすべての値で、合計 800 個です。
- `crates/cobaltite-rules/tests/mf_directives.rs` には指令ごとに 1 行あり、ページ ID、結論、拒否される形式、受け付ける形式を記しています。

全体を拒否（`NO` 形式以外のすべて）：

- 33 個は .NET と JVM のコード用で、Cobaltite はこれを生成しません：`DOTNET`、`ILSTATIC` とほか 31 個の `IL…` 指令。
- ほかの 32 個。理由はこの節または `options.rs` のテストにあります：

| 指令 | ページ | 指令 | ページ |
|---|---|---|---|
| `ACTUAL-PARAMS` | HRCDRHCDIR11 | `ISO2002` | HRCDRHCDIR3V |
| `AMODE` | HRCDRHCDIR9E | `IXNLSKEY` | HRCDRHCDIR3W |
| `ASSIGN-PRINTER` | HRCDRHCDIR1E | `IXNUMKEY` | HRCDRHCDIR3X |
| `BS2000` | HRCDRHCDIR1K | `LNKALIGN` | HRCDRHCDIR48 |
| `CALL-RECOVERY` | HRCDRHCDIR1M | `NLS` | HRCDRHCDIR4L |
| `CMPR2` | HRCDRHCDIR8K | `ODOOSVS` | HRCDRHCDIR8Z |
| `COBFSTATCONV` | HRCDRHCDIR1W | `OLDCOPY` | HRCDRHCDIR90 |
| `DATA-CONTEXT` | HRCDRHCDIR2D | `OLDREADINTO` | HRCDRHCDIR4R |
| `DB2` | HRCDRHCDIR7Z | `OUTDD` | HRCDRHCDIR4Z |
| `DEFAULTCALLS` | HRCDRHCDIR2M | `PCOMP` | HRCDRHCDIRC1 |
| `DG` | HRCDRHCDIR2O | `PROTECT-LINKAGE` | HRCDRHCDIR5A |
| `FASTCALL` | HRCDRHCDIR30 | `SIGN-FIXUP` | HRCDRHCDIR98 |
| `FCDREG` | HRCDRHCDIR34 | `USE` | HRCDRHCDIR74 |
| `HOSTFD` | HRCDRHCDIR8S | `WB` | HRCDRHCDIR78 |
| `INDD` | HRCDRHCDIR3O | `WB2` | HRCDRHCDIR79 |
| `INITCALL` | HRCDRHCDIR3Q | `WB3` | HRCDRHCDIR7A |

一部を拒否（一部の値、またはデフォルトでオンの指令の `NO` 形式）：

| 指令 | ページ | 拒否する形式 |
|---|---|---|
| `ALPHASTART` | HRCDRHCDIR15 | 値なし |
| `ANS85` | HRCDRHCDIR18 | `NOANS85`、`ANS85"SYNTAX"` |
| `CALLFH` | HRCDRHCDIR1N | `"ACUFH"`、`"FHREDIR"`、ユーザー独自のハンドラー |
| `CALLSORT` | HRCDRHCDIR1P | 値なし |
| `CHECKDIV` | HRCDRHCDIR1U | `"ILZERO"` |
| `COMP` | HRCDRHCDIR1Z | `"UNPACKED"` |
| `CURRENT-DATE` | HRCDRHCDIR2C | 値なし、`"DDMMYY"` |
| `DATACOMPRESS` | HRCDRHCDIR2E | `"1"`、`"3"` |
| `DBCS` | HRCDRHCDIR2I | 値なし |
| `DE-EDIT` | HRCDRHCDIR2K | 値なし、`"1"`、`"3"` |
| `FDCLEAR` | HRCDRHCDIR35 | `"2"`、`"3"` |
| `FILETYPE` | HRCDRHCDIR37 | `"1"`、`"3"` ～ `"6"`、`"8"` ～ `"21"` |
| `IDXFORMAT` | HRCDRHCDIR3N | 値なし、`"1"`、`"3"` ～ `"6"`、`"8"` ～ `"21"` |
| `JAPANESE` | HRCDRHCDIR8V | `"1"` |
| `KEYCOMPRESS` | HRCDRHCDIR40 | `"1"`、`"2"`、`"4"` |
| `LINKALIAS` | HRCDRHCDIR0Z | 値なし、`"PARAMDISJOINT"`、`"NONE"` |
| `LITVAL-SIZE` | HRCDRHCDIR47 | `"4"` を超える値。アドレスが 8 バイトのときはどの値も |
| `LOCKTYPE` | HRCDRHCDIR4A | 値なし、`"1"` |
| `NCHAR` | HRCDRHCDIR4J | `"1"` |
| `OOCTRL` | HRCDRHCDIR4U | `-F` |
| `PERFORM-TYPE` | HRCDRHCDIR53 | `"MVS"` |
| `PROTOTYPE` | HRCDRHCDIR7K | `"STRICT"`、`"NORMAL"`、`"REQUIRED"` |
| `RM` | HRCDRHCDIR5R | `"BEEP"` |
| `SEQUENTIAL` | HRCDRHCDIR5X | `"ANSI"` |
| `SWITCH-TYPE` | HRCDRHCDIR6V | `"3"` |
| `SYMBSTART` | HRCDRHCDIR6W | 値なし、`"0"` と `"1"` 以外の数 |
| `SOURCEFORMAT` | HRCDRHCDIR63 | 値なし、`"TERMINAL"` |
| `XOPEN` | HRCDRHCDIR7E | `"1"`（ページにないレベル） |
| ほか 4 個 | | `NO` 形式のみ、次のリストを参照 |

デフォルトでオンの指令の `NO` 形式と値なしの `COMP` は、ページに従って 1 つずつ判定しました（2026-12-19）：

- 受け付けて実装：
  - `NOALTER`（HRCDRHCDIR16）：`ALTER` を拒否します。ページはプログラムにそれがないとしか書いていないためです。
  - `NOBWZSTAR`（1L）：PICTURE に `*` があるとき、`BLANK WHEN ZERO` は効きません。
  - `NOIOCONV`（3U）：`READ INTO` と `WRITE FROM` は集団項目として転記します。
  - `NOQUAL` と `NOQUALPROC`（5B、5C）：修飾された名前、または修飾された手続き名を拒否します。ページはソースにそれがないとしか書いていないためです。
  - `NOTERMPAGE`（6Y）：報告書の最後のページを埋めません（下の TERMPAGE を参照）。
  - `NOREWRITE-LS`（5Q）：行順ファイルの `OPEN I-O` を拒否します。ページが `$SET` での指定を認めないため、ソースの外からだけ受け付けます。
  - `NOCOBOLDIR`（1Y）：`cobol.dir` を読みません。同じ理由で、ソースの外からだけ受け付けます。
  - `NOCHECKDIV`（1U）、`NOPARAMCOUNTCHECK`（51）、`NOPRESERVECASE`（C9）は 2026-12-22 から：下記の「未定義の場合は起きたときに拒否」を参照。
  - `NOKEYCHECK`（3Z）と値なしの `COMP`（1Z）は 2026-12-22 から：下記の「実行時の指令、第 2 弾」を参照。
- 受け付けるが効果なし（求める動作がここでの動作と同じため）：
  - `NOCANCELLBR`（1Q）：`COPYLBR` のときだけ効きますが、ここでは `.lbr` ライブラリを読みません。
  - `NODETECT-LOCK`（2N）：ここでは他のプログラムのレコードロックは見えません。
- ソースを読むときにページどおり行うもの：
  - デフォルトの `CONVSPACE`（26）は `NODBSPACE` のとき：ソースの 2 バイト空白をそれぞれ 1 バイト空白 2 つにします。リテラルの中でもほかの場所でも同じです。UTF-8 のソースでは、空白の個数が効く場所で拒否します。
    - 2 つにするのは、`NODBSPACE` では 2 バイト空白が「two ASCII space characters (x"2020")」だったからです（2J）。これで行のバイト数と桁は変わりません。
    - UTF-8 では拒否します（2026-12-22 から、T0218）：U+3000 は UTF-8 で 3 バイトあり、したがって 3 桁で、いくつの 1 バイト空白になるかを述べたページはありません（[evidence.md](evidence.md#convspace-utf8)）。そのまま残し、個数が効く場所ではプログラムを実行しません：一連番号領域か標識領域の中、リテラルの中、行のほかのテキストの前（プログラムテキストに入り込む 73、74 桁目のテキストも）です。注釈行、`*>` の後のテキスト、識別領域、後ろが空白だけの場合は拒否しません。`NOCONVSPACE` か `DBSPACE` なら常にそのままです。
    - `DBSPACE`（`MF"7"` より上の既定）では、ページのとおり何もしません（「only has an effect when the DBSPACE Compiler directive is off」）。
    - `$SET DBSPACE` と `NODBSPACE` はその行から効きます。`DBCS"2"`、`SAA`、`VSC2"2"` と `"3"`、`COBOL370`、7 より上の `MF` は `DBSPACE` を設定します（2I、2J）。
    - ページはどのバージョンも同じです：Visual COBOL 8.0 と 11.0 の HRCDRHCDIR26、Object COBOL 4.1、Server Express 2.0、4.0 SP2 の cyadir（テスト `double_byte_spaces_of_the_source`）。
  - `NOCONVSPACE`（26）：2 バイト空白はそのままです。
- 拒否（ページにある理由付き）：
  - `NOCANCEL`（CF）：ページは何をするかを述べていますが、Micro Focus の内部使用のために予約され、Micro Focus が提供するソース コードに現れるとも述べています。
  - `NOCSI`、`NOFASTSORT`、`NOFCD3`（2A、32、8P）：COBOL システム用に予約されています。

**報告書の最後のページ（TERMPAGE、HRCDRHCDIR6Y）。** デフォルトの `TERMPAGE` のとおり、`TERMINATE` は最後のページを `PAGE LIMIT` まで空行で埋めるようになりました。

- 以前は最後のページを埋めておらず、デフォルトとしては誤りでした。
- `NOTERMPAGE` では埋めません。
- `crates/cobaltite-interp/tests/reports.rs`（`last_page_of_micro_focus`）で両方をテストしています。

ページが許さない 50 個の形式も理由なしで拒否されますが、これは正しい動作です。例：必要な値のない指令（`ARITHMETIC`、`DIALECT` など）、ページにない値（`MFSYNC"1"`、`FDCLEAR"0"` など）。`ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE`、`REMOVE` は語がないとコマンドがエラーで終わります。

このテストで変えたこと：

- デフォルトの `CALLFH"EXTFH"` は拒否されていましたが、値なしの `CALLFH` と同じく受け付けるようになりました。
- デフォルトの `NOILSTATIC` と `NODOTNET` は拒否されていましたが、受け付けるようになりました。`ILSTATIC` と `DOTNET` は、ほかの `IL…` 指令と同じく .NET と JVM のコード用として拒否します。
- 次の形式に理由が付くようになりました：`CALLFH` のほかの値、`AMODE"24"`、`"31"`、`"64"`、`COMP"UNPACKED"`（`COMP"PACKED"` は 2026-12-22 から受け付けます。下記を参照）。

**拒否の再監査（2026-12-22）。** Micro Focus の指令の拒否を、もう一度そのページと照合しました。古くなっていたり広すぎたりした拒否は受け付けるようになり、理由にはページを記しています。

- 受け付けるもの：
  - `INITIAL"1"`（GUID-757FB533）、既定値：`IS INITIAL` のプログラムは入るたびに `DEFAULTBYTE` で埋められ、次に `VALUE` を得ます。ここではそのとおりにしています。`INIT-BY-TYPE` と一緒なら順序によらず拒否します。ページが両者の併用をエラーとしているからです。`INITIAL"2"` は拒否のままです。
  - `SSRANGE"3"`（HRCDRHCDIR6Q）：IBM の `SSRANGE(ZLEN)` と同じく、プログラムの実行時に部分参照の長さが 0 になってもかまいません。長さがリテラルの 0 ならやはりエラーです。Java は IBM のときと同じくそれを実行します。下記の `SSRANGE(ZLEN)` を参照。
  - `COMP"DISPLAY"`（HRCDRHCDIR1Z）：`COMP` の項目は `DISPLAY` になります。`COMP"BINARY"` で 2 進の項目に戻ります。
  - `LITVAL-SIZE"1"` から `"4"`（HRCDRHCDIR47）：`SIZE` のない `BY VALUE` の数字リテラルをそのバイト数で渡します。アドレスが 8 バイトのときは拒否します。そのときリテラルは 8 バイトのシステム領域を満たし（HRLHLHPDF804）、どちらが効くかをどちらのページも述べていないからです。
  - レベル 12 以下の `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT`、`XNIM`（Object COBOL 4.1 の cyadir）：`COBOLDIR` と同じくコマンド行と指令ファイルから受け付けます。ツール用で、項目が禁じているのは `$SET` だけだからです。`CICS-CPY`、`CICSOPT`、`CICSOPTIMIZE` は CICS の BLL セルの扱いを変えるので拒否のままです。
- より狭い理由で拒否するもの：
  - `PICTURE` の記号を指す `CURRENCY-SIGN`（HRCDRHCDIR2B）。ページが認めていません：数字、大文字・小文字の `A B C D E G L N P R S V X Z`、`+ - , . * / ; ( ) " =`。`CURRENCY SIGN` 句の規則によります（Visual COBOL 11.0 の UzGKIpm87v9hkZzljl_NVA。方言によってはそこで認められる `C`、`L`、`R` も拒否します）。記号でない小文字（`"97"` から `"122"`）も拒否します。同じページに「小文字の英字は不可」の方言があり、小文字の記号を大文字として扱うためです。128 以上のコードは ANSI コード ページが分からないので拒否します。`"92"`、すなわちバックスラッシュ（Shift-JIS の円記号）は受け付けます。
  - COBOL コードの最初の行より後の `DBCHECK` と `NODBCHECK`（HRCDRHCDIR2H、「Initial」）。
- ページを記すようになった理由：`BS2000`（Server Express 4.0 SP2 と Net Express 5.0 の lhdsni01 が動作の変わる構文を挙げ、残りは Siemens のマニュアルに譲る）、`SWITCH-TYPE"3"`（6V）、`CHECKDIV"ILZERO"`（Visual COBOL 12.0 の Z6vC1BSsRIsd7rmAXRBZ4A：JVM COBOL だけ）、`DEFAULTBYTE"255"`（2L）、`FDCLEAR"2"` と `"3"`（35）、`NOCANCEL`（CF）、`TRUNCCALLNAME`（99）、`TRUNCCOPY`（9A）、`COPYEXT`（27）の範囲外の値。
- `CHECKDIV"ANSI"` のゼロ除算は受け取り側をそのままにしていましたが、2026-12-22 から起きたときに拒否します：次の段落を参照。
- テスト：options.rs の `micro_focus_directives_of_the_audits_t0204`、mf_directives.rs の各行、`micro_focus_parts_of_length_0_hrcdrhcdir6q`（interp の options.rs）、`literal_value_size_hrcdrhcdir47` と `comp_display_hrcdrhcdir1z`（interp の micro_focus.rs）。調べた記録：[evidence.md](evidence.md#mf-directive-audit-2026-12-22)。

**未定義の場合は起きたときに拒否（2026-12-22）。** 次の指令は受け付けるようになりました。ページが未定義とする場合は、指令を最初から拒否するのではなく、プログラムがその場合に達したとき（または実行の開始前）に拒否します。

- `CHECKDIV`、`CHECKDIV"ANSI"`（既定値）、`"ISO2002"`、`NOCHECKDIV`（Visual COBOL 12.0 の Z6vC1BSsRIsd7rmAXRBZ4A、HRCDRHCDIR1U）：
  - `ON SIZE ERROR` のないゼロ除算は「未定義の結果で続行」し、`NOCHECKDIV` では「動作は未定義」です；
  - そのため起きたときに拒否し、それまでの処理はそのまま行います。`run`、コンパイルしたプログラム、Java のどれも同じテキストで拒否します（規則 `run.division-by-zero = "undefined"`、今は `MF-run.toml` の既定値）；
  - `ON SIZE ERROR` のないほかのサイズ エラーは、これまでどおり受け取り側をそのままにします。`ON SIZE ERROR` があれば何も変わりません。指令はそこでは「効果がない」ためです；
  - `CHECKDIV"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"`、`"VSC2"` はエラーで実行を終え、`"ACOS"` は被除数を与えます。これまでと同じです。
- `COMP"PACKED"`（HRCDRHCDIR1Z）：符号付きの `COMP` 項目は符号のニブル付きのパック 10 進数で、`COMP-3` と同じです。`COMP"BINARY"` で 2 進数に戻ります。符号なしの `COMP` 項目と集団の `USAGE COMP` は拒否します。符号なしのパック項目には符号のニブルがなく、Micro Focus では拒否する `COMP-6` の形になるためです。
- `SYMBSTART"0"`（HRCDRHCDIR6W）：`SYMBOLIC CHARACTERS` の番号を 0 から数えます。ページの例のとおりです（`bee is 67` は `C`）。既定の `"1"` では 1 から数えます。ほかの数は、ページがこの 2 つしか述べないので拒否のままです。
- `NOPARAMCOUNTCHECK`（HRCDRHCDIR51）：プログラムは `USING` のすべてのパラメーターを受け取る必要があります。既定値は `PARAMCOUNTCHECK` で、`NOPARAMCOUNTCHECK` を設定する `DIALECT` はありません（`DIALECT"RM"` は `PARAMCOUNTCHECK` を設定します）。
  - `run` は、引数の少ない `CALL` を起きたときに拒否します。ページはそのとき `PARAMCOUNTCHECK` を求めているためです。
  - `LINKAGE SECTION` のある主プログラムも `PARAMCOUNTCHECK` を必要とします。`run` は、`USING` のパラメーターが記憶域を得られない場合に限り、実行の開始前に拒否します。`COMMAND-LINE-LINKAGE` や記述の `parm` と `parameters` が与えるパラメーター、`USING` のない `LINKAGE SECTION`、実行が EIB と COMMAREA を与える CICS のプログラムはそのまま実行します。
  - Java とコンパイルしたプログラムは引数の数を調べないので、`NOPARAMCOUNTCHECK` でパラメーターのあるプログラムは変換時に拒否します（コンパイルしたプログラムでは CICS のプログラムも）。
- `NOPRESERVECASE`（HRCDRHCDIRC9；ED 2.1 HRLHLHPDFC0G）：`XML GENERATE` が書くデータ名は「COBOL が通常行うように」大文字になります。`NAME OF` が与える名前は書いたとおりです。`$SET` ではどこにでも書けますが、ここではプログラムの間だけです。
  - これがあると `JSON GENERATE` は拒否します。ページは `XML GENERATE` しか挙げていないためです。
  - これがあると `PROPERTY` は拒否します。ページはそのときプロパティの外部名を大文字にしますが、ここではそうしないためです。
- プログラムの中の `LITVAL-SIZE`（「$SET：任意」、HRCDRHCDIR47）は、そのページを理由に拒否します。ここではプログラムの設定はその前の設定だからです。プログラムの間では受け付けます。
- `DBSPACE"MIXED"`（2J）は T0228 から受け付けます。「Micro Focus の国別項目と DBCS 項目」を参照。`RWHARDPAGE` は T0217 から受け付けます。「報告書のページと Initial の指令」を参照。`DIRECTIVES-IN-COMMENTS` は T0226 から受け付けます。「注記行の指令」を参照。`SPZERO`（64）は T0232 から受け付けます。「SPZERO」を参照。
- テスト：options.rs の `micro_focus_run_time_refusals_t0205` と mf_directives.rs の各行。interp の micro_focus.rs の `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a`、`comp_packed_hrcdrhcdir1z`、`symbolic_characters_from_zero_hrcdrhcdir6w`、`parameter_count_check_hrcdrhcdir51`、`names_upper_case_without_preservecase_hrcdrhcdirc9` と、micro_focus_probes.rs の PROBE14。cobaltite-java の micro_focus.rs の `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a` と `parameter_count_check_off_hrcdrhcdir51`。cobaltite-cli の compile.rs の `parameter_count_check_off_is_not_supported` とプログラム `division-undefined-mf.cbl`。

**実行時の指令、第 2 弾（T0216、2026-12-22）。** 監査で残っていた指令をさらに 4 つ受け付けます。ページが定めていない場合は、プログラムがそこに達したときに拒否します。

- 値なしの `COMP`（HRCDRHCDIR1Z）：2 進の `COMP` 項目のコードは「数値オーバーフローの場合に ANSI 規格ではない方法で動作」し、その方法をページは述べていません。
  - `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`（`ON SIZE ERROR` の有無を問わない）または `MOVE` が、2 進の項目（`COMP`、`COMP-4`、`BINARY`）に収まらない数を格納するときに拒否します。`ACCEPT`（`FROM DATE` など、環境）と `INITIALIZE ... REPLACING` も同じです。2 進の項目への `UNSTRING` と 1 行の `ACCEPT` は、Micro Focus ではもともと拒否します（項目は「USAGE DISPLAY でなければならない」）。収まる数は指令なしと同じに格納します。
  - 算術以外の格納と `COMP-4`、`BINARY` も対象とする理由、「COMP 項目を COMP-X として扱う」が結果を定めない理由：[evidence.md](evidence.md) の T0216。
  - `COMP"DISPLAY"` か `"PACKED"` と一緒では効きません（「COMP は無効」）。デフォルトは `NOCOMP` で、`$SET` は最初のプログラムの前だけです（「最初の行」）。
  - Java とコンパイルしたプログラムはこれを検査しないので、これを指定したプログラムを拒否します。
- `NOKEYCHECK`（HRCDRHCDIR3Z）：ファイル ハンドラーは `OPEN` で索引ファイルのキーを検査せず、一致しないキーを明示的に参照する入出力だけが 3/9 になります。
  - ここではファイルのキーはプログラムのキーです。一致しないキーは、`OPEN` がファイルを読むときに、キーに合わないレコード（`DUPLICATES` のないキーで同じ値が 2 回）としてだけ現れます。デフォルトの `KEYCHECK` はそこで 39 を返します。
  - `NOKEYCHECK` ではその `OPEN` を、また `SORT` や `MERGE` が `USING` のファイルに行うオープンも、`run` でもコンパイルしたプログラムでも拒否します。キーを参照しない入出力がそのようなファイルに何をするかを、ページが述べていないからです。キーが一致するファイルとほかの 39 は `KEYCHECK` と同じです。
  - `NOKEYCHECK` では、プログラムはファイルの代替キーの一部だけを指定できます（Server Express 4.0 SP2 の mgfile）。ファイルが残りのキーのためにレコードの順序を持っていて、それらのキーなしでは読めない場合は、その `OPEN` も拒否します。そうでなければオープンします。
  - Java はこれを指定した索引ファイルを拒否します。`$SET` はどこでもよく、ここではプログラムの間です。
- `SWITCH-TYPE"2"`（HRCDRHCDIR6V）：ISO 2002 のスイッチで、実行単位のすべてのプログラムが共有します。
  - A が設定したものは A が B を呼び出すと B に見え、B が設定したものは B が戻ると A に見えます。A が終了したときに活動中だったプログラムには A の設定が見えます。
  - 「A が終了してから B が呼び出されると、A で変更された内容は失われます」が、何が残るかをページは述べていません。A の終了後に呼び出されたプログラムが、最後に A が設定したスイッチを読むと、`run` は拒否します。
  - 実行に複数のプログラムがあるとき、Java とコンパイルしたプログラムはこれを指定したスイッチの `SET` を拒否します。`"3"` は拒否のままです。`"2"` を設定する `DIALECT"BS2000-OFFLOAD"` は、ほかの指令のために拒否のままです。
- `STICKY-LINKAGE"2"`（HRCDRHCDIR6S）：呼び出しは連絡節のすべてのレコードのリンクを保ちます。呼び出しが渡さないパラメーターも同じです。ただしプログラムが初期状態（最初の呼び出し、`CANCEL` の後）のときは、リンクはありません。
  - ページの例は「プログラムの終わりまで正常に実行されます」。`run` とコンパイルしたプログラムはそうなります。Java はクラスのフィールドにリンクを保ちます。パラメーターを渡さない呼び出しでテストしています。
  - パラメーターを `BY CONTENT` で渡した呼び出しから保たれたリンクは、その呼び出しのために作ったコピーを指し、呼び出しの後の内容をページは述べていません。`run` はそのリンクを引き継ぐ呼び出しを拒否し、Java とコンパイルしたプログラムは、コピーを渡す実行ではそのようなプログラムを拒否します。
  - `$SET` は最初のプログラムの前だけです（「最初の行」）。
- テスト：
  - options.rs の `micro_focus_run_time_directives_t0216` と mf_directives.rs の各行
  - cobaltite-runtime keyed.rs の `unchecked_keys_hrcdrhcdir3z`
  - interp mf_run_time_directives.rs：`comp_without_value_overflow_hrcdrhcdir1z`、`iso_switches_hrcdrhcdir6v`、`sticky_linkage_2_hrcdrhcdir6s`、`key_check_hrcdrhcdir3z`
  - cobaltite-java micro_focus.rs の `run_time_directives_t0216`
  - cobaltite-cli compile.rs：`comp_and_iso_switches_are_not_supported` と、プログラム `sticky-linkage-2-mf.cbl` と `nokeycheck-mf.cbl`

**報告書のページと Initial の指令（T0217、2026-12-22）。** `RWHARDPAGE` を受け付けます。COBOL のコードの第 1 行目の前でだけ認められる指令は、その後に書くと、設定を何も変えない場合でも拒否します。

- `RWHARDPAGE`（HRCDRHCDIR5T）：ページの最後の行の後、報告書作成機能はページの末尾までの空白行の代わりにフォーム フィードを書きます。そのため次のページは COBOL 85 と同じように続きます。デフォルトは `NORWHARDPAGE` です。
  - いっぱいのページの後も同じです。ページは最初の文に条件を付けていません。
  - デフォルトの `TERMPAGE` は、引き続き最後のページを末尾まで空白行で埋めます（HRCDRHCDIR6Y）。`RWHARDPAGE` のフォーム フィードは次のページに備えて用紙を整えるもので、報告書の最後のページには次のページがありません。最後のページについて述べているのは `TERMPAGE` のページです。
  - `CODE IS` についての説明は当てはまりません。ここでは `CODE` 句を拒否します。
- Initial の指令：Visual COBOL 11.0 の 135 のページが「$SET: 最初の行」（125）または「初期」（10）としています。どちらも Initial を表します。COBOL のコードの第 1 行目の前の `$SET` でだけ使えるという意味です（HRCDRHCDIR0X、コンパイラ指令の読み方）。
  - そのような指令をプログラムの間やプログラムの中に書くと、そのページとページの文言とともに拒否します。デフォルト値、`NO` 形式、ハイフン付きの名前（`$SET TERMPAGE`、`NOALTER`、`NO-SOURCETABSTOP`）も同じです。以前は設定を変えない場合には通していました。
  - 「$SET: 任意」の指令はどこでも書けます（`KEYCHECK`、HRCDRHCDIR3Z）。
- テスト：options.rs の `micro_focus_late_initial_directives_t0217` と mf_directives.rs の `RWHARDPAGE` の行、interp reports.rs の `hard_pages_of_micro_focus`。Java での同じページ（cobaltite-java reports.rs の `hard_pages_of_micro_focus_hrcdrhcdir5t`）とコンパイルしたプログラム（`rwhardpage-hardpg1-mf.cbl`、`rwhardpage-hardpg2-mf.cbl`、T0228 から）。
- `DBSPACE"MIXED"`（HRCDRHCDIR2J）は T0228 から受け付けます。「Micro Focus の国別項目と DBCS 項目」を参照。`DIRECTIVES-IN-COMMENTS` は T0226 から受け付けます。「注記行の指令」を参照。`SPZERO` は T0232 から受け付けます。「SPZERO」を参照。

**注記行の指令（T0226、2026-12-22）。** `DIRECTIVES-IN-COMMENTS` を受け付けます。これが有効な間、7 桁目がアスタリスクで、アスタリスクの後の最初の要素が `$SET` の注記行は、その `$SET` として読みます。

- ページの記述："$SET can appear anywhere on a line, provided it is the first thing on the line. However, if this directive is set, the $SET statement is processed even if the line is a comment line (asterisk in column 7)"（Object COBOL 4.1 の cyadir。Visual COBOL 8.0 と 11.0 の HRCDRHCDIR2S、Server Express 4.0 SP2 も同じ内容です）。
- 既定は `NODIRECTIVES-IN-COMMENTS` で、どの `DIALECT` も設定しません。「$SET: 任意」：ソースの外、その行より前の `$SET`（その行より後のものはその行に効きません）、注記行の中の `$SET` のどれからでも有効で、コピーブックでも同じです。
- 受け付けるもの：アスタリスクと `$SET` の間の空白、1 桁目から 6 桁目の一連番号、小文字、後に続く行内注記、固定形式と可変形式。継続される行と継続行の間では、その位置の `$SET` 行と同じです。
- 注記行のままのもの：`*>` や `$SET` の前にほかの文字がある行。`$SET` が行の最初の要素ではなくなるためです。`$IF`、`$DISPLAY` など `$SET` でない指令。
- 有効な間は拒否するもの：ページがほかの注記行を挙げていないためです。7 桁目が `/` の注記行と、自由形式で 1 桁目が `*` または `/` の注記行で、最初の要素が `$SET` のもの。そのような行のあるプログラムは実行せず、解析では警告します。
- テスト：cobaltite-parser の micro_focus.rs と options.rs の `directives_in_comments_hrcdrhcdir2s`、cobaltite-grammars の directives.rs の `set_in_a_comment_line_hrcdrhcdir2s`、mf_directives.rs の該当行。

**SPZERO（HRCDRHCDIR64、T0232、2026-12-22）。** `SPZERO` でコンパイルした文が `USAGE DISPLAY` の数字項目の値を使うとき、`cobaltite run` はその中の空白を数字 0 とします。バイトは空白のままです。マニュアルが述べていない場合は、空白に出会ったときにプログラムを終えます。調査の記録は [evidence.md](evidence.md#micro-focusspzerot02272026-12-22) にあります。

- ゼロとするもの：算術の演算対象（Micro Focus COBOL for UNIX のユーザーガイド第 15 章、旧 KB 3871 "calculations"）、`ZERO` との比較を含む数値比較（DG/UX の `changes.html`、KB 3871 "IF statements"）、数字項目または数字編集項目への `MOVE`（KB 3871 "MOVEs"）。
- 数字の間の空白も含めて、空白はそれぞれ 0 です（`"1 2"` は 102）。Visual COBOL 3.0 から 11.0 と Server Express 5.0 のとおりです。Server Express 2.0.11 SP1 から 5.1 はすべて空白の項目についてだけ述べており、新しいページを優先します。
- 変わらないもの：`DISPLAY` と `STRING` は空白を示します（KB 3871）。`ACCEPT` は受け取ったものを格納し、集団項目の `MOVE` はバイトを複写します。
- `COMP-3` などほかの用途は、引き続きエラー 163 で終わります。その結果は「予測できない」からです（ユーザーガイド第 15 章）。
- 空白を含む項目が次のものに出会うと拒否します。述べているページがないためです：数字でない項目への `MOVE`、文字または `ZERO` 以外の表意定数との比較（`IF N = SPACES`）、字類 `NUMERIC`、符号が独立した文字であるときのその位置の空白、`XML GENERATE` と `JSON GENERATE`。
- 文ごと：ページは "$SET: Any" と Phase Both なので、各文はソース上でその前にある `$SET` 行の設定を `NOSPZERO` まで持ちます。その文を実行させた文の設定ではありません。それなしでコンパイルした文は、それありのプログラムから渡されたデータに対しても run.invalid-zoned のままです。このような混在した実行単位について述べるページはなく、Phase と $SET から導いたものです。
- `RM` はこれを設定しません（Server Express 4.0 SP2 の cgrmsc）。すべての `DIALECT` は `NOSPZERO` を設定します（HRCDRHCDIRB0 から BC）。`NORM` は Visual COBOL 11.0 の `NORM` の一覧のとおりこれを保ちます（HRCDRHCDIR5R）。Server Express 4.0 SP2 の cgrmsc は `NOSPZERO` にも戻しますが、違いが出るのは `SPZERO` と `RM` の後だけです。
- Java とコンパイルしたプログラムは `SPZERO` のあるプログラムを拒否します。Micro Focus の JVM COBOL は `SPZERO` と `HOST-NUMMOVE` または `HOST-NUMCOMPARE` の組み合わせを拒否し、ネイティブ COBOL は許します（HRCDRHCDIR64）。`run` はネイティブ COBOL のとおりで、どちらの下でも空白を含む項目の `MOVE` と比較を拒否します。
- テスト：interp の micro_focus.rs の `spzero_*` と `directive_pages`、options.rs の `micro_focus_directive_pages` の SPZERO の部分、cobaltite-java の micro_focus.rs の `spzero_refused_hrcdrhcdir64`、cobaltite-cli の compile.rs の `spzero_is_not_supported`。

**プログラムごとのスイッチ（SWITCH-TYPE、HRCDRHCDIR6V）。** Micro Focus では、デフォルトの SWITCH-TYPE"1" のとおり、各プログラムが自分のスイッチを持ちます：

- 最初に呼ばれたときと `CANCEL` の後、スイッチは実行開始時の状態です。
- 設定したスイッチは次の呼び出しまで保たれ、ほかのプログラムからは見えません。
- `SWITCH-TYPE"2"`（ISO 2002）はスイッチを共有します。上記の「実行時の指令、第 2 弾」を参照。`"3"`（BS2000）は拒否します。
- `run` はこのとおり実行します。`java` と `compile` は実行全体で 1 組のスイッチしか持たないため、プログラムが複数ある実行ではスイッチの `SET` を拒否します。
- ほかの方言は従来どおり実行全体で 1 組です。

#### Micro Focus の FLAG と枠のアイコン

厳格モードでは、`FLAG"OSVS"`、`FLAG"DOSVS"` または `FLAG"VSC2"` と `FLAGAS"S"` または `"E"`（`DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"` もこれらを設定します）は、マニュアルがほかの方言のものとして囲む構文を、四つの部すべて、報告書作成機能、組み込み関数、`COPY` と `REPLACE` の `LEADING` と `TRAILING` で報告します。たとえば OS/VS COBOL に対する `EVALUATE` や `CALL` の `BY VALUE` です（HRLHLHNOTN）。省略されたもの（環境部など）も報告します。

- 省略されたものはその前の語（欠けている終止符など）、またはソースの最初の語で報告します。
- 検査するのはコピーブックを展開したソースなので、`COPY` の前で省略された見出しは、コピーブックにもなければ報告されます。コピーブックが見つからない場合だけはわからず、そのときは見つからないコピーブックが報告されます。

`FLAG"ANS85"`、`"COBOL370"`、`"OS390"`、`"ENTCOBOL"`、`"ISO2002"`、`"MF"` と `FLAGAS"S"` または `"E"` は、枠のアイコンによって報告します（HRLHLHNOTN）：

- ANS85 はアイコン `ANS85` のものを持ちます。
- COBOL370 はそれに `VSC2` と `COB370`、OS390 はさらに `OS390`、ENTCOBOL はさらに `ENT` を持ちます。
- ISO2002 は `ANS85` と `ISO2002` を持ちます。
- MF はすべてを持ちます。「自分の COBOL 環境専用に開発する場合はどの機能も使える」（Net Express 4.0 の lrfrnt）からで、枠のものは何も報告しません。
- `FLAG"ANS74"` は枠のものをすべて報告します。枠のないものは 1974 年の規格のものだからです。
- FLAG のページが挙げる `FLAG"BS2000"`、`"MVS"`、`"SAA"`（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR39、両版同じ）は何も報告しません。これらを表す記号がなく、何にフラグを付けるかもマニュアルにないからです。

そのため `UNEQUAL` は MF 以外のすべてで、`CALL` の `BY VALUE` は ANS85 と ISO2002 で、`SET ... TO FALSE` は ANS85、COBOL370、OS390 で報告されます。

文法の各マークには枠のアイコン、またはページ上のアイコンだけの行のアイコンがあります。いくつかはほかの版で見つかりました（インライン `PERFORM` は Object COBOL 4.1 で枠付き、`END-UNSTRING` は HRLHLHPDFC0B の構文図）。4 つのマークにはアイコンがなく、それが付いたものはこれらでは報告しません。データ記述項の `VOLATILE` と `INITIALIZE ONLY`（どの版でも枠がない）、`END-DELETE`（2 つのマーク。規則の 1 つだけにアイコン `ANS85` がある）です。調べたのは Enterprise Developer と Visual COBOL 3.0 から 11.0、Net Express 3.0 から 4.0、Server Express 1.0 から 5.0、Object COBOL 4.1 です。

文法にそれだけの部分がなかった枠にも、今は枠のアイコン付きで自分の部分があります：

- `COPY` でコピーブックやライブラリーを指定する定数（`OSVS`、`VSC2`、`XOPEN`、`MF`）と `SUPPRESS`（`OSVS`、`VSC2`、`MF`）。
- `BLANK WHEN` の `ZEROS` と `ZEROES`（GUID-BAE7479C、HRLHLHPDF404）。
- `DEPENDING` があって下限のない `OCCURS` と、繰り返した `INDEXED BY`。
- `COMP-5` と `COMPUTATIONAL-5`（GUID-2A637728）。
- `GOBACK`（HRLHLHPDF912IMG。14 の版で同じ画像。`GIVING` は `MF` だけ）。
- 手続き部や節の最初の段落より前の文（`ISO2002` も）。
- すべての単位の `ID` 見出し（HRLHLHPDFX01）。
- `ACCEPT ... FROM` と `DISPLAY ... UPON` の後で呼び名の代わりに書いた機能名。これは `SPECIAL-NAMES` が定義しない名前のことで、文法は両方を同じ名前として受け取るので、プログラムのほかの部分から判断します（`OSVS`、`VSC2`、`MF`）。

どれも `OSVS`、`VSC2`、`MF` を持つので、ANS85 と ISO2002 で報告し、最初の段落より前の文は ANS85 だけで報告します。

アイコンに従わない枠、または `FLAG"ANS74"` だけが報告する枠：

- `COMP` と `COMPUTATIONAL` は `COMP-5` と同じ枠にありますが、1974 年と 1985 年の規格にあるので、その枠は誤りとみなしてマークを付けません。
- 手続き部の見出しの `RETURNING` にもマークがありません。その枠（GUID-429DB6B2。それがある 18 の版すべてで同じ画像）のアイコンは `RM`、`ENTCOBOL`、`VSC2`、`OSVS`、`OS390`、`MVS` と読め、凡例のアイコンではないからです。
- 構成節、`SOURCE-COMPUTER`、`OBJECT-COMPUTER` やその記述項の省略は `ANS85` `OSVS` の枠（GUID-D063F048、HRLHLHPDF203IMG、HRLHLHDEBU01IMG）、`IF` の条件の後の `THEN` は `OSVS` `ANS85` の枠（GUID-49AC93D0）です。どの方言にも `ANS85` があるので、これらを報告するのは `FLAG"ANS74"` だけです。
- 手続き名のない、`ALTER` を待つ `GO TO` も同じで、その枠は `ANS85`、`OSVS`、`VSC2`、`COB370`、`ENT` です（HRLHLHPDF913IMG）。1974 年の規格にもこの形はありますが、FLAG は枠に従い、表記ではその規格にないものがすべて枠に入ります。

`reference/micro-focus/boxes/boxes.all.tsv` の 953 行のうち、`marked.tsv` の 586 行がすべての枠で、残りの 367 行は構文でない図 13 枚と、枠のない図 353 枚（354 行）です。2026-12-17 にすべて見直しました。そこでマークのなかった 48 の枠のうち、上の三つには今はマークがあり、ほかはそれ以前に付いたか、この節でいらないと書いたものです。

宣言部分：

- `DECLARATIVES` の後で節に入っていない文と段落は `ISO2002`、`OSVS`、`VSC2`、`MF` です（HRLHLHPDF601）。そのため ANS85 で、`END DECLARATIVES` の終止符の位置で報告します。
- 見出しのない宣言節は `OSVS` と `VSC2` です（HRLHLHRWRI23）。Micro Focus はどの機能も使えるので受け付け、ANS85 と ISO2002 で `USE` の前の終止符の位置で報告します。

下のプログラムのほかの部分からわかるものも、それぞれの枠のアイコンによってこれらで報告します。すでに報告した構文の中にあるものは繰り返しません。

- 添え字としての算術式（`ISO2002`、`MF`。`ISO2002` だけを持つ `REPOSITORY` 段落がなければ、かっこ付きの名前は表）。
- 指標名の後のデータ名（`MF`）。
- `READ`（`ISO2002`、`MF`）と `START`（`MF`）の分割キー。
- `CALL` の手続きポインター（`MF`、`COB370`）。
- 順ファイルの `NOT INVALID KEY` と `END-WRITE`（`MF`）。
- 行順ファイル（`MF`、`XOPEN`）。
- 相対ファイルと索引ファイルの `RECORDING MODE`（`MF`）。
- 整列ファイルの `EXTERNAL`、`DYNAMIC`、`FILE STATUS`（`MF`）。
- 報告書ファイルの `RECORDING MODE`、`DATA RECORDS`、`LABEL` のデータ名（`OSVS`、`OSVS` と `MF`、`OSVS`）。

ほかの個々の場合：

- データ名の相対添え字は `ANS85`（GUID-651DDF89）で、どれにもあります。
- プログラムやほかの単位の `ID`（`IDENTIFICATION` の代わり）は ANS85 と ISO2002 だけで報告します。その枠には `OSVS`、`VSC2`、`MF` があります（HRLHLHPDZ113IMG、GUID-B2F1DD02、HRLHLHPDFX01）。
- `ACCEPT ... FROM` の後の `COMMAND-LINE`、`ARGUMENT-NUMBER`、`ARGUMENT-VALUE` は OSVS、DOSVS、VSC2 で報告し、アイコンは `MF` と `XOPEN` です。そこの機能名の枠には `OSVS`、`VSC2`、`MF` がありますが、これらの名前は OS/VS COBOL と VS COBOL II の機能名の表になく（HRLHLHPDF205）、それらの規則には `MF` と `XOPEN` があります（HRLHLHPDF801）。
- `DISPLAY ... UPON` の後の `ARGUMENT-NUMBER`、`COMMAND-LINE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE` も同じで、規則には `MF`、または `MF` と `XOPEN` があります（HRLHLHPDF80D）。
- ファイル記述項の `THREAD-LOCAL` は `MF` です。句のページ（HRLHLHPDF40O）、書き方 3、規則がそうなっているからで、書き方 1 の構文図だけが `ANS85` です（どの版でも同じ画像）。
- Micro Focus は `OSVS`、`DOSVS`、`VSC2` のもとで、枠（レコードキーの後）にない位置の `PASSWORD` も受け付けます。そこでは注記になるからです（HRLHLHPDF209）。

`FLAG"SAA"`、`"MVS"`、`"BS2000"` にはアイコンがなく、`FLAG"XOPEN"` はどのマニュアルにもないので、これらを `FLAGAS"S"` または `"E"` と使うと拒否されます。

#### Micro Focus の FLAGSTD、FLAGMIG、FLAGCD

`FLAGSTD` は 1985 年の規格の指定したレベルとオプション モジュールにない構文を、`O` があれば廃止された言語要素も報告します（HRCDRHCDIR3E）。その報告がエラーでない限り何も変えません。`NOFLAGAS` とともにこれを設定する `DIALECT"ANS85"` がそうです。

`FLAGAS"S"` または `"E"` と高水準サブセット `FLAGSTD"H"` では、規格そのものから取ったマーク（ANSI X3.23-1985 の各モジュールの要素表と付録 C の廃止要素の一覧）により、次を報告します：

- `R` がなければ報告書作成機能。
- `D1` がなければデバッグ モジュール、`D2` がなければその水準 2 の `USE FOR DEBUGGING ON ALL REFERENCES OF`。
- `S1` がなければセグメント番号、`S2` がなければ `SEGMENT-LIMIT`。
- `O` があれば廃止要素（`AUTHOR` から `SECURITY` までの段落、`MEMORY SIZE`、`RERUN`、`MULTIPLE FILE TAPE`、`LABEL RECORDS`、`VALUE OF`、`DATA RECORDS`、`ALTER`、`ENTER`、手続き名のない `GO TO`、`REVERSED`、定数付きの `STOP`、およびセグメント化モジュールとデバッグ モジュール）。
- 規格にない構文、すなわちマニュアルが ANS85 のアイコンなしで囲む構文（最初の段落より前の文やソース中の二つ目のプログラムなど）。
- Micro Focus はレベル 12 まで通信モジュールを持ちます（[communication.md](communication.md) を参照）。`C1` がなければその要素を、`C2` がなければ `ENABLE`、`DISABLE`、`PURGE`、`RECEIVE SEGMENT` などの水準 2 の要素を、`O` があれば `ENABLE` と `DISABLE` の `KEY` 指定を報告します。
- 文法の構文でない廃止要素は報告しません：二重文字の置換、数字項目に対する `ALL` 定数、デバッグ行、`DEBUG-ITEM` です。

中水準サブセット `FLAGSTD"I"` では、必須モジュールの水準 2 の要素も報告します：

- 算術式、条件の間の `AND`、`OR`、`NOT`、符号条件、修飾、部分参照、表意定数と定数の前の `ALL`、レベル 66 と 88 の記述項、`DEPENDING` または `KEY` 付きの `OCCURS`、`ACCEPT FROM`、`COMPUTE`、`CORRESPONDING`、`DISPLAY UPON` と `WITH NO ADVANCING`、`DIVIDE REMAINDER`、`EVALUATE`、`INITIALIZE`、`INSPECT CONVERTING`、`PERFORM VARYING` と `WITH TEST`、`SEARCH`、`TRUE` にする `SET`、`STRING`、`UNSTRING`。
- 入れ子のプログラム、`END PROGRAM`、`COMMON`、`INITIAL`、`EXTERNAL`、`GLOBAL`、一意名による `CALL`、`BY REFERENCE`、`BY CONTENT`、`ON OVERFLOW`、`ON EXCEPTION`、`CANCEL`。
- `OPTIONAL`、`RESERVE`、`PADDING`、`RECORD DELIMITER`、動的呼出し法、副レコードキー、`SAME RECORD AREA`、`LINAGE` と `LINAGE-COUNTER`、範囲付きの `BLOCK` と `RECORD VARYING`、`NO REWIND`、`LOCK`、`REMOVAL` 付きの `CLOSE` と `OPEN`、`OPEN EXTEND`、`READ NEXT`、`READ KEY`、`START`、複数のファイルまたは `EXTEND` に対する `USE`、呼び名または `END-OF-PAGE` 付きの `WRITE`。
- 登録集名または `REPLACING` 付きの `COPY` と `REPLACE`。
- 複数のモジュールに属する要素、たとえば順編成・相対・索引 I-O では水準 2、整列併合では水準 1 の `RECORD VARYING` は、文字列がそのどれも含まないときだけ報告します。文法はファイルの編成を知らないからです。
- 数や意味を制限するだけの水準 1 の規則は報告しません：3 段までの添字、`INSPECT` の各指定の作用対象が一つであること、`ACCEPT` と `DISPLAY` の転記が 1 回であること、`MOVE` の編集解除、入れ子の `REDEFINES`、`IF` 中の無条件文だけ、語の継続です。

最小水準サブセット `FLAGSTD"M"` では、水準 2 の要素のほかに、そのサブセットにないモジュールだけの構文も報告します：

- 相対 I-O と索引 I-O の `ORGANIZATION RELATIVE` と `INDEXED`、`RELATIVE KEY`、`RECORD KEY`、乱呼出し法、`DELETE`、`INVALID KEY`。
- 整列併合の整列併合用ファイル記述項、`SAME SORT AREA`、`SORT`、`MERGE`、`RELEASE`、`RETURN`。
- 原始文操作の `COPY`。

`M`、`I`、`H` のどれか一つに、各オプション モジュールの水準を高々一つと `O` を加えたものでない文字列は拒否されます。

フラグを付けるほかの指令：

- `FLAGMIG` は警告だけを出します（HRCDRHCDIR8Q）。
- `FLAGCD` は `FLAG` の方言と衝突する指令の設定を報告するもので、Object COBOL 4.1 と Server Express 1.0 から 4.0 SP2（レベル 12 まで）の指令の本にはありますが、Reuze 6.0d の本と Enterprise Developer、Visual COBOL 5.0 から 11.0 の目次にはありません。各レベルでどう扱うかは後で述べます。

`COPY` の書き方 2 から 4 は日立と富士通の構文で、Enterprise Developer と Visual COBOL では 5.0 からあります（HRLHLHCOMP02）。どの版でも枠もアイコンもないので、`FLAG` のどの方言も報告しません。3.0 と 4.0、Net Express 3.0 から 4.0、Server Express 2.0 から 4.0、Object COBOL 4.1 には書き方 1 だけがあります。探した記録は [evidence.md](evidence.md#mf-copy-formats-icons) にあります。

#### Micro Focus の各レベルの指令

Micro Focus のあるレベルにどの指令があるかは、その手引きから取ります。あるレベルには、その製品のどれかにあるものがあるとします。24 より下の `--dialect MF:n` では、`$SET` やソースの外から直接与えた指令がそのレベルの手引きになければ拒否し、理由にその手引きを書きます。すべての手引きにあるわけではない指令は 212 あります（`crates/cobaltite-rules/src/options.rs` の `MF_LEVELS`）。たとえば 6.0（レベル 21）からの `DPC-IN-DATA`、レベル 12 までのどの手引きにもない `INITPTR`、`ACU`、`RTNCODE-TYPE` です。`MF` と `MFLEVEL` は `LANGLEVEL` の旧名で、今も使えます。

`LANGLEVEL`（Visual COBOL 11.0 の HRCDRHCDIR4E）は各レベルの製品を挙げています：

| レベル | 製品 |
| --- | --- |
| 12 | Net Express 4.0 から 5.1 と Server Express 4.0 から 5.1 |
| 13 から 18 | Net Express 5.1 WS2 から Visual COBOL と Enterprise Developer 2.2 Update 2 |
| 19 | その 3.0 と 4.0 |
| 20 | 5.0 |
| 21 | 6.0 と 7.0 |
| 22 | 8.0 と 9.0 |
| 23 | 10.0 |
| 24 | 11.0 |

各レベルの手引き：

- レベル 12 までは Object COBOL 4.1 と Server Express 1.0、2.0、2.2 SP1、4.0 SP2 の指令の手引き（cyadir。各指令の見出しによる 317 の名前）です。
- レベル 16 から 19 には amc.rocketsoftware.co.jp にある指令の一覧（HRCDRHCDIR0W）を使います：16 は Enterprise Developer 2.1 と 2.2、17 は 2.2 Update 1、18 は 2.2 Update 2 と 2.3、19 は Visual COBOL と Enterprise Developer 3.0 と 4.0 のものです（`MF_LEVELS_16_TO_19`、2026-12-17）。
  - これらの一覧には抜けている指令があります。たとえば 2.2 Update 1 までの IL 指令すべてと、4.0 の `DISPSIGN` です。そのため、指令自身のページ（Visual COBOL 11.0 でのその ID）がこれらの製品のどれかのサイトにあれば、その製品のレベルの指令とします。そのような ID のある 101 の指令をこうして調べました。
  - 変更点の一覧（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0）が、一覧のある製品より後の製品で新しく加わったとする指令は、その製品から数えます：`NATIONAL`、`COMMAND-LINE-LINKAGE`、`EBC-COL-SEQ` はレベル 18 の 2.3 Update 2 からです（p. 72）。
  - したがって `ILPARAMS` は 16 では拒否し 17 では拒否せず、`EOF-1A` は 17 では拒否し 18 では拒否せず、`DISPSIGN` は 18 では拒否し 19 では拒否しません。レベル 12 までの手引きにある `TRUNCALLNAME` は、2.1 から 2.3 の一覧にはあり、3.0 と 4.0 の一覧にはありません。
- レベル 20 から 24 はそれらの版の Visual COBOL と Enterprise Developer の目次（`mf-toc.html`）、24 ではその指令のページも使います。レベル 24 とレベルなしでは、指令はこれらのページのもので、サポートしないものはページ自身が述べています。
- レベル 13 から 15（Net Express 5.1 WS2 から 6.0 SP1、Visual COBOL R1）の指令の一覧はここにありません：ここにある Net Express 3.0 から 6.0 と Server Express 4.0 から 6.0 の手引きにはなく、あるのはレベル 12 の Server Express 4.0 SP2 だけです（探した記録は [evidence.md](evidence.md#mf-directives-13-15)）。そのため、この三つのレベルの指令は両端から推定します：レベル 12 までの手引きとレベル 16 の一覧の両方にある指令はあるものとし、それ以外は拒否し、その理由に推定であることを書きます。
- `DIALECT` などが設定する指令は、その一覧が 11.0 のページのものなので、このようには調べません。

`FLAGCD` は `FLAG` とともに、その方言と矛盾する指令にフラグを付けます。これはそのようなレベル 12 までの指令です：

- Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の指令の手引き（cyadir）にあり、Server Express 4.0 SP2 のもの（Rocket のミラーにある日本語マニュアルの cyadir）にもあります。そこでは効果はありません。ただし `FLAG` とともにこれらのフラグをエラーにする場合、つまり重大度が `S` か `E`、または重大度なしで `FLAGAS"S"` か `"E"` の場合は、ページがどの設定が矛盾するかを挙げていないので拒否します。
- Visual COBOL と Enterprise Developer 5.0 から 11.0 の目次にも、11.0 の指令の 430 ページ（HRCDRHCDIR01）にもないので、レベル 20 以降とレベルなしでは拒否します。
- Enterprise Developer 2.1 と 2.2 の指令の一覧（HRCDRHCDIR0W）にはあり、2.2 Update 1 から 4.0 の一覧にはありません：そのため、レベル 16 と、12 と 16 の両方にあるものがあるとする 13 から 15 では、レベル 12 と同じに扱い、17 から 19 では拒否します。

#### Micro Focus のほかの指令

ソースとコピーブックを探す指令、警告だけを出す指令、ここにないプリコンパイラとファイルのための指令（Visual COBOL 11.0 の各ページ）：

- `"MF"`、`"RM"` または `"RM-EXPANDED"` の `COPYSEARCH` は、コピーブックを最初に探すフォルダーを決めます（「コピーブックを探す場所」を参照）。
- `OSEXT` は効果がありません。ソースは名前全体で与えるためです。`SHOWPERFORMOVERLAP` は警告 COBCH1663 と COBCH1664 を出すだけなので、やはり効果がありません。
- `LIBRARIAN` と `PANVALET` はどちらのレベルも受け付けます。`-INC` と `++INCLUDE` は、その位置にファイルを取り込みます。`REPLACING` のない `COPY` と同じです（HRLHLHCOMP0G から 0I、HRCDRHCDIR8W、HRCDRHCDIR93）。
  - レベル `"2"`（既定）でファイルを取り込み、`"1"` ではどんな場合も文を無視してメッセージも出しません。
  - ファイルを取り込めなかったときは、コピーブックのない `COPY` と同じく、`check` と `run` がそのプログラムを拒否します：指令がない（Micro Focus は認識せずエラーにします。HRCDRHCDIR8W、93）、ファイルがない、キーワードが大文字でない、名前がない、自分自身の取り込み、および下の場合です。
  - 名前はキーワードの後の語で、行の残りは注記です。
  - `TRUNCINC` は `++INCLUDE` の名前を切り詰めます。既定は 10 文字で、8 から 255 以外の値は拒否します（HRCDRHCDIRCC）。設定できるのは COBOL コードの最初の行より前だけなので（「$SET: Initial」、Visual COBOL 12.0 の BRiMJM_KwBhc0QKOTiep9A、lEF4ca4sYyeWktZC6C4gow）、それより後の `$SET TRUNCINC` と `NOTRUNCINC` は拒否します。拡張子付きで長い名前は取り込みません。拡張子も切るかをページが述べていないためです。
  - 既定の `INC-FORMAT"PC"` では、名前のピリオドが拡張子を示し、`COPYEXT` は試しません。`INC-FORMAT"MAINFRAME"` ではファイルを取り込みません。superset.subset の名前がどのファイルかをページが述べていないためです（GUID-EDF17D22）。
  - `++INCLUDE` は言語リファレンスのとおり 8 桁目で受け付けます（HRLHLHCOMP0I、Visual COBOL 12.0 の HETE0En8QamYlmViTKEfDA）。`PANVALET` のページは A 領域または B 領域とするため（HRCDRHCDIR93、12.0 の J4cMXaAKOg3eOwXUuYa1dg）、注記行またはプログラムテキストの行頭で、ほかの桁にある `++INCLUDE` は取り込まず、メッセージに両方のページを示します。`PANVALET"1"` では注記行はメッセージを出しません。自由形式はページに記述がないため、どの桁でも拒否します（[evidence.md](evidence.md#micro-focus-include-column) を参照）。それ以外の場所では指令ではありません。
  - 既定の `PANVALET-INCLUDES-IN-COMMENTS` では、注記行の 8 桁目からの `++INCLUDE` も処理します（GUID-5E14B067）。
  - `PANVALET` と `LIBRARIAN` をともに指定すると、プログラムはメインフレームと互換性がないという警告を出します（HRCDRHCDIR93）。
- `PREPROCESS(BASIS)` は拒否し、ソース中の `BASIS`、`INSERT`、`DELETE` も拒否します。BASIS 機構は別のソースファイルを行の順序番号で編集するもので（HRLHLHCOMP0C から 0F）、ここでは行いません。厳格モードは指令があればその構文を受け付けます。この機構は固定形式だけのもので（HRLHLHCOMP0C）、厳格モードはそれを検査しません。
- `DB2`（EXEC SQL を DB2 LUW の呼び出しにする）、`PCOMP`（ユーザーのプログラムをプリコンパイラにする）、`XMLGEN`（XML Extensions 用の XML モデルファイル）、`HOSTRW`（ASA 文字付きの報告書作成のファイル）、`EXECSQL-FLAG`（EXEC 文を DB2 のプリプロセッサまたはコプロセッサのとおりに検査する）、`ACUOPT`（ACUCOBOL-GT のコンパイラのオプション）は、その理由で拒否します。既定の `NODB2`、`NOXMLGEN`、`NOHOSTRW`、`NOEXECSQL-FLAG` は受け入れます。

`IGNOREEXEC` があると、手続き部の EXEC 文は注記になります（Visual COBOL 11.0 の GUID-BD48A3B0）。この指令がソースの外から来ても `$SET` から来ても、`NOIGNOREEXEC` までパーサが木から取り除きます。データ部の EXEC 文は残ります。ソース全体に効くほかの指令と同じく、最初のプログラムが始まった後にあれば拒否します。

`SOURCETABSTOP"n"`（HRCDRHCDIRCE）は 1 から 255 で、ソースの外からでも、最初のプログラムより前の `$SET` でも指定でき、各タブを次のタブ位置まで空白で埋めます。タブ位置は 1 桁目から n 桁ごとです。既定はコマンド行の既定の `"8"` です（IDE では `"4"`）。

- これは行を読むときに、指令や領域より前に行い、プロジェクトのタブ長とタブ位置の代わりになります：タブ位置が固定形式と可変形式の領域を決め、リテラル中のタブも空白になります。
- タブ位置は桁と同じく `--encoding` のバイトで数えます。そのためタブの前の 2 バイトの文字は、タブ位置までの桁のうち 2 桁を占めます（[input.md](input.md#ソースのエンコーディング)、[evidence.md](evidence.md#mf-tab-stops-in-bytes)）。
  - 根拠は間接的です（◐）：ページにあるのは「指定された次のタブ位置」だけで、タブは領域を決める前に展開され（GUID-66D06BD6）、桁はバイトです（HRCDRHCDIRCH、HRLHLHINTR01U999）。
  - テスト：`tab_stops_count_bytes_of_the_encoding`（apps/cobaltite-cli/tests/input.rs）、`tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce`（crates/cobaltite-core）。
- `ALPHA-LIT-CONT"margin"` が継続するリテラルに足す空白も同じ桁で数えます：行の最後の文字の次の桁から 72 桁目までです。
  - 2026-12-22（T0218）より前は、その文字の次の行内の位置を桁としていたため、タブを展開した行では空白が多すぎました。
  - テスト：`literals_continued_after_tabs_hrcdrhcdirce`（crates/cobaltite-interp/tests/micro_focus.rs）、`columns_past_the_end_of_the_line_hrcdrhcdirce`（crates/cobaltite-core）。
- `NO-SOURCETABSTOP` ではタブを埋めません：タブは 1 桁で、リテラルの中では x"09" のままです。これがそのページの説明する用途です。
- `--dialect MF` では、`SOURCETABSTOP` のタブ位置と異なる `--tab-length`（`SOURCETABSTOP"4"` があるときの明示的な 8 も含む）と `--tab-stops` は、効果のないまま無視せず、すべてのコマンドで拒否します。
- プロジェクトと、デスクトップアプリおよび言語サーバーの設定も同じです。構文が Micro Focus のもの（`dialect = "mf"` で、`syntax` や規則が別の構文を指定していない場合）では、`cobaltite.toml` で設定していない `tab-length` は `SOURCETABSTOP` の値（`NO-SOURCETABSTOP` では 1）になるので、桁は読み取りと同じに表示されます。別の値に設定した `tab-length`（override 内も含む）と `tab-stops` は拒否し、設定のタブ幅やタブ位置がそれと異なる場合も拒否します。
- `cobaltite detect` も同じタブ位置で読みます（[dialect-versions.md](dialect-versions.md#detect-の判定方法)）。IDE だけの既定である 4 桁ごとのタブ位置をあわせて試すことはもうしません。コマンド行のビルドでは得られない読み方で方言が決まらないようにするためです。
- ページの日本語の文は `NO-SOURCETABSTOP` で空白が挿入されるとしていますが、これはその用途に反します。Visual COBOL 8.0 のページも同じで、それより古いマニュアル（Net Express 3.0 から 4.0、Server Express 2.0 と 4.0 SP2、Object COBOL 4.1）にはこの指令がありません。

`ALPHA-LIT-CONT"margin"` が既定で、継続するリテラルは標準のとおり 72 桁目までの空白を含みます。`ALPHA-LIT-CONT"CR"` ではリテラルは行末で終わり、その行に実際にある空白だけを含みます（Visual COBOL 11.0 の GUID-134D0D5E。「富士通などの他のコンパイラのエミュレーション」）。

- どちらも `$SET` のどこにでも書け、ソースの外から来ることもあります。
- 固定形式で継続される行の 72 桁目より後にテキストがあると、`"CR"` では拒否します。そのときリテラルが行末まで続くかどうかをそのページが述べていないためです。Visual COBOL 8.0 と 9.0 の英語のページ、NetCOBOL 12.2 の言語リファレンス（1.5.8）にもそれ以上の記述はありません。

`b""` リテラルを数とするかブール値とするかを決める `BINLIT"NUMERIC"` と `BINLIT"BOOLEAN"`（GUID-9B910ADC）は効果がありません。Micro Focus のそのようなリテラルはどちらでも拒否するためです。

`SOURCE-ENCODING`（GUID-8D8BB85B）と `RUNTIME-ENCODING`（GUID-12D27CD2）：ソースはプロジェクトまたは `--encoding` の指定どおりに、UTF-8 のバイト順マークを持つファイルは UTF-8 で読みますが（[input.md](input.md#byte-order-mark)）、英数字データはこれらの指令によるソースのエンコーディングで符号化します：

- 既定は `ANSI`、バイト順マークがあれば UTF です（読み込み時に取り除くため、`run` などのコマンドはファイルを見て確かめます。言語サーバは分かりません）。`RUNTIME-ENCODING` があればその値で、どの UTF も UTF-8 になります。
- 両者が同じなら、リテラルのバイトはファイルのバイトそのままです。
- 異なるとき、またはソースのエンコーディングが分からないときは、英数字リテラルの ASCII 以外の文字を拒否します。変換に関わるシステムのコードページ `ANSI` と `OEM` がここでは分からないためです。ASCII はどれでも同じです。
- `SOURCE-ENCODING` は `ANSI`、`OEM`、`UTF8`、`UTF16` を受け付け、`$SET` にあれば拒否します（そのページが認めていないため）。`RUNTIME-ENCODING` は `ANSI`、`OEM`、`UTF8` を受け付け、最初のプログラムより前に書きます。

#### Micro Focus の FLAG についての補足

マニュアル本文のアイコン付きの規則も、文法が見える構文を許可するものはマークになりました（`tools/mf-manuals/texticon-candidates.sh` が `reference/micro-focus/boxes/texticons.txt` から選び出し、`tools/mf-manuals/texticon-review.tsv` に判断があります）。何かを許可または禁止し、FLAG の方言のどれかを欠く 439 の文のうち、34 を残しました。ANS85 だけに何かを禁止する文は、それを ANS85、ANS85 が表す VS COBOL II、ANS85 を持つ FLAG のすべての方言の制限にします。そのため MF だけ、またはそれを許可する文の方言だけが持ちます。報告するようになったのは次のものです：

- `THAN` の代わりの `THEN`（`OSVS`、`MF`。`START` では `MF` だけ。HRLHLHPDF60A、HRLHLHPDFC05）。
- `= TO`、`> THAN`、`< THAN`（`OSVS`）。
- `END-IF` や `END-SEARCH` とともに使う `NEXT SENTENCE`（`VSC2`、`MF`。HRLHLHPDF90A、HRLHLHPDFC01）。
- 部分参照した `STRING` の受け取り側項目（`MF`、`OS390`。HRLHLHPDFC07）。
- `CORRESPONDING` での部分参照（ANS85 ではない。HRLHLHPDF60U）。
- 2 つの無条件文の間の `THEN` や `AND`（`OSVS`。HRLHLHCPRO01U）。文法は今これを読み飛ばさずに連結語として受け取ります。
- 同じ並びの中で `STOP RUN` の後にある文（`OSVS`、`VSC2`、`MF`。HRLHLHPDFC06）。
- 書き方 1 の `VALUES`（`OSVS`。HRLHLHPDF40R）。
- ほかの句の後の `REDEFINES`（`MF`）と対象を修飾した `REDEFINES`（`OSVS`。HRLHLHPDF40K）。
- `X` 定数（`VSC2`、`MF`）、`Z` と `H` 定数（`MF`）、連結した定数（`ISO2002`、`MF`、`XOPEN`。HRLHLHCLANU01）。
- 見出し部の段落名とプログラム名の後で省略した終止符と、`I-O-CONTROL` の各句の後の終止符（`OSVS`、`VSC2`。HRLHLHPDFX01、HRLHLHPDF20A）。
- プログラム名としての定数（`OSVS`、`VSC2`、`MF`。HRLHLHPDFX02）。
- `END-OF-PAGE` とともに使う `ADVANCING PAGE`（ANS85 ではない。HRLHLHPDFC0E）。
- 環境部の見出しの省略（`MF`。HRLHLHPDF201）。

ほかの文はマークにしません：

- 文法が見える構文を述べていない（作用対象の項類、節やレベルのような文脈、実行時に行うこと、説明）。
- または数である（添え字、修飾語、`AFTER` 指定、`PICTURE` の文字数）。
- または定数や `PICTURE` 文字列の文字の中のこと（整数の符号、奇数個の 16 進数字、通貨記号）か、リスト指令のこと（終止符のない `SKIP1`。構文解析の前に取り除かれます）。
- または、すでに枠からマークされていたもの（省略した部と見出し、正負条件の `ZEROS`、`CALL` の `GIVING` と `OMITTED`）。

アイコンのとおり、`FLAG"ISO2002"` は `X` 定数を報告します。2002 年の規格にはありますが、それについての唯一の文には `VSC2` と `MF` しかありません。

文法だけでは分からないものは、プログラムのほかの部分から判断します：

- `READ` と `START` の分割キー（`RECORD KEY IS K = A B` の `K`。READ 形式 5、START 形式 2）。
- `CALL` が呼び出すプログラムとしての手続きポインタ（GUID-53ED6D97）。
- 添字の中で指標名の `+` または `-` の後にあるデータ名（レベル 78 の定数は除く。HRLHLHCLANU045F002）。
- `FLAG"VSC2"` と `VSC2"3"` または `"4"`（既定）のとき、相対・索引・行順ではないファイルへの `WRITE` の `NOT INVALID KEY` と `END-WRITE`。これらは形式 3 にしかありません（HRLHLHPDFC33IMG。形式 4 ではすべての方言にあります）。
- 見出しを省略した手続き部（HRLHLHPDF602IMG）は、その前の語で報告します。これはプログラムのほかの部分の後にだけ認め、プログラムの終わりまで続きます。固定形式と可変形式では A 領域の語（段落名、節名または `DECLARATIVES`）から始まる場合だけです。そのため、文だけのもの（登録集原文など）はプログラムにならず、前の部が受け付けられなかったものを手続き部として試すこともありません。
- プログラム名の後の注記項、たとえば `PROGRAM-ID. P. THIS IS A COMMENT.`（HRLHLHPDFX05IMG。指令 `PROGID-COMMENT`、HRCDRHCDIR94）は、その最初の語で報告します。注記項は B 領域で `IS`、`AS` や属性の語ではない語から始まり、自由形式では行末まで、またはほかの段落や部を始める語の前まで（自由形式には A 領域がないため）、それ以外では次の A 領域の語の前まで続きます（Net Express 3.1、lrpdfx）。そのため、その後の A 領域の `REPLACE OFF.` は文のままです。
- 機能名は `C01` から `C12` です（HRLHLHPDF205）。
- 添え字としての算術式（`T(I * 2)` など）は報告されます：これらの `FLAG` では関数を定義できない（`REPOSITORY` 段落、プロトタイプ、定義が報告される）ので、`FUNCTION` なしで名前の後に括弧があるものは表です（HRLHLHCLANU045F004）。
- `NUMVAL-F`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F` は `ABS` と同じく報告されます：構文図には枠がありませんが、ページの先頭に `ISO2002`、`ENT`、`MF` の記号があります（Visual COBOL と Enterprise Developer 6.0 から 11.0 の GUID-5166B535、BDDC067E、3BEA678D、65449310）。
- レポートのファイル記述の `LABEL` 句のデータ名は、その枠に `OSVS` の記号しかないので、`VSC2` では報告されます（HRLHLHRWRI01IMG、ここにある 18 版すべてで同じ）。

`FLAG"VSC2"` では `VSC2` のレベルが効きます（HRCDRHCDIR76。Object COBOL 4.1 の cyadir）：

- レベル 1 では、条件指定のない文の明示範囲符を報告します。たとえば `ON SIZE ERROR` のない `END-ADD` です。レベル 1 と 2 では `NOT` 付きの条件指定、`CLASS`、`SYMBOLIC CHARACTERS` も、レベル 1 では `EVALUATE` の `ALSO` も報告します。
- `END-IF`、`END-EVALUATE`、`END-PERFORM`、`END-SEARCH` はどのレベルでも使えます：これらの文が持つのは条件式であり（Net Express 3.1 の lrglos）、`AT END` や `ON SIZE ERROR` を例とする条件指定ではありません。また `IF` の構文図では `END-IF` に `VSC2` のアイコンがあります。
- レベル 4 はレベル 3 と同じです：Object COBOL 4.1 と Server Express 1.0 のそのページがそう述べており、予約語表でも両者の語は同じです。英語のページ（Reuze 6.0d と、ウェブで `VSC2` のレベルを検索して見つけた DOS 版 COBOL のヘルプ）もレベルについて同じことを述べています。

#### プログラムの動作を変えるオプション

| | プログラムの動作を変えるもの |
| --- | --- |
| IBM | `ADV`、`APOST`、`ARITH`、`CURRENCY`、`DEFINE`、`DISPSIGN`、`DYNAM`、`INITIAL`、`INTDATE`、`LP`、`NSYMBOL`、`PGMNAME`、`QUALIFY`、`QUOTE`、`SSRANGE`、`TRUNC`、`VLR`、`ZWB` |
| Micro Focus | 表の下に挙げる指令 ²⁷、およびそれらの `NO` 付きの形 |
| GnuCOBOL | `DYNAMIC` または `EXTERNAL` を伴う `ASSIGN`、`ODOSLIDE` |

²⁷ プログラムの動作を変える Micro Focus の指令：
`ACU-UNDERSCORE`、`ACUCOMMENT`、`ADV`、`ALPHA-LIT-CONT`、`ALPHASTART`、`ALTCOMMENT`、`APOST`、`AREACHECK`、
`ARITHMETIC`、`ASSIGN`、`BYTE-MODE-MOVE`、`CASE`、`CHARSET`、`CHECKDIV`、`CHECKREFMOD`、`COBOL370`、
`COMMAND-LINE-LINKAGE`、`COMP`、`COMP-1`、`COMP-2`、`COMP-5`、`COPYEXT`、`CURRENCY-SIGN`、`DBCS`、`DBCSSOSI`、
`DECLARE`、`DEFAULTBYTE`、`DIALECT`、`DISPLAY`、`DISPLAY-AT`、`DISPLAY-PICU`、`DOSVS`、`DPC-IN-DATA`、
`DPC-IN-SUBSCRIPT`、`DYNAM`、`EBC-COL-SEQ`、`ENTCOBOL`、`EOF-1A`、`EXITPROGRAM`、`EXTINDEX`（レベル 12 まで）、
`FASTINIT`、`FCDCAT`、`FDCLEAR`、`FCDALIGN`、`FILESHARE`、`FOLD-CALL-NAME`、`FP-ROUNDING`、`GNTLITLINKSTD`、
`HOST-NUMCOMPARE`、`HOST-NUMMOVE`、`HOSTCONTZERO`、`IBMCOMP`、`IDENTIFIERLEN`、`IGNOREEXEC`、`INIT-BY-TYPE`、
`INITPTR`、`INTDATE`、`LANGLEVEL`、`LITVAL-SIZE`、`LOCALSOURCEFORMAT`、`MAINFRAME-FLOATING-POINT`、`MAPNAME`、`METHODDEFAULT`、
`MF`、`MFCOMMENT`、`MFSYNC`、`MS`、`MVS`、`NATIVE`、`NORM`、`NSYMBOL`、`NULL-ESCAPE`、`ODOSLIDE`、
`OLDBLANKLINE`、`OLDINDEX`、`OLDNEXTSENTENCE`、`OOCTRL`、`OPTIONAL-FILE`、`OS390`、`OSVS`、`P64`、
`PERFORM-TYPE`、`PROTOTYPE`、`QUOTE`、`RDW`、`RECMODE`、`REMAINDER`、`REPORT-LINE`、`RESTRICT-GOTO`、
`RETRYLOCK`、`RM`、`RM-FILE-ERRORS`、`RTNCODE-SIZE`、`RTNCODE-TYPE`、`RUNTIME-ENCODING`、`SAA`、`SEG`、
`SEQUENTIAL`、`SIGN`、`SIGNDISCARD`、`SORTTYPE`、`SOURCE-ENCODING`、`SOURCETABSTOP`、`SSRANGE`、`STICKY-LINKAGE`、
`STICKY-PERFORM`、`SYNC`、`SYSPUNCH`、`TRACE`、`TRUNC`、`TRUNCALLNAME`（レベル 12 まで）、`TRUNCCALLNAME`、
`TRUNCCOPY`、`VSC2`、`WRITELOCK`、`WRITETHROUGH`、`XOPEN`、`ZEROLENGTHFALSE`、`ZWB`、およびそれらの `NO` 付きの形。

- Micro Focus の `DIALECT"x"` は、その方言のページが挙げている指令を設定します（HRCDRHCDIR2P）。それぞれを単独で指定したかのように扱います。`DIALECT"MF"` と `DIALECT"ANS85"` は受け付けます。ほかの方言は拒否され、そのページの中でサポートされていない最初の指令を示します。`DIALECT"MF"` は指令を既定値に設定しますが、そのページには `NOTRUNCCALLNAME` も `NODPC-IN-SUBSCRIPT` もないため、この二つはそのままになります。`DIALECT"SAA1"` と `"SAA2"` は Visual COBOL と Enterprise Developer にページがありません。Server Express 1.0、2.0、2.2 SP1 の cyadir の一覧（3 つとも同じ）にある指令を設定し、その中に `ODOOSVS` があるので拒否します。
- Micro Focus の `SIGN`（HRCDRHCDIR61）：
  - `SIGN"EBCDIC"` または `SIGN"IBM"` では、分離していないゾーン項目の符号は、DISPLAY 形式の表（HRLHLHCLANU933）のとおり数字の中に入ります。正の数は `{` と `A` から `I`、負の数は `}` と `J` から `R` です（規則 `storage.embedded-sign`）。`NUMERIC` 検査はその位置ではこれらだけを受け付けます。有効な演算符号が必要だからです（HRLHLHPDF60H）。そのため、このとき符号のない数字は数字ではありません。`SIGN"ASCII"` の符号の付いた数字も読めます。ランタイムがそうするとページに書かれているためです。
  - `SIGN"LEADING"`、`"TRAILING"` または `"INCLUDED"`、`"LEADING-SEPARATE"`、`"TRAILING-SEPARATE"` または `"SEPARATE"` は、`SIGN` 句のない項目の符号の位置を決めます。ただし `NUMERIC SIGN` があればそちらに従います（規則 `storage.default-sign`）。
  - `CHARSET"ASCII"` は `SIGN"ASCII"` と `DEFAULTBYTE"32"` を設定します（HRCDRHCDIR1T）。
  - ページは `ncr` と `vax` を完全に説明しています：符号は `EBCDIC` と同じですが、正の `COMP-3` 項目は `x"B"`（`ncr`）、符号なしのものは `x"C"`（`vax`）です。
  - `acu`、`mbp`、`realia` については文字を示していませんが、その文言は ACUCOBOL-GT のオプション `-Dca`、`-Dcb`、`-Dcr` と同じで、ACUCOBOL-GT の Reference Manual（8.1.3、5-69 と 5-70）がそれを示しています：正の数は数字そのもの、負の数は `}` と `J` から `R`（`acu`）、数字に `x"40"` を加えた `@` と `A` から `I`（`mbp`）、または数字に `x"20"` を加えた空白と `!` から `)`（`realia`）です。`acu` では正の `COMP-3` 項目は `x"F"` です。ここではこれらを採用します。
  - ページはランタイムがほかの規則の符号も読むとしていますが、`mbp` は例外です：`ASCII` と `mbp` 以外では `ASCII` の符号も読み、`ncr` 以外では `x"B"` を負の `COMP-3` 符号とします。ページが `ASCII` について述べているとおりです。
  - Java は `ASCII` 以外の符号の規則をすべて拒否します。
- Micro Focus の `CHARSET"EBCDIC"`（HRCDRHCDIR1T。Server Express 2.0 の Programmer's Guide to Writing Programs の 8.11、prnals）：データとリテラルは EBCDIC で、「メインフレームのコンパイラで EBCDIC 環境でコンパイルしたときとまったく同じ」になり、プログラムから出るところでだけ ASCII に変換されます。
  - `DEFAULTBYTE"0"` をすぐに設定するので、`VALUE` のないデータは LOW-VALUE になります。`SIGN"EBCDIC"` と `NATIVE"EBCDIC"` は最後に設定するので、後の指令はそれらを変えません。
  - コードページはデフォルトの `MFCODESET"0437"` のもの、EBCDIC CCSID 37 と PC コードページ 437 です（Visual COBOL 8.0 の HHDATHCONF03）。変換表はそれらの IBM CDRA の表で、パッケージ `002501B5`、ファイル `01B50025.S-RC-D` と `002501B5.S-RC-D`、変種 `S-RC-D`（ラウンドトリップ、CDRA のデフォルト）です。IBM の `cdctables.zip` から取り、2026-12-17 にダウンロードしました（SHA-256 は [reference](../../reference/README.md) と [charset.rs](../../crates/cobaltite-runtime/src/charset.rs) にあります）。
  - 二つの表は互いに逆なので、256 のバイトはすべて変換でき、元どおりに戻ります。0x7F を超える「ASCII」は、マニュアルが挙げるコードページ 437 です（8.11）。
  - ASCII 以外の文字を含むリテラルは拒否します。マニュアルはソースをそのコードページで書くものとしており、UTF-8 のソースのそれらの文字がそのどの文字に当たるかはここではわからないからです。
  - リテラル、表意定数、`VALUE`、そしてランタイムが作るもの（埋めるための空白や数の数字など）は EBCDIC です：`"A"` は `X"C1"`、`SPACE` は `X"40"`、`ZERO` は `X"F0"` です。16 進リテラルはそれが示すバイトそのものです。
  - ゾーン 10 進数の数字は `X"F0"` から `X"F9"` で、符号はメインフレームと同じく数字の中にあります：正の数は `X"C0"` から `X"C9"`、負の数は `X"D0"` から `X"D9"` です（HRLHLHCLANU933）。分離符号は `X"4E"` または `X"60"` です。このとき `SIGN"ASCII"` の符号の付いた数字は読みません。`SIGN` がそう書いているのは ASCII のデータについてだけだからです。
  - 文字はバイトで比較します。つまり EBCDIC の順序で、小文字、大文字、それから数字です（8.11.3）。`ALPHABET … IS NATIVE` はこの順序です。このとき `STANDARD-1`、`STANDARD-2`、`ASCII` は拒否します。
  - `DISPLAY` とリテラル付きの `STOP` は表示するものを ASCII に、`ACCEPT` は受け取ったものを EBCDIC に変換します。数でも同じです。項目の中のプログラム名は `CALL`、`CANCEL`、`SET … TO ENTRY` のときに変換します。リテラルは名前そのものです。
  - 入力の記述がプログラムに与えるものは、すべてのデータと同じく EBCDIC です。`run` でもコンパイルしたプログラムでも同じです。
    - `parm`、`parameters`、存在しないプログラムが `calls` で設定するもの：テキストは変換します。集団項目や編集項目に入れるときも同じで、`rest = "spaces"` は `X"40"` です。
    - 数は `MOVE` と同じように入れます。ゾーン数字は `X"F0"` から `X"F9"` で符号は IBM の形、パック数と 2 進数はそのままです。`{ hex = … }` はバイトそのものです。
    - ASCII 以外の文字を含むテキストは、リテラルと同じく、最初のプログラムが始まる前に拒否します。
  - 行順ファイル、`ADVANCING` で書くファイル、プリンターのレコードはディスク上では ASCII です：`READ` の後で変換し、`WRITE`、`REWRITE`、報告書の行は書く前に変換します（8.11.1）。そのため末尾の空白を省くこと、タブを空白にすること、制御文字の前に NUL を置くことは ASCII のレコードと同じです：`X"05"` は NUL とタブとして書かれます。`FILE STATUS` はすべてのデータと同じく EBCDIC で、ファイル名はリテラルでも項目の中でも ASCII に変換します。
  - 「Both the called and the calling programs must be compiled with the same setting for the CHARSET directive」（8.11.1）。そのため一つの実行の文字集合は一つで、`run` もコンパイルしたプログラムも、両方が混ざったプログラムは拒否します。
  - DISPLAY 形式の表（HRLHLHACHA01）は、`X"C0"` と `X"D0"` を Net Express 3.1、Visual COBOL 8.0 と 11.0、Enterprise Developer 11.0 のマニュアルでは `(` と `)`、Object COBOL 4.1 と Server Express 2.0 のマニュアル（lracha）では `{` と `}` としています。`{` と `}` を採ります：符号の表（HRLHLHCLANU933）がこれらのバイトに示すのはそれで、CDRA も同じです。一方 `(` と `)` は CCSID 37 では `X"4D"` と `X"5D"` です。
  - 索引ファイル：8.11.3 は EBCDIC の順序が影響するところに「writing data to indexed files」を挙げますが、`NATIVE` のページ（Visual COBOL 11.0 の HRCDRHCDIR4I）は「索引ファイルの場合は、キーが常に ASCII 照合順序で並べられています」と書いています。私たちは、`NATIVE` のページは ASCII のデータと `NATIVE"EBCDIC"` のこと、8.11.3 は EBCDIC のデータのことと読みます。どちらでもキーは格納されたバイトの順序で、`CHARSET"EBCDIC"` ではそのバイトが EBCDIC です。ほかのファイルのレコードはそのまま、つまり EBCDIC で保持します：「data accessible to the user (such as file records and Working-Storage) should always appear exactly as on the mainframe」（8.11.1）。
  - `SORT` と `MERGE` は文字をバイトの順序、つまり EBCDIC の順序で、数を値で並べます。レコードを埋めるのは EBCDIC の空白です。
  - 編集項目は ASCII と同じように作ってから変換します：符号、小数点、空白、通貨記号、アスタリスク、挿入文字は EBCDIC で、編集項目からの `MOVE` もそのように読みます。
  - 組み込み関数は同じ ASCII の文字で処理し、EBCDIC の文字を返します（`UPPER-CASE`、`NUMVAL`、`CURRENT-DATE` など）。`ORD`、`CHAR`、`MAX`、`MIN`、`ORD-MAX`、`ORD-MIN` はバイトそのものを EBCDIC の順序で扱います（`ORD("A")` は 194）。`HEX-OF` と `BIT-OF`、`HEX-TO-CHAR` と `BIT-TO-CHAR` の結果も同じです。`NUMVAL-C` の通貨記号はプログラムのもので、リテラルと同じく EBCDIC です。
  - 今のところ理由とともに拒否するもの：national 項目、DBCS 項目（`NATIONAL-OF` と `DISPLAY-OF` も）、プログラムがコマンド ラインを受け取る場合の `COMMAND-LINE-LINKAGE`（変換するかどうかを述べたマニュアルがありません。[証拠](evidence.md#micro-focus-command-line-linkage-with-charsetebcdic)を参照）、Micro Focus による `ACCEPT` と `DISPLAY` の拡張（8.11.2 は EBCDIC のデータではサポートされないとしています）、画面、通信モジュール、`EXEC SQL`、入力の記述を読むか出力に書く `EXEC CICS` のコマンド、`EXEC DLI`、XML と JSON、オブジェクト、デバッグ。`EXEC CICS` のほかのコマンドは EIB とともに EBCDIC で実行します（[CICS](cics.md#charsetebcdic)）。Java は `CHARSET"EBCDIC"` を拒否します。それなしの `NATIVE"EBCDIC"` は、ASCII の文字を EBCDIC の順序で比較することになるので拒否します。`CHARSET"ASCII"` はすぐに `NATIVE"ASCII"` を設定します（HRCDRHCDIR4I）。
  - これを設定する方言（`DIALECT"OSVS"`、`"DOSVS"`、`"VSC21"` から `"VSC24"`、`"COBOL370"` から `"COBOL372"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"BS2000"`）は、ページにある指令を設定し、ほかの `DIALECT` と同じく、そのうちサポートしない最初の指令を理由に拒否します：`DIALECT"OSVS"` では `NOANS85`、`DIALECT"MVS"` では `COBFSTATCONV` です。方言は、そのページの指令がすべてサポートされるときだけ受け付けます（HRCDRHCDIR2P）。一つずつ調べた結果（2026-12-17。options.rs のテスト `micro_focus_dialects_and_what_keeps_them_refused` が一覧を固定）：`ACU`、`ANS85`、`MF` は受け付けます。残りは次の指令で拒否されます（それぞれを拒否する理由と調べたことは下を参照）：
    - 残りでいちばん近い `"VSC23"`、`"VSC24"`、`"COBOL370"` から `"COBOL372"`、`"ENTCOBOL"`、`"OS390"`：`COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD` だけで拒否されます。
    - `"VSC21"` と `"VSC22"`：さらに `NOANS85`。
    - `"OSVS"` と `"DOSVS"`：さらに `NOANS85`、`ODOOSVS`。
    - `"MVS"`：さらに `PERFORM-TYPE"MVS"` と `FLAG"MVS"` での `FLAGAS"S"`。
    - `"ISO2002"`：`NOANS85` と `ISO2002`。
    - `"BS2000"` と `"BS2000-OFFLOAD"`：`NOANS85`、`BS2000`、`ISO2002`、`FLAG"BS2000"` での `FLAGAS"S"`、`SWITCH-TYPE"3"` または `"2"`。
    - `"SAA1"` と `"SAA2"`：`COMS85`、`FLAGCD"W"`、`NESTCALL`、`NOCOBOLDIR`、`ODOOSVS`（`"SAA1"` はさらに `NOANS85`）。
    - `NESTCALL`、`NOCOBOLDIR`、`SWITCH-TYPE"2"` は理由なしに拒否しており、調べていません。どれも、理由があって拒否する指令（`ODOOSVS`、`BS2000`）と一緒にしか出てこないからです。
- Micro Focus の `FDCLEAR`（HRCDRHCDIR35）：プログラムより前に設定すると、`FDCLEAR` または `FDCLEAR"1"` は、`WRITE` のたびにファイルのレコード領域を `DEFAULTBYTE` のバイトで埋めます。ページが除外している `SAME RECORD AREA` のファイルは除きます。最初の `OPEN` の後にも領域をクリアする `FDCLEAR"2"` は拒否します。それがファイルの最初の `OPEN` なのか実行の最初の `OPEN` なのか、ページに書かれていないからです。`FDCLEAR"3"` も拒否します。どのファイルが印刷ファイルなのか書かれていないからです。ここにあるコピーで数字付きのこのページがあるのは Visual COBOL 11.0 だけです。Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1（cyadir）の `FDCLEAR` には数字がなく、印刷ファイルが何かを述べるページもほかにありません。`ASSIGN-PRINTER`（HRCDRHCDIR1E）や `FILETYPE"11"` のメインフレーム印刷ファイル（HRCDRHCDIR37、Object COBOL 4.1 の fhexfh）がそれだとは書かれていません。
- 厳格モードでは、Micro Focus の指令 `COBOL370`、`ENTCOBOL`、`MVS`、`OS390`、`SAA`、`ISO2002`、`BS2000`、`XOPEN` は、予約語一覧表（HRLHLHARES01U005）の列 `C370`、`ENT`、`MVS`、`OS390`、`SAA`、`I2`、`BS`、`XO` の語を予約します。`OSVS`、`DOSVS`、`VSC2` がそれぞれの語を予約するのと同じです。レベルのない `COBOL370` と `SAA` はレベル 2 です（HRCDRHCDIR8L、97）。
  - 対応する `DIALECT` が拒否されるかどうかにかかわらず、予約語はそのページのとおりに設定されます（HRCDRHCDIRB0 から BC）：`DIALECT"MF"` のページには `MVS`、`ISO2002`、`BS2000` がないので、これらはそのままです。
  - `XOPEN` のレベルは 3 と 4 で（HRCDRHCDIR7E）、列 `XO` のレベルは 1 と 2 ですが、この列のどの語も両方のレベルを持ち、Net Express 4.0 のこの列（lrares）にはレベルがないので、レベルは予約語を変えません。`XOPEN` は厳格モードかどうかにかかわらず、すぐに `RTNCODE-SIZE"4"` も設定します（HRCDRHCDIR7E）。3 と 4 以外のレベルは拒否します。
  - `MS` は列 `MS` の語を予約します。`MS` のレベルは 1 と 2 で、列も同じです（33 語はレベル 2 のみ）。レベルのない `MS` は `MS"2"`、`IBM-MS` と `PC1` は `MS"1"` です（Visual COBOL 8.0 の HRCDRHCDIR4H、ここでこのページがあるのはこの版だけ；11.0 の 3L と 52）。
  - `DG` にはレベルがありません（HRCDRHCDIR2O）。
  - これらの列は Visual COBOL と Enterprise Developer 6.0 から 11.0 まで同じです。3.0 から 5.0 には SQL の型名と画面の語がいくつか多くあり、Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 は `MS` の語をすべて `MS2` とし、`DG` の列はありません。`DIALECT` のページはどれも `NOMS`、`NOIBM-MS`、`NOPC1`、`NODG` を持ちます。
  - プログラムを実行するとき `DG` は拒否します。Data General Interactive COBOL 1.3 のために変えること（スイッチ A から Z やファイルのロックなど）をここでは行わないためです（HRLHLHDDGI01）。
  - 厳格モードかどうかにかかわらず、`DG` は語も予約しません。その章がここにあるすべての版でそう述べています（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHDDGI01、Server Express 4.0 SP2 の lhddgi01）。予約語一覧表には Visual COBOL 3.0 から `DG` 列がありますが、ほかの各コードの指令を示す凡例には、ここにあるどの版にも `DG` がありません（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHARES01U005）。Enterprise Developer 2.1 から 2.3、Net Express 3.0 から 5.0、Server Express 2.0 から 4.0 SP2、Object COBOL 4.1 の表にはこの列がありません。したがってこの列は Data General Interactive COBOL の語を示すもので、指令の働きではなく、2 つのページは矛盾しません。
- `MS`、`MS"2"`、`IBM-MS`、`PC1` は `DEFAULTBYTE"0"` と `ACCEPTREFRESH` を設定します（Visual COBOL 8.0 の HRCDRHCDIR4H、Object COBOL 4.1 の cyadir）。ほかの変更は言語リファレンスの Microsoft COBOL の章にあり（HRLHLHDMSO01。Visual COBOL と Enterprise Developer 5.0 から 11.0 で同じ。Net Express 5.0 では lhdmso01）、`run` と `java` は次のように扱います：
  - `COMP` は `DISPLAY` です。4 桁以下で小数のない `COMP-0` は `PIC S9(4) COMP`、それ以外は `DISPLAY` です。5 桁のものはレベル 19 以降とレベルのないとき（`--dialect MF:n`）は `DISPLAY` で、19 未満では拒否します。レベル 12 の本が食い違っているからです（下記）。
  - レジスタ `LIN` と `COL` は `PIC S9(4) COMP` です。位置 `(LIN + 2, COL - 1)` にはレジスタ、名前、整数を書け、それぞれに整数を足したり引いたりできます。
  - 画面の句を持つ `ACCEPT` と `DISPLAY` は集団項目を 1 つの基本項目として扱い、位置がなければカーソルから始めます。画面節の項目は引き続き 1 行 1 桁目から始まります。`ERASE` はカーソルから先を消します。
  - `UPDATE` のない `ACCEPT` は、項目の値ではなく空白でフィールドを始め、終わりにフィールドの内容を項目に入れます。数字や編集のフィールドではそのとき何が入るかを章が述べていないので、`run` は `UPDATE` のないそのような `ACCEPT` を拒否します。`LENGTH-CHECK` は `EMPTY-CHECK` を含みます。
  - `ACCEPTREFRESH` があると（HRCDRHCDIR10）、画面節の画面の `ACCEPT` の前に、`USING` の各項目がそのフィールドに転記され、`TO` だけのフィールドは空白かゼロになります。`FROM` と `TO` の両方を持つフィールドは、ページがどちらを優先するかを述べていないので `run` は拒否します。
  - `MS` の色 0 から 15（8 から 15 は前景で強調、背景で点滅）、`SPECIAL-NAMES` の `PRINTER IS` と `SWITCH-n` は以前から使えます。文字のない `PROMPT` はこれまでどおり空白を表示します。`EXHIBIT`（`MS` での既定は `NAMED`）は Micro Focus では引き続き拒否されます。
  - `UNLOCK` は `LOCKING IS MANUAL` のロック（Server Express 4.0 SP2 の atamso）、つまり実行単位がそのファイルに保持しているすべてのロック（Visual COBOL 11.0 の HRLHLHPDFC0A）を解除します。実行単位は 1 つなので、状態を `00` にするだけです。ファイルは開いていなければならず、そうでなければ実行は終わります。ページにそれ以上の記述がないからです。`UNLOCK` のページは Micro Focus 自体のものなので、`MS` がなくても同じです。
  - `MS"2"`（Microsoft COBOL V2）は `SELECT` と `OPEN` に `LOCKING IS EXCLUSIVE`、`MANUAL`、`AUTOMATIC` を加えます（`NO LOCKING` は `EXCLUSIVE`）。順ファイルには `EXCLUSIVE` しか書けず、ほかの値は報告されます。`READ` の `WAIT`、`START` の `LOCK` と `WAIT` は実行時に何も変えません。ここでは同時に 1 つのプログラムしか動かないので、ロックの種類も何も変えません。
  - 位置も画面の句もない `DISPLAY` と `ACCEPT` はコンソールのままです。端末上では出力は同じです。
  - Server Express 4.0 SP2 の「Language Reference – Additional Topics」第 11 章（`atamso.htm`、日本語）には HRLHLHDMSO01 の規則がありますが、違いが 2 つあります：
    - `S9(5)` までの `COMP-0` を `PIC S9(4) COMP` にしており、そのメッセージ 1213（`emsynt.htm`）も同じですが、同じレベルの英語のページ（Net Express 5.0 と Server Express 4.0 SP2 の lhdmso01）と Visual COBOL 3.0 から 11.0 の HRLHLHDMSO01U906 は `S9(4)` です。そのため 5 桁のものはレベル 19（Visual COBOL 3.0）以降とレベルのないときは `DISPLAY` で、19 未満では拒否します：レベル 12 には両方があり、レベル 13 から 18 と 12 未満についてはそのようなページがここにありません。
    - `LOCKING IS MANUAL` では `UNLOCK` がすべてのロックを解除するとしており、これは実装しました（上記）。
    - `UPDATE` のない数字のフィールド、`FROM` と `TO` の両方、`BACK` と `FORE` については何も述べていません。これらはウェブでも検索し（2026-12-17）、Visual COBOL 2.3 から 6.0 の HRLHLHDMSO01U909、2.3 から 4.0 の HRCDRHCDIR10、3.0 から 9.0 の HRLHLHDMSO01U906 などが見つかりましたが、結論は変わりません（探した記録は [evidence.md](evidence.md#mf-ms-web-search)）。
- Micro Focus は `COLUMNS` を予約せず（HRLHLHARES01U005）、そのレポートライターには `COLUMN NUMBER` しかありません（HRLHLHRWRI0S）。レベル番号の後にあり、整数が続く語は名前とは見なさないので、レポート中の `05 COLUMNS 1 PIC X` は ISO 2002 の列句で、厳格モードが報告し、構文エラーにはなりません；`05 COLUMNS COLUMN 1 PIC X` と `05 COLS COLUMN 1 PIC X` は `COLUMNS` と `COLS` を宣言します。
- Visual COBOL 11.0 は `MFLEVEL` と `MF` を `LANGLEVEL` に、`MFCOMMENT` を `ALTCOMMENT` に、`MFSYNC` を `SYNC` に改名し、`ARITHMETIC`、`COPYSEARCH`、`DIALECT`、`FLAG`、`FP-ROUNDING`、`PERFORM-TYPE`、`SIGN` の値 `"MF"` を `"ROCKET"` に改名しました。古い名前も引き続き使え、同じ動作をします（12.0 の Cumulative Changes 28 ページ "What was new in 11.0"）。新しい名前は古い名前として扱います。`SIGN"MF"` は `SIGN"ASCII"` です（HRCDRHCDIR61）。`FP-ROUNDING` のページ（HRCDRHCDIR8R）には値 `"MF"` がなく、`COPYSEARCH` はサポートしないので、どちらの名前でも拒否されたままです。
- Micro Focus の `CHECKDIV"ACOS"`（HRCDRHCDIR1U。これを挙げているのは Visual COBOL 11.0 のページだけで、Server Express 2.0 と ReUZE 6.0 のページにはなく、ウェブでもそれ以上は見つかりませんでした）：`ON SIZE ERROR` のない `DIVIDE` で除数がゼロのとき、商と剰余は被除数の値になります。`GIVING` のない `DIVIDE ... INTO` は対象（被除数）をそのままにします（規則 `run.division-by-zero = "dividend"`）。`ON SIZE ERROR` があればいつもどおりサイズエラーです。ほかの文（`COMPUTE` や条件など）で `ON SIZE ERROR` がなく、除数がゼロでないリテラルでもない除算は、ページが商と剰余のことしか述べていないため拒否します。
- 12.0 で加わった `CHECKDIV"ILZERO"` は拒否されます：12.0 の `CHECKDIV` のページ（Z6vC1BSsRIsd7rmAXRBZ4A、2026-12-22 取得）もリリースノートも「JVM COBOL コードにコンパイルする場合」だけを述べています（`ON SIZE ERROR` がないときのゼロ除算の結果は 0）。8.0 と 11.0 の `CHECKDIV`（HRCDRHCDIR1U）と `TRUNC`（HRCDRHCDIR73）のページには、これも `TRUNC"ACU"` もありません。
- `TRUNC"ACU"` は `DIALECT"ACU"` と `ACU` が設定する指令（8.0 の GUID-338E190E、11.0 の GUID-04C1CFF2）と 12.0 のノートにしかありません。ノートによれば、12.0 からは `COMP-5` 項目への `MOVE` で数が 10 進で切り捨てられます（Cumulative Changes の 23 ページ）。
  - これは `run.comp-5-moves = "picture"` を設定します：`MOVE`（`MOVE CORRESPONDING` と関数の `MOVE` も）は数を `COMP-5` 項目のピクチャの桁数に切り捨てます。算術演算は切り捨てません。
  - `COMP`、`BINARY`、`COMP-4` に対して何をするかは、Micro Focus のどのページにもありません。切り捨てオプションのない ACUCOBOL-GT は「full ANSI COBOL rules」で、各項目はピクチャまでの数を持ちます（extend 9.2.5、10.0.1、10.5.1 の Truncation Options、BKUSUSCOMPUS2.2.10.1。Visual COBOL 3.0 と 6.0 の GUID-FEFEB219 はオプションを挙げますが、デフォルトは挙げていません）。そこで `run.binary = "picture"` を設定し、`TRUNC"ANSI"` と同じになります。
  - どちらの規則も open です：前者は 12.0 より前はそうではなく、12.0 は 11.0 と同じレベルです。後者は ACUCOBOL-GT から取っただけです。
  - そのような項目と、同じレコードの他の項目への `MOVE` は拒否されます。その項目は他の項目より後に数を受け取るからです。
- `DIALECT"ACU"` が設定する指令のうち（GUID-04C1CFF2）：`COMP1"BINARY"` は `COMP-1` 項目を、ピクチャにかかわらず `S9(4) COMP` にします。「ACUCOBOL-GT と RM/COBOL の動作」です（GUID-45C29E5B。規則 `storage.comp-1 = "s9(4)-comp"`）。`COMP6"1"`、`"2"`、`"3"` は `COMP-6` 項目だけを変えますが（HRCDRHCDIR21）、Micro Focus の `COMP-6` 項目は拒否されます。`DISPLAY"CRT"` のもとでは、`UPON` のない `DISPLAY` は `UPON CRT` と同じになります（GUID-4A9B6F3D）。`DISPLAY"CONSOLE"` までです。そのページは `$SET DISPLAY` をどこに置いてもよいとしていますが、プログラムの中では拒否します。プログラム全体に効く他の指令と同じです。`IDENTIFIERLEN"n"` のもとでは、名前は最初の 30 または 31 文字、あるいは 62 または 128 バイトだけが意味を持ちます（GUID-E0DE015B。デフォルトは 128）。そのため、その後でしか違わない名前は同じものになります：項目、条件、指標、定数、ファイル、段落、節の名前やその他の名前がそれより長ければ、切り詰めずに拒否します。パーサーは任意の長さの語を受け付けるので、デフォルトでは 100 文字の名前も使えます。
- 名前の最大長は規則 `names.length`（文字数）で、パーサーが任意の長さの語を受け付けるため、解析の後で検査します：IBM は 30（「The maximum size of a COBOL user-defined word is 30 bytes」、6.4）、Fujitsu（B1WD-3304-05ENZ0）と 1985 年の規格（IV-5）も 30、Hitachi は 31（拡張仕様編の 24 章、3021-3-605-60）、GnuCOBOL は 63 で、cobc 3.2 で測りました。`-std=ibm`、`mf`、`acu`、`rm`、`gcos`、`mvs`、`bs2000`、`realia` でも同じで、`-std=cobol85` では 30 です。それより長い名前はプログラムの誤りです。Micro Focus では代わりに `IDENTIFIERLEN` が効きます。
- Micro Focus の `ACU-UNDERSCORE`（`DIALECT"ACU"` と `ACU` が設定します）のもとでは、COBOL の語の下線はハイフンです（GUID-EBF6F038）。したがって `WS_A` は `WS-A` で、`WORKING_STORAGE` のような予約語でも同じです。ページは COBOL の語と言っているので、定数と、`EXEC` と `END-EXEC` の間はそのままです。`COPY` の名前も、先に処理されるのでそのままです。設定された所から `NOACU-UNDERSCORE` まで効きます。
- Micro Focus の `ACUCOMMENT`（`DIALECT"ACU"` と `ACU` も設定します）のもとでは、標識領域に `|` のある行は注記行で、自由形式では 1 桁目に `|` のある行です。`$SET` でどこででもオン・オフできます。そのページ（GUID-200F1867、Web 上に Visual COBOL 2.3 から 7.0 のもの。ここでは Enterprise Developer 5.0 から 11.0 と Visual COBOL 5.0 から 11.0 の目次にしかありません）は「lines of code starting with a pipe」とだけ言い、桁を書いていません。ACUCOBOL-GT で `|` があるのはターミナル形式だけで、定数の外のどこででも識別領域、つまり行末までの注記を始めます（8.1.3 の Reference Manual の 2.2.2）。Micro Focus のターミナル形式にはありません（GUID-E09B1605）。ここでは他の注記行と同じく標識領域を取ります。それ以外の場所の `|` は受け付けず、コンパイルに失敗します。
- `REMAINDER"1"`（デフォルト）は「ANSI 85 のアルゴリズム」で剰余を計算し、`REMAINDER"2"` は IBM のコンパイラと同じく、符号付きで十分な桁数を持つ補助商を使います（HRCDRHCDIR96）。`DIVIDE` の規則ではその商は identifier-3 です（HRLHLHPDF80E）。ANSI X3.23-1985 は、それが編集項目のときや `ROUNDED` のときは、identifier-3 と同じ桁数、小数点の位置、符号の有無を持つフィールドに、四捨五入せず切り捨てて入れたものとしています（VI-81）。
  - したがって `"1"` では、`Q PIC 9` の `DIVIDE -7 BY 2 GIVING Q REMAINDER R` は `Q` が 3、`R` が -13、`DIVIDE 100 BY 3` は 3 と 91 になり、`"2"` では -1 と 1 になります。
  - これが規則 `run.remainder`（`"stored-quotient"` または `"whole-quotient"`）で、`ISO1985` は `"stored-quotient"` です。
  - `COMP-5`、`COMP-X`、`TRUNC` なしの `COMP` の商はピクチャより多くの桁を持てるので、`"1"` で `ROUNDED` がなければそのような `DIVIDE` は拒否します。
  - cobc 3.2 は `-std=default`、`ibm`、`mf`、`cobol85` のいずれでも商全体を使い（-7 / 2 を `PIC 9` に入れると `R` は -1）、これまでどおりです。IBM のマニュアルは「the quotient」としか書いていない（Enterprise COBOL 6.4 Language Reference の DIVIDE、338 ページ）ので、IBM で商全体とするのは open です。
- デフォルトの `NOIBMCOMP` のもとでは、Micro Focus の `SYNCHRONIZED` は注釈にすぎません：「When NOIBMCOMP is specified, the SYNCHRONIZED clause is treated as documentary only」（HRLHLHPDF40N。Object COBOL 4.1、Net Express 3.0、Server Express 2.0 の lrpdf4 と、Server Express 4.0 SP2 と Net Express 5.0 の lhpdf40n も同じ）。バイト記憶モードでは効果がありません（Server Express 4.0 SP2 の lhclan）。したがって、どの項目にも遊びバイトは入りません。
  - Visual COBOL と Enterprise Developer 3.0 と 4.0 の日本語の HRLHLHPDF40N は逆のことを言い、日本語の HRLHLHCLANU936 はこの句が語記憶モードを「有効にする」と言いますが、英語では「if word-storage mode is enabled」のときに整列します：どちらも誤訳です。
  - `IBMCOMP` は語記憶モードをオンにします：`COMP` と `COMP-5` の項目は桁数によって 2、4、8 バイトになり（lhclan の表 5、HRLHLHCLANU935）、`COMP-X` の項目は変わらず（HRLHLHCLANU943）、`SYNC` のある項目はレコードの先頭から数えて大きさと同じ境界に置かれます（「S9(5) ... would be aligned to the next nearest 4-byte boundary」、HRLHLHCLANU936）。そのような項目を含む表は各出現が埋められます。HRLHLHCLANU938 の図のとおりで、16 バイトの出現が 2 と 18 から始まり、レコードは 50 バイトです。
  - `IBMCOMP` のもとで `SYNC` のある `POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER`、`INDEX`、`COMP-1`、`COMP-2`、`OBJECT REFERENCE` の項目は不確かで、オフセットを持ちません：ポインターの前には「padding bytes can be generated」（HRLHLHCLANU944、945、GUID-1DBCBAE5）とありますが、何バイトかを書いたページはなく、他のものについては何もありません。
  - `ALIGN"n"` はレベル 01 と 77 の項目をメモリの境界に置くだけなので（HRCDRHCDIR14）、レコードの中のオフセットは変えません。
  - `MFSYNC`（Visual COBOL 11.0 からは `SYNC`）は、`SYNC` のある 2、4、8 バイトの `COMP`、`COMP-X`、`COMP-5` 項目を、その値まで、大きさと同じ境界に置きます：2、4（値がなくても 4）、8 です（HRCDRHCDIR83。このページは Visual COBOL 11.0 にしかありません。デフォルトは `NOMFSYNC`）。他の大きさも、句が注釈にすぎない `NOIBMCOMP` とどう組み合わさるかも書いていないので、これがあるとそれらの項目は不確かです（規則 `storage.sync.binary` と `storage.sync.comp-x` は不明）。`COMP-X` は `NOMFSYNC` まで、他は `IBMCOMP` か `NOIBMCOMP` までです。
  - `DIALECT"ACU"` が設定する `ACUSYNC` は「SYNC 句の有効性を変更し、ACU プログラムで使われる SYNC 句と一致するように」します：集団項目は、その中で最も厳しい `SYNC` 付き項目の境界に合わせられ、その倍数まで埋められるので、`DOUBLE SYNC` の項目を含む集団は常に 8 バイト境界です（Visual COBOL 11.0 の GUID-363C40C7。これが唯一のページ）。用途ごとの境界も、`IBMCOMP` や `REDEFINES` とどう組み合わさるかも書いていないので、これがあると `DISPLAY`、日本語・国別、パック形式以外の `SYNC` 付き項目はすべて不確かです（規則 `storage.sync.groups` は不明）。
  - `crates/cobaltite-semantics/tests/model.rs` のテスト `micro_focus_sync_is_documentary_by_default`、`micro_focus_sync_with_ibmcomp`、`micro_focus_mfsync_is_uncertain`、`micro_focus_acusync_is_uncertain` が、`SYNC` のある各用途のオフセットと長さを示し、`crates/cobaltite-interp/tests/micro_focus.rs` の `synchronized_items` がそれを実行します。
- Micro Focus のアドレスは、その 32 ビット環境と同じく 4 バイトです：`POINTER`、`PROCEDURE-POINTER`（「at least 4 bytes」、HRLHLHCLANU945）、手続きポインターである `PROGRAM-POINTER`（HRLHLHPDF40Q）。
  - `OBJECT REFERENCE` は常に 4 バイト（Visual COBOL と Enterprise Developer 4.0 から 11.0 の HRLHLHPDF40Q、Server Express 4.0 SP2 と Net Express 5.0 の lhpdf40q）、`INDEX` は 4 で、8 になるのは `AMODE"64"` のときだけですが（HRLHLHPDF40Q）、`AMODE"64"` は拒否します。
  - `P64` は COBOL システム用に予約され、64 ビット環境のために設定されるもので（HRCDRHCDIR92）、`POINTER` を 8 バイトにし、`PROCEDURE-POINTER` と `PROGRAM-POINTER` も同じです（「with a mainframe dialect or the P64 directive, 8 bytes」、Visual COBOL と Enterprise Developer 8.0 から 11.0 の HRLHLHCLANU945）。デフォルトの `NOP64` は 4 バイトと `RTNCODE-SIZE"4"` に戻します。
  - `P64` は `RTNCODE-SIZE"8"`、つまり 8 バイトの `RETURN-CODE` もすぐに設定します（HRCDRHCDIR92）。Windows でもそうなるかはバージョンによるので、`P64` のプログラムは次のように実行されます。
    - レベル 16 から 19（`MF:16` から `MF:19`）：どのプラットフォームでも。Enterprise Developer 2.1 から 4.0 と Visual COBOL 3.0、4.0 のページ（HRCDRHCDIR92、HRCDRHCDIR5S）はプラットフォームを挙げていません。
    - レベル 20（`MF:20`）以降と `MF` だけのとき：規則が `platform = "unix"` とするとき。Visual COBOL と Enterprise Developer 5.0 から 11.0 の HRCDRHCDIR5S が「UNIX 環境にのみ該当」とするためです。Windows ではこのページと HRCDRHCDIR92 が食い違い、`platform` がなければどちらが成り立つか分かりません。そのようなプログラムはレイアウトを得ますが実行はせず、メッセージは `P64`、二つのページ、`platform` の設定のしかたを示します。
    - レベル 15 以下：実行しません。下の `RTNCODE-SIZE"8"` を参照。
    - `P64` の後の `RTNCODE-SIZE` が大きさを決めれば実行されます。
    - `P64` が設定する他の指令、`FCD3` と Enterprise Developer 2.1 から 4.0 の `INTLEVEL"5"` は何も変えません。`FCD3` はもともとデフォルトで、`INTLEVEL` は中間コードに関するものです。
    - テスト：`crates/cobaltite-rules/src/options.rs` の `micro_focus_run_time_directives` と、下の `RTNCODE-SIZE"8"` のテスト。
  - `COBOL370` は `PROCEDURE-POINTER` と `PROGRAM-POINTER` を 8 バイトにし（「controls whether 4 or 8 bytes are allocated」、HRLHLHPDF40Q。Server Express 4.0 SP2 と Net Express 5.0 の lhclan、Enterprise Developer 2.1 の HRLHLHCLANU945）、`NOCOBOL370` が元に戻します。
  - 8.0 から 11.0 の HRLHLHCLANU945 は「mainframe dialect」がどれかを書いていません。メインフレームのコンパイラの `DIALECT` の値は、設定する他の指令のためにすべて拒否しており、どれかを受け付けるときにはまずこれを決める必要があります。
  - `FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER`、`THREAD-POINTER` の大きさを書いたマニュアルはここにありません（調べたもの：Object COBOL 4.1、Server Express 2.0 と 4.0 SP2、Net Express 3.0 と 5.0、Visual COBOL と Enterprise Developer 3.0 から 11.0 の言語リファレンス。2026-12-17 に Web でこれらの名前と「Micro Focus」「bytes」、また「P64」と「pointer」で検索。Web 上の新しい HRLHLHCLANU945 は、ポインターと手続きポインターを 32 ビットで 4 バイト、64 ビットで 8 バイトとし、上のものについては何も書いていません）。したがって、それらの項目は不確かです。
  - `crates/cobaltite-semantics/tests/model.rs` のテスト `micro_focus_64_bits` と `micro_focus_cobol370_procedure_pointers`、`crates/cobaltite-rules/src/options.rs` の `micro_focus_run_time_directives` がこれらを固定しています。
- Micro Focus の `COMP2"DECIMAL"`（`DIALECT"ACU"` と `DIALECT"RM"` が設定します）のもとでは、`COMP-2` 項目は 1 バイトに 1 桁を持ち、符号付きならその後に符号のバイトがあります。ACUCOBOL-GT の動作です（GUID-01D331BD、Visual COBOL 8.0。規則 `storage.comp-2 = "decimal"`）。デフォルトの `COMP2"FLOAT"` のもとでは 8 バイトの浮動小数点項目です。
  - そのページは符号がどのバイトかを書いていません。ACUCOBOL-GT では負なら x'0D'、正ならデフォルトの `-Dca` で x'0B'、`-Dcb`、`-Dci`、`-Dcm`、`-Dcn`、`-Dcr` で x'0C' です（8.1.3 の Reference Manual の 5-70。デフォルトは Visual COBOL 8.0 の GUID-B64330E4）。
  - これらのオプションは Micro Focus の `SIGN` の値です：そのページ（HRCDRHCDIR61）は `acu`、`mbp`、`ncr`、`realia`、`vax` について GUID-B64330E4 がオプションについて書くのと同じことを書き、`mbp` では MBP COBOL に COMP-2 がないと言っているので、`SIGN` はこれらの項目に効きます。したがって `DIALECT"ACU"` が設定する `SIGN"ACU"` では x'0B'、それ以外では x'0C' です。`SIGN"VAX"` では、その表に `-Dcv` がないため、これらの項目は拒否します。読むときは x'0D' だけが負です。
  - ACUCOBOL-GT は `SYNC` で 2 進項目だけを整列するので（5.7.1.11）、これらは 1 バイト境界です。
- Micro Focus の `LOCALSOURCEFORMAT`（`ACU` と `DIALECT"ACU"` が設定します。GUID-338E190E）のもとでは、COPY 原文で設定した `SOURCEFORMAT` はその終わりで終わり、それを複写するソースの形式に戻ります（GUID-7E443122、Visual COBOL 8.0、日本語版。最初の本のダウンロードではこのページが漏れていました）。デフォルトは `NOLOCALSOURCEFORMAT` なので、それがなければ COPY 原文で設定した形式はその後も続きます。`$SET` でどこででもオン・オフできます。他の方言は、形式が COPY 原文とともに終わる規格の規則のままです。
- Micro Focus の `ACU` は `DIALECT"ACU"` と `ACUOPT` が設定し、`ACUSYNC`、`ACUCOMMENT`、`ACU-UNDERSCORE`、`LOCALSOURCEFORMAT`、`MFSYNC"8"`、`ALIGN"8 OPT"`、`COMP-5"1"`、`COMP-6"3"`、`DISPLAY"CRT"`、`IDENTIFIERLEN"62"`、`NOMFCOMMENT`、`NORESEQ`、`SIGN"ACU"`、`TRUNC"ACU"` を設定し（Visual COBOL 8.0 の GUID-338E190E）、その章にある ACUCOBOL-GT の拡張を許します（GUID-E09B1605）。そのうち：
  - 表の中の項目の `LENGTH OF` には添字が要らず、自身の添字のない表の `LENGTH OF` は表全体で、12 バイトの 20 回の出現なら 240 です。手続き部でもレベル 78 の定数でも同じです。
  - `H"..."` は `X"..."` と同じです。
  - `B#`、`O#`、`X#`、`H#` は 2 進、8 進、16 進で数を書き、最大 4294967295 です。「符号なしの Long 型整数」になり、それが「ほとんどの場合」32 ビットだからです（それより大きいものは拒否）。`DISPLAY` は 10 進の数字で表示します。
  - これがあると手続き部の浮動小数点リテラルは拒否されます。`USAGE DOUBLE` として保管され（ACUCOBOL-GT 8.1.3 のマニュアルの 2.1.2.1、2-5 ページも同じ）、その値は `0.3E0` のように 10 進の値と違いうるからです。
  - `ACCEPT FROM CENTURY-DATE`、`ACCEPT FROM ENVIRONMENT`、`SET ENVIRONMENT`、`INSPECT ... TRAILING` などその章の他の拡張は、これまでどおり拒否されます。
  - `ACU` の後の `NOACU` は拒否されます。ページがどの指令を戻すか書いていないからです。
- `FP-ROUNDING"COBOL370"`、`"ENTCOBOL"`、`"MVS"`、`"OS390"`、`"OSVS"`、`"VSC2"` では、算術文の送り出し側項目のどれかが浮動小数点数なら受け取り側項目はすべて四捨五入され、`"OSVS"` 以外では受け取り側項目のどれかが浮動小数点数のときもそうなります（HRCDRHCDIR8R）。デフォルトの `NOFP-ROUNDING` と `FP-ROUNDING"ISO2002"` は `ROUNDED` があるときだけ四捨五入します。Micro Focus では `COMP-1` と `COMP-2` での計算は拒否するので、残るのは浮動小数点リテラルです：これらの値では `COMPUTE N = +7.6E0` で `N PIC 999` はページの例のとおり 8 に、なければ 7 になります。`ON SIZE ERROR` の文の中のリテラルは数えません。そのとき `DIVIDE` の剰余が四捨五入されるかどうかはページに書かれていないので、そのようなリテラルを持つ `REMAINDER` は拒否します。
- `ODOOSVS` は拒否し、それを設定する方言（`OSVS`、`DOSVS`）も拒否します。これは、可変長の表を含む集団の長さと、そのような表に続く項目の位置を、参照したときではなく `OCCURS DEPENDING ON` の目的語が変更されたときに求めるようにします（Visual COBOL 11.0 の HRCDRHCDIR8Z、Object COBOL 4.1 と Server Express 2.0 の cyadir）。これらも、Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 の lrpdf4 も、OS/VS COBOL は目的語の現在の値を常に使ったとする Enterprise COBOL 6.4 の Migration Guide（76 ページ）も、どの変更が数えられるのか（集団への `MOVE`、`REDEFINES` を通したもの、`READ`、呼び出したプログラムによるもの）、最初の変更の前の長さが何かを書いていません。ここにある Enterprise Developer 3.0 から 11.0 と Visual COBOL 3.0 から 10.0 には、`OCCURS` のページ（HRLHLHPDF40F）の一行と `DIALECT` の一覧しかありません。
- IBM の方言が設定する `RTNCODE-SIZE"2"` は `RETURN-CODE` を `PIC S9(4) COMP` に、デフォルトの `"4"` は `PIC S9(9) COMP` にします（HRCDRHCDIR5S）。`"8"` は 8 バイトの `PIC S9(18) COMP` にします（Enterprise Developer 2.1 から 11.0 と Visual COBOL 3.0 から 11.0 の同じページ）。インタープリター、コンパイルしたプログラム、Java のいずれでも実行し、Java では `long` です。`RTNCODE-SIZE"2"` と `TRUNC` では 4 桁を、`TRUNC` なしでは 2 バイトに入る値を保持します。`RETURNING` のないプログラムは、システム領域に残した値を呼び出したプログラムに渡すので、`RETURN-CODE` の大きさが異なる二つのプログラムの間の `CALL` は拒否します。そのときバイトの一部が未定義になるか失われるためです。
  - `P64` がなければシステム領域はアドレスと同じく 4 バイトです（HRLHLHPDF804）。8 バイトの `RETURN-CODE` は、そこを 4 バイトの `COMP-5` への `MOVE` として戻るので、上位のバイトは切り捨てられます。
  - レベル 15 以下では `RTNCODE-SIZE"8"` を拒否します。ここにある指令の本はそれを `PIC S9(16) COMP` とするか（Server Express 2.0、2.2 SP1、4.0 SP2 の cyadir）、持たず（Object COBOL 4.1、Server Express 1.0）、レベル 13 から 15 の本はここにありません。
  - Java はインタープリターと同じく、`RETURN-CODE` の大きさが異なるプログラムの間の `CALL` や `INVOKE` を、実行したときに拒否します。実行されない呼び出しは実行を止めません。
  - システムが 8 バイトから何を受け取るか：[semantic-rules.md](semantic-rules.md) の実行ステータスを参照。
  - テスト：`crates/cobaltite-interp/tests/micro_focus.rs` と `crates/cobaltite-java/tests/micro_focus.rs` の `return_code_of_eight_bytes_hrcdrhcdir5s`、後者の `return_codes_of_other_sizes_hrcdrhcdir5s`、`apps/cobaltite-cli/tests/compile` の `return-code-8-mf` と `return-code-8-area-4-mf`。
- Micro Focus の `RTNCODE-TYPE"COMP5"`（Visual COBOL 11.0 の GUID-A34A0AD2）は、`RETURN-CODE` を `RTNCODE-SIZE` が示す大きさの `COMP-5` にします。そのため `RTNCODE-SIZE"2"` では、`TRUNC` があっても 2 バイトに入る値を保持します。`"COMP"` がデフォルトです。ページはネイティブ COBOL だけのものとしているので、Java は `"COMP5"` を拒否します。
- Micro Focus の `SORT-RETURN` は、`RETURN-CODE` の大きさにかかわらず `PIC S9(4) COMP` です。`TRUNC` では 4 桁を、`TRUNC` なしでは 2 バイトに入る値を保持します。インタプリタでもコンパイルしたプログラムでも同じで、Java は `SORT-RETURN` を拒否します。
  - 出典：Visual COBOL 3.0 から 11.0 と Enterprise Developer 2.1 から 11.0 の HRLHLHCLANU020、Net Express 3.0 から 4.0、Mainframe Express 2.5 SP1 と 3.0、Object COBOL 4.1 の lrclan。
  - このページの注 5（`XOPEN`、`RTNCODE-SIZE`、`RTNCODE-TYPE`）は `RETURN-CODE` だけのものです。
  - テスト：`crates/cobaltite-interp/tests/micro_focus.rs` の `sort_return_is_s9_4_comp_hrlhlhclanu020` と、`apps/cobaltite-cli/tests/compile` の `sort-return-mf`。
- `TRUNCCOPY` は `COPY` のコピーブック名をその長さ（8 から 255）に切り詰めます（Visual COBOL 11.0 の HRCDRHCDIR9A、Object COBOL 4.1 の cyadir）。IBM の方言は `TRUNCCOPY"8"` を、その他はデフォルトの `NOTRUNCCOPY` を設定します。フォルダーと拡張子を含みうるリテラルも切り詰めるかどうかはページに書かれていないので、それより長いリテラルを持つ `COPY` は拒否します。Object COBOL 4.1 は `++INCLUDE` の名前も切り詰めます。これは `TRUNCINC` が行います（`LIBRARIAN` と `PANVALET` を参照）。
- `COPYEXT` は、拡張子のない名前に対して `COPY` が順に試す拡張子を指定し、試すのはそれだけです。`""` は拡張子なしを表します（Visual COBOL 11.0 の HRCDRHCDIR27）。拡張子のある名前はそのファイルの名前です。
  - 既定値は Windows では `"cbl,CPY"`、UNIX では `",cbl,cpy"` なので、規則の `platform` から取ります（semantic-rules.md を参照）。それがなければ、たとえば 1 つのフォルダーに `BARE` と `BARE.cpy` があるときのように、両者が別のファイルを取る場合はそのコピーブックを拒否します。
  - `DIALECT` の各方言がこれを設定します：`MF` は `"cbl,CPY,"`（HRCDRHCDIRB7）、IBM の方言は `"CPY,CBL"` です。
  - フォルダーはこれまでと同じで、メイン プログラムのフォルダー（コピーブックがコピーするコピーブックでも同じで、それをコピーするコピーブックのフォルダーではありません）、次にコピーブックのフォルダーです（HHBUCHCOMP0D；Server Express 4.0 SP2 のコンパイラの章 cycomp の 6.6.1「検索順序」）。次の拡張子と次のフォルダーのどちらが先かはどちらのページにも書かれていないので、2 つの順序が別のファイルを取る場合はそのコピーブックを拒否します。
  - OpenESQL の `EXEC SQL INCLUDE` は「COBOL の COPY と同じ」なので（HRDBRHESQL0J）、`COPY` と同じように探します。
  - ほかの方言はまったく同じ名前を先に、次に任意のコピーブックの拡張子を取ります。
- Micro Focus の `SAA`（HRCDRHCDIR97）は、予約語の表がそのレベルに割り当てている語（HRLHLHARES01U005）、たとえば `FORMAT` や `TRANSACTION` を予約します。レベルがなければ `SAA"2"` です。ほかに設定する `DBSPACE` と `DBCS"2"` は DBCS 項目にしか効かず、DBCS 項目は拒否されます。
- `NORM` は `COMP-6"2"`、`SEQUENTIAL"RECORD"`、`TRUNC"ANSI"`、`NOOLDINDEX`、`OPTIONAL-FILE`、`NORETRYLOCK`、`ALIGN"8 OPT"` を設定します（HRCDRHCDIR5R）。ただし方言のページの中では設定しません。そのページは最終的な設定を示しているからです：`ANS85` のページでは `NORM` の前に `NOOPTIONAL-FILE` があります。
- `NOANS85` と `ANS85"SYNTAX"` も拒否します。これらは ANSI'74 のファイル状態を返しますが（HRCDRHCDIR18、Server Express 2.0 の fhmisc）、ANSI'85 で別の状態を持つ条件について、マニュアルが示しているのはわずかだからです：ファイルがないときの 9/013（fhmisc）と、04、05、07 に対する 00（Server Express 2.0 の emfsta）だけで、14 と 35 から 49 は示されていません。`NOANS85` を設定する `DIALECT"ISO2002"` も同じ理由で拒否します。
  - `NOANS85` はほかに 3 つのことを変えますが、これもどのページにも説明がありません：`ALPHABETIC` のテストは小文字を英字としない、`PERFORM` は制御変数を ANSI'74 の順序で設定する、可変長の集団項目への転記はその最大の長さを使わない（HRCDRHCDIR18。Object COBOL 4.1 と Server Express 1.0 から 4.0 SP2 の cyadir も同じ）。
  - `DIALECT"BS2000"` が設定する指令 `ISO2002` も拒否します：そのページ（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR3V。Server Express 4.0 SP2 の cyadir には名前しかない）は、ISO2002 がファイル状態に加える値と、`PROCEDURE DIVISION` と `CALL` の `RETURNING` の動作を挙げるだけで説明せず、言語リファレンスも ISO2002 の構文に印を付けているだけです。
  - 2026-12-17 に調べ直しましたが、それ以上は見つかりませんでした：記録は [evidence.md](evidence.md#mf-noans85-iso2002) にあります。
- Micro Focus の `RM`（HRCDRHCDIR5R）は `COMP-6"1"`、`DISPLAY"CRT"`、`SEQUENTIAL"LINE"`、`NOTRUNC`、`OLDINDEX`、`NOOPTIONAL-FILE`、`RETRYLOCK`、`ALIGN"2 FIXED"` を設定し、符号付きの数値項目の符号は末尾で分離します。
  - `RM"ANSI"` は同じものを設定しますが、`SEQUENTIAL"RECORD"` で、`DISPLAY"CRT"` は設定せず、符号は末尾で分離しません。`NORM` はそれ以前の符号に戻します。
  - `SEQUENTIAL"LINE"` は、編成が順のファイル（明示の有無を問わない）を行順ファイルにします（HRCDRHCDIR5X）。
  - `OLDINDEX` では指標と `USAGE INDEX` 項目は 2 バイトで、符号なしの 2 進の添え字で最大 65535 です。それより長い表の指標は拒否します（HRCDRHCDIR4P）。
  - `RETRYLOCK` と、`RM` が各ファイルについて想定する `LOCK MODE IS AUTOMATIC` は、ほかのプログラムのロックにかかわるもので、`cobaltite run` にはそれが見えません（上のロックの説明を参照）。
  - RM/COBOL の章（Net Express 5.0 の lhdrmf01、Visual COBOL 11.0 の HRLHLHDRMF01）は `RM` についてさらに次を述べています：文字を `USAGE DISPLAY` の数値項目に `MOVE` すると、右詰めで入り、左は空白で埋まります（HRLHLHDRMF01U917、Visual COBOL 8.0 の BKCGCGRMCIS002F002）。ほかの数値項目へは拒否します。ページは `DISPLAY` しか示していないからです。
  - `RM`（`RM"ANSI"` ではなく）では、`EXIT PROGRAM` は呼んだプログラムに戻るとき、このプログラムが開いているファイルを閉じます（HRLHLHDRMF01U912）。`EXTERNAL` ファイルのあるプログラムでは拒否します。ページがそれを閉じるかどうかを述べていないからです。
  - 添え字は検査されませんが（HRLHLHDRMF01U913）、ここでは範囲外の添え字はいずれにせよプログラムを終わらせるので、何も変わりません。データ部の非数字定数は 2047 文字まで書けますが、`RM` がなくても受け付けます。
  - どちらでも `FILE STATUS` はレベル 19（3.0）からは元の状態のままで、レベル 18 までは拒否します：Net Express 5.0 と Enterprise Developer 2.1 は `RM` で状態を RM/COBOL のものに対応させます（lhdrmf01、2.1 の HRLHLHDRMF01U923）が、その表（Server Express 1.0 と 2.0 の fhscod）は `rmstat` を指定した `CONVERTSTATUS` のためのもので、それには `NOANS85` が必要です（fhcnfg）。3.0 から 11.0 の同じページは `FILETYPE"21"`（`DIALECT"RM"` が設定）でそれを示し、ほかの方言では `COBFSTATCONV` か `CONVERTSTATUS` を通してだけです（HRLHLHDRMF01U923、BKCGCGRMSCS003）。そのため `RM` だけでは状態は変わらず、ファイルがなければ 35 です。2.2 と 2.3（レベル 17 と 18）のページはここになく、サイトも提供を拒みました（2026-12-17）。
  - `RM"BEEP"` は拒否します。ページが `RM"ANSI"` も設定するかどうかを述べていないからです。
  - `DIALECT"RM"`（GUID-FFB75D4D）は `RM"ANSI"` を設定しますが、`RM"ANSI"` を直接設定したときの指令は伴いません。これは拒否します：`FILETYPE"21"` などサポートしない指令のほかに、`IBMCOMP` のフラグの一部（ページはどれかを示していない）と、`CALL` の `GIVING` と `RETURNING` のためのフラグを設定するからです。すべてのファイルに設定する `LOCK MODE IS AUTOMATIC` は、`RM` と同じく、ここでは何も変えません。
- Visual COBOL 11.0 の指令のアルファベット順一覧（HRCDRHCDIR0W）の残り 111 の指令は、これまで理由なしに拒否していましたが、それぞれのページから扱いを決めました（2026-12-17。options.rs のテスト `micro_focus_rest_of_the_list` がそれぞれを固定し、既定値は受け付けます）。
  - 実装したもの：`OLDNEXTSENTENCE`（HRCDRHCDIR4Q）で `NEXT SENTENCE` は `CONTINUE` と同じになり、`ALPHASTART"0"`（HRCDRHCDIR15）で `ALPHABET` 句の数は文字を 0 から数え、66 は `B` になります。`OLDBLANKLINE`（HRCDRHCDIR4O）で画面節の `BLANK LINE` は `ERASE EOL` のように項目の右だけを消します。
  - 効果なしで受け付けるもの：ページが .NET または JVM COBOL 専用とする指令（`ILGEN` ほかの `IL` 指令、`JVMGEN`、`JVMCLASSPATH`、`JVMDECIMAL`、`JVMTARGET`、`MANAGED-FNC-PARAM-BY`）の `NO` 形。`NO` なしは拒否します。ここのプログラムはそのようなコードにコンパイルされないためです。オブジェクトコード、中間コード、プログラムを Java から呼ぶクラスのための `FASTLINK`、`FIXOPT`、`INTLEVEL`、`LOCALCOUNT`、`PROGID-INT-NAME`、`JAVA-CALLABLE`。どのみち拒否するものにだけ効く `PRINT-EXT`（ファイル名のない `ASSIGN TO PRINTER`）、`SHARE-OUTDD`（複数のスレッドによる `OUTDD`）、`DISPSIGN`（メインフレームの方言）、`NLS-CURRENCY-LENGTH`（`NLS`）、`OLDSTRMIX`（各国語項目）、`DATA`（`AMODE`）。
  - 理由を付けて拒否するもの：ページがソースに書くことを認めない `WB`、`WB2`、`WB3`、`LNKALIGN`。ファイルから指令を読む `USE`。`"EXTSM"` 以外の `CALLSORT`。`"0"` 以外の `DATACOMPRESS`、`KEYCOMPRESS`、`IDXFORMAT` と、`IXNLSKEY`、`IXNUMKEY`、`LOCKTYPE"1"` と `"2"`、`FCDREG`。ここではファイルをその形やそのブロックとともに保たないためです。`ACTUAL-PARAMS`、`NCHAR"1"`、`JAPANESE"1"`、`OLDCOPY`。ここではソースをそのように読まないためです（`LIBRARIAN`、`PANVALET`、T0226 からの `DIRECTIVES-IN-COMMENTS` は受け付けます。上記参照）。`"0"` と `"1"` 以外の `SYMBSTART`（`"0"` は 2026-12-22 から受け付けます）。`CURRENT-DATE"DDMMYY"`。特殊レジスタ `CURRENT-DATE` をサポートしないためです。CICS のための `CALL-RECOVERY` と `DATA-CONTEXT`。そしてページの説明が足りないか、その動作をここで行わない `CMPR2`、`DE-EDIT"1"`、`DEFAULTCALLS`、`FASTCALL`、`INITCALL`、`INITIAL"2"`、`"ALL"` 以外の `LINKALIAS`、`"4"` を超える、またはアドレスが 8 バイトのときの `LITVAL-SIZE`、`NLS`、`NUMPROC`、`OLDREADINTO`、`PROTECT-LINKAGE`、`SIGN-FIXUP`（`RWHARDPAGE` は T0217 から受け付けます）。
- `HOSTARITHMETIC` はどこでも、`NATIVE-FLOATING-POINT` は最初のプログラムの前で受け付けます（2026-12-22）。
  - `HOSTARITHMETIC`（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR8C。Server Express 4.0 SP2 の cyadir も同じ文）は規則 `run.size-error-decimal = "host-arithmetic"` を設定します（2026-12-22 から）。`ON SIZE ERROR` がないとき、`DISPLAY` や `COMP-3` のターゲットに大きすぎる結果は上位の桁を失い、あるときはターゲットは変わりません。
  - ページが除く場合（浮動小数点のソース、`**` や関数、31 桁を超えるもの）と数字編集のターゲットは、指令がないときと同じく未定義です：そのようなサイズエラーでプログラムは終わります（[semantic-rules.md](semantic-rules.md#micro-focus)）。Micro Focus の `COMP-6` 項目は引き続き拒否します。
  - ページはどこにある `$SET` でもプログラム全体に効くとします：ここではソース全体に効き、最後のものが有効です。
  - `NATIVE-FLOATING-POINT`（HRCDRHCDIRBD）は、`MAINFRAME_FLOATING_POINT` やチューナー `mainframe_floating_point` が何であれ `COMP-1` と `COMP-2` を IEEE にします（HCOMCMFLTPS002、HCOMCMFLTPS007）。ここでの形式は IEEE だけなので、変わるのは、実行のすべてのプログラムがこれを持つとき、それらが 16 進数形式を求めても実行が始まることだけです（下記の実行時の構成を参照）。
  - その「$SET: Initial」により、最初のプログラムより前に限られます。それより後の `$SET` は拒否します。
  - デフォルトは `NONATIVE-FLOATING-POINT` です。Server Express 4.0 SP2、5.0、5.1 の日本語 cyadir は `NATIVE-FLOATING-POINT` と書いていますが、5.1 WrapPack 2 の英語の原文とほかのすべてのページは `NONATIVE` です（[evidence.md](evidence.md#native-floating-point-default)）。
- レベル 12 までのマニュアルだけにある 72 の指令（Object COBOL 4.1 と Server Express 1.0 から 4.0 SP2 の cyadir。options.rs の `MF_LEVELS` を参照）は、それぞれそこにある項目から扱いを決めました（2026-12-17。options.rs のテスト `micro_focus_directives_up_to_level_12` がそれぞれを固定します）。
  - レベル 13 からは、そのレベルの一覧にないものを拒否します：16 から 19 はその製品の指令の一覧によります。これらの一覧には `EDITOR`、`ENSUITE`、`HOSTSIGNS`、`KEEPINT`、`TRUNCALLNAME` が 18 まであり、`FAULTFIND`、`FLAGCD`、`GNTANLZ` が 16 にあります（そこではレベル 12 までと同じに扱います）。13 から 15 はレベル 16 にないもの、20 から 23 はその製品の目次により、最後のレベルは Visual COBOL 11.0 の 430 の指令のページ（HRCDRHCDIR01）のどれにもないためです。`COMS85` は COBCH1895 によります（[communication.md](communication.md) を参照）。
  - レベル 12 まで：実装したもの：`EXTINDEX`（Object COBOL 4.1 の 0107）で `EXTERNAL` レコードの表の指標名も `EXTERNAL` になり、それを持つすべてのプログラムで同じになります（Java は拒否します。そこでは指標はそのプログラムのフィールドだからです）。`TRUNCALLNAME`（Server Express 4.0 SP2 の 0172a）は、後の `TRUNCCALLNAME` と同じく `CALL` が呼ぶ名前を切り詰めます。`FLAGCD` は上で述べました。
  - 効果なしで受け付けるもの：リスト、ビルドとデバッグのためのファイル、16 ビット機のために生成するコードのための指令（`64KPARA`、`64KSECT`、`ASMLIST`、`ASSUME`、`BROWSE`、`CHECKSTACK`、`CHIP`、`DATALIT`、`DEFFILE`、`DEFFILETYPE`、`DLL`、`FAULTFIND`、`FIXING`、`FLAG-CHIP`、`GNTANLZ`、`GNTLEVEL`、`INCLUDE-FILLER`、`KEEP-INT`、`LINKLIB`、`MASM`、`MFSCCS`、`MODEL`、`OPTSIZE`、`OPTSPEED`、`PARAS`、`PROTMODE`、`PUBLICENTRY`、`REALOVL`、`REGPARM`、`SEGCROSS`、`SEGSIZE`、`SHOWSHUFFLE`、`SMALLDD`、`SOURCE-EXT`、`TABLESEGCROSS`、`TARGET`、`TRICKLECHECK`、そして中間コードはもともとこれがあるように比較するので `SIGNCOMPARE`）。ここではもともと認めるものを認める `NESTCALL`、`NESTLOCALSTORAGE`、`MF-OO`（その予約語はそのレベルの文法にあります）、`LINKCOUNT`（Object COBOL 4.1 の 0154、連絡節の項目と `EXTERNAL` 項目の最大数）。そして次に挙げるものの既定値。Personal COBOL for Windows 1.1 のクラスライブラリのソースにある 18 の `$SET` 行（`MFOO`、`LINKCOUNT(n)`、`NOSMALLDD`、`LOCALCOUNT(n)`）は、`--dialect MF:OC4.1` または 12 以下のどのレベルでもこのように受け付け、最後のレベルでは `LOCALCOUNT` 以外を拒否します（テスト `personal_cobol_class_library_directives`）。
  - ソースの外からだけ受け付けるもの：ツール用で、項目が `$SET` に書くことを認めない `ANALYZE`、`EANIM`、`EDITOR`、`GANIM`、`LOGICOPT`、`RNIM`、`STRUCT`、`XNIM`（`$SET` では拒否）。
  - 理由を付けて拒否するもの：CICS の BLL セルの扱いを変える `CICS-CPY`、`CICSOPT`、`CICSOPTIMIZE`。有効でない符号が何になるかを述べない `BADSIGNS` と `HOSTSIGNS`。名前を挙げたプログラムをどう呼ぶかを述べない `CALLADIS`、`CALLMAP`、`CALLMCS`。`POINTER` を再定義する項目を機械のアドレスのバイトに結び付ける `CONVERTPTR` と `RDEFPTR`。内部用だけの `ENSUITE` と `OLDFILEIO`。`IS INITIAL` と `CANCEL` が初期値を設定し直さなくなる `EXPANDDATA` と、`CANCEL` がいつそうしないかを述べない `OBJLITE`。どの動作を変えるかを述べない `ISO2000`（Server Express 2.2 SP1）。各添え字を文のどの転記の後で評価するかを述べない `OLDSTRSUB`。`INDD` と同じ理由の `SYSIN`。そして追加する構文を述べない `EARLY-RELEASE`。
- Micro Focus の `ZEROLENGTHFALSE`（HRCDRHCDIR7G）：長さ 0 の二つの集団の間の比較、および長さ 0 の項目と表意定数の間の比較は、関係の種類を問わずすべて偽になります。
- Micro Focus の `ADV` は "has no effect unless FILETYPE"11" is set" です（Visual COBOL 8.0 と 11.0 の HRCDRHCDIR7J；Object
  COBOL 4.1、Server Express 1.0 と 2.0 の cyadir）。`FILETYPE"11"` は拒否するので、効果のないものとして受け付けます。
- Micro Focus の `AREACHECK`（HRCDRHCDIR8F；Server Express 2.0 の cyadir）：手続き部で A 領域から行を始める語は、前に何があっても段落名または節名とみなされます。そこにあるほかの語は拒否します。ピリオドのない文の後のそのような名前も拒否します。ページはメッセージの重大度が低くなるとしか述べていないからです。指定しないときは、文も A 領域から始められます。
- Micro Focus の `HOST-NUMMOVE` と `HOST-NUMCOMPARE`（HRCDRHCDIR8U、8T）：`USAGE DISPLAY` の数字項目からの `MOVE`、およびそのような項目との比較は、その文字が有効な数値でないときプログラムを停止させます。ページは、そのような転記と比較の「サブセット」についてメインフレームと同じで「100%」ではないとしか述べておらず、同じ文の中でランタイム エラー 163 を避けるとも、メインフレームで S0C7 になる場合にそれを返すとも書いています。Server Express 1.0 と 2.0 は値 `"1"` と `"2"` を挙げていますが、その働きは書いていません。有効な数値は指定しないときと同じく転記・比較されます。比較の算術式の中の項目も含み、関数の引数の中の項目は含みません。Java はそのような比較を拒否します。
- Micro Focus の `PERFORM-TYPE`（HRCDRHCDIR53；Object COBOL 4.1、Server Express 1.0 と 2.0 の cyadir）：`"OSVS"`、`"VSC2"`、`"COBOL370"`、`"ENTCOBOL"`、`"OS390"`、および `"RM"` では、手続きの終わりは、そこで終わってまだ戻っていないどの `PERFORM` からも戻り、最後のものが先です：そのような終わりにはそれぞれバケットがあり、`PERFORM` が格納し、終わりが読み取ってクリアします（HRCDRHCDIR6T）。そのため、内側の `PERFORM` から外側の終わりへの `GO TO` は外側から戻りますが、デフォルトの `"MF"` では先へ進みます。マニュアルが何が起こるかを示していないところでは、プログラムを停止させます：同じ場所で終わる `PERFORM` が二つ（`"RM"` では一つ）より多いとき；`PERFORM` が戻る前に再び実行されたとき（範囲の外へ `GO TO` してまた戻った場合など）；`"RM"` 以外で、節とその最後の段落の `PERFORM` が同時にあるとき。それらの終わりを Server Express 2.0 は同じ場所、Visual COBOL 11.0 は別の場所としています。`DIALECT"MVS"` のページだけが挙げる `PERFORM-TYPE"MVS"`（HRCDRHCDIRB8。Visual COBOL 11.0、Object COBOL 4.1、Server Express 1.0 から 2.2 SP1 の `PERFORM-TYPE` のページにはない）は拒否します。Java は `"MF"` 以外を拒否します。
- Micro Focus の `STICKY-PERFORM`（HRCDRHCDIR6T）：`PERFORM-TYPE"OSVS"` またはそれに類するもの、あるいは `"RM"` では、`EXIT PROGRAM` と `GOBACK` がバケットをクリアしないので、プログラムが戻っていなかったものは次の呼び出しでも残ります。`CANCEL` はそれをクリアします。`PERFORM-TYPE"MF"` では効果がありません。
- Micro Focus の `STICKY-LINKAGE`（HRCDRHCDIR6S）：指定しないときは、呼び出しのたびに、連絡節のうちパラメーターでないレコードのリンクを解除するので、`SET ADDRESS` で与えたアドレスは次の呼び出しではなくなります。`STICKY-LINKAGE"1"` は呼び出された入口点のパラメーターのリンクだけを解除し、ほかはアドレスを保ちます。`USING` 付きの `ENTRY` は拒否するので、それは見出しのパラメーターです。呼び出しが渡さないパラメーターのリンクも解除しない `STICKY-LINKAGE"2"` は、初期状態のとき以外はすべてのリンクを保ちます（「実行時の指令、第 2 弾」を参照）。Java は、呼び出されるプログラムの中でリンクを解除されるレコードを拒否します。
- Micro Focus の `BYTE-MODE-MOVE`（HRCDRHCDIR8G）：英数字項目または集団から、その中で、その先頭より後ろから始まる項目への `MOVE` は、1 バイトずつ転記するので、転記したものがまた転記されます：`MOVE X(1:5) TO X(2:5)` は `X` 全体をその最初の文字にします。指定しないとき（デフォルト）は、一度に複数のバイトを転記し、その数はシステムによるので、そのような `MOVE` はプログラムを止めます。右寄せの項目へのものと、そのような受け取り側の後にさらに受け取り側があるものも止めます。それらが送り出し側の元の内容を受け取るのか、そのときの内容を受け取るのか分からないからです。ほかの方言は、転記する前に送り出し側を取っておきます。Java は、項目が重なり得るそのような転記を拒否します。
- Micro Focus の `NODYNAM`（HRCDRHCDIR8O）：`CANCEL` は、リテラルで呼び出されたプログラムにも項目で呼び出されたプログラムにも、何もしません。
- Micro Focus の `MAPNAME`（HRCDRHCDIR8X）：一番外側のプログラムの名前と、リテラルによる `CALL` の名前を 8 文字に切り詰め、先頭の数字を英字にし（`0` は `J`、`1` から `9` は `A` から `I`）、各ハイフンを `0` にします。ほかのプログラムの中にあるプログラムの名前は変えないので、名前がこれで変わり、しかもそのようなプログラムの名前である `CALL` は拒否します。名前がこれで変わる `CANCEL` と `SET ... TO ENTRY`（そのページは何も述べていません）、およびこれで同じ名前になる一番外側のプログラム 2 つも拒否します。一番外側のプログラムにだけある `ENTRY` の名前も変えます。このページはネイティブ COBOL でのみサポートとしているので、`cobaltite java` は拒否します。
- Micro Focus の `HOSTCONTZERO`（HRCDRHCDIRCT）：`RECORD CONTAINS 0` では、レコードの長さは Enterprise Server のカタログから取られるので、これを指定するとそのようなファイルは拒否します。
- Micro Focus の `RDW`（HRCDRHCDIR95）：ファイルのレコード領域の前の 4 バイトに、`READ` で得たレコードの長さが入ります。ここではそれを保ちません：そこに届く添え字（0 以下）は、範囲外のどの添え字とも同じくプログラムを終わらせ、これを指定するとポインターを上下に動かせません。ポインターがそこを指すことがあり得るからです。
- Micro Focus の `EXITPROGRAM"GOBACK"`（GUID-4C982429）：`EXIT PROGRAM` は `GOBACK` と同じになり、`GOBACK` は呼び出されたプログラムでは `EXIT PROGRAM` と同じなので（HRLHLHPDF908）、違うのはメインプログラムだけです。そこでは次の文に進まず、実行を終えます（`RETURNING` があっても同じ）。`RM` では、呼び出されたプログラムはこれまでどおりファイルを閉じます。
- Micro Focus の `RESTRICT-GOTO`（GUID-52D8FC04）：自分のいるセクションの外の段落やセクションへの `GO TO` はエラーです。
- Micro Focus の `INIT-BY-TYPE`（GUID-FC6FFD2F）：作業場所節の項目のうち、`VALUE` がなく、`EXTERNAL` でもなく、`REDEFINES` の下にもないものは、型に応じた値を持ちます。英字・英数字・編集項目は空白、数字編集項目は `OSVS`（`DIALECT"OSVS"` が設定する）ではゼロ、数字項目はゼロ、ポインターとオブジェクト参照は null、その表の指標名は 1 です。これがあるとき、`VALUE` のない `USAGE INDEX` 項目は拒否します。ページ（"index items are initialized to the value 1"、Visual COBOL 2.3 と 4.0 も同じ）は、それらを指すのかを述べていないからです。
- Micro Focus の `RM-FILE-ERRORS"1"`（GUID-E8684D0C）：ファイル状態の 1 桁目が 2 より大きいとき、ファイルに `FILE STATUS` があっても実行を終えます。ただし、そのために宣言手続きが実行される場合は除きます。`"2"` は無効キー（状態 `2x`）でもそうします。ただし、文に `INVALID KEY` 指定があれば除きます。どちらでもファイルの終わりはエラーではありません。`EXTERNAL` のファイルはこれが一致しなければなりません。既定の `NORM-FILE-ERRORS` で元に戻ります。数のない `RM-FILE-ERRORS` は、そのとき何をするかをページが述べていないため拒否します。
- Micro Focus の `SIGNDISCARD`（GUID-FC4EC52A、Visual COBOL 8.0 も同じ。ウェブにもそれ以上の記述なし）：`USAGE DISPLAY` の符号付き数字項目を集団項目に `MOVE` するとき、集団を英数字項目として扱います。そのため数字は符号なしで左詰めになり、空白で埋められます。小数部のある数は英数字項目と同じく拒否します。これがないときはバイトを符号ごとそのまま転記します。
- Micro Focus の `COMMAND-LINE-LINKAGE`（GUID-5C6BEF2F。実行時チューナー `command_line_linkage`、HRRTRHRTCF05 より指令が優先）：実行の最初のプログラムは、コマンド ラインを唯一のパラメーターとして受け取ります。そこの例と同じです。
  - まず `PIC 9(4) COMP` のような 2 バイトの長さ、次にテキストで、テキストはプログラム名の後の引数を空白 1 つずつで区切ったもの、つまり `ACCEPT ... FROM COMMAND-LINE` が受け取るものです。それ以上のバイトはありません。例の `PIC X(256)` が埋まるとはページに書かれていないため、テキストを越える項目は入力記述の `parm` と同じく拒否します。
  - パラメーターのない最初のプログラムは何も受け取りません。パラメーターが複数あるとき、それが `BY VALUE` のとき、記述に `parm` か `parameters` があるとき、CICS か IMS のときは、メッセージを出して実行を終えます。
  - ほかのプログラムから呼ばれるプログラムは、指令がないときと同じです。指令のページによると、実行単位の最上位プログラムにだけ有効だからです。
  - Java ではパラメーターのあるプログラムを最初に実行しないため、翻訳で拒否します。
  - ページはこのパラメーターを例でしか示していません。テキストにプログラム名が含まれるかどうか、引数をどう区切るかは書かれておらず、`ACCEPT ... FROM COMMAND-LINE` に合わせています。`command_line_linkage` のページ（HRRTRHRTCF05。`reference/micro-focus/` に Visual COBOL 3.0 から 11.0 と Enterprise Developer 5.0 から 11.0 の日本語版があります）も同じ構造を示し、テキストは渡される実際の引数だとしか言っておらず、どちらの問いにも答えていません。
- Micro Focus の .NET と JVM のコード用の指令（Visual COBOL 11.0 の HRCDRHCDIR01）は扱いません。Cobaltite はそのようなコードを生成しないためです。ほかの指令はすべて、ここに規則があるか、[options.rs](../../crates/cobaltite-rules/src/options.rs) の一覧によって受け付け、拒否、または効果なしになります。
- Micro Focus の `DECLARE"1"`（GUID-7A717371。`DECLARE` 文は GUID-E7356F19）：`DECLARE` の項目は局所記憶節に置かれ、節や段落に入るたびに前の内容を保ちます。そのため `PERFORM` の後に実行前の値へ戻すことはしません。既定の `DECLARE"2"` では入るたびに新たに割り当て、値のない項目の内容はそのとき未定義です。ページによると `DECLARE"1"` はパラメーター化セクションを含むプログラムではサポートされないため、そこでは拒否します。1 と 2 以外の値も拒否します。
- Micro Focus の `EOF-1A`（GUID-F58A04C3）：文字 x"1A" でソース ファイルが終わり、その後ろ（その行の行末を除く）は読みません。コピーファイルの中では `COPY` の後からソースを読み続けます。`NOEOF-1A` では普通の文字として扱います。どちらが既定かは、ページのとおりプラットフォームによります：Windows では `EOF-1A`、UNIX では `NOEOF-1A` です。プラットフォームは規則のもので（`platform = "windows"` または `"unix"`）、ソースを読むコンピューターではありません。わからないときは、ソースを終わらせる x"1A" のあるプログラムは実行しません。ソースがどこで終わるかがわからないためです。x"00" x"1A" は文字 x"1A" で（`NULL-ESCAPE`）、ファイルの末尾でも同じです（Object COBOL 4.1 の fhfile、30.2.1.1："except when preceded by a null character"）。そのため Micro Focus のソースは末尾の x"1A" を残して読みます。ほかの方言のソースは、x"1A" だけの行であってもそれを除いて読みます。
- Micro Focus の `NULL-ESCAPE`（GUID-4B78F3D5、既定）：文字 x"00" は後ろの制御文字を表し、その文字をそのまま使います。そのため `EOF-1A` があっても x"00" x"1A" は文字 x"1A" です。ページには印字できない文字をエスケープするとしか書かれていないため、x"00" の後ろが印字できる文字、タブ、行末のときはサポートしません。それを含むプログラムは実行しません。`NONULL-ESCAPE` では x"00" は普通の文字で、ほかの方言と同じです。どちらの指令も（`EOF-1A` も）どこにでも書け、ソースの外からも指定できます。
- Micro Focus の `SEQUENTIAL"ADVANCING"`（HRCDRHCDIR5X）は、編成が順編成のファイル（明記の有無を問わない）を `LINE ADVANCING FILE`（HRLHLHPDF209）と同じ行送りファイルにします。プリンター用のファイルです。形式は Net Express 3.1 の fhorgs にあるプリンター順ファイルのもので、`OPEN` は復帰文字を書き、`WRITE` は末尾の空白を除いたレコードとその後の復帰文字を書きます。改行（`PAGE` では改ページ）は `AFTER` ではレコードの前に、`BEFORE` では後に書きます。`ADVANCING` がなければ `AFTER ADVANCING 1 LINE` です（HRLHLHPDF209）。このようなファイルは "should not be opened for INPUT or I/O" とあるため `OPEN INPUT` と `I-O` は拒否し、一緒に使ったときの動作を書いたページがないため `GIVING`、`LINAGE`、`REPORT`、`NOADV` も拒否します。`SEQUENTIAL"ANSI"` は拒否します。Object COBOL 4.1、Server Express 1.0 から 4.0 SP2、Visual COBOL 11.0 の指令の本は "ANSI-conforming RECORD SEQUENTIAL" と呼ぶだけで、ここにあるファイル処理の本にもウェブ（その語句と `SEQUENTIAL"ANSI"` で検索、2026-12-17）にもそれ以上の記述はありません。
- Micro Focus の `PROGID-COMMENT`（HRCDRHCDIR94）は、`PROGRAM-ID` を書き方 2（`AS` と属性があるもの）ではなく書き方 1（プログラム名の後に注記項目があるもの）にします（Enterprise Developer 11.0 の HRLHLHPDFX02）。したがって厳格モードでは、これがないとき（デフォルト）は注記項目を、あるときは `AS` と属性を報告します。`FLAG` はどの場合も注記項目を報告します。`ASSIGN-PRINTER`（HRCDRHCDIR1E）と `"0"` 以外の `FILETYPE`（HRCDRHCDIR37）は拒否します。ファイル名のない `ASSIGN TO PRINTER` の書き込み先も、ほかの形式のファイルも、ここでは扱わないためです。
- Micro Focus の `DEFAULTBYTE"n"`（HRCDRHCDIR2L）：作業場所節の `VALUE` のない各バイト（任意の `USAGE` の数字と指標も含む）と、`FDCLEAR` があるときの `WRITE` 後のレコード領域の各バイトは、バイト `n`（0 から 254）をそのまま使います。データの文字セットには関係しません。ページは EBCDIC の空白に `DEFAULTBYTE"64"` を挙げています。既定は `DEFAULTBYTE"32"` で、`"0"` ではデータは `LOW-VALUES` になります。規則 `run.data-without-value` はこのバイトを数値として受け付けます。
- Micro Focus の `DISPLAY-AT"fore back"`（GUID-3EEF8A6D）：`AT`（または位置を指定する他の指定）があり、`FOREGROUND-COLOR` も `BACKGROUND-COLOR` もない `DISPLAY` と `ACCEPT` は、この 2 つの色（0 から 15）を取ります。両方を指定したものはそのままです。位置のない文と画面節の項目は変わりません。片方だけを指定したものは、そのとき他方を指令から取るのかをページが述べていないため拒否します。既定の `NODISPLAY-AT` で元に戻ります。
- Micro Focus で効果なしとして受け付けるもの：
  - `GNTLITLINKSTD`（32 ビット x86 の `.gnt` ファイルでの呼び出し規約 8、GUID-941DC9BB、HRCDRHCDIR0H）。
  - `FCDALIGN`（`SYSIN`、`SYSOUT`、`SYSPUNCH` の FCD の境界合わせ、GUID-333747C2）。
  - デフォルトの `EBC-COL-SEQ"1"` と `SORTTYPE"DFSORT"`（GUID-AFB39961、GUID-F509BF2B）。
  - `RELAXED` と `OPTIONAL` の `PROTOTYPE`（重大度は問わない、HRCDRHCDIR7K）。
  - `DISPLAY-PICU`（GUID-D7ABC936、8.0 から）。Micro Focus に 6.0 からある `PIC U` 項目は拒否するため（[そこ](#utf-8-items-of-micro-focus)を参照）。
  - デフォルトの `METHODDEFAULT"reference"`、`NOCHECKREFMOD`、`NOMAINFRAME-FLOATING-POINT`、`NOFCDCAT`。
  - `AUTOLOCK`、`WRITELOCK`、およびその 2 つを合わせた `FILESHARE`（HRCDRHCDIR1F、HRCDRHCDIR7C、HRCDRHCDIR36）が変えるのは他のプログラムから見えるロックで、`cobaltite run` はそれを見ません（上のロックの項を参照）。
  - `WRITETHROUGH`（HRCDRHCDIR7D）はシステムのバッファーを通さずに書き込み、それはクラッシュのときにしか分かりません。
  - `P64` と `NOP64` は受け付けます（上の Micro Focus のアドレスを参照）。
- 拒否するもの：
  - `EBC-COL-SEQ"2"`（`MFCODESET` が設定するコードセット表の順序）。
  - `SORTTYPE"SYNCSORT"`（ページは名前しか述べていない）。
  - `METHODDEFAULT"value"`、`CHECKREFMOD`、`MAINFRAME-FLOATING-POINT`（ページによれば JVM COBOL 専用）。
  - `FCDCAT`（GUID-9803B53C。Enterprise Server のカタログを使う）。
  - `PROTOTYPE` のほかの値（ここでは呼び出しを呼び出しプロトタイプと照合しない）。
- Micro Focus の `ZWB` は、`HOST-NUMCOMPARE` が適用される比較を符号なしの項目のものに狭めるだけで（Server Express 2.0 の cyadir。Visual COBOL 11.0 はユーザーが使用するものではないとだけ述べています、HRCDRHCDIR9B）、`HOST-NUMCOMPARE` は適用され得るどの比較でもプログラムを止めるので、`ZWB` は効果なしで受け付けます。`SYSPUNCH"n"`（HRCDRHCDIR7I）は `SYSPUNCH` のレコード長にすぎず、`DISPLAY UPON SYSPUNCH` は拒否するので、これも効果なしで受け付けます。
- Micro Focus で拒否するもの：`COBFSTATCONV`（HRCDRHCDIR1W。Server Express 2.0 と Object COBOL 4.1 の cyadir）。環境変数 `COBFSTATCONV` が指す、ファイル状態を変換するモジュールを呼び出さないからです。`HOSTFD`（HRCDRHCDIR8S）。ファイルのレコード領域はファイルが開いている間しか存在せず、それ以外のときに使うとエラーになる「可能性がある」のに、ここではそれを追跡しないからです。`ACCEPT` と `DISPLAY` にファイルを読み書きさせる `INDD` と `OUTDD`（HRCDRHCDIR3O、4Z。Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir）。ファイルをいつ開いて閉じるのか、レコードに収まらないものやファイルの終わりでどうなるのかを、どの版も述べていないからです。
- Micro Focus の `ARITHMETIC"VSC2"`、`"ENTCOBOL"`、`"OS390"`（日本語版 Visual COBOL 8.0 の HRCDRHCDIR1A、英語版 Enterprise Developer 2.1 の HRLHLPDF603S005（以下で引用）と日本語版 Visual COBOL 8.0 の同じページ）：メインフレームの中間結果です。`"VSC2"` では Enterprise COBOL の `ARITH(COMPAT)`、つまり「the same results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1」（その 6.4 の移行ガイドの表 24）、ほかの 2 つでは `ARITH(EXTEND)` と同じ 31 桁のものです。小数点の前か後が 18 桁を超える中間結果と浮動小数点の中間結果は、Micro Focus がメインフレームのように切り捨てなくなるので、これらの指令ではそのような式を拒否します。
- Micro Focus の `ARITHMETIC"OSVS"`：OS/VS COBOL の中間結果です（`run.arithmetic = "os-vs"`）。Enterprise Developer 2.1 の HRLHLPDF603S005 は、規則は「are documented in appendices of the IBM VS COBOL for OS/VS manual」と述べています。IBM VS COBOL for OS/VS Release 2.4、GC26-3857-3（1983）の付録 D「Intermediate Results」、419 から 421 ページです。付録が述べていないことは拒否します。cobaltite-interp の `micro_focus.rs` のテスト `os_vs_arithmetic` が以下の各点を固定しています。
  - 小数点の前の桁数：中間結果が取りうる最大値の桁数です。データ項目はその PICTURE の値（9V99 なら 9.99）、リテラルはそれ自身の値、除数は 0 でない最小の値で数えます（420 ページ）。そのため `L PIC 9(18)` で `L * 1` は 18 桁で、VS COBOL II では 19 桁になります。
  - 小数点の後の桁数：`+` と `-` では d1 と d2 の大きいほう、`*` では d1 + d2、`/` では dmax、整数リテラル n による `**` では d1 × n です（420 ページ）。VS COBOL II では商は d1 − d2 が dmax より大きければ d1 − d2 桁の小数を持ちます。
  - 図 105（421 ページ）は VS COBOL II と同じく 30 桁に切り捨てます。スキャンのテキスト層では図が崩れているので、ページの画像で読みました。
  - 最後の演算は受け取り側に直接格納します。420 ページの例の「ADD ir5 TO ir1 yielding Y」のとおりです。受け取り側が複数ある場合と、ない場合（条件）は、これも中間結果になります。受け取り側への格納は中間結果ではないので、図 105 もその 30 桁も適用されません。
  - オペランドが 1 組だけの文は “when the TRUNC option is specified for COMPUTATIONAL items” のとき中間結果を生じます（419 ページ）。テスト `os_vs_single_pair` がこれを固定します。
    - TRUNC は COMPUTATIONAL（2 進）の受け取りフィールドに格納する値を PICTURE に切ります（67 ページ）。Micro Focus の既定値 `TRUNC"ANSI"` も `COMP` 項目に対して同じです。そこで、そのような項目へのオペランド 1 組は上の規則で中間結果として計算します。
    - 別の受け取り側への `COMP` オペランドも当てはまるかは、419 ページは述べていません。両方の読み方で同じ値を格納する場合だけ実行し、そうでなければ拒否します。
    - そのような項目を商とする `REMAINDER` 付きの `DIVIDE` は、中間結果なら別の値を格納する場合に拒否します。商は剰余とともに受け取り側に対して計算するからです。中間結果の桁が商の受け取り側と違う場合も拒否します。剰余は受け取り側に切った商から計算し（170 ページ）、中間結果ならどの商を使うかは書かれていないからです。
    - オペランドの組は文で数えます。`B ** 3` は積として計算しますが 1 組です。
  - `"VSC2"` と同じく、小数点の前か後が 18 桁を超えるものと浮動小数点は拒否します（HRLHLPDF603S005）。受け取り側への格納（中間結果ではない）についても、Micro Focus が 18 桁を超えてどう計算するかはこのページに書かれていません。
  - 付録がどうなるかを述べていないので拒否するもの：図 105 が小数点の前の桁を切ること。小数点の前の桁数が確定しないときに図 105 が小数を切ること、つまり減算や符号付きの数の加算の後（最大値の和か、結果が取りうる最大値か）や、`ROUNDED` が加える「may」の整数 1 桁があるとき（419 ページ）。`ROUNDED` の小数 1 桁を dmax に数えると中間結果が変わる場合の `ROUNDED`。1 から 30 の整数リテラル以外を指数とする `**`（420 ページはそのべき乗の小数を dmax 桁としますが、値の計算方法を述べていません）。組み込み関数と、演算を含むその引数（OS/VS COBOL には組み込み関数がありません）。`COMP-5` など、PICTURE より多くの桁を持てる項目。浮動小数点の受け取り側への式。
  - Enterprise COBOL 6.4 の Migration Guide は、`MULTIPLY` と `DIVIDE` の `ON SIZE ERROR` が中間結果にも効いたことを加えています。ここでは大きすぎる中間結果は生じません。図 105 が小数点の前の桁を切る場合は拒否するからです。
  - Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir は「Truncate according to the rules of OS/VS COBOL」とだけ述べています。
  - HRLHLPDF603S005 が挙げるもう 1 冊、COBOL for OS/390 & VM 2.2 Programming Guide（SC26-9049-05、付録 A、559 から 567 ページ）は COBOL/370 以降の規則、つまり `"VSC2"`、`"ENTCOBOL"`、`"OS390"` の規則を示しており、OS/VS COBOL については何も述べていません。
- Micro Focus の `NOSEG`（HRCDRHCDIR5V）：すべてのセグメント番号を 0 とみなすので、独立セグメントはなく、セグメント内の `ALTER` は変えたままになります（`run.independent-segments = "as-left"`）。
- Micro Focus の `TRACE`（HRCDRHCDIR71）：`NOTRACE`（デフォルト）では `READY TRACE` と `RESET TRACE` は何もしません。`TRACE` では拒否します。段落と節の名前をどう表示するかをページが述べていないからです。
- Micro Focus の `REPORT-LINE"n"`（HRCDRHCDIR5M）：報告書の 1 行は `n` 文字まで、デフォルトは 256 です。それより長い行は拒否します。どうなるかを述べるマニュアルがないからです。`PAGE LIMIT` のない報告書で報告書見出しに `NEXT PAGE` があるものは、Micro Focus では拒否します。ページをその限度まで空行で埋めるからです。
- Micro Focus の `RECMODE"OSVS"`、`"VSC21"`、`"VSC22"`（Visual COBOL 8.0 の HRCDRHCDIR5H）：ファイルのレコードが固定長になるのは、すべてのレコードが同じ長さで記述されている場合だけです。`RECORD CONTAINS n` は、`RECMODE"COBOL370"` などのように固定長にはしません（`run.files.record-contains = "by-records"`）。`RECMODE"RMCOBOL"` も同じで、さらに `RECORD CONTAINS` の範囲は、すべてのレコードが同じ長さで記述されていてもレコードを可変にします（`"by-records-or-range"`）。`RECMODE"V"` では、`RECORDING MODE F` で固定にしない限り、すべての順編成ファイルのレコードは可変で、長さがファイルに入ります（`"variable"`）。
- 変えるものを文法が持っているので、効果なしとして受け付けるもの：`OSVS`、`DOSVS`、`MVS`、`OS390`、`ENTCOBOL`、`COBOL370"n"` はそれらのコンパイラの語を予約し、そのページはデフォルトの `DBSPACE` と `DBCS"3"` のほかに何も挙げていません（HRCDRHCDIR4Y、8N、8Y、91、9D、8L）。ただし `COBOL370` は、さらに `PROCEDURE-POINTER` の項目を 8 バイトにします（上の Micro Focus のアドレスを参照）。`VSC2"n"` は VS COBOL II の語を予約し、`"1"` と `"2"` ではそのリリース 1.0 と 2.0 にない構文を取り除きます（HRCDRHCDIR76）。`DBCS"n"` と `DBCSSOSI`（HRCDRHCDIR2I、8M）は DBCS リテラルとデータ項目の書き方を述べるだけで、それらは Micro Focus では拒否します。
- Micro Focus で拒否するもの：`BS2000`（HRCDRHCDIR1K。Server Express 2.0 と 2.2 SP1 の cyadir も同じ）。そのページはコンパイラの特定の機能を変えると述べるだけで、どれかを述べていないからです。「Siemens BS2000 COBOL Syntax Support」（Server Express 4.0 SP2 と Net Express 5.0 の lhdsni01）は、これで動作が変わる構文を挙げていますが、ここでは支援しておらず、残りは Siemens のマニュアルに譲っています。`SWITCH-TYPE"3"`（HRCDRHCDIR6V）。BS2000 COBOL のスイッチ `TSW-n` と `USW-n` のためのもので、BS2000 のランタイム アドオンが必要で、それを説明するマニュアルがないからです。
- 2026-12-17 に、ここのマニュアルでは説明が足りないために拒否している Micro Focus の指令（`COBFSTATCONV`、`HOSTFD`、`INDD`、`OUTDD`、`BS2000`、`SWITCH-TYPE"3"`、`ARITHMETIC"OSVS"`、`PERFORM-TYPE"MVS"`、`RTNCODE-TYPE`、`DPC-IN-DATA`）をウェブで検索しました。どこをどの語で探したかの記録は [evidence.md](evidence.md#mf-refused-directives-web) にあります。見つかったもの：
  - `RTNCODE-TYPE` と `DPC-IN-DATA` のページ（Visual COBOL 11.0 の GUID-A34A0AD2、GUID-CBAA6E54）。これらは今はサポートします。
  - `COBFSTATCONV` については、状態を変換するのは環境変数 `COBFSTATCONV` が指すプログラム（16 ビット、Object COBOL 4.1 §4.6.1）か、ファイル ハンドラーのオプション `CONVERTSTATUS`（Enterprise Developer 11.0 の BKFHFHFSTAS007、HRFLRHEXFH0V。REUZE Developer 6.0d）だけで、後者は `hoststat` で IBM の状態を返しますが、その状態はどこにも一覧がなく、ここではどちらも読まないので、拒否したままです。
  - `HOSTFD` については、COBRT114 と COBRT203（HRERRHRERR2B、4D）が存在しないレコード領域を考えられる原因の一つとして挙げるだけなので、拒否したままです。
  - `INDD` についての旧ナレッジベースの記事二つ（KB 3780 を含む）は、そのページの内容しか述べていません。
  - ほかの指令については、それ以上のものは見つかりませんでした。
- Micro Focus の `TRUNCCALLNAME"n"`（HRCDRHCDIR99）：`CALL` が呼び出すプログラムの名前は、リテラルでも項目の中でも `n` 文字に切り詰められます。同じソースの中のプログラムの名前も切り詰めるかどうかは、マニュアルに書かれていません：そのようなプログラムが、ほかの名前を切り詰めたものと同じ名前を持つ場合、または名前が、切り詰めた名前を収められる項目の中にある場合、その呼び出しは拒否されます。`n` 文字を超える名前の `CANCEL` と `ENTRY` は拒否されます。そのページは `CALL` が呼び出す名前についてしか述べていないからです。
- Micro Focus の `DPC-IN-SUBSCRIPT`（HRCDRHCDIRCG）：`DECIMAL-POINT IS COMMA` のとき、`A(1,2)` のように添字の中の数字の間にあるコンマは小数点になります。その場合、添字は拒否されます。コンマの横に空白があれば、`A(1, 2)` のように区切り記号になります。
- Micro Focus の `DPC-IN-DATA`（Visual COBOL 11.0 の GUID-CBAA6E54）：`DECIMAL-POINT IS COMMA` のとき、デフォルトの `"XML"` では `XML GENERATE` が、`"JSON"` では `JSON GENERATE` が、`"ALL"` では両方が、数値の小数点をコンマで書きます。`NODPC-IN-DATA` ではどちらもそうしません。IBM では `JSON GENERATE` はこの句に「かかわらず」ピリオドを書き（Enterprise COBOL 6.4 の Language Reference）、`XML GENERATE` の小数のある数値は拒否したままです。
- Micro Focus の `NOMF`（HRCDRHCDIR4E）：30 文字を超える名前は拒否されます。そのページは `LANGLEVEL"10"` 以下でデータ名を 30 文字に切り詰めるとしていますが、`NOLANGLEVEL` がどのレベルかは述べていないからです。
- Micro Focus の `FOLD-CALL-NAME"UPPER"`（HRCDRHCDIR3F）：`CALL` と `CANCEL` が使う名前は大文字になります。`CASE` がない場合にもそうなるからです。`FOLD-CALL-NAME"LOWER"` は `CALL`、`CANCEL`、`ENTRY`、`PROGRAM-ID` の名前を小文字にします（規則 `run.program-names = "lower-case"`）。そのため、これがあるプログラムとないプログラムは、ファイル名が大文字と小文字を区別するシステムと同じく、名前で互いを見つけられません。`CASE` とともに指定された場合はどちらも拒否されます。
- Micro Focus の `MFCOMMENT` と `NOMFCOMMENT`（HRCDRHCDIR4F）はどこにでも指定できます：そこ以降、1 桁目が `*` の行はコメント行になるか、ならないかが変わります。`SOURCEFORMAT"FREE"` は `NOMFCOMMENT` を設定します。1 桁目が空白より小さい制御文字の行もコメント行です（Visual COBOL 8.0 の HRLHLHINTR01U905 と HRLHLHCPRO01U979 の一連番号、および Net Express 3.0 から 4.0 と Server Express 2.0 の `lrintr` と `lrcpro`）。ほかの方言は変わりません（テスト `control_characters_by_sequence_numbers`）。
  - 1 桁目のタブは、既定の `SOURCETABSTOP`（HRCDRHCDIRCE）によって先にタブ位置まで展開されるため、その行はプログラムテキストで、そのタブ位置から始まります。`NO-SOURCETABSTOP` のときは、タブは空白より小さい 1 文字のままで、その行はコメント行です。
  - この順序をそのまま述べたページはありません。根拠は間接的です：Upgrading to Visual COBOL for Visual Studio 10.0 の「Building the project」（Upgrading_to_VC_for_VS_100.pdf の 15 ページ。Cumulative Changes from Net Express to Visual COBOL for Visual Studio 10.0 の 148～149 ページにも同じ文があり、HTML ページは GUID-66D06BD6）によると、COBOL のタブは 8 文字、IDE のタブは 4 文字なので、コード行が 8 桁目ではなく一連番号領域と標識領域（1～7 桁目）から始まることがあり、`SOURCETABSTOP(n)` でそれを直せます。n はコンパイル時にタブを展開する空白文字数です。つまり領域はタブを展開した後で決まります。
  - Visual COBOL 3.0 for Eclipse 日本語版の GUID-52F3D647 も同じ内容です。Net Express 5.1 WP1 の `rhcdirce`（「チェッカーで解析されるとき」）も同じだと報告されていますが、reference/ にはありません。
  - 調べたがこの順序について記述がなかったもの：HRLHLHINTR01U903、U904、U906、U907、U008、U999、HRLHLHCPRO01U065、U066、U070、U981、U989、`MFCOMMENT`、`SEQCHK`（HRCDRHCDIR5W）、`RESEQ`（HRCDRHCDIR5O）、`SOURCEFORMAT`（HRCDRHCDIR63）、Server Express 4.0 SP2 の互換性ガイド。
- Micro Focus の `ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE`、`REMOVE` は、`$SET` にあってもソースの外から来ても、その位置から予約語を変更します（Visual COBOL 11.0 の HRCDRHCDIR12、13、4C、50、5L、および Server Express 2.0 の `cyadir.htm`）。`ADDRSV "w" ...` は 1 つ以上の語を予約します；`REMOVE "w" ...` はそれらを一覧から外し、名前として使えるようにします。`ADDSYN "r" = "w"` は予約されていない語を予約語 `r` の代わりにします；`OVERRIDE` は 1 組以上についてそうし、その後 `r` は予約語ではなくなります；`MAKESYN "r1" = "r2"` は予約語 `r2` を `r1` の代わりにします。`=` の前後には空白が必要です。予約語でない語には別名を付けられず、予約語を `ADDSYN` や `OVERRIDE` の新しい語にすることもできません；そのような指令は誤りです。これらはコンパイラと比べてはいません。規則の `[names.words]` は Micro Focus にも使えます。

- **効果がない**のは、リスト、メッセージ、速度、プログラムのリンク方法に関するもので、たとえば `LIST`、`MAP`、`OPT` です。これらは [options.rs](../../crates/cobaltite-rules/src/options.rs) の一覧にあります。既定値だけがこちらの動作と一致するもの、たとえば Micro Focus の `NATIVE"ASCII"` もそこにあります。Micro Focus では、これらは `DIALECT"MF"` の設定（HRCDRHCDIRB7）と、Visual COBOL 11.0 のマニュアルにおけるほかの各指令のページに書かれた既定値（`TERMPAGE` や `CANCEL` など）です。ただし、それが別の設定に依存しない場合に限ります。
- **その他のものはすべて** `run` と `java` で**拒否されます**。サポートしていないのか、わかっていないのかにかかわらず、その位置が示されます。`check` はそれらについて不確かであるというメッセージを出します。
- IBM では、オプションはファイル内の次のプログラムに適用され、その次のプログラムは改めて開始します。Micro Focus と GnuCOBOL では、その後に続くすべてのプログラムに適用されたままになります。本来適用されるべきものに対してファイル内で遅すぎる位置にあるオプション、たとえば二つのプログラムの間の `$SET NOTRUNC` は拒否されます。
- 一回の実行の中のプログラムが異なるオプションを持つことができます。それぞれが自分のオプションに従います。
- 6.4 の Programming Guide（SC27-8714-03）のそれぞれのページで確かめた IBM のオプション（テスト `ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386`）：
  - `CBL` と `PROCESS` の `MDECK` は拒否します："You cannot specify the MDECK option in a PROCESS (or CBL) statement"（386 ページ）。既定の `NOMDECK` は、`NOADATA` や `NOEXIT` と同じく受け付けます。
  - 既定の `NOJAVAIOP`（`NOJIOP`）は効果なしで受け付けます（379 ページ）。`JAVAIOP`（`JIOP`）は引き続き拒否します。
  - 数字、`A B C D E G N P R S U V X Z` のいずれかまたはその小文字、空白、`* + - / , . ; ( ) " =` のいずれかを指定した `CURRENCY` は拒否します。定数はこれらであってはならないためです（358 ページ）。
  - `CURRENCY` の定数は大文字小文字をそのまま保ちます：`CURRENCY('f')` では記号は `F` ではなく `f` です（358 ページ；テスト `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`）。定数は引用符かアポストロフィで囲む必要があるので、`CURRENCY(F)` と表意定数は拒否します。ヌル終了定数、DBCS 定数、国別定数も拒否します。
  - ページが認めているので、16 進定数は受け付けます：`CURRENCY(X'24')` は `$` です。そのバイトは、`CURRENCY SIGN` 句と同じく、ソースのエンコーディングの文字として読みます。そこで 1 文字にならないバイトは拒否します。
- `TRUNC(OPT)` は `TRUNC(STD)` と同じですが、`open` という印が付きます：数値が PICTURE に収まる場合にだけ、結果は確実です。
- `ARITH(EXTEND)` は 31 桁で計算します。浮動小数点は、`ARITH(COMPAT)` と同じく計算される場合（下記）を除き、これがあると拒否されます。正確でないべき乗も同様です。`INTDATE(LILIAN)` と一緒の `COMBINED-DATETIME` も同様です。
- `cobaltite java` は `ARITH(EXTEND)` と `DISPSIGN(SEP)` を拒否します。
- `cobaltite java` は `SSRANGE(ZLEN)` での部分参照を、部分を読む場所と部分へ転記する場所では、インタープリターと同じく実行します（両者を比べる cobaltite-java のテスト `ibm_parts_of_length_0`）。`OCCURS DEPENDING ON` で大きさが変わる集団項目の中と、`CALL` の引数（BY REFERENCE でも BY CONTENT でも）では拒否します。Micro Focus の `SSRANGE"3"` も同じで、このテストはそれも確かめます。
- `SSRANGE(ZLEN)` では、プログラムの実行時に部分参照の長さが 0 になることがあります（6.4 の Programming Guide の "SSRANGE"）。開始位置は依然として項目の中でなければなりません。そのような部分は 0 文字の項目であり、文はそれを任意の大きさの項目についての規則で扱います：そこからの `MOVE` は転記先を空白で、転記先が数値であればゼロで埋め、そこへの `MOVE` は何も変えず、比較ではそれを空白とみなし、`DISPLAY`、`STRING`、`INSPECT` はその中に何も見つけません。長さとしての定数 0 は、Language Reference が正の長さを求めているので、いずれにせよ誤りです。それ以外の場合、長さは 1 以上でなければならず、そうでなければプログラムはエラーで終了します。`ABD` と `MSG` は検査が失敗したときに何が起こるかを示すだけで、ここではどちらの場合もエラーです。
- IBM の既定である `NODYNAM` では、定数による `CALL` はそのプログラムを呼び出し側のプログラムの一部にし、`CANCEL` はそれに何もしません。そのように呼び出され、さらに項目による `CALL` や `DYNAM` で動的にも呼び出されるプログラムは二つ存在することになり、そうなった時点で拒否されます。プログラムのアドレスへの `SET` も、同じ方法でプログラムを見つけます。
- IBM の既定である `PGMNAME(COMPAT)` では、他のプログラムに含まれないプログラムの名前はそのモジュールの名前です：大文字にし、8 文字で切り、ハイフンごとに `0` にし、先頭が英字でなければ英字にします。`PGMNAME(LONGUPPER)` は切らず、`PGMNAME(LONGMIXED)` は定数から書かれたとおりに取ります：そこでは語である `PROGRAM-ID` は拒否されます。動的な呼び出しと `CANCEL` は、オプションにかかわらず、そのようなプログラムをモジュールの名前で見つけます。他のプログラムに含まれるプログラムの名前は大文字だけです。
- IBM の既定である `QUALIFY(COMPAT)` では、名前は 1985 年の規格の規則で一意でなければならず、他のコンパイラについても同様です；cobc 3.2 は任意の `-std` でそうします。`QUALIFY(EXTEND)` では、名前とそれを含むすべての集団項目の名前の組が、意図された項目を指します。別の項目がそれらの名前をより多くの名前の中に持っていても同様です。レベル 01 の項目では名前だけです。
- `NOZWB` では、`USAGE DISPLAY` の符号付き整数は、`DISPLAY` が表示するのと同じく符号を数字の中に含めた形で文字と比較されるので、`SPACES` と比較できます。IBM の既定である `ZWB` では、符号なしで比較されます。PICTURE に `P` を持つ項目はどちらの場合も符号を失い、符号が独立した文字である項目は `NOZWB` では拒否されます。その場合に何が比較されるかをマニュアルが示していないためです。`cobaltite java` は `NOZWB` でのそのような比較を拒否します。
- `NOADV` では、`ADVANCING` 付きで書き出されるファイルの各レコードの最初のバイトはプリンタの制御文字のためのものであり、書き出されません。その場合 `LINAGE` または `REPORT` を持つファイルは拒否されます。そのレコードがそのバイトを持つかどうかをマニュアルが示していないためです。
- `VLR` は、長さの異なるレコードを持つ順ファイル、相対ファイル、索引ファイルのレコードのためのものです。既定の `VLR(STANDARD)` では、`READ` はプログラムのレコードより短いまたは長いレコードに対して `FILE STATUS` を 04 にします。`VLR(COMPAT)` では、レコードが `RECORD VARYING FROM … TO …` に、またはこの句が指定しない場合はプログラムのレコードに合わないときにそうします。これは 6.4 の Programming Guide の "VLR" の表です。6.4 の Language Reference が各 `READ` についてそう定めている（"READ statement notes"、および "File status key" の 04）ので、相対ファイルと索引ファイルにも適用されます。また 6.4 の Migration Guide の表 11 は VSAM ファイルについて 04 を挙げています。領域より長いレコードを持つ相対ファイルや索引ファイルはここでは開けない（39）ので、レコードが切られることはありません；マニュアルはそれ以上のことを示していません。各レコードの前に長さを持たない、長さが一つのレコードの順ファイルは、依然として不完全な最後のレコードについてだけ 04 を返します。
- 拒否されるもの：2 進項目に対する `ABD` 付きの `NUMCHECK`。つまり `BIN` 付き、データの型の指定なし、または複数の型を指定して `BIN` も `NOBIN` もない場合で、それらについては 6.4 の Programming Guide の "NUMCHECK" が示していません。`COMP-5` 以外の 2 進項目で、その数値が PICTURE より多くの桁を持つものは、送出し側項目として使われた場所でプログラムを終了させることになります。マニュアルは、それがどの使い方かを示していません：6.4 の Language Reference は、2002 年の規格がその用語を定義したと述べているだけです。2 進項目が添字として、部分参照の中で、`OCCURS DEPENDING ON` の目的語として、`CALL` の引数として（そこの "Restriction" は `BY REFERENCE` について `ZON` と `PAC` だけを挙げている）、あるいは `PERFORM … TIMES` と `VARYING`、`SET`、`SEARCH`、`GO TO … DEPENDING ON` の中で検査されるかどうかは示されていません。メインフレームが検査しないところで検査したり、その逆をしたりすれば、続行するはずのプログラムを終了させたり、その逆になったりします。
  - 同じデータの型の規則で、ゾーン 10 進またはパック 10 進の数値に対する `ABD` 付きの `NUMCHECK` も拒否します。そのような無効な数値はここでもプログラムを終了させます（上述の規則 `run.invalid-zoned`）が、終了するのはその値が読まれる場所で、`NUMCHECK` が検査する場所ではありません：各文の前に各送出し側項目を検査し、`ALPHNUM` では数値へ転記される英数字の送出し側項目も検査し、`LAX` では一部の値を有効とみなします（6.4 の Programming Guide の "NUMCHECK"、SC27-8714-03、388-390 ページ）。
  - `MSG` 付きの `NUMCHECK` は効果がありません。メッセージを加えるだけだからです。
- コンパイラーが `NUMCHECK` のどの検査を取り除くかも、マニュアルは示していません。そのため、そのようなデータを持つプログラムが実行時に終わるかどうかは、どのページにも書かれていない解析しだいです。2 進項目でも、ゾーン 10 進やパック 10 進の項目でも同じです。
  - 6.3 からは、コンパイル時に見つかった無効なデータはエラー・レベルのメッセージになり、"and the check is removed" です。`MSG` でも `ABD` でも同じです（6.4 の Migration Guide、GC27-8715-03、xl、172 ページ）。
  - "There may be fewer messages at higher OPT levels"（6.4 の Programming Guide、389 ページ）。
  - 調べた記録は [evidence.md](evidence.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove) にあります。
- `ARITH(EXTEND)` では、受け取り側とオペランドがすべて `COMP-1` か `COMP-2` の項目で、乗算とべき乗のない算術文を実行します。`ARITH(COMPAT)` と同じく単精度か倍精度で計算されるからです（6.4 の Programming Guide の "Floating-point data and intermediate results"、SC27-8714-03、800 ページ）。
  - その中に浮動小数点定数か外部浮動小数点項目があると拡張精度になり、拒否されます。
  - cobaltite-interp のテスト `ibm_extended_floats_sc27_8714_03_p800` は、そのような文を両方のオプションで比べます。コンパイルされたプログラムも同じ変換を使います。Java は `ARITH(EXTEND)` 全体を拒否します。
- 拒否されるもの：`ARITH(EXTEND)` でのそのほかの浮動小数点。浮動小数点定数との比較も含みます。これは 128 ビットの 16 進浮動小数点で計算されます（6.4 の Programming Guide の "Intermediate results and arithmetic precision" と "Floating-point data and intermediate results"）。それについてマニュアルが示していないこと：各演算の結果が何桁の 16 進数を持ち、それにどう丸められるか；固定小数点の項目がそのような数値から何桁を受け取るか（"Conversions and precision" には `COMP-1` について 9、`COMP-2` について 18 とあるが、拡張精度については何もない）；`SQRT` や `LOG` のような浮動小数点の関数の、拡張精度での結果。`ARITH(COMPAT)` では、演算の結果は上述のとおり表現できる最も近い数値とみなします；拡張精度の関数にはそれ以上のものが必要になります。

cobc 3.2 で調べてわかったこと：cobc は `$SET` と `>>SET` の後の任意の名前を受け付け、知らないもの、たとえば `TRUNC`、`APOST`、`IBMCOMP` は効果がありません。`CBL`、`PROCESS`、`>>PROPAGATE` は警告付きで無視します。こちらも同じようにします。したがって `CBL` 行や `PROCESS` 行の `DEFINE` は `>>DEFINE … AS PARAMETER` に値を与えません（`-std=default`、`ibm`、`mf` で実測；テスト `gnucobol_ignores_define_in_cbl_cobc_3_2_measured`）。読み取り側は、与えられた方言によってこの `DEFINE` と `NODEFINE` を読み飛ばします。ライブラリとして呼び出す側が方言なしで、または規則の対象とは別の方言で構文解析した場合、それらが別の扱いで読まれたまま実行するのではなく、プログラムを拒否します：GnuCOBOL の規則でそれらが効いていた場合と、IBM の規則でそれらが無視されていた場合です（6.4 の Programming Guide、SC27-8714-03、360-361 ページ；テスト `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`）。cobc はサポートしているがこちらがサポートしていないものは拒否されます：`ASSIGN` のその他の値と、`EXTFH` 以外のハンドラーを指定した `CALLFH`。このときファイルの各文がそのプログラムを FCD3 付きで呼び出します（GnuCOBOL 3.2 のマニュアルにあるのは "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module" だけです）。単独の `CALLFH` と `CALLFH"EXTFH"` は受け付けます。cobc 3.2 はそれがないときと同じコードを生成するからです（`-C` で実測）。`REMOVE` は拒否します。cobc 3.2 はどの `REMOVE` でも異常終了するからです（Windows では状態 127、Linux では浮動小数点例外）。[evidence.md](evidence.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove) を参照。`ADDRSV`、`ADDSYN`、`MAKESYN`、`OVERRIDE` は、それが置かれた位置から予約語を変更します。登録集の中でも、その後に続くプログラムについても同様です。`COMP1"BINARY"` は `COMP-1` を `BINARY-SHORT SIGNED` のような項目にし、その PICTURE は考慮されません；ファイルの中の最後の `COMP1` が、どこにあってもファイル全体に適用されます（規則 `storage.comp-1`、`"float"` または `"binary-short"`）。`ASSIGN"EXTERNAL"` と `ASSIGN"DYNAMIC"` は、その後の `ASSIGN` 句の名前に適用されます。同じプログラムの中でも、`ASSIGN` と名前の間にあっても、その後に続くプログラムについても同様です。`ASSIGN"EXTERNAL"` の後では、そのような名前は、宣言されていない場所でデータ項目にはされません。

### cobc のオプション

cobc のいくつかのオプションは規則であり、`--rules` とプロジェクトの `rules` で指定します：

| cobc 3.2 | 規則 |
| --- | --- |
| `-std=ibm`、`-std=mf` | `GC,GC+IBM`、`GC,GC+MF` |
| C の `long` が Linux のように 8 バイト、または Windows のように 4 バイト | `GC,GC-LP64`、`GC,GC-LLP64` |
| `-fintrinsics=PI,E`、`-fintrinsics=ALL` | 規則ファイルの `[names]` の `intrinsics = ["PI", "E"]` または `["ALL"]` |
| `-freserved=EXAMINE`、`-fnot-reserved=FILE`、`-freserved=FOO=DISPLAY` | `[names.words]` の `EXAMINE = "reserved"`、`FILE = "not-reserved"`、`FOO = { alias = "DISPLAY" }` |
| `-freserved-words=ibm`、および cobc が持つその他の一覧 | `[names]` の `reserved-words = "ibm"` |
| `-fregister=LIN,COL` | `[names]` の `registers` に、方言のものの後に `"LIN"` と `"COL"` を追加 |
| `-fhp-octal-literals=ok`（または `warning`、`archaic`、`obsolete`） | `[types]` の `hp-octal-literals = true` |

`hp-octal-literals` があると、`%377` は cobc 3.2 と同じく数値 255 です：文字が求められる場所でも同様で、`DISPLAY %17` は `15` を表示します。8 進数字は 22 桁までです。この規則がなければ、そのような定数は cobc と同じくエラーです。cobc がそれを 0 とみなす `-fhp-octal-literals=skip` と `ignore` はモデル化していません。

別名は、方言が予約している語を表すものでなければなりません。方言がその構文を持たない予約語は、そうすると名前にはなれませんが、理解されることもありません。

GnuCOBOL の予約語、および `-freserved-words` の一覧（`acu`、`bs2000`、`cobol85`、`cobol2002`、`cobol2014`、`gcos`、`ibm`、`mf`、`mvs`、`realia`、`rm`、およびそれがない場合と同じ `default`）は、3.2 の `cobc --list-reserved` がそれらとともに出すもので、cobc が文脈依存と呼ぶものを除きます。独自のファイルにある一覧はサポートしていません。`[names.words]` は一覧の語を変更します。GnuCOBOL が予約し、これらの一覧が予約しない語は、ソースがそれを宣言している場所では名前です；キーワードとして使われると厳格モードが報告します。その場合 cobc は何もコンパイルしないためです。`OVERRIDE` を伴う `$SET` が解放するものは、そこでは見ません。`names.reserved-words` はその他の方言では拒否され、`[names.words]` は GnuCOBOL と Micro Focus 以外では拒否されます；Micro Focus は指令でも予約語を変更します（[ソース中のオプション](#ソース中のオプション)を参照）。

`intrinsics` を使うと、組込み関数の名前は `FUNCTION` なしでその関数を表します。項目がその名前を持つ場所でも同様です。`check` はそれを知っています；`run` と `java` は、`REPOSITORY` の中の `FUNCTION ALL INTRINSIC` と同じく、そのような関数を拒否します。

オプションがなくても cobc 3.2 は次のことも行い、こちらも `--dialect GC` で同じようにします：

- `COPY ... IN` または `OF` が指定するライブラリにない登録集は、ライブラリの指定がないものとして別の場所から取り込まれ、警告が出ます。
- 定義されていない名前に対して警告しか出ないのは、整数、文字の定数、定数からなる決して真にならない条件の後、たとえば `78 K VALUE 115` のときの `IF K < 16` の後です：その後の文で、次の条件または `ELSE` まで、`END-IF` の後も、記述文の終わりまでです。モデルは `crates/cobaltite-semantics/src/never.rs` にあり、`EVALUATE`、`WHEN`、`PERFORM ... UNTIL` を含みます；規則は `names.warn-after-constant-conditions` です。`check` はそれについて注記を出し、`run` は拒否します。

### Micro Focus の LINE SEQUENTIAL ファイル

そのマニュアルにより、既定の実行時スイッチ N（オン）と T（オフ）で：x"1F" までの各文字の前に NUL が書き出され、読み込むときに再び取り除かれます；NUL のないタブは、8 の倍数の次の桁まで空白になります；空白はタブとして書き出されません。行の終わりは Windows では x"0D0A"、UNIX では x"0A" です（BKFHFHORGSS005）。どちらになるかは、Cobaltite を動かすマシンではなく規則の `platform` で決まります（[semantic-rules.md](semantic-rules.md)）。`platform` がなければ、このようなファイルは読みも書きもしません。そのようなファイルは `I-O` で開くことができ、`REWRITE` は最後に読んだ行を、ディスク上で同じ長さの行で置き換えます。長ければ 44 を返します。マニュアルが示していないことは、サポートしていないものとしてプログラムを終了させます：ディスク上でより短い行での `REWRITE`、レコードより長い行（その残りは次の `READ` が受け取る）、および前に NUL のない制御文字。Java も同じです。

### Micro Focus で存在しないファイル

既定の指令 `OPTIONAL-FILE`（HRCDRHCDIR4W）では、`OPEN I-O` と `OPEN EXTEND` は、`NOT OPTIONAL` でない限りファイルを `OPTIONAL` として扱います（HRLHLHPDFA07 の `OPEN`）。存在しないファイルは作られ、状態は 05 になります。これは存在しなかった `OPTIONAL` ファイルの状態です。順ファイル、行順ファイル、相対ファイル、索引ファイルのどれでもそうです。以前は `OPTIONAL` の付いたファイルだけが作られ、それ以外は IBM や GnuCOBOL と同じく 35 になっていました。`NOOPTIONAL-FILE` では `I-O` は 35 になります。そのときそのようなファイルの `EXTEND` は拒否します。`OPEN` はファイルが作られるとし、指令はエラーとしているからです。

### IBM のファイルの環境変数

ファイルは、環境変数 `DD_` と名前、または名前だけの環境変数が示す場所にあり、どちらもなければ名前そのものです。IBM ではその名前は assignment-name の外部名で、`label-` と `S-` または `AS-` の後ろの部分です（SC27-8713-03 の 142 ページ）。インタープリター、ネイティブ・コード、Java は同じ動作をします。

IBM では名前だけの変数は、パスではなく動的割り振りのオプションを持ちます（規則 `run.files.variable-contents = "allocation"`、"Assignment name for environment variable"、143-145 ページ）：

- QSAM ファイルと行順ファイルでは `PATH(` と絶対パスで、それがファイルになります。
- または `DSN(` と z/OS のデータ・セットで、144 ページと 145 ページが QSAM ファイルと VSAM ファイルについて描くオプションを伴います。ここではデータ・セットを割り振れないので `OPEN` は状態 98 を返し、オプションが正しくない場合も同じです（143 ページ）。`SORT ... USING` と `GIVING` でも同様です。オプションは図のとおりに調べ、値そのものは z/OS のものです。

ほかの方言は値をパスとして扱います：

- GnuCOBOL（cobc 3.2 の `-std=default` と `ibm`、手で測定）は値をパスとして扱い、`"path"` です。RM/COBOL も同じです（RM/COBOL 12 の User's Guide の 24-25 ページと 68-70 ページ）。このとき `PATH(...)` は存在しないフォルダー `PATH(` の中の名前になります。
- Micro Focus も値をパスとして扱いますが、探し方が異なります（次の節）。

### ファイルの環境変数：Micro Focus

Micro Focus は、ファイル名（定数、データ項目の内容、または `ASSIGN TO EXTERNAL` の名前）を要素ごとにマップします（規則 `run.files.variable-contents = "micro-focus"`。Enterprise Developer 11.0 の「ファイル名マッピング」BKFHFHNAMEU002、Visual COBOL 11.0 の Filename Mapping、xyn1742952235418 と同じ）。

要素のマップのしかた：

- 要素は区切り文字の間の部分で、区切り文字は Windows では `\`、UNIX では `/` です。
- 各要素について、前の `$` を除き、環境変数 `dd_` と要素、次に `DD_` と要素を探し（Server Express 4.0 SP2 の mgfile の「Filename Mapping」、例 1 と例 2）、要素だけの変数は `ASSIGN TO EXTERNAL` か `$` があるときだけ探します。
- 見つかった値が要素に代わり、なければ要素はそのままです。ただし、区切り文字を含む名前の中の `$` 付きの要素は、その区切り文字とともに除かれます。
- したがって `ASSIGN TO "$file1"` は `dd_file1`、次に `file1` の場所にあり、なければ `$file1` です（HHFLCHNAME06）。定数 `"F"` は変数 `F` を使いません。
- `ASSIGN TO EXTERNAL UT-S-MASTER` の名前は最後のハイフンの後ろ、`MASTER` です（HRLHLHPDF209、BKFHFHNAMES006）。その後ろに何もなければプログラムは実行しません。
- IBM のオプション `PATH(` と `DSN(` は読みません。
- 区切り文字はプラットフォームのもので、プラットフォームは規則が示します（`platform = "windows"` または `"unix"`）。プログラムを実行するコンピューターではありません。わからないときは、両者でマップの結果が異なる名前は開かず、プログラムは理由を示して止まります。

サポートせず、現れたら拒否するもの：

- `$$` と Fileshare サーバー。
- `;` を含む値（複数パス、BKFHFHNAMES009）。
- `<`、`>`、`|` で始まる値（パイプ、BKFHFHNAMES012）。
- 区切り文字を含む名前の末尾にあり、どの変数もマップしない `$` 付きの要素。そのとき何が残るかをページが述べていないためです。

引用符とエスケープ文字。どちらも実行時構成で設定します（下記）：

- 空白を含む名前は引用符で囲み、引用符は名前の一部ではありません（「ファイル名の動的割り当て」BKFHFHNAMES005 の例 2）。これはどのプラットフォームでも同じです。引用符はチューナー `filename_quote_char` で、デフォルトは `"` です。二つ続く引用符は一つの引用符を表します（HRRTRHRTCF11。プラットフォームを示していません）。
- チューナー `filename_escape_char` があれば、その後ろの文字はそのまま名前の一部になり、エスケープ文字自身はなりません（HRRTRHRTCF12）。`$`、`\`、`/` の前のエスケープ文字と末尾のエスケープ文字は拒否します。マップがそれをどう扱うかをどのページも述べていないためです。

マッピングの手順は、規則が示すバージョン（`syntax = "MF:<version>"`）のものです。バージョンがなければ最新のもの、つまり上に書いたものです。バージョンごとのマニュアルは三点で異なり、各バージョンは自分のマニュアルに従います。

- Server Express 4.0 SP2 と Net Express 5.0 以降は、すべての要素をマップします（Server Express 4.0 SP2 と 5.0、Net Express 5.0 の fhname。Net Express 5.1 WrapPack 1 と Server Express 5.1 WrapPack 2 の fhname_7。Enterprise Developer 3.0 から 11.0 の BKFHFHNAMEU002）。Enterprise Developer 2.1 から 2.3 のページはミラーにありませんが、すべての要素をマップするバージョンの間にあるので、同じくすべての要素をマップします。
- Server Express 1.0、2.0、2.2 と Net Express 3.0、3.1、4.0 は、最初の要素だけをマップします（それぞれの fhname。Server Express 2.2 は見つかった唯一のページである日本語版）。名前の残りは書かれたとおりです。
- Server Express 4.0 SP2 以降は `dd_` の次に `DD_` を探します（4.0 SP2 の mgfile、BKFHFHNAMEU002）。それより前の fhname は `dd_` だけを挙げますが、`DD_` を探さないとは述べていません（Object COBOL 4.1 は両方を探します）。そのため、これらのバージョンでは `DD_` の変数だけがマップする名前を拒否します。
- Server Express 1.0 から 2.2 では、要素の `.` を変数名で `_` と書きます（"you must replace the "." with the underscore character"、fhname）。Net Express と Server Express 4.0 SP2 以降はそうしません。

Object COBOL 4.1（`MF:OC4.1` と水準 10）には独自の手順があります（その fhname の 2.3）。

- 最初の要素だけを、`.` を `_` として `dd_` または `DD_` でマップし、`ASSIGN TO EXTERNAL` では要素そのものでもマップします。
- 区切り文字、`-` または数字で始まる名前はマップしません。
- 拒否するもの：ページが何も述べない `$`。ハイフンを含む EXTERNAL の名前（ページは "the last element of the filename following the final hyphen is significant" と述べるだけで、どのファイルかを述べません）。`dd_` と `DD_` が両方とも異なるパスに設定されている場合。

水準 11（`MF:11`）だけのときは、Windows では Net Express 3.0、3.1、UNIX では Server Express 2.0、2.2 で、規則のプラットフォームが決めます。

マニュアルがバージョンを区別できないときは、そのバージョンのとりうるすべての手順が同じファイルを与える場合だけ名前を開きます。そうでなければプログラムは止まり、各手順が与えるファイルを示します。

- 水準 12：Net Express 4.0 は最初の要素だけを、Server Express 4.0 SP2 はすべての要素をマップします。
- Server Express 4.0 SP1（`MF:SX4.0SP1`）：英語の File Handling はどのミラーにもなく、Wayback Machine にもありません。日本語の fhname は 2.2 のものとバイト単位で同じで、Server Express 5.0 と 5.1 の日本語ページは英語ページがすべての要素と書くところをまだ最初の要素と書いています。そのため 2.2 より後の日本語ページは手順を示しません。
- 水準 1 から 9：`dd_` によるマッピングはあります（DG/UX の COBOL 4.0.5）が、その手順のページは見つかっていないので、上のすべての手順が対象です。

`ASSIGN TO DYNAMIC data-item` は、ファイルを開くときにデータ項目からファイル名を取り（HRLHLHPDF209。BKFHFHNAMES005 とその例 HHFLCHNAME02）、ほかのデータ項目の内容と同じくマップします。つまり `dd_` と `DD_` を使い、名前だけの変数は使いません。定数は指定できません（HRLHLHPDF209）。プログラムがデータ項目を宣言していないとき、Micro Focus のコンパイラは PIC X(255) のデータ項目を自動的に作り（BKFHFHNAMES005）、Cobaltite も同じようにします。作業場所節に、VALUE のないレベル 77 のデータ項目を作り、プログラムはそこへ MOVE できます。HRLHLHPDF209（Server Express 4.0 SP2 の lhpdf209、Object COBOL 4.1 の lrpdf2 も）の一文 "If the DYNAMIC option is used, the word specified for the external file-name is interpreted as external-file-reference" は、同じページ（"the value of literal-1 or data-name-1 ... is the specified file's name"）と BKFHFHNAMES005 に反します。後の二つに従います。

COBDATA はいくつかの場所を示し、区切り文字は Windows では `;`、UNIX では `:` です。上のマップの後で名前に `\` も `/` もないファイルは、これらの場所で探します（Visual COBOL 11.0 の「環境変数」HRENRHENVV01、4.0 から同じ）。

- そのページが述べていない点は Server Express 4.0 SP2 の COBDATA（cyaenv、付録 A）によります。空の場所はカレント ディレクトリで、ファイルを読める最初の場所を使い、どこにもないファイルは最初の場所に作ります。
- COBDATA が設定されているとき、`-` で始まる名前は拒否します。そのページは `dd_` も COBDATA もそれをマップしないとし、11.0 のページは述べていないためです。プラットフォームがわからないときは、場所の区切り文字がそれによるので、どの名前も拒否します。

`DIALECT"ACU"` でコンパイルすると、サブパスを含む名前も、含まない名前と同じく COBDATA の各場所で探します。「RM/COBOL または ACUCOBOL-GT レガシー コードを最新化するユーザーはファイルの割り当てでサブパスを使用できますが、各ファイル処理システムの関連する DIALECT 値または IDXFORMAT 値を使用してコンパイルする必要があります」（Enterprise Developer と Visual COBOL 3.0 から 11.0 の HRENRHENVV01）。

- そのため `COBDATA=/a:/b` のとき、`d/in.txt` は `/a/d/in.txt` と `/b/d/in.txt` のうち最初に読めるものです。
- ここでそうするのは `DIALECT"ACU"` だけです。`DIALECT"RM"` と `"0"` 以外の `IDXFORMAT` はコンパイル時に拒否し、`ACU` 指令だけでは DIALECT ではありません。
- 拒否するもの：ルートからの名前（`/` か `\` で始まるもの、Windows ではドライブ付きのもの）。場所の後に付けるかどうかをページが述べていないためです。
- テスト：`cobaltite-runtime` の `cobdata`、`cobaltite-java` の `cobdata_subpaths`、`cobaltite-cli` のコンパイル テストの `cobdata-acu-mf`（インタープリターとネイティブ・コード）。

`cobaltite-interp` のテスト `variables_hold_paths_for_micro_focus`、`assign_to_dynamic`、`platform_constants_not_known`、`cobaltite-runtime` の `filename_mapping_of_micro_focus` と `cobdata`、`cobaltite-java` の `filename_mapping` と `assign_to_dynamic` がこれを固定します。インタープリター、ネイティブ・コード、Java は同じ動作をします。

拡張ファイル マッパー Mfextmap（Enterprise Developer 11.0 の BKFHFHNAMEU003、BKFHFHNAMES016 から BKFHFHNAMES019、例 HHFLCHNAME04。Visual COBOL にはこれらのページはありません）は、実行時構成に `set environment_mapper=TRUE` があるときに読みます（HRRTRHRTCF06。デフォルトは FALSE。実行時構成は下記）。

- `mfextmap.dat` を探す場所（BKFHFHNAMES017）：MFEXTMAP が設定されていればその各ディレクトリで探し、ファイルがある最初のディレクトリの内容を使います。どこにもなければ環境変数だけを見ます。MFEXTMAP がなければ、カレント ディレクトリ、次に COBDIR の各ディレクトリです。
- 複数のパス：MFEXTMAP と COBDIR はどちらも複数のパスを持てます（"Both MFEXTMAP and COBDIR can have multiple paths defined"、BKFHFHNAMES017 と Net Express 5.1 の fhname の Mapper File Location）。区切りは Windows の COBDIR の形式どおり `;` です（`[;] path-name [; path-name ] ...`、Object COBOL 4.1 の prwrit 1.12）。空のパスはカレント ディレクトリです。
- 各行は割り当て名と物理名で、物理名に空白があれば引用符で囲みます（BKFHFHNAMES016）。上のマップでは、その名前を環境変数として扱います。
- このチューナーはネイティブ COBOL だけのもの（HRRTRHRTCF06）なので、インタープリターとネイティブ・コードはマッパーを読み、Java は読みません。

理由を示して拒否するもの：

- UNIX でのマッパー（MFEXTMAP は Windows の環境変数（HRENRHENVV01）にだけあり、UNIX の環境変数（BKCYCYAENV）にはなく、Object COBOL 4.1 も UNIX にはないとしています）、プラットフォームがわからないときのマッパー。
- `mfextmap.dat` と環境変数とで値が異なる名前、または大文字小文字の違いでだけ一致する名前（どちらが優先かをどのページも述べていないため）。
- 物理名の後ろのオプション、たとえば `(printer)`（どのページも説明していないため）。

`cobaltite-runtime` のテスト `external_file_mapper` がこれを固定します。

定数の名前は空白を保ちます。コンパイラが引用符で囲むためです（BKFHFHNAMES004）。データ項目の値が空白を含み、引用符で囲まれていないときは、ファイルを開くときに拒否します：

- BKFHFHNAMES005 は、Windows ではそのような名前を引用符で囲む必要があるとし、11.0 以前のどのページも、囲まないときに何になるかを述べていないためです（調べたもの：BKFHFHNAMES002、BKFHFHNAMES005、HRRTRHRTCF11 `filename_quote_char`、Server Express 4.0 SP2 の cyaenv、そして HRCLRHCALL0A。後者では名前は最初の空白で終わりますが、それはプログラム名です）。
- UNIX でも値を引用符で囲めます。引用符があるのは BKFHFHNAMES005 の Windows の例だけですが、HRRTRHRTCF11 はプラットフォームを示しておらず、以前はその例だけを根拠に拒否していました。

`cobaltite-runtime` のテスト `filename_mapping_of_micro_focus` と `quotes_and_escapes_of_the_configuration` がこれを固定します。インタープリター、ネイティブ・コード、Java は同じ動作をします。Java は構成を読まないので（下記）、デフォルトの引用符を使います。

調べて何も述べていなかったもの（2026-12-19）：Server Express 1.0 から 5.1、Net Express 3.0 から 5.1 WrapPack 1、Server Express 5.1 WrapPack 2 の fhname、Object COBOL 4.1（fhname 2.3、2.3.5、pradva 2.4、prwrit 1.12）、Enterprise Developer 3.0 から 11.0（BKFHFHNAMEU002、BKFHFHNAMES016 から BKFHFHNAMES019、HRLHLHPDF209、HRLHLHCLANU005、HRRTRHRTCF06）、Enterprise Developer 11.0 の英語 File Handling ページ、Server Express 4.0 SP2 の cyaenv と cyconf、Personal COBOL 1.1（1996）のサンプルと `oocobol.err`：

- `dd_` に渡す `ASSIGN TO EXTERNAL` の語の大文字小文字：HRLHLHCLANU005 は COBOL の語では小文字を大文字と等しいものとし、定数のない外部名は大文字に畳むとしていますが、external-file-reference は挙げていません。`dd_` が受け取る大文字小文字を述べるページはありません。Cobaltite はこの語を大文字として扱います。
- 区切り文字を含む名前の最後の要素が `$` で始まり、どの変数もマップしない場合：各 fhname はその要素を "together with the first slash" 取り除くと述べるだけで、最後の要素のときに何が残るかは述べていません。
- マッパーと環境変数とで値が異なる場合、および大文字小文字の違いでだけ一致する名前：fhname の Mapper File Location と BKFHFHNAMES017 は、ファイルがなければ環境変数だけを見ると述べ、BKFHFHNAMEU002 はマッパーの項目を拡張環境変数と呼びますが、両方にその名前があるときどちらが優先するかは述べていません。
- 物理名の後ろのオプション：BKFHFHNAMES016 と Net Express 5.1 の fhname の Mapper File Structure は、ファイル ハンドラー オプションの置き場所として `myfile "my file name(printer)"` を示しますが、これらのバージョンのどのページも、どんなオプションがあり何をするかを述べていません。

### Micro Focus のデバイス名

`device_name_detection` が TRUE（デフォルト、HRRTRHRTCF1S）のとき、ファイル名マッピングの後の名前がデバイス名であるファイルは、そのデバイス上で開かれます。名前は静的、動的、外部のどの割り当てから来てもかまいません（BKFHFHNAMES011）。どの名前が、どのプラットフォームで：

| 名前 | UNIX | Windows | 何か |
| --- | --- | --- | --- |
| `:CI:`、`stdin` | ✔ | ✔ | 標準入力。`ACCEPT` もこれを読む |
| `:CI`、`RDR` | 拒否 | ✔ | 同上 |
| `:CO:`、`stdout` | ✔ | ✔ | 標準出力。`DISPLAY` もこれに書く |
| `:CO` | 拒否 | ✔ | 同上 |
| `:CE:`、`stderr` | ✔ | ✔ | 標準エラー。`DISPLAY UPON SYSERR` もこれに書く |
| `ERR`、`ERR:` | 拒否 | ✔ | 同上 |
| `CON`、`CON:` | 拒否 | ✔ | コンソール：`OPEN INPUT` では標準入力、`OUTPUT` と `EXTEND` では標準出力 |
| `NUL`、`:BB` | 拒否 | ✔ | 書いたものは捨てられる |
| `LPT1`、`LPT2` | ファイル | 拒否 | プリンター |
| `PRN`、`LST`、`LPT`、`:LP`、`LPT3` 以降 | 拒否 | 拒否 | プリンター |
| `COM1`、`COM2` 以降、`AUX` | 拒否 | 拒否 | 通信ポート |
| `PUN` | 拒否 | 拒否 | 標準補助ストリーム |

名前の出どころ：

- UNIX ではデバイスは Server Express 4.0 SP2 のもので、大文字と小文字は書かれたとおりです（prdevc の 15.2.1）。`PRINTER` と `PRINTER-1` が割り当てられる `LPT1` と `LPT2` は、カレント ディレクトリのファイルです（prdevc の 15.2.3、BKCGCGRMCIS002F004）。HRRTRHRTCF1S（プラットフォームを挙げていない）と BKFHFHNAMES011 のほかの名前、およびこの 6 つの名前のほかの大文字小文字の書き方は、UNIX ではどちらが正しいかを述べるページがないので拒否します。
- Windows では、名前は Object COBOL 4.1 の 32 ビット ランタイム システムのもの（prdevc の表 14-1）と HRRTRHRTCF1S のもので、大文字と小文字を区別しません。BKFHFHNAMES011 と HHFLCHNAME05 が `con` と `lpt1:` を割り当てているためです。`CON`、`PRN`、`LPT1` から `LPT3`、`COM1`、`COM2` の後にはコロンを付けられ（BKFHFHNAMES011）、`ERR` も同様です（表 14-1）。
- プリンターとポートは、何がどう印刷または送信されるかを述べるページがないので拒否します。
- プラットフォームが分からないときは、両方で同じでない名前は拒否します。

デバイス上に置けるのは順ファイルと行順ファイルだけです（Object COBOL 4.1 prdevc の 16.2.2）：

- 相対ファイルと索引ファイルは拒否し、レコード長が可変の順ファイルも、そのヘッダーがそこで読み書きされるかを述べるページがないので拒否します。
- デバイスの `OPEN I-O`、標準出力・標準エラー・`NUL` の読み取り、標準入力への書き込みは、何をするかを述べるページがないので拒否します。
- レコードは `ACCEPT` が読む入力から読みます。行順ファイルは 1 行ずつ、ほかのファイルは最も長いレコードのバイト数ずつ読むので、`ACCEPT` はその後に来るものを受け取ります。書いたものは `DISPLAY` が書く先に、その順序どおりに出ます。
- `SORT` と `MERGE` の `USING` と `GIVING` も同じように読み書きします。
- `device_name_detection` が FALSE のときは、これらの名前はファイル名です。
- JVM COBOL はデフォルトで Micro Focus のファイル ハンドラーを使い（GUID-531C23B5）、そこには `LPT2` 以降のデバイスがありません（BKDNDNMIGRS006）。`device_name_detection` はネイティブ COBOL のチューナーなので、Java はデフォルトと同じくこれらの名前をデバイスとして扱います。

`cobaltite-runtime` のテスト `device_names_of_micro_focus` と `files_on_devices`、`cobaltite-interp` の `devices_of_micro_focus` と `device_name_detection`、`cobaltite-java` の `devices`、およびコンパイルしたプログラムの `devices-mf` がこれを確かめています。

### Micro Focus の実行時構成

実行時構成ファイルは、実行の開始時、最初の文の前に、規則 `run.configuration = "micro-focus"` によって読みます（Enterprise Developer 11.0 の HRRTRHRTCF01）。

ファイルの場所：

- COBCONFIG がファイルを示します。COBCONFIG がなければ、UNIX では `$COBDIR/etc/cobconfig`（Server Express 4.0 SP2 の cyconf の 14.2）、Windows では `$COBDIR\cobopt.cfg`（Net Express 3.1 の fhname の 3.5.3）です。
- プラットフォームがわからないときは、そのどちらかがある場合だけ実行を拒否します。
- ファイルがないことはエラーではありません（HRRTRHRTCF01）。

ファイルの中身：

- 各行は HRRTRHRTCF01S001 のとおりです：`set tuner=value`、`setenv name value`、`#` のコメントと空行で、1 行は 80 文字までです。0 で始まる数は 8 進数、`0x` で始まる数は 16 進数です（cyconf の 14.3）。
- 誤った行や、チューナーの範囲外の値は、COBRT079 と同じく実行を止めます（HRERRHRERR1T）。ただし、それより前に `cobconfig_error_report` を FALSE にしていれば、その行は飛ばします（HRRTRHRTCF04）。
- チューナーでない名前は報告しません（cyconf の 14.4）。大文字小文字の異なるチューナーは、大文字小文字を区別するかをどのページも述べていないので拒否します。
- `setenv` は UNIX で、環境より優先して、その実行の変数を設定します（HRRTRHRTCF01）。Windows とプラットフォームがわからないときは拒否します。

HRRTRHRTCF02 の 53 のチューナーのうち、次のものが Cobaltite の結果を変え、そのページのとおりに実装しています：

| チューナー | ページ | 働き |
| --- | --- | --- |
| `cobconfig_error_report` | HRRTRHRTCF04 | FALSE：その後の誤った行を飛ばす |
| `command_line_accept` | HRRTRHRTCF0R | TRUE：最初の ACCEPT は ACCEPT FROM COMMAND-LINE と同じく働き、標準入力上の行順ファイルの最初の READ はコマンド ラインを受け取る。その後のものは入力を読む（Micro Focus COBOL for UNIX の Passing the Command Line、MPE/iX 5.0）。ページの間で食い違うものは拒否する：ACCEPT が取った後の別のプログラムの ACCEPT や READ、READ が取った後の ACCEPT や別のファイルまたは別のオープンの READ、英数字でない項目への最初の ACCEPT、行順でないファイルの最初の READ |
| `current_year`、`current_month`、`current_day` | HRRTRHRTCF0V、HRRTRHRTCF0U、HRRTRHRTCF0T | `ACCEPT` と関数が得る日付。設定しない部分はコンピューターのまま |
| `current_hour`、`current_minute`、`current_second` | HRRTRHRTCF1A、HRRTRHRTCF1B、HRRTRHRTCF1C | 時刻について同じ |
| `datewarp_dynamic`、`timewarp_dynamic` | HRRTRHRTCF1D、HRRTRHRTCF1N | TRUE：日付または時刻は設定した値から時計のように進む |
| `device_name_detection` | HRRTRHRTCF1S | デフォルトの TRUE：デバイス名はデバイス（上のデバイス名を参照）。FALSE：ファイル名 |
| `environment_mapper` | HRRTRHRTCF06 | 上の外部ファイル マッパー。Windows だけ |
| `filename_quote_char`、`filename_escape_char` | HRRTRHRTCF11、HRRTRHRTCF12 | 上のファイル名の引用符とエスケープ文字 |

日付として成り立たないもの、たとえば 30 日の月での `current_day=31` や、一部を動的に、一部を静的に設定した日付または時刻は、そのときどうなるかをページが述べていないので拒否します。

`mainframe_floating_point`（HRRTRHRTCF1I、デフォルトは FALSE、ネイティブ COBOL だけ）と、それより優先される環境変数 `MAINFRAME_FLOATING_POINT`（「環境変数の設定はチューナーの設定よりも優先されます」、HCOMCMFLTPRUNNING）は、COMP-1 と COMP-2 の形式を決めます。`true` なら IBM 16 進数形式、それ以外の値なら IEEE です（「「true」以外に設定した場合は、「false」に設定した場合と同じ効果があります」、HCOMCMFLTPS006、HCOMCMFLTPS007。Server Express 4.0 SP2 の cyaenv）。

- 受け付けるもの：チューナーの FALSE と `true` 以外の変数の値。Micro Focus の規則が与えるのは IEEE なので（デフォルトの NONATIVE-FLOATING-POINT、HRCDRHCDIRBD）。
- 構成ファイルの `setenv` は環境より優先されます。
- 実行のすべてのプログラムが `NATIVE-FLOATING-POINT` でコンパイルされているときは拒否しません。それらは変数やチューナーが何であれ IEEE になるためです（HRCDRHCDIRBD、HCOMCMFLTPS002、HCOMCMFLTPS007）。1 つでもそれを持たないプログラムがあれば、実行は下記のとおり拒否します。
- 実行の開始時に拒否するもの：16 進数形式。変数が `true` のとき、または変数が設定されずチューナーが TRUE のときです。ページはその範囲（HCOMCMFLTPS010）と、結果が「IBMメインフレームと互換性のある」こと（cyaenv）を述べますが、実行がそれでどう計算するかも、そのデータ項目を DISPLAY すると何が表示されるかも述べていません。ここでは形式はプログラムを下げるときに決まります。
- 拒否するもの：`TRUE`、`True` など `true` の別の書き方。それが `true` とみなされるかをページが述べていないためです。
- JVM COBOL では MAINFRAME-FLOATING-POINT 指令が形式を決めます（GUID-1A961A27）。

2026-12-19 に確認したもの：HRRTRHRTCF1I、HRCDRHCDIRBD、GUID-1A961A27、HRENRHENVV01、BKCYCYAENV、HCOMCMFLPT、HCOMCMFLTPUSING、HCOMCMFLTPS002、HCOMCMFLTPRUNNING、HCOMCMFLTPEVAR、HCOMCMFLTPS005 から HCOMCMFLTPS008、HCOMCMFLTPS010（Enterprise Developer 11.0）、Server Express 4.0 SP2 の cyaenv。

ほかの 38 のチューナーは、それぞれのページによって一つずつ決めました（2026-12-19）。ページによれば速度、メモリー、トレース、ログ、ダンプ、デバッガー、またはプログラムの外の環境だけを変えるチューナーは、ページが認めるどの値も受け付けます。構文が認めない値は COBRT079 のように実行を止めます：

| チューナー | ページ | 実行の結果が変わらない理由 |
| --- | --- | --- |
| `default_cancel_mode`、`subsystem_cancel_mode` | HRRTRHRTCF0Y、GUID-F8CFC95F | 「プログラムの動作については、論理キャンセルでも物理キャンセルでも変わりはありません」 |
| `dynamic_dictionary_limit`、`memory_free_check_size`、`memory_strategy`、`shared_memory_segment_size`（8192 から） | HRRTRHRTCF10、HRRTRHRTCF0N、HRRTRHRTCF0O、HRRTRHRTCF18 | メモリーと、ここのプログラムが壊せないメモリーの検査。`memory_strategy` はページが認める組み合わせだけ |
| `core_filename`、`stackdump_on_error`、`stackdump_filename`、`debug_on_error`、`debugger_command`、`profile_behavior`、`mfpm_logging(option)`、`os_error_log` | HRRTRHRTCF1U、GUID-01F265AD、GUID-416FFB20、HRRTRHRTCF0W、HRRTRHRTCF0X、HRRTRHRTCF16、HRRTRHRTCF1L、HRRTRHRTCF1R | ダンプ、デバッガー、プロファイラー、トレース、Windows のイベント ログ |
| `signal_regime(sig)`、`signal_regime=1`、`reduce_java_signals`、`putenv_interface`、`no_mfredir`、`remote_64bit_access` | HRRTRHRTCF0J、GUID-CB638058、GUID-9725BA66、HRRTRHRTCF1Q、GUID-ECF9AC56 | 外からのシグナル、JVM のオプション、環境変数を設定する関数、_MFREDIR の検索、リモートのファイル システム |
| `lock_mode`、`printer_redirection` | HRRTRHRTCF0C、HRRTRHRTCF0E | ほかのプロセスのためにファイルにロックを置く方法（FILEMAXSIZE=4 のときだけ）、印刷行が Windows の印刷スプーラーを通るかどうか |
| `keisen_white`、`dbcs_text_enable_clip` | GUID-16C13212、GUID-348A29A9 | Windows の GUI ウィンドウでの色とピクセル |
| `mfpm_access_cancelled_data`、`mfpm_external_data31`、`entry_point_mapper_alias_exists_error`、`entry_point_mapper_search_order` | HRRTRHRTCF1J、HRRTRHRTCF1K、HRRTRHRTCF1P、HRRTRHRTCF1F | AMODE プログラム（AMODE 指令はここでは拒否）か、下で拒否するエントリ ポイント マッパーのときだけ意味を持つ |

`core_on_error` は 0 と 3、Windows では 131 も受け付けます。1、2、129、130 ではコア ファイルの後でファイルを閉じずにプロセスが終わり、ページは「データ ファイルが破損されることがあります」と言うだけで、どうなるかを述べていません。129 から 131 は Windows だけです（HRRTRHRTCF0M）。次のチューナーはデフォルト値だけを受け付けます：

| チューナー | ページ | ほかの値を拒否する理由 |
| --- | --- | --- |
| `acu_library` | GUID-DD639017 | そのとき aculibs が F-ERRNO などの外部項目に入れる値は filesys.def とファイル システムによるもので、どのページにもない |
| `ansi_input_mode` | HRRTRHRTCF03 | ANSI と OEM の文字セットにどの文字があるかは Windows のコード ページによるが、ページはそれを挙げていない |
| `arguments_are_initial` | HRRTRHRTCF0P | トリガー（`run`、`cobrun`）による実行と実行可能ファイルによる実行を区別するが、ここの実行はどちらでもない |
| `command_line_linkage` | HRRTRHRTCF05 | リンクされた実行可能ファイルでだけ働く。COMMAND-LINE-LINKAGE 指令は実装済み。デフォルトは Windows では FALSE、UNIX では TRUE なので、プラットフォームがわからないときは拒否 |
| `entry_point_mapper` | HRRTRHRTCF1E | マップする名前がどこから来るかを、ページは述べていない |
| `error_on_duplicate_entry_point` | HRRTRHRTCF1T | RTS 119 はプログラムのロード時に起きるが、それがいつかをページは述べていない |
| `intra_process_record_locking` | HRRTRHRTCF0S | FALSE はプロセス内で二度開いたファイルの共有とロックをオペレーティング システムに任せるが、ページはそれを述べていない |
| `screen_cols`、`screen_lines` | HRRTRHRTCF0F、HRRTRHRTCF0G | 画面は端末の画面か入力の記述の画面。0 が何か、コンソールがその大きさにできないときどうなるかを、ページは述べていない。デフォルトは書ける値ではないので、どの値も拒否 |
| `strict_file_locking` | GUID-0DC41FD2 | FALSE が戻す以前のロックと共有は述べられていない |

この構成はネイティブ COBOL のものです。JVM COBOL は COBCONFIGJVM を読みます。これは Java のプロパティ ファイルで、そのキーを挙げるページはありません（HRRTRHRTCF01）。そのため COBCONFIGJVM が設定されていると Java は実行を拒否します。`cobaltite-runtime` のテスト `tuners_of_the_configuration_file`、`where_the_file_is`、`date_and_time_of_the_configuration` 、`cobaltite-interp` の `run_time_configuration`、`cobaltite-java` の `configuration_of_jvm_cobol` がこれを固定します。ネイティブ・コードはインタープリターと同じです。

### 実行できるもの

| | 状態 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET` | ✔ `BY` の後に項目を持つ `INITIALIZE REPLACING` は `OCCURS DEPENDING ON` を持つ集団項目については不可 |
| `ROUNDED`、`ON SIZE ERROR` を伴う `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE` | ✔ Micro Focus（と RM/COBOL）では、マニュアルが値を未定義とする `ON SIZE ERROR` なしのサイズエラーでプログラムが終わります。`HOSTARITHMETIC`、`TRUNC`、バイトを保つ項目はそのページのとおり実行します（[semantic-rules.md](semantic-rules.md#micro-focus)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`CONTINUE`、`STOP RUN`、定数付きの `STOP`、`GOBACK` | ✔ |
| `MOVE`、`ADD`、`SUBTRACT` の `CORRESPONDING` | ✔ 項目のどれかが複数存在する名前を持つ場合、または転記のどれかが認められない場合は不可 |
| `ALTER` | ✔ `DEPENDING ON` を持つ `GO TO` のものは不可（cobc 3.2 は許す）。IBM と規格では、50 以降の節は、別の番号の節から制御が来るたびに最初の状態になる。ただしそれらの中の `PERFORM` から戻ってくる場合を除く。GnuCOBOL ではそれまでの状態のまま |
| `STRING`、`UNSTRING`、`INSPECT` | ✔ |
| `SEARCH`、`SEARCH ALL` | ✔ 文のない `WHEN`、および出現数を持つ項目を `VARYING` するものは不可 |
| `DISPLAY` | ✔ Micro Focus では、符号付きの `COMP-3`、独立していない `SIGN LEADING`、`COMP-X` は不可 |
| `CALL`、`CANCEL`、入れ子プログラム、`LOCAL-STORAGE` | ✔ 与えられたソース間で。その他は `--input` の記述どおり |
| 最初のプログラムのパラメータ | ✔ `--input` の記述どおり。`PARM` としても |
| Micro Focus の `ENTRY` | ◐ 名前だけのもの。一番外側のプログラムの中で、そのプログラム自体が呼ばれた後に。`USING` 付きのもの、前の文から制御が来るときはサポートしません。[mfunit.md](mfunit.md#entry) を参照 |
| `CALL` および `PROCEDURE DIVISION` の見出しでの `BY VALUE` と `RETURNING`、`OMITTED` | ◐ [後述](#by-value-と-returning)を参照 |
| 順ファイルと `LINE SEQUENTIAL` ファイル、長さの異なるレコード、`FILE STATUS` | ✔ Micro Focus では、そのマニュアルが記述するヘッダ付きで。ただしファイルの作成時刻は除く。短いレコードはヘッダ込みで 8 バイトを占める（こちらの解釈による） |
| 副キーを持つ索引ファイル | ✔ 順ファイルとして保持する；他の製品のものは読めない |
| 相対ファイル | ✔ GnuCOBOL と同じ形で保持する |
| ファイルの `SORT` と `MERGE`、`RELEASE`、`RETURN` | ✔ |
| 表の `SORT` | ✔ |
| `SORT-RETURN` | ✔ IBM では、何が起こるかマニュアルが示していない場合に 16 が入っているときは不可 |
| プログラム、`SORT`、`MERGE` の `COLLATING SEQUENCE` | ✔ `EBCDIC` は不可、索引ファイルについても不可 |
| `LINAGE`、`LINAGE-COUNTER`、`END-OF-PAGE` 付きの `WRITE` | ✔ `EXTERNAL` ファイルは不可。そのようなファイルを読むことも、プログラムが `LINAGE-COUNTER` を変えることもできない |
| `RECORD CONTAINS`。レコードと異なる長さのものも | ✔ |
| `RECORD DELIMITER`、`PADDING CHARACTER`、`VALUE OF`、`LABEL RECORDS` | ✔ |
| `CODE-SET` | ✔ ASCII の文字を持つアルファベットについてのみ |
| `SAME RECORD AREA` | ✔ |
| `LOCK`、`REEL`、`UNIT`、`NO REWIND` 付きの `CLOSE`、`NO REWIND` 付きの `OPEN` | ✔ テープはないので、`REEL` と `UNIT` はファイルを開いたままにし、`FILE STATUS` は 07 になる |
| `OPTIONAL` ファイル | ✔ |
| スイッチ：`UPSI-0` から `UPSI-7`、GnuCOBOL では `SWITCH-0` から `SWITCH-36` も | ✔ 最初はオフ、または `--switches` か `--input` の指定どおり |
| `DISPLAY`、`ACCEPT`、`ADVANCING` のための `SPECIAL-NAMES` の装置名 | ✔ `SYSPUNCH` は不可。`ADVANCING` では、IBM についてここでは次ページへの `C01` と同じ行への `CSP` だけを持つ。その他はプリンタに依存するため。GnuCOBOL ではすべて次ページへ進む。Micro Focus では `C01` から `C12`、`S01` から `S05`、`CSP` が `AFTER ADVANCING 1 LINE` として働く |
| 連結式（`&`） | ◐ Micro Focus と GnuCOBOL で、定数とレベル 78 の定数の連結式：それらの値を順につないだ 1 つの定数で、表意定数はほかの作用対象と同じ字類の 1 文字です。英数字と各国の定数を混ぜたもの、数値や `ALL` 付きの表意定数を含むもの、Micro Focus では 160 文字を超えるものは不可（HRLHLHCLANU014F006。cobc 3.2 は `-std=mf` でもそれより長いものを受け付けます）。ほかの作用対象を持つものはマネージド COBOL のもので、理由を示して拒否します：文字列でない作用対象は `ToString` または `toString` で変換されます（Visual COBOL 8.0 の GUID-CF8F85BD。そう述べるのはこの版だけ）が、それが `PIC X` の項目（末尾の空白を含むかどうか）や数値に何を与えるかは、Visual COBOL と Enterprise Developer 3.0 から 11.0 のどの言語リファレンスも述べていません。それより古いマニュアルには定数のものしかありません。構文解析し、その中の名前は検査します |
| `SPECIAL-NAMES` の `CLASS` | ✔ 文字は ASCII のもので、その番号も同様 |
| `SPECIAL-NAMES` の `NUMERIC SIGN` | ✔ 自身にも属する集団にも `SIGN` 句がない項目に対して。cobc 3.2 は `TRAILING SEPARATE` だけを受け付けます。GnuCOBOL でもほかの形は拒否しません |
| `READ PREVIOUS` | ✔ GnuCOBOL の索引ファイルについてのみ。上述を参照 |
| `LOCK MODE`、`SHARING`、`UNLOCK` とロックの句 | ◐ GnuCOBOL についてと、Micro Focus の `UNLOCK`（と `MS` での `LOCKING`）。他のプログラムは締め出さない。上述を参照 |
| デバッグ行、`USE FOR DEBUGGING`、`DEBUG-ITEM` | ✔ IBM ではそのマニュアルのとおり手続きについてのみ。GnuCOBOL と規格では項目とファイルについても。ただし cobc が項目を除外する場合は除く：`STRING`、`UNSTRING`、`INSPECT`、`ACCEPT`、`CALL`、`INTO`、`ADD` または `SUBTRACT CORRESPONDING` が変更するもの（`ALL REFERENCES` の場合を除く）；およびそれがある場合の `INTO`、`FROM`、`RELEASE`、`SORT` のキー、`UNTIL` 以外の `PERFORM` の句。項目の一部、および他の宣言部分の中でも不可 |
| ファイルのエラーに対する宣言部分：`USE AFTER ERROR` | ✔ `USING` と `GIVING` のファイルについては不可 |
| 報告書：`REPORT SECTION`、`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ COBOL 85 のもの。`CODE`、`GLOBAL`、および後の規格にあるもの、たとえば `PRESENT WHEN`、`OCCURS`、複数の列、`SOURCE` の式は不可。プログラムは `LINE-COUNTER` を変えられない。GnuCOBOL ではそれより少ない。上述を参照 |
| その他の宣言部分、宣言部分から外への `GO TO` | ✘ |
| 標準入力、日付、時刻からの `ACCEPT` | ✔ `--input` の記述どおりにも。IBM と規格では、80 文字を超える項目は 80 文字のレコードとして複数行を受け取る。ただし `FROM CONSOLE` は除く |
| 画面に対する `ACCEPT` と `DISPLAY`、`SCREEN SECTION` | ◐ Micro Focus（ACUCOBOL-GT のウィンドウ構文を含む）と GnuCOBOL について。[Micro Focus](#micro-focus-の画面) と [GnuCOBOL](#gnucobol-の画面) を参照 |
| コマンドラインと環境に対する `ACCEPT` と `DISPLAY` | ✔ GnuCOBOL と Micro Focus について。[上述](#コマンドラインと環境)を参照 |
| 通信モジュール：`CD`、`RECEIVE`、`SEND`、`ENABLE`、`DISABLE`、`PURGE`、`ACCEPT MESSAGE COUNT` | ✔ COBOL 85 規格について。GnuCOBOL でも同じように（cobc 3.2 はそれらに何もしない）；✔ レベル 12 までの Micro Focus（1985 年の部分は `COMS85` 付き）；✘ IBM（持っていない）；✘ Hitachi（その `CD` は OpenTP1 のデータコミュニケーション機能、3021-3-605-60 8 章）と Fujitsu（B1WD-3304-05ENZ0 2 章）も持っていない。[communication.md](communication.md) を参照 |
| COBOL 85 のすべての組込み関数 | ✔ |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`COMBINED-DATETIME`、`CONCATENATE`、`DATE-TO-YYYYMMDD`、`DAY-TO-YYYYDDD`、`DISPLAY-OF`、`E`、`EXP`、`EXP10`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`HIGHEST-ALGEBRAIC`、`INTEGER-OF-FORMATTED-DATE`、`LOWEST-ALGEBRAIC`、`NATIONAL-OF`、`NUMVAL-F`、`PI`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`STORED-CHAR-LENGTH`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TEST-FORMATTED-DATETIME`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`、`YEAR-TO-YYYY` | ✔ 有効でない日付、時刻、数字に対しては、GnuCOBOL が空白や 0 を返すところで、プログラムはエラーで終了する |
| `SUM(T(ALL))` のような、任意個の引数を取る関数に対する添字 `ALL` | ✔ cobc 3.2 は持っていないが、`--dialect GC` でも |
| 数値を返す関数の `DISPLAY` | ✔ GnuCOBOL について；IBM のマニュアルにはない |
| その他の組込み関数 | ✘ |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5`、編集項目 | ✔ |
| Micro Focus の `BINARY (n)`、`COMP-5 (n)` など、n バイトのもの | ◐ そのバイトが PICTURE のすべての値を保持できる場合は、ほかの 2 進項目と同じ；バイトがそれより少ない場合、収まらない数がどうなるかはどのページにもない（HRLHLHPDF40Q） |
| Micro Focus の式を持つレベル 78 定数 | ◐ 整数、`OCCURS` のない項目または定数の `LENGTH OF` と `SIZE OF`、および `LINKAGE SECTION` または `EXTERNAL` レコードの項目の `NEXT` と `START OF`。そのときはそのレベル 01 項目から数える（HRLHLHPDF40R、HRLHLHEXAM0B）。それ以外では `DATA DIVISION` の先頭から数えるが、そのレコードがどこにあるかは書かれていないので、同じレコードの中の 2 つのそうしたオフセットの差だけを計算する。`NEXT - START OF R` などで、レコード自体の配置は決まっているからである（Personal COBOL 1.1 の `widget.cbl`）；`OCCURS` を持つ項目の `LENGTH OF` が 1 回分の長さかどうかも書かれていない。これらと `DATE-COMPILED` は拒否される |
| `COMP-1`、`COMP-2` | ✔ ただし関数が整数を必要とする場所、`REMAINDER`、GnuCOBOL での `ROUNDED` は不可 |
| 国別項目、`PIC N` | ◐ IBM についてのみ。[上述](#プログラムの実行)を参照。Micro Focus では理由とともに拒否。[そこ](#micro-focus-の国別項目と-dbcs-項目)を参照。他の方言では必要なオプションを挙げるか、その項目がないことを述べて拒否。[そこ](#他の方言の国別項目と-dbcs-項目)を参照 |
| DBCS 項目、`PIC G` | ◐ IBM ではコードページに依存しないものだけ。Micro Focus では指令 `DBCS` のもと、ソースのコードページ（Shift_JIS または EUC-JP）で実行。拒否するものは[そこ](#micro-focus-の国別項目と-dbcs-項目)を参照 |
| `PIC U` | ✘ 三つの形のページを挙げて拒否（IBM：常に UTF-8。[そこ](#他の方言の国別項目と-dbcs-項目)を参照）。Micro Focus は 6.0（レベル 21）からそのページを挙げて拒否し、それより前はその版にないものとして拒否。[そこ](#utf-8-items-of-micro-focus)を参照 |
| `PIC X` と `PIC U` の `DYNAMIC LENGTH` | ✘ すべての方言でページを挙げて拒否：この項目の長さは実行時にゼロから `LIMIT` まで変わり、それを含む集団項目も同じです（IBM：Enterprise COBOL 6.4 Language Reference、pp. 177、195–196；Micro Focus：Visual COBOL 7.0 から 12.0 の GUID-281996F7；Hitachi：COBOL2002 言語 拡張仕様編 3021-3-605-60、22.5.1、p. 435；その他：ISO/IEC 1989:2014、13.18.19）。レイアウトはなく、`check` は `check.layout.length` を報告します。T0347 までは PICTURE どおりの固定長項目として配置し、実行していました。cobc 3.2 にはこの句がありません（どの `-std` でも構文エラー）。テスト：`crates/cobaltite-interp/tests/dynamic_length.rs` |
| ポインタ、`ADDRESS OF`、`ALLOCATE`、`FREE`、`BASED` | ◐ [上述](#ポインタ)を参照 |
| 集団項目の終わりにある `OCCURS DEPENDING ON` | ✔ |
| 後に何かが続く、または表の中にある `OCCURS DEPENDING ON` | ✔ IBM について：後にあるものは出現数とともに移動し、出現の長さはその中にあるものの長さになる。GnuCOBOL の `-std=ibm` では後に何かが続く場合だけで、レコードに `REDEFINES` がある場合は不可（cobc 3.2 がその場合に項目を見つけないため）。その他については不可：cobc は `-std=default` ではこれを拒否し、`-std=mf` では一貫していない。レコードに `SYNCHRONIZED` の 2 進項目もある場合、`RENAMES` の中、ファイルのキーとして、報告書の中、添字 `ALL` を伴う場合は不可。そのような項目の `INITIALIZE` は IBM ではエラー |
| `GLOBAL` のデータ、ファイル、宣言部分 | ✔ |
| `EXTERNAL` データ | ✔ IBM では `VALUE` 付きは不可 |
| `EXTERNAL` ファイル | ✔ すべてのプログラムが同じように記述し、その名前、キー、長さを持つ項目も `EXTERNAL` である場合 |
| `EXEC SQL`。`PREPARE`、`EXECUTE`、カーソルも | ◐ `--input` 付きでのみ。それが[返すもの](input.md#sql)を持つ |
| 複数行の、または次の行以外の `FETCH`、複数行の `INSERT`、`UPDATE`、`DELETE`、ホスト変数としての表 | ◐ [`--input` 付きで](input.md#複数の行と次でない行) |
| `DESCRIBE`、`PREPARE ... INTO` | ◐ Db2 の `SQLDA` について。`INPUT` とラベルは不可 |
| 記述子付きの `OPEN`、`FETCH`、`EXECUTE` | ◐ ポインタを伴う Db2 の `SQLDA` について。`SQLTYPE` 448、452、456、480、484、492、496、500、504。ホスト変数配列は `FETCH` の行セットと `FOR n ROWS` 付きの `EXECUTE` で可。コンパイルしたプログラムは IBM の 480（16 進）を拒否する |
| プロシージャの結果セット | ✘ |
| `EXEC CICS` | ◐ `--input` 付きでのみ；[一般的なコマンド](cics.md#コマンド)。`START` が開始するタスクは一つずつ、Cobaltite 独自の順序で実行される。API リファレンスが順序を CICS に任せているため。記述のリモートシステムの `SYSID` を持つファイルとキューのコマンドは、そのシステムのファイルとキューにシップされる。そこへの `START` は書き出されるだけで、`LINK` と `CANCEL` は拒否される（[機能シップ](cics.md#function-shipping)）。コンテナは IANA の名前か CCSID のコードページと `CONVERTST(NOCONVERT)` を受け付け、CCSID が変わるデータは拒否される。ただし UTF-16 の CCSID 1200、1201、1202 の間は変換する（[コンテナの変換](cics.md#conversion-of-containers)）。`CHARSET"EBCDIC"` では、文字が名前と CICS の設定するテキストだけのコマンドだけを EIB を EBCDIC にして実行し、記述だけが伝えるプログラムへの `LINK` と `XCTL` も実行して、その値を EBCDIC に変換して入れます。残りは拒否します（[CHARSET"EBCDIC"](cics.md#charsetebcdic)） |
| `EXEC DLI`、`CALL 'CBLTDLI'`、`CALL 'AIBTDLI'` | ◐ `--input` 付きでのみ。それが PCB、データベース、メッセージを持つ；[一般的な呼び出しとコマンド](dli.md#呼び出しとコマンド) |
| `JSON GENERATE`、`XML GENERATE` | ◐ IBM、Micro Focus、GnuCOBOL について。[XML と JSON](#xml-と-json) を参照 |
| `JSON PARSE`、`XML PARSE` | ◐ IBM と Micro Focus について；cobc 3.2 は持っていない |
| オブジェクト指向 COBOL：クラス、メソッド、`INVOKE`、オブジェクト参照 | ◐ IBM について、COBOL で書かれたクラスの。[上述](#ibm-のオブジェクト指向-cobol)を参照。Micro Focus について、COBOL で書かれたクラス（クラス拡張も）とクラスライブラリの Base、Behavior、CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32、PicXToObject、Callback、entryCallback、ExceptionManager、Filename、event の一部の、Server Express 2.0 による。[上述](#micro-focus-のオブジェクト指向-cobol)を参照 |
| `RECURSIVE` | ✔ IBM について。ただしポインタを伴うものは不可。Micro Focus では `LOCAL-STORAGE SECTION` を持つプログラムは再帰的であり、その中のプログラムも同様。`RECURSIVE` を持ち、その節を持たないプログラムは拒否する。マニュアルが、それは再帰的であるとも、`LOCAL-STORAGE SECTION` を持つプログラムだけが再び呼び出せるとも述べているため（HRLHLHPDFX02、HRLHLHPDF306） |

## Java への変換

`cobaltite java` は各プログラムから Java 17 以降用のクラスを一つ作り、サポートしていないものを含むプログラムを拒否（エラーに）します。`--dialect IBM` の規則と、`--dialect GC`、`--dialect ISO:1985` および `--dialect MF` の規則のほぼすべてに従います。別の規則を必要とするプログラムは、`run.arithmetic = "limited-31"` のように規則の名前を示して拒否されます：[todo.md](../todo.md#translating-to-java) を参照してください。

Micro Focus では次のものも含みます：

- `VALUE` のないデータが空白であること、40 桁の算術、数値の `DISPLAY`、数値の最後のバイトを符号ごと保持する `COMP-5` と `COMP-X`（`BINARY(n)` と `COMP-5(n)` も）。
- そのファイル（ヘッダー付きの長さの異なるレコードと `LINE SEQUENTIAL`）。
- レベル 78 の定数、`TYPEDEF`、`FDCLEAR`、`DECLARE`、パラメータ付きの節、ポインタも変換します。節の `BY REFERENCE` のパラメータは引数の記憶域そのものです。節がその引数を名前でも使う場合や、同じレコードを二度受け取る場合も同じです。
- 再帰的なプログラムも変換します。
- Micro Focus の `COMP-1` と `COMP-2` は、`cobaltite run` が実行する範囲で変換します：転記、指数付きの表示、集団項目の中での使用です。それらによる計算と比較はどちらも拒否します。
- 指令 `NCHAR` のもとでは、NCHAR 字類の項目（`PIC N`、`USAGE NCHAR`、`JAPANESE`）は、Java のランタイムに DBCS 項目がないので拒否します。`cobaltite run` はそれらを実行します（HRLHLHEDBC0O、HRLHLHEDBC0Y）。指令がなければ、全体として使われる集団項目の中の `USAGE NCHAR` または `JAPANESE` の項目は、その集団項目のバイトです。`cobaltite run` がそれらのほかの使い方をすべて拒否するためです。

| | 状態 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET`、`ROUNDED` と `ON SIZE ERROR` を伴う算術 | ◐ 指数は 1 から 100 の整数定数だけ、IBM では -100 から -1 も、また浮動小数点では任意。GnuCOBOL では任意の指数、Micro Focus では任意の整数。Micro Focus で値が未定義になる `ON SIZE ERROR` なしのサイズエラーは、`run` と同じくプログラムを終えます（[semantic-rules.md](semantic-rules.md#micro-focus)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`STOP RUN`、リテラル付きの `STOP`、`DISPLAY`、`SEARCH` | ✔ リテラル付きの `STOP` は SC27-8713-03 の 457 ページのとおり。画面を使う実行では拒否します |
| `PROGRAM COLLATING SEQUENCE`、`SORT` と `MERGE` の `COLLATING SEQUENCE` | ✔ 文字の比較、キー、`MAX`、`MIN`、`ORD-MAX`、`ORD-MIN`、方言の規則が求める場合は `ORD` と `CHAR` にも |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5`、編集項目、表、`P` を含む PICTURE。`COMP-6`（1 バイトに 2 桁、符号なし）と 1 バイトに 1 桁の項目（`COMP2"DECIMAL"` の `COMP-2`） | ✔ `P` を含む編集項目への `ROUNDED` は除く |
| `COMP-1`、`COMP-2` | ◐ IBM について、浮動小数点定数も。浮動小数点の関数と `ON SIZE ERROR` と一緒の固定小数点の除算は不可。`ARITH(EXTEND)` では `ARITH(COMPAT)` と同じく計算する場合のみ（SC27-8714-03、800 ページ） |
| `REDEFINES`、`RENAMES`、`IS NUMERIC` | ✔ |
| `VALUE` のないデータ | ✔ 初期値は `cobaltite run` と同じバイト（IBM では `LOW-VALUES` など）。バイトが数値でない `DISPLAY` または `COMP-3` の数値項目は、設定される前に使われうる場合だけ `Cobol.Area` になる |
| 全体として使われる集団項目 | ✔ 数値は、`cobaltite run` と同じく、その集団項目に入れられた文字を保つ。入れ子プログラムが読むレコード、および `CALL` が設定する集団項目についてはまだ不可：そこでは数値の中の空白はゼロになり、その他の数値でないものはプログラムを終了させる |
| `CALL`、`CANCEL`、`LINKAGE SECTION`、`LOCAL-STORAGE SECTION` | ◐ 一緒に与えられたプログラムについて。再帰的なプログラム（`RECURSIVE`、Micro Focus では `LOCAL-STORAGE SECTION` を持つものも）は、戻る前に（ほかのプログラムを通しても）再び呼べます。中にプログラム、パラメータ付きの節、`DECLARE` を持つものも同様です。ただしポインタを使うもの、節の `BY REFERENCE` のパラメータを持つものは、インタプリタが拒否するので除きます。ほかのプログラムは、そのように呼ばれうる場合は拒否します |
| ポインタ、`ADDRESS OF`、`SET ADDRESS OF` | ◐ ポインタは数、つまり `cobaltite run` が与えるアドレスなので、表示されるアドレスも同じです ²⁸ |
| `BY VALUE`、`RETURNING` | ◐ 項目はパラメータと同じ記述が必要。GnuCOBOL では項目付きの `RETURNING` は不可。`OMITTED` ✘ |
| Micro Focus の `ENTRY` | ◐ `cobaltite run` と同じ（[mfunit.md](mfunit.md#entry)）。項目中の名前による `CALL` も。`CANCEL` は新しいオブジェクトを作り、その入口点はプログラムの次の `CALL` を待ちます。そのほかに拒否するもの：ほかの文の中の文のブロックにある `ENTRY`（終わりのない `IF` の中など。HRLHLHPDF902 は JVM COBOL への変換時にこれを許可していません）、同じ文の中で `ENTRY` より前にある `NEXT SENTENCE`、そのとき実行中かもしれないプログラムや見出しの `USING` の後に項目があるプログラムの入口点の `CALL` |
| ソースのエンコーディング（Shift_JIS、EUC-JP）でのプログラム名、入口点名、メソッド名、ファイル名 | ◐ `cobaltite run` と同じように読みます（HRLHLHPDF902、HRLHLHOOXT07、BKFHFHNAMEU002）。リテラルは変換時に読み、バイトが文字でなければ拒否します。項目は実行時に、ランタイムにある WHATWG エンコーディング標準のデコーダー（`Cobol.nameOf`）で読みます。これは 1 バイトと 2 バイトのすべての列について `cobaltite run` のものと同じです（`names_in_source_encoding`）。UTF-8、Shift_JIS、EUC-JP、ISO-8859-1、US-ASCII だけで、ほかのエンコーディングは実行時に名前を読むところで拒否します。UNIX では ASCII を超えるファイル名はプログラムのバイトのままファイルシステムに渡ります。Java は文字しか渡せず、JVM がファイル名のエンコーディング（`sun.jnu.encoding`）でバイトにするので、そのバイトが違うときは拒否します（UTF-8 の JVM で動く Shift_JIS のプログラムなど）。確かめるのはファイル名のマッピングの後にファイルシステムに渡る部分なので、`dd_` が ASCII のパスにマッピングする日本語の要素は開けます。インタープリターがバイトを使うところ（プログラムが設定する変数、ファイル名の部分、UNIX で探すシステムの変数）では、複数のコードを持つ文字（Shift_JIS の X'ED40' と X'FA5C' はどちらも U+7E8A）のある名前を拒否します。クラスライブラリがデータから受け取る名前（"respondsTo" clbeha0m、"implements" clbeha0b、Callback clcalb06、entryCallback clentr09、SortedCollection）と、プログラムが設定する環境変数の名前と値（`DISPLAY UPON ENVIRONMENT-NAME` と `ENVIRONMENT-VALUE`、HRLHLHPDF80D。GnuCOBOL の `SET ENVIRONMENT`）も同じく読み、ファイル名のマッピングはシステムの変数より先にそれを読みます（BKFHFHNAMEU002）。コンポーネントフレームワークのシグナル、ソケット、メソッドの名前（clbase0a）も同じです。Callback の `getMessage` はプログラムのバイトを返します（clentr06）。インタープリターの `run_time_names_*` のプログラムを両方で動かして比べます（`check_groups`）。未対応：引数、コマンド行、環境変数からの `ACCEPT`、`DISPLAY UPON ARGUMENT-NUMBER` と `COMMAND-LINE` |
| `COMMON` と `GLOBAL` を伴う入れ子プログラム | ✔ |
| クラス、メソッド、`INVOKE`、オブジェクト参照 | ◐ Micro Focus の COBOL で書かれたクラス ²⁹。IBM は ✘：z/OS ではそのクラスは Java のクラスで、それらのための Java コードはそのクラスに合わせる必要があります。[Java への翻訳](java.md)を参照 |
| `SEQUENTIAL` と `LINE SEQUENTIAL` ファイル。複数のレコードレイアウトを持つものも | ✔ |
| `OPTIONAL` ファイル | ✔ インタプリタと同じ状態で。存在しないディレクトリについても |
| `WITH DEBUGGING MODE` のプログラムのデバッグ行 | ✔ |
| `USE FOR DEBUGGING` | ◐ 省かれます。`--debugging` なしの `cobaltite run` と同じです。Java にはデバッグのスイッチがありません |
| `INDEXED` と `RELATIVE` ファイル | ✔ `cobaltite run` と同じファイル；GnuCOBOL について `READ PREVIOUS` と `UNLOCK` |
| ファイルの `SORT` と `MERGE`、`RELEASE`、`RETURN` | ✔ |
| `RECORD VARYING ... DEPENDING ON` | ✔ |
| レコードと異なる長さの `RECORD CONTAINS` | ✔ `cobaltite run` と同じ：レコード領域は句の長さになり、すべてのレコードがその長さのとき、短いレコードの `WRITE` は領域の残りもファイルに書きます。`SORT` ファイルは除き、これがあると拒否します（IBM：SC27-8713-03、186-187 ページ；Micro Focus：HRLHLHPDF40J、HRCDRHCDIR5H） |
| ファイルのエラーの宣言部分：`USE AFTER ERROR` | ◐ `cobaltite run` と同じ。ファイルを持つプログラムを囲むプログラムの `USE GLOBAL` のものも。宣言部分が終わりに達する前に再び必要になることは、エラーの後に実行されている間にだけ見つかり、`PERFORM` が実行している間には見つからない |
| `ALTER` | ✔ `cobaltite run` と同じ。独立セグメントでも同じで、規則の定めるところで新しくします |
| 報告書：`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ `cobaltite run` と同じ。GnuCOBOL、COBOL 85 による IBM、Micro Focus |
| `CLASS`、表の `SORT`、`SORT-RETURN`、`SORT` ファイルでレコードと異なる長さの `RECORD CONTAINS`、通信モジュール、Micro Focus の `SIGN"EBCDIC"` と `CHARSET"EBCDIC"` | ✘ |
| スイッチ | ✔ 初期値は `cobaltite java --switches` が与え、すべてのプログラムがクラス `CobolSwitches` のスイッチを共有する |
| `LINAGE`、`LINAGE-COUNTER`、`END-OF-PAGE` 付きの `WRITE` | ✔ ページは `cobaltite run` と同じ。ただし外側のプログラムのファイルの `LINAGE-COUNTER` は不可 |
| `EXTERNAL` のデータとファイル | ✔ `cobaltite run` と同じく、すべてのプログラムが共有する。`EXTERNAL` レコードを前のプログラムより長く記述したプログラムは、そのレコードを使わなくても、最初に呼ばれたときに失敗する（T0317）。一緒に翻訳するすべてのプログラムで、`EXTERNAL` ファイルの記述、`FILE STATUS` の有無、`ADVANCING` の有無が同じでなければならない |
| `JSON` と `XML` の文 | ✘ |
| `STRING`、`UNSTRING`、`INSPECT`、`ACCEPT` | ✔ IBM では 80 文字を超える `ACCEPT` は不可。ただし `FROM CONSOLE` は除く |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`CHAR`、`CONCATENATE`、`CURRENT-DATE`、`DATE-OF-INTEGER`、`DATE-TO-YYYYMMDD`、`DAY-OF-INTEGER`、`DAY-TO-YYYYDDD`、`FACTORIAL`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`INTEGER`、`INTEGER-OF-DATE`、`INTEGER-OF-DAY`、`INTEGER-PART`、`LENGTH`、`LOWER-CASE`、`MAX`、`MIN`、`MOD`、`NUMVAL`、`NUMVAL-C`、`ORD`、`ORD-MAX`、`ORD-MIN`、`RANGE`、`REM`、`REVERSE`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`SUM`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TRIM`、`UPPER-CASE`、`YEAR-TO-YYYY` | ◐ `ORD` は 1 文字だけ、`TRIM` と `SUBSTITUTE` の結果の部分参照は不可、国別文字、および文字の関数に対する添字 `ALL` は不可 |
| `ACOS`、`ANNUITY`、`ASIN`、`ATAN`、`COS`、`EXP`、`EXP10`、`LOG`、`LOG10`、`MEAN`、`MEDIAN`、`MIDRANGE`、`PI`、`PRESENT-VALUE`、`SIN`、`SQRT`、`STANDARD-DEVIATION`、`TAN`、`VARIANCE`、`RANDOM`、`NUMVAL-F` | ◐ IBM と GnuCOBOL についてのみ |
| 添字 `ALL` | ✔ `SUM`、`MAX`、`MIN`、`RANGE`、`ORD-MAX`、`ORD-MIN`、`MEAN`、`MEDIAN`、`MIDRANGE`、`VARIANCE`、`STANDARD-DEVIATION` の中で。GnuCOBOL では `PRESENT-VALUE` の中でも、IBM では浮動小数点でも、計算される引数を伴う場合も |
| 数値を返す関数の `DISPLAY` | ◐ GnuCOBOL について、添字 `ALL` を伴うものも；`RANDOM` の `MEDIAN` は不可 |
| その他の組込み関数 | ✘ |
| 全体として使われる集団項目に対する `OCCURS DEPENDING ON` | ◐ 項目が符号を持たない場合のみ |
| `OCCURS DEPENDING ON` を持つ表の後にある項目、およびそれを中に持つ表 | ✘ |
| `EXEC SQL` | ◐ 入力の記述を使って `run --input` と同じく実行し、データベースなし：ホスト変数と指示変数（`COMP-1` と `COMP-2` も。IBM の規則では 16 進浮動小数点、Micro Focus の規則では 2 進浮動小数点）、SQLCA と SQLSTATE、`WHENEVER`、1 行の文、カーソル、動的 SQL、Db2 と Oracle 方式 4 の SQLDA、ANSI 動的 SQL の記述子、LOB と BFILE の文、SQLLIB のルーチン、および Pro*COBOL と OpenESQL の答えのほとんど。Oracle JDBC ドライバによる Pro*COBOL の `[database]`（ojdbc11、23.26.4.0.0 と Oracle Database Free 23.26.4 でテスト）。ドライバが OCI と違うことをするところは拒否（[java.md](java.md#jdbc-によるデータベース)）。DATE、RAW、BINARY_FLOAT、BINARY_DOUBLE は、カーソル変数のものも、データベースが作るテキストとして受け取り、`run` と同じ（T0344）。NLS_LANG と同じ文字セットのデータベースでは、ホスト変数のバイトはそのまま送り（oracle.sql.CHAR として、T0292）、CHAR データのテキストもそのまま受け取ります（`getBytes` で、T0314、[根拠](evidence.md#jdbc-bytes)）。これは AL32UTF8 のデータベースでのことで、ドライバがバイトを変換する JA16SJIS のデータベースでは、テキストを文字として送り（ただし文字ではバイトが保たれないホスト変数のテキストは、SQL 文では RAW として UTL_RAW.CAST_TO_VARCHAR2 に入れて送る。T0350。ブロック（そのホスト表を除く）、CALL、2000 バイト超では拒否し、orai18n.jar がなければ 2 つ目の接続も拒否、ORA-17056）、問い合わせの CHAR と VARCHAR2 の列は格納されたバイトとしてサーバーから受け取り（UTL_RAW.CAST_TO_RAW、T0337。そこでは結合の FOR UPDATE と WITH の関数は拒否します）、RETURNING のテキストとブロックがホスト変数やホスト表に返す値もそのバイトとして受け取り（DUMP、UTL_RAW.CAST_TO_RAW、T0353、T0358）、LONG の列とカーソル変数は DBMS_SQL で受け取り（T0357）、`run` と異なる結果になるものを拒否します（T0293、T0323）。32767 バイトを超える LONG、スクロール可能なカーソルの LONG や CHAR、VARCHAR2、LONG、NUMBER 以外の型の列と並ぶ LONG、そのような列と並ぶカーソル変数の CHAR データ、ブロックが全体として使うホスト表、テキストを持つ CALL はドライバが文字としてしか返さず、サーバーが末尾の JA16SJIS の第 1 バイトを落とすので拒否します（GUID-B53EF51C、T0353、T0357）。CLOB と文のテキストのコードは、バイトが変わってしまう場合は拒否します。未対応：`crates/cobaltite-java/tests/sql.rs` の `NOT_YET` に挙げるもの（MOVE を通した、記述にないパラメータのバイト、PL/SQL インタプリタのブロック、および OpenESQL の GEN-SQLCA が加える、プログラムの項目ではない SQLCA）。規則は第二の実装で、純粋な Java（`CobolSql.java`）；インタプリタと共有するテストが両者を同じに保つ（[java.md](java.md#exec-sql)） |

²⁸ Java でのポインタ：

- 変換するもの：`SET`、`SET UP BY` と `DOWN BY`（Micro Focus ではレコードの中）、すべての比較、`DISPLAY`、ポインタの `MOVE`、ポインタを含む集団項目の全体としての使用、`INITIALIZE`（`REPLACING DATA-POINTER` も）、ポインタを渡す `CALL`、`LINKAGE SECTION` とファイルのレコード。
- プログラムがアドレスを使うパラメータ（引数のある場所にあります。呼び出す側が自分のパラメータを渡すだけのときも同じ）、それに渡す `BY CONTENT` と `BY VALUE` の写し（呼び出しが終わるまで自分の記憶域を持ちます）。
- パラメータ付きセクションのパラメータ（`BY REFERENCE` は引数のある場所、`BY CONTENT` は引数ごとに自分の記憶域を持つ写し）。
- Micro Focus の `GIVING ADDRESS OF`、`ALLOCATE` と `FREE`、`SET ... TO ENTRY` とポインタによる `CALL`。
- `CANCEL` の後、および呼び出しの後の `LOCAL-STORAGE` でなくなった記憶域は、インタプリタと同じく、そのアドレスが使われたところでプログラムを終わらせます。
- 拒否するもの：ポインタが指すレコードを、アドレスが使われるパラメータに渡していくこと（Java にはどの記憶域にあるかわからないため）、ほかのプログラムの中のプログラムのアドレス。

²⁹ Java での Micro Focus のクラス：

- クラスライブラリの Base、Behavior、NilObject、CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、Association、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32、PicXToObject、そして Callback、entryCallback、Filename、Base の "raiseException" を含む ExceptionManager（その並べ替えメソッド、メソッド、プログラム、例外ハンドラはランタイムがコードに呼び出させる）。`run` と同じです。
- メソッドは自分自身を呼び出せます。メソッドの WORKING-STORAGE（そのすべての呼び出しが共有する）、クラスの `PROCEDURE DIVISION`、`WITH DATA`、`CALL` が登録するクラス拡張も扱います。
- 拒否：メソッドの WORKING-STORAGE の集団項目や領域、`WITH DATA` で継承する集団項目・表・再定義、クラス拡張のクラス WORKING-STORAGE または `PROCEDURE DIVISION`、データに集団項目や表を持つオブジェクトの "copy"、同じ段落の中で名前が大文字小文字だけ異なる二つのメソッド。
- `INVOKE` の `ON EXCEPTION` は Micro Focus の形式になく、IR が拒否します。

COBOL で定義されていないことが二つあり、`cobaltite run` と異なることがあります：`VALUE` のない項目に何が入っているか、および戻る前に再び実行される `PERFORM` です。後者については注意書きで示されます。

## プログラムのコンパイル

`cobaltite compile` は LLVM でネイティブプログラムを作ります（[native.md](native.md)）。これは `cobaltite run` と同じ動作をします。まだサポートしていないものを含むプログラムは、その位置を示して拒否されます。

| | 状態 |
| --- | --- |
| `MOVE`、`INITIALIZE`、算術と `COMPUTE`。`ROUNDED` と `ON SIZE ERROR` を伴うもの | ✔ `run` が持つすべての方言の規則で |
| `IF`、`EVALUATE`、あらゆる形の `PERFORM`、`GO TO`、`GO TO … DEPENDING ON`、`ALTER`、`EXIT`、`STOP RUN`、`GOBACK` | ✔ |
| 表、`OCCURS DEPENDING ON`、部分参照、編集項目、`COMP`、`COMP-3`、`COMP-5`、`COMP-1`、`COMP-2` | ✔ |
| `DISPLAY`、標準入力からの `ACCEPT`、日付、曜日、時刻の `ACCEPT` | ✔ |
| 画面での `ACCEPT` と `DISPLAY`、`SCREEN SECTION`、`CALL X"AF"` | ✔ 端末上で、または入力の記述の `keys` で |
| `INSPECT`、`STRING`、`UNSTRING`、`CLASS`、`PROGRAM COLLATING SEQUENCE` | ✔ |
| 組込み関数 | ✔ `EXCEPTION-STATUS` と `EXCEPTION-FILE` は不可 |
| スイッチ | ✔ `compile --switches` で |
| 定数または英数字項目中の名前による `CALL`、`CANCEL`、`LINKAGE SECTION`、入れ子プログラム、`GLOBAL`、`COMMON`、`INITIAL` | ✔ 一緒にコンパイルされたプログラム、および入力の記述が示すプログラムについて。`BY REFERENCE`、`BY CONTENT`、`BY VALUE`、`OMITTED`、`RETURNING`、`RECURSIVE`、`LOCAL-STORAGE`、およびプログラムへのポインタによるものも |
| Micro Focus の `ENTRY` | ◐ `run` と同じで、拒否するものも同じ（[mfunit.md](mfunit.md#entry)） |
| 順ファイル、行順ファイル、相対ファイル、索引ファイル：`OPEN`、`CLOSE`、`READ`（次、前、キーによる）、`ADVANCING` 付きの `WRITE`、`REWRITE`、`DELETE`、`START`、`UNLOCK` | ✔ `LINAGE`、長さが項目にあるレコード、宣言部分（ファイルのプログラムを囲むプログラムの `USE GLOBAL` のものも）、`EXTERNAL` ファイル、`INITIAL` プログラム中のファイルも。名前、FILE STATUS、RELATIVE KEY、レコードの長さが `LINKAGE SECTION` や `LOCAL-STORAGE SECTION` にあるもの、`OCCURS DEPENDING ON` によって移動するもの、またはポインタが示す位置にあるレコードの中にあるものも、インタプリタと同じく、使われるときに見つける |
| `EXTERNAL` データ | ✔ |
| 独立セグメント。方言がそう定める場合に `ALTER` が初期状態に戻すもの | ✔ |
| 引数、コマンドライン、環境（`ACCEPT … FROM ARGUMENT-VALUE`、`ENVIRONMENT` など、`SET ENVIRONMENT`） | ✔ プログラムは実行時に引数を受け取る |
| `USE FOR DEBUGGING` | ✔ プログラムの実行時に `COBALTITE_DEBUGGING=1` で有効にする。`run --debugging` と同じ |
| 定数付きの `STOP` | ✔ |
| `--input`（入力の記述）、`--mcs` | ✔ プログラムの実行時の `COBALTITE_INPUT` と `COBALTITE_MCS` として |
| `USING`、`GIVING`、`INPUT PROCEDURE`、`OUTPUT PROCEDURE`、`RELEASE`、`RETURN`、`SORT-RETURN` を伴う `SORT` と `MERGE`；表の `SORT` | ✔ |
| 報告書作成機能 | ✔ |
| 通信モジュール | ✔ 入力の記述のメッセージ、または `COBALTITE_MCS` のシステムで |
| ポインタ、`ADDRESS OF`、`ALLOCATE`、`FREE`、`BASED`、`PROCEDURE-POINTER`、`FUNCTION-POINTER`、`PROGRAM-POINTER`、`SET … TO ENTRY` | ✔ インタプリタと同じく、そのアドレスで |
| `EXEC SQL`。`PREPARE`、`EXECUTE`、カーソル、`DESCRIBE`、`SQLDA`、`WHENEVER` も | ✔ 入力の記述で。それが[返すもの](input.md#sql)を持つ。`run --input` と同じ |
| `EXEC CICS` | ◐ 入力の記述で。`run --input` と同じ。新しいリンクレベルのプログラムが、まだ `COMMAREA` を持つ記憶域またはアドレスが渡された記憶域を持つ場合、`LINK` はサポートしていないものとして実行を終了させる（[native.md](native.md) を参照）。`START` が開始するタスクは、`run` と同じく最初のタスクの後に来る。機能シップとコンテナのコードページは `run` と同じ。`CHARSET"EBCDIC"` では、文字が名前と CICS の設定するテキストだけのコマンドだけを EIB を EBCDIC にして実行し、記述だけが伝えるプログラムへの `LINK` と `XCTL` も実行して、その値を EBCDIC に変換して入れます。残りは拒否します（[CHARSET"EBCDIC"](cics.md#charsetebcdic)） |
| DL/I | ◐ 入力の記述での `EXEC DLI`。`run --input` と同じ。PCB は最初のプログラムのパラメータとして。`CALL 'CBLTDLI'` と `CALL 'AIBTDLI'` も |
| `JSON GENERATE`、`JSON PARSE`、`XML GENERATE`、`XML PARSE` | ✔ `run` と同じ |
| オブジェクト指向 COBOL | ◐ Micro Focus の COBOL で書かれたクラス、クラスライブラリの Base と Behavior、`NIL` と空のオブジェクト参照が指す NilObject、CharacterArray、ByteArray、コレクションのクラス、組み込みデータのクラス、クラス拡張、クラスの `PROCEDURE DIVISION`、`WITH DATA`、そして SortedCollection、Callback、entryCallback、Filename、Base の "raiseException" を含む ExceptionManager（その並べ替えメソッド、メソッド、プログラム、例外ハンドラは実行時ライブラリが呼び出す）を含む、`run` と同じ。実行時に拒否：Callback または entryCallback の "invoke" の `RETURNING` の後の、オブジェクト参照でないデータ項目。IBM は ✘ |

Linux と Windows でテストしています。[native.md](native.md#windows) を参照してください。Linux では、COBOL 85 テストスイートのうち、`IBM` の規則では 392 のプログラムすべてが、`GC` と `ISO:1985` の規則では 403 のうち 395 がコンパイルされます。除かれる 8 つは通信モジュールのもので、入力の記述を必要とします。それぞれが `cobaltite run` と同じ報告を出します。

## 比較の対象

| 対象 | 比較相手 | 結果 |
| --- | --- | --- |
| 構文木 | Java の Koopa、COBOL 85 テストスイートで | 記録した修正を除き同じ |
| `GC` の厳格モード | GnuCOBOL 3.2、その自身のテストスイートで | GnuCOBOL がコンパイルするプログラムのうち 7 つを指摘する |
| `GC` のレコードレイアウト | GnuCOBOL 3.2、ランダムなレコードの 12,266 項目 | 違いなし |
| 項目が使われる場所 | `cobc -Xref`、NIST スイートの 423 プログラム | 129,223 の参照のおよそ 97% が同じ；残りは抜き取りで確認 |
| `GC` でのプログラムの実行 | GnuCOBOL 3.2、算術、文字列、`SEARCH` を含むランダムな 179 プログラム | 出力 39,402 行、違いなし；GnuCOBOL の誤りは除く。[fuzz_cobc.rs](../../crates/cobaltite-interp/examples/fuzz_cobc.rs) を参照 |
| `GC` での索引ファイルと相対ファイル、`SORT` と `MERGE` | GnuCOBOL 3.2、そのために書いた 8 プログラム | 上で挙げた誤りと定義されていないものを除き同じ |
| `IBM` でのプログラムの実行 | `-std=ibm` 付きの GnuCOBOL 3.2、同じ種類のプログラム | 二つが同じ規則を持つところでは同じ；IBM のコンパイラとは比較していない |
| `ISO:1985`、`IBM`、`GC` でのプログラムの実行 | COBOL 85 テストスイート（NIST）、自己検査する 403、392、403 プログラム | すべて最後まで実行される。`ISO:1985` では 9,582 のテストが合格して失敗なし、`IBM` では 9,435 で失敗なし、`GC` では 9,546 で失敗 35（GnuCOBOL が規格と異なる動作をするところ）。`IBM` ではさらに 11 を除外（持っていないモジュールのため）；[詳細](../todo.md#the-cobol-85-test-suite) |
| Java への変換 | `cobaltite run`。算術と `MOVE` を含むランダムな 1,300 プログラム、`PERFORM` と `GO TO` を含む 1,900、レコード、`CALL`、ファイルを含む 200、入れ子プログラムと共有パラメータを含む 300、`OCCURS DEPENDING ON` を含む 300、長さの異なるレコードを含む 300；`GC` の規則で、商を含む 250、長さの異なるレコードを含む 150、キー付きファイルを含む 100、正確な結果を持たない関数を含む 8,900 の文（`IBM` でも 8,900）、それらに極端な値を与える 500、および算術、テキスト、制御の流れ、レコード、入れ子プログラムをそれぞれ約 100 | 同じ；`PERFORM` が戻る前に再び実行される場合は GnuCOBOL 3.2 と同じ |

構文のメッセージも比較している。“Incomplete parse” は Koopa と同じく、最後に一致したトークンの直後に出る。これは解析できなかったテキストより何行も前になることがある（例えば段落名の後のピリオド）。そのためコマンドラインはそのテキストの始まりも示し（“The text which could not be parsed starts at 9:5.”）、エディタと言語サーバはそこにエラーを示す。

## プラットフォーム

| | コマンドライン | デスクトップアプリケーション |
| --- | --- | --- |
| Windows 11、x64 | ✔ | ✔ |
| Linux | 未確認 | 未確認 |
| macOS | 未確認 | 未確認 |
