# Micro Focus 2.3 Update 2 のプログラムを 9.0 で動かす：何が違うか

プログラムが `MF:VC-2.3-U2` で動き、`MF:VC-9.0` で別の結果を出し、拒否され、または止まるときに何を書き換え、何を設定するか。

関連：[バージョンの名前](versions.md) · [`OCCURS DEPENDING ON` のある `INITIALIZE`](initialize-depending.md) · [`DISPLAY` が示す数](numbers.md#display-signs) · [厳格モード](strict.md) · [指令](directives.md) · [実行の状態](status.md) · [`RECORD DELIMITER`](record-delimiter.md) · [Micro Focus のファイル](files.md) · [方言のバージョン](../dialects/dialect-versions.md) · [互換性](../dialects/compatibility/README.md) · [すべての文書](../README.md)

**`--dialect MF:VC-9.0` でバージョンを指定するか、`cobaltite.toml` に `dialect = "MF:VC-9.0"` を書きます。9.0 に `--rules` は要りません。** メッセージなしに別の結果になる変化が 3 つ、別に Cobaltite がまったく示さない変化が 3 つあり、残りは新たな拒否、予約語、または名前の変化です。節が別のページにリンクしているときは、そのページに詳しい説明があります。

## メッセージなしに結果が変わる場所

| プログラムがすること | `MF:VC-2.3-U2` | `MF:VC-9.0` | ページ |
| --- | --- | --- | --- |
| 要素に `FILLER` 項目がある表の `INITIALIZE` | `FILLER` 項目はそのままの値 | 最初の要素がその `FILLER` 項目とポインタをほかの要素に与える | GUID-4ADDAE29、HRLHLHPDF90B |
| `OCCURS DEPENDING ON` のある集団項目の `INITIALIZE` | 数までの出現を設定する | ありうるすべての出現を設定する | HRLHLHPDF90B |
| メインフレームの方言での符号付きの数の `DISPLAY` | 符号を別に示す：`012-` | `DISPSIGN"COMPAT"` のとおり示す：`01K` | GUID-D16C5A95、HRLHLHPDF80D |

### INITIALIZE の後の表の要素の FILLER 項目：FASTINIT

**3.0 から `FASTINIT` が既定です（GUID-4ADDAE29）。`INITIALIZE` は表の最初の要素の `FILLER` 項目とポインタをほかの要素に与えます（HRLHLHPDF90B）。** 2.3 Update 2 では既定が `NOFASTINIT` で、`FILLER` 項目はそのままの値です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FAST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 TE OCCURS 3.
             10 FILLER PIC X.
             10 TX PIC X.
       01 TV REDEFINES T PIC X(6).
       PROCEDURE DIVISION.
           MOVE "abcdef" TO TV
           INITIALIZE T
           DISPLAY "[" TV "]"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 FAST.cbl
```

```text
[a c e ]
```

```sh
cobaltite run --dialect MF:VC-9.0 FAST.cbl
```

```text
[a a a ]
```

- 2.3 Update 2 の結果にするには、プログラムの前に `$SET NOFASTINIT` を書きます。
- [`INITIALIZE` が設定するもの](../dialects/compatibility/execution.md) に、ほかの項目と `FASTINIT` が扱わない場合があります。

### OCCURS DEPENDING ON のある集団項目の INITIALIZE

**9.0 では `OCCURS DEPENDING ON` のある集団項目の `INITIALIZE` はありうるすべての出現を設定し、2.3 Update 2 では数までの出現を設定します**（HRLHLHPDF90B）。[どの方言が拒否するか、何を書くか](initialize-depending.md)。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 USED PIC 9 VALUE 5.
       01 AMOUNTS.
          03 AMOUNT PIC 9 OCCURS 1 TO 5 DEPENDING ON USED.
       PROCEDURE DIVISION.
           MOVE "12345" TO AMOUNTS
           MOVE 2 TO USED
           INITIALIZE AMOUNTS
           MOVE 5 TO USED
           DISPLAY AMOUNTS
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 DEP.cbl
```

```text
00345
```

```sh
cobaltite run --dialect MF:VC-9.0 DEP.cbl
```

```text
00000
```

- `345` は Cobaltite が数より上の出現に残す値です。マニュアルはこれを約束していません（HRLHLHPDF40F）。
- 2.3 Update 2 の結果にするには、出現を 1 つずつ消すか、バージョンを指定するか、規則ファイルで規則 `run.initialize-depending` を `"as-receiver"` に設定します（`[run]` の下に `initialize-depending = "as-receiver"` と書きます）：[何をするか](initialize-depending.md#対処)。

### メインフレームの方言での符号付きの数の DISPLAY

**4.0 から `DISPSIGN` が、メインフレームの方言で `DISPLAY` が符号をどこに示すかを決めます（GUID-D16C5A95）。** 既定の `"COMPAT"` はメインフレームと同じく最後の桁に符号を示し、`PIC S9(3)` の `-12` は `01K` です。2.3 Update 2 では符号は別です（HRLHLHPDF80D）：`012-`。2.3 Update 2 では Cobaltite が `run.display-numbers` は仮定にすぎない規則の 1 つだと注記します。

```cobol
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC S9(3) VALUE -12.
       PROCEDURE DIVISION.
           DISPLAY Z UPON CONSOLE
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 SIGNS.cbl
```

```text
012-
```

```sh
cobaltite run --dialect MF:VC-9.0 SIGNS.cbl
```

```text
01K
```

- 例は `UPON CONSOLE` で数を示します。`DIALECT"ENTCOBOL"` は `OUTDD` も設定するためです。
- 9.0 で別の符号にするには：`$SET DISPSIGN"SEP"` は `-012` を示し、`SIGN TRAILING SEPARATE` は `012-` を示して項目が 1 バイト長くなり、編集項目 `PIC -(2)9` は `-12` を示します。[`DISPLAY` が示す数](numbers.md#display-signs) に項目と設定があります。

## 新しく予約され、予約されなくなった語

**`--strict` では `check` がその版が予約する名前を報告し、`run`、`compile`、`java` は止まります。`--strict` なしでは、ほかの新しい予約語と予約されなくなったすべての語でプログラムが実行されます。** 9.0 では `ALLOCATE` と `FREE` は文でもあるため、文の中で名として使えません。別の名前にしてください。[厳格モード](strict.md)。

| 予約された版 | 語 |
| --- | --- |
| 3.0 | `ALLOCATE`、`FREE`、`JSON`、`END-JSON` |
| 6.0 | `DECLARE`、`JSON-CODE`、`JSON-STATUS` |
| 8.0 | `POINTER-32` |

表は各版が加えた語を挙げ、下の項目は廃止された語の一部を挙げています。各版の予約語の表はその Language Reference にあります（HRLHLHARES01U005）。

- 予約されなくなった語：6.0 から `PARSE`、`ENCODING` と SQL 型の名前（`SQL`、`TIMESTAMP`、`CHAR`、`BLOB` など）。9.0 から `FIXED`。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWME.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 JSON PIC X VALUE "j".
       01 FIXED PIC X VALUE "f".
       PROCEDURE DIVISION.
           DISPLAY JSON " " FIXED
           GOBACK.
```

```sh
cobaltite check --strict --dialect MF:VC-2.3-U2 NAMES.cbl
```

```text
NAMES.cbl: warning: 6:11: FIXED is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 2.3 Update 2 (MFLEVEL 18).
```

```sh
cobaltite check --strict --dialect MF:VC-9.0 NAMES.cbl
```

```text
NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22).
```

`--strict` なしでは、同じプログラムが 9.0 で実行できます：

```sh
cobaltite run --dialect MF:VC-9.0 NAMES.cbl
```

```text
j f
```

## 9.0 になくなった指令と方言の名前

**9.0 では次の指令がレベル 22 にない指令として拒否されます：`HOSTSIGNS`、`DLL`、`KEEPINT`、`COMS85`、`CALLMCS`、`EDITOR`、`ENSUITE`。** 2.3 Update 2 では `DLL`、`KEEPINT`、`COMS85` が動きます。残りの 4 つはそこでも拒否されますが、それぞれ別の理由です。

```cobol
      $SET DLL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GONE.
       PROCEDURE DIVISION.
           DISPLAY "ok"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 GONE.cbl
```

```text
ok
```

```sh
cobaltite run --dialect MF:VC-9.0 GONE.cbl
```

```text
GONE.cbl:1:8: not supported: the option DLL, which is no directive of level 22: the contents of Visual COBOL and Enterprise Developer 8.0 and 9.0 do not have it
```

| 2.3 Update 2 では | 9.0 では | 9.0 で書くもの |
| --- | --- | --- |
| `$SET DIALECT"COB370"` が動く | 拒否：`not supported: the option DIALECT"COB370", which is the name of the dialect on its page in Enterprise Developer 2.1 to 2.3 Update 2 only (HRCDRHCDIRB3): from 3.0 on that page names it COBOL370, COBOL371 or COBOL372` | `$SET DIALECT"COBOL370"` |
| `$SET PERFORM-TYPE"COB370"` が動く | 拒否：`not supported: the option PERFORM-TYPE"COB370", which is the name on the page of PERFORM-TYPE of Visual COBOL and Enterprise Developer 2.1 to 4.0 only (HRCDRHCDIR53): from 5.0 on it is COBOL370 alone` | `$SET PERFORM-TYPE"COBOL370"` |
| `$SET RECMODE"COB370"` はすでに拒否：2.3 Update 1 から 11.0 のページは `COBOL370` と呼ぶ（HRCDRHCDIR5H） | 拒否 | `$SET RECMODE"COBOL370"` |

## どこにも宣言していない語への ASSIGN TO

**2.3 Update 2 では、プログラムがデータ項目 `DATFIL` を宣言していなくても `SELECT F ASSIGN TO DATFIL` はファイル `DATFIL` を開きます。9.0 では拒否されます（`UFI027`）。** 語をリテラル `"DATFIL"` に置き換えるか、`DATFIL` を宣言して `OPEN` の前にファイル名を移すか、`ASSIGN TO EXTERNAL DATFIL` と書きます。これは外部環境でファイルの名前になります（HRCDRHCDIR1D、HRLHLHPDF209）。`EXTERNAL` では名前の最後のハイフンの後の部分だけが使われます（HRLHLHPDF209）。Cobaltite はその名前を大文字にします（`EXTERNAL datfil` は `DATFIL` を開きます）。これは Cobaltite 自身の選択で、マニュアルのページは大文字小文字を述べていません。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASGN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO DATFIL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "abcd" TO FR
           WRITE FR
           CLOSE F
           DISPLAY "written"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 ASSIGN.cbl
```

```text
written
```

```sh
cobaltite run --dialect MF:VC-9.0 ASSIGN.cbl
```

```text
ASSIGN.cbl:6:31: not supported: a file assigned to DATFIL, which the program neither declares nor has anywhere else: … (UFI027 …)
```

## 値のない SSRANGE

**値のない `SSRANGE` は 3.0 から `"2"` で、それより前は `"1"` です（HRCDRHCDIR6Q）。** `"2"` では `LINKAGE SECTION` の項目の一部はその項目の中で終わらなければなりません。`"1"` では引数のレベル 01 の終わりまで届くことができます。[ほかの値と詳細](directives.md#ssrange)。

```cobol
      $SET SSRANGE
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

```sh
cobaltite run --dialect MF:VC-2.3-U2 PARTS.cbl
```

```text
ATANAKA
```

```sh
cobaltite run --dialect MF:VC-9.0 PARTS.cbl
```

```text
PARTS.cbl:22:12: FIRST-BYTE(1:7) is not within its 1 characters
```

- 2.3 Update 2 の結果にするには `$SET SSRANGE"1"` と書きます。
- 両方の実行で、Cobaltite は `run.byte-order` と `run.program-names` が仮定にすぎない規則の 1 つだと注記します。

## __unix、__windows、__native

**9.0 から Micro Focus はコンパイルするプラットフォームによって `__unix` または `__windows` を定義し、ネイティブ COBOL のために `__native` を定義します（HRLHLHCOMP0N）。2.3 Update 2 ではどれも定義されない名前です。** Cobaltite は両方のプラットフォームについて条件を計算します：枝の結果が違い、プラットフォームが与えられていないときは、実行の前に拒否します。規則ファイルで `platform` を与えるか、`--define __unix` か `--define __windows` を与えてください。`cobaltite java` は JVM のためにコンパイルして `__jvm` を定義するため、翻訳されたプログラムは `managed` を表示します。[`$IF` と `>>IF` の条件](directives.md#if-と-if-の条件)。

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

```sh
cobaltite run --dialect MF:VC-2.3-U2 PLACE.cbl
```

```text
windows
```

```sh
cobaltite run --dialect MF:VC-9.0 --define __unix PLACE.cbl
```

```text
unix
```

- `--define __unix`、`--define __windows` またはプラットフォームの規則なしでは、9.0 の実行は `not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles …` で止まります。`--define __windows` では `windows` を表示し、`--rules unix.toml` または `--rules windows.toml` ではそれぞれ `unix` または `windows` を表示して終了状態 0 になります。

## そのほかの結果と拒否の変化

| プログラムにあるもの | `MF:VC-2.3-U2` | `MF:VC-9.0` | ページ |
| --- | --- | --- | --- |
| `PIC X(8) COMP-5` を文字へ移す（4.0） | 18 桁で動く | 拒否（`UAR021`）：18 桁か 19 桁かわからない | HRLHLHPDF40Q、[数](numbers.md) |
| `RECORD DELIMITER IS LINE-SEQUENTIAL`（4.0） | 句は何もしない | 拒否（`UFI053`） | HRLHLHPDF209、[`RECORD DELIMITER`](record-delimiter.md) |
| `ODOSLIDE` で可変長の表の前にブール値のデータ項目（5.0） | 許される | 拒否 | HRCDRHCDIR4N、[指令](directives.md#odoslide-とブール項目) |
| `$SET P64` と `RETURN-CODE`（5.0） | 8 バイト | `$SET P64` の後に `RTNCODE-SIZE` か `NOP64` が続く（`RTNCODE-SIZE` は 4 か 8 バイト、`NOP64` は 4 バイト）か、規則ファイルに `platform = "unix"` がある（そのときは `NOP64` か `RTNCODE-SIZE` が別に定めない限り 8 バイト）とき以外は拒否される。`platform = "windows"` では `$SET P64` だけは拒否され、メッセージはページの食い違いを挙げ、`P64` の後に `RTNCODE-SIZE` を与えるよう言う | HRCDRHCDIR5S、[ポインタと `RETURN-CODE`](directives.md#ポインターと-return-code-の大きさ) |
| `STOP RUN GIVING` の後の項目（3.0） | 4 バイト | `RETURN-CODE` の大きさ、つまり `RTNCODE-SIZE` が決める大きさ：`platform = "unix"` では 8 バイト（そこでは既定で、`$SET P64` なしでもそう）、ただし `NOP64` か `RTNCODE-SIZE` が別に定めない限り。`platform = "windows"` では 4 バイト、ただし `NOP64` か `RTNCODE-SIZE` が別に定めない限り。`RTNCODE-SIZE"4"` は 4 バイト、`RTNCODE-SIZE"8"` は 8 バイトを、プラットフォームが unix、windows、指定なしのいずれでも与える。`$SET P64` の後に `RTNCODE-SIZE"4"` か `"8"` があればどのプラットフォームでもその大きさを与え、`$SET P64` の後に `NOP64` があればどのプラットフォームでも 4 バイトを与える。`$SET P64` だけのときは、プラットフォームの規則がなくても Windows でも拒否される（上の `$SET P64` の行のとおり） | HRLHLHPDFC06、HRCDRHCDIR5S、[実行の状態](status.md) |
| ないファイルへの `OPEN EXTEND` | ファイルを作り、状態 05 | 同じ | HRLHLHPDF209、[ファイル](files.md) |

**9.0 でプラットフォームの規則がないとき、Cobaltite は `STOP RUN GIVING` の後の項目の大きさを `RTNCODE-SIZE` から決めますが、まだ `P64` のプラットフォームの既定値（UNIX では 8 バイト、Windows では 4 バイト）を当てず、プラットフォームがわからないときに拒否もしません：`RTNCODE-SIZE` の既定の 4 バイトをとりますが、`NOP64` か `RTNCODE-SIZE` を与えない限り `LENGTH OF RETURN-CODE` はわからないとして拒否されます。** `$SET P64` も `RTNCODE-SIZE` もなければ、4 バイトの項目は実行され（その値が終了状態です）、8 バイトの項目は `RC after GIVING has to have the 4 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)` で拒否されます。`$SET RTNCODE-SIZE"2"` は 4 バイトの項目を `RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)` で拒否し 2 バイトの項目は実行され、`$SET RTNCODE-SIZE"4"` は 4 バイトを与えて 8 バイトの項目を 4 バイトのメッセージで拒否し（`platform = "unix"` でも同じ）、`$SET RTNCODE-SIZE"8"` は 8 バイトの項目を実行し、`$SET NOP64` は `platform = "unix"` でも、単独でも `$SET P64` の後でも 4 バイトを与えます。`$SET P64` だけのプログラムは上の表の `$SET P64` の行のとおり拒否されます。`P64` の後に `$SET RTNCODE-SIZE"4"` か `"8"` を書くと（同じ `$SET` 行でも後の行でも）4 か 8 バイトで実行され、`P64` の後に `$SET NOP64` を書くと 4 バイトで実行されます。プラットフォームが unix、windows、指定なしのいずれでも同じです。`$SET NOP64`（単独でも `$SET P64` の後でも）は `LENGTH OF RETURN-CODE` に `0004` を表示し、`$SET RTNCODE-SIZE"2"`、`"4"`、`"8"` はそれぞれ `0002`、`0004`、`0008` を表示します（終了状態 0）。プラットフォームの規則なしでも、`platform = "unix"` でも `platform = "windows"` でも同じです。2.3 Update 2 では 4 バイトの項目は規則なしでも実行され、`platform = "unix"` では 8 バイトの項目も実行されます（終了状態 4）。プラットフォームの規則がないか `platform = "windows"` のときは、8 バイトの項目は 4 バイトのメッセージで拒否されます（Cobaltite の 3.0 より前の `status_sizes` は `[4, area]` で、unix では area が 8 です）。`RTNCODE-SIZE` のない 2 バイトの項目は拒否されます（4 バイト、2.3 Update 2 の unix では `4 or 8 bytes`）。規則ファイルに `platform = "unix"` か `platform = "windows"` を書いてください。

## Cobaltite が示さないもの

- **`OPTIMIZECURSORS` は 3.0 から既定が `YES` で（GUID-9800783A）、`FOR UPDATE` のある `WITH HOLD` カーソルのロックを変えます。** Cobaltite はこれについて何もメッセージを出しません：`$SET SQL(OPTIMIZECURSORS=YES)` はどちらの版でも受け付け、`SQL(OPTIMIZECURSORS=NO)` は `not supported: the option SQL(OPTIMIZECURSORS=NO), with OPTIMIZECURSORS=NO, as its page (GUID-9800783A) tells only that it does what Visual COBOL did before 3.0` で拒否します。
- **7.0 から 62 KB を超えるレコードはレベル E の `COBCH0649` を出しますが、実行はできます**（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0、"Significant Changes in Release 7.0"、123 ページ）。Cobaltite はメッセージを出さず、どちらの版でもそのレコードを実行します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BIG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BIG PIC X(64000) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "ok " LENGTH OF BIG
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 BIG.cbl
```

```text
ok 000064000
```

```sh
cobaltite run --dialect MF:VC-9.0 BIG.cbl
```

```text
ok 000064000
```

- **2 つの外部プログラムが同じ名前の typedef を異なる内容で定義すると、4.0 から `COBCH1888` を出します**（Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0、"Significant Changes in Release 4.0"、133 ページ、その文は 135 ページ）。Cobaltite はこれについてメッセージを出しません。

## 8.0、9.0、10.0 の版

**8.0、9.0、10.0 では `run`、`compile`、`java`、`layout` が `--rules MF` なしで記憶域の規則を使います。3.0 から 7.0 ではまだ必要です。** 8.0 と 9.0 の記憶域のページは 11.0 と同じです（HRCDRHCDIR61、HRCDRHCDIR1T、HRCDRHCDIR83、HRLHLHPDF40N、HRLHLHPDF40Q、HRLHLHCLANU935）。10.0 の英語のページは 12.0 と同じことを言います（[注 6](../dialects/compatibility-notes/README.md#note-6)）。

- `--dialect MF:VC-9.0` は実行、コンパイル、Java への翻訳ができます。`check` は記憶域の規則について警告しません。`layout` とグラフにはオフセットと長さがあります。
- Micro Focus のどの版も同じ文法で解析されます。版は記憶域の規則、`--strict` が報告するもの、指令の既定値、実行の規則、そして何を受け付け何を拒否するかを決めます：上の結果のうち `FASTINIT`、`OCCURS DEPENDING ON` のある `INITIALIZE`、`DISPSIGN`、`SSRANGE`、`P64` と `RETURN-CODE`、`COMP-5` を文字へ移すこと、`RECORD DELIMITER`、`ODOSLIDE` は版によって変わり、9.0 からは `__unix`、`__windows`、`__native` という名前もあります。
- 版ごとに予約される語は[厳格モード](strict.md)、各版の構文とその根拠は[互換性](../dialects/compatibility/README.md)にあります。
