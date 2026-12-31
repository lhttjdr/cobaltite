# 指令が拒否されたとき（Micro Focus）

この文書は英語版 [`docs/using/directives.md`](../../using/directives.md) の翻訳です。正式なのは英語版です。

指令のために、設定したバージョンの指令にない値のために、省略値をマニュアルから決められない指令がないために、または使われるかもしれない指令ファイルがあるために Cobaltite がプログラムを拒否したとき、何を直し、何を設定するかを説明します。

次のことも説明します。

- 指令によって長さが変わるレコード：[`DIALECT"ACU"` での `COMP-1` の集団項目](#dialectacu-での-comp-1-の集団項目)
- [`FDCLEAR` での `WRITE` の後のレコード](#fdclear-での-write-の後のレコード)
- [単独の行にある `READY TRACE.`](#単独の行にある-ready-tracereset-traceenter) で終わる `IF`

[`$IF` と `>>IF` の条件](#if-と-if-の条件)についても説明します。マニュアルのとおりの分岐を取るか、拒否します。

関連：[指令の効果](../dialects/compatibility/option-effects.md) · [バージョンごとの違い](../dialects/dialect-versions.md) · [Micro Focus の指令](input/README.md#micro-focus-の指令) · [文書の目次](../README.md#文書の目次)

**プログラムは実行の前に拒否され、何も実行されません。** コード [`UDI007`](#dbcs-のない-pic-n-と-pic-g)、[`UDI073` または `UDI074`](#後のバージョンで加わった値) の付いたメッセージは受け入れることができ、プログラムは警告付きで実行されます。[`INDD` と `OUTDD`](#メインフレーム方言) のファイルの `UDI030`、`UDI078`、`UDI079` も受け入れることができ、このうち後の 2 つはプログラムの実行中に初めて出ます。同じく実行中に出る [`UDI084`](#nativeebcdic-での文字の順序) も受け入れることができます。ほかの場合は、`--unspecified` のどのレベルでも受け入れられません。マニュアルに定めがあるか、結果を述べたページがないか（[メインフレーム方言](#メインフレーム方言)）、使うファイルを利用者が選ぶもの（[複数のフォルダ](#複数のフォルダがある-cobdir)、[バージョン](#cobol-dir-and-cobopt-by-version)、[`directives.mf`](#directives-mf)）だからです。

## メッセージから対処へ

| メッセージの内容 | 理由 | 対処 |
| --- | --- | --- |
| `…, a boolean data item after the variable-length table … in the same record, which ODOSLIDE does not allow` | `ODOSLIDE` では表の後の項目が動きますが、ブール項目は動かせません | [ブール項目を別のレコードにする](#odoslide-とブール項目) |
| `…, which is after the variable-length table … in the same record, as that holds the boolean data item …, which ODOSLIDE does not allow` | 表そのものにブール項目があります | [表の後のものを別のレコードにする](#odoslide-とブール項目) |
| `…, a variable-length table after the boolean data item … in the same record, which ODOSLIDE does not allow` | 5.0 からは、表をブール項目の後に置くこともできません | [ブール項目を別のレコードにする](#odoslide-とブール項目) |
| `not supported: the option SSRANGE"3", which came with Visual COBOL and Enterprise Developer 3.0 …` | 設定したバージョンが 3.0 より前です | [バージョンを設定するか、値を外す](#後のバージョンで加わった値) |
| `not supported: the option SSRANGE"2", as the list of values of SSRANGE up to 2.3 Update 2 has only 1 … (UDI073 …` | 設定したバージョンにその値があるかどうかを述べるページがありません | [バージョンを設定するか、値を外すか、`UDI073` を受け入れる](#後のバージョンで加わった値) |
| `not supported: the option COMP-6"3", as the page of COMP-6 up to 4.0 has only 1 and 2 … (UDI074 …` | 設定したバージョンにその値があるかどうかを述べるページがありません | [バージョンを設定するか、指令を外すか、`UDI074` を受け入れる](#後のバージョンで加わった値) |
| `… on UNIX the page of DBCS gives NODBCS as the default … give DBCS or NODBCS in the program … (UDI007 …` | UNIX 向けのプログラムに `PIC N`、`PIC G` または DBCS 定数があり、`DBCS` も `NODBCS` もありません | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… the page of DBCS of … gives NODBCS as the default on every platform … give DBCS or NODBCS in the program … (UDI007 …` | 2.1 から 4.0、またはレベル 8 から 10 で同じ場合です。Windows でも同じです。Windows のレベル 11 も同じです | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… the default of DBCS is DBCS"3" on Windows and NODBCS on UNIX …, and the rules do not tell the platform …` | 同じ場合で、どのシステム向けのプログラムかが Cobaltite に伝えられていません | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g)か、[プラットフォームを設定する](copybooks.md#プラットフォームを設定する) |
| `… DBCS"3" is not the default up to level 7 … give DBCS or NODBCS in the program, DBCS"3" if it is to have PIC N, PIC G and DBCS literals` | レベル 7 までのバージョンで同じ場合です。Windows でも同じです | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… NODBCS is in effect, the default on UNIX at level 11 … give DBCS"3" in the program` | UNIX 向けの Server Express 2.0 または 2.2 で同じ場合です。そこでの省略値は `NODBCS` です | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… at level 11 NODBCS is the default on UNIX …, and the rules do not tell the platform: give DBCS"3" in the program …` | レベル 11 で同じ場合で、どのシステム向けのプログラムかが Cobaltite に伝えられていません。`DBCS"3"` はどちらのシステムでも省略値ではありません | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobol.dir is looked for in each of them …` | `COBDIR` がリストで、そのフォルダのどれかに `etc/cobol.dir` があります | [ファイルを現在のフォルダに置くか、`COBDIR` を 1 つのフォルダにする](#複数のフォルダがある-cobdir) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobopt is looked for in each of them …` | UNIX 向けで、`etc/cobopt` について同じ場合です | [`COBDIR` を 1 つのフォルダにする](#複数のフォルダがある-cobdir) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether the file of directives … is looked for in each of them …` | `USE` または `DIRECTIVES` の指すファイルが、リストのフォルダにしかありません | [ファイルを現在のフォルダに置くか、完全なパスを書く](#複数のフォルダがある-cobdir) |
| `not supported: … is there, but no version of Micro Focus is set, and up to 2.2 Update 1 the compiler looks for cobol.dir in the folder of COBDIR itself, later in its folder etc …` | `cobol.dir` が、古いコンパイラーの探す `COBDIR` のフォルダそのものにあり、バージョンの設定がありません | [バージョンを設定する](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version looks for cobol.dir in the folder of COBDIR itself or in its folder etc: …` | 設定したバージョンのマニュアルが見つかっていません | [ファイルを現在のフォルダに置く](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but the page of 2.3 tells that cobol.dir is looked for in the folder of COBDIR itself, but those of 2.2 Update 2 and 2.3 Update 1 in its folder etc …` | `MF:VC-2.3` を設定していて、`etc` に `cobol.dir` があります | [使われるファイルを現在のフォルダに置く](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no version of Micro Focus is set, and COBOL 3.2 reads cobopt in the folder of COBDIR itself, Server Express 4.0 SP2 and later ones in its folder etc …` | UNIX 向けで、`cobopt` が `COBDIR` のフォルダそのものにあり、バージョンの設定がありません | [バージョンを設定する](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version reads cobopt in the folder of COBDIR itself or in its folder etc: …` | UNIX 向けで、設定したバージョンのマニュアルが見つかっていません | [ファイルを `COBOPT` で指定する](#cobol-dir-and-cobopt-by-version) |
| `not supported: … gives directives for …, but neither it nor one in a folder above is marked @root …` | `directives.mf` にソースのための指令があり、上のフォルダまでのどのファイルにも `@root` がありません | [いちばん上のファイルに `@root` を書く](#directives-mf) |
| `not supported: …directives.mf, line …: …, or give the directives with --directives, …` | `directives.mf` の行がソースに効き、その意味を述べるページがありません | [メッセージのとおりに書き換える](#directives-mf) |
| `directives.mf gives … other directives than …: they are taken once for all the sources given …` | 一緒に与えたソースが別々のパターンに合います | [別々に与えるか、プロジェクトにする](#directives-mf) |
| `not supported: … has the line …, but …, and no page tells what cob makes of that …` | コピーブックを COBCPY で探すことになり、`cobopt` か `COBOPT` の最後の行 `set COBCPY=…` に `$`、引用符、空白、2 つ目の変数のどれかがあります | [フォルダそのものを、1 行に 1 つの変数で書く](#cobol-dir-and-cobopt-by-version) |
| `not supported: … has the line …, and no page tells whether cob, which has read its files by then, reads others by the new value …` | `cobopt` の行が `COBDIR` か `COBOPT` を設定しています | [その行を外し、環境で設定する](#cobol-dir-and-cobopt-by-version) |
| `The environment variable COBOPT names a file with options of cob, …, which is not there …` | `COBOPT` がパスで、そのファイルがありません | [`COBOPT` を直す](#cobol-dir-and-cobopt-by-version) |
| `warning: … has the line …, so the folders of COBCPY are …, not those of …` | `cobopt` か `COBOPT` が COBCPY に設定するフォルダが `--cobcpy` や `cobaltite.toml` のものと違い、その行が有効です | [どちらかを外す](#cobol-dir-and-cobopt-by-version) |
| `not supported: the option COPYPATH…, with a : in its list, which parts the folders on UNIX alone …` | コロンが `COPYPATH` のフォルダを区切るのは、UNIX 向けで 10.0 以降のときだけです | [フォルダの間に `;` を書く](../dialects/compatibility/sources.md#cobcpy-と-copypath)か、[プラットフォームを設定する](copybooks.md#プラットフォームを設定する) |
| `not supported: DISPLAY without UPON with OUTDD"SYSOUT 121 R", with which it writes to a file … (UDI030 …` | `DIALECT"ENTCOBOL"` などのメインフレーム方言は `OUTDD` を設定する。そのため `DISPLAY` は端末ではなくファイルに書く。設定されるレコードの並びを述べるマニュアルはない | [`DIALECT` の後に `NOOUTDD`、またはテキスト行の `OUTDD` を書く](#メインフレーム方言) |
| `not supported: ACCEPT AMOUNT at the end of the file SYSIN, which it reads by INDD … (UDI078 …`、または `opening SYSIN …` | `DIALECT"ENTCOBOL"` などのメインフレーム方言は `INDD` を設定する。そのため `ACCEPT` は端末ではなくファイル `SYSIN` を読む。そのファイルがないか、もうレコードがない | [ファイルを用意するか、`DIALECT` の後に `NOINDD` を書く](#メインフレーム方言) |
| `not supported: a program with parameters with STICKY-LINKAGE without a value, which DIALECT"COBOL370" of this release sets … (UDI075 …` | 2.1 から 2.2 Update 1 では、一部のメインフレーム方言が値のない `STICKY-LINKAGE` を設定する | [`DIALECT` の後に `STICKY-LINKAGE"1"` か `"2"` を書く](#メインフレーム方言) |
| `not supported: …, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC …` | `LEVEL78-PREC` のもとで `AND` と `+` のどちらが先かを述べたページがない | [先に計算する部分を括弧で囲む](#level78-prec-とレベル-78-の演算子) |
| `a subscript of … is …: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too …` | プログラムに `NOBOUND` か、それを設定する指令があり、添え字が表の外を指す | [添え字を直すか、指令の働きを見る](table-bounds.md) |
| `not supported: opening …, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3" …` | `IDXFORMAT` か `FILETYPE` が `SELECT` と `OPEN` の間にある | [`SELECT` の前で設定する](#プログラムの途中の指令) |
| `not supported: opening …, an indexed file, whose SELECT has KEYCHECK and this statement NOKEYCHECK …` | `KEYCHECK` か `NOKEYCHECK` が `SELECT` とファイルを開く文の間にある | [`SELECT` の前で設定する](#プログラムの途中の指令) |
| `not supported: … with SWITCH-TYPE"2", as … is used with SWITCH-TYPE"1": a program has one kind of switches here …` | 別の値の `SWITCH-TYPE` の前と後ろの両方にスイッチを使う文がある。ここではプログラムのスイッチは一種類 | [そのような最初の文より前か、最後の文より後ろに置く](#プログラムの途中の指令) |
| `not supported: the option …, which is not before the first line of COBOL code …` | その指令は、何も変えないものでも、`IDENTIFICATION DIVISION` の前に書く必要がある | [行を移すか、削除する](#プログラムの途中の指令) |
| `not supported: the option …, which is not before a program: its page lets it be in any $SET …` | ここでは `CASE`、`FLAG`、`FLAGAS`、`SAA`、`OOCTRL`、`P64` はプログラム全体で一つの値。設定を変えない指令は受け入れられ、例えば `CASE` が既定（UNIX でレベル 16 以降、[プログラム名](program-names.md#the-default-on-unix)）のプログラム内の `$SET CASE` | プログラム全体のためのものなら、[プログラムの前で設定する](#プログラムの途中の指令)。UNIX でレベル 16 以降に `CASE` が既定のときは、プログラムの前か外で設定した `NOCASE` が既定より優先される |
| `not supported: …, a COMP-6 item of 11 digits or more with COMP-6"1" …` | そのような項目の前には空のバイトがあり、表やファイルのレコードで、またはその項目がほかの種類の項目を再定義するときに、それを数えるかを述べるページがない | データがパック 10 進数なら `COMP-6"1"` を外す。そうでなければ項目を集団に入れる：`05 T OCCURS 2.` とその中の `10 A PIC 9(11) COMP-6.` |
| `not supported: …, with SYNCHRONIZED and MFSYNC"4", as its page has only the boundaries of items of 2, 4 and 8 bytes …` | `SYNC` のある項目が 3 バイトなど別の大きさである | 項目を 2、4、8 バイトにするか、`SYNC` を外す。`NOMFSYNC` はすべての項目に同じ効果がある |
| `not supported: …, with SYNCHRONIZED and ACUSYNC, … (UDI081 …` | `ACUSYNC` では、8 バイトを超える項目の境界も、`MFSYNC` の値がより小さいときの境界も、その境界の上にない項目を再定義するときの場所も、述べるページがない | [`MFSYNC"8"` を書くか、埋め草を項目として書く](#acusync-での-sync) |
| `not supported: … as a number here, as … (UDI083 …` | `b""` リテラルは既定では数で、何桁あるかを述べるページがない | [`BINLIT"BOOLEAN"` を書くか、先に数字項目に転記する](#2-進リテラルと-binlit) |
| `not supported: the order of … and … with NATIVE"EBCDIC", as no page gives … one place … (UDI084 …` | EBCDIC の順序に位置のない文字（`[` や漢字など）が比較や整列の結果を決める | [`UDI084` を受け入れるか、ASCII の順序にする](#nativeebcdic-での文字の順序) |
| `not supported: the order of characters of …, which is …, with NATIVE"EBCDIC": only STANDARD-1, STANDARD-2 and ASCII are done with it so far; …` | `NATIVE"EBCDIC"` とともに、符号系が文字の順序を決めるか、`CODE-SET` で使われる | [メッセージのとおりに直す](#nativeebcdic-での文字の順序) |
| `not supported: the … with NATIVE"EBCDIC", as its … goes by the native order …` | クラスに `THRU` か番号がある、または記号文字に `IN` がない | [文字を並べて書くか、ASCII での番号を書く](#nativeebcdic-での文字の順序) |
| `the special register CURRENT-DATE is "valid only as the sending area of a MOVE statement" …` | レジスタが `MOVE` の送り出し側ではない | [項目に転記し、その項目を使う](#特殊レジスタ-current-date) |
| `not supported: the special register CURRENT-DATE with the directive CURRENT-DATE"MMDDYYYY" … (UDI082 …` | Server Express 2.0 と 2.2 の年は 4 桁で、その 8 文字を述べるページがない | [`FUNCTION CURRENT-DATE` を使う](#特殊レジスタ-current-date) |
| `not supported: CALL of …, the word of PROGRAM-ID which IDENTIFIERLEN"30" cuts to … (UDI080 …` | `PROGRAM-ID` の語が有効な長さより長く、切り詰められる。定数や項目の内容は切り詰められない | [切り詰めた名前でプログラムを呼ぶ](#identifierlen-より長い名前) |
| `not supported: the word …, of which only … count with IDENTIFIERLEN"…": the last of them is within a character …` | 漢字のような複数バイトの文字を含む名前が有効な長さより長く、境目が文字の途中にある | [名前を短くするか、`IDENTIFIERLEN` を大きくする](#identifierlen-より長い名前) |

## ODOSLIDE とブール項目

**対象になるのは、`ODOSLIDE` を使い、可変長テーブル（`OCCURS … DEPENDING ON`）とブール項目（`PIC 1`）の両方があるレコードを持つプログラムです。** 省略値のとおり `ODOSLIDE` がなければ、このようなレコードは受け付けます。次のプログラムは拒否されます：

```cobol
      $SET ODOSLIDE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.
          05 IS-PAID PIC 1.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF FLAGS.cbl
```

```
not supported: IS-PAID, a boolean data item after the variable-length table ITEM-CODE in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)
```

- **どのバージョンでも使える対処：** ブール項目をそのレコードから出し、別のレコードにします：

```cobol
       01 PAID-REC.
          05 IS-PAID PIC 1.
```

- **4.0 まで**は、同じレコードの表の前にブール項目を置くこともできます。5.0 からと、バージョンのない `MF` では、これも拒否されます。
- **`ODOSLIDE` を使わない：** 表の後の項目が動く必要のないプログラムなら、指令を外すか、次のように書きます：

```
      $SET NOODOSLIDE
```

  各項目は、要素の数が最大のときの位置にとどまります。レコードの配置が変わるので、レコードをファイルに書く場合や、短いレコードを想定するプログラムに渡す場合は、この方法を使わないでください。

## 可変長テーブルの後にある個数の項目

**`DEPENDING ON` の後の項目は、位置が固定でなければなりません。同じレコードの別の可変長テーブルの後にも、自分のテーブルの先頭からレコードの終わりまでの間にも置けません。** 次のプログラムは動きますが、`check` がこれを知らせます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOTES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ITEMS-USED PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE PIC X OCCURS 1 TO 3 DEPENDING ON ITEMS-USED.
          05 NOTES-USED PIC 9 VALUE 1.
          05 NOTE-CODE PIC X OCCURS 1 TO 4 DEPENDING ON NOTES-USED.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite check --dialect MF NOTES.cbl
```

```
uncertain: NOTES-USED, a number of occurrences, must not follow ITEM-CODE, which has an OCCURS DEPENDING ON itself (HRLHLHPDF40F, general rule 3)
```

- **`ODOSLIDE` がないとき**（省略値）、この項目は動きません。プログラムは実行され、`check` の終了コードはこのメッセージがないときと同じです。
- **`ODOSLIDE` があるとき**（`ODOOSVS` による場合も）、この項目は前にある要素の数に応じて動きます。どの文もそのテーブルを使わなくても、プログラムは実行の前に同じ文で拒否されます。以前はこのようなプログラムが動くことがあり、値のある位置とは別の位置を読むため、`NOTES-USED` が `1` ではなく空白と表示されました。
- **個数の項目が自分のテーブルの後にある場合**は、文が異なります。例：`NOTES-USED, the number of occurrences of NOTE-CODE, must not be between the start of NOTE-CODE and the end of its record (HRLHLHPDF40F, data-name-1 of OCCURS)`。扱いは同じです。
- **対処：** 個数の項目を、レコードの最初の可変長テーブルより前に移すか、別のレコードに置きます。前者ではレコードの配置が変わるので、そのレコードを使うファイルとプログラムも直してください。

## 後のバージョンで加わった値

**対象になるのは、値が加わったバージョンより前のバージョンを設定している場合です。** バージョンのない `dialect = "mf"` や `--dialect MF` は、この表の値をすべて受け付けます。

| 値 | 受け付けるバージョン | それより前のバージョン |
| --- | --- | --- |
| `SSRANGE"3"` | これが加わった 3.0（レベル 19）から | 拒否 |
| `SSRANGE"2"` | 3.0（レベル 19）から | 拒否、または `UDI073` として受け入れ |
| `COMP-6"3"` | 2.2 Update 2 から、およびレベル 18 | 拒否、または `UDI074` として受け入れ |
| `FP-ROUNDING"COBOL370"` | 5.0（レベル 20）から | 拒否：4.0 までの名前は `"COB370"` |
| `FP-ROUNDING"ISO2002"` | 2.2 Update 2（レベル 18）から | 拒否：指令を外してください。効果は同じです |
| `FP-ROUNDING"ENTCOBOL"`、`"MVS"`、`"OS390"` | レベル 12 から | 拒否：`"VSC2"` と書いてください。丸め方は同じです |

`SSRANGE"3"` が加わったのは 2.3 Update 2 より後なので、次のプログラムは拒否されます：

```cobol
      $SET SSRANGE"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(5) VALUE "abcde".
       01 L PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           DISPLAY X(1:L)
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-2.3-U2 PART.cbl
```

- **お使いのコンパイラーがその値を受け付けるなら、** 設定したバージョンが低すぎます。使っているバージョンを `cobaltite.toml` またはコマンドラインで設定してください：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-3.0"
rules = ["MF"]
```

```
cobaltite run --project . PART.cbl
cobaltite run --dialect MF:VC-3.0 --rules MF PART.cbl
```

  `rules = ["MF"]` と `--rules MF` は、記憶域の規則としてこの方言のものを指定します。記憶域のページを読んでいないバージョン（3.0、4.0、5.0 など）では、`run` がこの指定を求めます。

- **バージョンが正しく、値が `"3"` なら、** そのコンパイラーにその値はありません。値を外してください：

```
      $SET SSRANGE
```

  実行時に長さ 0 を許すのは `SSRANGE"3"` だけで、ほかの値ではプログラムがそこで止まります。値ごとのほかの検査：[SSRANGE](#ssrange)。Micro Focus では、添字の中の関数の引数が `LINKAGE` の項目の後ろまで続く部分で、文がそれを変えるかもしれないときも止まります：[書き方](move-subscripts.md#a-part-behind-the-end-of-its-item)。
- **それより前のバージョンの `SSRANGE"2"` と `COMP-6"3"`** については、コンパイラーにその値があるかどうかを述べるページがありません。Cobaltite では `SSRANGE"2"` は 3.0 以降と同じ動作で、`COMP-6"3"` は 2.2 Update 2 と同じく、符号のないパック 10 進数として扱います。値または指令を外すか、一つのコマンドまたはプロジェクト全体で点を受け入れてください：

```
cobaltite run --dialect MF:VC-2.3-U2 --unspecified UDI073=unguaranteed PART.cbl
```

```toml
[unspecified]
rules = { UDI073 = "unguaranteed", UDI074 = "unguaranteed" }
```

  点を受け入れた場合、そのバージョンの Micro Focus コンパイラーがその値を受け付けるという保証はありません。

**`FP-ROUNDING"COB370"` を受け付けるのは、レベル 11 から 4.0 までだけです。** 5.0 以降と、バージョンのない場合は拒否します。指令のページの値が `"COBOL370"` に変わっているためです（HRCDRHCDIR8R）。次のプログラムは拒否されます：

```cobol
      $SET FP-ROUNDING"COB370"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROUND.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           COMPUTE N = +7.6E0
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF ROUND.cbl
```

- **5.0 以降を使っているなら、** `FP-ROUNDING"COBOL370"` と書いてください。プログラムは `008` を表示します。
- **2.1 から 4.0 を使っているなら、** 名前はそのままで、`--dialect MF:VC-4.0 --rules MF` のようにバージョンを設定してください。結果は同じです。

## SSRANGE

**Micro Focus では、`L(1:N)` は連絡節の項目 `L` を越えて、引数のレベル 01 の終わりまで届きます。** 旧結果：項目の終わりで実行が終わります。新結果：プログラムはその後ろのバイトを使って続きます。対象は、呼び出し側が渡すより短くパラメーターを記述した、呼ばれるプログラムです。マニュアルの例もそうしています（HRLHLHEXAM04）：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
          05 CODE-1 PIC X VALUE "A".
          05 NAME-1 PIC X(6) VALUE "TANAKA".
       01 N PIC 9(4) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           CALL "SHOW" USING CUSTOMER N
           STOP RUN.
       END PROGRAM PARTS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 FIRST-BYTE PIC X.
       01 N PIC 9(4) COMP-5.
       PROCEDURE DIVISION USING FIRST-BYTE N.
           DISPLAY FIRST-BYTE(1:N)
           EXIT PROGRAM.
       END PROGRAM SHOW.
```

```
cobaltite run --dialect MF PARTS.cbl
```

```
ATANAKA
```

- **旧結果にするには、** `SSRANGE"2"` または `"3"` を指定してください（HRCDRHCDIR6Q）：

```
      $SET SSRANGE"2"
```

```
FIRST-BYTE(1:7) is not within its 1 characters
```

- **引数のレベル 01 を越えると実行が終わります。** その前には何も読み書きしません。`N` が 8 のとき：

```
FIRST-BYTE goes up to byte 8, but the program was called with something of 7 bytes
```

- **値のない `SSRANGE`** は、3.0 から `"2"` と同じく終わりを検査します。それより前は `"1"` と同じで、開始位置と長さが正かどうかだけを検査します。
- **リテラル**、たとえば `FIRST-BYTE(1:7)` は警告（`DAT014`）です（旧結果：エラー）。エラーになるのは `SSRANGE"2"` か `"3"` のときだけです。
- **ほかの節の項目と、手続きの節のパラメーター**（`P SECTION (REFERENCE H AS TD)`）では、項目の終わりで実行が終わります。ほかの方言も同じです。
- **見出しの `RETURNING` の項目**は、`CALL` の `RETURNING` の後の項目そのものです（HRLHLHDPF602）。そのため、その部分参照は後者のあるレコードの中まで届きます。旧結果：`RESULT(1:7) is not within its 1 characters` で実行が終わります。新結果（`run`、コンパイルしたプログラム、Java とも同じ）：プログラムがレコードを埋めます。ここでも `SSRANGE"2"` で旧結果になります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
          05 CODE-1 PIC X VALUE "A".
          05 NAME-1 PIC X(6) VALUE "TANAKA".
       01 N PIC 9(4) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           CALL "FILLS" USING N RETURNING CODE-1
           DISPLAY CUSTOMER
           STOP RUN.
       END PROGRAM GETS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILLS.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4) COMP-5.
       01 RESULT PIC X.
       PROCEDURE DIVISION USING N RETURNING RESULT.
           MOVE "BSUZUKI" TO RESULT(1:N)
           EXIT PROGRAM.
       END PROGRAM FILLS.
```

```
cobaltite run --dialect MF GETS.cbl
```

```
BSUZUKI
```

- **`CALL … USING BY CONTENT L(1:N)`**：`N` がデータ項目のとき、コピーは最大でもその項目のバイト数で、項目を越える部分では実行が終わります。定数なら、コピーはその部分と同じ長さです。
- **`cobaltite java`：** 呼ばれるプログラムは、呼び出し側と一緒に変換してください。単独では項目と同じ長さのコピーを受け取り、部分参照はそこで止まります。まだ対応していません。このような部分を引数として渡し、その後ろにあるバイト数が受け取る側のパラメーターより少ないときは、`CALL` で実行が終わります。
- **`cobaltite analyze`** は、そのような文、記憶域を渡す文（`CALL` など）、その記憶域のほかの項目の `unknown` に `linkage-memory` を書きます。`check` と `lint` は、[これらの項目への指摘](unused-values.md#指摘に付く語句プログラムに渡した記憶域)に、どこから届くことがあるかを加えます。

## 複数のフォルダがある COBDIR

**`COBDIR` がフォルダのリストで、そのどれかに指令ファイルがあり、そのファイルが使われることになる場合、コマンドは拒否されます。** フォルダの区切りは `:` または `;` です。対象のファイルは `etc/cobol.dir`、UNIX では `etc/cobopt`、それに `USE` と `DIRECTIVES` の指すファイルです。Micro Focus のページはこれらについて 1 つのフォルダしか述べていないので、お使いのコンパイラーがそのファイルを読むかどうかは Cobaltite にはわかりません。指令のないファイルは使われません。空のファイル、注記だけのファイル、`set COBPATH=…` や `cobextn: …` のような行だけの `cobopt` がそうです。使われるファイルがリストのどのフォルダにもなければ、何も変わりません。

ファイル `/opt/app/etc/cobol.dir` があると、このプログラムは拒否されます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
export COBDIR=/opt/cobol:/opt/app
cobaltite run --dialect MF HELLO.cbl
```

```
not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/cobol.dir, but no page tells whether cobol.dir is looked for in each of them
```

- **`cobol.dir` をコンパイラーが読んでいるなら、** 現在のフォルダにコピーします。`--project` のときはプロジェクトのフォルダです。最初にそこを探すので、`COBDIR` はそのままでかまいません：

```
cp /opt/app/etc/cobol.dir .
```

- **`cobol.dir` をコンパイラーが読んでいないなら、** `NOCOBOLDIR` を与えます。コマンド行に書くか、`cobaltite.toml` の `[source]` の下に `directives = ["NOCOBOLDIR"]` と書きます：

```
cobaltite run --dialect MF --directives NOCOBOLDIR HELLO.cbl
```

- **`cobopt`：** Cobaltite に対しては、`COBDIR` を、コンパイラーが `etc/cobopt` を読んでいる 1 つのフォルダにします。ほかのフォルダは探さなくなるので、そのどれかの `cobol.dir` や `cobsql.dir` をコンパイラーが読んでいるなら、先に上のように現在のフォルダにコピーします：

```
export COBDIR=/opt/app
```

- **`USE` または `DIRECTIVES` の指すファイル：** 現在のフォルダに置くか、完全なパスを書きます。

<a id="cobol-dir-and-cobopt-by-version"></a>
## バージョンごとの cobol.dir と cobopt

**`COBDIR` のどのフォルダの `cobol.dir` が使われるかはバージョンによるので、コンパイルに使うバージョンを設定してください。** 現在のフォルダがいつも先です。

| バージョン | `cobol.dir` | `cobopt`（UNIX） |
| --- | --- | --- |
| COBOL 3.2 | `$COBDIR` | `$COBDIR` |
| Server Express 4.0 SP2 ～ 5.1、2.1、2.2、2.2 Update 1、2.3 | `$COBDIR` | `$COBDIR/etc` |
| 2.2 Update 2、2.3 Update 1 以降 | `$COBDIR/etc` | `$COBDIR/etc` |
| 2.1 より前のほかのバージョン | ページが見つからず、どちらにあっても拒否します | Server Express 4.0 SP1 までは同じ |

バージョンの設定がなければ最新のものとして扱い、もう一方の場所にあるファイルは拒否します。`MF:VC-2.3` では、`$COBDIR/etc` の `cobol.dir` も拒否します。2.3 の前と後のバージョンがそこを探すためです。ファイル `/opt/microfocus/cobol.dir` があると、次のコマンドは拒否されます：

```
export COBDIR=/opt/microfocus
cobaltite run --dialect MF HELLO.cbl
```

- **バージョンを設定します。** ここでは Server Express 5.0 です。`cobaltite.toml` では `[source]` の下に `dialect = "MF:SX-5.0"` と `rules = ["MF"]` を書きます：

```
cobaltite run --dialect MF:SX-5.0 --rules MF HELLO.cbl
```

- **`MF:VC-2.3` と、ページが見つかっていないバージョンでは、** コンパイラーが読んでいる `cobol.dir` を現在のフォルダに置きます。`--project` のときはプロジェクトのフォルダです。`NOCOBOLDIR` を与えるのは、どれも読んでいないときだけです。その場合、どちらのファイルも読みません。
- **ページが見つかっていないバージョンの `cobopt` では、** まず、コンパイラーが読んでいる `cobol.dir` と `cobsql.dir` を現在のフォルダに置きます。元の `COBDIR` ではもう探さなくなるためです。次に、コンパイラーが `cobopt` を読んでいるなら `COBOPT` をそのパスにし、`COBDIR` をこれらのファイルのないフォルダにします。`COBOPT` にすでにオプションがあれば、そのファイルのコピーの終わりに書き、コピーのほうを指定します。ここの `unix.toml` は [UNIX 用の規則ファイル](#dbcs-のない-pic-n-と-pic-g)です：

```
export COBOPT=/opt/microfocus/cobopt
export COBDIR=/opt/empty
cobaltite run --dialect MF:SX-2.2 --rules unix.toml HELLO.cbl
```

`COBOPT` は、`-C TRUNC` のようなオプションか、そのようなオプションのあるファイルのパス（現在のフォルダから見たもの。例：`COBOPT=temp/options`）です。そのファイルがなければ、Cobaltite はそう伝え、何も実行しません。

**`cobopt` または `COBOPT` の行 `set COBCPY=…` は、UNIX では COBCPY のフォルダになります。** `cob` がコンパイラーのためにこの変数を設定するので、`--cobcpy` と `cobaltite.toml` の `cobcpy` の代わりになります。フォルダが違うときは警告が出ます。このような行の最後のものが有効です：

```
set COBCPY=/u/app/copy:/u/shared/copy
```

- フォルダそのものを、1 行に 1 つの変数で書いてください。`$HOME`、引用符、空白、2 つ目の変数のある行は、`cob` がどう扱うかを述べるページがないので拒否されます。`COPY` が止まるのは、COBCPY より前のフォルダのどれにもコピーブックがないときだけです。`COPYPATH` か `COPYSEARCH"RM"` があるとき、または後の行が COBCPY を設定するときは止まりません。
  - 2.1 より前のバージョンと `COPYSEARCH"RM-EXPANDED"` では、最初のフォルダにあるときだけ止まりません。最初のフォルダはプログラムのフォルダで、`COPYSEARCH"RM-EXPANDED"` では現在のフォルダです。`-I` や `paths` のコピーブックもこのときは拒否されます。それらが COBCPY より前かどうかを述べるページがないためです。
  - このような行のフォルダに何があるかは、Cobaltite にはわかりません。それより前のフォルダに `CUSTREC.cpy` があり、そのフォルダに `CUSTREC.cbl` があっても、メッセージなしに前者を使います。フォルダがわかっていれば、この 2 つは拒否されます。確かめるには、フォルダそのものを書いてください。
- シェルで `COBOPT` を設定するときは、`export COBOPT="set COBCPY=$HOME/copy"` のように二重引用符を使ってください。シェルが `$HOME` の値に置き換えます。一重引用符では `$` がそのまま残り、その行は拒否されます。
- `COBDIR` または `COBOPT` を設定する行は、環境の値と同じでなければ拒否されます。その行を外し、変数を環境で設定してください。`$`、引用符、空白のある値は常に拒否されます。
- ここで設定した変数は、`USE"$name"` や `directives.mf` がその名前を使うときにも効きます。`COBPATH` や `LANG` などほかの変数は、Cobaltite では何も変えません。

<a id="directives-mf"></a>
## directives.mf

**Cobaltite は `directives.mf` を、9.0 以降の Visual COBOL と Enterprise Developer と同じように読みます。** その指令は `cobol.dir` の後、`cobopt` と `--directives` の前に効きます。9.0 より前のバージョンは読みません。バージョンのない `MF` は読みます。次のファイルは、拡張子が `.cbl` のすべてのソースに `TRUNC` を与えます：

```
@root
[*.cbl]
trunc
```

- **フォルダ：** 現在のフォルダ（`--project` ではプロジェクトのフォルダ）と、その上のフォルダで `@root` のあるファイルまでです。ソースのあるフォルダは関係ありません。いちばん上のファイルの指令が先に来るので、現在のフォルダに近いものが優先します。
- **パターン：** `.editorconfig` と同じ書き方で、拡張子が必要です。ファイル名の大文字と小文字は区別します。`[*.cbl]` は下のすべてのフォルダで合い、`[sql/*.cbl]` はそのファイルの隣の `sql` の中でだけ合います。指令は 1 行に 1 つです。
- **変数：** `${root.dir}`、`${directives.dir}`、`${source.path}`、`${source.dir}`、`${source.basename}`、`${source.name}`、`${source.ext}`、`${env.NAME}`、`${os.ds}`、`${os.ps}`。`copypath(${root.dir}cpy)` のように、フォルダの終わりには区切り文字があります。最後の 2 つにはプラットフォームが必要です（[プラットフォームを設定する](copybooks.md#プラットフォームを設定する)）。
- **1 つのコマンドに複数のソースを与えるとき** は、指令が同じでなければなりません。ほかのものは別々に与えるか、ソースごとに指令を持てるプロジェクトにしてください。

**構成**（11.0 以降と、バージョンのない `MF`）は、最後の `directives.mf` のフォルダにあるファイル `directives.NAME.mf` です。`MFCROW_CONFIG` が `debug` や `debug,64` のように名前を挙げると、`directives.mf` の後に効きます。複数あるときは最初の名前が優先します。名前の間はコンマだけで、空白は入れません。例えばファイル `directives.debug.mf`：

```
[*.cbl]
constant DEBUG (1)
```

```
export MFCROW_CONFIG=debug
cobaltite run --dialect MF HELLO.cbl
```

**コンパイラーの動作を述べるページがないところでは、コマンドは拒否されます。ただし、ソースに影響するときだけです。** メッセージはファイルと行、代わりに書くものを示します：

| ファイルの中 | 書くもの |
| --- | --- |
| 上のフォルダまでのどのファイルにも `@root` がない | いちばん上のファイルの最初の行に `@root` |
| パターンの後の `@root` | 最初の行に `@root` |
| `@other` や `@ROOT` のような、`@` の付いたほかの語 | 取り除くか、`@root` と書く |
| 最初のパターンより前の指令 | その上に `[*.cbl]` のようなパターン |
| 1 行に 2 つの指令 | 指令ごとに 1 行 |
| 拡張子のないパターン、`\`、`{1..3}` のような数の範囲、名前が 1 つだけの波かっこ | 名前そのもの。フォルダの間は `/` |
| ソース名のその位置が `b` か `-` のときの `[a-c]`。`.editorconfig` ではこの 3 つの文字、シェルでは範囲です | `[abc]` のように 1 文字ずつ |
| 9.0 で指令の後にある注記 | 注記だけの行 |
| ファイルのフォルダの下にないソース | ソースのフォルダかその上で Cobaltite を起動する |
| 最後の `directives.mf` より上のフォルダにある構成、または 9.0 か 10.0 での構成 | 最後の `directives.mf` の隣にファイルを置く。バージョンを設定する |
| 設定されていない `${env.NAME}` | 変数を設定する |

- **そのファイルを変更できないときは、** ソースに当てはまる指令を `--directives` または `cobaltite.toml` の `directives` で与え、`MFCROW_DISABLE` でこのファイルを無効にします：

```
export MFCROW_DISABLE=Y
cobaltite run --dialect MF --directives TRUNC HELLO.cbl
```

## DBCS のない PIC N と PIC G

**対象になるのは、`PIC N`、`PIC G` または DBCS 定数（`N"…"`、`G"…"`）を使い、`DBCS` も `NODBCS` も与えないプログラムです。`DBCS"3"` を書けば、この問題は起こりません。** Micro Focus のページは互いに矛盾しています。`DBCS` のページは省略値を `NODBCS` とし、省略時の方言 `DIALECT"MF"` は `DBCS"3"` を設定します。レベル 8 から 10 と、Windows のレベル 11 では、`MF` の省略値がそう設定します。UNIX のレベル 11 ではどのページも `NODBCS` としています。そのため Windows でも、2.1 から 4.0 と、レベル 11 までのすべてのバージョンでは、これらの項目があるプログラムにこの指令が必要です。プログラムに `DBCS"3"` を書けば、どのバージョンでも使えます。

| バージョン | UNIX 向け | Windows 向け |
| --- | --- | --- |
| レベル 7 まで | 拒否（受け入れ不可） | 拒否（受け入れ不可） |
| レベル 8 から 10（COBOL 3.2、Object COBOL 4.1） | 拒否、または `UDI007` として受け入れ | 拒否、または `UDI007` として受け入れ |
| レベル 11（Server Express 2.0 と 2.2、Net Express 3.0 と 3.1） | `NODBCS`：拒否（受け入れ不可） | 拒否、または `UDI007` として受け入れ |
| レベル 12 から 15 | 拒否、または `UDI007` として受け入れ | `DBCS"3"` |
| 2.1 から 4.0（レベル 16 から 19） | 拒否、または `UDI007` として受け入れ | 拒否、または `UDI007` として受け入れ |
| 5.0 以降と、バージョンのない `MF` | 拒否、または `UDI007` として受け入れ | `DBCS"3"` |

次のプログラムは、`unix.toml`（[UNIX 用の規則ファイル](copybooks.md#プラットフォームを設定する)）を使うと拒否されます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUST-NAME PIC N(4) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml NAMES.cbl
```

- **対処：** プログラムの前に指令を書きます：

```
      $SET DBCS"3"
```

  またはプロジェクト全体について `cobaltite.toml` に書きます：

```toml
[source]
dialect = "mf"
encoding = "Shift_JIS"
rules = ["unix.toml"]
directives = ['DBCS"3"']
```

- **`NODBCS` でもこの問題はなくなりますが、** これらの項目があるプログラムには向きません。`DBCS` がないときにそれらが何であるかを述べるページがないため、Cobaltite は `NODBCS is in effect` としてそれらを拒否します。
- **ビルドで与える `DBCS`：** コンパイラーが指令ファイルやコマンド行から受け取っているなら、同じ指令を Cobaltite にも与えてください。
- **エンコーディングも必要です：** `Shift_JIS` または `EUC-JP`。DBCS の空白と定数のバイトはこれで決まります。
- **プログラムを変えないときは、** 点を受け入れます。プログラムは `DBCS"3"` で警告付きで実行されますが、お使いのコンパイラーが同じように動くという保証はありません：

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml --unspecified UDI007=unguaranteed NAMES.cbl
```

## メインフレーム方言

**`DIALECT"ENTCOBOL"`、`"OS390"`、`"COBOL370"` から `"COBOL372"`、`"VSC23"`、`"VSC24"` で `DISPLAY` と `ACCEPT` に端末を使わせるには、`DIALECT` の後に `NOINDD NOOUTDD` を書きます。** これらの方言は `INDD` と `OUTDD` を設定し、この 2 つの文はファイルを使うようになります。Cobaltite は `ACCEPT` のファイルを読み、`DISPLAY` ではテキスト行を書きます。ただし、これらの方言が 2.2 Update 2 から設定する 121 バイトのレコードは、その並びを述べるマニュアルがないため拒否します。次のプログラムは拒否されます。

```cobol
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BALANCE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(5) VALUE -120.
       PROCEDURE DIVISION.
           DISPLAY "AMOUNT " AMOUNT
           STOP RUN.
```

```
cobaltite run --dialect MF BALANCE.cbl
```

- **対処：** 指令をこの順に書きます。`DIALECT` が後にあると、2 つとも設定し直されるためです。

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD
```

```
AMOUNT 0012}
```

- **ファイルへの `DISPLAY`：** テキスト行にするには、`DIALECT` の後に `OUTDD"list.txt 132 L"` を書きます。すると `UPON` のない、または `UPON SYSOUT` の `DISPLAY` は、ファイルにある内容の後に 1 行ずつ書き、132 文字を超えるテキストは次の行に続きます。テキストの行には[プラットフォームの設定](copybooks.md#プラットフォームを設定する)が必要です。2.1 から 2.2 Update 1 では、これらの方言自身がこの形の行を設定し、ファイル `SYSOUT` に書きます。EBCDIC の 121 バイトのレコードにするには `--unspecified UDI030=unguaranteed` を付けます。各レコードにはテキストが 120 文字まで入り、その後は空白です。
- **最後の `DISPLAY … WITH NO ADVANCING`** がこのファイルに書き、後に続く `DISPLAY` がないと、実行は終わりでエラーになります（`UDI079`）。もう一つの `DISPLAY` で行を終えるか、`--unspecified UDI079=unguaranteed` を付けてください。後者ではそのテキストが最後の行になります。メッセージには、ファイルに入らなかったテキストが示されます。実行がほかの理由で止まるときも同じです。
- **Object COBOL 4.1**（`MF:OC-4.1`）では、`OUTDD` や `INDD` のレコードより長いテキストや入力の行は、残りが失われます。Net Express 3.0 と Server Express 2.0 以降では、`DISPLAY` は次の行に続き、`ACCEPT` は実行を止めます。`INDD"cards.txt 200 L"` のように、いちばん長い行の長さを指令に書いてください。COBOL 3.2 とそれより前のレベルにはどちらの指令もなく、拒否します。そこでは指令を外してください。
- **`RM` があるときの `EXIT PROGRAM`** は、これらのファイルを使うプログラムでは拒否します。それらを閉じるかを述べるマニュアルがないためです。呼び出されるプログラムでは、どのファイルも閉じない `GOBACK` か、`NOINDD NOOUTDD` を書いてください。
- **ファイルからの `ACCEPT`：** `NOINDD` がなければ、`FROM` のない `ACCEPT` と `FROM SYSIN` の `ACCEPT` は、メインフレームと同じくファイル `SYSIN` の次のレコードを読みます。これらの方言ではレコードは EBCDIC の 80 バイトで、レコードの間には何もありません。2.1 から 2.2 Update 1 では 80 文字までのテキストの行です。ファイルはほかの外部ファイルと同じように探します。たとえば環境変数 `dd_SYSIN` で指定できます。別のファイルやテキストの行を使うには、`DIALECT` の後に `INDD"cards.txt 80 L"`、2.1 から 2.2 Update 1 では `INDD"cards.txt"` を書きます。ここでもテキストの行にはプラットフォームの設定が必要です。ファイルの終わりでの `ACCEPT` は実行を止めます（`UDI078`）。プログラムが知っているレコードで入力を終えるか、`--unspecified UDI078=unguaranteed` を使ってください。この場合、項目は元の値のままです。
- **変更が要らない場合：** プログラムにあるのが `DISPLAY … UPON CONSOLE` と、`ACCEPT … FROM CONSOLE` や `DATE` などだけの場合です。これらはそのファイルを使いません。
- **符号は最後の数字に入ります。** 4.0 以降、これらの方言の `DISPLAY` は負の数をこのように表示します。`}` は負の 0、`J` から `R` は 1 から 9 です。符号を前に表示するには `DISPSIGN"SEP"` を加えます。

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD DISPSIGN"SEP"
```

```
AMOUNT -00120
```

- **11.0 以降の `DISPSIGN"ROCKET"`** は、メインフレームの方言がないときと同じく、[項目の記述による符号](numbers.md#display-signs)を表示します。`PIC S9(5)` は `00120-`、`SIGN LEADING` や `COMP-3` では `-00120` です。
- **`DISPSIGN` 自体が拒否される場合が 3 つあります。** 4.0 より前にはこの指令がありません。削除してください。そのとき `DISPLAY` は符号を独立して表示します。3.0 だけは、`USAGE DISPLAY` の数を[格納されているまま](numbers.md#30-とメインフレームの方言)表示します。符号付きの `COMP-3` は、これらのどの版でも拒否されます（[`UDT078`](numbers.md#メインフレームの指令と-comp-3)）。4.0 以降は値が必要です。`"COMPAT"` か `"SEP"` を書いてください。`"ROCKET"` は 11.0 より前では拒否されます。
- **データは EBCDIC です。** プログラムが書くファイルも同じです。ASCII のデータにするには `DIALECT` の後に `CHARSET"ASCII"` を書きます。その場合、符号付きの数（`COMP`、`COMP-3`、`COMP-5` も含む）の `DISPLAY` には `SIGN"EBCDIC"`、`DISPSIGN"SEP"`、11.0 以降なら `DISPSIGN"ROCKET"` のどれかも必要で、なければ拒否されます（`UDI076`）。4.0 より前ではどれも要りません。符号付きの `COMP-3` は[そこでは拒否されます](numbers.md#メインフレームの指令と-comp-3)。
- **2.1 から 2.2 Update 1 では、** `COBOL370` から `COBOL372`、`VSC23`、`VSC24` が設定する `STICKY-LINKAGE` に必要な値がありません。パラメーターのあるプログラムは、`DIALECT` の後に `STICKY-LINKAGE"1"` か `"2"` を書くまで拒否されます。両者の違いは、呼び出し側が省いたパラメーターの扱いです。
- **`cobaltite java`** は、これらの方言が設定する内容のすべてには対応していません。`DIALECT` の後に `CHARSET"ASCII" NOMAPNAME TRUNC` を書けば変換しますが、プログラムの動作が変わります。データは ASCII、`COMP` は PICTURE で切り捨てになります。`DECLARATIVES`、`ENTRY`、パラメーター付きの節があるプログラムには `PERFORM-TYPE"MF"` も必要で、`PERFORM` の終わり方は `DIALECT"MF"` と同じになります。`"ENTCOBOL"` と `"OS390"` では `ARITHMETIC"VSC2"` も書いてください。数値と中間結果の限度は 31 桁ではなく 18 桁になります。4.0 以降、符号付きの数の `DISPLAY` には、符号が `SEPARATE` の場合を除いて、`DISPSIGN"SEP"`、11.0 以降なら `DISPSIGN"ROCKET"` も必要です。`SIGN"EBCDIC"` は変換しないためです。または `PIC -(5)9` のような項目に `MOVE` し、その項目を表示してください。固定形式の `$SET` の行は 72 桁目で終わるので、2 行に分けます。

```
      $SET DIALECT"ENTCOBOL" CHARSET"ASCII" NOMAPNAME
      $SET TRUNC ARITHMETIC"VSC2" NOINDD NOOUTDD
```

- **まだ実行できないもの：** `OSVS`、`DOSVS`、`VSC21`、`VSC22`、`MVS` と、2.1 より前のこれらの方言すべて。[バージョンごとの違い](../dialects/dialect-versions.md)を参照してください。

## DIALECT"ACU" での COMP-1 の集団項目

**プログラムに `DIALECT"ACU"` または `COMP1"BINARY"` があり、`COMP-1` の集団項目の中の項目に `PICTURE` があれば、影響を受けます。拒否はされません。これらの項目は、ピクチャにかかわらず 2 バイトの符号付きになります。** 自分の `USAGE` を持つ項目は、その用途のままです。`DIALECT"ACU"` は `COMP1"BINARY"` を設定します。`DIALECT"RM"` も設定しますが、それを持つプログラムはまだ実行できず、解析だけができます。次のプログラムはレコードの長さを表示し、4 になります。この指令がなければ、各項目は 4 バイトの浮動小数点数なので 8 です：

```cobol
      $SET DIALECT"ACU" DISPLAY"CONSOLE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTALS COMP-1.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY LENGTH OF TOTALS
           STOP RUN.
```

```
cobaltite run --dialect MF COUNTS.cbl
```

```
000000004
```

- **確認すること：** レコードをファイルに書く場合や別のプログラムに渡す場合は、その長さを確認してください。項目は `S9(4) COMP` と同じく -9999 から 9999 までの数を持つので、ピクチャの 8 桁は入りません。
- **ピクチャを有効にしたいときは、** 集団項目から `COMP-1` を外し、必要な項目に書きます。レコードは 10 バイトになります：

```cobol
       01 TOTALS.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) COMP-1 VALUE 7.
```

## LEVEL78-PREC とレベル 78 の演算子

**`LEVEL78-PREC`（11.0 から）があり、レベル 78 の値の中で `AND`、`OR`、`EXCLUSIVE OR`、`NOT` が `+` などの別の演算子と並ぶプログラムが対象です。** この指令は算術を通常の順序にします。`**`、`*` と `/`、`+` と `-`、`B-AND`、`B-XOR`、`B-OR` の順です。したがって `6 + 5 * 12` は 132 ではなく 66 です。ほかの四つがどこに入るかを述べたページはありません。次のプログラムは拒否されます。

```cobol
      $SET LEVEL78-PREC
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 PAGE-LINES VALUE 6 + 5 * 12.
       78 FLAG-MASK  VALUE 6 AND 3 + 1.
       PROCEDURE DIVISION.
           DISPLAY PAGE-LINES ' ' FLAG-MASK
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-11.0 MASKS.cbl
```

```
not supported: FLAG-MASK, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC, and no page tells which of them comes first (chq1747658133654): put parentheses around the part which comes first, and around NOT with the operator before it, as in (a AND NOT b) AND c
```

- **対処：** 先に計算する部分を括弧で囲みます。するとプログラムは次のように表示します。

```cobol
       78 FLAG-MASK  VALUE (6 AND 3) + 1.
```

```
66 3
```

- **`NOT` の作用対象の後に演算子があるとき**も拒否します。たとえば `6 AND NOT 3 AND 5` では、`NOT` は `3` にも `3 AND 5` にも掛かりえます。`(6 AND NOT 3) AND 5` と書いてください。
- **この指令がないとき**（既定）は、すべての演算子を左から右へ計算し、プログラムは受け入れられます。`PAGE-LINES` は 132 になります。ある行より後の定数をそうするには、次のように書きます。

```
      $SET NOLEVEL78-PREC
```

## NOBOUND での表の外の添え字

**どの添え字で実行が終わるかは、[表の外を指す添え字](table-bounds.md)にあります。対象になるプログラムと対処もそこにあります。** `NOCHECK` と、`DIALECT"ENTCOBOL"` などのメインフレーム方言も `NOBOUND` を設定します。検査を戻すには、`DIALECT` の後に `BOUND` を書きます。

## プログラムの途中の指令

**ページがどこにでも書けるとしている指令は、その `$SET` から効きます。プログラムの中でも同じです。** `RESTRICT-GOTO` は後の文に、`IDXFORMAT` は後の `SELECT` 句に、`RDW` は後の `FD` 記述に効きます（[一覧](../dialects/compatibility/option-effects.md)）。どのページも決めていないため拒否する場合が二つあります。索引ファイルの `SELECT` と `OPEN` の形式が違うときと、一方が `KEYCHECK` で他方が `NOKEYCHECK` のときです。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ORDERS ASSIGN "orders.dat"
               ORGANIZATION INDEXED RECORD KEY ORDER-NO.
      $SET IDXFORMAT"3"
       DATA DIVISION.
       FILE SECTION.
       FD ORDERS.
       01 ORDER-REC.
          05 ORDER-NO PIC 9(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT ORDERS
           CLOSE ORDERS
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
not supported: opening ORDERS, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3", as no page tells which of them counts (HRCDRHCDIR3N, HRCDRHCDIR37): set it before the SELECT
```

- **対処：** 指令がそのファイルのためのものなら、`SELECT` の前に移します。Cobaltite にあるのは `"0"` と `"8"` の形式だけなので、そこで別の形式にしても `OPEN` は拒否されます。ほかのファイルのためのものなら、その `SELECT` の後で `IDXFORMAT"0"` を設定し直します。

```
      $SET IDXFORMAT"0"
```

- **`KEYCHECK` で影響を受けるもの：** 索引ファイルの `SELECT` と `OPEN` の間に `$SET NOKEYCHECK` か `KEYCHECK` があるプログラム。`OPEN` で止まるので、指令を `SELECT` の前に移します。
- **プログラムの中ではまだ対応していないもの：** `CASE`、`FLAG`、`FLAGAS`、`SAA`、`OOCTRL`、`P64`、スイッチを使う二つの文の間の `SWITCH-TYPE`。設定を変えない指令は受け入れられ、例えば `CASE` が既定（UNIX でレベル 16 以降、[プログラム名](program-names.md#the-default-on-unix)）のときの `$SET CASE` です。そこでの `$SET NOCASE` は既定を変えるので拒否されます：`NOCASE` はプログラムの前か外（`cobol.dir`、`cobaltite.toml`、`--directives`）で設定してください。

**`REMAINDER` と `SWITCH-TYPE` は、ほかの指令と同じく、その `$SET` から後ろに効きます**（HRCDRHCDIR96、HRCDRHCDIR6V）。どの `DIVIDE` も、ソースでその前にある最後の `REMAINDER` に従います。この二つのどちらかが最初の文より後ろにあるプログラムは拒否されていましたが、今は動きます。別の値の `SWITCH-TYPE` の前と後ろの両方にスイッチを使う文がある場合は、今も拒否します。そのような最初の文より前か、最後の文より後ろに `$SET` を置いてください。

**どの `READ` も、その前にある最後の `RETRYLOCK` か `NORETRYLOCK` に従います**（HRCDRHCDIR5P）。外側のプログラムが記述した `GLOBAL` ファイルを、内側のプログラムで読む `READ` も同じです。ソース全体で設定が一つだけのプログラムには影響しません。影響を受けるのは、別のファイルがロックしたレコードを読む次のプログラムです：

| プログラム | 以前の Cobaltite | 現在 | すること |
| --- | --- | --- | --- |
| 1 つのファイルの 2 つの `READ` 文の間に `RETRYLOCK` がある。または、`EXTERNAL` ファイルの `RETRYLOCK` の設定がプログラムごとに異なり、同じパスで 2 つ目のファイルも開いている | 実行の前か `CALL` で拒否した | 動く。どの `READ` も自分の設定に従う | 何もしない |
| 内側のプログラムが `GLOBAL` ファイルを読み、`RETRYLOCK` は内側のプログラムの前にあり、外側の前にはない | `READ` は 9/068 になった | 待つ。同じ実行のファイルがロックしているときは、実行が止まる | 内側のプログラムの前に `$SET NORETRYLOCK` を書く |
| その逆：`RETRYLOCK` が先頭に、`NORETRYLOCK` が内側のプログラムの前にある | `READ` は待つか、実行が止まった | 9/068 | 内側のプログラムの前に `$SET RETRYLOCK` を書く |

次の `SHOWS` の `READ` は、この実行自身がロックしたレコードを待つので、実行が止まります：

```cobol
      $SET RETRYLOCK
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CHANGES ASSIGN "stock.dat" ORGANIZATION SEQUENTIAL
               LOCK MODE IS AUTOMATIC FILE STATUS IS S1.
           SELECT LISTING ASSIGN "stock.dat" ORGANIZATION SEQUENTIAL
               LOCK MODE IS AUTOMATIC FILE STATUS IS S2.
       DATA DIVISION.
       FILE SECTION.
       FD CHANGES.
       01 CHANGED PIC X(3).
       FD LISTING GLOBAL.
       01 LISTED PIC X(3).
       WORKING-STORAGE SECTION.
       01 S1 PIC XX.
       01 S2 PIC XX GLOBAL.
       PROCEDURE DIVISION.
           OPEN OUTPUT CHANGES
           MOVE "nut" TO CHANGED
           WRITE CHANGED
           CLOSE CHANGES
           OPEN I-O CHANGES LISTING
           READ CHANGES
           CALL "SHOWS"
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWS.
       PROCEDURE DIVISION.
           READ LISTING
           IF S2 = X"3944" DISPLAY "in use" END-IF
           EXIT PROGRAM.
       END PROGRAM SHOWS.
       END PROGRAM STOCK.
```

```
cobaltite run --dialect MF STOCK.cbl
```

```
READ of a record of the file LISTING: another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is free, so for ever (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068
```

`SHOWS` の `IDENTIFICATION DIVISION` の前に `$SET NORETRYLOCK` を書くと、プログラムは `in use` を表示します。

**先頭に書くべき指令は、何も変えないものでも、最初のコード行より後ろでは拒否します**（HRCDRHCDIR0X、HHBUCHCOMP08）。次の書き方は、これまでそこで何も言われずに通っていましたが、今はプログラムが止まります：

- `NOACU`、`ACUUNDERSCORE`、`NOACUUNDERSCORE`、`NOCHECKREFMOD`、`COLLECTION`、`COLLECTION"…"`、`NOCOLLECTION`、`NOCOMMAND-LINE-LINKAGE`、`NOCOMS85`、`COPYSEARCH"MF"`、`COPYSEARCH"RM"`、`COPYSEARCH"RM-EXPANDED"`、`NODISPLAYAT`、`DPC-IN-DATA"XML"`、`EBC-COL-SEQ"1"`、`FASTINIT`、`GNTLITLINKSTD`、`NOGNTLITLINKSTD`、`NOHOSTRW`、`NOILCLR`、`NOILCUTPREFIX`、`NOILOPTIMIZEDATA`、`NOILSMARTLINKAGE`、`NOILSMARTRESTRICT`、`NOILSMARTSERIAL`、`NOINIT-BY-TYPE`、`INITPTR`、`JAVA-CALLABLE`、`NOJAVA-CALLABLE`、`NOJVMDECIMAL`、`NOMAINFRAME-FLOATING-POINT`、`NOMANAGED-FNC-PARAM-BY`、`METHODDEFAULT"REFERENCE"`、`NLS-CURRENCY-LENGTH"…"`、`NONUMPROC`、`NORMFILEERRORS`、`RTNCODE-TYPE"COMP"`、`NOSIGNDISCARD`、`SORTTYPE"DFSORT"`、`XMLPARSE"XMLSS"`
- 11.0 から `NOJVMCLASSPATH`、`NOJVMTARGET`、`NOILSTRINGLOAD`、12.0 から `NOSYNC`。`NOJVMTARGET` と `NOILSTRINGLOAD` の 11.0 より前、`NOSYNC` の 12.0 より前は、これまでどおり受け付けます。先頭に書くべきだと述べたページが手元にないためです。
- 4.0 まで `NOCALLMCS` と `COMS85`
- 2.3 Update 2 まで `NOFASTINIT`、`NOHOSTSIGNS`、`NOTRUNCALLNAME`
- 2.2 Update 2 まで `COMP5-BYTE-ORDER"NATIVE"`

2.3 より前の版には `NLS-CURRENCY-LENGTH"…"` のページがなく、そこではこれまでどおり受け付けます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTALS.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET NOCOMS85
           STOP RUN.
```

```
cobaltite run --dialect MF TOTALS.cbl
```

```
not supported: the option NOCOMS85, which is not before the first line of COBOL code (HRCDRHCDIR22: "$SET: 初期", Initial, HRCDRHCDIR0X)
```

対処：その行を `IDENTIFICATION DIVISION` の前に移すか、削除してください。これらの指令のほかの書き方は、以前からそこでは拒否されていました。`NOJVMCLASSPATH` の 2.1 から 10.0 は次の段落の指令と同じく `$SET` に書けず、受け付けて `PRT003` を出します。

**`$SET` に書けないとページにある指令は受け付け、`check` と `lint` が知らせます**（`PRT003`）：`COBIDY`、`CONFIRM`、`COPYLBR`、`DATE`、`ECHOALL`、`ERRLIST`、`FCD3`、`FLAGSINEDIT`、`IDYSRCPATH`、`NOILINCREMENTALBUILD`、`INT`、`NOLNKALIGN`、`PREPLIST`、`PROFILE`、`REFNO`、`TIME`、`VERBOSE`、`NOWB`、`NOWB2`、`NOWB3`、`NODOTNET`、`NOILGEN`、`NOJVMGEN`。さらに 10.0 までの `NOJVMCLASSPATH`（11.0 からは `JVMCLASSPATH` を最初のコード行より前に書きます）、および `LIST"filename"`、`LIST()`、`PRINT"filename"`、`PRINT()` の形です。宛先のない `LIST`、`NOLIST`、`PRINT`、`NOPRINT` はどこにでも書けます。`check` は注記（remark）を出して状態 0、`lint` は警告を出して状態 1 で終わります。ここではどれもプログラムの動作を変えません：その行を削除するか、`--directives` で指定するか、[規則を無効にしてください](lint.md)。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TIMED.
       PROCEDURE DIVISION.
           DISPLAY "done".
      $SET TIME
           STOP RUN.
```

```
cobaltite lint --dialect MF TIMED.cbl
```

```
the directive TIME in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR70): leave it out, or give it with --directives
```

**プログラムの始まりより後ろにある `PROGID-INT-NAME` は、プログラムを止めます。以前の Cobaltite はそこで何も言わずに受け付けていました：** `not supported: the option PROGID-INT-NAME, which is not before the first program`。`IDENTIFICATION DIVISION` の前に移すか、削除してください。この指令は [`CALL` がファイルを見つける名前](program-names.md#a-program-called-by-the-name-of-its-file)を変えます。名前を付けた `INT`、`GNT`、`OBJ` もその名前を変えますが、`IDENTIFICATION DIVISION` の前に書くか `--directives` で指定したときだけです。それより後ろでは、プログラムは動き、ファイルの名前は元のままです。ソースの中の `INT` は `PRT003` で知らせ、`GNT` と `OBJ` は知らせません。

**Server Express（`MF:SX-2.0` から `MF:SX-5.0`、および 2.2 を表す `MF:LEVEL-11`）：`REMAINDER` は先頭に書く必要があり**（cyadir）、最初のコード行より後ろでは拒否します。何も変えず、これまでそこで動いていた `REMAINDER"1"` も同じです。削除するか、`IDENTIFICATION DIVISION` の前に移してください。`DIVIDE` の結果は変わりません。既定は `REMAINDER"1"` です。

## IDENTIFIERLEN より長い名前

**`IDENTIFIERLEN` より長い COBOL の語は、先頭の文字だけの名前として実行されます。その後でしか違わない名前は同じ名前です。** `"30"` と `"31"` は文字数ですが、UTF-8 のソースではバイト数です。`ACU` が設定する `"62"` とデフォルトの `"128"` はバイト数です（GUID-E0DE015B）。データ（`EXEC SQL` のホスト変数を含む）、段落、ファイルのほか、`PROGRAM-ID`、`EXTERNAL`、`ASSIGN` の語と、`XML GENERATE` と `JSON GENERATE` のタグにも当てはまります。定数の内容は切り詰められません（HRCDRHCDIR99）。そのため、次のプログラムの `CALL` は拒否されます：

```cobol
      $SET IDENTIFIERLEN"30"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BALANCES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-BALANCE-OF-LAST-MONTH-2024 PIC 9(3) VALUE 120.
       PROCEDURE DIVISION.
           DISPLAY CUSTOMER-BALANCE-OF-LAST-MONTH-2025
           CALL "CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT"
           STOP RUN.
       END PROGRAM BALANCES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT.
       PROCEDURE DIVISION.
           DISPLAY "PRINTED"
           GOBACK.
```

```
cobaltite run --dialect MF BALANCES.cbl
```

```
not supported: CALL of CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT, the word of PROGRAM-ID which IDENTIFIERLEN"30" cuts to CUSTOMER-BALANCE-OF-LAST-MONTH
```

- **対処：** プログラムの実際の名前、つまり最初の 30 文字を書きます。すると次のように表示します：

```cobol
           CALL "CUSTOMER-BALANCE-OF-LAST-MONTH"
```

```
120
PRINTED
```

- **切り詰めた語ごとに警告が出ます。** `run`、`check` などのコマンドで同じです：

```
BALANCES.cbl: warning: 6:11: the word CUSTOMER-BALANCE-OF-LAST-MONTH-2024 is taken as CUSTOMER-BALANCE-OF-LAST-MONTH, as only 30 bytes of a name count with IDENTIFIERLEN"30"
```

- **確認すること：** 境目まで同じ二つの名前。一つの集団の二つの項目や、一つの節の二つの段落は、その名前を使う箇所で誤りになります（`… is ambiguous`）。別々の集団にあれば `OF` で区別できます。一つのプログラムの二つの `EXTERNAL` レコードが同じ名前になってはいけません（HRLHLHPDF409）。
- **プログラムが同じ実行の別のファイルにあっても同じです。** その `CALL` は、`ON EXCEPTION` があっても拒否されます。`CANCEL` と `SET ... TO ENTRY` も `CALL` と同じく拒否されます。
- **メソッド：** `METHOD-ID` の語は切り詰められ、`INVOKE` の定数は切り詰められません。語全体を書いた `INVOKE` では `does not understand` と表示して実行が止まるので、有効な先頭の文字だけを書いてください。
- **`CALL` や `CANCEL` の項目**も、語全体が入る長さがあれば拒否されます。切り詰めた名前と同じ長さにするか、定数を書いてください。
- **`COPY REPLACING` と `REPLACE`** は切り詰める前に行われ、語全体を比べます。
- **名前を区別したままにするには、** `IDENTIFIERLEN"128"` のような大きい値を設定するか、指令を外してください。

## $IF での CONSTANT の定数

**`$IF` は `$SET CONSTANT` の定数をレベル 78 の定数と同じように調べます。`$SET CONSTANT RELEASE (2)` の後では `$IF RELEASE = 2` と `$IF RELEASE DEFINED` が成り立ちます**（HRLHLHCOMP0N、HRCDRHCDIR24）。どの行がプログラムに入るかはこれで決まります。

```cobol
      $SET CONSTANT RELEASE (2)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUILD.
       PROCEDURE DIVISION.
      $IF RELEASE = 2
           DISPLAY "release 2"
      $ELSE
           DISPLAY "another release"
      $END
           STOP RUN.
```

```
cobaltite run --dialect MF BUILD.cbl
```

```
release 2
```

- **確認すること：** `$SET CONSTANT` と、同じ名前を使う `$IF` の両方があるソース。値が同じなら `$IF` の後の行が、違えば `$ELSE` の後の行がプログラムに入ります。

## FDCLEAR での WRITE の後のレコード

**プログラムに `FDCLEAR` または `DIALECT"ENTCOBOL"` があり、失敗した `WRITE` の後でレコードを使っていれば、影響を受けます。キーが無効なとき、または順ファイルの境界を越えたとき（状態 34）、レコードはそのまま残ります。以前のバージョンの Cobaltite はレコードをクリアしていました。** それ以外の `WRITE` の後では、レコード領域は `DEFAULTBYTE` のバイトになります。既定は空白で、`DIALECT"ENTCOBOL"` では x"00" です。`WRITE` のページは、このように失敗した `WRITE` はレコード領域に影響しないと述べています（HRLHLHPDFC0E）。次のプログラムは拒否されません：

```cobol
      $SET FDCLEAR
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat" ORGANIZATION INDEXED
               ACCESS DYNAMIC RECORD KEY PART.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD.
          05 PART PIC X(3).
          05 ITEM PIC X(5).
       PROCEDURE DIVISION.
           OPEN OUTPUT STOCK
           MOVE "A01BOLTS" TO STOCK-RECORD
           PERFORM ADD-RECORD
           MOVE "A01SCREW" TO STOCK-RECORD
           PERFORM ADD-RECORD
           CLOSE STOCK
           STOP RUN.
       ADD-RECORD.
           WRITE STOCK-RECORD
               INVALID KEY DISPLAY "not added: [" STOCK-RECORD "]"
               NOT INVALID KEY DISPLAY "added: [" STOCK-RECORD "]"
           END-WRITE.
```

```
cobaltite run --dialect MF ADDS.cbl
```

```
added: [        ]
not added: [A01SCREW]
```

- **違いが見える場所：** `INVALID KEY` の文、エラーのための `USE` 手続き、`FILE STATUS` を持つプログラムの `WRITE` の後の文です。以前のバージョンはここで `not added: [        ]` と表示しました。
- **確認すること：** このような失敗の後でレコードが空だとみなしているプログラムです。その場合は `INVALID KEY` で空白をレコードに転記してください。
- **ほかの失敗、** たとえば開いていないファイルへの `WRITE`（状態 48）やディスクがいっぱいのとき（9/007）は、これまでどおりレコードをクリアします。これは私たちの解釈で、それらを挙げたページはありません。

## 単独の行にある READY TRACE、RESET TRACE、ENTER

**`READY TRACE.` または `RESET TRACE.` が終止符とともに単独の行にあり、その前にまだ終わっていない `IF` などの文があるプログラムが影響を受けます。** この終止符は、ほかの終止符と同じくその文を終わらせます。方言 `MF`、`IBM`、`GC` に当てはまります。以前のバージョンの Cobaltite はこの行を終止符ごと捨て、後に続く文は `IF` に属したままでした。次のプログラムは `DONE` を表示しますが、以前のバージョンは何も表示しませんでした。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 QUANTITY PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           IF QUANTITY = 1
               DISPLAY "ONE"
           READY TRACE.
           DISPLAY "DONE"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
DONE
```

- **この行の後の文を `IF` に含めたい場合は、** この行を取り除き、`IF` を終わらせる位置に `END-IF` を書きます。
- **Micro Focus の指令 `TRACE` を使うと、** `READY TRACE` と `RESET TRACE` は単独の行にあっても拒否されます。段落名をどう表示するかを述べたページがないためです。以前のバージョンの Cobaltite は、このような行のあるプログラムをトレースなしで実行していました。`TRACE` がないとき、または既定の `NOTRACE` では、この 2 つは何もしません。
- **`ENTER COBOL.`** は `MF` と `IBM` では注記で、その終止符も同じように `IF` を終わらせます。以前のバージョンの Cobaltite はこのような行を拒否していたので、これまで動いていたプログラムに変化はありません。`GC` ではこれまでと同じく拒否されます。GnuCOBOL にこの文はありません。この行を取り除いてください。
- **ほかの方言** はこのような行を指令として読み、その終止符は何も終わらせません。

## ACUSYNC での SYNC

**プログラムに `ACUSYNC`（またはそれを設定する `DIALECT"ACU"`）と `SYNC` 付きの項目があれば、影響を受けます。今は実行できます。以前のバージョンの Cobaltite は拒否していました。** 2 進項目は、自身の大きさにより 2、4、8 バイトの倍数に置かれます。集団は、その中の `SYNC` 付き項目の最大の境界に置かれ、その倍数まで埋められます（GUID-363C40C7）。そのため、次の 9 バイトのレコードは 16 バイトになります。

```cobol
      $SET ACUSYNC
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RATE-REC.
          05 RATE-VALUE PIC S9(18) COMP SYNC.
          05 RATE-KIND PIC X.
       01 N PIC 99.
       PROCEDURE DIVISION.
           MOVE LENGTH OF RATE-REC TO N
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF RATES.cbl
```

```
16
```

- **確認すること：** 埋め草のないレコードを使うファイルとほかのプログラムです。9 バイトのレコードのままにするには `SYNC` を外してください。指令 `NOACUSYNC` はありません。
- **引き続き拒否するもの：** 8 バイトを超える `SYNC` 付きの項目、`MFSYNC"4"` での 8 バイトの項目、`MFSYNC"2"` での 4 または 8 バイトの項目、`OCCURS DEPENDING ON` と `SYNC` 付きの項目を持つ集団、および境界の上にない項目を再定義する `SYNC` 付きの項目です（`UDI081`）。後者は、`B` が `PIC X` の後ろにあるときの `C REDEFINES B COMP-2 SYNC` などです。境界や長さを述べるページがないためです。このようなプログラムは、その項目を使わなくても止まります。`MFSYNC"8"` を書くか、`SYNC` を外して埋め草を項目として書いてください。再定義では、その `SYNC` を外すか、再定義される項目の前に埋め草を置いてください。

## 2 進リテラルと BINLIT

**`BINLIT"BOOLEAN"` があるか、前に `PIC 1` の項目がある場合を除いて、`B"101"` は数の 5 です**（GUID-9B910ADC）。以前のバージョンの Cobaltite はこのようなプログラムを拒否していました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           MOVE B"101" TO N
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF BITS.cbl
```

```
005
```

- **引き続き拒否するもの：** `DISPLAY B"101"` や `PIC X` の項目への `MOVE` のように、桁数が結果に関わる場所の数と、64 桁を超えるリテラルです（`UDI083`）。何桁あるかを述べるページがないためです。`C(B"11")` のような添字としてのリテラルと、`TIMES` の前のリテラルはまだ扱えません。`C(3)`、`3 TIMES` と書いてください。
- **文字の `101` が必要なら、** プログラムの前にこの指令を書きます。`PIC X(3)` への `MOVE` は `101` になります。

```
      $SET BINLIT"BOOLEAN"
```

- **数が必要なら、** リテラルを先に数字項目に転記し、その項目を使います。

## NATIVE"EBCDIC" での文字の順序

**`CHARSET"EBCDIC"` のない `NATIVE"EBCDIC"` は、ASCII のデータを EBCDIC の順序で比較し、整列します。小文字、大文字、数字の順です**（HRCDRHCDIR4I、HRLHLHACHA01）。以前のバージョンの Cobaltite は、これを使うプログラムをすべて拒否していました。データは ASCII のままで、索引ファイルのキーも ASCII の順序のままです。次のプログラムは 4 つの名前を整列します。

```cobol
      $SET NATIVE"EBCDIC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           ALPHABET ASCII-ORDER IS STANDARD-1.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT W ASSIGN TO "W".
       DATA DIVISION.
       FILE SECTION.
       SD W.
       01 NAME PIC X(6).
       WORKING-STORAGE SECTION.
       01 DONE PIC X VALUE "N".
       PROCEDURE DIVISION.
           SORT W ON ASCENDING KEY NAME
               INPUT PROCEDURE FILL
               OUTPUT PROCEDURE SHOW
           STOP RUN.
       FILL.
           MOVE "4711-A" TO NAME RELEASE NAME
           MOVE "SUZUKI" TO NAME RELEASE NAME
           MOVE "suzuki" TO NAME RELEASE NAME
           MOVE "山田" TO NAME RELEASE NAME.
       SHOW.
           PERFORM UNTIL DONE = "Y"
               RETURN W AT END MOVE "Y" TO DONE
                   NOT AT END DISPLAY NAME
               END-RETURN
           END-PERFORM.
```

```
cobaltite run --dialect MF NAMES.cbl
```

**`SORT` で止まります。** `X"7F"` より上のバイト（漢字のバイトなど）がこの順序のどこにあるかを述べるページがないためです。`[`、`]`、`^` も同じで、`|` には位置が 3 つあります。止まるのは、そのようなバイトが順序を決めるときだけです。`<` と `>`、`THRU`、`SEARCH ALL`、`SORT` と `MERGE`、関数 `MAX`、`MIN`、`ORD-MAX`、`ORD-MIN`、`ORD`、`CHAR` が該当します。`=` で止まることはありません。

対処は 2 つあり、**結果が異なります**。

- **この点を受け入れる。** 位置のないバイトは、コード ページ 37 での位置に置かれます。ただし `X"B0"`、`X"B1"`、`X"C9"` は、そこでの位置がほかの文字のものなので別です。ほかの文字は EBCDIC の順序のままです。これが Micro Focus の順序だと述べるページはないので、警告が出ます。

```
cobaltite run --dialect MF --unspecified UDI084=unguaranteed NAMES.cbl
```

```
山田
suzuki
SUZUKI
4711-A
```

- **ASCII の順序にする。** `KEY NAME` の後に `COLLATING SEQUENCE IS ASCII-ORDER` を書きます。これはメインフレームの順序ではありません。数字が大文字の前に、大文字が小文字の前に来ます。

```
4711-A
SUZUKI
suzuki
山田
```

  プログラム全体に使うには、`SPECIAL-NAMES` の前に `OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS ASCII-ORDER.` を書いてください。

**範囲がいくつかあるときは、確実なものを先に書いてください。** レベル 88 の範囲と `EVALUATE` の `WHEN` は、書かれた順に調べます。次のプログラムは、`"2"` が `"["` と `"5"` の間にあるかもしれないので止まります。

```cobol
      $SET NATIVE"EBCDIC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RANGES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X VALUE "2".
          88 WANTED VALUE "[" THRU "5" "1" THRU "3".
       PROCEDURE DIVISION.
           IF WANTED DISPLAY "WANTED" ELSE DISPLAY "OTHER".
           STOP RUN.
```

```
cobaltite run --dialect MF RANGES.cbl
```

`VALUE "1" THRU "3" "[" THRU "5"` と書くと `WANTED` を表示します。

**次のものは `NATIVE"EBCDIC"` ではまだ使えません。** 文がそれを使うプログラムは、実行の前に拒否されます。

| 拒否されるもの | 代わりに書くもの |
| --- | --- |
| `CLASS DIGITS IS "0" THRU "9"` と、番号のあるクラス | すべての文字：`CLASS DIGITS IS "0123456789"` |
| `ALPHABET HOST IS EBCDIC` または `ALPHABET HOST IS NATIVE` を使う `COLLATING SEQUENCE` や `PROGRAM COLLATING SEQUENCE` | 何も書かない：句がなければこの順序なので、句を除く |
| 同じものを、別の `PROGRAM COLLATING SEQUENCE` を持つプログラムの `SORT` や `MERGE` で使う | `NATIVE"EBCDIC"` があり `PROGRAM COLLATING SEQUENCE` のない別のプログラムに `SORT` を置き、それを呼ぶ |
| 同じものを、`ALPHABET OWN IS "Z" "A"` のようなリテラルの符号系で使う | `NATIVE"EBCDIC"` のないプログラム。符号系に書かれていない文字が ASCII の順序で後に続いてよい場合に限る |
| `SYMBOLIC CHARACTERS BIG-A IS 194` | ASCII での番号：`SYMBOLIC CHARACTERS BIG-A IS 66 IN ASCII-ORDER` |
| `ALPHABET HOST IS NATIVE` を使う `CODE-SET IS HOST` | 何も書かない：何も変換しないので、句を除く |

## 特殊レジスタ CURRENT-DATE

**`MOVE CURRENT-DATE` は日付を `MM/DD/YY` の形で、`CURRENT-DATE"DDMMYY"` の後では `DD/MM/YY` の形で返します**（HRCDRHCDIR2C、HRLHLHCLANU020）。以前のバージョンの Cobaltite は、このレジスタと値 `"DDMMYY"` を拒否していました。次のプログラムは日を先に表示します。

```cobol
      $SET CURRENT-DATE"DDMMYY"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TODAY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC X(8).
       PROCEDURE DIVISION.
           MOVE CURRENT-DATE TO D
           DISPLAY D
           STOP RUN.
```

```
cobaltite run --dialect MF TODAY.cbl
```

- **引き続き拒否するもの：** `MOVE` の送り出し側以外の場所にあるこのレジスタです。ページがそこでだけ許しているためです。`PIC X(8)` の項目に転記し、その項目を使ってください。
- **Server Express 2.0 と 2.2** の値は、既定の `"MMDDYYYY"` と `"DDMMYYYY"` です。4 桁の年が 8 文字にどう入るかを述べるページはありません。そのため、これらのバージョンではこの `MOVE` を拒否します（`UDI082`）。これらのバージョンに `"DDMMYY"` はないので、ここでは `$SET` を除いています。

```
cobaltite run --dialect MF:SX-2.2 --rules MF TODAY.cbl
```

  そこでは `FUNCTION CURRENT-DATE` を使ってください。最初の 8 文字が 4 桁の年、月、日です。
- **Server Express 2.0 と 2.2 での `CURRENT-DATE"MMDDYY"`** は、以前のバージョンの Cobaltite では受け付けられ、効果はありませんでした。今は、このレジスタを使わないプログラムも実行前に止まります。これらのバージョンにこの値がないためです：`its value is DDMMYYYY or MMDDYYYY in Server Express 2.0 and 2.2`。指令を削除してください。レジスタを使わないプログラムは、これまでどおり動きます。


## $IF と >>IF の条件

**Micro Focus の `$IF`、`>>IF`、`>>EVALUATE` の条件で、結果がマニュアルに定められているのに Cobaltite が別の分岐または両方の分岐を取っていたもの、または結果を求められないものを持つプログラムが対象です。** 前者ではマニュアルのとおりの分岐をコンパイルします。後者は実行の前にメッセージを出して止まり、どの分岐も実行しません。次のプログラムは拒否されます。

```cobol
      $SET CONSTANT SITE"PC"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUILD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 MAX-LINES VALUE 60.
       PROCEDURE DIVISION.
      $IF SITE = "PC"
           DISPLAY "pc"
      $ELSE
           DISPLAY "unix"
      $END
      $IF MAX-LINES > 50
           DISPLAY "long"
      $END
      $IF IBMCOMP SET
           DISPLAY "ibmcomp"
      $END
      $IF TRACE-LEVEL = 1
           DISPLAY "trace"
      $END
           STOP RUN.
```

```
cobaltite run --dialect MF --directives IBMCOMP BUILD.cbl
```

```
not supported: TRACE-LEVEL is not defined, so it has no value to compare
```

- **対処：** 定数を定義するか、`$IF TRACE-LEVEL DEFINED` で調べます。最初の `$IF` の前に次の行を置くと、プログラムは次のように表示します。

```cobol
      $SET CONSTANT TRACE-LEVEL(0)
```

```
pc
long
ibmcomp
```

使われる条件と拒否される条件：

| 条件 | 結果 | ページ |
| --- | --- | --- |
| 指令 `CONSTANT` またはレベル 78 の定数を使う `$IF` | 値を比較し、数字は数値として比較する | HRLHLHCOMP0N、HRCDRHCDIR24 |
| `$IF … SET` | 有効な指令による。`$SET`、`--directives`、`cobol.dir`、方言、省略値から決まる | HRLHLHCOMP0N |
| `>>DEFINE`、`>>IF`、`>>EVALUATE` の計算 | 整数で計算する | GUID-1B6133F8 |
| その中の整数にならない商（`5 / 2` など） | レベル 11 と 12 では整数に切り捨てる。それ以外では拒否：どうなるかを述べたページはなく（`USR014`）、`--unspecified` のどのレベルでも受け入れない。意図する整数を直接書く | lhcomp06、GUID-1B6133F8 |
| 長さの違う文字列を比較する `>>IF` | 短い方に空白を補う。`>>EVALUATE` では等しくない | GUID-EA3F430A、GUID-6AF0F900 |
| 定義されていない名前の比較 | 拒否。`DEFINED` では調べられる | HRLHLHCOMP0N、GUID-1A4F8633 |
| `EXEC ORACLE DEFINE` または Pro\*COBOL のオプション `DEFINE` のシンボル | `EXEC ORACLE IFDEF` と `IFNDEF` だけが調べる。`$IF` と `>>IF` では定義されていない | HRLHLHCOMP0N、GUID-1A4F8633 |
| 値を与える指令 `DEFINE` がない `>>DEFINE … AS PARAMETER` | 名前は定義されない。すでに値があれば `OVERRIDE` が必要 | GUID-1A4F8633 |
| `REPLACING` 付きのコピーブックにレベル 78 があり、その後にある `$IF X DEFINED` | ほかに `X` の定義がなければ拒否。置換後のテキストが定義するかもしれないため | HRLHLHCOMP0N |
| 別の値を持つ名前の、`OVERRIDE` のない `>>DEFINE` | 拒否 | GUID-1A4F8633 |
| 数字と文字列の比較、`<` や `>` による文字列の比較、`V = 1 OR 5` | 拒否 | GUID-EA3F430A |
| `$END`、`>>END-IF`、`>>END-EVALUATE` のないブロック。`>>IF` または `>>EVALUATE` で、一部がコピーブックに、一部がソースにあるブロック | 拒否 | HRLHLHCOMP0M、GUID-FA468BC8 |
| ソースにある `$IF` の `$END` がコピーブックにあるもの、またはその逆 | 受け付ける。複写したテキストは `COPY` の位置に置かれるため。除かれたテキストの中の `COPY` は読まれないので、その `$END` は数えられず、ブロックに終わりがない。`$END` はソースに書く | HRLHLHCOMP02、HRLHLHCOMP0M、HRLHLHCOMP0N |
| 二つ目の `$ELSE` | 拒否：結果を述べたページはなく（`USR011`）、`--unspecified` のどのレベルでも受け入れない | HRLHLHCOMP0L |
| `$IF` のない `$ELSE` または `$END` | その行を無視し、警告 `COBCH0650 No matching $IF - ignored` を出す | ngz1742953186086 |
| 単独のブール値。`>>DEFINE V AS B'1'` の後の `>>IF V` や、`>>EVALUATE TRUE` の後の `>>WHEN V` など。`DEFINE V(TRUE)` が値を与える `>>DEFINE V AS PARAMETER` の `V` も同じ | 11.0、12.0、およびリリースを指定しないときは、`BINLIT"BOOLEAN"` がなければ拒否。その前に `$SET BINLIT"BOOLEAN"` と書く | YG_KLQcp4_rj44fxtt1Gug、kof1742953057980、GUID-9B910ADC |
| 数字で始まるかハイフンを含む、`EXEC ORACLE DEFINE` またはオプション `DEFINE` のシンボル | 拒否。別の名前を付ける | GUID-1252DB09 |
| 文字列のある `$DISPLAY` | 文字列はメッセージとして出し、プログラムの出力には入れない | HRLHLHCOMP0K |
| `__unix` または `__windows` で、プラットフォームが与えられておらず、結果がプラットフォームによって違うもの | 拒否。規則ファイルで `platform` を与えるか、`--define` を使う | HRLHLHCOMP0N, F_OHIvRdNqw_07PRG8U6Yw |
| 同じで、`__unix DEFINED OR __windows DEFINED` のようにどちらでも結果が同じもの | その結果を取る | HRLHLHCOMP0N, GUID-55BBB7F9 |
| ソース自身が定義する `__unix` または `__windows`：`>>IF` には `>>DEFINE`、`$IF` には `CONSTANT` かレベル 78 | 定義されている | GUID-1A4F8633, HRLHLHCOMP0N |

**Micro Focus のプログラムの `$IF`、`$ELIF`、`>>IF`、`>>WHEN`、`>>DEFINE` が `__unix` または `__windows` を使い、プラットフォームが与えられていないときも対象です。** リリース 9.0 以降とリリースの指定がないとき、コンパイラはコンパイルするプラットフォームによってどちらか一方を定義します。Cobaltite は両方のプラットフォームについて条件を求めます。結果が同じならその分岐を取り、違えば実行の前にプログラムを拒否します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACE.
       PROCEDURE DIVISION.
       >>IF __unix DEFINED
           DISPLAY "unix"
       >>ELSE
           DISPLAY "windows"
       >>END-IF
           STOP RUN.
```

```
cobaltite run --dialect MF PLACE.cbl
```

```
not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles
```

- **対処：** 規則ファイルで、プロジェクト全体のプラットフォームを一度だけ与えます。

```toml
# on-unix.toml
format = 1
name = "on-unix"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --rules on-unix.toml PLACE.cbl
```

- または、一つのコマンドだけに `--define __unix` か `--define __windows` で与えます。

```
cobaltite run --dialect MF --define __unix PLACE.cbl
```

- `check` と `lint` はこの拒否を `uncertain` として報告し、ソースを UNIX の場合として読みます。メッセージの終わりに、そのことと、Windows の分岐を検査していないことを示します。Windows のテキストだけが解析できるときは、その逆になります。ソースが `WITH DATA` でデータを得るクラスも同じように読みます。そのクラスが指定したソースの中にないときは、データを得るクラスの位置にメッセージを出します。
- [グラフ](../ai/graph-export/units.md)には両方の分岐があり、この拒否を警告として示します。


## ポインターと RETURN-CODE の大きさ

64 ビットの UNIX ではポインターと `RETURN-CODE` は 8 バイトです。そこでの既定が `P64` だからです。Windows では既定が `NOP64` なので 4 バイトです（[証拠](../../evidence/micro-focus.md#mf-p64-default)）。そのため、大きさが現れるところでは、Cobaltite はプラットフォームを知る必要があります。

| 規則の指定 | ポインターと `RETURN-CODE` |
| --- | --- |
| `platform = "unix"` | 8 バイト。レベル 16（Visual COBOL と Enterprise Developer 2.1）以降と `MF` だけのとき。それより前は 4 バイト |
| `platform = "windows"` | 4 バイト |
| `platform` なし | 4 バイト。大きさが現れるプログラムは拒否 |
| 指令 `P64`、`NOP64`、`RTNCODE-SIZE`（`DIALECT` が設定するものも含む。`DIALECT"MF"` は `RTNCODE-SIZE"4"` を設定する） | 指令のとおり |

`platform = "unix"` はまた、レベル 16 以降と `MF` だけのときにプログラム名の既定を `CASE` にします（[UNIX での既定](program-names.md#the-default-on-unix)）。

大きさが現れるのは、ポインターや `RETURN-CODE` の `LENGTH OF`、ポインターを含む集団項目の表示・転記・比較・書き出し・受け渡し、ポインターを再定義する項目、`BY VALUE` の 5 から 8 バイト、`CALL` の引数としての `RETURN-CODE`、`RETURN-CODE` と集団項目の間の転記、4 バイトを超える `RETURN-CODE` です。次のプログラムは `not supported: NODE, whose length or contents depend on the size of a pointer, as addresses and RETURN-CODE have 8 bytes with P64, …` というメッセージで拒否されます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NODE.
          05 NEXT-NODE POINTER.
          05 NODE-TEXT PIC X(6) VALUE "FIRST".
       PROCEDURE DIVISION.
           DISPLAY "a node has " LENGTH OF NODE " bytes"
           STOP RUN.
```

```
cobaltite run --dialect MF SIZES.cbl
```

プログラムの[プラットフォーム](copybooks.md#プラットフォームを設定する)を設定します。UNIX なら `unix.toml` です。

```
cobaltite run --dialect MF --rules unix.toml SIZES.cbl
```

| プラットフォーム | 出力 |
| --- | --- |
| `unix` | `a node has 000000014 bytes` |
| `windows` | `a node has 000000010 bytes` |

`platform = "unix"` では、`RETURN-CODE` の次の 2 つの使い方が、メッセージなしに 4 バイトのときと違う結果になります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHORT-TEXT PIC X(9).
       PROCEDURE DIVISION.
           MOVE 12 TO RETURN-CODE.
           MOVE RETURN-CODE TO SHORT-TEXT.
           DISPLAY "as text " SHORT-TEXT.
           CALL "TAKES" USING RETURN-CODE.
           STOP RUN.
       END PROGRAM CODES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAKES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SHOWN PIC 9(9).
       LINKAGE SECTION.
       01 CODE-GIVEN PIC S9(9) COMP.
       PROCEDURE DIVISION USING CODE-GIVEN.
           MOVE CODE-GIVEN TO SHOWN.
           DISPLAY "as argument " SHOWN.
           GOBACK.
       END PROGRAM TAKES.
```

```
cobaltite run --dialect MF --rules unix.toml CODES.cbl
```

| 文 | 4 バイトのとき | 8 バイトのとき | 対処 |
| --- | --- | --- | --- |
| `PIC X(9)` への `MOVE RETURN-CODE TO`。18 桁のうち最初の 9 桁を受け取る | `as text 000000012` | `as text 000000000` | 先に `PIC 9(9)` に転記し、それを文字の項目に転記する |
| `USING RETURN-CODE` の `CALL` で、パラメーターが `PIC S9(9) COMP`。上位の 4 バイトを受け取る | `as argument 000000012` | `as argument 000000000` | パラメーターを `PIC S9(18) COMP` と記述する |

4 バイトのままにする必要があるプログラムでは、代わりに `NOP64` か `RTNCODE-SIZE"4"` を設定してください。どちらの文も 4 バイトのときの結果になります。

**`platform = "unix"` では、`GIVING` か `RETURNING` に 4 バイトの項目を書いた `CALL` で実行が止まります。** 呼ばれたプログラムはシステム領域を返し、その大きさはアドレスと同じなので、そこでは 8 バイトです。古い版の Cobaltite は 4 バイトを受け取り、`answer +0000000007` を表示しました。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ANSWER PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           CALL "GIVES" GIVING ANSWER.
           DISPLAY "answer " ANSWER.
           STOP RUN.
       END PROGRAM ASKS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES.
       PROCEDURE DIVISION.
           MOVE 7 TO RETURN-CODE.
           GOBACK.
       END PROGRAM GIVES.
```

```
cobaltite run --dialect MF --rules unix.toml ASKS.cbl
```

```
GIVES gives back 8 bytes, but ANSWER after RETURNING has 4
```

- **対処：** 項目を `PIC S9(18) COMP-5` と記述するか、`GIVING` を取り除いて `CALL` の後で `RETURN-CODE` を使ってください。このとき実行は状態 7 で終わります。`STOP RUN` が `RETURN-CODE` をシステムに渡すためです。その前に `MOVE 0 TO RETURN-CODE` を書くと 0 になります。32 ビットのプログラムでは `NOP64` を設定すると、以前の結果になります。
- `RTNCODE-SIZE"4"` はここでは役に立ちません。システム領域の大きさはアドレスと同じままです。
- `GOBACK GIVING` と `EXIT PROGRAM GIVING` の後の項目については、[項目の大きさが違う](status.md#項目の大きさが違う)を見てください。

- **結果が変わるプログラム：** `platform = "unix"` で `P64` のないプログラム。ポインターを含む集団項目は長くなり、`DISPLAY` の `RETURN-CODE` は 18 桁になり、表の 2 つの文は違う値になり、`LITVAL-SIZE` は拒否されます。`LITVAL-SIZE` を取り除くか、`NOP64` を設定してください。32 ビットのプログラム（`cob32`、`COBMODE=32`）では、`cobaltite.toml` の `[source]` の下に `directives = ['NOP64']` を設定してください。
- **拒否されるプログラム：** `platform` がなく、大きさが現れるプログラム。ポインターの設定、比較、受け渡しだけのプログラムは今までどおり動き、互いを指すレコードでも同じです。31 文字を超えうる文字（`PIC X(80)` など）や文字関数の結果（`FUNCTION TRIM(X)` など）を `RETURN-CODE` に `MOVE` する文も拒否されます。4 バイトに収まるかを調べられるのは 31 桁までだからです。先に `PIC S9(18) COMP-5` の項目に転記してからそれを `RETURN-CODE` に転記するか、プラットフォームを設定してください。
- **IBM MQ を使うプログラム：** 登録集 `CMQODV`、`CMQODL`、`CMQPMOV`、`CMQPMOL` にはポインターが含まれますが、`CALL "MQOPEN"`、`"MQPUT"`、`"MQPUT1"` は `platform` がなくても実行されます。受け付けるのは MQOD と MQPMO のバージョン 1 だけで、バージョン 1 は最初のポインターより前で終わるからです。`platform` がない場合に拒否されるのは、集団項目全体のその他の使用（`MOVE`、`DISPLAY`、`LENGTH OF`、`BY CONTENT` など）、名前がデータ項目にある `CALL`、および `MQOPEN`、`MQPUT`、`MQPUT1` という名前の自作プログラムです。プラットフォームを設定するか、32 ビットのプログラムでは `NOP64` を設定してください。
- **警告が出るプログラム：** `platform` がなく、`RETURN-CODE` を `DISPLAY` で表示するか、文字の項目に転記するプログラム。`check`、`run`、`compile`、`java` が警告します。このとき `RETURN-CODE` は 9 桁で、8 バイトなら 18 桁です。長い項目では先行ゼロだけが違いますが、`PIC X(9)` は 18 桁のうち最初の 9 桁を受け取り、小さい値ではすべてゼロになります。ポインターを含むレコードごとにも、`check` が一度警告します。プラットフォームを設定してください。
- **プラットフォームがなくても知らされない場合：** ポインターを含む集団項目のパラメーターに文字を渡すとき。ポインターの後ろは 4 バイトのときの位置で読みます。
- **`PIC X(4)` や `S9(9) COMP-5` に入れたポインター：** 8 バイトでは、呼び出されたプログラムがその後ろの項目を上書きします。パラメーターを `POINTER` と記述してください。
- **`P64` で `SELF`、`SELFCLASS` またはクラスとして渡すオブジェクト：** メソッドが受け取れるようになりました。`raiseException` の例外ハンドラーも同じで、それが返すオブジェクトは失われません。古い版の Cobaltite はここで空のオブジェクトを渡していました。オブジェクト参照はどちらのモードでも 4 バイトです (HRLHLHPDF40Q)。変更は不要ですが、これを避けるために書いたコードは取り除いてください。
