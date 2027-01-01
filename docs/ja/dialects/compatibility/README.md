# バージョンとサポート範囲

[English](../../../dialects/compatibility/README.md) · [简体中文](../../../zh/dialects/compatibility/README.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility/README.md`](../../../dialects/compatibility/README.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `ba59da53` です。

どの方言、バージョン、機能をサポートしているかを、各セルの出典とともに示します。

関連：[compatibility-notes](../compatibility-notes/README.md) · [dialect-versions](../dialect-versions.md) · [dialect-history](../dialect-history.md) · [evidence](../../evidence/README.md) · [文書の目次](../../README.md#文書の目次)

2026 年 12 月 13 日時点の状態です。[README](../../../../README.ja.md) に概要があります。

| 記号 | 意味 |
| --- | --- |
| ✔ | サポートしている |
| ◐ | 一部をサポート。バージョンについては：サポートしているが、別のバージョンの規則または不完全な一覧によるため、ずれることがある |
| ✘ | サポートしていない |
| – | 該当しない |

## 方言とバージョン

お使いのコンパイラとそのバージョンを探してください。表に**名前**がある場合、厳格モードはそのバージョンの規則に従います。`--dialect IBM:6.2` のように指定し、バージョンを省くと最新のものになります。方言の他のバージョンはすべて同じ規則になり、その規則は表で出典があるバージョンから来ています。バージョンがその方言の記憶域の規則を使うのは、その規則が成り立つとわかっているバージョンだけです：`MF:VC-2.1` から `MF:VC-2.3-U2`、`MF:VC-8.0` から `MF:VC-12.0`、`IBM:6.4`、`FUJITSU:10.2`（[dialect-versions.md](../dialect-versions.md)）。`--dialect MF:VC-2.3-U2` や `cobaltite.toml` の `dialect = "MF:VC-2.3-U2"` がこれにあたります。それ以外のバージョンでは `layout` と `run` が `--rules` を求め、レイアウトは ◐ です。一覧にないバージョン向けのプログラムも同じように構文解析され、文法が知らないテキストは読み飛ばされて報告されます。各バージョンがどれほど古いかは [dialect-history.md](../dialect-history.md) でわかります。

- **構文の出典**：その構文についての知識がどこから来ているか。そのバージョンを調べていない場合は*なし*。
- **厳格モード**：方言にない構文についての警告。
- **予約語**：予約されている名前も厳格モードが報告します。9.0 では、9.0 が新たに予約する八つの語の一つを名前として使うと、厳格モードでなくても警告が出ます。また厳格モードは、9.0 の名前が使う `defined_names` の十六の位置（`DECLARE` の局所名、`FUNCTION-ID`、`RD` と報告グループ、クラス、インターフェース、メソッド、プロパティ、デリゲート、列挙、イテレーター、値型、属性の名前、プロトタイプの名前）のあらゆる予約語を報告します。
- **レイアウト**：データ項目のオフセットと長さ。
- **比較**：コンパイラ自身の結果との比較。`–` はベンダーが[それを許可していない](#比較していないコンパイラ)か、コンパイラがない場合です。
- **資料**：そのバージョンのマニュアルが手元にあるか。リンク付きです：✔ 全体、◐ 一部、草案、または別の種類の文書、✘ なし。構文の出典より新しいことがあります。ファイルとその版は [reference](../../../../reference/README.md) にあります。

| 方言 | バージョン（名前） | 構文の出典 | 厳格モード | 予約語 | レイアウト | 比較 | 資料 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **IBM** | | | | | | | |
| Enterprise COBOL for z/OS | 3.x、4.1 | なし | ◐ | ◐ | ◐ | – | ◐ [3.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr00.pdf)（SC27-1408-00）、[3.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr10.pdf)（SC27-1408-01）、[3.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr20.pdf)（SC27-1408-02）、[3.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr30.pdf)（SC27-1408-03）、[4.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr40.pdf)（SC23-8528-00）の言語解説書。プログラミング ガイドはなし。構文図はまだ書き起こしていないため、構文はこれらに拠っていない（[注](../compatibility-notes/diagrams.md#ibm-diagrams)） |
| `IBM` | 4.2（`IBM:4.2`） | マニュアル | ✔ | ✔ | ◐ | – | ✔ [言語解説書](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf) |
| | 5.1（`IBM:5.1`） | 変更点の一覧 | ✔ | ✔ | ◐ | – | ◐ 補助の証拠として [5.1.1 の言語解説書](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr11.pdf)（SC14-7381-02、後のモディフィケーション レベル）と [6.4 の移行ガイド](https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf)。5.1.0 のものはなし（`igy5lr10` は 404、[evidence.md](../../evidence/README.md#browser-search-t0435)） |
| | 5.2、6.1、6.2、6.3（`IBM:5.2` ...） | 予約語、変更点の一覧 ¹ | ✔ | ✔ | ◐ | – | ✔ [5.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf)、[6.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf)、[6.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf)、[6.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf) |
| | 6.4（`IBM:6.4`） | マニュアルの一部；変更点の一覧 ¹ | ✔ | ✔ | ✔ | – | ✔ [言語解説書](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf) |
| | 6.5 | なし | ◐ | ◐ | ◐ | – | ✔ [言語解説書](https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/lrmvs.pdf)（SC27-8713-04、2026）、[日本語版](https://web.archive.org/web/20260608225319/https://www.ibm.com/docs/ja/SS6SG3_6.5/pdf/lrmvs.pdf)（2025）と[移行ガイド](https://web.archive.org/web/20260607084029/https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/mg.pdf)（GC27-8715-04）（[evidence.md](../../evidence/README.md#ibm-6-5-manuals)） |
| COBOL for OS/390 & VM、COBOL for VSE/ESA | 2.2、1.1 | なし | ◐ | ◐ | ◐ | – | ✔ OS/390 & VM 2.2：[言語解説書](https://publibfp.dhe.ibm.com/epubs/pdf/igylr205.pdf)（SC26-9046-04）、[プログラミング ガイド](https://publibfp.dhe.ibm.com/epubs/pdf/igypg205.pdf)（SC26-9049-05）、[移行ガイド](https://publibfp.dhe.ibm.com/epubs/pdf/igymg202.pdf)（SC28-1939-02）。VSE/ESA 1.1：[言語解説書](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268073.pdf)（SC26-8073-02）、[プログラミング ガイド](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268072.pdf)（SC26-8072-02） |
| ILE COBOL | IBM i 7.3 | マニュアル | ✔ | ✔ | ✘ | – | ✔ [言語解説書](https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf) |
| `ILE` | その他 | なし | ◐ | ◐ | ✘ | – | ◐ [1994 年の COBOL/400](https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf)、[V6R1 の言語解説書](https://public.dhe.ibm.com/systems/power/docs/systemi/v6r1/en_US/sc092539.pdf)（SC09-2539-06）、版にはまだ使っていない |
| OS/VS COBOL、VS COBOL II | | 個々の句 | ✘ | ✘ | ✘ | – | ◐ OS/VS COBOL：[IBM VS COBOL for OS/VS 2.4](https://mirrorservice.org/sites/www.bitsavers.org/pdf/ibm/370/OS_VS/cobol/GC26-3857-3_IBM_VS_COBOL_for_OS_VS_Rel_2.4_Aug83.pdf)（GC26-3857-3、1983、スキャン）。VS COBOL II のものはなし |
| **Micro Focus** | | | | | | | |
| Micro Focus COBOL | レベル 1 から 9（`MF:LEVEL-1` から `MF:LEVEL-9`）² | 予約語、マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ LEVEL II COBOL の言語リファレンス（レベル 1、1984 年と 1985 年）、HP MPE/iX 5.0 版 COBOL for UNIX（COBOL 3.2、1994 年 4 月の Issue 14、その予約語がレベル 1 から 9 を与える）の言語リファレンスと、その Additional Topics、User Guide、Getting Started、Compatibility Guide、Solaris 2.3 版と DG/UX 版 COBOL 3.2.20 のリリースノート（[dialect-versions.md](../dialect-versions.md#cobol-32-and-32j)）：[reference](../../../../reference/README.md) を参照 |
| `MF` | COBOL 3.2 と 3.2J（`MF:COBOL-3.2`） | 予約語、マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ HP が MPE/iX 5.0 向けに再版した 3.2 の言語リファレンス（1994 年 4 月の Issue 14）、その System Reference 第 1・2 巻（B2433-90044 と B2433-90046、1994 年 4 月の Issue 2：ファイル名マッピング、COBDATA、実行時構成ファイル、[execution.md](execution.md#environment-variables-of-files-for-micro-focus)、その 14 のランタイム チューナブル、[execution.md](execution.md#tunables-of-cobol-3-2)）、Solaris 2.3 版 3.2.20 のリリースノート。3.2J のマニュアルはなし（[dialect-versions.md](../dialect-versions.md#mf-3-2-version)） |
| | Object COBOL 4.1（`MF:OC-4.1`、`MF:LEVEL-10`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ Object COBOL 4.1、4.1.20 の言語リファレンスとほかの本：[reference](../../../../reference/README.md) を参照 |
| | Net Express 3.0（`MF:NE-3.0`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 日本語版 3.0 J の言語リファレンスと追加トピックの全体（PDF、構文図を含む）、および英語版の 27 ページ（図なし）。日本語版の構文図のうち後の版と同じものは文法と照合済み：[reference](../../../../reference/README.md)、[注](../compatibility-notes/diagrams.md#レベル-11-と-12-の本) を参照 |
| | Net Express 3.1、Server Express 2.0、2.2 SP1（`MF:NE-3.1`、`MF:SX-2.0`、`MF:SX-2.2`、`MF:LEVEL-11`） | マニュアル（一部）³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 言語リファレンスと、Server Express 1.0、2.0 のほかの本：[reference](../../../../reference/README.md) を参照 |
| | Net Express 4.0（`MF:NE-4.0`） | マニュアル（一部）³、DIALECT の設定（`MF`、`ANS85`。前後の版の本から推定、[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 日本語版 4.0 J の言語リファレンス全体（741 ページの PDF、構文図を含む）、および英語版の 26 ページ（図は 3 つ）。日本語版の構文図のうち後の版と同じものは文法と照合済み：[reference](../../../../reference/README.md)、[注](../compatibility-notes/diagrams.md#レベル-11-と-12-の本) を参照 |
| | Server Express 4.0 SP1（`MF:SX-4.0-SP1`） | マニュアル（一部）³、DIALECT の設定（`MF`、`ANS85`。前後の版の本から推定、[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 言語リファレンス、英語と日本語：[reference](../../../../reference/README.md) を参照 |
| | Server Express 4.0 SP2（`MF:SX-4.0-SP2`） | マニュアル（一部）³、DIALECT の設定（`MF`、`ANS85`。[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 言語リファレンス（日本語）、Server Express 4.0、5.0、5.1 の言語リファレンスの一部のページ：[reference](../../../../reference/README.md) を参照 |
| | Net Express 5.0、5.1、Server Express 5.0（`MF:NE-5.0`、`MF:SX-5.0`、`MF:NE-5.1`、`MF:LEVEL-12`） | マニュアル（一部）³、DIALECT の設定（`MF`、`ANS85`。[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ 5.0 の言語リファレンス、5.0 WrapPack 3 の言語リファレンスの一部のページ、5.1 WrapPack 1 の予約語、Server Express 5.0 と 5.1 の言語リファレンス（日本語）、Net Express 5.1 WrapPack 1 と Server Express 5.1 WrapPack 2 の言語リファレンス（英語）：[reference](../../../../reference/README.md) を参照 |
| | Net Express 5.1 WrapPack 2 から 6.0 SP1、Visual COBOL R1（`MF:LEVEL-13` から `MF:LEVEL-15`） | 各レベルで追加された予約語、マニュアル（一部）³、DIALECT の設定（`MF`、`ANS85`。前後の版の本から推定、[rhcdirb7、rhcdirb0](../../evidence/micro-focus.md#mf-dialect-before-16)） | ◐ ⁴ | ◐ ⁵ | ◐ ⁶ | – | ◐ Net Express 6.0、Server Express 6.0、Studio Enterprise Edition 6.0 の言語リファレンスの一部のページ：[reference](../../../../reference/README.md) を参照 |
| | Enterprise Developer 2.1、Visual COBOL と Enterprise Developer 2.2（`MF:VC-2.1`、`MF:VC-2.2`、`MF:LEVEL-16`） | 予約語、指令の既定値、DIALECT の設定、マニュアル ⁷、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ Enterprise Developer 2.1（英語、426 ページ、および日本語）と 2.2（日本語）の言語リファレンス、ファイル名マッピング、COBDATA、COBCONFIG_ と SEARCHONCREATE のページ（[execution.md](execution.md#ファイルの環境変数micro-focus)）：[reference](../../../../reference/README.md) を参照 |
| | 2.2 Update 1（`MF:VC-2.2-U1`、`MF:LEVEL-17`） | マニュアル ⁷、予約語、指令の既定値、DIALECT の設定、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス、予約語と `MFLEVEL`（日本語）、ファイル名マッピング、COBDATA、COBCONFIG_ と SEARCHONCREATE のページ（[execution.md](execution.md#ファイルの環境変数micro-focus)）：[reference](../../../../reference/README.md) を参照 |
| | 2.2 Update 2 と 2.3（`MF:VC-2.2-U2`、`MF:VC-2.3`） | マニュアル ⁷、予約語、指令の既定値、DIALECT の設定、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス、予約語と `MFLEVEL`（日本語）、ファイル名マッピング、COBDATA、COBCONFIG_ と SEARCHONCREATE のページ（[execution.md](execution.md#ファイルの環境変数micro-focus)）：[reference](../../../../reference/README.md) を参照 |
| | 2.3 Update 1（`MF:VC-2.3-U1`） | マニュアル ⁷、予約語、指令、DIALECT の設定、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンスとコンパイラ指令（日本語、amc `ED23U1`、索引 `manuals.asp` から）、その Visual Studio 版の違うページ、ファイル名マッピング、COBDATA、COBCONFIG_ と SEARCHONCREATE のページ（[execution.md](execution.md#ファイルの環境変数micro-focus)）：[reference](../../../../reference/README.md)、[dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus) を参照 |
| | 2.3 Update 2（`MF:VC-2.3-U2`、`MF:LEVEL-18`） | マニュアル ⁷、予約語、指令、DIALECT の設定、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ Enterprise Developer と Visual COBOL の言語リファレンスとコンパイラ指令（日本語、amc `ED23U2` と `VC23U2`、Eclipse 版）、Visual Studio 2015 版の違うページ、Visual COBOL のファイル ハンドラー構成（`extfh.cfg` とそのオプション、[execution.md](execution.md#micro-focus-のファイル-ハンドラー構成)）、ファイル名マッピング、COBDATA、COBCONFIG_ と SEARCHONCREATE のページ（[execution.md](execution.md#ファイルの環境変数micro-focus)）：[reference](../../../../reference/README.md)、[dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus) を参照 |
| | 3.0 と 4.0（`MF:VC-3.0`、`MF:VC-4.0`、`MF:LEVEL-19`） | マニュアル ⁷、予約語、DIALECT の設定、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display)、[`SUPPRESS` が何も残さないときの 3.0 の `JSON GENERATE` の `null`](../../using/json-null.md#suppress-が集団項目に何も残さないときmicro-focus) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 言語リファレンス（日本語）、環境変数と実行時構成（Windows の COBCONFIG_、[execution.md](execution.md#micro-focus-の実行時構成)）：[reference](../../../../reference/README.md) を参照 |
| | 5.0（`MF:VC-5.0`、`MF:LEVEL-20`） | マニュアル ⁷、予約語、DIALECT の設定、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 言語リファレンス（日本語）、環境変数と実行時構成（Windows の COBCONFIG_、[execution.md](execution.md#micro-focus-の実行時構成)）：[reference](../../../../reference/README.md) を参照 |
| | 6.0 と 7.0（`MF:VC-6.0`、`MF:VC-7.0`、`MF:LEVEL-21`） | マニュアル ⁷、予約語、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ✔ 言語リファレンス（日本語）：[reference](../../../../reference/README.md) を参照 |
| | 8.0（`MF:VC-8.0`） | マニュアル ⁷、予約語、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ [8.0](https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/) の言語リファレンス（日本語）：[reference](../../../../reference/README.md) を参照 |
| | 9.0（`MF:VC-9.0`、`MF:LEVEL-22`） | マニュアル ⁷、予約語、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）：[reference](../../../../reference/README.md) を参照 |
| | 10.0（`MF:VC-10.0`、`MF:LEVEL-23`） | マニュアル ⁷、予約語、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）、英語版の一部のページ（Qualification、Pointer Dereferencing、USAGE、OCCURS と記憶域のページ）、予約語（英語）：[reference](../../../../reference/README.md) を参照 |
| | 11.0（`MF:VC-11.0`） | マニュアル ⁷、予約語、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（日本語）、予約語（英語）：[reference](../../../../reference/README.md) を参照 |
| | 12.0（`MF:VC-12.0`、`MF:LEVEL-24`。`MF`） | マニュアル ⁷、11.0 の予約語、[メインフレームの方言を実行](option-effects.md#実行できるメインフレームの方言)、[`INDD` のファイルからの `ACCEPT`](option-effects.md#indd-のファイルからの-accept)、[`OUTDD` のファイルへの `DISPLAY`](option-effects.md#outdd-のファイルへの-display) | ✔ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ 言語リファレンス（英語）：[reference](../../../../reference/README.md) を参照。[Cumulative Changes 12.0](https://docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf) |
| ACUCOBOL-GT | 6 | マニュアルの一部 ³ | ◐ | ✘ | ✘ | – | ✘ |
| `ACU` | 8.1.3 | マニュアル ⁸、その 275 の[構文図](../compatibility-notes/diagrams.md#acucobol-diagrams) | ◐ | ✘ | ✘ | – | ◐ [リファレンスマニュアル](http://web.archive.org/web/2022/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf)、付録を除く |
| | 9.0 から 10.2.1 | リリースノート；8.1.3 と同じ（[注](../compatibility-notes/diagrams.md#acucobol-diagrams)） | ◐ | ✘ | ✘ | – | ◐ リリースノート。各版で加わったものは [dialect-versions.md](../dialect-versions.md)。10.1.1 と 10.2.1 のものもあり、構文は変えていない（[evidence.md](../../evidence/README.md#versions-and-iso-t0015)）。9.2.5、10.0、10.0.1、10.2 のリファレンスマニュアルと付録 B（予約語）、F（組み込み関数）。10.x のものは 5 MiB で切れたヘルプ ファイルから取り出したもので、リファレンスマニュアルのページは完全。8.1.3 の構文図とはまだ照合しておらず、構文は 8.1.3 と同じまま。9.0、9.1、9.2.0 から 9.2.4、10.1 のものはなし（[evidence.md](../../evidence/README.md#browser-search-t0435)） |
| RM/COBOL、`RM` | 12 ⁹ | マニュアル ⁸ | ✔ | ✔ | ◐ ⁹ | – | ✔ [12](http://web.archive.org/web/20260927113603/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf) |
| **Fujitsu** | | | | | | | |
| NetCOBOL | 10.2（`FUJITSU:10.2`） | マニュアル ⁹ | ✔ | ✔ | ✔ | – | ✔ [言語解説書](https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf) |
| `FUJITSU`、`FUJITSU64` | 10.4、11.0、11.1、12（`FUJITSU:10.4` ...） | 予約語、リリースノート、11.0、11.1、12.2 の構文図 | ✔ | ◐ | ◐ | – | ✔ [11.0](https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf)、[11.1](https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf)、[12.2](https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf)、[12.2 COBOL文法書](https://resources.global.fujitsu/software/manual/b1wd-3442/06z000/b1wd-3442-06z0.pdf)（B1WD-3442-06Z0、日本語）；✘ 10.4 |
| | 13（`FUJITSU:13`） | ユーザーズガイド ⁹ | ◐ | ◐ | ◐ | – | ◐ [ユーザーズガイド](https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf)と、V13 で加わったものを挙げる[リリース情報](https://resources.global.fujitsu/software/manual/b1wd-3695/01z000/b1wd-3695-01z0.pdf)（B1WD-3695-01Z0）。V13 の COBOL文法書は製品の中でしか読めず、ここにはない（[evidence.md](../../evidence/README.md#browser-search-t0435)）。[V13.0.0 Linux(64) ソフトウェア説明書](https://resources.global.fujitsu/software/manual/j2ul-s566/01z000/j2ul-s566-01z0.pdf)（J2UL-S566-01Z0）の 3.1 は、これ（cobrxl.pdf）を製品の CD-ROM に収めるとしている（[evidence.md](../../evidence/README.md#netcobol-acu-hitachi-t0009)） |
| NetCOBOL for .NET | | 個々の句 | ✘ | ✘ | ✘ | – | ✘ |
| **Hitachi** | | | | | | | |
| COBOL2002、`HITACHI`、`HITACHI64` | 記録なし ⁹ | マニュアル、拡張仕様編 04-70 の構文図 | ✔ | ✘ | ✔ | – | ◐ 拡張仕様のみ：[04-70](https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF)、[01-02 から 03-05](https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF)、日本語の変更履歴（[evidence.md](../../evidence/README.md#versions-and-iso-t0015)）；与えられた値でプログラムを実行、ファイルはまだ |
| **HP** | | | | | | | |
| NonStop COBOL | TNS/E | マニュアル | ✔ | ✔ | ✘ | ✘ | ✔ [マニュアル](https://support.hpe.com/hpesc/public/api/document/a00022741en_us) |
| `TANDEM` | TNS、TNS/X | なし | ◐ | ◐ | ✘ | ✘ | ✔ TNS/X：同じもの；✘ TNS |
| **オープンソース** | | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1、GnuCOBOL 2.0 | マニュアルの一部 | ◐ | ◐ | ◐ | ✘ | ◐ [1.1](https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf)、[初期の 2.0 の文法](https://gnucobol.sourceforge.io/guides/grammar.pdf) |
| `GC` | 3.2 | マニュアルとコンパイラ | ✔ | ✔ | ✔ | ✔ ¹⁰ | ✔ [マニュアル](https://gnucobol.sourceforge.io/)、3.2-dev のもの |
| | その他 | なし | ◐ | ◐ | ◐ | ✘ | ✘ |
| **規格** | | | | | | | |
| ISO COBOL | 1968、1974 | なし | ✘ | ✘ | – | – | ✘ |
| `ISO` | 1985（`ISO:1985`）¹¹ | NIST テストスイート、2014 年の草案 | ✔ | ◐ ¹² | ◐ ¹¹ | ◐ ¹³ | ✔ [FIPS 21-2 として](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf)、組み込み関数は [FIPS 21-3 として](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-3.pdf) |
| | 2002（`ISO:2002`） | 2014 年の草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2001 年の草案](http://web.archive.org/web/2002/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf) |
| | 2014（`ISO:2014`） | 草案 | ✔ | ✔ | – | ◐ ¹³ | ◐ [2009 年の草案](http://web.archive.org/web/20110721193009/http://www.cobolstandard.info/j4/files/std.zip)、[2010 年の FCD](https://www.open-std.org/jtc1/sc22/open/ISO-IECJTC1-SC22_N4561_ISO_IEC_FCD_1989__Information_technol.pdf)、予約語と関数は同じ |
| | 2023（`ISO:2023`） | 公開されている変更点の一覧 | ◐ | ✘ | – | ✘ | ◐ [サンプル](https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf)、目次のみ、[新機能の一覧](https://www.cobol.gr.jp/next_standard/standard006/)、関数と翻訳指示を除く（[evidence.md](../../evidence/README.md#versions-and-iso-t0015)） |

`IBM` などは `--dialect` に指定する値です。

方言のバージョンとしてではなく、補強の根拠としてだけ使うマニュアル：IBM COBOL for Linux on x86 1.2 の Language Reference SC28-3117-01 と Programming Guide SC28-3118-01（[reference](../../../../reference/README.md) にあります）。その用語集は桁をバイト位置としており（648 ページ）、UTF-8 のソースをコンパイルします（201、205 ページ）。これが UTF-8 のソースの桁をバイトで数える裏付けになります（[input.md](../../using/input/README.md#ソースのエンコーディング)）。`IBM` 方言ではありません。`IBM` 方言は Enterprise COBOL for z/OS です。

¹ 言語解説書と移行ガイドによるもので、各バージョンに更新（PTF）で追加されたものを含みます。更新で加わったものは、最初からあったものとみなします。

² 指令 `MFLEVEL`（11.0 からは `LANGLEVEL`）のレベルです（HRCDRHCDIR4E）。自分の予約語の表を持つ製品はそれぞれ一つのバージョンです（`MF:NE-4.0`）。レベルはその最新の製品を表し（`MF:LEVEL-12` は `MF:NE-5.1`）、製品のないレベルは最も近い製品を使います。一覧：[dialect-versions.md](../dialect-versions.md)。詳細：[compatibility-notes.md](../compatibility-notes/README.md#note-2)。

³ 残りは一般的な知識によるため、警告は本来あるべきものより少なくなります。

各方言の転記した構文図を、マニュアルの部ごとに、ページ、版、仕様、厳格モードが確かめることとともに一覧にしています：[syntax-diagrams.md](../syntax-diagrams.md)。

Micro Focus では、文法はここにある言語リファレンスに従います。3.0 から 11.0 はすべての構文図を文法と突き合わせ、テスト `diagrams_of_micro_focus` が確かめる仕様に書き写しました。3.0 より前の構文図は画像です。2.1 から 2.3 Update 2 の図は同じ仕様に入っていて、すべて一枚ずつ読みました（注 7）。2.1 より前の版は「一部」のままです。どの本があるか、何が足りないか、各構文図が何を変えたか：[compatibility-notes.md](../compatibility-notes/diagrams.md#micro-focus-diagrams)。

2.1 から 11.0 の日本語マニュアルは amc の索引 `manuals.asp` から取り、Cobaltite はその Eclipse 版を引用します（[dialect-versions.md](../dialect-versions.md#japanese-manuals-of-micro-focus)）。

- Visual Studio 版も同じページを載せています。文が違うページ（多くは Eclipse が JVM と書くところを .NET（ILGEN）とするもの）は、各版の最新 IDE の分を `reference/` に置いています。
- 2.1 から 2.3 Update 2 の指令は、`DBSPACE"MIXED"`、`NATIONAL`、`COMMAND-LINE-LINKAGE`、`EBC-COL-SEQ`、`cobol.dir`、`DBCS`・`PRESERVECASE`・`FASTINIT`・`SOURCE-ENCODING` の既定値、`ARITHMETIC` と `DBSPACE` の `$SET`（前者は 2.2、2.2 Update 1 とレベル 15 以前では不可、[表](options.md)を参照。後者はプログラムの中ではその行から）、`CHECKREFMOD` を拒否する理由ではそれぞれのページに従います。2.3 より後に加わった値（`SIGN`、`RECMODE`、`COMP`、`SOURCETABSTOP`、`DIALECT`、`CHECKDIV`、`PRINT-EXT` の値と 11.0 のパラメータ `ROCKET`）は、その製品より前では拒否します。`DIALECT` が設定する内容と、`DIALECT`・`RECMODE`・`PERFORM-TYPE` の名前 `COB370` は、2.1 から 5.0 まで各製品のページに従います（[一覧](../../evidence/micro-focus.md#mf-amc-ja-editions)）。`COMP5-BYTE-ORDER` は 2.1 ～ 2.2 Update 2 でだけ受け付けます（HRCDRHCDIRCD）。レベル 16 より前の `DIALECT"MF"` と `DIALECT"ANS85"` は各製品のオンラインヘルプの一覧を設定します（レベル 12 ～ 15 は Server Express 4.0 ～ 5.1、Net Express 5.0、5.1、REUZE Developer 6.0d）。レベル 11 では cyadir の表が設定する内容のために拒否し、レベル 10 までは `DIALECT` がないので拒否します（[dialect-versions.md](../dialect-versions.md)）。`FILETYPE"21"` は、そのページにこの値がある最初の製品である 2.2 Update 2 から受け付けます（HRCDRHCDIR37。それより前は 12 から 255 が予約済みです）。これがあると拒否するのは索引ファイルと `FILE STATUS` だけです（[execution.md](execution.md#micro-focus-のファイル-ハンドラー構成)）。`DIALECT"RM"` は、それが現れた 2.3 Update 1（GUID-FFB75D4D）より前では拒否し、したがって Server Express と Net Express でも拒否します。2.3 Update 1 以降は各版のページのリスト（2.3 Update 1 と 2 は 26 の指令、3.0 以降は 27）を設定します：2.3 Update 1 ではそのリストの `COMP"UNPACKED"` を拒否し、2.3 Update 2 以降は、この方言が変えるほかの動作をここで全部は実装していないため、この方言のあるプログラムは実行の前に拒否します（sjz1742952238557、[option-effects.md](option-effects.md)）。`COMP"UNPACKED"` は 2.3 Update 2 からの `COMP` の値で、`COMP` 項目に RM/COBOL 12 のバイト（1 バイトに 1 桁、符号バイトは 0Dh または 0Ch）を持たせます（[options.md](options.md)）。空の値の `ASSIGN-PRINTER`（すべての版で `()`、2.3 Update 1 以降は `""` も可）は、`ASSIGN TO PRINTER` のファイルに `SELECT` の名前を付け、`PRINT-EXT` の拡張子を加えます（[option-effects.md](option-effects.md)）。既定では、名前のない句は UNIX ではファイル `LPT1` に書き、`dd_LPT1` でマップされます。Windows では装置 `LST:` なので拒否します。
- `FILETYPE"21"` では、Enterprise Developer 2.3 から、すべてのファイルの状態が 93、98、99 を含めて RM/COBOL のものになります（BKCGCGRMSCS003）。9/007、9/009、9/018、9/021、9/029、9/041、9/042、9/129 は `UFI061` です。`extfh.cfg` の `INTEROP=RM` は、レコードの長さが同じレコード順ファイルで使え、ほかのファイルでは拒否します（GUID-D5474B13）。[RM/COBOL 向けのファイル](../../using/rm-files.md)を参照。
- `PERFORM-TYPE"OSVS"` と同類の値：節の終わりとその最後の段落の終わりは、Server Express 4.0 SP2 から（2.1 から 11.0 を含む）別の場所で、それより前のリリースでは同じ場所です（HRCDRHCDIR53、cyadir。[効果](option-effects.md)、[根拠](../../evidence/micro-focus.md#mf-perform-type-section-ends)）。`run` と `compile` は両方を実行し、Java はこれらの値を拒否します。
- `DBSPACE` の既定は製品で決まります。レベル 8 までは `NODBSPACE`、レベル 9 からは `DBSPACE` です。`MF"n"` がそれを変えるのはレベル 10 からです（[製品ごとの DBSPACE](option-effects.md#製品ごとの-dbspace)）。
- `LEVEL78-PREC` は、導入された 11.0 から受け入れます（chq1747658133654）。レベル 78 の演算子を算術式の順序で計算し、この指令がなければ左から右へ計算します（[options.md](options.md#level78-prec)）。レベル 78 の `**`、`B-AND`、`B-OR`、`B-XOR` も 11.0 から計算します。
- 条件名（レベル 88）の `VALUE` では、定数を書けるところならどこにでも、レベル 78 や `$SET CONSTANT` の定数名を書けます。単独の値、並び、`THRU` の両端、`FALSE` の後です。`ALL` と文字の定数名は、`ALL` とその定数と同じです（HRLHLHCLANU014F005。cobc 3.2 も同じ、実測）。`run`、コンパイルしたプログラム、Java、`check`、`lint`、グラフはどれもその定数として扱います。
- 算術式（添字の中のものを含む）の `B-AND`、`B-OR`、`B-XOR`、`B-EXOR`、`B-NOT` を、`run`、コンパイルしたプログラム、Java で実行します。作用対象は、符号のない 8 バイトまでの `COMP-5` と `COMP-X` の項目と数字定数です（HRLHLPDF603S002）。Server Express 4.0 SP2 と Net Express 5.0 で入ったので、それより前の版では厳格モードが報告します。拒否されるものは[ガイド](../../using/bitwise.md)にあります。
- `COPYDIR` と `NOCOPYDIR` は、導入された 11.0 から受け入れます（nge1742953117033）。COPYPATH のフォルダーより先にコピーブックを探すフォルダーです。プログラムのフォルダーかコピーブックのパスに同じ名前の別のファイルがあれば、どちらが先かを書いたページがないため、その `COPY` を拒否します（[sources.md](sources.md#cobcpy-と-copypath)）。
- `ODOSLIDE` で同じレコードにブール項目と可変長テーブルがあるとき、ページが許さない場合は拒否します。項目の後のテーブルは 5.0 からだけです（GUID-653C3E8B、HRCDRHCDIR4N。[効果](option-effects.md)）。
- 指令の値は製品に従います：`SSRANGE"2"` と `"3"` は 3.0 から、`COMP-6"3"` は 2.2 Update 2 からです（HRCDRHCDIR6Q、HRCDRHCDIR21、GUID-338E190E）。それより前の製品向けのプロジェクトが `SSRANGE"3"` を指定すると、ページを示して拒否します。ほかの二つは、そこでは点 `UDI073` と `UDI074` で、既定では拒否し、`unguaranteed` では受け付けます（[一覧](../dialect-versions.md)）。
- `HOST-NUMMOVE` と `HOST-NUMCOMPARE` の `"1"` と `"2"` は level 11 までの値で（Object COBOL 4.1 と Server Express 1.0 から 2.2 SP1 の cyadir）、どの版でも値のない形として受け付けます（[option-effects.md](option-effects.md)）。
- `DIALECT"ANS85"` はレベル 12 からどのバージョンでも受け付けます。4.0 まで設定する `COMS85`（HRCDRHCDIRB0）は、レベル 13 からは何も変えません。そこでは通信モジュールのあるプログラムを拒否します（[communication.md](../../execution/communication.md)）。
- `COBFSTATCONV`（HRCDRHCDIR1W）はどのバージョンでも受け付けます。ファイル状態を変換するモジュールは呼び出さないので、環境変数 `COBFSTATCONV` またはファイル ハンドラーの `CONVERTSTATUS` がモジュールを指定しているとき、実行を拒否します（[option-effects.md](option-effects.md#cobfstatconv)）。
- `NATIVE"EBCDIC"`（HRCDRHCDIR4I）はどのバージョンでも受け付けます。`CHARSET"EBCDIC"` がなければ、ASCII のデータを EBCDIC の順序で比較し、整列します（HRLHLHACHA01）。◐ `STANDARD-1`、`STANDARD-2`、`ASCII` 以外の符号系、`THRU` か番号のある `CLASS`、`IN` のない `SYMBOLIC CHARACTERS` はまだこれとともに使えず、`[`、`]`、`^`、`|` と `X"7F"` より上のバイトの順序が結果を決めるときは `UDI084` として拒否するためです。`unguaranteed` はコード ページ 37 の順序を取ります（[ガイド](../../using/directives.md#nativeebcdic-での文字の順序)）。
- `HOSTFD`（HRCDRHCDIR8S）はどのバージョンでも受け付けます。ファイルのレコード領域はファイルを開いている間だけ存在し、EXTERNAL ファイル、SORT ファイル、`SAME RECORD AREA` のファイルには影響しません。ファイルが開いていないときにその項目を使うことは既定で拒否し（`UFI039`）、`OPEN` 以来何も書き込んでいないバイト（`UFI040`）や、`READ` が読んだ短いレコードの後ろのバイト（`UFI041`）を使うことも同様です。`unguaranteed` では `HOSTFD` がないときと同じように領域を使います。[指令の効果](option-effects.md#hostfd)と[ファイルを開いている間のレコード領域](../../using/input/README.md#record-areas-of-files-while-open-micro-focus)を参照。
- UNIX でプロセスを起動するファイル名（`>`、`<`、`|`。BKFHFHNAMES012）は、Net Express 3.0 と Server Express 1.0 から実行します。2.3 Update 2 と 11.0 も含みます。12.0 は推定です。COBOL 3.2、Object COBOL 4.1、レベル 10 以前では拒否します。名前のない `ASSIGN TO PRINTER-1` は、UNIX ではどの版でもファイル `LPT2` です。`ASSIGN-PRINTER"filename"` は、どの版でも `ASSIGN TO PRINTER` のファイルに名前を与えます（HRCDRHCDIR1E、cyadir）。[Micro Focus のパイプ](execution.md#micro-focus-のパイプ)を参照してください。
- この二つの指令が加わった Object COBOL 4.1 では、`INDD` と `OUTDD` のファイルのレコードに入りきらない部分を捨てます（cyadir の `SYSIN`）。Net Express 3.0 と Server Express 2.0 以降では、`DISPLAY` は次の行に続き（HRLHLHPDF80D）、長すぎる行は `ACCEPT` を止めます。[INDD のファイルからの ACCEPT](option-effects.md#indd-のファイルからの-accept) と [OUTDD のファイルへの DISPLAY](option-effects.md#outdd-のファイルへの-display) を参照してください。
- 1 つの実行単位で同じパスを同時に開いた 2 つのファイルは、両方が `INPUT` でなければ状態が 9/065 になります。Net Express 3.0 と Server Express 1.0 からです（HRLHLHCPRO01U019、BKFHFHSHAFS012）。COBOL 3.2、Object COBOL 4.1、レベル 10 以前では `OPEN` で拒否します（`UFI024`）。`AUTOLOCK`、`FILESHARE`、`MS`、`RM`、`LOCK MODE`、`SHARING` では、両方がパスを開けます。Server Express 5.0 とレベル 13 以降では、レコードのロックと状態 9/068 があります（HRFLRHEXFH1W、BKFHFHSHAFS012）。`cobaltite run` での OpenTP1 の 2 つのプロセスも同じで、それぞれが独立した実行単位です（PCBL0114）。順ファイルの `EXTEND` にはロックがいらず、行順ファイルにはまったくいりません（HRLHLHPDF611）。レコードの記述が違う 2 つのファイル、1 つのファイルの 2 つのハード リンク、その間にディスク上で変更された索引ファイル、それより前の版では `OPEN` で拒否します。[Micro Focus のレコードのロック](execution.md#micro-focus-のレコードのロック)を参照。もう一方のファイルが削除したレコードに対する順アクセスの `REWRITE` と `DELETE` は既定で拒否します（`UFI028`、`UFI030`）。[1 つのパスで開いた 2 つの Micro Focus ファイル](execution.md#1-つのパスで開いた-2-つの-micro-focus-ファイル)を参照。
- `LOCK MODE`、`SHARING`、`OPEN ... WITH LOCK`、`READ` のロックの句、`COMMIT`、`ROLLBACK` を実行します（HRLHLHPDF209、HRLHLHPDFA07、HRLHLHPDFB03）。どの版でも同じですが、`SELECT` の `SHARING WITH READ ONLY` だけは、4.0 以降にありません。`LOCK MODE IS EXCLUSIVE`、または `MS` の `LOCKING IS EXCLUSIVE` か `NO LOCKING`（HRLHLHDMSO01U913、HRLHLHDMSO01U914、HRLHLHPDF61F）のあるファイルは、行順ファイルを除き、`INPUT` でも 1 度しか開けません。レコードのロックが必要になる 2 つ目の `OPEN` は、上の項目のとおりです。同じ実行のレコードを待つことになる `READ`（`WITH WAIT`、または `RETRYLOCK`）は、そこで拒否します。`RETRY` と、ファイルが持てない句（`COBCH0350` から `COBCH0352`）は実行の前に拒否します。[Micro Focus の LOCK MODE と SHARING](execution.md#micro-focus-の-lock-mode-と-sharing)を参照。
- `ASSIGN"EXTERNAL"` がないとき、`ASSIGN TO` の後の、プログラムが宣言していない語は、どの版でもプログラムが値を入れるデータ項目です（HRLHLHPDF209、BKFHFHNAMES005）。プログラムのほかの場所にその語がなければ、2.3 Update 1、2.3 Update 2、6.0 はその名前のファイルを開き（これらの版の HRCDRHCDIR1D）、`check` と `lint` が警告 `PRT004` を出します。ほかの版は既定で拒否します（`UFI027`）。Micro Focus 9.0 では、`UFI027` のメッセージは 9.0 のページを引き、コンパイラが `PIC X(255)` の項目を作り、プログラムが `OPEN` の前に値を入れる必要があることと、三つの方法を示します。レベル 10 より前では、項目の大きさが述べられていないため、このような項目を既定で拒否します（`UFI032`）。[execution.md](execution.md) を参照。
- `READ PREVIOUS` は、どの版でも相対ファイルと索引ファイルで実行します（HRLHLHPDFB03、[Micro Focus の READ PREVIOUS](execution.md#micro-focus-の-read-previous)）。最初のレコードより前にレコードが見つからなかった後の `READ NEXT` は、既定では拒否します（`UFI038`）。
- 同時に進む 2 つの実行が 1 つの相対ファイル、索引ファイル、順ファイルを開くと、両方が `INPUT` でなければ、2 つ目の `OPEN` の状態は 9/065 になります。どの版でも同じです（HRLHLHCPRO01U019、BKFHFHSHAFS012）。`AUTOLOCK`、`FILESHARE`、`MS`、`RM`、`LOCK MODE`、`SHARING` によって両方が開ける場合、1 つの順ファイルに複数の実行が追加でき（HRLHLHPDF611）、レコード順ファイル、相対ファイル、索引ファイルは `I-O` でも開けます。そのときはレコードのロックと状態 9/068 があり（BKFHFHSHAFS012）、`READ` が待つこともできます（HRLHLHPDFB03）。相対ファイルと索引ファイルの変更は `<name>.cobaltite-records` に保たれ、最後に書ける実行が `CLOSE` でデータファイルに書き込みます。ロックできない場合も続け、書き込む実行では警告を出します。[1 つの Micro Focus 相対ファイルまたは索引ファイルを使う 2 つの実行](execution.md#1-つの-micro-focus-相対ファイルまたは索引ファイルを使う-2-つの実行)を参照。
- GnuCOBOL、IBM、ISO 1985 のすべての版：ある実行が書いている相対ファイルと索引ファイルは、ほかの実行では開けません。同時に開けるのは `INPUT` どうしだけです。`OPEN` の状態は 61（GnuCOBOL。cobc 3.2 の相対ファイルと同じ）か 93（IBM。Enterprise COBOL 6.5 Language Reference、312 ページ）で、ISO 1985 では実行が止まります。◐ GnuCOBOL の順ファイルはロックを作りません：まだ実装していません。[手引き](../../using/other-results.md#別の実行が開いている相対ファイルと索引ファイル)を参照してください。
- IBM と ISO 1985 のすべての版：1 つの実行の 2 つの `SELECT` が同じ索引ファイルを開いているときは、そのレコードを共有するので、変更は失われません（SC23-6855-02、194 ページ。X3.23-1985、IX-33）。キーが違えば、一方が書ける間は 2 つ目の `OPEN` が 39 になります。レコード長が違えば、相対ファイルでも常に 39 です。`INPUT` と同時の `OUTPUT` は別です。GnuCOBOL では、レコード長が違うと実行が止まります。2 つのハードリンクも 1 つのファイルとして扱いますが、名前がどのファイルを指すかを示さないドライブでは別です。Windows でも別で、`CLOSE` がその名前に新しいファイルを作り、もう一方のリンクには古いレコードが残ります。GnuCOBOL では cobc 3.2 と同じく最後の `CLOSE` が残ります。[手引き](../../using/other-results.md#1-つの索引ファイルの-2-つの-select)を参照してください。
- Micro Focus のプログラムが作成する索引ファイルは自分のキーを記録し、違うキーのプログラムは 39 になります（HRLHLHPDF209、HRLHLPDF613U907）。`run`、コンパイルしたプログラム、Java のどれでも同じです（どの版でも同じ）。記録のないファイルは、レコードがキーと矛盾するときだけ 39 で、それ以外は 00 です：[索引ファイルとそのキー](../../using/indexed-files.md)。[options.md](options.md) の `KEYCHECK` を参照してください。
- `ALTERNATE RECORD KEY` の `SUPPRESS` は、どの版でも、`run`、コンパイルしたプログラム、Java で実行します（fhmisc、HRLHLHPDF209）。可変長レコードでも同じで、COBOL/2 1.2 からの機能です（COBOL 3.2 の changes.1）。キーが抑制する文字だけからなるレコードは、そのキーの索引に入らず、2 つ目の `WRITE` の状態は 00 です。異なる文字からなる値は拒否します（`UFI057`）。`DUPLICATES` のないキーも拒否します（`UFI058`）：[副キーの抑制される値](../../using/sparse-keys.md)。
- `OPEN INPUT REVERSED`、`DELETE FILE`、`START WITH SIZE`、複数の部分からなるキー、`ASSIGN TO LINE ADVANCING FILE`、`ASSIGN TO DISK` は、`run`、コンパイルしたプログラム、Java で実行します（HRLHLHPDFA07、HRLHLHPDF80C、HRLHLHPDFC05、HRLHLHPDF209）。`REVERSED` は固定長レコードのレコード順ファイル、`SIZE` は索引ファイルのためのものです。相対レコード 0 の `WRITE` は 9/129 です。ページにないことは、既定で、またはどのレベルでも拒否します（`UFI064` から `UFI067`、`UFI069`）：[ファイル](../../using/files.md#実行が終わるファイルの文)。
- ファイル ハンドラー構成ファイルの `IDXFORMAT` と `KEYCHECK` を指令より優先するかはリリースによります。Server Express と Net Express ではファイルが優先します。`IDXFORMAT` では、Enterprise Developer と Visual COBOL は指令が優先し、COBOL 3.2 以前とレベル 13 から 15 は未確定です（`UFI050`）。`KEYCHECK` では、その他のリリースはすべて未確定です（`UFI051`）。`run`、コンパイルしたプログラム、Java に当てはまります。[execution.md](execution.md#directives-and-the-file-handler-configuration-file) を参照してください。
- `$SET` の指令は、ページが定める場所に書きます。ページが `$SET: Any` とする指令はどこにでも書けます。たとえば `REMAINDER`、`RETRYLOCK`、`SWITCH-TYPE` は二つの文の間に書けます（HRCDRHCDIR96、HRCDRHCDIR5P、HRCDRHCDIR6V）。Server Express の `REMAINDER` は最初のコード行より前だけです（cyadir）。`JVMCLASSPATH` は 2.3 から 2.3 Update 2 では `$SET` に書けず、11.0 より前も同じに扱い、11.0 からは先頭に書きます（GUID-1DEEB8CC）。`NLS-CURRENCY-LENGTH` は 2.3 から先頭に書き、値を付けた形は何も変えず、最初のコード行より後ろでは拒否します（GUID-6508FD4C）。宛先のない `LIST`、`NOLIST`、`PRINT`、`NOPRINT` はどこでも書けます。`LIST"filename"`、`LIST()`、`PRINT"filename"`、`PRINT()` は `$SET` に書けず、受け付けて `PRT003` を出します（HRCDRHCDIR43、HRCDRHCDIR57）。まだ対応していないのは、別の値の `SWITCH-TYPE` の前と後ろの両方でスイッチを使う場合です。先頭に書くべき指令は、何も変えないものでも後ろでは拒否します。`$SET` に書けない指令は、何も変えなければ `check` の注記と `lint` の警告 `PRT003` とともに受け付けます（[ガイド](../../using/directives.md#プログラムの途中の指令)）。
- ディスクがいっぱいのとき、ファイル状態は 9/007 で、書き込みを行う各文と `CLOSE` で返ります：COBOL for UNIX（MPE/iX）、Object COBOL 4.1、Net Express 3.0 と 3.1、Server Express 1.0、2.0、4.0 SP2、Visual COBOL 2.3 Update 2 から 12.0（system-reference-2-62、fhstat、fhfsta、BKFHFHFSTAS008、hfq1742952287070）。ここにあるほかの版のページには記述がなく（[該当する版](../../evidence/micro-focus.md#mf-full-disk)）、それらの版にも同じ状態を使います。指令 `WRITETHROUGH`（HRCDRHCDIR7D）またはファイル ハンドラーの `WRITETHRU=ON`（HRFLRHEXFH26）を使うと、`WRITE`、`REWRITE`、`DELETE` 自身が返します。[ディスクがいっぱいのときの状態](execution.md#the-status-of-a-full-disk)を参照してください。
- フォルダーに対する `OPEN OUTPUT` は 9/021、存在しないフォルダーの中への `OPEN OUTPUT` は 9/009 で、どの版でも同じです。保存しているページは Server Express 2.0 と 4.0 SP2（emrunt）のもので、ほかの版にも当てはめています。[OPEN OUTPUT とフォルダー](execution.md#open-output-and-folders)を参照。
- 行順ファイルへの `WRITE BEFORE ADVANCING` は、Object COBOL 4.1 から、1 行なら、UNIX ではそれより多くても実行します（HRLHLHPDFC0E）。`AFTER`、`PAGE`、0 行と、Windows での 2 行以上は既定で拒否します（`UFI042`）。COBOL 3.2 以前ではこのファイルにこの句を使えないので（file.1）、`ADVANCING` をすべて拒否します。[execution.md](execution.md) の LINE SEQUENTIAL ファイルの節を参照。
- ディスク上の固定形式のレコード順ファイルでは、`ADVANCING` のある `WRITE` と並ぶ、この句のない `WRITE` はレコード領域だけを書きます（HRLHLHPDFC0E、COBOL for UNIX 5.0 の system-reference-2-54）。可変形式、装置、EBCDIC のデータでは、述べたページがないので、プリンターと同じく `AFTER ADVANCING 1 LINE` として扱います。[ファイル](../../using/files.md#advancing-のある-write-とない-write-が混在する帳票)を参照。
- `INPUT`、`OUTPUT`、`I-O`、`EXTEND` に対する `USE` は、どの版でも X3.23-1985（VII-51、X-34）に従って実行します。`USE` のページ（HRLHLHPDFC0C）はどのファイルのためかを述べていないからです。`SORT` と `MERGE` は、どの版でも `USING` と `GIVING` のファイルのためにこの手続きを実行します（HRLHLHPDFC04、HRLHLHPDFA01）。ページが述べていない場合は既定で拒否します（`UFI043`、`UFI044`、`UFI060`）。[Micro Focus のファイル](../../using/files.md)を参照。
- すべての版のファイル状態：読み取り専用のファイルの `OPEN I-O` や `EXTEND` は 37（HRLHLPDF613U907）、存在しないフォルダーでファイルを作る `OPEN` は 9/009（HRERRHRERR0B）、同じ長さのレコードのファイルの終わりにある不完全なレコードは 9/018 で、その後の `READ` は 46（HRLHLPDF613U908）。既定で拒否するもの：行をより短い行で `REWRITE` すること（`UFI009`）、存在しないフォルダーでファイルを作らない `OPEN`（`UFI055`）。[ファイル状態](../../using/file-statuses.md)を参照。
- `NCHAR` のもとで、DBCS 文字だけの引用符付き定数はレベル 15 までは NCHAR 定数、2.1 からは英数字です。旧製品の不具合で、Visual COBOL で修正されました（AMC ホワイトペーパー「Visual COBOL アプリケーション互換性ガイド」6.1 の No. 2、[national-dbcs.md](national-dbcs.md)）。その `FUNCTION LENGTH` は 2.1 からバイト数を返します。15 までの `NCHAR` のもとでは点 `UNC020` で、すべての DBCS 定数と NCHAR 定数の `LENGTH` と同じく既定では拒否します。DBCS 項目と NCHAR 項目の `LENGTH` は文字数を数えます（[証拠](../../evidence/README.md#length-nchar-t0443)）。テスト：`nchar2_quoted_dbcs_literal_white_paper_6_1_2`、`nchar2_quoted_dbcs_literal_length_white_paper_6_1_2`、`nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`、`dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`、`nchar_item_length_characters_lhedbc01_white_paper_074`、`length_dbcs_refused_mf32_language_reference_48`。
- `RETURNING` の項目を最初のパラメータにする呼び出し規則 1024（`DEFAULTCALLS"1024"`、`CALL-CONVENTION 1024`）は、2.1（レベル 16）から実行もコンパイルもできます（HHMXCHMIXL19、HRCDRHCDIR2M）。それより前の版では、見つかったページでビット 10 が予約なので拒否します。Net Express 4.0 から 5.1 と Server Express 4.0 から 5.1 については推定です。見出しの `RETURNING` の数字でない項目には、ソースに規則 1024 のプロトタイプが必要です（sjz1742952238557）。Java はどの版でも拒否します。[呼び出し規則 1024](execution.md#the-call-convention-1024)を参照してください。
- `>>IF` と `>>EVALUATE` は、レベル 11 と 12 のうち Server Express 4.0 SP2 までのマニュアルにあり、次に現れるのは 5.0（レベル 20）からです。厳格モードは、20 より前のほかのレベルと `MF:NE-5.0`、`MF:SX-5.0` でこれらを指摘し、`>>DEFINE` は 20 より前のすべてのレベルで指摘します。[互換性の注記](../compatibility-notes/diagrams.md)を参照してください。
- 実行時エラーは、終了コード 255、Windows では 32 で実行を終わらせます（Server Express 2.0 の emrunt 4.2.6）。`run`、コンパイルしたプログラム、Java で同じです。Cobaltite が対応していないものは 3 で終わります（[ガイド](../../using/status.md#a-run-time-error-ends-with-255)）。
- `__unix` と `__windows` は 9.0 から定数です（HRLHLHCOMP0N、11.0 の F_OHIvRdNqw_07PRG8U6Yw）。プラットフォームが与えられていないとき、これらを使う `$IF`、`>>IF`、`>>EVALUATE` の条件は両方のプラットフォームについて求め、違えば拒否します。9.0 より前では、何も定義しない名前です。[条件](../../using/directives.md#if-と-if-の条件)を参照してください。
- 呼び出しプロトタイプ（`PROGRAM-ID. X IS EXTERNAL.`、HRLHLHPDFX02）が働きます。本には COBOL 3.2（レベル 10）からあります。プロトタイプ自体は実行されません。定数の `CALL` をプロトタイプと照合し、`CALL` に書かれていないものをプロトタイプから取ります（HRLHLHDPF602、HRLHLHPDF804）。定数の `CALL` はプログラム プロトタイプ（`IS PROTOTYPE`）とも照合しますが、そこからは何も取りません（`UCA037`）。プログラム プロトタイプは、本にはレベル 12（Net Express 4.0、Server Express 4.0 SP1）からありますが、それより前のレベルでも読みます。拒否するのは `--strict` だけです。それか `NESTED` を使う `CALL ... AS` はレベル 12 から受け付けます。外部リポジトリは読みません（HRLHLHPDF206）。`PROTOTYPE` の `REQUIRED`、`OPTIONAL`、重大度は 6.0（レベル 21）から受け付けます（HRCDRHCDIR7K）。[Micro Focus の呼び出しプロトタイプ](execution.md#call-prototypes-of-micro-focus)を参照してください。
- ユーザー関数（`FUNCTION-ID`、HRLHLHPDFX08）は Net Express 3.1 と Server Express 2.0 からマニュアルにあります。定義が同じソースにあってプログラムより前にあれば（HRLHLHPDF206）、実行もコンパイルもできます。`REPOSITORY` に名前が必要です（HRLHLHCLANU013）。例外は、9.0 以降の `DIALECT"ENTCOBOL"` で `FUNCTION` の語を付けた参照だけです。まだ対応していない書き方は実行の前に拒否し、`EVALUATE` でマニュアルの記述が異なる点では実行中に停止します（[一覧](../../using/functions.md#まだないもの)）。Java はそのソースを拒否します。テスト：`user_function_cases.rs`。
- 標準の規則では、`CALL` の `RETURNING` または `GIVING` の後の項目は、どの版でも数字でなくてかまいません（HRLHLHPDF804）。`run` とコンパイルしたプログラムで実行でき、一部の種類の項目を除いて Java でもできます。`T(2:4)` や `T(J:N)` のように項目の一部でもかまわず、`INVOKE` の `RETURNING` の後でも同じです（HRLHLHCLANU045F005）。システム領域よりバイト数の多い項目は拒否します（`UCA022`）。DL/I や SQLLIB のように値を返さない実行時システムのルーチンの `CALL` では、どの項目も拒否します（`UCA040`）。見出しの `RETURNING` の項目はその項目の記憶域そのもので、数字や `INVOKE` でも同じです（HRLHLHDPF602、HRLHLHPDF307）。内側のプログラムの見出しでも同じです（HRLHLHPDF403）。[BY VALUE と RETURNING](execution.md#by-value-と-returning) を参照してください。
- `EXHIBIT` と `EXHIBIT NAMED`（HRLHLHPDF906）は、どの版でも `run`、コンパイルしたプログラム、Java で実行します。`DISPLAY` と同じ形の 1 行で、名前は大文字になり、すべての集団が付きます。`EXHIBIT CHANGED` と `CHANGED NAMED` は `run` とコンパイルしたプログラムで実行し、Java はまだ対応していません。文が集団を書いていない項目の名前は登録された点です（`URR065`）。添字の付いた項目や項目の一部の名前（`URR066`）、`CANCEL` の後の `CHANGED`（`URR067`）も同じです。
- `ASSIGN TO DISK FROM` データ項目（HRLHLHPDF209）と、ASCII にない文字を含む通貨文字列（HRLHLHPDF205）は、`run`、コンパイルしたプログラム、Java で実行します。[option-effects.md](option-effects.md) と [national-dbcs.md](national-dbcs.md) を参照してください。
- Object COBOL 4.1 以降では、見出しの `USING` の後のパラメーターを、`WORKING-STORAGE` または `FILE SECTION` のレベル 01 か 77 の項目にできます（HRLHLHDPF602）。最初の文の前に引数の内容を受け取り、何も戻しません。初期プログラムの `WORKING-STORAGE` は初期値のままです。`run`、コンパイルしたプログラム、Java で実行できます。許されていない `LOCAL-STORAGE` の項目（HRLHLHPDF306）とレベル 01 より下の項目は拒否します。`STICKY-LINKAGE"2"` を指定した場合と CICS のプログラムの場合は、まだ対応していないので拒否します。
- `PROGRAM-ID` に `AS "定数"` があるプログラムは、操作環境での名前であるその定数で見つかり（HRLHLHPDFX02）、プログラム名では見つかりません。`CALL`、`CANCEL`、`SET ... TO ENTRY` で、`run`、コンパイルしたプログラム、Java、グラフのいずれも対応しています。ほかのプログラムに含まれるプログラムの `AS`（HRLHLHPDFX02）と、`MAPNAME` が変える定数は拒否します。後者は指令のページに説明がないためです（HRCDRHCDIR8X）。`CALL`、`CANCEL`、`SET ... TO ENTRY` の定数が、あるプログラムのプログラム名であり、別のプログラムの `AS` の後の名前でもあるときは、実行の前に拒否します。名前が項目にあるときは、その文で実行が止まります。プログラム名が同じ二つのプログラムは HRLHLHCLANU008 が、含まれるプログラムでは HRLHLHPDFX02 が許していません。このようなプログラムと、同じ `AS` を持つ二つの写しは、Java でも、その名前を使う文に来たときにだけ実行が止まり、`check --for run,compile` が警告します。既存のソースへの影響は[使い方のページ](../../using/program-names.md)にあります。GnuCOBOL（cobc 3.2）では定数の大文字と小文字を区別し、含まれるプログラムにも `AS` を書けます。
- ほかに何もその名前を持たなければ、`CALL` と `CANCEL` はソースファイルの名前でもプログラムを見つけます（Server Express 2.0 の `prcall`、HRLHLHPDF804）。`run`、コンパイルしたプログラム、Java、`check`、`lint`、グラフが対応しています（[案内](../../using/program-names.md#a-program-called-by-the-name-of-its-file)）。同じ `PROGRAM-ID` のプログラムが複数あれば、`CALL`、`CANCEL`、`CHAIN` はその名前のファイルにあるものを使います（`prcall` 2.1.1.1、[案内](../../using/program-names.md#a-copy-of-a-program)）。写しがすでに読み込まれていれば、実行は止まります。一回の実行での同じプログラムの二つめの名前は拒否します（`UCA083`）。◐ 未対応：ファイルの名前による `CHAIN`、名前の中のフォルダーと拡張子、`find`、`export`、言語サーバーでのファイルの名前。
- `CASE` と `FOLD-CALL-NAME`（HRCDRHCDIR1R、HRCDRHCDIR3F）はどの版でも働きます。`run`、コンパイルしたプログラム、Java が対応し、単独でも一緒でも使えます：
  - `CASE` では、独立したプログラム、`ENTRY`、プロトタイプの名前で大文字と小文字を区別します。内部プログラムの名前では区別しません（Enterprise Developer 2.1 の HRLHLHPDFX02）。
  - `CASE` では、引用符のない `PROGRAM-ID` は書いたとおりです（HRCDRHCDIR1R）。大文字と小文字の違う `CALL`、`CANCEL`、`SET ... TO ENTRY`、`ADDRESS OF PROGRAM` はプログラムを見つけません。`NOCASE` と `FOLD-CALL-NAME"LOWER"` で、`SET ... TO ENTRY` や `ADDRESS OF PROGRAM` の名前に大文字があると、実行が止まります（`UCA082`、[対処](../../using/program-names.md#small-letters-with-case)）。
  - 既定は Windows とレベル 15 までが `NOCASE`、UNIX でレベル 16 以降と `MF` だけのときが `CASE` です（[何が変わるか](../../using/program-names.md#the-default-on-unix)）。レベル 13 と 15 には `CASE` のページがなく、`NOCASE` のままです。規則ファイルが `platform = "unix"` を示すまでは、実行は `NOCASE` です。`check`、`lint`、グラフ、言語サーバーの診断は[名前の大文字と小文字](../../using/program-names.md#arguments-with-case)に従って `CALL` をつなぎます。項目の中の名前も同じです。未対応（大文字と小文字を区別しません）：`lint` の規則 `SCP003` と `SCP004`、`find`、`export`、言語サーバーの検索。`CASE` が既定のとき、プログラムの中の `$SET CASE` は受け入れられ、`$SET NOCASE` は拒否されます。ページが値を示さないか環境がわからない場合は、[実行時に示します](../../execution/semantic-rules.md#micro-focus-の仮定の規則)。
- `COMMON` のプログラムの名前は、再帰的でないかぎり、そのプログラム自身とそれに含まれるプログラムからは見えません（HRLHLHCLANU008）。そこでの `CALL` や `CANCEL` は、同じ名前の独立したプログラムを指します。ほかのプログラムに含まれる再帰的なプログラムは、`COMMON` がなくても自身を呼び出せます。GnuCOBOL（cobc 3.2）はどの場合でもそこで見つけます。`analyze` のグラフも同じ有効範囲で `CALL` をつなぎます。
- 連絡節のレコードでない項目の `CALL ... USING ADDRESS OF` は、`BY CONTENT` と同じくアドレスの写しを渡します（HRLHLHPDF804）。呼び出されたプログラムは項目を使えますが、そのアドレスは変えられません。`run` とコンパイルしたプログラムで実行できます。
- `BY VALUE` の後の `OMITTED` は、システム領域の長さの 0 を `BY VALUE` で渡すのと同じで、その後の引数も `BY VALUE` のままです。`BY REFERENCE` のパラメーターは空アドレスを受け取ります（HRLHLHPDF804）。`run` とコンパイルしたプログラムで実行できます。Java は `OMITTED` を拒否します。
- ポインター、項目の `ADDRESS OF`、`NULL` をポインターや `ADDRESS OF` へ `MOVE` すると `SET` と同じ動作をします。Micro Focus では Visual COBOL と Enterprise Developer 2.1（level 16）から（Enterprise Developer 2.1 の HRLHLHPDFA02）で、それより前は拒否します。その中の `TYPEDEF` の `AS` は 10.0 から（orn0QZ4XgkL2ETAB_kfGIw）です。GnuCOBOL にもありますが、`ADDRESS OF` へは移せません。IBM には `SET` だけがあります。
- `SET ... TO ENTRY` には、プログラムの名前のほかに `ENTRY` 文の名前も書けます。その名前のものがなくても `SET` は停止しません。ポインターは `NULL` ではない、システムのエラー手続きのアドレスを受け取り、その `CALL` は `ON EXCEPTION` があっても実行を停止します（HRLHLHPDFC03）。`MQCONN` のような実行時システムのルーチンを設定したポインターの `CALL` も実行を停止します。ポインターではルーチンを呼び出せないためです（[対処](../../using/program-names.md#set-to-entry-of-a-routine)）。`run`、コンパイルしたプログラム、Java で実行できます。
- `ADDRESS OF PROGRAM` は独立したプログラムのアドレスを返し、渡されていなければ警告を出して `NULL` を返します（HRLHLHCLANU045F012）。`SET`、条件、`EVALUATE`、`INITIALIZE` の `BY` の後に書け、レベル 12 から使えます。`run`、コンパイルしたプログラム、Java で実行できます。◐ 引数、`GIVING` の後、プロトタイプはまだで、Java では条件の中の名前が項目にある場合もまだです（[ガイド](../../using/program-names.md#address-of-program)）。

IBM Enterprise COBOL for z/OS の言語解説書（4.2、5.2、6.1 から 6.4）の構文図も同じ方法で書き写し、テスト `diagrams_of_ibm` が照合します。書き写したもの：300 のうち 298（99.3%）、九つの部すべてと付録。残る 2 は `no-rule` です。`NUMVAL` と `NUMVAL-F` の引数、assignment-name、ファイルの環境変数の内容は実行時ライブラリーと照合します。方法と、文法がそこから取り入れたものは [compatibility-notes.md](../compatibility-notes/diagrams.md#ibm-diagrams) を参照してください。

「COBOL2002 言語 拡張仕様編」04-70（3021-3-605-60）の形式も同じ方法で書き写し、テスト `diagrams_of_hitachi` が照合します。書き写したもの：348 のうち 348（100%）、1 章から 25 章。この本は拡張仕様だけを載せています。標準の部分「COBOL2002 言語 標準仕様編」は CD-ROM でしか発行されず手に入らないので、その形式は数えません。方法と、文法がそこから取り入れたものは [compatibility-notes.md](../compatibility-notes/diagrams.md#hitachi-diagrams) を参照してください。

⁴ 2.1 からは ✔ です。どの版も単独で測り、欠落（版が受け付けるのに、そのどのページにもない構文）はありません。2.1 より前の版は ◐ です。

- 版はそれぞれ一つの方言です（`MF:VC-3.0`）。レベル（`MF:LEVEL-19`）はそのレベルの最新の製品、つまり 4.0 を表します。同じレベルの版は製品の印が区別します。`MF:VC-11.0` は 12.0 が加えた構文を報告します。たとえば `ULENGTH` の argument-2 と argument-3（GUID-089C6A29）、`TYPE TO`（GUID-BAE7479C）、`ENTRY` の `BY REFERENCE` の後の `CONSTANT`（HRLHLHPDF902IMG）です（テスト `micro_focus_syntax_by_product`）。
- どの版も、仕様の版と変更一覧に従い、後の版や他の版の構文図だけが作る文を報告しなければなりません。11.0 にあって 12.0 の図が描かない構文は、12.0 の検査に数えません。Cumulative Changes 12.0 には、12.0 がサポートしなくなったものが挙がっていないからです（p. 148）。
- レベル 16 より前の構文図は一部だけ測ります。`MF:NE-3.0`、`MF:NE-4.0`、`MF:SX-4.0-SP1` では、後の版と同じ図の構文は何も報告しません（`diagrams_of_micro_focus_levels_11_and_12_by_the_readings`）。レベル 11 と 12 のある製品で加わった構文は、その製品より前で報告します（`micro_focus_syntax_by_the_books_of_levels_11_and_12`、[レベル 11 と 12 の本](../compatibility-notes/diagrams.md#レベル-11-と-12-の本)）。レベル 12 の九つの図には独自の仕様があります（`diagrams_of_micro_focus_level_12`、[レベル 12 の図](../compatibility-notes/diagrams.md#レベル-12-の図)）。

テスト `diagrams_of_micro_focus` は各版が報告する数を出力し、固定します（`crates/cobaltite-parser/tests/diagrams.rs` の `MF_STRICT`）。

| 版 | 方言 | 厳格モード | 報告された検査 | 出典のある例外 | 欠落 |
| --- | --- | --- | --- | --- | --- |
| 2.1 | `MF:VC-2.1` | ✔ | 583 / 845（69.0%） | 262 | 0 |
| 2.2 | `MF:VC-2.2`、`MF:LEVEL-16` | ✔ | 572 / 845（67.7%） | 273 | 0 |
| 2.2 Update 1 | `MF:VC-2.2-U1`、`MF:LEVEL-17` | ✔ | 556 / 846（65.7%） | 290 | 0 |
| 2.2 Update 2 | `MF:VC-2.2-U2` | ✔ | 499 / 814（61.3%） | 315 | 0 |
| 2.3 | `MF:VC-2.3` | ✔ | 407 / 660（61.7%） | 253 | 0 |
| 2.3 Update 1 | `MF:VC-2.3-U1` | ✔ | 394 / 650（60.6%） | 256 | 0 |
| 2.3 Update 2 | `MF:VC-2.3-U2`、`MF:LEVEL-18` | ✔ | 385 / 645（59.7%） | 260 | 0 |
| 3.0 | `MF:VC-3.0` | ✔ | 373 / 628（59.4%） | 255 | 0 |
| 4.0 | `MF:VC-4.0`、`MF:LEVEL-19` | ✔ | 332 / 521（63.7%） | 189 | 0 |
| 5.0 | `MF:VC-5.0`、`MF:LEVEL-20` | ✔ | 238 / 378（63.0%） | 140 | 0 |
| 6.0 | `MF:VC-6.0` | ✔ | 199 / 376（52.9%） | 177 | 0 |
| 7.0 | `MF:VC-7.0`、`MF:LEVEL-21` | ✔ | 183 / 339（54.0%） | 156 | 0 |
| 8.0 | `MF:VC-8.0` | ✔ | 142 / 301（47.2%） | 159 | 0 |
| 9.0 | `MF:VC-9.0`、`MF:LEVEL-22` | ✔ | 117 / 282（41.5%） | 165 | 0 |
| 10.0 | `MF:VC-10.0`、`MF:LEVEL-23` | ✔ | 113 / 273（41.4%） | 160 | 0 |
| 11.0 | `MF:VC-11.0` | ✔ | 52 / 195（26.7%） | 143 | 0 |
| 12.0 | `MF:VC-12.0`、`MF` | ✔ | 20 / 95（21.1%） | 75 | 0 |

- 検査とは、他のレベルの版は作れてこのレベルの版は作れない文です。一つの文はレベルごとに一度だけ数えます。
- 各レベルの検査には Enterprise Developer 2.1 から 2.3 の図だけが作る 3 つの文が入ります（仕様 `@2.1-…`、`@2.2U2`、`@2.3`）。すべて出典のある例外で、INHERITS の後の複数の型指定子、FOR interface-name、NUMERIC SIGN IS TRAILING SEPARATE です。2.x の仕様は、2.1 の本文が同じ項目を指す場合は 3.0 の被演算子名を使い（HRLHLHPDF60B と 60C）、RM/COBOL バージョン 2.0 の章の波括弧を 3.0 と同じく読みます（句は identifier-1 の後に続く）。そのため、名前や描き方だけで異なる検査はありません。
- 各レベルの検査には、2.1 から 2.2 Update 1 の日本語版の `ENUM-ID` の図の 6 つの文（PARTIAL、FINAL、ABSTRACT、CUSTOM-ATTRIBUTE）が入りません。2.1 の英語版のページが 3.0 の図を描くためです（ENUMID2010IMG、Wayback Machine の 2013 年の保存）。
- 2.1 のサイト（ED21）の図は 2.1 の構文の根拠で、7 つの仕様がそれにより 2.1 を挙げます。そのため各レベルの検査には、2.1 から 2.3 の日本語版 `atdebu04.gif` の cd-name を含む 5 つの文（`USE FOR DEBUGGING`）が入りません。レベル 19 では、`DELIMITED` のない `STRING` の 17 の文が出典のある例外です。2.3 から 4.0 の JVM COBOL リファレンスが描くためです（GUID-F9CE37EA）。
- レベル 22 は `TABLE OF … SIZE (arithmetic-expression)` を報告しなくてかまいません。そのバージョンの 1 つがこの構文を描いているためです。9.0 の日本語版の式のページ（GUID-CF8F85BD）は GUID-0B8BD1F7 ではなく 12.0 の図（GUID-CF0C407E）を示しています。
- 出典のある例外は、レベルが意図して報告しない文で、その `known:` 行にページを記しています。
  - `flagged (sourced)`：そのレベルの別のページ、規則、例、変更一覧に、図にない構文があります（同じ版のマネージ COBOL リファレンス、Cumulative Changes 12.0、`CALL` の一般規則 HRLHLHPDF804）。
  - `flagged (elsewhere)`：分析が報告します（`::` による修飾、ポインターの逆参照）。または、報告される文を書かずにはプログラムに書けません（cd-name。通信節は拒否されます）。
- 測った版に欠落はありません（欠落とは、版が受け付けるのに、そのどのページにもない構文です）。厳格モードが区別できないもの：
  - レベル 18 と 19 の、項目または関数だけの前の `COMPUTE … EQUALS`。2.3 Update 2 から 4.0 の `EQUALS` はブール式の前だけですが（GUID-DAF10DD2）、作用対象だけではどちらの式でもありえます。符号、数字、算術演算子の付いた作用対象の前では、これらのレベルは報告します。
- 数えないもの：`FLAG` の検査（レベルではなく `FLAG` の方言のもの）。
- 2.1 より前は言語リファレンスが一部しかなく、構文図もすべて画像なので、レベルは予約語、変更一覧、文法の一部の印に従います。
- 欠落のない版で、厳格モードは ✔ です。数が変わるとテストが失敗するので、この表もそれに合わせて変わります。詳細：[compatibility-notes.md](../compatibility-notes/strict-mode.md#note-4)。

⁵ 各バージョンは自分の製品の予約語の表を使い（`words/mf`）、`MF"n"` はそのレベルまでの語を選びます（HRCDRHCDIR4E）。レベル 1 から 9 は HP MPE/iX 5.0 版 COBOL for UNIX の言語リファレンスの付録 D の表を使います。この表は各語のレベルを示しています。3.2 はこの表に、そのリリースノート（`changes.1`）が加え、外す語を反映して使います。10.0 から 12.0 はその言語リファレンスの英語の表を使います。amc の 10.0 と 11.0 の表は 8.0 のものだからです。◐：調べたどのマニュアルとアーカイブにも自分の表が見つからないため、レベル 13 から 15 は Net Express 5.0 の表に、ガイド「Upgrading to Visual COBOL」が 14 と 15 で追加されたとする語を加えて使います。詳細：[compatibility-notes.md](../compatibility-notes/strict-mode.md#note-5)。

⁶ `THREAD-POINTER` はアドレスと同じ長さです。`FUNCTION-POINTER`、`EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER` を持つ項目は、大きさを示すマニュアルがないため拒否します。◐：レベル 1 から 9 と 13 から 15 には自分の言語リファレンスがないため、最も近いバージョンのレイアウトを使います。3.2 の言語リファレンスはレイアウトについてまだ照合していません。2.1 から 2.3 Update 2 と 8.0 から 12.0 以外のレベルも ◐ です：記憶域のページを MF.toml と照合していないため、`layout` と `run` は `--rules` を求めます（[dialect-versions.md](../dialect-versions.md)）。詳細：[compatibility-notes.md](../compatibility-notes/README.md#note-6)。

⁷ 3.0 から 11.0 の言語リファレンスの構文図はすべて文法と照合済みです（[compatibility-notes.md](../compatibility-notes/diagrams.md#micro-focus-diagrams)を参照）。ただし手に入らない 10 枚を除きます（Enterprise Developer 5.0 の 6 枚、Visual COBOL 8.0 の 1 枚、画像でない 3 枚）。2.1 から 2.3 Update 2 の日本語の言語リファレンスの図も、一枚ずつ仕様と照合しました。ページがその図を描く版は、ファミリーの仕様がその版を挙げます。ほかのファミリーは後の版から始まってその `before:` がその版のレベルでの扱いを示すか、その版より前に終わっています。

- 678 のファミリーのうち描かれるもの：2.1 と 2.2 は 549、2.2 Update 1 は 560、2.2 Update 2 は 566、2.3 は 574、2.3 Update 1 は 576、2.3 Update 2 は 578。
- ある版を挙げないファミリーについては、そのページをサイトにも問い合わせました。PERFORM の JVM のページ（GUID-F6C97724）は 2.1 から 4.0 まであり、ATTACH と DETACH のページは 2.3 にもあります。
- 読んでいないもの：2.1 の英語版（`enterprise-developer-2.1-en`）の約 20 枚の図。日本語版を根拠にしたためです。ED23 は図 GUID-F6C97724 を提供しない（404）ので、2.3 は推定で挙げています。そのページはその図を参照し、2.2 Update 2 と 2.3 Update 1 は 4.0 と同じバイト列で提供します。
- 終わったもの：RM/COBOL バージョン 2.0 の章の VALUE OF LABEL 句（`HRLHLHDRMF03IMG`、2.1 から 2.2 Update 2）。2.3 でページとともになくなりました。
- テスト `diagrams_of_micro_focus` は、2.1 から 2.3 Update 2 のどれかの前と後の版を挙げながらその版を挙げないファミリーがあると失敗します。

6.0 から 12.0 は完全です。そのレベルは、出典のある例外を除き、構文図から作る文をすべて受け付けます。2.1 から 5.0 にも欠けはありません。2.3 と 3.0 から 5.0 には、サイトが提供しない図があります。テスト `diagrams_of_micro_focus` が各バージョンのカバー率を出力し、固定しています（`crates/cobaltite-parser/tests/diagrams.rs` の `MF_COVERAGE`）。

| バージョン | レベル | 構文 | 欠けのない構文図 | 受け付ける文 | 出典のある例外 | 欠け | 欠けている画像 |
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

- 各バージョンの 36 個の文は拒否し、数に入れません。RM/COBOL の章で画面の指定があり `WITH` のない文（`ACCEPT ID1 AUTO`、`DISPLAY ID1 BLINK`。GUID-279929B9、HRLHLHDRMF07IMG）です。Micro Focus では `WITH` に下線があり（HRLHLHPDF80D、HRLHLHPDF801）、`DIALECT"RM"` は拒否するためです。
- 出典のある例外は、レベルがわざと受け付けない文で、その `known:` 行に理由を述べるページを添えています。
  - ページが指令（`OSVS`、`DOSVS`、`VSC2`、`PREPROCESS(BASIS)`、`LIBRARIAN` または `PANVALET`）があるときだけ持つとする構文：テストは `$SET OSVS` の後でレベルが受け付けることを確かめます。BASIS 機構そのものはソースの外からの `PREPROCESS(BASIS)` で行い、5.0 より前は点 `UDI069` です（[input](../../using/input/README.md#the-basis-mechanism)）。
  - ほかのページが正している図の誤り、または図だけが作り規則が禁じる文（文を同じ行に書いた `INSERT`、BASIS 機構にない自由形式の `BASIS`、`DELETE`、`INSERT`、8 桁目のない自由形式の `++INCLUDE` など）。
- 欠けはありません。次のものも受け付けます。
  - `DELIMITED` のない `STRING` を製品 2.3 から（同じレベル 18 の 2.2 Update 2 は除く）：2.3 から 4.0 の JVM COBOL リファレンスが描き（GUID-F9CE37EA）、レベルはマネージコードとネイティブを区別できないので、2.3 から 4.0 はどちらかのページにある構文を受け付けます。ネイティブの文はそこで厳格モードの出典のある例外です。
  - コレクションの `REWRITE` でリテラルを `FROM` に書くものを、その `KEY` のリテラルと同じくレベル 16 から受け付けます。2.1 からの GUID-54161CCB の例、2.2 から 2.2 Update 2 の COBCH1644（GUID-CE0C473B）、2.3 からの図（GUID-7FC564F6）によります。`KEY` で見分けます。レコードの `REWRITE` はレベル 19 で引き続きリテラルを受け付けません（lrpdfc02、lrpdfc03）。
  - データ部の見出しも節の見出しもない作業場所節の記述項をレベル 20 と 21 で（GUID-CDE1F36E）。見出し部か環境部の後に限ります。
- 欠けている図：3.0 から 5.0 でサイトが提供しない（404）図です（[reference](../../../../reference/README.md)）。8.0 の 1 枚（GUID-1BC55C38）は収録しています。Adis のキー一覧の流れ図で、構文ではありません。
- 数えないもの：そのページの規則が拒否する文（`known: … | refused`）と、実行時に与える文字列（`check:`）。「欠けている画像」には、一覧のうち画像でない行（ボタン、`about:blank`、スクリプト）を含めません。
- 欠けがなく画像の欠けもないバージョンは「構文」が ✔ です。数が変わるとテストが失敗するので、この表も合わせて変わります。

⁸ マニュアルに記載のないものは、ないものとして扱います。ACUCOBOL-GT 8.1.3 のマニュアルは関数と予約語が別の冊子にあり、それが手元にないため、これらについての警告はありません。9.2.5、10.0、10.0.1、10.2 の付録 B と F にはそれらがあり、[reference](../../../../reference/README.md) に収めましたが、まだ使っていません。ACUCOBOL-GT のウィンドウとコントロールは一部しか理解しません。

⁹ マニュアルは次のとおりです。

- RM/COBOL：Language Reference Manual 第 2 版、および Micro Focus の Syntax Summary。
- Fujitsu：NetCOBOL V10.2 の COBOL文法書（B1WD-1361-03Z0）と V13 のユーザーズガイド（B1WD-3698）。
- Hitachi：言語 拡張仕様編（3021-3-605-60）と使用の手引。

RM/COBOL のレイアウトは User's Guide 第 2 版の付録 C によります（規則 `RM`）。

- `COMP` は 1 バイトに 1 桁で、符号は別の 1 バイト。
- `COMP-1` は 2 バイト。
- `COMP-6` は 1 バイトに 2 桁で符号なし。
- `BINARY (4)` のような集団項目のバイト数は、その中で `USAGE` 句のない項目のためのもの（Language Reference Manual、p. 141。テスト `usage_bytes_cases`）。何が変わるか：[利用者の手引き](../../using/other-results.md#rmcobol-での集団項目のバイト数)。
- `SYNCHRONIZED` のある項目はどの用途でも、また `INDEX` 項目も、偶数バイトから始まり、長さが奇数なら FILLER が 1 バイト入ります（Language Reference Manual、pp. 139–140、145。テスト `synchronized_on_even_bytes`）。`RIGHT` のある項目の再定義は、その前のバイトも含みます（139 ページ）。拒否するもの：そのバイトの位置を書いたページがない四つの配置（UDT050）、奇数長の項目にこの句と `OCCURS` の両方があるもの、`RIGHT` のあるそのようなレコードの再定義。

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

RM/COBOL のその他の構文と意味論もあります（Language Reference Manual 第 2 版）：

- 装置型 `SORT-WORK`、`CARD-PUNCH`、`CARD-READER`、`CASSETTE`、`DISC`、`PRINTER`、`PRINTER-1` を伴う `ASSIGN`（文字が 1 つ多い `PRINTER` はありません。ファイル・アクセス名 `"PRINTER?"` は既定の `DEFINE-DEVICE` 表で対応づけられます。User's Guide 342 ページ）。装置に名前がないときは `SELECT` のファイル名を使い、限定されたデータ名も使え、定義されていなければ `PIC X(256)` と仮定する `ASSIGN` のデータ名もあります（pp. 79、80、88）；
- ファイルの編成が索引の `RECORD KEY`、`ALTERNATE RECORD KEY`、`READ`、`START` のキー。ファイルがまだ最後の修飾子でなければ、そのファイルで修飾します。キーの添え字の名前と `START` の `RELATIVE KEY` はファイルで修飾しません（pp. 86、380、416。rdi1742952335634、sxw1742952255288、xha1742952401834）；
- `CRT STATUS`、`CURSOR`、`RELATIVE KEY`、`FILE STATUS`、`PADDING CHARACTER`、`LINAGE`、`RECORD ... DEPENDING ON`、`OCCURS ... DEPENDING ON`、`VALUE OF LABEL` で仮定するデータ名（pp. 69、70、78、81、83、105、107、120）；
- `USAGE DISPLAY` の整数項目または整数リテラルを伴う `STOP RUN`（`RETURN-CODE` を設定します。p. 424。HRLHLHDRMF01U922）。

`SYMBOLIC CHARACTERS` の記号文字（pp. 26、73）は、すべての方言で表意定数です。`ALL` の後でも同じです。バイトの順序、または `IN` の後のアルファベットで、1 から数えたその位置の文字です。

¹⁰ 既定の構成、64 ビットでのものです。`-std=ibm`、`-std=mf` などでは 2 進項目を別の大きさで格納するため、これらは対象外です。

¹¹ この規格に従ってプログラムを実行できます。規格はレイアウトをコンパイラに任せているので、レイアウトは GnuCOBOL のものになり、`cobaltite layout` はそれに依存する箇所に `!` の印を付けます。規則と、それぞれがどのようにわかったかは [ISO1985.toml](../../../../crates/cobaltite-rules/rules/ISO1985.toml) にあります。

¹² GnuCOBOL と IBM のマニュアルが一致するもの。

¹³ GnuCOBOL 3.2 とそのオプション `-std=cobol85`、`-std=cobol2002`、`-std=cobol2014` で、そのテストスイートのプログラムについて比較しました。違いの大部分は、規格にはないが厳格モードが報告しない構文です。

### プリコンパイラ

プリコンパイラ、コンパイラ、方言とデータベースの関係は [precompilers.md](../../execution/precompilers.md) の図にあります。

Oracle の Pro\*COBOL は `--sql oracle`（`sql = "oracle"`）で扱います。`--sql oracle:8.0.5`（`sql = "oracle:8.0.5"` または `pro-cobol = "8.0.5"`）で厳格モードのバージョンを選べます（注 ¹⁵）。選ばなければ全バージョンの SQL を受け付けるので、各行はそのバージョンのプログラムがどこまで理解されるかを示します。列は上の表と同じで、さらに **実行**：`--input` が[記述](../../using/input/sql.md#sql)の答えで SQL をどこまで実行するかを示します。

| プリコンパイラ | バージョン | 構文の根拠 | 厳格モード | 予約語 | 実行 | 参考資料 |
| --- | --- | --- | --- | --- | --- | --- |
| Pro\*COBOL | 1.8（Precompilers 1.8） | マニュアル（一部）¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ Supplement と Programmer's Guide、HTML（[参考資料](../../../../reference/README.md)） |
| | 8.0.3（Oracle8 8.0.3） | 10.2 のマニュアル ¹⁴。このガイドは SQL テキスト中のタブとホスト表の CHAR バインドについてだけ読み、どちらにも記述はない（[証拠](../../evidence/sql.md#procobol-browser-search-t0424)） | ◐ 8.0.3 は `--sql oracle:V` の版ではない（未知の版は拒否、テスト `sql_with_the_version_of_pro_cobol`）。最も近い `oracle:8.0.5` は 8.0.5 より後に加わったものを報告する ¹⁵ | ◐ 8.0.5 のもの ¹⁶。付録 C（予約語）はアーカイブにない | ◐ ¹⁷ | ◐ Programmer's Guide A54659-01、HTML、序文、第 5 章、付録 C と E がない（[参考資料](../../../../reference/README.md)） |
| | 8.0.5、8.1.5、8.1.6、8.1.7 ¹⁸ | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md) |
| | 9.0、9.2 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md) |
| | 10.1、10.2 | マニュアル ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md)、日本語版も |
| | 11.1、11.2 ¹⁸ | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md)。日本語版は 11.2 と、11.1 の 8 章 |
| | 12.1、12.2 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md)、日本語版とリリース・ノートも |
| | 18、19 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md)、日本語版とリリース・ノートも |
| | 20、21 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md)。20 は日本語版も、21 はリリース・ノートも |
| | 23 | 10.2 のマニュアル。一部はこの版 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md)、リリース・ノートも |
| | 26 | 10.2 のマニュアル。一部はこの版とその構文図 ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [参考資料](../../../../reference/README.md)、日本語版も。MODE=ANSI14 で COMMIT と ROLLBACK が何を閉じるかについて、Oracle プリコンパイラ開発者ガイド 26 の 3 章も読んだ（[証拠](../../evidence/sql.md#procobol-ansi14-close-on-commit-t0574)） |
| Micro Focus の COBSQL（`PREPROCESS(cobsql)`） | Visual COBOL と Enterprise Developer 3.0 から 12.0 | Pro\*COBOL と同じ | Pro\*COBOL と同じ | Pro\*COBOL と同じ | ◐ END-C と ENDP の間のオプションで Pro\*COBOL として実行 (qfm1742952511753)。拒否：USAGE COMP、COMP-4、BINARY の項目 (fcx1742952535182, wsr1742952511382)、NOMAKESYN と KEEPCOMP (vue1742952535100)、SQLCA、ORACA、SQLDA のバイト、[COBSQL](#cobsql-of-micro-focus) に挙げたもの | ✔ Visual COBOL 12.0 のページ（[reference](../../../../reference/README.md)） |

¹⁴ 構文と実行する内容は 10.2 の Programmer's Guide に従い、文書が引くページ（G）はこの本のものです。それが不明確か何も述べていないところでは、ほかの版を読み、[input.md](../../using/input/README.md) がその箇所ごとにどれを読んだかを記しています：たとえば疑似型、`WHENEVER ... DO CALL`、26 の構文図に従う `COMMIT ... RELEASE` です。Precompilers 1.8 はそうした箇所でだけ読みました。

¹⁵ `--strict` のとき、`--sql oracle:V`（`cobaltite.toml` では `sql = "oracle:V"` または `pro-cobol = "V"`）はバージョン V より後に加わったものを、根拠のページとともに報告します（パーサーのテスト `versions_of_pro_cobol`）。`--sql oracle` だけなら 26 です。報告するもの：

- 各版のガイドの埋込み SQL 文の付録と新機能の一覧が挙げる文、句、疑似型。
- `DECLARE CURSOR` の `WITH HOLD`（8.0.5）。
- SQL99 の結合（11.1）。
- SQL Language Reference 11.1 の付録「Oracle and Standard SQL」の SQL99 の形（それぞれを最初に持つリリースの SQL Reference による）、すべてのバージョンでの `SUBSTRING`、`POSITION` と表の別名の前の `AS`（[input.md](../../using/input/sql.md#procobol-の-sql-における-sql99)。テスト `forms_of_sql99_of_pro_cobol`）。
- 同じ文の中の Oracle 独自の SQL、`SAMPLE`（8.1.5）から `QUALIFY`（26）まで、および INSERT の表の名前（8.1.5）、`REGEXP_LIKE`（10.1）、条件の `LIKEC`、`LIKE2`、`LIKE4`（9.0）、`MEMBER`、`SUBMULTISET`、`IS A SET`、`IS EMPTY`、`IS NAN`、`IS INFINITE`（10.1）と `VALUES` を持つ `IN`（23）、演算子 `COLLATE`（12.2）、`LISTAGG`（11.2）、`CONTAINERS`（12.1）、独自の句を持つ JSON の関数と `JSON_EQUAL`（12.1、12.2、18、19、20）、`SHARDS`（18）、分析ビュー（12.2、18）、`BOOLEAN`、`VECTOR_EMBEDDING`、ベクトルの距離演算子（23）（それぞれを最初に持つリリースの SQL Reference による。[input.md](../../using/input/sql.md#procobol-における-oracle-独自の-sql)。テスト `oracle_sql_of_pro_cobol`、INSERT は `a_name_for_the_table_of_insert_by_version`）。
- `JSON_VALUE`、`JSON_QUERY`、`JSON_EXISTS` の各句（それぞれを最初に持つリリースの SQL Language Reference による。12.1 から 23 まで。PL/SQL のブロックでは 12.2 から）。
- PL/SQL のブロックでは、各リリースの PL/SQL で入ったもの、8.0（ネストした表、`VARRAY`、LOB 型）から 23（`CASE` の値のリスト、`VECTOR`）まで。また、どのバージョンでも無名ブロックに書けないもの、`PIPELINED` や `PRAGMA SERIALLY_REUSABLE` など（[compatibility-notes.md](../compatibility-notes/procobol.md#blocks-of-plsql-by-version)）。
- SQL Language Reference 26 の第 7 章で独自の句を持つほかの関数。たとえば `EXTRACT`（9.0）、XML の関数（9.2 から 11.1）、データ マイニング関数（10.2 から 12.2）、`IGNORE NULLS` と `RESPECT NULLS`（10.1、11.2）、`ON CONVERSION ERROR`（12.2）、`GRAPHQL`（26）。規則は同じです（同じテスト）。
- `VAR` の `BOOLEAN`（23）、`REQUEST BEGIN` と `REQUEST END`（23.6）。
- `DECLARE TABLE` の列の Oracle の組込みデータ型（それぞれを最初に持つリリースの SQL Reference による。`MLSLABEL` は 8.0.5 まで）。
- 12.2 より前は 30 バイト、12.2 からは 128 バイトを超えるデータベース・オブジェクトの名前。文法が文字列とする箇所（SELECT のリストなど）で二重引用符に囲まれた名前も同じです（10.2 のガイドの「Delimiters」、2-10。`WHENEVER ... DO CALL` のサブプログラムは除く、8-13。テスト `names_in_quotation_marks_of_pro_cobol`）。

また：

- `--sql oracle` がなければ、方言にかかわらず疑似型を報告します。
- 11.1 からは、COMMON_PARSER=YES（既定は NO。11.1 のガイド 2-8、14-13）がなければ結合と SQL99 で加わった形を報告します。このオプションは `precompiler-options` と `--precompiler-option` で与えます。
- 11.1 より前の COMMON_PARSER と、EXEC ORACLE OPTION の中の COMMON_PARSER（そこには書けない）は拒否します（テスト `options_of_pro_cobol_in_strict_mode`）。
- ✔：この注で残っている作業はありません。決定により報告しないのは、名前や利用者の関数と区別できない書き方です。プリコンパイラが受け付け、データベースが判断します（[input.md](../../using/input/sql.md#procobol-における-oracle-独自の-sql)）：
  - 括弧の中が式だけの関数の呼出し。利用者の関数であることもあります。
  - 10.1 より前の `CONNECT_BY_ISCYCLE` と `CONNECT_BY_ISLEAF`、23 より前の値としての `TRUE`、`FALSE`。名前でありえます。
  - 別名か位置による `GROUP BY`（23）。構文（名前か定数）は前のリリースと同じです。
  - SQL マクロの呼出し。ほかの関数の呼出しと同じです。その宣言、つまりプログラムが埋め込む `CREATE FUNCTION` の `SQL_MACRO` は報告します（19。`SCALAR` か `TABLE` を伴うものは 21）。
- ほかの SQL/JSON 関数と条件（`JSON_TABLE`、`IS JSON` など）は、各句とともに、それが初めて現れるリリースによって報告します。PL/SQL のブロックでは、そのバージョンの PL/SQL Language Reference が式の中で禁じるものも報告します（12.2 の 2-46 から 21 の 3-46。[compatibility-notes.md](../compatibility-notes/procobol.md#the-other-sqljson-functions)）。
- 文法が知らない SQL は、ほかのプリコンパイラと同じく飛ばして報告します。

各バージョンで加わったもの：[compatibility-notes.md](../compatibility-notes/procobol.md#note-18)。

¹⁶ すべてのバージョンを確認しました（[input.md](../../using/input/sql.md#名前としての-procobol-のキーワード)）：

- Pro\*COBOL のキーワード（付録 B か C）は名前として使っても拒否しません。それを禁じる 8.1.5 から 26 のガイド自身が、その名前のホスト変数を持っているからです。
- 同じリリースの PL/SQL の予約語は、SQL が二重引用符なしでデータベース・オブジェクトの名前にしたとき `--strict` で報告します。Pro\*COBOL がそこで拒否するからです。式の中の列も同じですが、SYSDATE のような予約語の擬似列は除きます（SQLCHECK、10.2 のガイド 14-28。パーサーのテスト `reserved_words_of_pro_cobol`）。
- `precompiler-options`、`--precompiler-option`、EXEC ORACLE OPTION（そこから）の SQLCHECK に従います：1.8 と 8.0.5 の SQLCHECK=NONE のときはそれらを報告せず、8.1.5 からは NONE がないので拒否します（8.0.5 のガイド 7-35、10.2 の 14-28）。
- SQLCHECK=SYNTAX（既定）では PL/SQL ブロックを報告します。"PL/SQL blocks are not allowed" だからです。SEMANTICS では SELECT、INSERT、UPDATE、DELETE、カーソルの問合せの表と列を DECLARE TABLE と照合し、USERID がなければ宣言されていない表を報告します（14.7.54、GUID-314BF652。D.3.1.2、GUID-5667B44F。[input.md](../../using/input/sql.md#procobol-の-sqlcheck)、テスト `sqlcheck_semantics_of_pro_cobol`）。
- PL/SQL 9.0.1 の一覧は TYPE の後で切れており、その後は 8.1.6 と 9.2 の語を使います（テスト `options_of_pro_cobol_in_strict_mode`）。

¹⁷ どのバージョンも同じです。

- 問合せ、カーソル、ホスト表、動的 SQL、トランザクション、LOB、実行時コンテキスト、SQLCA と ORACA、[オプション](../../using/input/procobol-options.md#procobol-のオプション)を、記述の答えで実行します。
- `--unspecified measured`（または `USQ006` から `USQ008`）では、ガイドが定めていない LOB 文、つまり開いている LOB や BFILE をもう一度 OPEN することと、開いていない BFILE の READ や LOAD FROM FILE は、Oracle Database Free 23.26.4 と同じに動き、警告を出します。既定では拒否します（13-14、13-16；[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。
- 量 0 の LOAD FROM FILE と COPY は ORA-21560、BFILE を一度も開いていないセッションの FILE CLOSE ALL は ORA-22289 を返します。応答でもデータベースでも同じで、DBMS_LOB が対応するルーチンについて記載しているとおりです（13-4；PL/SQL Packages and Types Reference 19、DBMS_LOB；[LOB](../../using/input/sql.md#procobol-の-lob)）。RELEASE の後の FILE CLOSE ALL は下の点に当たります。
- COMMIT または ROLLBACK ... RELEASE の後、CONNECT までは、セッションの要る文（CONNECT、ALLOCATE、FREE、CONTEXT ALLOCATE と FREE、ENABLE THREADS、ANSI 記述子の文以外のすべて）を送る前に拒否します。応答でもデータベースでも、インタープリターでも Java でも同じです。`--unspecified unguaranteed`（または `USQ067`）では ORA-01012 "not logged on" で終わり、警告を出します（10.2、3-1、3-11、3-12；[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）。
- RELEASE は、その実行時コンテキストでそのデータベース（AT）に開いたカーソルと、そこで準備した文も解放します。CONNECT の後、再び OPEN または PREPARE するまで、そのカーソルの FETCH と CLOSE、その文の EXECUTE と DESCRIBE、その文のカーソルの OPEN は、送る前に、どのレベルでも拒否します。応答でもデータベースでも、インタープリターでも Java でも同じです（10.2、3-11、3-12、9-10；[表](../../using/input/sql.md)）。
- CLOSE、COMMIT または ROLLBACK で閉じたカーソルの CLOSE は、MODE=ORACLE または ANSI13 では 0、MODE=ANSI または ANSI14 では SQL-02114 で終わり、回答にもデータベースにも渡しません（10.2、14-22；Database Error Messages 19、154-2）。開いていないカーソルの FETCH と、一度も開いていないカーソルの CLOSE は、送る前に拒否します。回答でもデータベースでも同じで、インタープリターでも Java でも同じです。`--unspecified unguaranteed`（または `USQ077`）では従来どおり続け、データベースでは FETCH が ORA-01001 で終わり、警告を出します（10.2、5-11、E-10；[未規定の動作](../../unspecified-behaviour.md#exec-sql-の点)）。
- 開いているカーソルの OPEN は、MODE=ORACLE では開き直し、MODE=ANSI、ANSI14 または ANSI13 では SQL-02117 で終わり、回答にもデータベースにも渡しません。インタープリターと Java で同じです。出典（10.2、14-22；Database Error Messages 19、154-3；Precompilers 1.8、Table 6-4；[表](../../using/input/sql.md)）。
- CLOSE_ON_COMMIT を指定しない MODE=ANSI14 または ISO14 では、COMMIT または ROLLBACK のときに開いていたカーソルの次の OPEN、FETCH または CLOSE をどのバージョンでも拒否します。インタープリターと Java で同じです。閉じているかどうかでページどうしが食い違うからです（26、3.6 と 3.7 に対して Table 14-1 と 14.8.6）。`--unspecified USQ080=unguaranteed` ではカーソルを閉じたものとして扱い、警告を出します。CLOSE_ON_COMMIT=YES または NO で決まります（[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。
- 量が 0 より大きい COPY と LOAD FROM FILE で、書き込み先が READ ONLY で開いた表の LOB か行をロックしていない LOB のとき、`--unspecified measured`（または `USQ060`、`USQ061`）では Oracle Database Free 23.26.4 と同じに ORA-22294 と ORA-22920 を返し、警告を出します。COPY で元の末尾より後のオフセットからのときも同じです。READ ONLY で開いた一時 LOB へは ORA-24823 です（`USQ062`）。既定では拒否します（13-5、13-15；[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。トランザクションの別の文が行をロックしたかもしれないものは、どのレベルでも拒否します。
- 行をロックしていない表の LOB の OPEN READ WRITE は、トランザクションが始まっていなければ ORA-22292 を返し、応答もデータベースと同じです（Database Error Messages 19、84-11；[LOB](../../using/input/sql.md#procobol-の-lob)）。行をロックしたかもしれない文の後は、応答はどのレベルでも拒否します。
- 元の末尾より後のオフセットからの COPY と LOAD FROM FILE は ORA-22994 を返し、応答もデータベースと同じです（Database Error Messages 19、84-38；[LOB](../../using/input/sql.md#procobol-の-lob)）。空の元のオフセット 1 からの COPY は何もコピーせず、埋め字も書きません。
- SQLERRD(1)、(2)、(4)、(6) はどのガイドでも将来の使用のために確保されています。そのどれかを参照するプログラムは実行前に拒否します（`USQ057`）。`--unspecified unguaranteed`（または `USQ057=unguaranteed`）では各文がそこに 0 を残し、警告を出します（19 と 23、8.3.4.5、p. 8-9；[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。
- 失敗した文の後の SQLERRD(3) は、ホスト表のエラーより前の行数を除いて "undefined" です（10.2、8-9；23、8-9）。CALL、CREATE MATERIALIZED VIEW ... AS SELECT、EXPLAIN PLAN の後は、どのガイドも述べていません。CREATE TABLE ... AS SELECT の後は処理した行数で（10.1 と 11.1 の README、bug 414298）、応答だけが与えます。それ以外では値は不明で、プログラムは参照するところで終わり、コンパイルしたプログラムも同じです（`USQ118`、`USQ119`）。`--unspecified USQ118=unguaranteed` では 0 を取り、警告を出します（[エラーの後の SQLERRD(3)](../../using/input/sql.md#エラーの後の-sqlerrd3)）。
- SQLERRD(5)（解析エラーのオフセット）：Oracle が解析して正常に終わった文の後は 0、エラーの後は応答の `parse-offset`、データベースではテキストがプログラムにあるとおりに送られたときにデータベースが返すオフセットです。ガイドが決めていないところ（CONNECT、FETCH、COMMIT など。バインド変数のあるテキストでのオフセット。オフセットのないエラー）では、その文の後の値は不明で、プログラムはそれを参照するところで終わります。SQLCA のコピーの中で参照する場合も同じです（`USQ076`）。`--unspecified unguaranteed`（または `USQ076=unguaranteed`）ではデータベースのオフセットか 0 を取り、警告を出します（19、8.3.3.4、p. 8-7、8-8；10.2、8-20；[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。
- ガイド第 14 章の各オプションにはそれぞれの決定があります。リスト、生成されるコード、プリコンパイル時の検査、速度だけに関わるものは何もしません。AUTO_CONNECT、CHARSET_PICX、CHARSET_PICN、DATE_FORMAT、DB2_ARRAY、HOST、MAX_ROW_INSERT、NLS_LOCAL、PICN_ENDIAN は既定値だけを受け付けます。INCLUDE は `EXEC SQL INCLUDE` のフォルダーを与えます（[INCLUDE](../../using/input/procobol-options.md#procobol-include-option)）。ほかの値と INAME、CONFIG は理由とページを付けて拒否し、オプションでない名前とあいまいな省略形も同じで、あいまいでない省略形はそれが表すオプションで、YES か NO をとるオプションは TRUE、FALSE、1、0 も受け付けます（26、14.3、14.7、14.8；[表](../../using/input/procobol-options.md#procobol-のオプション)）。何もしないオプションはそのページの値だけを受け付けます（19c、14.7、テスト `values_of_the_options_which_do_nothing`）。
- または Oracle Database で実行します。データベースでは CONNECT、1 行ずつ取り出す問合せとカーソル、DML、COMMIT と ROLLBACK、PL/SQL ブロックとそのカーソル変数、方法 1 から 4 の動的 SQL、ANSI 動的 SQL の記述子を、インタプリタでもコンパイルしたプログラムでも実行します（[Pro\*COBOL のデータベース](../../using/input/databases.md#procobol-のデータベース)）。
- データベースがあるとき、各セッションの言語と地域は記述ファイルの NLS_LANG のもの、それがなければインスタンスのものになり、プロセスの環境や JVM のものにはなりません（GUID-86A29834、GUID-1344B558）。SQLERRMC、SQLERRML と `CALL "SQLGLM"` は NLS_LANG の文字セットのバイトで数えます（19、8.3.4.4、8-11）。Cobaltite は OCI と同じくその文字セットで接続し、ホスト変数のバイトをそのまま送り、そのまま受け取ります。同じ文字セットのデータベースはそれをそのまま保存します（GUID-372A5104）。PL/SQL インタプリタを使うときは、そこで変わってしまうバイトは拒否します。第 2 バイトのない JA16SJIS の第 1 バイト（PL/SQL インタプリタと応答は文字として受け取ります）は、Oracle が OCI 経由で変換するとおりに扱い、55 個すべての第 1 バイトについて測りました：後に続けられないバイトとあわせて 1 つの U+FFFD、テキストの末尾では落とします。単独のものは拒否し、PICX=VARCHAR2 の `PIC X` の末尾の空白の前のものは、Pro\*COBOL と同じくバイトから空白を先に取り除くので末尾になります（PICX=VARCHAR2、14-25）。CHARF、VARCHAR、LONG が送る末尾の空白の前のものは、最初の空白とともに 1 つの U+FFFD になります（4-23）（[input.md](../../using/input/sqlca.md#文字セット)）。Java も同じですが、文字として送るため、ほかの文字セットのデータベースでも、Oracle が NULL にする単独のものを拒否します。AL32UTF8 のデータベースでは、Java は `run` と同じくバイトを oracle.sql.CHAR で送り（文字でないバイトも）、`getBytes` で受け取ります（[根拠](../../evidence/sql.md#jdbc-bytes)）。ただし PL/SQL ブロックのホスト変数とホスト表では変わってしまう場合に拒否します（[データベースと同じ文字セット](../../using/input/sqlca.md#データベースと同じ文字セット)）。JA16SJIS のデータベースでは JDBC ドライバがバイトを変換するので、Java はそこでは文字として送り、文字から戻らないバイトを拒否します。問い合わせの CHAR と VARCHAR2 の列は格納されたバイトとしてサーバーから受け取り（UTL_RAW.CAST_TO_RAW、GUID-E837A246）、RETURNING のテキストとブロックがホスト変数やホスト表に返す値もそのバイトとして受け取り（DUMP、UTL_RAW.CAST_TO_RAW）、メッセージと列名の複数のコードを持つ文字を拒否します。CLOB と各国語データは Oracle の一つのコードで戻り、`run` と同じです（tests/oracle-sjis）。LONG の列とカーソル変数は Java でも DBMS_SQL でそのバイトとして受け取ります（TO_CURSOR_NUMBER、COLUMN_VALUE、LONG は 32767 バイトまで）。Java で拒否：32767 バイトを超える LONG、スクロール可能なカーソルの LONG や CHAR、VARCHAR2、LONG、NUMBER 以外の型の列と並ぶ LONG、そのような列と並ぶカーソル変数の CHAR データ、ブロックが返すホスト表、テキストを持つ CALL。JDBC ドライバは文字としてしか返さず、サーバーが末尾の JA16SJIS の第 1 バイトを落とすためです（GUID-B53EF51C、[根拠](../../evidence/sql.md#ja16sjis-round-trip)）。そのようなデータベースでは、ソースのエンコーディングで複数のコードを持つ文字（≒ は Shift_JIS の X'81E0' と X'8790'）を文に含むと拒否します。Pro\*COBOL はソースのバイトを送るためです。Java も同じです。
- 集団項目は `SELECT` と `FETCH` の `INTO` と `INSERT` の `VALUES` でホスト変数になります（10.2、4-17）。`FOR` は `INSERT`、`UPDATE`、`DELETE`、`EXECUTE`、`FETCH` と、文を実行する `OPEN` の前に書き（7-12、E-52）、リリース 8.1 からはリテラルも書けます。Pro\*COBOL が受け付けない書き方は実行前に拒否します：ブロックの外の添字（7-3）、`PIC A` と編集項目（4-16）、小数のある 2 進項目（4-13）（[集団項目と FOR](../../using/input/sql.md#procobol-groups-and-for)）。
- PICX が `PIC X` のホスト変数の送り方を決めます。既定の CHARF は末尾の空白ごと送り、データベースへはデータ項目と同じ大きさの CHAR として送り、Oracle は CHAR とは空白を補って比較します。VARCHAR2 は空白を取り除いて VARCHAR2 として送ります（Pro\*COBOL Programmer's Guide 10.2、4-23、14-25）。ホスト表の要素も同じです。ANSI 記述子の TYPE と SQLDA の BNDDVTYP はその値の送り方を決めます（VARCHAR2（1）は空白を取り除き、LONG（8）と CHARF（96）は残し、CHARF は CHAR として送られます）。Java も同じです（setFixedCHAR。バイトをそのまま送るところでは文の中で `CHAR(n BYTE)` にキャストし、2000 バイトを超えるものと JA16SJIS の第 1 バイトだけで終わるものは拒否します）。PL/SQL ブロックでは、スカラーとホスト表の要素はそのバイト数の CHAR として送られ、表は OCCURS の数の要素を持ちます（19c、4.1.2.2 GUID-C6E97CC3、6.6 GUID-F737A34F、6.6.1 GUID-FD098D13）。ブロックがそれより長い値を与えるときは `USQ051` です（[マニュアルが定めていない動作](../../unspecified-behaviour.md#exec-sql-の点)）。PL/SQL インタプリタ（`plsql = "interpreter"`）も同じようにバインドします（[インタプリタ](../../using/input/interpreters.md)）。Java はそれらをブロックの中の CHAR と CHAR の表に入れます。全体として使う CHARF の表、CALL が値を与えるか、データベースが示さないスカラー、NLS_LANG がデータベースと違う文字セットのときにブロックが値を与えうるものはまだで、文の実行前に拒否します（[java.md](../../translation/java.md)）。CONNECT のユーザー名とパスワードは空白なしで使います。NULL は VARCHAR2 を空白で埋め、CHARF は元の値のままです（4-4、4-8）。STRING と CHARZ はテキストの直後に X'00' が入ります（[テキストと NULL](../../using/input/sqlca.md#ホスト変数のテキストと-null)）。
- `PIC N` のホスト変数は NVARCHAR2 としてデータベースに送ります。デフォルトの CHARSET_PICN=NCHAR_CHARSET がサーバーの各国語文字セットに従って変換するためです（26、14.8.5、12.2、4.9.6.2、4-34）。その文字はどれもデータベースに届き、NLS_LANG の文字セットにない文字も届きます。インタプリタ、コンパイルしたプログラム、PL/SQL インタプリタ、Java で同じです。拒否するもの：PL/SQL ブロックの中の `PIC N` のホスト表。データベースが `PIC N` に入れる値も各国語文字セットで来ます。SELECT INTO、FETCH（カーソル変数ではその最初の FETCH で、10.2、6-25）、RETURNING が列を各国語文字として定義するため（14.8.5）、NLS_LANG の置換文字になる文字はありません。拒否するもの：`PIC N` への LONG、LONG RAW または CLOB、別の FETCH が `PIC N` に入れる列の `PIC X`、ANSI 記述子または SQLDA への FETCH、カーソル変数の後の FETCH で最初の FETCH と違う入れ方をする列、NLS_LANG がデータベースの文字を欠くときの GET DESCRIPTOR による ANSI 記述子の CHAR データから `PIC N` への受け取り（[文字セット](../../using/input/sqlca.md#文字セット)）。カーソル変数の DATE、RAW、BINARY_FLOAT、BINARY_DOUBLE は、`PIC N` にも `PIC X` にも Java で同じテキストになります。JDBC ドライバはその列を定義し直しませんが、同じ変換をします（[java.md](../../translation/java.md)）。
- `CALL "SQLROWIDGET"` は既定の実行時コンテキストでも使えます。null アドレス（方言が認める場合の `NULL`（GnuCOBOL など）か `OMITTED`）か `BY VALUE` の 0 です（G 10.2、4-27）。インタープリタとコンパイル済みプログラムで動き、Java はまだ対応していません（[input.md](../../using/input/sql.md#sqlrowidget)）。
- 文のテキストは、NLS_LANG の文字セットでのバイトのままデータベースへ送ります。X'8790' は X'81E0' にならずそのまま送ります（4-33、GUID-372A5104）。動的 SQL はホスト変数のバイト、静的 SQL はソースのバイトです。文字でないバイトは拒否します。1 つのテキストで 1 つの文字が 2 つのコードを持つものは、それを区別する NLS_LANG と同じ文字セットのデータベースでだけ拒否します。データベースが別の文字セットなら、各コードをその文字に変換するので Java も同じです。NLS_LANG と同じ文字セットのデータベースでは、JDBC は文のテキストを String でしか受け取らないので、Java はそのようなコードを持つテキストを拒否します（[データベースと同じ文字セット](../../using/input/sqlca.md#データベースと同じ文字セット)）。
- 静的な文のテキストはソースのエンコーディングから変換しません。ASCII 以外の文字があるときは、NLS_LANG のバイトがソースのバイトと同じ場合だけ実行します（Shift_JIS なら JA16SJIS(TILDE)、EUC-JP なら JA16EUC(TILDE)）。UTF8 と AL32UTF8 ではソースによらず拒否し（GUID-E8EED541）、ほかの文字セットでも拒否し（GUID-50BE1BB8、どうなるかを述べたページがない）、NLS_LANG がないときも拒否します。インタープリター、コンパイル後のプログラム、Java で同じです（[input.md](../../using/input/sqlca.md#データベースと同じ文字セット)）。
- ソースと `EXEC SQL INCLUDE` のメンバーの各行（COPY の登録集は除く、GUID-0499C071）は Pro\*COBOL の FORMAT と IRECLEN のとおりに読みます。FORMAT=ANSI（既定値）なら FIXED 形式だけ、FORMAT=VARIABLE（11.1 から）なら VARIABLE 形式で、IRECLEN 桁より後にテキストは置けません。そうでないプログラムは実行しません。桁と IRECLEN は `--encoding` のバイトで数えます（根拠は間接的で、ユーザーが決定。EUC の半角カタカナは 2 桁、テスト `pro_cobol_columns_of_euc_and_shift_jis`）。UTF-8 のソースは 11.1 からコメントも含めて ASCII だけです（GUID-E8EED541）。ブロック内で 6/7、7/8、72/73 をまたぐ文字とタブは拒否しますが、コメント行の 7 桁目より後、11/12 をまたぐ文字（PCB-00403）、SQL のコメントの中で 72/73 をまたぐ文字は除きます（GUID-EA15DD4C；[ブロック内の領域の境目](../../using/input/procobol-options.md#procobol-block-area-ends)）。FORMAT=TERMINAL は拒否します（[COMP5 と FORMAT](../../using/input/procobol-options.md#comp5-と-format)；テスト `pro_cobol_format_and_ireclen`、`pro_cobol_line_rules_in_include_members` と `input_line_problems_by_counting`）。
- COMP5=YES（Windows の Oracle の `pcbcfg.cfg` にある `COMP-5= yes`）は、ホスト変数になりうる COMP、COMP-4、BINARY の項目を COMP-5 にします。COMP5=NO、`EXEC ORACLE OPTION` の COMP5、COMP5=YES のときの小数桁を持つバイナリ項目は拒否します（Getting Started for Windows 10.2、A96113-04、2-2；wsr1742952511382；[COMP5](../../using/input/procobol-options.md#procobol-comp5)）。COMP5=YES のとき、SQLCA、ORACA、SQLDA、SQLCODE のバイトは拒否し（`UDT053`；cpe1742952510998）、`--unspecified UDT053=unguaranteed` なら COMP-5 とします。COBSQL では COMP のままです。テスト：`comp5_areas_of_sqllib_udt053_cpe1742952510998`、`cobsql_comp5_leaves_the_sqlca_cpe1742952510998`、`comp5_converts_comp_items_a96113_04_2_2`、`comp5_outside_the_declare_section_guid_5ebbe48c`、`comp5_refused_items_wsr1742952511382`、`pro_cobol_configuration_file_of_windows_a96113_04_2_2`。
- システム構成ファイル（ORACLE_HOME の下の `pcbcfg.cfg`、1.8 では `pcccob.cfg`）と CONFIG= のファイルのオプションを、すべてのバージョンで読みます。レベルはプロジェクトとコマンド行のオプションより下です（26、14.3.1、14.4.3、14.8.8；[構成ファイル](../../using/input/procobol-options.md#procobol-configuration-files)）。テスト `pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8`。
- COPY の登録集にある `EXEC SQL` のブロックは、メンバーの中の登録集でも拒否します。[一部だけがそこか REPLACING にある](../../using/input/procobol-options.md#procobol-exec-sql-in-replacing)ブロックも同じです。プログラムの中で `REPLACE` が変えるブロックと、`REPLACE` が記述項を変えるホスト変数は `USR013` の点です（[ガイド](../../using/replace.md#exec-sql-の中の-replace)）。そこで宣言され SQL 文が使うホスト変数も、[記述項の一部だけがそこにある](../../using/input/procobol-options.md#procobol-host-partly-in-copy)もの（`OLDCOPY` の有無によらない `01 name COPY member` や、REPLACING の中の記述項）を含めて拒否します。Pro\*COBOL は登録集を読まないからです。記述項のうち VALUE か終止符だけがそこにあるか、何もない場合は `USQ140` の点です。`WHENEVER ... DO CALL` のパラメーターはホスト変数ではありません。生成される `item IN group` がコンパイラにとってその記述項を一意に指す場合、そこにある項目はホスト変数名をあいまいにせず、そうでなければ拒否します（README のバグ 634854；HRLHLHCLANU045F001）（GUID-0499C071；8.1.6、2-14；8.0.5、2-12；[input.md](../../using/input/procobol-options.md#procobol-exec-sql-in-copy)、テスト `pro_cobol_exec_sql_in_a_copybook_of_copy`、`pro_cobol_host_variables_in_a_copybook_of_copy`）。
- `JUSTIFIED` の付いた項目は、リリース 12.1 からホスト変数にできます（12.1 のリリースノート、バグ 9266470）。テキストは左に置かれます。8.0.5 ～ 11.2 では PCB-00214 で拒否し、SQL が使う集団項目の中の項目も、レベル 49 の二つの項目からなる `VARCHAR` のテキストも同じです。1.8 のメッセージにはこの番号がないので、1.8 では使えます（[対処](../../using/input/sqlca.md#justified-host-variables)、テスト `host_variable_cases`）。
- `EXEC SQL` のブロックの中の `COPY` 文は、Db2 でも拒否し（SC27-8845-02、p. 289）、OpenESQL では実行します（HRLHLHCOMP02、[証拠](../../../evidence/sql.md#copy-in-exec-sql)）。`LOB COPY` のように SQL の語である `COPY` は、このような文ではありません（[ガイド](../../using/input/procobol-options.md#procobol-exec-sql-in-replacing)、テスト `source_cases`）。
- `EXEC SQL VAR ... IS VARCHAR`、`VARRAW`、`LONG VARCHAR`、`LONG VARRAW` の長さフィールドは、Method 4 と同じくマシンのバイト順で読み書きします。ANSI 動的 SQL で TYPE が 9、15、94、95 の `PIC X(n)` の DATA も同じです（19c、F.1.2、GUID-5EBBE48C）。リトルエンディアンの規則で COMP、BINARY、COMP-4 の項目にある長さフィールドは拒否し（`USQ053`）、そうした項目で始まる `CALL "SQLADR"` のバッファも拒否します。二進の長さ項目とその後のテキストという形でないグループも拒否します（`USQ054`、IBM と Micro Focus の規則で同じ）（[input](../../using/input/sql.md#procobol-の-exec-sql-var-と-arraylen)）。
- データベースを使うとき、`EXEC SQL VAR ... IS RAW`、`VARRAW`、`LONG RAW`、`LONG VARRAW` のホスト変数はそのバイトを RAW として送り、SELECT INTO、カーソルとカーソル変数の FETCH、RETURNING ... INTO で RAW または LONG RAW の列をバイトとして受け取り、PL/SQL ブロックや CALL が与える値もバイトとして受け取ります（長さ項目とデータの集団項目でも同じ。TYPE が 15、23、24、95 の ANSI 記述子の項目でも同じ、DATA があるものも、DATA がなく GET DESCRIPTOR で読むものも含む。そのような SELDVTYP の Method 4 の SQLDA のバッファでも同じ）（10.2、4-31 ページの表 4-9。23、4.1.2.15、4.1.2.22）。インタプリタ、コンパイルしたプログラム、Java で同じです。拒否：同じカーソルまたはカーソル変数の別の FETCH と違う種類のホスト変数に列を入れる FETCH、および別の FETCH がそのようなホスト変数に入れるカーソルから ANSI 記述子または SQLDA への FETCH、PL/SQL ブロックの中の `LONG RAW` のホスト表（`RAW`、`VARRAW`、`LONG VARRAW` のホスト表は実行します。6-11 ページの表 6-1。Java では要素ごとの使用だけで、全体の使用は拒否します）、DATA のないそのような TYPE の項目と別の種類のホスト変数の間の GET DESCRIPTOR DATA（`USQ071`）（[入力](../../using/input/sql.md#procobol-の-exec-sql-var-と-arraylen)）。
- PL/SQL ブロックでは、STRING、VARCHAR、LONG VARCHAR のホスト表は VARCHAR2 の PL/SQL 表、CHARZ と LONG のものは CHAR の表です（10.2、6-11、Table 6-1）。32767 バイトのテキストや要素も完全に渡ります（26、4.1.2.20）。NLS_LANG がデータベースと異なる文字セットのとき、CHAR の表の長すぎる要素は拒否し、Java は CHARZ や LONG の表を拒否します。[interpreters.md](../../using/input/interpreters.md) を参照してください。
- そのようなホスト変数より長い RAW は、入るバイトまで切り詰め、エラーにしません。SQLWARN0 と SQLWARN1 は 'W'、SQLSTATE は 01004 で、標識変数にその長さが入ります（10.2、4-18、4-19。DBMS=V7 または V8 では 7-4）。テキストなら拒否するところでは同じく拒否します（MODE=ORACLE で標識変数なし、DBMS=V7 または V8 で標識変数のないホスト表、ブロック）。固定長の `RAW` や `LONG RAW` より少ないバイトの RAW またはテキストは点 `USQ070` で、どのレベルでも拒否します（インタプリタ、コンパイルしたプログラム、Java、[入力](../../using/input/sql.md#procobol-の-exec-sql-var-と-arraylen)）。
- 少ないバイトを受け取った `VARRAW` や `LONG VARRAW` のデータの残りは点 `USQ078` です。インタプリタはそれを不明とし、それを使うプログラムはそこで終わります。コンパイルしたプログラムと Java はその文を拒否します。切り詰めた値の長さが標識変数（2 バイトの整数）に入らないとき、標識変数は -2 になります（10.2、4-19、5-3）。ANSI 記述子の項目の標識も同じです（10-12）。Java はデータベースを使うとき、PL/SQL の外で 32766 文字を超える CHARF のバインド（LONG 向けなど）を拒否します。JDBC ドライバが固定長の CHAR としてバインドしないためです（ORA-17157。実測では setFixedCHAR だけです）。長さフィールドが 0 の `VARRAW` のグループは、ブロックで Java もインタプリタと同じようにバインドします。[入力](../../using/input/sql.md#procobol-の-exec-sql-var-と-arraylen)を参照。
- Oracle 動的 SQL Method 4 の標識変数（SELDI と BNDDI のアドレス）は 2 バイトの整数で、`FOR :n` では 2 バイトおきに並び、切り詰めた長さが 32767 を超えると -2 です（10.2、5-3、11-4、11-8）。インタープリター、コンパイル済みプログラム、Java とも同じです。数値項目だが符号付きの 2 バイトの 2 進数でないもの、たとえば 11-18 の例の `PIC S9(9) COMP` は拒否します（`USQ095`）。リトルエンディアンの規則では COMP-5 でなければならず、COMP の標識変数は拒否します（11-3。`USQ053`）（[入力](../../using/input/sql.md)）。
- `SET` と `GET DESCRIPTOR` の数値、標識、長さは COMP のほか COMP-5 でもかまいません（10.2、10-4、4-12 の Table 4-6。19c、F.1.2、GUID-5EBBE48C）。インタープリタ、コンパイルしたプログラム、Java とも同じです。符号のない項目は拒否します（4-13）（[入力](../../using/input/sql.md#procobol-の記述子)）。
- 数値は PICTURE ではなくバイトに従って COMP-5 のホスト変数に入り、Micro Focus の規則でも同じです。32767 は `PIC S9(4) COMP-5` に入ります（10.2、4-5、4-31。HRLHLHCLANU943）。インタープリタ、コンパイルしたプログラム、Java とも同じです。NOTRUNC のもとの COMP も同様ですが（HRCDRHCDIR73）、Java は除きます。PICTURE で切られる COMP では点 `USQ097` で、既定では拒否し、`unguaranteed` では警告を出して数値の全部を受け取ります。符号のない項目は、2 バイトで 0 から 65535、4 バイトで 0 から 4294967295 を受け取ります（Pro*COBOL 8.0.5 の readme、w28.htm）（[入力](../../using/input/sql.md#procobol-の-2-進ホスト変数の数値)）。
- Oracle 動的 SQL 方法 4 の FETCH は、テキストを切り詰めると SQLWARN0、SQLWARN1、SQLSTATE 01004 を設定します（10.2、8-9）。インタープリタ、コンパイルしたプログラム、Java とも同じです。SELDI にアドレスがないときは、標識変数のないホスト変数と同じく拒否するか切り詰めます（4-20、5-5、7-4）。NUMBER は切り詰めず、短い形で書きます（12.2、4-8）（[入力](../../using/input/sql.md)）。
- PL/SQL のブロックか CALL（INTO を含む）が、文の前の長さフィールドより長く宣言の長さに収まる値を VARCHAR に与えると、点 `USQ096` です（10.2、6-1、6-8、6-16）。既定では拒否し、`unguaranteed` では警告を出して値の全部を受け取ります。インタープリター、コンパイル済みプログラム、Java とも同じです。ガイドのとおり、文の前に宣言の長さを長さフィールドに入れてください（[入力](../../using/input/interpreters.md)）。
- 動的 SQL の `CALL` は、`EXECUTE`、`EXECUTE IMMEDIATE`、`OPEN` のどれでも、`EXEC SQL` の `CALL` と同じく `USING` のホスト変数に値を返します（10.2、6-16、9-22、11-22）。データベース、PL/SQL のインタプリタ、回答のどれでも、また `run`、コンパイル済みプログラム、Java のどれでも同じです。ブロックか `CALL` が読むだけの、または IN パラメータに渡すホスト変数は、テキストと標識変数を保ちます。まだできないもの：記述子や SQLDA に `CALL` が値を与えること（9-23、実行前に拒否）と、Java で PICX=CHARF の `PIC X` を OUT パラメータに渡すこと。テキストに SQL だけが持つ関数（`DECODE` など）がある `CALL` は、パラメータを知る必要があるところでは実行前に拒否し、`CASE` で解決します（[PREPARE した CALL](../../using/input/databases.md#procobol-prepared-call)）。
- `PREPARE` はデータベースにテキストを解析させます。-900 や -942 などのエラーは `PREPARE` で返り、その後の EXECUTE と OPEN は -1003 になり、プレースホルダーのないデータ定義文は `PREPARE` で実行され、2 回目の EXECUTE は点 `USQ122` です。`PREPARE` とは別の接続での文は点 `USQ126`、MODE=ANSI で COMMIT の後の問合せでない文は点 `USQ127`、8.1.6 以降の RELEASE_CURSOR=YES で準備し直さない 2 回目の実行は点 `USQ129`、問合せの EXECUTE は点 `USQ133`、ホスト表と単独の項目が並ぶ EXECUTE は点 `USQ134` です。コロンのないホスト変数と引用符のない文も使えます（9-14、E-55）（10.2、3-6、9-3、9-10、9-4、9-14、Database Error Messages 19、72-14、Precompilers 1.8、第 10 章）。インタプリタ、コンパイルしたプログラム、Java で同じです。Java ではパッケージ DBMS_SQL と DBMS_UTILITY が必要です。[PREPARE](../../using/input/databases.md#prepare) を参照してください。
- 動的 SQL：`EXECUTE` と `OPEN` の `INTO DESCRIPTOR` は、`RETURNING` の 1 行を `REF DATA` で受け取ります（10.2、10-14、10-17、10-18）。`FOR n` はまだです。記述子のエラーは SQL-02145 から SQL-02148 と SQL-02150 です（Database Error Messages 19、154-7）。WITH MAX を超える DESCRIBE INPUT または OUTPUT は点 `USQ161`、Method 4 で MAX-VNAMEL より長い名前は切り詰められ、CUR-VNAMEL を読むときその長さの表は `USQ160` です。動的ブロックのプレースホルダーは現れるたびに自分のホスト変数を取り（10.2、9-22）、数が違えば点 `USQ123`、同じホスト変数を与えた 2 つにブロックが違う値を与えれば `USQ125` です。WITH MAX を超える GET DESCRIPTOR は点 `USQ124` です。`CURRENT OF` に使うカーソルの `WITH HOLD` は拒否します（10.2、3-16、3-11）。インタプリタ、コンパイルしたプログラム、Java で同じです。[記述子](../../using/input/sql.md#procobol-の記述子) を参照してください。
- インラインの `SELECT_ERROR` はその後の文に効きます（10.2、14-7、14-27）。実行の前に拒否するもの：`DECLARE` より前のカーソルの使用（5-10）、先頭 31 文字が同じカーソル名（5-9）、`WITH HOLD` と `FOR UPDATE`（3-11）、`DECLARE DATABASE` のない名前の `AT`（3-5）、`RELEASE` を付けた `ROLLBACK TO` と `FORCE`（3-14、E-57）。[先に宣言するもの](../../using/input/sql.md#procobol-で先に宣言するもの) を参照してください。
- カーソルの準備済みの文が問合せでないとき、`OPEN` はサンプル・プログラム 10 と 12 のようにその文を実行します（10.2、11-22）。インタプリタ、コンパイルしたプログラム、Java で同じです。その後の FETCH は拒否します。[OPEN](../../using/input/databases.md#問合せでない文の-open) を参照してください。
- データベースを使うとき、ホスト表のある行のエラーはその前の行を残し、SQLERRD(3) がそれらを数えます（10.2、7-6、8-6）。ホスト変数に対して大きすぎる数値はエラーで、USAGE と SIGN により ORA-01455、ORA-01457、ORA-24353、ORA-01426 のどれかです（4-31、8-24、[数値](../../using/input/sqlca.md#数値)）。数字のテキストは数値の項目に入り、数値でないテキストと DATE はエラーです（ORA-03400、ORA-00932、4-31）。SQLWARN2、SQLWARN3、SQLWARN5 が設定されます（8-9）。インタープリタ、コンパイルしたプログラム、Java で同じです。OPEN は PREFETCH のとおりに行を先読みし、8.1 からの既定値は 1 なので、最初の行のエラーは OPEN で出ます（10.2、5-13、14-26。行数の記述がなければ `USQ121`）。FOR UPDATE カーソルでは先読みしません（3-16）。WHERE のない UPDATE と DELETE の後、行を変更する文にグループ関数があるとき、エラーのあるものをコンパイルしたブロックの後の個々のフラグは点 `USQ115` で、列より多いホスト変数（`USQ116`）と、大きすぎる数値の後の FETCH（`USQ117`）は拒否します（[入力](../../using/input/sqlca.md#警告と切り詰めたテキスト)）。
- 39 桁か 40 桁の NUMBER（SQL Language Reference 10.2、2-10）、たとえば 1 / 3 や多くの AVG の結果は、ブロック以外のどの方法で来ても、項目より小数の桁が多いほかの数値と同じように COMP、COMP-5、COMP-3、DISPLAY に入ります。COMP、COMP-5、COMP-3（10.2、4-5）と `SIGN LEADING SEPARATE` の DISPLAY では切り捨て、ほかの形の DISPLAY では丸めます（Oracle Database Free 23.26.4 で測定）。COMP-1 と COMP-2 には Oracle のクライアントが作る 2 進数が入ります。`PIC X`、`VARCHAR`、NUMBER、VARNUM へは拒否します。まだ対応していません（[数値](../../using/input/sqlca.md#数値)）。インタープリター、コンパイルしたプログラム、Java で同じです。ブロックが COMP-3 と DISPLAY に渡す数値は丸めます。問い合わせが符号のない DISPLAY の項目に渡す 0 未満の数値は ORA-24355 で、COMP-3 では拒否します。SQLDA の DECIMAL の書式の小数桁数が数値より少ないときは点 `USQ128` で、既定では拒否します（11-14 と 4-5 が食い違うため）。COMP-1 と COMP-2 には Oracle のクライアントが渡す 2 進数が入り、最も近い数でないことも多くあります（Oracle Database Free 23.26.4 で測定）。
- `CREATE PROCEDURE`、`FUNCTION`、`PACKAGE`、`TRIGGER`、`TYPE` とその本体は、静的 SQL でも動的 SQL でも実行でき、インタプリタ、コンパイルしたプログラム、Java で同じです。静的な `CREATE PROCEDURE`、`FUNCTION`、`PACKAGE`、`PACKAGE BODY` がコンパイルできないと、SQLWARN0 と SQLWARN5 が 'W'、SQLSTATE が 01000、SQLCODE が 0 になります（10.2、6-16、8-9）。ほかの文（動的なものを含む）がデータベースのこの警告を受けると、`USQ120=measured` でないかぎりプログラムは止まります。トリガーの `:NEW` と `:OLD` は EXECUTE IMMEDIATE と PREPARE でだけ使えます。[ストアドサブプログラム](../../using/input/sql.md)を参照してください。
- ◐：PL/SQL のブロックはデータベースか答えで実行し、`plsql = "interpreter"` なら Oracle 19、21、23、26 の [PL/SQL インタープリター](../../using/input/interpreters.md#plsql-インタープリター)が実行します。インタープリターが実装しているのは、まだ言語の一部です。ブロック内の SQL 文はデータベースに渡すか、記述の答えを受け取ります。一部の文は[拒否します](../../using/input/sql.md#拒否する-procobol-の文)。インタープリターは CHAR と VARCHAR2 のバイト数をデータベース文字セットで数えます：AL32UTF8、UTF8、US7ASCII、JA16SJIS、JA16EUC とその TILDE 形式。ほかの文字セットのデータベースはブロックの実行前に拒否します（PL/SQL Language Reference 23、3-1、4-23）。テキストのバインド変数とホスト表の要素は、その値と宣言の長さに応じて、AL32UTF8 か JA16SJIS のデータベースで NLS_LANG ごとに Oracle Database Free が PL/SQL に与えるバイト数を持ちます。32767 バイトを超える値は Oracle では LONG で、ブロックの前に拒否します。ほかの文字セットのデータベースでは、それに値を与えうるブロックを拒否し、Oracle がエラーなしに切る値は点 USQ056 です。`plsql = "database"` では、切られた値と同じ長さで戻った値もブロックの後でこの点になり、Java も同じです。データベースを使うとき、テキストのバインドはその値に合わせた大きさなので、8191 文字より長いホスト変数の値もデータベースに送り、残るのは Oracle 自身の制限だけで、run と Java で同じです。ブロックか CALL の 32767 バイトを超えるテキストと、UTF-8 で 32764 バイトを超える PIC N は、Java では未対応として拒否します。16383 文字を超える PIC N も同じで、その JDBC の結果は Oracle がカーソルを共有するかどうかに左右されますが、run の結果は左右されません。ブロックか CALL の 32767 バイトを超える CHARF と、データベースの文字集合で 32767 バイトを超えるテキストも同じく拒否します。テキストのバインドを含む式の上限は、ブロックの中でも Java と run で同じです。いくつかは Java が拒否します。PL/SQL の持つバイト数より長い値を受け取る CALL は、未対応として理由を示して拒否し、run と Java で同じです。ブロックの VARCHAR2 のホスト表の要素は、run でも Java でも最大 32767 バイトで送り、それより長いものはブロックの前に拒否します。切られた値と同じ長さで戻った VARCHAR2 のホスト表の要素も USQ056 で、それだけ長い各国語のバインド変数はどの文字セットでも点 USQ068 です。Java はブロック内のテキストのローカル変数を、同じ文字セットでも、OCI を通したときの PL/SQL と同じ大きさにします。

詳細：[compatibility-notes.md](../compatibility-notes/procobol.md#note-17)。

¹⁸ バージョンによって異なります。8.0.5 には LOB、実行時コンテキスト、ANSI 動的 SQL がなく、8.1.5 はマルチスレッドをサポートしません（8.1.6 で `ENABLE THREADS` が加わりました）。11.1 からは `COMMON_PARSER=YES` が `INTO` のコロンのないホスト変数を拒否します。FORMAT=VARIABLE は 11.1 で加わり、それより前では拒否します（Programmer's Guide 11.1、14-17）。後のリリースのオプションは拒否します。PREFETCH は 8.1 より前（9.2、xli）、CHARSET_PICX と CHARSET_PICN は 10.2 より前、DB2_ARRAY、FILE_ID、IMPLICIT_SVPT、MAX_ROW_INSERT、OUTLINE、OUTLNPREFIX、PICN_ENDIAN、RUNOUTLINE、STMT_CACHE は 11.1 より前、CWH_SQL99 は 11.2 より前、PLAN_ のオプションと MEMFORPREFETCH は 12.1 より前です（テスト `options_by_release`）。11.2 以降は、CWH_SQL99=NO でない限り ROLLBACK が WITH HOLD のカーソルも閉じ、11.2 より前は開いたままです（11.2、What's New xxvii；26、E.14；テスト `cwh_sql99_rollback_closes_held_cursor`、`pro_cobol_release_of_the_command_line`）。詳細：[compatibility-notes.md](../compatibility-notes/procobol.md#note-18)。

Micro Focus のプリコンパイラ OpenESQL は `sql = "openesql"`（`--sql openesql`）で選びます。`--sql` が何であっても、その SQL を解析します。

| プリコンパイラ | バージョン | 構文の根拠 | 厳格モード | 予約語 | 実行 | 参考資料 |
| --- | --- | --- | --- | --- | --- | --- |
| OpenESQL（Micro Focus） | Visual COBOL 11.0。構文図は Visual COBOL 3.0〜12.0 と Enterprise Developer 2.1〜12.0 | マニュアル ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ `sql = "openesql"` か指令 `SQL` で、答えを使って；◐ ¹⁹ ODBC を通したデータベースで | ✔ 埋め込み SQL 文、日本語 HTML（[参考資料](../../../../reference/README.md)） |

¹⁹ 埋め込み SQL 文（HRDBRHESQLOE01）の各文を、各ページの書き方と例のとおりに解析します（テスト `openesql`）。`--strict` があればすべてのバージョンの構文図（87 個の仕様）と照合し、そのキーワードを SQL の中の名前として予約します（テスト `diagrams_of_open_esql`）。`VAR` や `ARRAYLEN` のようなほかのプリコンパイラの文は報告します（テスト `other_precompilers_in_open_esql`）。Enterprise Developer の文のプレフィックス（omn1742951800388）は解析します。`[NOPLAN]` はプレフィックスのない文と同じように実行し、`[MAINFRAME]` と `[NODIALECT]` は拒否し、厳格モードは各プレフィックスを報告します（テスト `statement_prefixes_of_open_esql_omn1742951800388`）。`sql = "openesql"` か指令 `SQL` があれば、これらの文を記述の答えで実行します。ページが述べていないものは拒否します。cargo の機能 `odbc` があり `[database]` が ODBC の種類なら、CONNECT（bcj1764777205979）、DISCONNECT（iij1742952484981）、COMMIT、ROLLBACK、AUTOCOMMIT（HRDBRHSQLO06）、SELECT INTO、行や定義を変える文、前方へのカーソルはデータベースで動き、SQLCODE はドライバーの SQLSTATE から得ます（fne1742952527671）。PostgreSQL 16 と psqlODBC で確かめました（`tools/odbc-test.sh`）。SQL Server、MySQL、Db2 の種類は読みますが、決定によりデータベースでは確かめません。実行の終わりや DISCONNECT、CONNECT RESET のときに COMMIT で終えていない変更は点 `USQ055` と `USQ058` です。PostgreSQL が書いていないものは変更ではありません。文字列、日付、時刻のデータ型 `SQL [TYPE] [IS]`（`-RECORD` の集団項目も）はホスト変数になります（[openesql.md](../../using/input/openesql.md#文字列日付時刻の-sql-の型)）。点は `USQ135` と `USQ136` です。準備した文のカーソルは `FOR READ ONLY` か `FOR UPDATE` を持てます（vrs1742952484075）。ホスト変数を使う動的 SQL もデータベースで動きます（PREPARE jmt1742952515913、EXECUTE xhp1742952515067、EXECUTE IMMEDIATE ezh1742952515167）。中かっこで囲んだストアド プロシージャの呼び出しも動きます（cdz1742952471651）。ページが決めていないところは点 `USQ063` から `USQ065` です。DESCRIBE（SELECT LIST FOR と BIND VARIABLES FOR の形、DESCRIBE CURSOR（elf1742952514882）も）、PREPARE INTO、USING DESCRIPTOR も動きます（HRDBRHESQL0C、HRDBRHESQL18、BKDBDBDATAS019）。決めていないところは点 `USQ074` と `USQ075` です。SQLDA が指す項目は COMP-5 で、SQLTYPE に 8192 と 4096 を足すと COMP です（cck1742952470485。[バイト順](../../using/input/openesql.md#sqlda-order-of-bytes)）。SQLTYPE 448 と 456（標識変数付きなら 449 と 457）の長さは Server Express 2.0 から COMP-5 で、Server Express 2.0 より前、Micro Focus のリリースを持たない規則、および 8192 を付けたときは点 `USQ143` です。SQLTYPE 454 と 455 は 452 と 453 と同じ固定長文字の項目です。`SET CONNECTION`（yfj1742952516683。どの接続でもない名前は点 `USQ072`）、ページにあるすべてのオプションの `SET OPTION`（zao1742952516965。ページが定めていないところは点 `USQ098`〜`USQ100` と `USQ102`。`HOST` はドライバーにキーワードがあるとき。`DETECTDATE SERVER` はドライバーに `SQLDescribeParam` があるとき）、`SET :h = CURRENT CONNECTION` と `CURRENT DATABASE`（dvh1742952516867。`OPTION` は点 `USQ091`）、トレースを書かず、それを警告する `SET TRACELEVEL`（dkf1742952517148）、`GET DIAGNOSTICS`（ykl1742952515265。ページが定めていないところは点 `USQ092`、`USQ094`、`USQ101`）と、DECLARE CURSOR または BEHAVIOR の型と同時実行制御をドライバーが受け付けるカーソル（psqlODBC では `STATIC` と `KEYSET`、`OPTCC`。ドライバーが複数を持つときの `SCROLL` と `OPTIMISTIC` の選択は点 `USQ079`）の `FETCH NEXT`、`PRIOR`、`FIRST`、`LAST`（wyi1742952484157、HRDBRHSQLO08）、位置付け `UPDATE` と `DELETE`（bmh1742952517431、fut1742952514698）も、動的 SQL の中でも動きます。INSERT、探索 UPDATE と DELETE、SELECT INTO、FETCH NEXT、準備済みの INSERT、UPDATE、DELETE の EXECUTE のホスト テーブル（`SQLERRD(3)` は各 FETCH が取得した行数。HRDBRHESQL0K、HRDBRHESQL0T、HRDBRHESQL0I、xhp1742952515067、BKDBDBHOSTU002）、`SQL_REAL` と `SQL_DOUBLE` としての COMP-1 と COMP-2（16 進形式のものは `SQL_DOUBLE`）、バイナリ列（uie1742952528511、GUID-54084BF1）、`SQL TYPE VARBINARY` と `LONG-VARBINARY` のホスト変数と、バイナリ列を受け取るレベル 49 の集団項目（GUID-B5BE97B5、GUID-03F56450、tvg1742952540748。レベル 49 の集団項目のバイトは、動的 SQL と ALLOWNULLCHAR ならバイナリ列に入り、ほかの静的な文では点 `USQ110`。パラメーターの型が分からないとき、テキストは静的な文なら VARCHAR として送り、前の 2 つでは点 `USQ113`）、`SQLWARN1` での切り詰め（iaf1742952518103）も動き、`FOR :n` があっても同じです。ページが決めていないところは点 `USQ081`〜`USQ084` と `USQ086`〜`USQ090` です（`USQ085` は廃止し、`USQ086` は `unguaranteed` で 0 と 00000 を取ります。`USQ090`：OPEN の USING にあるホスト テーブル。データベースがあってもなくても同じ）と `USQ103`（0 以下の `FOR`）です。ストアド プロシージャの `CALL` と `EXECSP`（iaq1742951816041、gmc1742952483983。ホスト テーブルでも）、カーソルによる結果セットと `GET NEXT RESULT SET`（yiw1742952217328、qez1742952484255。カーソルのない結果セットは点 `USQ112`、戻ってくる値をちょうど 1 行で返さない呼び出しの `CLOSE` は点 `USQ114`。PostgreSQL に複数のルーチンがあれば、型によって選ばれるもの）、`INIT` の開始時の接続（ibk1742952485065。失敗すると SQLCODE は -1、hqm1742952528237。あとから始まるプログラムの `INIT` は点 `USQ111`）も動きます。動的 SQL の `CALL`、ほかの文のホスト テーブル、動的 SQL の `WHERE CURRENT OF`、Java はまだです（[openesql.md](../../using/input/openesql.md#odbc-を通して動くもの)）。詳細：[compatibility-notes.md](../compatibility-notes/procobol.md#note-19)。

<a id="cobsql-of-micro-focus"></a>

#### Micro Focus の COBSQL

`PREPROCESS(cobsql)`（短縮形 `P(cobsql)`）は読み取り、そのオプションも検査しますが、これを持つプログラムは、下に拒否として挙げたものを除き、Pro\*COBOL のプログラムとして実行します。これがあると Micro Focus のコンパイラはコンパイル中に Pro\*COBOL を自分で動かすので、Oracle のプログラムはプリコンパイラを `$SET` 行に書いておけます。そのようなプログラムを `sql = "oracle"` として実行するのに要ることの多くはマニュアルに書かれていますが、書かれていない点もあります。探した記録と書かれていない点は [evidence.md](../../evidence/sql.md#mf-cobsql) にあります。

できていること（テストは `crates/cobaltite-rules/tests/cobsql.rs` と `crates/cobaltite-interp/tests/cobsql.rs`）：

- 指令はページのとおりに分けます：END-COBSQL、END-C か END までは COBSQL のオプション、ENDP までは Pro\*COBOL のオプション、指令の前と ENDP の後はコンパイラ指令です。ENDP がなければ残りはすべて COBSQL が取り、コンパイラには届きません。テスト `cobsql_end_markers`、`cobsql_without_endp`（qfm1742952511753）。
- `$SET` の `NAME=value` を読むようにしました。値や名前が複数のトークンからなる場合も同じです（`csqlt=oracle8`、`declare_section=yes`）。以前はそのような行が黙って読み飛ばされていました。それでも文法が読めない `$SET` はテキストとして残し、理解できないオプションとして拒否します。読み飛ばすことはありません。PREPROCESS(cobsql) が `NAME=value` を受け取らない場所では、理解できないオプションとして拒否します。GnuCOBOL では cobc 3.2 と同じです（`-std=default` でも `-std=mf` でも "syntax error, unexpected ="、[evidence.md](../../evidence/sql.md#mf-cobsql)）。テスト `cobsql_options_with_values_are_read`、`cobsql_values_of_more_tokens`、`unreadable_set_is_refused`、`name_equals_value_in_set_of_gnucobol`。
- 短縮名 CSQLT、CST、CSP、DEB、DIS と、オプションのページにある NO 形式（`cobsql_short_names`、vso1742952352784）。
- COBSQLTYPE：ORACLE、ORACLE8、指定なし、誤った値はどれも Oracle を選びます。最後のものだけが有効で、最後のものが誤っていれば CSQL-I-003 の注意のために残します。ページには ORACLE、ORACLE8、SYBASE、INFORMIX-NEW しかないので、ORA と ORA8 は誤った値として扱います。PREPROCESS(cobsql) の例は `csqlt=ora`、Oracle のガイドは `CSQLT=ORA8` と書いていますが、これらも Oracle を選びます。SYBASE と INFORMIX-NEW は、そのプリコンパイラがここにないので拒否します。テスト `cobsql_type_chooses_oracle`、`cobsql_last_type_counts`、`cobsql_sybase_informix_refused`（pbg1742952534367、xqe1742952536056、qfm1742952511753）。
- END-C と ENDP の間のオプションは `--precompiler-option` と同じように検査します（[input.md](../../using/input/procobol-options.md#procobol-のオプション)）。そのため COMP5=NO、FORMAT=TERMINAL、知らないオプション、10000 から 65535 の PREFETCH は拒否します。後のリリースのオプションは、リリースがわかるところで拒否します。テスト `cobsql_options_reach_pro_cobol`、`cobsql_prefetch_range_and_abbreviations`（qfm1742952511753）。
- リスト、メッセージ、デバッグファイル、ビルドだけを変えるので、ここでは何もしないオプション：DEBUGFILE、DISPLAY、HSFTRACE（SMFTRACE）、KEEPCBL、SQLBGP、SQLDEBUG、STOPCHK、TRACE、VERBOSE と、BELL、BRIEF、CONFIRM、LIST、WARNING。拒否するもの：XAID（Enterprise Server）、ページにない NO 形式、`=` 付きの LIST と WARNING（ysj1742952534248 にはその形がありません）、それ以外のすべて。MAKESYN と KEEPCOMP は COMP-5 への変換のために残します。テスト `cobsql_options_which_do_nothing`。
- CSTOP と CSP は Windows では受け付け、そこでは何も変えません：これらが読み込むモジュールはプログラムが異常終了したときにロールバックします（kzt1742952534548）が、ここではどの実行方法もすでにそのロールバックをします。UNIX ではどの形も拒否します。ページの Comments に "This directive is not available on UNIX" とあるためです。規則がプラットフォームを示さないときも、設定のしかたを添えて拒否します。
  - Oracle は「異常終了した」（terminates unusually）プログラムがコミットしなかったものをロールバックします（Pro\*COBOL Developer's Guide 26、3.5、3.6、3.9）。データベースがあるとき、`run`、コンパイルしたプログラム（ODPI-C）、Java（JDBC）は終了時にコミットしません。記述ファイルは実行の後に何も残しません。
  - プラットフォームは規則ファイルの `platform` から取ります。プログラムを検査する箇所での拒否は `cobsql_cstart_cstop_by_platform`（interp）でテストします。
  - テスト：`cobsql_cstop`（rules：Windows、UNIX、プラットフォームなし）、`cobsql_cstop_kzt1742952534548`（`sql/cases.rs`、つまり Java でも、記述ファイルで）、`cstop_abnormal_end_rolls_back_kzt1742952534548`（CLI の `tests/oracle.rs`、データベースとプラットフォーム Windows で：実行時エラー、拒否、COMMIT なしの STOP RUN の後、`run`、コンパイルしたプログラム、Java のどれでも行は消えていて、表はすぐにロックできます。先に COMMIT したときは行が残ります）。
- CSTART と CST も同じく Windows では受け付け、そこでは何もしません。プログラムのリンクと読み込みのしかただけを変えるためです（zir1742952510930）。UNIX と、規則がプラットフォームを示さないときは、どの形も拒否します。ページの Comments に "This directive is not available on UNIX" とあるためです（ozg1742952534466）。テスト `cobsql_cstart`（rules：Windows、UNIX、プラットフォームなし）、`cobsql_cstart_cstop_by_platform`（interp）、`cobsql_cstop_kzt1742952534548`（`sql/cases.rs`、Java でも）。
- `==`（`csqlt==ora` など）は拒否します：ページでは UNIX の `cob` のコマンド行にしか出てきません。
- この指令はソースの解析前に Pro\*COBOL を選びます。`--sql oracle` と同じで、CLI でもプロジェクト（`Project::settings_for`。デスクトップアプリも使います。そのエディターは保存したファイルを表示するだけだからです。LSP は下を参照）でも同じです。END-C と ENDP の間のオプションは Pro\*COBOL のオプションのいちばん下のレベルになります（qfm1742952511753）。テスト `cobsql_pre_scan_of_the_start`、`cobsql_chosen_before_parsing`、`cobsql_options_named_twice`、`cobsql_pre_scan_bytes_and_formats`、`cobsql_with_nopreprocess`（rules）、`cobsql_chooses_pro_cobol`、`cobsql_conflicts`、`cobsql_in_free_format_by_directives`、`cobsql_of_unsaved_text`（project）、`cobsql_chooses_pro_cobol`（CLI `tests/input.rs`）、`cobsql_of_unsaved_text`（LSP `tests/server.rs`）。
  - 探す場所：まずソース外の指令（`--directives`、`cobol.dir`、プロジェクトの `directives`）、次にソースの先頭の `$SET` 行です。コンパイラが処理する順序と同じです（Visual COBOL 8.0 の GUID-BC811861）。ソース外の指令の SOURCEFORMAT が先頭の行の読み方を決め、SOURCEFORMAT を持つ `$SET` がその後の行の読み方を決めます。リテラルの中の SOURCEFORMAT は数えません。固定形式と可変形式では `$` は 7 桁目（Visual COBOL 11.0 の HHBUCHCOMP08）、自由形式では 1 桁目だけを見ます。桁は Micro Focus と同じくバイトで数えるので、固定形式のテキストは 72 バイト目で終わります。
  - 探すのをやめる場所：空行、注記、`$SET`、`$DISPLAY` のどれでもない最初の行です。そのため、プログラムの中、コピーブックの中、`$IF` や `>>` の後の `$SET` は Pro\*COBOL を選びません。そのようなプログラムは指令を検査するところで拒否します。
  - 拒否するもの：別のプリコンパイラを指す `--sql`（`none` も）。プロジェクトでは `none` 以外のプリコンパイラを指す `sql`。プロジェクトでは `none` が既定値で、提案される `cobaltite.toml` にも書かれるためです。END-C と ENDP の間と `--precompiler-option` や `precompiler-options` の両方にある Pro\*COBOL のオプション。どちらが効くかを書いたページがないためです（DEFINE は両方にあってもかまいません。DEFINE はそれぞれ記号を 1 つ加えるためです。Pro\*COBOL 26ai、14-14）。この指令と一緒の NOPREPROCESS（前でも後でも）。`$SET` には書けず（「$SET: No (with NOPREPROCESS)」、Visual COBOL 11.0 の HRCDRHCDIR56、Server Express 2.0 の cyadir）、ソース外で PREPROCESS(cobsql) に何をするかを書いたページがないためです。CLI では、指令を持つソースと持たないソース、または違うオプションを渡すソースを一緒に与えること。プリコンパイラは与えたソース全体で 1 回だけ選ぶためです（プロジェクトはファイルごとに選びます）。
  - プロジェクトはそのようなファイルに、理由を `refused` に入れた設定を返します。その設定でファイルを読むとその理由で失敗します。CLI、LSP、デスクトップアプリのどれでも同じです（`cobaltite_backend::session::options`）。
  - LSP はこの指令を、保存したファイルではなくエディターのテキストから取ります（`Project::settings_of_text`）。そのため、追加または削除した `$SET P(cobsql)` は保存する前から効きます。テスト `cobsql_of_unsaved_text`（project、LSP）。
    - 各行はファイルを読むエンコーディングでのバイトとして読むので、桁は保存したファイルと同じくバイトで数えます。このエンコーディングは、ファイルの `[[override]]` にあればそのエンコーディング、なければプロジェクトのエンコーディングです。保存したファイルが UTF-8 のバイト順マークで始まるときは UTF-8 です（GUID-8D8BB85B）。テキストが U+FEFF で始まり、保存したファイルにマークがないときは、解析と同じくファイルのエンコーディングで読みます。ISO-2022-JP ではコードが前のエスケープシーケンスで決まるので、行のわかっている先頭部分をまとめてエンコードします。第 72 桁と第 73 桁にまたがる漢字（ESC $ B の後の ASCII の 2 バイト）やエスケープシーケンスは、保存したファイルでもエディターでも、ほかのエンコーディングでこの 2 桁にまたがる文字と同じく拒否します（テスト `cobsql_pre_scan_in_iso_2022_jp_columns_72_and_73_hhbuchcomp08`（rules）、`cobsql_of_unsaved_text`（project））。プロジェクトがエンコーディングを指定せず、`COBALTITE_ENCODING` が既知のエンコーディングでないときは拒否します。
    - 同じ長さの複数のコードが表す文字（Shift_JIS の Ⅰ、≒、∵）は、エンコーダーが与えるコードとして扱います。このコードはデコードすると同じ文字に戻ります。
    - バイトがわからない文字（文字でないバイトにエディターが表示する U+FFFD、エンコーディングにない文字、コードの長さが違う文字）は、見つかるものを変える場所でだけ拒否します。固定形式と可変形式の 1 桁目から 6 桁目（7 桁目の位置がわからなくなるため）と、指令の行の行末までのテキスト（固定形式では 72 桁目まで）です。注記行、72 桁目より後、探すのをやめる行、指令のないファイルでは数えません。
- この指令を持つプログラムは、下で拒否するものを除き、END-C と ENDP の間のオプションで Pro\*COBOL のプログラムとして実行します。テスト `cobsql_without_binary_items_runs`（interp）と `cobsql_runs_with_its_options`（CLI、記述ファイルに対して：END_OF_FETCH=100 で行がないときの SQLCODE は 100）と `cobsql_end_of_fetch`（sql/cases.rs。Java でも実行し、同じ結果になります）。拒否：どの節でもコピーブックの中でも USAGE が COMP、COMP-4、BINARY の項目（`cobsql_comp_items_refused`、`cobsql_items_in_copybooks`）、NOMAKESYN と KEEPCOMP（`cobsql_keepcomp_nomakesyn_still_refused`）、SQL 文の外で、SQLCA か ORACA の中の 2 進項目を含む項目（領域全体、SQLERRM）のバイトの使用（MOVE、DISPLAY、REDEFINES、部分参照）と SQLDA。2 進のフィールドを値として読むのは実行します。代わりに使える COBSQL 用の COMP-5 の SQLCA を示すページはありません（`cobsql_sqlca_bytes_refused`）。理由は次の段落にあります。
- 解析したソースの指令を検査するとき、解析前の探索で見つからなかった PREPROCESS(cobsql)（コピーブックの中、`$IF` や `>>` の後、プログラムの最初の行より後、または `$` が 7 桁目にないもの：「$ 文字を 7 桁目に記述する必要があります」、HHBUCHCOMP08。自由形式では 1 桁目だけ）は、一般的な理由ではなく固有の理由で拒否します（プログラムの中では、プログラムの前にだけ置ける指令としてすでに拒否されます、HRCDRHCDIR56）。Pro\*COBOL が選ばれていないときも拒否します。検査として、解析したソースが与える指令は解析前に読んだものと同じでなければなりません。`$` の桁は両方で同じ規則（`cobsql::dollar_column`）を使います。COBSQL はプログラムの最初の行かソースの外で設定します (vpw1742952351254)。テスト `cobsql_found_late`（interp）と `cobsql_chooses_pro_cobol`（CLI、コピーブック）。
- この指令を持つ入れ子のプログラム、クラス、メソッドは拒否します。COBSQL はオブジェクト指向のプログラムと入れ子のプログラムを受け付けません（COBSQL (Known Issues)、qzy1742952329320。pda1742952467598）。テスト `cobsql_refused_programs`。
- この指令があるとき、次のものをページ付きで拒否します（`crates/cobaltite-semantics/src/cobsql.rs`、テスト `cobsql_refused_items_and_lines`）：自由形式（CSQL-F-047、zak1742952538582）。コピーブックの外で Pro\*COBOL 8 以降が拒否するもの：ポインター項目、レベル 88 の項目、external-form の項目、Local-Storage 節と Thread-Local-Storage 節（usv1742952511467。例外は COPY のコピーブックだけです。EXEC SQL INCLUDE のファイルは Pro\*COBOL が開くためです。テストは CLI の `cobsql_items_in_copybooks`）。Data Division の `*>` で始まる注記と、後にピリオドのない SQL 文 (wsr1742952511382)。73-80 桁に文字があり後にピリオドのない埋め込み SQL 文。Pro\*COBOL が次の行を注記にしてしまうためです（CSQL-W-040、qzy1742952329320）。Pro\*COBOL 単体は 73-80 桁を無視するので（「columns 73 through 80 are ignored」、Pro\*COBOL Programmer's Guide 8.0.5、3-2）、この規則は COBSQL のときだけです。指令ファイルのフォルダー（現在のフォルダー、次に COBOL システムのフォルダー）に `cobsql.dir` があるときは、ここでは読まないので拒否します（vpw1742952351254、テスト `cobsql_dir`）。同じページの「constants in a Value clause」はページに説明がありません。Oracle のガイドのホスト変数は VALUE にリテラルを持つのでリテラルのことではありえず、コピーブックの外では VALUE 句の中の定数名（レベル 78）とレベル 78 の定義そのものの両方を拒否します（[evidence.md](../../evidence/sql.md#mf-cobsql)、テスト `cobsql_constant_in_value_refused`）。
- 最後の COBSQLTYPE の値が誤っているとき、CSQL-I-003 のメッセージ (xqe1742952536056) を lint ルール `SQL007`（`lint.sql.cobsql-type`、[lint.md](../../using/lint.md)）として出します。COBSQLTYPE のページ (pbg1742952534367) に載っていないので、ORA と ORA8 にも出ます。テスト `cobsql_wrong_type_remark`。

<a id="cobsql-comp-items"></a>
COBSQL での 2 進項目：COMP-5 への変換を実装できるほど正確に書いたページはありませんが、どのページも対象を USAGE が COMP、COMP-4、BINARY の項目に限っています。そのため拒否するのはそうした項目を持つプログラムだけで、ほかのプログラムは通常の Pro\*COBOL として実行します。変換された項目はマシンのバイト順で格納されるので、REDEFINES、集団転記、レコードではプログラムに見えるバイトが変わります。調査の記録は [evidence.md](../../evidence/sql.md#cobsql-comp-items) にあります。

- 何を変換するかはページによって異なります：
  - Working-Storage の COMP と COMP-4 の項目すべて（MAKESYN、fcx1742952535182、Visual COBOL と Enterprise Developer 3.0 から 12.0）；
  - 「all variables (not just host variables) defined as COMP or COMP-4」。ただし同じページは既定値を NOMAKESYN としています（Server Express 4.0 SP2、`dbcsql.htm`）；
  - DECLARE_SECTION=NO のとき COMP、BINARY、COMP-4 の項目すべて（wsr1742952511382）。`comp5=yes` のときは BINARY の項目も（znh1742952511316）；
  - COMP-5=yes のとき「All COMP data items (if they are potential host variables)」（Pro\*COBOL Getting Started for Windows 10.2、A96113-04、2-2）。
- バイトが変わる理由：「MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)」。そのためコンパイラ指令 `MAKESYN "COMP-5" = "COMP"` が要り、COBSQL ではそれが「自動的に指定される」とされています（Pro\*COBOL Developer's Guide 26ai、G44201-03、F.1 と F.1.2）。
- 変換しないとき（NOMAKESYN または KEEPCOMP）、x86 では COMP のホスト変数が「are incompatible with the native byte order expected by Oracle」です（wsr1742952511382；vue1742952535100）。そうしたプログラムも拒否します。
- SQLCA、ORACA、SQLDA のコピーファイルには COMP の項目があります（Server Express 4.0 SP2、`dbcsql.htm`）。フィールドを値として読めば値は同じですが、そのバイトを使うプログラムは拒否しなければなりません。
- COMP-5 やほかの用途を変換するページはありません。END-C と ENDP の間や Pro\*COBOL の `pcbcfg.cfg` にある COMP5 は、COBSQL を使うかどうかにかかわらず、YES なら受け付け、NO なら拒否します（[COMP5](../../using/input/procobol-options.md#procobol-comp5)）。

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
| `USAGE BIT` | – | ◐ ²³ | ✔ | ✔ | ✔ |

²⁰ `$SET P64` または `--directives P64` で：`POINTER`、`PROCEDURE-POINTER`、`PROGRAM-POINTER` は 8 バイト（HRCDRHCDIR92、8.0 から 11.0 の HRLHLHCLANU945）、`OBJECT REFERENCE` と `INDEX` は 4 バイトのまま（HRLHLHPDF40Q）。`P64` は `RTNCODE-SIZE"8"`、つまり 8 バイトの `RETURN-CODE` を設定します。レベル 20 以降は UNIX でのみなので（HRCDRHCDIR5S）、規則に `platform = "unix"` があればプログラムは実行され、Windows または `platform` がなければレイアウトのみです。レベル 16 から 19 ではどのプラットフォームでも、レベル 15 以下ではレイアウトのみです。64 ビットの UNIX でのデフォルトは `P64` です（[証拠](../../../evidence/micro-focus.md#mf-p64-default)）。`platform = "unix"` でも同じです。`platform` がなければ、大きさが現れるプログラムを実行前に拒否します。ポインターを含む集団項目の転記・表示・受け渡し、引数としての `RETURN-CODE` がそうです。IBM MQ の `MQOPEN`、`MQPUT`、`MQPUT1` に渡す MQOD と MQPMO にはプラットフォームは不要です。`platform` を設定するか、4 バイトなら `NOP64` を設定してください（[ガイド](../../using/directives.md#ポインターと-return-code-の大きさ)）。テスト：`crates/cobaltite-interp/tests/micro_focus_p64.rs`、`crates/cobaltite-semantics/tests/model.rs` の `micro_focus_64_bits` と `crates/cobaltite-rules/src/options.rs` の `micro_focus_run_time_directives`。

²¹ 既定（`NOIBMCOMP`）ではこの句は注記にすぎません（HRLHLHPDF40N）。`IBMCOMP` では `COMP` と `COMP-5` がその大きさに整列されます。ページが埋め草を示さないもの（`IBMCOMP` でのポインタ、`INDEX`、`COMP-1`、`COMP-2`、`MFSYNC` で 1、2、4、8 バイト以外の項目）は不確かで、オフセットを持ちません。`ACUSYNC` では 2 進項目がそのバイト数により 2、4、8 の境界に整列され、集団項目はその中の最大の境界に置かれ、その倍数まで埋められます（GUID-363C40C7、BKRFRFDATAS046）。ページが述べていないものは `UDI081` として拒否します。`MFSYNC` は 2、4、8 バイトの `COMP`、`COMP-X`、`COMP-5` を、その値まで、大きさに整列します（HRCDRHCDIR83）。詳細：[compatibility-notes.md](../compatibility-notes/README.md#note-21)。

²² そのような項目は不確かなものとして報告され、オフセットを持ちません。

²³ 一部対応：Micro Focus の `USAGE BIT` は、一部の表と `ALIGNED` を除き、レベル 14 からレイアウトがあり、`run` は一部を実行します。`java` と `compile` はまだ実行しません。

- 同じレベルのビット項目とビット グループ（`GROUP-USAGE BIT`）はビット単位で続き、ほかの項目はすべてバイトから始まります（HHPFCHPERF1K、HRLHLHPDF40V）。`SYNCHRONIZED` があっても変わりません。
- `1` の PICTURE とビット グループは最大 64 桁です（HRLHLHPDF40G、HRLHLHPDF40V）。
- 表：各出現がバイト単位で、バイトから始まるものは位置を持ちます。それ以外の表の出現がどこから始まるかを述べたページはないので、既定では拒否し、その表、後に続く項目、それを含む集団は位置を持ちません（[UDT052](../../unspecified-behaviour.md#登録済みの点)）。
- `ALIGNED`：この句を説明する Micro Focus のページはありません。句がなくてもバイトから始まるバイト単位になる場合を除き、ビット グループの中でも既定で拒否します（[UDT054](../../unspecified-behaviour.md#登録済みの点)）。
- レベル 14 より前のマニュアルにはどちらの句もありません。厳密モードは警告し、長さは不明です。
- `run` は、ビット項目とビット グループを次の箇所で実行します：
  - `VALUE` とレベル 88：`B"1110"` のようなブール定数、ブール定数を伴う `ALL`、`ZERO`（HRLHLHPDF40G、HRLHLHPDF40R）。条件名を `TRUE` にする `SET`。
  - `MOVE`（`CORRESPONDING` を含む）：ブール項目と英数字項目の間、および英数字編集項目へ（HRLHLHPDFA02）。最初の桁から入れ（HHPTCHPTIP05）、0 で埋めるので（HRLHLHPDFA02）、右に補うことになります。英数字項目に `0` と `1` 以外の文字があると、プログラムを停止します。
  - 比較条件は、等しいと等しくないだけです（HHPTCHPTIP05）。相手は、ほかのビット項目、ブール定数、`ZERO`、ブール定数を伴う `ALL` です（HRLHLHPDF60A）。
  - `INITIALIZE`（`REPLACING BOOLEAN` を含む、HRLHLHPDF90B）。
  - `DISPLAY`：1 桁ごとに文字 `0` または `1`（HRLHLHPDF80D）。
  - `COMPUTE`、比較、条件での、`B-AND`、`B-OR`、`B-XOR`、`B-EXOR`、`B-NOT` を持つブール式（HRLHLHPDF809、HRLHLPDF603S002、HRLHLPDF603U007）。
  - 条件としての 1 桁の項目や式（`1` が真、HHPTCHPTIP05）と、主体と対象がブール値の `EVALUATE`（`THRU` なし、HRLHLHPDF903）。
  - これらの箇所での `BOOLEAN-OF-INTEGER`（HRLHLHPDF910）と、`INTEGER-OF-BOOLEAN`（HRLHLHPDF911）。
- 述べたページがないので、プログラムの実行前に拒否するもの：比較（[UDT055](../../unspecified-behaviour.md#登録済みの点)）とブール式（[UDT070](../../unspecified-behaviour.md#登録済みの点)）での長さの異なる作用対象、0 の `BOOLEAN-OF-INTEGER`（[UDT071](../../unspecified-behaviour.md#登録済みの点)。項目は値が 0 のときに拒否します）、ビット項目と英数字の集団との組み合わせ（[UDT056](../../unspecified-behaviour.md#登録済みの点)）、`INIT-BY-TYPE`（[UDT057](../../unspecified-behaviour.md#登録済みの点)）。
- ブール項目の既知の問題（GUID-653C3E8B）が認めないので拒否するもの：部分参照、`JUSTIFIED`、`CHARSET"EBCDIC"`。
- `b""` リテラルは `BINLIT` によってだけブール値になり、`PICTURE 1` の項目がそれを設定します（GUID-9B910ADC、[オプション](options.md)）。既定では数で、`b"101"` は 5 です。◐ 桁数が結果に関わる場所は `UDI083` として拒否するためです。
- 一つの `MOVE` でビット項目を集団とほかの項目の両方に転記することは拒否します。変換するのは、ほかの項目への転記だけだからです（HRLHLHPDFA02）。
- まだ実行せず、プログラムの実行前に拒否するもの：その他の関数、`CALL` とその他の文、`USAGE DISPLAY` の `PIC 1`、各出現がバイトから始まらない表。
- `java` と `compile` は、このような項目のあるプログラムを拒否します："… has USAGE BIT (HRLHLHPDF40Q)"。このような項目のないブール式と二つの関数は、そこでも実行します。
- テスト：`crates/cobaltite-semantics/tests/model.rs` の `micro_focus_bit_items_hhpfchperf1k_hrlhlhpdf40v` と `crates/cobaltite-interp/tests/micro_focus_bits.rs`。根拠：[micro-focus.md](../../evidence/micro-focus.md#mf-bit-items)。

### 方言に依存しないもの

- 名前、制御の流れ、データの使用は、すべての方言について求められます。
- プロジェクトとデスクトップアプリケーションでは、レコードレイアウトについてはそれを持つ方言を、厳格モードについてはすべての方言とバージョンを選べます。

プログラムが実行されるのは IBM、Micro Focus、Hitachi COBOL2002、GnuCOBOL、COBOL 85 規格の規則によるものだけです。[後述](execution.md#プログラムの実行)を参照してください。Micro Focus については 63 の規則のうち 60 がわかっています。それ以外に依存するプログラムは拒否（エラーに）され、規則ファイルで[それらを追加](../../execution/semantic-rules.md#実行時の規則)できます。Hitachi COBOL2002 には[実行時の規則](../../execution/semantic-rules.md#hitachi-cobol2002)の規則があり、値のない規則には名前とともに拒否します。ファイルを持つプログラムは、ファイルの規則に値があるまで拒否されます。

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

`CALL 'SUB' USING NULL` は、GnuCOBOL が受け付けるところでは null アドレスを渡し、それ以外では拒否されます。マニュアルがそこに `NULL` を認めていないか、何が渡されるかを書いていないからです。Pro\*COBOL は `SQLROWIDGET` のデフォルトの実行時コンテキストにこれを渡し、認めないコンパイラ向けには `S9(9) COMP VALUE 0` の項目を `BY VALUE` で渡す書き方を示しています（G 10.2、4-27、[input.md](../../using/input/sql.md#sqlrowidget)）。テスト：crates/cobaltite-interp/tests/pointers.rs の `null_as_an_argument_of_call`（日立以外のすべての行。日立は `constants_of_hitachi_call_25_4_5`）、`sqlrowidget_in_the_default_context_of_pro_cobol`。規則は `calls.null-arguments` です。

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

日立 COBOL2002 は定数を `BY CONTENT` と `BY VALUE` で取り、`BY REFERENCE` では取りません。Cobaltite はそれらをマニュアルどおりに検査し、下の表のとおりに渡します。日立のプログラムは、値のある規則で実行します。ファイルを持つプログラムは、ファイルの規則に値があるまで拒否されます。`NULL BY VALUE` は日立に `run.by-value` の規則がないため、まだ実行しません。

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
- 標準仕様編の CALL 文（10.8.4）は今も入手できませんが、どの定数があるかは 25.4.5 にあるので、定数については不要になりました。検索記録：[evidence.md](../../evidence/README.md#hitachi-call-constants)。

### Micro Focus の null 終端定数

`Z"…"` は文字の後に null バイト `X"00"` が付く英数字定数で、`LENGTH OF` はそれを数えます："a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the lietral) by expressing it as: Z"string""（Server Express 5.1、Net Express 5.0 WS3 と 6.0 の lhclan。HRLHLHCLANU014F001）。それより古い Language Reference にはこの文がありませんが、Server Express 2.0 と 4.0 SP2 のマニュアルはこの定数を使っています（prenvi では C の `strlen` が `z"Hello world"` を null を含めずに数えます。opfwcm も）。そのためレベル 11 から受け付けます。レベル 10 の Object COBOL 4.1 にはなく、11 未満では厳密モードが報告します（パーサーとインタープリターのテスト `null_terminated_literals`、および `oo-components-mf` をコンパイルしたものと Java で）。ほかの方言では拒否します。

`PROGRAM-ID. z"SUB".` と `ENTRY z"E1"` の名前は SUB と E1 で、`CALL z"SUB"` は SUB を呼びます。null は名前に含まれません。制御定数と 16 進定数（`c"SUB"` や `x"535542"`）も同じようにプログラムの名前になります（HRLHLHPDFX02、HRLHLHPDF902）。名前に制御文字があるもの（`c"SUB\n"` など）と、名前の文字がない定数（`x"00"` など）は拒否します。

### 文字のない Micro Focus の定数

文字のない英数字定数（`""` と制御定数 `c""`）は、この定数を書けるどの場所でも空白 1 文字です："Nonnumeric literal has length of zero. One SPACE assumed"（メッセージ 1010、Server Express 4.0 SP2 の `emsynt`。Visual COBOL 12.0 の COBCH1010、qbf1742953214218 と COBCH1178、son1742953227627）。`check` と `lint` は警告します（`DAT013`）。`G""` と `N""` はまだ受け付けません。ほかの方言は `""` を拒否します。

### Micro Focus の制御定数

`C"…"` または `c'…'` は、逆斜線とその次の文字が 1 文字になる英数字定数で、Visual COBOL と Enterprise Developer 12.0 からあります（8kfo6_Dgq24rHRNIhKKfRg）。12.0 より前では厳密モードが報告します。英数字定数を書ける所ならどこでも、`run`、コンパイルしたプログラム、Java が受け付けます。

| 書き方 | バイト | 書き方 | バイト |
| --- | --- | --- | --- |
| `\'` | `X"27"` | `\b` | `X"08"` |
| `\"` | `X"22"` | `\f` | `X"0C"` |
| `\\` | `X"5C"` | `\n` | `X"0A"` |
| `\0` | `X"00"` | `\r` | `X"0D"` |
| `\a` | `X"07"` | `\t` | `X"09"` |
| | | `\v` | `X"0B"` |

- `LENGTH OF c"\n"` は 1 です。
- 拒否：逆斜線の後のほかの文字（大文字と小文字を区別するので `\N` も）、`CHARSET"EBCDIC"` でのエスケープシーケンス（ページのコードは ASCII のものなので。`UDT062`）。
- `C` のない定数では、逆斜線はその文字そのものです。
- テスト：パーサーとインタープリターの `control_literals_8kfo6_dgq24rhrnihkkfrg`、`control_literals_refused_8kfo6_dgq24rhrnihkkfrg`、コンパイルした `literals-mf`。

### 桁数が奇数の文字の 16 進定数

Micro Focus では `X"0"` は `X"00"`、`X"142"` は `X"0142"` です："the number of hexadecimal digits may be odd"（HRLHLHCLANU014F001。Object COBOL 4.1 以降の lrclan）で、前にゼロを 1 個補います（メッセージ 1080、Server Express 4.0 SP2 の emsynt）。`check` と `lint` は [`DAT012`](../../using/lint.md) で知らせます。

- `DIALECT"ACU"` または `ACU` では、ゼロは後ろに補います：`X"414"` は `X"4140"` です（BKRFRFSTRCRF2.1.2.2）。
- ほかの方言ではこの定数を拒否します。
- テスト：`odd_hexadecimal_literals_hrlhlhclanu014f001`、`odd_hexadecimal_literals_with_acu_bkrfrfstrcrf2_1_2_2`。

### Micro Focus の空白を挟んだ `< >` と 8 進定数

- `IF A < > B` は `IF A <> B` です。`FS_STATUS` の例がこう書いています（Object COBOL 4.1.20 の fhfsha。テスト `not_equal_with_a_space_fhfsha`）。ほかの方言では誤りです。
- `o"52"` は拒否します（`UDT064`）。マネージ COBOL のページにしかないためです（[調査記録](../../../evidence/micro-focus.md#mf-octal-literals)）。`h"2a"` が同じ数です。

### Micro Focus の 16 進数値定数

`H"nn"` は数で、その 16 進数字の 2 進値です："hexadecimal binary values can be attributed to numeric literals by expressing literals as: H"nn" ... nn can be repeated up to 8 times, but the number of hexadecimal digits must be even"（Visual COBOL と Enterprise Developer 3.0 から 11.0 の HRLHLHCLANU014F002。Object COBOL 4.1 から Net Express 6.0 の lrclan）。そのため `COMP-5` 項目の `VALUE H"8AE9"` は 35561 です。2 から 16 桁で偶数個のものを受け付け、それ以外はページを示して拒否します。レベル 10 より前のマニュアルにはありません（MPE/iX 5.0 の COBOL for UNIX、DG/UX の cobol-4.0.5、Level II COBOL）。そのため 10 未満では厳密モードが報告します。`DISPLAY` が何を表示するかはページに書かれていないので、拒否します。`ACU` では `H"…"` は `X"…"` と同じく文字定数で（BKRFRFSTRCRF2.1.2.2）、そのままです（パーサーとインタープリターのテスト `hexadecimal_numeric_literals`、および `acu_extensions`）。

`COMP-5` と `COMP-X` の `VALUE` は PICTURE の 9 の数を超えて、バイトが保持できる値まで書けます：`PIC 9(4) COMP-5 VALUE H"8AE9"` は 35561 として動きます。

- "The value that can be stored is limited to the largest binary number for which the allocated storage has space" で、TRUNC は効きません（HRLHLHCLANU943）。VALUE は "the range of values indicated by the PICTURE clause or the USAGE clause" の中です（HRLHLHPDF40R）。
- 拒否：バイトに収まらない値（`PIC S9(4) COMP-5 VALUE H"8AE9"`）、S のない負の値、ゼロでない小数桁が落ちる値。
- `COMP`、`BINARY`、`COMP-3`、`DISPLAY` は PICTURE の制限のままです。
- 詳細とテスト：[semantic-rules.md](../../execution/semantic-rules.md)（`comp-5 = "wraps"`）。調査記録は [evidence.md](../../evidence/micro-focus.md#mf-comp5-value-storage)。

#### Micro Focus の 19 から 38 桁の 2 進項目

19 から 38 桁の `COMP`、`BINARY`、`COMP-5`、`COMP-X` と、`COMP-5` と `COMP-X` の `X(9)` から `X(16)` は、8 から 16 バイトです（HRLHLHCLANU935、HRLHLHCLANU943）。レイアウト、`run`、コンパイルしたプログラム、Java が対応しています。

| バージョン | 対応 | ページ |
| --- | --- | --- |
| Object COBOL 4.1 以前 | ✘ 拒否：18 桁まで | それ以上の記述なし |
| Net Express 3.0 から 5.1、Server Express 2.0 から 5.1、2.1 から 2.2 Update 1 | ✔ ソースの外で `INTLEVEL"4"` 以上を指定したとき、または `P64` を指定したとき。なければ拒否 | HRLHLHCLANU943、HRCDRHCDIR3T |
| 2.2 Update 2、2.3 とその更新 | ✔ 指令は不要 | HRCDRHCDIR3T、HRLHLHPDF40G |
| 3.0 | ✔ 指令は不要。INTLEVEL は利用者向けではなく値の記述もありません。ただし HRLHLHCLANU943 にはまだ `INTLEVEL(4)` があります | HRCDRHCDIR3T、HRLHLHPDF40G |
| 4.0 以降 | ✔ 指令は不要 | HRLHLHCLANU943、HRLHLHPDF40Q |

Net Express、Server Express と 3.0 から 7.0 では、ほかの項目と同じく、`layout` と `run` は先に `--rules` を求めます（[dialect-versions.md](../dialect-versions.md)）。

- バイト数：符号付きは 19-21 桁が 9、22-23 桁が 10、24-26 桁が 11、27-28 桁が 12、29-31 桁が 13、32-33 桁が 14、34-35 桁が 15、36-38 桁が 16。符号なしは 19 桁が 8、20-21 桁が 9、22-24 桁が 10、25-26 桁が 11、27-28 桁が 12、29-31 桁が 13、32-33 桁が 14、34-36 桁が 15、37-38 桁が 16。`IBMCOMP` では `COMP` と `COMP-5` は 16 バイトですが、符号なしの 19 桁は 8 バイトです。
- `COMP` と `COMP-X` は最上位バイトが先で、`COMP-5` はマシンのバイト順です。`COMP` は PICTURE で切られます。`COMP-5` と `COMP-X` はバイトに収まる値を保持し、9 の数は `ON SIZE ERROR` を決めます。
- 値の桁が 9 の数より多いとき、文字への転記と文字との比較はその文で拒否します（[UAR013](../../unspecified-behaviour.md#登録済みの点)）。どの桁を使うかを述べるページがないためです。
- `DISPLAY` は `COMP-X` を `COMP-5` と同じく PICTURE より 1 桁多く表示します。符号付きのものは、ページが許していないので拒否します（HRLHLHCLANU943）。
- 拒否するもの：符号なし 16 バイトの 2 ** 127 以上の値の読み取り、`IBMCOMP` での 8 バイトを超える `SYNCHRONIZED`（UDT051）、`BY VALUE`、Pro*COBOL（10.2、4-5）と OpenESQL（BKDBDBDTYPS008）、およびどちらのオプションもない場合のすべての `EXEC SQL`（Db2：SC27-8845-02、328 ページ）のホスト変数、`EXEC CICS` コマンドの数値で 8 バイトを超える値（リテラルだけでできていれば実行前）。
- テスト：`micro_focus_binary_sizes`、`micro_focus_long_binaries_by_level_hrlhlhclanu943`、`micro_focus_long_binaries_hrlhlhclanu935_hrlhlhclanu943`（レイアウト）、`binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943`（実行と Java）、`binary-38-digits-mf`（コンパイル）、`binary_items_of_more_than_8_bytes_refused_by_open_esql_bkdbdbdtyps008`（OpenESQL）、`numbers_in_items_of_more_than_8_bytes_hrlhlhclanu943`、`literals_of_more_than_8_bytes_are_refused_before_the_run_hrlhlhclanu943`（CICS）、`binary_items_of_more_than_8_bytes_refused_without_a_precompiler_sc27_8845_p328`（プリコンパイラなし、HiRDB）。

#### Micro Focus の符号を持つゼロ、使わない半バイト、MOVE での 2 進の型

| 内容 | 対応 | ページ |
| --- | --- | --- |
| `MOVE` や算術文が負の数を切ってゼロにしたときの符号 | ✔ すべての版で残す | HRLHLHDPF60RS005、`orj1742953047960`（12.0） |
| そのゼロの、符号付きの数への `MOVE` | ✔ 符号も移る | HRLHLHPDFA02 |
| そのゼロの、符号を表示する編集項目への `MOVE`、またはその項目からの `MOVE` | ◐ その文で拒否、または符号のないゼロ：[UAR022](../../unspecified-behaviour.md#登録済みの点) | 記述なし |
| 使わない半バイトがゼロでない `COMP-3` または `COMP-6`（[ほかのコンパイラ](execution.md#パック数字の使わない半バイト)） | ◐ その文で拒否、またはその半バイトを除く：[UAR020](../../unspecified-behaviour.md#登録済みの点) | HRLHLHCLANU942、HRLHLHDPF60RU033 |
| 文字としての `PIC X(8)` の `COMP-X` と `COMP-5`、3.0 まで | ✔ 18 桁 | HRLHLHPDF40Q |
| 同じく 4.0 以降 | ◐ 実行の前に拒否、または 18 桁：[UAR021](../../unspecified-behaviour.md#登録済みの点) | HRLHLHPDF40Q は 18 と 19 を挙げる |
| `BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` の文字や集団項目への転記 | ✔ ページのとおり拒否 | HRLHLHPDFA02、`ipv1742952255825`（12.0） |

テスト：`arithmetic_cases`（NUM-103、NUM-370 ～ NUM-383）、`binary_types_are_only_moved_to_numbers_hrlhlhpdfa02`、`eight_bytes_by_version_hrlhlhpdf40q`。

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

### Micro Focus の文のない ELSE と WHEN OTHER、および THAN の代わりの THEN

Micro Focus の文のない `ELSE` または `WHEN OTHER` は、`END-IF`、`END-EVALUATE` またはピリオドの前で `CONTINUE` とみなします。構文図ではそこに必ず文がありますが（HRLHLHPDF90A）、コンパイラーは `CONTINUE` とみなします。

- メッセージ COBCH1113「無条件文がない - CONTINUE とみなす」（Enterprise Developer 2.3 と 11.0 の HRERRHSERRN6）。
- テスト：インタープリターと Java の `empty_else_and_when_other_and_then_for_than_hrerrhserrn6_hrlhlhpdf60a`。

`THAN` の代わりの `THEN`（`GREATER THEN`、`LESS THEN`）は `THAN` です。

- 「THAN の代わりに THEN も使用できる」（Enterprise Developer 2.3 Update 2 と 11.0 の HRLHLHPDF60A）。
- コンパイラーはメッセージ COBCH0676「THEN を THAN の代わりに使用している」でそれを示します（2.3 と 11.0 の HRERRHSERRHC）。`FLAG` はそれを報告します。[options.md](options.md) を参照。

### Micro Focus の PERFORM、略記した条件、SET TO TRUE

三つの規則がほかのコンパイラと異なります。

- どの `PERFORM` も、制御がその範囲の終わりに最も内側のものとして達するまで有効です（HRLHLHPDFB01）。
  - 手続きは、直接にも、ほかの手続きを通しても、自分自身を実行できます。`TIMES` の回数は `PERFORM` ごとに別です。
  - `GO TO` で範囲の外へ出ても、その `PERFORM` は有効なままで、もう一度実行しても同じです。後で制御がその終わりに来ると、最初のものの後に戻ります。それまでは、外側の `PERFORM` の終わりは認識されません。
  - 有効なものが 10,000,000 個になると、エラー 154 の文言で実行が終わります。機械語についての数はマニュアルにありません。Java では数はスタックの大きさ（512 MB）によります。スタックがいっぱいになると、同じエラーの文言で実行が終わります。
- 略記した条件の `NOT` は、`GREATER`、`>`、`LESS`、`<`、`EQUAL`、`=` の前でだけ演算子の一部です。`>=` や `<>` などの前では、その比較だけを否定し、次の作用対象は `NOT` のない演算子を引き継ぎます（HRLHLHPDF60Q）。`A = 9 OR NOT >= 5 OR 3` は `A = 9 OR NOT (A >= 5) OR A >= 3` です。IBM も同じです。RM/COBOL と GnuCOBOL では、どの演算子でもその一部です。
- レベル 88 の `VALUE 1 -1` は、どの方言でも 2 つの定数です。演算子は前後を空白で区切ります（HRLHLPDF603S001）。`VALUE 1 - 1` は式で、レベル 88 には書けません（HRLHLHPDF40R）。`run`、`compile`、`java` は拒否します。
- Micro Focus の `78 K VALUE 10 -1` も同じ理由で拒否します。`10 - 1` は 9 です。GnuCOBOL は符号を演算子とみなすので、どちらも 9 です。直し方：[利用ガイド](../../using/value.md)。
- データ項目の `VALUE 1 1` は、どの方言でも拒否します。その書き方の定数は 1 つです（HRLHLHPDF40R、SC27-8713-03 の 245 ページ、X3.23-1985 の VI-48、RM/COBOL Language Reference 12 の PDF 162 ページ）。未対応：GnuCOBOL が受け付ける、表の `VALUES ARE` の並びと、BS2000 COBOL の形。
- 後に空白のあるコンマは、どの方言でも `PICTURE` を終わらせます。`PIC 99, VALUE 5` は数字です（HRLHLHCLANU904、Enterprise COBOL 6.4 Language Reference の 50 ページ、X3.23-1985 の 4.2.1、RM/COBOL Language Reference 12 の 6 と 27 ページ）。GnuCOBOL は 2 つまで取り除きます（cobc 3.2 での実測）。変わる点：[利用ガイド](../../using/other-results.md#picture-の後のコンマ)。
  - `PIC 99, .` のように記述項の終止符の前に空白があるとき、IBM ではコンマが項目に含まれます（794 ページ）。ISO 2002 以降と Hitachi では既定で拒否します（[UDT076](../../unspecified-behaviour.md#登録済みの点)）。
  - 未対応：`REPLACE` と `COPY … REPLACING` の疑似原文の最後のコンマ。失われます。
- `BLANK WHEN ZERO` を書けるのは、`S` のない数字か、`*` のない数字編集の基本項目で、`USAGE` が `DISPLAY` のもの（IBM では `NATIONAL` も）だけです。Micro Focus は `BWZSTAR` のとき `*` も受け付けます。`*` を除くそれ以外と、`9`、`V`、`P` 以外の記号と `S` のある PICTURE は、データ項目、報告書、画面のどれでも、どの方言でも実行前に拒否します（HRLHLHPDF404、HRLHLHPDF40G、HRLHLHPDF40Q、SC27-8713-03 の 195 と 218 ページ、X3.23-1985 の VI-22 と VI-30、RM/COBOL Language Reference 12 の 117 と 125 ページ、cobc 3.2 での実測）。`ISO:1985` の `S` は [UDT072](../../unspecified-behaviour.md#登録済みの点) です。対処：[利用ガイド](../../using/numbers.md#符号や-usage-のある-blank-when-zero)。
  - Micro Focus の画面節の集団項目には書けます。集団の中の数の項目に効きます（HRLHLHPDF501、[画面](screens.md#micro-focus-の画面)）。
  - まだ拒否しないもの：Micro Focus 以外の方言での、`PIC **9` のように `*` のある項目の句。プログラムは動き、項目はゼロのとき空白になります。
  - 未対応：RM/COBOL のコンパイルオプション S、数を表示し `PICTURE` のない GnuCOBOL の画面項目に書いた句。
- Micro Focus の `CONSTANT`、`REDEFINES`、`VALUE`、`EXTERNAL`、レベル 78 は、ページが禁じるところでは、どの版でも実行前に拒否します。`check` も報告します。直し方：[利用者向けガイド](../../using/data-descriptions.md)。
  - `CONSTANT` は `WORKING-STORAGE` と `LINKAGE SECTION` のレベル 01 の項目のもので、`COMP-1`、`COMP-2`、`PIC 1`、ポインタ、`REDEFINES`、`EXTERNAL-FORM`、指標名、`THREAD-LOCAL` とは一緒に使えず、`VALUE` が必要です（GUID-7F6B6B3B）。文が変更しうる作用対象にはできません（bfc1742953038379）。基本項目の `TYPEDEF` にこの句があれば、その型の項目も同じ定数です（HRLHLHPDF40Q）。
  - `REDEFINES` とその対象の間には、自分の記憶域を持つ記述項を置けません（HRLHLHPDF40K）。
  - 別の項目を再定義する項目と、その中の項目には `VALUE` を書けません。条件名には書けます（HRLHLHPDF40K、HRLHLHPDF40R）。
  - `VALUE` のある集団項目の中の項目には `VALUE` を書けません。条件名には書けます（HRLHLHPDF40R）。同じページが禁じていても拒否しないもの：`DISPLAY` でない項目や、`JUSTIFIED` か `SYNCHRONIZED` の項目を含む集団項目の `VALUE`。そのページのとおり、値のバイトが集団項目を埋めます。
  - `EXTERNAL` のレコードと、`EXTERNAL` のファイルのレコードには `VALUE` を書けません。条件名には書けます（HRLHLHPDF409、HRLHLHPDF40D）。
  - `EXTERNAL` は、ファイルと、`WORKING-STORAGE SECTION` のレベル 01 にあって名前を持ち、`REDEFINES` も `THREAD-LOCAL` もない項目のためのものです（HRLHLHPDF402、HRLHLHPDF409、HRLHLHPDF306、HRLHLHPDF304）。まだ拒否しないもの：`EXTERNAL` か `GLOBAL` のファイルの、名前のないレコードと、クラスのインスタンスデータの `EXTERNAL`。
  - レベル 78 の `LENGTH OF` と `SIZE OF` は、後の項目によって完結した集団項目と、前に記述した項目を取ります（HRLHLHPDF40R）。定数は使う前に記述します（HRLHLHCLANU014F005）。
  - どのページでも決まらないので既定で拒否：[UDT073、UDT074、UDT075、UDT077](../../unspecified-behaviour.md#登録済みの点)。
  - まだ拒否しない：`REENTRANT"2"` での `CONSTANT`。集団項目の `INITIALIZE` は、型に `CONSTANT` がある項目を変えません（HRLHLHPDF90B）。レベル 21 以降、`01 CONSTANT` は名前のない項目です。この語が予約語だからです（fac1742952204520）。その項目を名前で使う文は拒否し、`REMOVE"CONSTANT"` を書くと名前になります。
  - どのページでも決まらないか場所がわからないので、メッセージなしに変わる：ポインタを通して、または `BY REFERENCE` で受け取ったプログラムやメソッドが変える定数。型に `CONSTANT` がある項目で、`READ` が満たすレコードにあるもの、またはファイルの別のレコード、一部 `V(1:n)`、表の中の再定義、集団項目のアドレスを通して変えるもの。
- `SET` 条件名 `TO TRUE` は定数を、`TO FALSE` は `FALSE` 句の定数を、`VALUE` の規則で置きます（HRLHLHPDFC03、HRLHLHPDF40R）。`JUSTIFIED` の項目では左から置き、編集項目では編集しません。数字定数は例外です。IBM と RM/COBOL も同じです。GnuCOBOL は転記します。
  - `VALUE ZERO` という語は、編集項目をゼロで埋めます。`SET` でも同じです。`PIC ZZ9` では `000` で、0 なら `  0` です。これは HRLHLHPDF40R と HRLHLHPDFA02 についての私たちの読み方です（[証拠](../../../evidence/micro-focus.md#mf-value-zero-edited)）。
  - `FALSE` 句のない `TO FALSE` は拒否します（HRLHLHPDFC03）。
  - 既定で拒否するもの：`BLANK WHEN ZERO` のある項目への数字定数 0（[UDT061](../../unspecified-behaviour.md#登録済みの点)）。
- `NUMERIC` は 2 進項目、パック項目、`DISPLAY` の項目を調べますが、英字項目には使えません。`CLASS` 句の名前は数字項目には使えません（HRLHLHPDF60H）。
  - 2 進項目は、`PICTURE` が表せる値なら数字です。それ以外の値では実行が止まります（[UDT068](../../unspecified-behaviour.md#登録済みの点)）。
- `WHEN` の後の字類条件は、作用対象なしで書けます：`WHEN NUMERIC`、`WHEN NOT HEX`、`WHEN IS ALPHABETIC`（HRLHLHPDF903）。
- `SET` 条件名 `TO FALSE` は、`VALUE` 句の `FALSE` 句の定数を、`TO TRUE` が最初の定数を置くのと同じように置きます。その句がなければ拒否します（HRLHLHPDFC03）。IBM と RM/COBOL でも同じです（RM の Language Reference Manual 第 2 版、pp. 406、408）。

未対応：

- ページは認めているが、`run`、`compile`、`java` がどれも拒否するもの：1 つの `WHEN` の中で、作用対象のない字類をほかの条件と組み合わせたもの。`WHEN NUMERIC OR = SPACES` など（HRLHLHPDF903）。関数の字類条件、`IF FUNCTION TRIM(X) NUMERIC` など（HRLHLHPDF60H）。`IF` と `WHEN` の後の字類 `DBCS`、`KANJI`、`JAPANESE`（HRLHLHDBCS0ZU903）。
- `java` だけが拒否するもの：`DECLARATIVES`、`ENTRY`、パラメーター付きの節があるプログラムでの `"MF"` 以外の `PERFORM-TYPE` と、それを使うときに、自分を実行した `PERFORM` より後に戻る `PERFORM`（HRCDRHCDIR53）。

### Micro Focus のデータ記述

次の書き方は `check`、`run`、コンパイルしたプログラム、Java が受け付けます。

| 書き方 | 版 | ページ |
| --- | --- | --- |
| レベル 78 での、修飾した名前または表の要素（`T(2)`）の `LENGTH OF`、`SIZE OF`、`START OF` | そのオペランドがある版 | HRLHLHPDF40R |
| レベル 78 での浮動小数点定数の `LENGTH OF` | レベル 20 以降 | HRLHLHPDF40R |
| `PICTURE` を省き、`VALUE` に文字列を書く | レベル 12 以降 | HRLHLHPDF402 |
| `COMP` または `COMP-3` の集団の中の英数字項目と編集項目 | すべて | HRLHLHPDF40Q |
| `FLOAT-SHORT` と `FLOAT-LONG`（`COMP-1` と `COMP-2` と同じ） | その語がある版 | HRLHLHPDF40Q |
| 浮動小数点定数を持つ、`COMP-1` または `COMP-2` 項目のレベル 88。その判定はこの種の項目との比較なので、既定では拒否します（`UAR001`） | すべて | HRLHLHPDF40R |
| 別のレベル 66 の `RENAMES` | Server Express は 2.2 以降（マニュアルでは 2.0.11 SP1 から可能で、2.0 は禁止）、すべての版でレベル 12 以降 | HRLHLHPDF40L |
| 表の要素に `FROM` と `TO` で与える `VALUE` | レベル 12 以降 | HRLHLHPDF40R |
| プログラムの `THREAD-LOCAL-STORAGE SECTION`。`WORKING-STORAGE` と同じ。メソッドのものはまだで、実行前に拒否 | この節がある版 | HRLHLHPDF304 |

外部浮動小数点項目（`PIC +9.9(3)E+99`、1 から 16 桁、小数点は実在または仮定）は、Micro Focus では `check`、`run`、コンパイルしたプログラム、Java が扱えます：大きさ（HRLHLHPDF40G）、外部形式の文字列定数を `VALUE` に書くこと（HRLHLHPDF40R）、数値、数値編集項目、`COMP-1`、`COMP-2`、ほかの外部浮動小数点項目との正確な `MOVE`（HRLHLHPDFA02、HRLHLHCLANU036）、集団の移動は文字として、`DISPLAY` は保存されたバイト、参照修飾は英数字項目として（HRLHLHCLANU045F005）、`CALL` の `BY REFERENCE` と `BY CONTENT`。`JUSTIFIED` は拒否します（HRLHLHPDF40B、HRLHLHPDF40G）。Micro Focus では、`DECIMAL-POINT IS COMMA` のあるプログラムで実際の小数点を持つ外部浮動小数点項目は実行前に拒否し、仮定小数点（`V`）は実行できます。算術以外で数値を取る文（`PERFORM n TIMES`、`GO TO ... DEPENDING ON`、`SET ... UP BY`、`ADVANCING`、ポインタの `UP BY`、`ALLOCATE` のサイズ、`LINAGE`）は、その PICTURE に対応していない旨の拒否になります。まだ対応していないもの：ゼロ、切り捨てまたは丸めになる最後の桁、`COMP-1` と `COMP-2` が異なる桁を与える等価な内部値、±99 を超える指数、PICTURE の形式に合わないバイト（`MOVE` の実行時に拒否）；正確な外部形式の文字列ではない `VALUE`；外部浮動小数点と英数字または英数字編集データの間の基本 `MOVE`（HRLHLHPDFA02）；算術、比較、`EVALUATE`、レベル 88 の判定、クラス条件（HRLHLHPDF60H）、`INSPECT`、`SORT` や `MERGE` のキー、`INITIALIZE`、`ACCEPT`、`STRING`、`UNSTRING`、`SEARCH`、`CALL BY VALUE`、組み込み関数、JSON と XML、`EXEC SQL` のホスト変数、画面と帳票の項目。IBM と GnuCOBOL はその PICTURE の拒否のままです。

プログラムの `PIC X` 仮引数の `ANY LENGTH` は、`run` とコンパイル済みプログラムが対応し、Java は対応しません：内部プログラムは 2.1 から 4.0、最外部プログラムは 5.0 から（HRLHLHPDF403；Net Express 4.0 の lrpdf4；[説明](../../using/any-length.md)）。

### Micro Focus のプログラムの構造

次の書き方は、`check`、`run`、コンパイルしたプログラム、Java のどれでも使えます：

- ファイルの最初のプログラムに見出し部または `PROGRAM-ID` がないもの：名前はファイル名です（HRLHLHPDFX01）。`CASE` では大文字と小文字もファイル名のとおりです（HRCDRHCDIR1R）。2 番目以降のプログラムでは拒否します。
- 手続き部のないプログラム。何もしません（HRLHLHPDF601）。文だけで手続き部の見出しがないプログラムはまだ実行できず、拒否します。プログラムやクラスの見出しより前にある部は、名前のないそのようなプログラムになるので、実行を始めるソースでは拒否し、ほかのソースでは警告し、`PROGRAM-ID` を取り込むときは同じく拒否します（HRLHLHPDF101、[何も実行しないソース](../../using/source-units.md)）。
- 固定形式と可変形式で、プログラム名の後ろの同じ行、または次の行の B 領域にある見出し（HRLHLHCPRO01U984 から U986）。すべての方言で同じです。`PROGID-COMMENT` があれば注記です（HRCDRHCDIR94）。`AUTHOR` などの注記項の中の見出しは知らせます。その後ろの A 領域にあるほかのテキストは拒否します（HRLHLHPDFX01）。ただし `OSVS` と `DOSVS` では拒否しません（[ガイド](../../using/source-units.md#a-header-behind-the-program-name-or-in-a-comment)）。
- 見出し部より前、または `PROGRAM-ID` の直前にあり、テキストがない `COPY`：その後のプログラムは 1 つのプログラムになり、`PROGRAM-ID` を名前とするか、それがないときはファイル名を名前とし、`check` と `lint` はコピーブックを読まなかったことだけを報告します（HHCLCHCALL17）。原型（`IS EXTERNAL`、`IS PROTOTYPE`）や、ほかの部の後にある `PROGRAM-ID` では従来の結果のままです。
- `FUNCTION` を付けない組込み関数。`REPOSITORY` 段落に `INTRINSIC` 付きでその関数があるか、`FUNCTION ALL INTRINSIC` がある場合です（HRLHLHPDF206）。Net Express 3.1 と Server Express 2.0 から使えます。プログラムの自分の名前が、設定した版の関数と同じなら拒否します。
- `CURSOR IS` と `CRT STATUS IS` の修飾した名前（HRLHLHPDF205）。

ユーザー関数には[専用のページ](../../using/functions.md)があります。`CHAIN` と `CHAINING` は Micro Focus の `cobaltite run` とコンパイル済みプログラムで実行できます（CHAIN USING は BY REFERENCE の識別子だけ）。Java、USING の他の形、[ファイルの名前](../../using/calls.md#chain-文)はまだ対応していません。まだ対応していないもの：text-name の `EXEC`。

### Micro Focus のレベル 77 の TYPEDEF

Micro Focus のすべてのバージョンで、レベル 77 の基本項目の `TYPEDEF` はレベル 01 と同じく `check`、`run`、Java が受け付けます。レベル 02 から 49 のものは拒否します（`check.types.typedef-level`）。

- 構文規則はレベル 01 だけです（2.1 から 11.0 の HRLHLHPDF40P、および COBOL 3.2 までの言語リファレンス）。
- 呼び出しプロトタイプの例は C の基本型を「C の基本的なデータ型を COBOL の型定義にマッピングするレベル 77 のデータ項目」として宣言し（HRLHLHEXAM02 と HRLHLHEXAM01 の `sample.cpy`、Server Express 4.0 SP2 の lhexam02、COBOL 3.2 の Additional Topics）、h2cpy もレベル 77 の型定義を出力します（prh2cp）。
- `TYPEDEF` をレベルに結び付ける COBCH メッセージはないため、例に従います（PM の裁定）。検索記録：[証拠](../../evidence/README.md#mf-typedef-level-77)。
- テスト：`cobaltite-semantics` の `micro_focus_typedef_at_level_77_hrlhlhexam02`（`sample.cpy` をそのまま）、インタープリターと Java の `typedef_at_level_77_hrlhlhexam02`。

### コンパイラのライブラリのルーチン

**Cobaltite にないライブラリのルーチンの `CALL` は最初の文の前に示し、実行はそこに達したところで終わります。`ON EXCEPTION` があっても同じです。** 何をするか：[ライブラリのルーチン](../../using/library-routines.md)。

| 方言 | 一覧 | `run`、コンパイル、Java | `check`、`lint`、グラフ |
| --- | --- | --- | --- |
| Micro Focus | Enterprise Developer 11.0、Visual COBOL 11.0、Object COBOL 4.1 のマニュアルと、少数はさらに古いマニュアルにある名前と番号。すべてのバージョンに使う | ◐ 28 個を実行する。[下記](#実行する-micro-focus-のルーチン)を参照。`X"AF"`（HRCLRHCALL6W）は一部の機能を実行する。ほかは示すが実行しない | ✔ |
| GnuCOBOL | 3.2 の `cobc --list-system`。大文字だけ | ◐ 示すが実行しない。与えられたプログラムが同じ名前でも同じ | ✔ |
| IBM | Enterprise COBOL 6.4 の Programming Guide と Migration Guide が挙げるサービス | ◐ 示すが実行しない | ✔ |
| RM/COBOL、ACUCOBOL-GT | マニュアルのサブプログラム ライブラリ | ✘ `CALL` は実行しない | ✔ |

- ほかの名前は足りないプログラムで、`ON EXCEPTION` を実行します。
- 与えられた同じ名前のプログラムがルーチンの代わりになります。GnuCOBOL は除きます。Java は `[[calls]]` を受け付けません。
- 未対応：Fujitsu と Hitachi の一覧。マニュアルからまだ作っていません。

#### 実行する Micro Focus のルーチン

| ルーチン | ページ（Enterprise Developer 7.0） | `run`、コンパイル | Java | `check`、グラフ |
| --- | --- | --- | --- | --- |
| `CBL_TOUPPER`、`CBL_TOLOWER` | HRCLRHCALL53、HRCLRHCALL52、BKPPPPLIBRS092 | ◐ どのページも述べない、2 バイト目が英字である 2 バイト文字（`UCA042`）と、`CHARSET"EBCDIC"`（HRCLRHCALL13）を除く | ◐ リテラルで | ✔ |
| `CBL_AND`、`CBL_OR`、`CBL_XOR`、`CBL_EQ`、`CBL_IMP`、`CBL_NOT` | HRCLRHCALL0E、HRCLRHCALL1E、HRCLRHCALL3I、HRCLRHCALL5H、HRCLRHCALL1T、HRCLRHCALL2Q、HRCLRHCALL3F | ✔ | ◐ リテラルで | ✔ |
| `X"F4"`、`X"F5"` | HRCLRHCALL74、HRCLRHCALL75 | ✔ | ◐ リテラルで | ✔ |
| `CBL_CREATE_FILE`、`CBL_OPEN_FILE`、`CBL_READ_FILE`、`CBL_WRITE_FILE`、`CBL_CLOSE_FILE`、`CBL_FLUSH_FILE` | HRCLRHCALL1O、HRCLRHCALL3G、HRCLRHCALL3K、HRCLRHCALL57、HRCLRHCALL1K、HRCLRHCALL25、HRCLRHCALL7J | ◐ ライブラリ（`.lbr`）の中のファイル、バイトのロック、`CHARSET"EBCDIC"`（HRCLRHCALL04）と、どのページも述べないこと（`UCA051`、`UCA053` から `UCA056`）を除く | ◐ リテラルで | ✔ |
| `CBL_CHECK_FILE_EXIST`、`CBL_COPY_FILE`、`CBL_DELETE_FILE`、`CBL_RENAME_FILE` | HRCLRHCALL1I、HRCLRHCALL1M、HRCLRHCALL1S、HRCLRHCALL3R、HRCLRHCALL7J | ◐ ライブラリ（`.lbr`）の中のファイル、データストアの URL、`CHARSET"EBCDIC"`（HRCLRHCALL0A）と、どのページも述べないこと（`UCA057`、`UCA059`、`UCA060`）を除く | ◐ リテラルで | ✔ |
| `CBL_CREATE_DIR`、`CBL_DELETE_DIR`、`CBL_CHANGE_DIR`、`CBL_READ_DIR`、`CBL_GET_CURRENT_DIR` | HRCLRHCALL1N、HRCLRHCALL1R、HRCLRHCALL1H、fhdire（Server Express 4.0 SP2）、HRCLRHCALL2C | ◐ `CHARSET"EBCDIC"`（HRCLRHCALL0A）と、どのページも述べないこと（`UCA057`、`UCA058`、`UCA060`、`UCA061`）を除く | ◐ リテラルで | ✔ |
| `CBL_SPLIT_FILENAME`、`CBL_JOIN_FILENAME`、`CBL_LOCATE_FILE` | HRCLRHCALL4D、HRCLRHCALL2S、HRCLRHCALL2T | ◐ ライブラリ（`.lbr`）の中のファイル、`CHARSET"EBCDIC"`（HRCLRHCALL0A）と、どのページも述べないこと（`UCA061` から `UCA065`）を除く | ◐ リテラルで | ✔ |
| `CBL_ALLOC_MEM`、`CBL_FREE_MEM` | HRCLRHCALL1B、HRCLRHCALL27 | ◐ どのページも述べないこと（`UCA069` から `UCA077`）を除く | ◐ リテラルで | ✔ |

- 状態は `RETURNING` の項目に入り、なければ `RETURN-CODE` に入ります（HRCLRHCALL18）。バイトストリームファイル、ファイル全体、フォルダーのルーチンではファイル状態（HRCLRHCALL7J）、`CBL_GET_CURRENT_DIR`、名前のルーチン、メモリのルーチン（157 と 181）では独自の番号、ほかでは 0 です。論理ルーチンは `RETURN-CODE` を変えません（HRCLRHCALL0E）。
- Java がさらに拒否するもの：長さや位置が `OCCURS DEPENDING ON` で決まる引数と、`LINKAGE SECTION` の項目の終わりを越える長さ。
- `BY VALUE LENGTH OF item SIZE 4` は、HRCLRHCALL2C の書き方のとおり、どの `CALL` でも受け付けます。

### プログラムが使用する製品

| 製品 | バージョン | そこから来ているもの |
| --- | --- | --- |
| CICS Transaction Server | 5.2。`DOCUMENT`、`WEB`、ブラウズ、EIBFN、EIBRCODE、EIBRSRCE の値は 5.3、メディアタイプと CVDA は 5.4 と 5.5 のページ。機能シップは Intercommunication Guide 5.3（SC34-7415-00）。トランスレータ オプションは Application Programming Guide 5.3（SC34-7401-00） | コマンドと、リモートシステムにシップされるコマンド |
| CICS/MVS | 2.1.2（1991 年）。CICS TS のページが述べていないところ：CICS-Supplied Transactions（SC33-0511-1）、Messages and Codes（SC33-0514-2）、Application Programmer's Reference（SC33-0512-1） | CSPG のチェーンとそのレベル。入力順ファイルのレコードのないアドレス |
| Language Environment | z/OS 1.13 | 記号フィードバックコード |
| Micro Focus Unit Testing Framework | Visual COBOL 11.0。5.0 から 10.0 と Enterprise Developer 5.0 から 11.0 のページも同じです。チュートリアル CBVCEL00_1100_NAUT と CBVCEL00_1100_01_JVUT | ランナー `cobaltite test`（インタープリター、コンパイル済み `--compiled`、Java `--java`）、`mfunit.cpy`、単体テスト ルーチン、レポート、テスト ケースごとのカバレッジ（`--coverage`、[coverage.md](../../execution/coverage.md#単体テスト)）。[mfunit.md](../../execution/mfunit.md) を参照 |
| Hitachi HiRDB | 10 | SQLCA、SQLDA、SQLCSNA |
| Oracle Database（PL/SQL インタープリター用） | 19、21、23、26（`kind = "oracle:V"` と `plsql = "interpreter"`） | PL/SQL インタープリター：19 と 21 の文面は Error Help のページの 19c と 21c のタブおよび Database Error Messages 19・21 から、23 と 26 の文面は Oracle AI Database 26ai Free 23.26.4 で実測。19 では `FOR` の拡張イテレーターと限定式の `OTHERS`（21c）を拒否する（[input.md](../../using/input/interpreters.md#plsql-インタープリター)、[evidence.md](../../evidence/plsql.md#plsql-versions)）。CHAR と VARCHAR2 のバイト数はデータベース文字セットで数えます（3-1、4-23） |
| Micro Focus Dialog System | 2；文字モードについては Net Express 3.0 のもの | 制御ブロック `DS-CNTRL.MF`、および文字モード用の `DS-CNTRL.ANS`。同じ名前の二つは別の項目を持つ。どちらを指すかはプログラム自身の中の名前、たとえば文字モード用の `DS-SYSTEM-ERROR-NO` や `DS-PANEL-NAME` で判断する。どれもなければグラフィカルな画面用のもの。`--dialog-system graphical` または `character`、および `cobaltite.toml` の `dialog-system` で指定できる。 |
| 日立 OpenTP1 | Version 7：プログラム作成リファレンス COBOL言語編 3000-3-D55-A0（2024）とプロトコル TP1/NET/TCP/IP編 3000-3-D70-50（2024） | `cobaltite run` での `[opentp1]` による `CALL` インタフェース：CBLDCRPC の OPEN、CLOSE と、記述が答えるか実行中のサービスプログラムが処理するサービスへの同期応答型、連鎖、非応答型の CALL、記述のサービス要求による CBLDCRSV の MAINLOOP、CBLDCADM の COMPLETE、CBLDCTRN、CBLDCLCK、CBLDCLOG の PRINT、CBLDCJNL の UJPUT、MHP のサービスグループでの TP1/NET/TCP/IP 上の CBLDCMCF のメッセージ呼び出し（OPEN、CLOSE、MAINLOOP、RECEIVE、SEND、REPLY、COMMIT、ROLLBACK RTN、CONTEND、TEMPGET、TEMPPUT）、ホストのファイルでの CBLDCDAM と CBLDCTAM（閉塞とテーブルの状態を除く。別々の実行が同時に使えるのは、すべてが読むだけの間に限る。3000-3-D51-A0、3000-3-D52-E0、3000-3-D53-C0 にもよる）、XATMI の TPCALL、TPSVCSTART、TPRETURN、TX のすべての呼び出し。それ以外のプログラムと要求コードはページを示して拒否する（XATMI の非同期と会話型の呼び出し。MCF の同期とタイマーの呼び出しも）。ERREVT3 などの MCF イベントの MHP も拒否し、そのイベントが起こる MHP の終了と SCMPEVT を求める SEND も、`mcf-events = []` がその MHP のないシステムだと示さない限り拒否する。コンパイルしたプログラムは `run` と同じく `[opentp1]` の単一プロセス部分（`requests`、RPC か XATMI のサービスプログラム、MCF、DAM/TAM ファイルがない記述）を実行し、範囲外の記述は開始前に拒否する。Java は `[opentp1]` を拒否する。方言 `HITACHI` と `HITACHI64` では、これらの呼び出しもほかの `CALL` と同じく拒否するので、`MF` などほかの方言の規則が要る。[input.md](../../using/input/README.md#opentp1) を参照。XATMI と TX の登録集（版は記録していない） |
| IBM MQ | IBM MQ 9.4.x のリファレンス：各呼び出しと MQMD、MQOD、MQPMO、MQGMO、MQCNO のページ（[evidence.md](../../evidence/cics-mq.md#ibm-mq-calls)）。C クライアント 9.4.5.1 | `cobaltite run` とコンパイルしたプログラム（同じ動作）のモード "ibm-mq" での MQI 呼び出し：12 を行い、すべて実際のキュー・マネージャーに対して両方でテスト。13 はページを示して拒否。Java は `[mq]` を拒否（[communication.md](../../execution/communication.md#ibm-mq-the-mode-ibm-mq)） |
| Db2 for z/OS、Oracle Pro\*COBOL、IBM MQ | 記録していない | 登録集、およびプリコンパイラが項目をどう扱うか |

## 機能

| 機能 | コマンドライン | デスクトップアプリケーション |
| --- | --- | --- |
| 構文木、XML | `parse` | ✔ |
| XPath 1.0 | `query` | ✔ |
| ファイルごとの統計 | `batch` | ✔ 概要、CSV への書き出し |
| 文法が知らないテキスト | `unknown` | ✔ |
| すべての方言が持つわけではない構文 | `dialects` | ✘ |
| ソースがどのコンパイラ向けに書かれたか | `detect`、[判定方法](../dialect-versions.md#detect-の判定方法) | ✘ |
| 厳格モード | `--strict` | ✔ |
| `COPY`、`REPLACE`、`EXEC SQL INCLUDE` | `--preprocess` | ✔；名前がどのファイルを指すかは方言ごとに [sources.md](sources.md#cobcpy-と-copypath)。MF：`REPLACE` が変えるものと、拒否される `EXEC SQL` の中の `REPLACE`：[ガイド](../../using/replace.md)。方言ごとに `REPLACE` が終わる所：[ガイド](../../using/replace.md#end-of-replace) |
| COBCPY と COPYPATH、各バージョンの順序で。[sources.md](sources.md#cobcpy-と-copypath) を参照 | `--cobcpy`、`[copybooks]` の `cobcpy`、`COPYPATH`、`COPYDIR` | ✔ Micro Focus（HHBUCHCOMP0D、HRCDRHCDIRCQ。COPYDIR は 11.0 から、nge1742953117033）と GnuCOBOL（cobc 3.2）。ほかの方言では読まない（そのコンパイラが読まないため） |
| 9.0 以降の `directives.mf`、11.0 以降の `directives.CONFIG.mf`、`cobopt` の `set`。[options.md](options.md) を参照 | これらのファイル、`MFCROW_CONFIG`、`MFCROW_DISABLE` | ✔ Micro Focus（12.0 の yqb1776857029111、chw1776857187575、pby1745568686328、cycobc の 10.2.2.1.2）。ページに述べられていないことは拒否 |
| 条件付きコンパイルの変数 | `-D` | ✘ |
| 内蔵の登録集 | `--preprocess`、`--sql` | ✔ |
| レコードレイアウト | `layout` | ✔ |
| 方言の規則と、それぞれの出典 | `rules` | ✘ |
| 未定義の名前とあいまいな名前、誤ったデータ記述 | `check` | ✔ |
| 決して実行されないコード | `check` | ✔ |
| 決して使われない値、値を持たない項目 | `check` | ✔ |
| プログラム間の呼び出し。`EXEC CICS LINK` と `XCTL` によるもの、および `cobaltite.toml` の `[cics.transactions]`（または `--transaction`）がトランザクションの開始するプログラムを示していれば `RETURN TRANSID` と `START` によるものも含む。コンテナと `START` のデータも扱う。コンテナは、さらに渡される先のプログラムとも比較する。ただしチャネルが定数、値のわかる項目、または `ASSIGN CHANNEL` だけが設定した項目（現行チャネル）で示される場合に限る（[cics.md](../../execution/cics.md#記憶域とチャネル)、dfhp3_ch_curif、dfhp4_assign）。データ項目による呼び出しの先は、その `VALUE`、定数の `MOVE`、および先のわかる他の項目からの `MOVE` で決まるプログラムとする。集団項目では従属項目の値を順につなげたもの（最大 64 個）、名前の表（名前を `VALUE` に持つ項目を `REDEFINES` する表）の要素では、定数の添字ならその要素、ほかの添字ならすべての要素を候補とする。それ以外は、`ACCEPT` やパラメータなど、わからない理由を `check` が示し、その項目が受け取る定数はそれでも候補として挙げる：少なくともこれらのプログラム | 複数ファイルでの `check` | ✔ プロジェクト内で |
| 型や長さが誤っている項目と定数 | `check` | ✔ |
| 制御の流れ | `flow`、テキストで | ✔ 図で |
| 項目が設定される場所と使用される場所 | `uses` | ◐ 参照。どちらかは区別しない |
| ファイル、テーブル、画面、プログラムへのデータの流れと、どのプログラムがどの copybook を `COPY`、`EXEC SQL INCLUDE`、`-INC`、`++INCLUDE` で取り込むか | `analyze`。グラフデータベース用の JSON lines に（[graph-export](../../ai/graph-export/README.md)） | ✔ 図で |
| 定義、参照、プロジェクト内の検索 | ◐ `find`、[後述](#プロジェクトの書き出しとその中での検索)を参照 | ✔ |
| プログラムの実行 | `run`、`ir` | ✔ 端末内で、記述（`--input`）または引数を付けて；`--switches`、`--mcs`、`--debugging` はなし |
| プログラムが組み立てる SQL を、実行によって見つける | `sql` | ✔ データの図の中で |
| 同時に動くプログラム間のメッセージ。[communication.md](../../execution/communication.md) を参照 | `mcs`、および `run` の `--mcs` | ✘ |
| Micro Focus Unit Testing Framework の単体テスト。[mfunit.md](../../execution/mfunit.md) を参照 | `test` | ✘ |
| Java への変換 | ◐ `java` | ◐ 同じ |
| ネイティブプログラムへのコンパイル。[後述](#プログラムのコンパイル)を参照 | ◐ `compile` | ✘ |
| 正しくても疑わしいコード。[lint.md](../../using/lint.md) を参照 | `lint` | ✘ |
| ソースの体裁を整える。[formatter.md](../../using/formatter.md) を参照 | `format` | ✘ |
| 実行のカバレッジ。[coverage.md](../../execution/coverage.md) を参照 | `run --coverage`、`coverage` | ✘ |
| ソースの編集 | – | ✘ |
| 呼び出し、外部プログラム、登録集の CSV への書き出し。[後述](#プロジェクトの書き出しとその中での検索)を参照 | `export` | ◐ 概要、CSV への書き出し |

### プロジェクトの書き出しと、その中での検索

`cobaltite export --project DIR -o OUT` は、デスクトップアプリケーションと言語サーバーと同じように、同じ索引でプロジェクトの索引を作り、5 つの CSV ファイル（RFC 4180）をフォルダ `OUT` に書き出します。パスはプロジェクトからの相対パスです。`export`、`find`、`analyze` はプロジェクトの設定だけを使います。`--dialect` などのオプションと、`export` と `analyze` に渡したソースは拒否します。

`export` と `find` は索引をプロジェクトの `.cobaltite/index.json` に残します（`--index FILE` でほかの場所に、`--no-cache` で何も残さない）。そのため次の実行では、何かが変わったファイルだけを索引し直します：ファイル自身、その設定、このプログラム、またはそれを索引したときにほかに読んだもの。後者は、ファイルを読む間に記録されたものです：

- 登録集を探すために一覧したフォルダ。これにより、見つかったものより前に来る登録集（前のフォルダや前の拡張子のもの）や、なかった登録集が現れると、索引し直します。そのようなフォルダに入ったのが登録集ではないファイルだけでも同じです。
- 読んだファイルや探したファイル、たとえば登録集、`cobol.dir`、指令のファイル、規則のファイル。
- 使った環境変数と、`COBDIR` と `COBOPT`。

索引はまず隣のファイルに書いてから置き換えるので、半分だけ書かれることはありません。読めない索引や、このプログラムが書いたのではない索引は警告を出し、すべてのファイルを索引し直します。`--index` のファイルが索引でなければ、[拒否してそのまま残します](../../using/written-files.md)。リポジトリの無視するファイルに `.cobaltite/` を加えてください。

| ファイル | 列 |
| --- | --- |
| `calls.csv` | `file`、`line`、`caller`、`callee`、`kind`、`name`、`found`、`unknown`、`known`、`within`、`caller within`：呼び出しの行き先になりうるプログラムごとに 1 行。`found` はプロジェクト内のそのプログラムのファイルで、外部プログラムでは空。別のプログラムにだけ含まれ、呼び出しが届かないプログラムでも空。行き先のプログラムがわからない呼び出しについては、`callee` が空で、わからない理由が `unknown` にある 1 行。`known` は、呼び出しのプログラムがすべてわかれば `yes`、一部だけなら `partly`（その行の `unknown` に理由があり、少なくともこれらのプログラム）、一つもわからなければ `no`。`within` は呼び出されるプログラムを含むプログラムで、`OUTER` または `OUTER/MID`、含まれていなければ空。`caller within` は呼び出し元を含むプログラム（[内側のプログラムの呼び出し](../../using/contained-calls.md)） |
| `call-graph.csv` | `caller`、`callee`、`calls`、`known`、`within`、`caller within`：ほかのプログラムを呼び出すプログラムごとに 1 行で、そこへ至る呼び出しの数も示す。囲むプログラムの名前が違う、同じ名前のプログラムはそれぞれの行を持ち、`calls.csv` と同じ意味の最後の 2 列で区別できる。囲むプログラムの名前も同じ二つのファイルは 1 行を共有する（[内側のプログラムの呼び出し](../../using/contained-calls.md#一覧からわからないこと)）。そのうち一つでも完全にわかれば `known` は `yes`、呼び出し先がどの呼び出しでも候補でしかなければ `partly` |
| `external.csv` | `program`、`caller`、`file`、`line`：プロジェクトにないプログラム、または呼び出しが届かないプログラムへの呼び出し |
| `missing-copybooks.csv` | `copybook`、`library`、`file`、`programs`、`copied in`、`line`：見つからなかった登録集。`file` はプログラムのファイル、`copied in` は `COPY` のあるファイル |
| `copybooks.csv` | `copybook`、`path`、`file`、`programs`、`copied in`、`line`：見つかった各登録集がどこで、どのプログラムによって取り込まれるか |

`kind` は、定数による呼び出しでは `static`、データ項目による呼び出しでは `dynamic` です。IBM の `DYNAM` のような、定数による呼び出しを動的にするコンパイラのオプションは見ません。データ項目による呼び出しのプログラムは `check` が見つけるものです：その `VALUE`、定数の `MOVE`、および先のわかる他の項目からの `MOVE` によります。項目が `ACCEPT` などほかからも値を受け取るときは、受け取る定数を候補として残し、`known` を `partly` にします。集団項目の値は、従属項目の値を順につなげたもので、それらの `VALUE` と `MOVE`、および集団項目自身のものから求め、最大 64 個です。それを超えると一つも示しません。名前の表、つまり従属項目が名前を `VALUE` に持つ項目を `REDEFINES` する表の要素は、その要素に当たる部分です：定数の添字なら一つの要素、ほかの添字ならすべての要素が候補です。

`cobaltite find --project DIR …` は同じ索引で答え、標準出力に CSV で出します：

| 形式 | 答え |
| --- | --- |
| `find callers PROG` | `PROG` への呼び出し。`calls.csv` の列で。`OUTER/PROG` は `OUTER` の中のもので、`callees`、`path`、`copybooks` でも同じ |
| `find callees PROG` | `PROG` からの呼び出し |
| `find unresolved` | プログラムがすべてはわからない呼び出し。`calls.csv` の列で、一つもわからないものは `known` が `no`、候補のあるものは `partly` |
| `find path FROM TO` | `FROM` から `TO` への、わかっている呼び出し（一部だけわかるものは除く）の最短の連鎖：`step`、`program`、`file`、呼び出しの `line`、`within`。連鎖はプログラムからプログラムへ進むので、呼び出しが届かないプログラムは通らない。なければ終了コード 1 |
| `find table NAME [OPERATION]` | `program`、`table`、`operation`、`file`、`line`：そのテーブルを使うプログラム。テーブルは完全な名前でも最後の部分でもよい（`CUSTOMER` で `SHOP.CUSTOMER` が見つかる）。`OPERATION` は `SELECT`、`INSERT`、`UPDATE`、`DELETE`、`MERGE` のいずれか |
| `find copies COPYBOOK` | その登録集がどこで取り込まれるか。`copybooks.csv` の列で |
| `find copybooks PROG` | 逆向き：`PROG` のファイルが取り込む登録集。見つからなかったもの（`path` が空）も含む。同じ列で |

テーブルはソースの中の `EXEC SQL` だけから来ており、動的 SQL からは来ません。動的 SQL は [`cobaltite sql`](../../using/input/README.md#動的-sql-を見つける) だけが見つけます。文が変更するテーブルはその文の操作を持ち、文が読むテーブルは `SELECT` を持ちます。`DECLARE CURSOR` は `SELECT` として数えます。

- [ソース形式と埋め込み言語](sources.md)
- [プログラムの実行](execution.md)

## Java への変換

`cobaltite java` は各プログラムから Java 17 以降用のクラスを一つ作り、サポートしていないものを含むプログラムを拒否（エラーに）します。`--dialect IBM` の規則と、`--dialect GC`、`--dialect ISO:1985` および `--dialect MF` の規則のほぼすべてに従います。別の規則を必要とするプログラムは、`run.arithmetic = "limited-31"` のように規則の名前を示して拒否されます。マージテストで測定（`tests/nist.rs` の `COBALTITE_NIST_JAVA=1`）：COBOL 85 テストスイートの `IBM`、`GC`、`ISO:1985` の 392、403、403 のプログラムのうち 384、387、386 が翻訳され、どれも `cobaltite run` と同じレポートになります。この数はまだテストで固定されていません。

一緒に翻訳するファイルは、`cobaltite run` と同じく、方言、規則、エンコーディングが違ってもかまいません（プロジェクトの `[[override]]`、[仕組み](../../translation/java.md#プログラムと呼び出し)）。

- 各プログラムは自分のファイルの方言と規則に従い、そのリテラルは自分のファイルのエンコーディングのバイトを持ちます。
- `RETURN-CODE` は呼び出す側に数として渡り、方言で記述が違うときは `MOVE` によります。`run`、コンパイルしたプログラム、Java で同じですが、Micro Focus のプログラムが `GOBACK GIVING` か `EXIT PROGRAM GIVING` で返す数は、Java ではまだです。Micro Focus のプログラムは、別の方言のプログラムの `CALL` で止まります（[ガイド](../../using/calls.md#return-code-of-a-program-of-another-dialect)）。
- `run.invalid-zoned` と `run.zoned-moves` は実行単位全体に効き、インタプリターと同じく、実行を始めるプログラムのものです。
- 実行を始める 2 つのプログラムで `run.invalid-zoned` または `run.zoned-moves` が違い、その両方から届くプログラムは拒否します。何をするかが実行の始まりによって変わるためです。
- プログラムが INVOKE するクラスは、そのプログラムの実行に属します（Micro Focus OO COBOL：オブジェクト参照はどのクラスも指せるため、すべてのクラス）。
- 一緒に翻訳したプログラムのどれからも実行が始まらないプログラム（パラメータを持ち、だれにも呼ばれないものなど）は自分の `run.invalid-zoned` と `run.zoned-moves` を保ちます。それと違う規則のプログラムを呼ぶものは拒否します。1 つの実行が両方を持つことはできないためです。
- テスト：インタプリターと比べる `crates/cobaltite-java/tests/mixed_sources.rs`、`apps/cobaltite-cli/tests/terminal.rs` の `settings_of_the_project`。

Micro Focus では次のものも含みます：

- `VALUE` のないデータが空白であること、40 桁の算術、数値の `DISPLAY`、数値の最後のバイトを符号ごと保持する `COMP-5` と `COMP-X`（`BINARY(n)` と `COMP-5(n)` も）。
- そのファイル（ヘッダー付きの長さの異なるレコードと `LINE SEQUENTIAL`）。
- レベル 78 の定数、`TYPEDEF`、`FDCLEAR`、`DECLARE`、パラメータ付きの節、ポインタも変換します。節の `BY REFERENCE` のパラメータは引数の記憶域そのものです。節がその引数を名前でも使う場合や、同じレコードを二度受け取る場合も同じです。
- 再帰的なプログラムも変換します。
- Micro Focus の `COMP-1` と `COMP-2` は、`cobaltite run` が実行する範囲で変換します：転記、指数付きの表示、集団項目の中での使用です。固定小数点の項目への `MOVE` は正確な 2 進の値を切り捨て、`COMP-1` と `COMP-2` への `MOVE` は最も近い数を格納します（[floating-moves.md](../../using/floating-moves.md)）。式がそのような項目 1 つだけの `COMPUTE` は実行します。それらによるほかの計算と比較は既定ではどちらも拒否します（点 `UAR001`）。ただし、[ページをどう読んでも同じ結果が入る受け取り側項目](../../unspecified-behaviour.md)は別です。`--unspecified UAR001=unguaranteed` ではどちらも 40 桁のレジスタで計算し、浮動小数点の受取り側を最も近い数に丸めます（`crates/cobaltite-java/tests/micro_focus.rs` の `floating_items_unguaranteed_uar001_hrlhlpdf603s005`）。まだ：`java` はこの点の警告を出しません。すべてのソースを一度の呼び出しで変換し、その呼び出しが下位変換で受け入れた点を返さないためです（`UDI007` も同じ）。`run` と `compile` は出します。
- 指令 `NCHAR` のもとでは、NCHAR 字類の項目（`PIC N`、`USAGE NCHAR`、`JAPANESE`）は、Java のランタイムに DBCS 項目がないので拒否します。`cobaltite run` はそれらを実行します（HRLHLHEDBC0O、HRLHLHEDBC0Y）。指令がなければ、全体として使われる集団項目の中の `USAGE NCHAR` または `JAPANESE` の項目は、その集団項目のバイトです。`cobaltite run` がそれらのほかの使い方をすべて拒否するためです。

| | 状態 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET`、`ROUNDED` と `ON SIZE ERROR` を伴う算術 | ◐ 指数は 1 から 100 の整数定数だけ、IBM では -100 から -1 も、また浮動小数点では任意。GnuCOBOL では任意の指数、Micro Focus では任意の整数。Micro Focus で値が未定義になる `ON SIZE ERROR` なしのサイズエラーは、`run` と同じくプログラムを終えます（[semantic-rules.md](../../execution/semantic-rules.md#micro-focus)）。Micro Focus では `MOVE` の指標は拒否し、整数でない文字定数は警告とともにゼロになります（[numbers](../../using/numbers.md)）。Micro Focus で未対応：関数を `RETURN-CODE` と、それを添字とする編集項目に `MOVE` する場合（[書き換え方](../../using/move-subscripts.md#what-stops-now)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`STOP RUN`、リテラル付きの `STOP`、`DISPLAY`、`SEARCH` | ◐ Micro Focus では、`WHEN` と `PERFORM-TYPE` の一部の形に未対応（[一覧](#micro-focus-の-perform略記した条件set-to-true)）。リテラル付きの `STOP` は SC27-8713-03 の 457 ページのとおり。画面を使う実行では拒否します |
| `PROGRAM COLLATING SEQUENCE`、`SORT` と `MERGE` の `COLLATING SEQUENCE` | ✔ 文字の比較、キー、`MAX`、`MIN`、`ORD-MAX`、`ORD-MIN`、方言の規則が求める場合は `ORD` と `CHAR` にも |
| Micro Focus の `NATIVE"EBCDIC"`（`CHARSET"EBCDIC"` なし） | ◐ `cobaltite run` と同じ（[ガイド](../../using/directives.md#nativeebcdic-での文字の順序)） |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5`、編集項目、表、`P` を含む PICTURE。`COMP-6`（1 バイトに 2 桁、符号なし）と 1 バイトに 1 桁の項目（`COMP2"DECIMAL"` の `COMP-2`） | ✔ `P` を含む編集項目への `ROUNDED` は除く。同じく 1 バイトに 1 桁の `COMP"UNPACKED"` の `COMP` も除き、それを含むプログラムは翻訳時に拒否する（zms1742952256573）。IBM の `DISPSIGN(SEP)` と Micro Focus の `DISPSIGN"SEP"` では、`DISPLAY` 文は符号を前に表示する |
| `COMP-1`、`COMP-2` | ◐ IBM について、浮動小数点定数も。浮動小数点の関数と `ON SIZE ERROR` と一緒の固定小数点の除算は不可。`ARITH(EXTEND)` では `ARITH(COMPAT)` と同じく計算する場合のみ（SC27-8714-03、800 ページ） |
| `REDEFINES`、`RENAMES`、`IS NUMERIC` | ◐ 全体として使う集団に短い項目を再定義する項目があり、プログラムが長い方の名前を使わない場合は、まだ対応していない（[ガイド](../../using/other-results.md#java-での集団の最初の値)） |
| `VALUE` のないデータ | ✔ 初期値は `cobaltite run` と同じバイト（IBM では `LOW-VALUES` など）。バイトが数値でない `DISPLAY` または `COMP-3` の数値項目は、設定される前に使われうる場合だけ `Cobol.Area` になる。`VALUE` のある集団は、中の項目が数値でも再定義されていても、その `VALUE` の文字を持つ。データのレコードをより長いレコードが再定義するとき、その後ろのバイトは、空白や `DEFAULTBYTE` のバイトなど `run.data-without-value` の値で（HRCDRHCDIR2L）、GnuCOBOL では X"00"（cobc 3.2）。`run` とコンパイルしたプログラムも同じ（[ガイド](../../using/other-results.md#java-での集団の最初の値)） |
| 全体として使われる集団項目 | ✔ 数値は、`cobaltite run` と同じく、その集団項目に入れられた文字を保つ。入れ子プログラムが読むレコード、および `CALL` が設定する集団項目についてはまだ不可：そこでは数値の中の空白はゼロになり、その他の数値でないものはプログラムを終了させる |
| `CALL`、`CANCEL`、`LINKAGE SECTION`、`LOCAL-STORAGE SECTION` | ◐ 一緒に与えられたプログラムについて。呼び出す側を最初にします。見出しに `RETURNING` のある最初のプログラムは、`cobaltite run` と同じく拒否します（[直し方](../../using/calls.md#a-program-with-returning-which-was-given-first)）。再帰的なプログラム（`RECURSIVE`、Micro Focus では `LOCAL-STORAGE SECTION` を持つものも）は、戻る前に（ほかのプログラムを通しても）再び呼べます。中にプログラム、パラメータ付きの節、`DECLARE` を持つものも同様です。ただしポインタを使うもの、節の `BY REFERENCE` のパラメータを持つものは、インタプリタが拒否するので除きます。ほかのプログラムは、そのように呼ばれうる場合は拒否します。終了コードは `cobaltite run` と同じで、`STOP RUN` を実行したプログラムの値、または呼ばれたプログラムが返した値です。`GOBACK GIVING` か `EXIT PROGRAM GIVING` が `GIVING` のない `CALL` に返すものは、`RETURN-CODE` が `MOVE` として受け取ります（Micro Focus）。IBM メインフレームの方言では、短いレコードを読んだ後の `CALL` は `run` と同じく、レコードの残りを仮引数が届くところまでしか使わない。呼ばれたプログラムが使う、より長い仮引数はまだ受け付けない（[手引き](../../using/other-results.md#短いレコードの一部を渡す-call)） |
| プログラムの `ANY LENGTH` 仮引数 | ✘ クラスを書く前に拒否します：`not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it`。長さを別の引数として渡すか、`OCCURS UNBOUNDED` を使ってください（[説明](../../using/any-length.md)） |
| ポインタ、`ADDRESS OF`、`SET ADDRESS OF` | ◐ ポインタは数、つまり `cobaltite run` が与えるアドレスなので、表示されるアドレスも同じです ²⁸ |
| `BY VALUE`、`RETURNING` | ◐ 項目はパラメータと同じ記述が必要。`RETURNING` は内側のプログラムでも可。IBM では不可で、そのページが禁じている（Enterprise COBOL 6.4 Language Reference、pp. 263-264）。GnuCOBOL では項目付きの `RETURNING` は不可。`OMITTED` ✘。`run` が実行する条件 `IS OMITTED`（HRLHLHPDF60L）と `IS INSTANCE OF`（HRLHLHPDF60M）は、そのページを示して拒否 |
| Micro Focus のユーザー関数、`FUNCTION-ID` | ✘ `FUNCTION-ID` の行で拒否（[ユーザー関数](../../using/functions.md)） |
| Micro Focus の `ENTRY` | ◐ `cobaltite run` と同じ（[mfunit.md](../../execution/mfunit.md#entry)）。項目中の名前による `CALL` も。`CANCEL` は新しいオブジェクトを作り、その入口点はプログラムの次の `CALL` を待ちます。そのほかに拒否するもの：`USING` 付きの `ENTRY`、ほかの文の中の文のブロックにある `ENTRY`（終わりのない `IF` の中など。HRLHLHPDF902 は JVM COBOL への変換時にこれを許可していません）、同じ文の中で `ENTRY` より前にある `NEXT SENTENCE`、そのとき実行中かもしれないプログラムや見出しの `USING` の後に項目があるプログラムの入口点の `CALL` |
| ソースのエンコーディング（Shift_JIS、EUC-JP）でのプログラム名、入口点名、メソッド名、ファイル名 | ◐ `cobaltite run` と同じように読みます（HRLHLHPDF902、HRLHLHOOXT07、BKFHFHNAMEU002）。リテラルは変換時に読み、バイトが文字でなければ拒否します。項目は実行時に、ランタイムにある WHATWG エンコーディング標準のデコーダー（`Cobol.nameOf`）で読みます。これは 1 バイトと 2 バイトのすべての列について `cobaltite run` のものと同じです（`names_in_source_encoding`）。UTF-8、Shift_JIS、EUC-JP、ISO-8859-1、US-ASCII だけで、ほかのエンコーディングは実行時に名前を読むところで拒否します。UNIX（ルールの `platform` ではなく動かすマシン）では ASCII を超えるファイル名はプログラムのバイトのまま、Windows では文字のままファイルシステムに渡ります。Java は文字しか渡せず、JVM がファイル名のエンコーディング（`sun.jnu.encoding`）でバイトにするので、そのバイトが違うときは拒否します（UTF-8 の JVM で動く Shift_JIS のプログラムなど）。確かめるのはファイル名のマッピングの後にファイルシステムに渡る部分なので、`dd_` が ASCII のパスにマッピングする日本語の要素は開けます。インタープリターがバイトを使うところ（プログラムが設定する変数、ファイル名の部分、UNIX で探すシステムの変数）では、複数のコードを持つ文字（Shift_JIS の X'ED40' と X'FA5C' はどちらも U+7E8A）のある名前を拒否します。クラスライブラリがデータから受け取る名前（"respondsTo" clbeha0m、"implements" clbeha0b、Callback clcalb06、entryCallback clentr09、SortedCollection）と、プログラムが設定する環境変数の名前と値（`DISPLAY UPON ENVIRONMENT-NAME` と `ENVIRONMENT-VALUE`、HRLHLHPDF80D。GnuCOBOL の `SET ENVIRONMENT`）も同じく読み、ファイル名のマッピングはシステムの変数より先にそれを読みます（BKFHFHNAMEU002）。コンポーネントフレームワークのシグナル、ソケット、メソッドの名前（clbase0a）も同じです。Callback の `getMessage` はプログラムのバイトを返します（clentr06）。インタープリターの `run_time_names_*` のプログラムを両方で動かして比べます（`check_groups`）。ファイル名の末尾の空白と X'00' は、定数でもデータ項目でも数えません（[影響を受けるプログラム](../../using/other-results.md#java-でのファイル名の末尾の空白)）。未対応：引数、コマンド行、環境変数からの `ACCEPT`、`DISPLAY UPON ARGUMENT-NUMBER` と `COMMAND-LINE` |
| `COMMON` と `GLOBAL` を伴う入れ子プログラム | ✔ |
| クラス、メソッド、`INVOKE`、オブジェクト参照 | ◐ Micro Focus の COBOL で書かれたクラス ²⁹。IBM は ✘：z/OS ではそのクラスは Java のクラスで、それらのための Java コードはそのクラスに合わせる必要があります。[Java への翻訳](../../translation/java.md)を参照 |
| `SEQUENTIAL` と `LINE SEQUENTIAL` ファイル。複数のレコードレイアウトを持つものも | ✔ Micro Focus の全バージョン（fhform、BKFHFHORGSS004）と GnuCOBOL の `ORGANIZATION RECORD SEQUENTIAL`、GnuCOBOL の `BINARY SEQUENTIAL` と `RECORD BINARY SEQUENTIAL` も。Micro Focus の `BINARY SEQUENTIAL` はレコード順で、`RM"ANSI"` があれば行順です（HRLHLHDRMF01U904）。レベル 1 から 3 にはありません。`OCCURS DEPENDING ON` で短くなったレコードは、固定長のファイルに[レコード領域の全体](../../using/other-results.md#java-での短いレコードの終わり)を書く。相対ファイルと索引ファイルでも同じ。固定長のファイルの最後のレコードは[途中で切れていても](../../translation/java.md)よく、`cobaltite run` と同じように読み込む |
| UNIX で名前がプロセスを起動する Micro Focus のファイル（`>`、`<`、`\|`。BKFHFHNAMES012） | ✔ `cobaltite run` と同じ。拒否するものも同じです。[Micro Focus のパイプ](execution.md#micro-focus-のパイプ)を参照 |
| 1 つのパスで開いた 2 つの Micro Focus ファイル（HRLHLHCPRO01U019、BKFHFHSHAFS012） | ◐ 9/065、レコードのロック（9/068）、拒否は `cobaltite run` と同じ。[1 つのパスで開いた 2 つの Micro Focus ファイル](execution.md#1-つのパスで開いた-2-つの-micro-focus-ファイル)を参照 |
| 1 つの Micro Focus 相対ファイルまたは索引ファイルを使う 2 つの実行（HRLHLHCPRO01U019、BKFHFHSHAFS012） | ✔ `cobaltite run` と同じ。それと同時に実行しても同じ：9/065、9/068、共有、同じ拒否。[1 つの Micro Focus 相対ファイルまたは索引ファイルを使う 2 つの実行](execution.md#1-つの-micro-focus-相対ファイルまたは索引ファイルを使う-2-つの実行)を参照 |
| 1 つの GnuCOBOL、IBM、ISO 1985 の相対ファイルまたは索引ファイルを使う 2 つの実行 | ✔ `cobaltite run` と同じ。それと同時に実行しても同じ：61、93、または実行が止まる。[手引き](../../using/other-results.md#別の実行が開いている相対ファイルと索引ファイル)を参照 |
| 1 つの実行の 2 つの `SELECT` が同じ索引ファイルを使う場合、IBM と ISO 1985 | ✔ `cobaltite run` と同じ：レコードを共有する。[手引き](../../using/other-results.md#1-つの索引ファイルの-2-つの-select)を参照 |
| `OPTIONAL` ファイル | ✔ インタプリタと同じ状態で。存在しないディレクトリについても |
| 入力の記述があるときのファイルの場所（`files`、`other-files`） | ✔ `cobaltite run` と同じ：`files` が場所を示し、`other-files` がないと場所を示さないファイルを開くと `run` のメッセージで実行が終わります。プログラムの開始前に読み、`EXEC SQL` がなくても同じです（`files_which_the_description_places_docs_using_input`、[java.md](../../translation/java.md#exec-sql)） |
| すべてのプログラムでの入力の記述（`COBALTITE_INPUT`） | ◐ 与えられていれば、`EXEC SQL`、ファイル、リテラル付き STOP がなくても `main` がプログラムの開始前に読み、Java が受け付けないキー（`accept`、`calls`、`switches`、`tick` など）はそこで拒否する。そのとき与えられていないプログラムの `CALL` は、`ON EXCEPTION` があっても `run` と同じく実行を終える。日付と時刻はその `now`（止まった時刻か `"computer"`）で、それがなければ日付や時刻を求めると `run` と同じく実行を終える。その `main` を通らずに始めたプログラムは最初の文の前に読む（`description_without_sql_files_or_stop_docs_using_input`、`stop_with_a_literal`、[java.md](../../translation/java.md#exec-sql)） |
| `WITH DEBUGGING MODE` のプログラムのデバッグ行 | ✔ |
| `USE FOR DEBUGGING` | ◐ 省かれます。`--debugging` なしの `cobaltite run` と同じです。Java にはデバッグのスイッチがありません。`run` が拒否するものは `java` も拒否します |
| `INDEXED` と `RELATIVE` ファイル | ✔ `cobaltite run` と同じファイル；GnuCOBOL と Micro Focus について `READ PREVIOUS` と `UNLOCK` |
| ファイルの `SORT` と `MERGE`、`RELEASE`、`RETURN` | ✔ [書けない場所](../../using/sort-files.md) |
| `RECORD VARYING ... DEPENDING ON` | ✔ |
| レコードと異なる長さの `RECORD CONTAINS` | ✔ `cobaltite run` と同じ：レコード領域は句の長さになり、すべてのレコードがその長さのとき、短いレコードの `WRITE` は領域の残りもファイルに書きます。`SORT` ファイルは除き、これがあると拒否します（IBM：SC27-8713-03、186-187 ページ；Micro Focus：HRLHLHPDF40J、HRCDRHCDIR5H） |
| ファイルのエラーの宣言部分：`USE AFTER ERROR` | ◐ `cobaltite run` と同じ。ファイルを持つプログラムを囲むプログラムの `USE GLOBAL` のものも。宣言部分が終わりに達する前に再び必要になることは、エラーの後に実行されている間にだけ見つかり、`PERFORM` が実行している間には見つからない |
| `ALTER` | ✔ `cobaltite run` と同じ。独立セグメントでも同じで、規則の定めるところで新しくします。IBM では `RECURSIVE` のあるプログラムとメソッドの ALTER は実行前に拒否します（Enterprise COBOL 6.4 Language Reference、317 ページ） |
| 報告書：`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ `cobaltite run` と同じ。GnuCOBOL、COBOL 85 による IBM、Micro Focus |
| `CLASS`、表の `SORT`、`SORT-RETURN`、`SORT` ファイルでレコードと異なる長さの `RECORD CONTAINS`、通信モジュール、Micro Focus の `SIGN"EBCDIC"` と `CHARSET"EBCDIC"` | ✘ |
| スイッチ | ✔ 初期値は `cobaltite java --switches` が与え、すべてのプログラムがクラス `CobolSwitches` のスイッチを共有する |
| `LINAGE`、`LINAGE-COUNTER`、`END-OF-PAGE` 付きの `WRITE` | ✔ ページは `cobaltite run` と同じ。ただし外側のプログラムのファイルの `LINAGE-COUNTER` は不可 |
| `EXTERNAL` のデータとファイル | ✔ `cobaltite run` と同じく、すべてのプログラムが共有する。`EXTERNAL` レコードを前のプログラムより長く記述したプログラムは、そのレコードを使わなくても、最初に呼ばれたときに失敗する。一緒に翻訳するすべてのプログラムで、`EXTERNAL` ファイルの記述、`FILE STATUS` の有無、`ADVANCING` の有無が同じでなければならない。Micro Focus では、すべてのプログラムで固定形式なら（装置では `UFI052` も必要）、または `UFI052` により（使わないプログラムが固定形式の場合）、一部のプログラムだけが `ADVANCING` を使える。その場合、使わないプログラムはファイルに書くだけで、`GLOBAL` にしていてはならない。そうでなければ、まだ対応していないので Java は実行前に拒否する。`cobaltite run` とコンパイルしたプログラムはファイルに書き、`ADVANCING` を使わないプログラムがそのファイルを読みもする場合は、その `OPEN INPUT` で終わる。Micro Focus では [`AS` の後の定数の大文字と小文字を区別します](../../using/calls.md#external-as-の大文字と小文字)。 |
| `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` | ✔ `cobaltite run` と同じ：テキスト、`COUNT`、`JSON-CODE`、`JSON-STATUS`、`XML-CODE`、例外が一致します。IBM、GnuCOBOL、Micro Focus が対象で、`run` が拒否するものは同じ文で拒否します。位置や長さが末尾にない `OCCURS DEPENDING ON` に依存する項目と、長さが項目に依存する集団の一部分は未対応です |
| `XML PARSE` | ✘ |
| `STRING`、`UNSTRING`、`INSPECT`、`ACCEPT` | ◐ GnuCOBOL では、作用対象の位置が途中で変わる `STRING` と `UNSTRING` は不可（[ガイド](../../using/string-subscripts.md)）。IBM では 80 文字を超える `ACCEPT` は不可。ただし `FROM CONSOLE` は除く。USAGE DISPLAY の数字項目への `STRING` は不可（ISO、IBM、RM/COBOL、GnuCOBOL が認め、`cobaltite run` は実行する）。GnuCOBOL では、編集項目や `JUSTIFIED` の項目への `STRING`、浮動小数点の項目への `UNSTRING` は不可。`ACCEPT ... FROM ENVIRONMENT`（HRLHLHPDF801）は未対応。記憶域を共有する作用対象は `cobaltite run` と同じ（`URR061`）。IBM のみ、どちらも変えない `INSPECT TALLYING` の被検査項目が `BEFORE` または `AFTER` の後ろのテキスト（identifier-4）と記憶域を共有する場合も対象です（Enterprise COBOL 6.4 Language Reference の 387 ページ）。`STRING` と `UNSTRING` は `cobaltite run` と同じく、作用対象に達したときにそれを探す（[ガイド](../../using/string-subscripts.md#存在しない作用対象)）。ただし `STRING` では項目の文字が分からないときにまだ対応していない |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`CHAR`、`CONCATENATE`、`CURRENT-DATE`、`DATE-OF-INTEGER`、`DATE-TO-YYYYMMDD`、`DAY-OF-INTEGER`、`DAY-TO-YYYYDDD`、`FACTORIAL`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`INTEGER`、`INTEGER-OF-DATE`、`INTEGER-OF-DAY`、`INTEGER-PART`、`LENGTH`、`LOWER-CASE`、`MAX`、`MIN`、`MOD`、`NUMVAL`、`NUMVAL-C`、`ORD`、`ORD-MAX`、`ORD-MIN`、`RANGE`、`REM`、`REVERSE`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`SUM`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TRIM`、`UPPER-CASE`、`YEAR-TO-YYYY` | ◐ `ORD` は 1 文字だけ、`TRIM` と `SUBSTITUTE` の結果の部分参照は不可、国別文字、および文字の関数に対する添字 `ALL` は不可 |
| `MEAN`、`MEDIAN`、`MIDRANGE` | ◐ IBM と GnuCOBOL について。✔ Micro Focus について（HRLHLHCLANU038、pzm1742953020927） |
| `ANNUITY`、`EXP`、`EXP10`、`LOG`、`LOG10`、`PRESENT-VALUE`、`RANDOM`、`SQRT`、`STANDARD-DEVIATION`、`VARIANCE` | ◐ IBM と GnuCOBOL について。Micro Focus では `UAR012` が `unguaranteed` のときだけ（[マニュアルが定めていない動作](../../unspecified-behaviour.md)） |
| `ACOS`、`ASIN`、`ATAN`、`COS`、`SIN`、`TAN` | ◐ IBM と GnuCOBOL について。Micro Focus では ✘：結果は COMP-2 で、まだ実装していません（HRLHLHCLANU038、pzm1742953020927） |
| `E`、`PI`、`NUMVAL-F` | ✔ Micro Focus では `E` と `PI` はそのページにある小数 18 桁 |
| 添字 `ALL` | ✔ `SUM`、`MAX`、`MIN`、`RANGE`、`ORD-MAX`、`ORD-MIN`、`MEAN`、`MEDIAN`、`MIDRANGE`、`VARIANCE`、`STANDARD-DEVIATION` の中で。GnuCOBOL では `PRESENT-VALUE` の中でも、IBM では浮動小数点でも、計算される引数を伴う場合も |
| 数値を返す関数の `DISPLAY` | ◐ GnuCOBOL について、添字 `ALL` を伴うものも；`RANDOM` の `MEDIAN` は不可 |
| その他の組込み関数 | ✘ |
| 全体として使われる集団項目に対する `OCCURS DEPENDING ON` | ◐ 表意定数との比較、反復の回数が集団項目の外にある場合の `STRING INTO` と `ACCEPT`、集団項目の一部での `CALL` は未対応 |
| `OCCURS DEPENDING ON` を持つ表の後にある項目、およびそれを中に持つ表 | ✘ 出現の数とともに動く場合。✔ 動かない項目（`NOODOSLIDE` の Micro Focus）と、その集団項目（[すべての反復](../../using/occurs-count.md)を持つ） |
| `OCCURS UNBOUNDED` | ◐ `cobaltite run` と同じです（[ガイド](../../using/occurs-unbounded.md)）。一つのレコードの中の二つのこのような表、この表の `SORT`、文字の関数の添字 `ALL`、`SSRANGE"3"` で長さが 0 になり得る部分参照、メソッドと `INVOKE` での使用はできません |
| `EXEC SQL` | ◐ 入力の記述を使って `run --input` と同じく実行し、データベースなし：ホスト変数と指示変数（`COMP-1` と `COMP-2` も。IBM の規則では 16 進浮動小数点、Micro Focus の規則では 2 進浮動小数点）、SQLCA と SQLSTATE、`WHENEVER`、1 行の文、カーソル、動的 SQL、Db2 と Oracle 方式 4 の SQLDA、ANSI 動的 SQL の記述子、LOB と BFILE の文、SQLLIB のルーチン、および Pro*COBOL と OpenESQL の答えのほとんど。Oracle JDBC ドライバによる Pro*COBOL の `[database]`（ojdbc11、23.26.4.0.0 と Oracle Database Free 23.26.4 でテスト）。ドライバが OCI と違うことをするところは拒否（[java.md](../../translation/java.md#jdbc-によるデータベース)）。DATE、RAW、BINARY_FLOAT、BINARY_DOUBLE は、カーソル変数のものも、データベースが作るテキストとして受け取り、`run` と同じ。RAW と LONG RAW は、EXEC SQL VAR RAW、VARRAW、LONG RAW、LONG VARRAW のホスト変数にはそのバイトとして入り、これも `run` と同じ。NLS_LANG と同じ文字セットのデータベースでは、ホスト変数のバイトはそのまま送り（oracle.sql.CHAR として）、CHAR データのテキストもそのまま受け取ります（`getBytes` で、[根拠](../../evidence/sql.md#jdbc-bytes)）。これは AL32UTF8 のデータベースでのことで、ドライバがバイトを変換する JA16SJIS のデータベースでは、テキストを文字として送り（ただし文字ではバイトが保たれないホスト変数のテキストは、SQL 文では RAW として UTL_RAW.CAST_TO_VARCHAR2 に入れて送る。ブロック（そのホスト表を除く）、CALL、2000 バイト超では拒否し、orai18n.jar がなければ 2 つ目の接続も拒否、ORA-17056）、問い合わせの CHAR と VARCHAR2 の列は格納されたバイトとしてサーバーから受け取り（UTL_RAW.CAST_TO_RAW。そこでは結合の FOR UPDATE と WITH の関数は拒否します）、RETURNING のテキストとブロックがホスト変数やホスト表に返す値もそのバイトとして受け取り（DUMP、UTL_RAW.CAST_TO_RAW）、LONG の列とカーソル変数は DBMS_SQL で受け取り、`run` と異なる結果になるものを拒否します。32767 バイトを超える LONG、スクロール可能なカーソルの LONG や CHAR、VARCHAR2、LONG、NUMBER 以外の型の列と並ぶ LONG、そのような列と並ぶカーソル変数の CHAR データ、ブロックが全体として使うホスト表、テキストを持つ CALL はドライバが文字としてしか返さず、サーバーが末尾の JA16SJIS の第 1 バイトを落とすので拒否します（GUID-B53EF51C）。CLOB と文のテキストのコードは、バイトが変わってしまう場合は拒否します。未対応：`crates/cobaltite-java/tests/sql.rs` の `NOT_YET` に挙げるもの（MOVE を通した、記述にないパラメータのバイト、PL/SQL インタプリタのブロック、および OpenESQL の GEN-SQLCA が加える、プログラムの項目ではない SQLCA）。規則は第二の実装で、純粋な Java（`CobolSql.java`）；インタプリタと共有するテストが両者を同じに保つ（[java.md](../../translation/java.md#exec-sql)） |

²⁸ Java でのポインタ：

- 変換するもの：`SET`、`SET UP BY` と `DOWN BY`（Micro Focus ではレコードの中）、すべての比較、`DISPLAY`、ポインタの `MOVE`、ポインタを含む集団項目の全体としての使用、`INITIALIZE`（`REPLACING DATA-POINTER` も）、ポインタを渡す `CALL`、`LINKAGE SECTION` とファイルのレコード。
- プログラムがアドレスを使うパラメータ（引数のある場所にあります。呼び出す側が自分のパラメータを渡すだけのときも同じ）、それに渡す `BY CONTENT` と `BY VALUE` の写し（呼び出しが終わるまで自分の記憶域を持ちます）。
- パラメータ付きセクションのパラメータ（`BY REFERENCE` は引数のある場所、`BY CONTENT` は引数ごとに自分の記憶域を持つ写し）。
- Micro Focus の `GIVING` と `RETURNING ADDRESS OF`、`ALLOCATE` と `FREE`、`SET ... TO ENTRY` とポインタによる `CALL`。
- `CANCEL` の後、および呼び出しの後の `LOCAL-STORAGE` でなくなった記憶域は、インタプリタと同じく、そのアドレスが使われたところでプログラムを終わらせます。
- ポインタによって記憶域を共有するレコードの間の `MOVE` と `STRING` は `cobaltite run` と同じです。Micro Focus では、送り出し側の途中から始まる項目への `MOVE` は `BYTE-MODE-MOVE` によります（HRCDRHCDIR8G）。
- 拒否するもの：ポインタが指すレコードを、アドレスが使われるパラメータに渡していくこと（Java にはどの記憶域にあるかわからないため）、ほかのプログラムの中のプログラムのアドレス、外側のプログラムの `LINKAGE SECTION` にある `GLOBAL` の項目への `SET ADDRESS OF`（HRLHLHPDF40A）、まだのものとして、Micro Focus のメソッドで、パラメーターでない `LINKAGE` のレコードがアドレスを得るもの。

²⁹ Java での Micro Focus のクラス：

- クラスライブラリの Base、Behavior、NilObject、CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、Association、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32、PicXToObject、そして Callback、entryCallback、Filename、Base の "raiseException" を含む ExceptionManager（その並べ替えメソッド、メソッド、プログラム、例外ハンドラはランタイムがコードに呼び出させる）。`run` と同じです。
- メソッドは自分自身を呼び出せます。メソッドの WORKING-STORAGE（そのすべての呼び出しが共有する）、クラスの `PROCEDURE DIVISION`、`WITH DATA`、`CALL` が登録するクラス拡張も扱います。
- 拒否：メソッドの WORKING-STORAGE の集団項目や領域、`WITH DATA` で継承する集団項目・表・再定義、クラス拡張のクラス WORKING-STORAGE または `PROCEDURE DIVISION`、データに集団項目や表を持つオブジェクトの "copy"、同じ段落の中で名前が大文字小文字だけ異なる二つのメソッド。
- `INVOKE` の `ON EXCEPTION` は Micro Focus の形式になく、IR が拒否します。

COBOL で定義されていないことが二つあり、`cobaltite run` と異なることがあります：`VALUE` のない項目に何が入っているか、および（Micro Focus、GnuCOBOL、ISO:1985 以外の方言で）戻る前に再び実行される `PERFORM` です。後者については注意書きで示されます。

## プログラムのコンパイル

`cobaltite compile` は LLVM でネイティブプログラムを作ります（[native.md](../../translation/native.md)）。これは `cobaltite run` と同じ動作をします。まだサポートしていないものを含むプログラムは、その位置を示して拒否されます。

| | 状態 |
| --- | --- |
| `MOVE`、`INITIALIZE`、算術と `COMPUTE`。`ROUNDED` と `ON SIZE ERROR` を伴うもの | ✔ `run` が持つすべての方言の規則で |
| `IF`、`EVALUATE`、あらゆる形の `PERFORM`、`GO TO`、`GO TO … DEPENDING ON`、`ALTER`、`EXIT`、`STOP RUN`、`GOBACK` | ◐ Micro Focus では、`WHEN` の後の単独の字類や符号に未対応（[一覧](#micro-focus-の-perform略記した条件set-to-true)）。IBM では `RECURSIVE` のあるプログラムとメソッドの ALTER は実行前に拒否します（Enterprise COBOL 6.4 Language Reference、317 ページ） |
| 表、`OCCURS DEPENDING ON`、部分参照、編集項目、`COMP`、`COMP-3`、`COMP-5`、`COMP-1`、`COMP-2` | ✔ |
| `DISPLAY`、標準入力からの `ACCEPT`、日付、曜日、時刻の `ACCEPT` | ✔ |
| 画面での `ACCEPT` と `DISPLAY`、`SCREEN SECTION`、`CALL X"AF"` | ✔ 端末上で、または入力の記述の `keys` で |
| `INSPECT`、`STRING`、`UNSTRING`、`CLASS`、`PROGRAM COLLATING SEQUENCE` | ✔ |
| 組込み関数 | ✔ `EXCEPTION-STATUS` と `EXCEPTION-FILE` は不可 |
| スイッチ | ✔ `compile --switches` で |
| 定数または英数字項目中の名前による `CALL`、`CANCEL`、`LINKAGE SECTION`、入れ子プログラム、`GLOBAL`、`COMMON`、`INITIAL` | ✔ 一緒にコンパイルされたプログラム、および入力の記述が示すプログラムについて。`BY REFERENCE`、`BY CONTENT`、`BY VALUE`、`OMITTED`、`RETURNING`（Micro Focus の呼び出し規則 1024 でも）、`RECURSIVE`、`LOCAL-STORAGE`、およびプログラムへのポインタによるものも。`run` が実行する条件 `IS OMITTED` は、そのページを示して拒否（HRLHLHPDF60L） |
| プログラムの `ANY LENGTH` 仮引数 | ✔ `cobaltite run` と同じく、ほかのプログラムから呼ばれるプログラムで使えます（[説明](../../using/any-length.md)） |
| Micro Focus のユーザー関数、`FUNCTION-ID` | ◐ `run` と同じ：同じソースにあり、プログラムより前にあるもの（[ユーザー関数](../../using/functions.md)） |
| Micro Focus の `ENTRY` | ◐ `run` と同じで、`USING` 付きも可。拒否するものも同じ（[mfunit.md](../../execution/mfunit.md#entry)） |
| 順ファイル、行順ファイル、相対ファイル、索引ファイル：`OPEN`、`CLOSE`、`READ`（次、前、キーによる）、`ADVANCING` 付きの `WRITE`、`REWRITE`、`DELETE`、`START`、`UNLOCK` | ✔ Micro Focus の全バージョン（fhform、BKFHFHORGSS004）と GnuCOBOL の `ORGANIZATION RECORD SEQUENTIAL`、GnuCOBOL の `BINARY SEQUENTIAL` と `RECORD BINARY SEQUENTIAL` も。Micro Focus の `BINARY SEQUENTIAL` はレコード順で、`RM"ANSI"` があれば行順です（HRLHLHDRMF01U904）。レベル 1 から 3 にはありません。`LINAGE`、長さが項目にあるレコード、宣言部分（ファイルのプログラムを囲むプログラムの `USE GLOBAL` のものも）、`EXTERNAL` ファイル、`INITIAL` プログラム中のファイルも。名前、FILE STATUS、RELATIVE KEY、レコードの長さが `LINKAGE SECTION` や `LOCAL-STORAGE SECTION` にあるもの、`OCCURS DEPENDING ON` によって移動するもの、またはポインタが示す位置にあるレコードの中にあるものも、インタプリタと同じく、使われるときに見つける |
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
| `EXEC SQL`。`PREPARE`、`EXECUTE`、カーソル、`DESCRIBE`、`SQLDA`、`WHENEVER` も | ✔ 入力の記述で。それが[返すもの](../../using/input/sql.md#sql)を持つ。`run --input` と同じ |
| `EXEC CICS` | ◐ 入力の記述で。`run --input` と同じ。新しいリンクレベルのプログラムが、まだ `COMMAREA` を持つ記憶域またはアドレスが渡された記憶域を持つ場合、`LINK` はサポートしていないものとして実行を終了させる（[native.md](../../translation/native.md) を参照）。`START` が開始するタスクは、`run` と同じく最初のタスクの後に来る。機能シップとコンテナのコードページは `run` と同じ。`CHARSET"EBCDIC"` では、文字が名前と CICS の設定するテキストだけのコマンドだけを EIB を EBCDIC にして実行し、記述だけが伝えるプログラムへの `LINK` と `XCTL` も実行して、その値を EBCDIC に変換して入れます。残りは拒否します（[CHARSET"EBCDIC"](../../execution/cics.md#charsetebcdic)） |
| DL/I | ◐ 入力の記述での `EXEC DLI`。`run --input` と同じ。PCB は最初のプログラムのパラメータとして。`CALL 'CBLTDLI'` と `CALL 'AIBTDLI'` も。その引数では[呼び出しが使うバイトだけ](../../using/input/README.md#一部だけ値を入れた-io-域)に値が必要。`ISRT` で `F` と `L` を一緒に使い、どちらが効くかをどのページも述べていないところは拒否します（`UDL005`） |
| `JSON GENERATE`、`JSON PARSE`、`XML GENERATE`、`XML PARSE` | ✔ `run` と同じ |
| オブジェクト指向 COBOL | ◐ Micro Focus の COBOL で書かれたクラス、クラスライブラリの Base と Behavior、`NIL` と空のオブジェクト参照が指す NilObject、CharacterArray、ByteArray、コレクションのクラス、組み込みデータのクラス、クラス拡張、クラスの `PROCEDURE DIVISION`（クラスオブジェクトのデータを設定する）、`WITH DATA`、そして SortedCollection、Callback、entryCallback、Filename、Base の "raiseException" を含む ExceptionManager（その並べ替えメソッド、メソッド、プログラム、例外ハンドラは実行時ライブラリが呼び出す）を含む、`run` と同じ。`run` と同じく拒否：`METHOD-ID` の `OBJECT` 段落の中の `STATIC`、`EXTENSION`、`REDEFINE`、`ASYNC`、および既定ではスーパークラスの `PRIVATE` メソッドと同じ名前のメソッド（[一覧](oo-micro-focus.md#メソッドと-invoke)、HRLHLHPDFX06）。実行時に拒否：Callback または entryCallback の "invoke" の `RETURNING` の後の、オブジェクト参照でないデータ項目。コンパイル時に拒否：`run` が実行する条件 `IS INSTANCE OF`（HRLHLHPDF60M）。IBM は ✘ |

Linux と Windows でテストしています。[native.md](../../translation/native.md#windows) を参照してください。Linux では、COBOL 85 テストスイートのうち、`IBM` の規則では 392 のプログラムすべてが、`GC` と `ISO:1985` の規則では 403 のうち 395 がコンパイルされます。除かれる 8 つは通信モジュールのもので、入力の記述を必要とします。それぞれが `cobaltite run` と同じ報告を出します。

## 比較の対象

| 対象 | 比較相手 | 結果 |
| --- | --- | --- |
| 構文木 | Java の Koopa、COBOL 85 テストスイートで | 記録した修正を除き同じ |
| `GC` の厳格モード | GnuCOBOL 3.2、その自身のテストスイートで | GnuCOBOL がコンパイルするプログラムのうち 7 つを指摘する |
| `GC` のレコードレイアウト | GnuCOBOL 3.2、ランダムなレコードの 12,266 項目 | 違いなし |
| 項目が使われる場所 | `cobc -Xref`、NIST スイートの 423 プログラム | 129,223 の参照のおよそ 97% が同じ；残りは抜き取りで確認 |
| `GC` でのプログラムの実行 | GnuCOBOL 3.2、算術、文字列、`SEARCH` を含むランダムな 179 プログラム | 出力 39,402 行、違いなし；GnuCOBOL の誤りは除く。[fuzz_cobc.rs](../../../../crates/cobaltite-interp/examples/fuzz_cobc.rs) を参照 |
| `GC` での索引ファイルと相対ファイル、`SORT` と `MERGE` | GnuCOBOL 3.2、そのために書いた 8 プログラム | 上で挙げた誤りと定義されていないものを除き同じ |
| `IBM` でのプログラムの実行 | `-std=ibm` 付きの GnuCOBOL 3.2、同じ種類のプログラム | 二つが同じ規則を持つところでは同じ；IBM のコンパイラとは比較していない |
| `ISO:1985`、`IBM`、`GC` でのプログラムの実行 | COBOL 85 テストスイート（NIST）、自己検査する 403、392、403 プログラム | すべて最後まで実行される。`ISO:1985` では 9,582 のテストが合格して失敗なし、`IBM` では 9,435 で失敗なし、`GC` では 9,546 で失敗 35（GnuCOBOL が規格と異なる動作をするところ）。`IBM` ではさらに 11 を除外（持っていないモジュールのため）；[詳細](#cobol-85-テストスイート) |
| Java への変換 | `cobaltite run`。算術と `MOVE` を含むランダムな 1,300 プログラム、`PERFORM` と `GO TO` を含む 1,900、レコード、`CALL`、ファイルを含む 200、入れ子プログラムと共有パラメータを含む 300、`OCCURS DEPENDING ON` を含む 300、長さの異なるレコードを含む 300；`GC` の規則で、商を含む 250、長さの異なるレコードを含む 150、キー付きファイルを含む 100、正確な結果を持たない関数を含む 8,900 の文（`IBM` でも 8,900）、それらに極端な値を与える 500、および算術、テキスト、制御の流れ、レコード、入れ子プログラムをそれぞれ約 100 | 同じ；`PERFORM` が戻る前に再び実行される場合は GnuCOBOL 3.2 と同じ |

構文のメッセージも比較している。“Incomplete parse” は Koopa と同じく、最後に一致したトークンの直後に出る。これは解析できなかったテキストより何行も前になることがある（例えば段落名の後のピリオド）。そのためコマンドラインはそのテキストの始まりも示し（“The text which could not be parsed starts at 9:5.”）、エディタと言語サーバはそこにエラーを示す。

### COBOL 85 テストスイート

スイートのプログラムはすべて最後まで実行され、失敗するテストはどれも理由とともに一覧にあります。

- `apps/cobaltite-cli/tests/nist.rs` がそれらを実行します。呼び出し方はその冒頭にあり、結果はその隣の `tests/nist` にある表にあります。
- `tests/nist/dialects.tsv` は、どのプログラムがどの方言のためのものかを示します。
- `tests/nist/failures.tsv` には、失敗しなければならない各テストとその理由があります。ドライバはこれを報告と比較します。失敗したのにそこにないテストはエラーであり、そこにあるのに失敗しないテストもエラーです。

| `--dialect` | プログラム | 合格したテスト | 失敗 |
| --- | --- | --- | --- |
| `ISO:1985` | 403 | 9,582 | 0 |
| `IBM` | 392 | 9,435 | 0 |
| `GC` | 403 | 9,546 | 35 |

`ISO:1985` はこのスイートが対象とする方言です。ほかの二つはコンパイラであり、規格と違う動作をすることがあります。

`IBM` では 11 のプログラムを除外します。Language Reference の付録 "Industry specifications" によれば、それらは IBM のコンパイラが持たないオプションのモジュールのためのものだからです。`cobaltite` はそれらを拒否します。

- 通信モジュールの 7 プログラム。
- デバッグモジュールのレベル 2 の 4 プログラム。そこでは `USE FOR DEBUGGING` が手続きだけでなく、項目（DB201A）、ファイル（DB202A、DB203A）、`CD`（DB205A）にも使われます。

`GC` で 35 のテストが失敗するのは、GnuCOBOL 3.2 が既定の構成ではそこで規格の求めることをせず、`GC` はその動作に従うことになっているからです。それでコンパイルしても同じテストが失敗します。`cobc -std=cobol85` では、セグメントに関する 31 は合格し、残りの 4 はやはり失敗します。

| テスト | 規格 | `cobc -std=default` と `GC` | 規則 |
| --- | --- | --- | --- |
| 31：SG102A 1、SG103A 3、SG201A 23、SG203A 4 | 番号が 50 以上のセグメントは、ほかのセグメントから制御が来るたびに最初の状態に戻る。`ALTER` で変えられた `GO TO` は元の行き先に戻る | `ALTER` が残した状態のままにする | `run.independent-segments` |
| 3：NC204M | `ACCEPT` は、項目（ここでは 200 文字）がいっぱいになるまで次の行を読み続ける | 1 行だけ読む。そのため次の二つのテストは、最初のテストのための行を受け取る | `run.accept` |
| 1：SM206A | `COPY` の `REPLACING` はデバッグ行の語にも及ぶ | その前にそのような行を注釈とみなす | なし：方言による |

[規格の本文](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf)では、一つ目は XVI-2 ページ、二つ目は VI-71 ページ、三つ目は XII-4 ページにあります。

## プラットフォーム

| | コマンドライン | デスクトップアプリケーション |
| --- | --- | --- |
| Windows 11、x64 | ✔ | ✔ |
| Linux | 未確認 | 未確認 |
| macOS | 未確認 | 未確認 |
