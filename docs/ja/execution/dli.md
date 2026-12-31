# IMS の DL/I を持つプログラムの実行

この文書は英語版 [`docs/execution/dli.md`](../../execution/dli.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `78f4056` です。

`cobaltite run` が IMS の DL/I を持つプログラムを IMS なしでどう実行するかを説明します。

関連：[input](../using/input/README.md) · [cics](cics.md) · [文書の目次](../README.md#文書の目次)

`EXEC DLI`、または `CALL 'CBLTDLI'` や `CALL 'AIBTDLI'` を持つプログラムは、IMS なしで実行されます。IMS がプログラムに与えるものは、[入力の記述](../using/input/README.md)のテーブル `ims` に書きます：PCB を持つ PSB、セグメントを持つデータベース、入力メッセージです。呼び出しとコマンドは、これらのデータベースを検索し、変更します。出ていくもの（出力メッセージやチェックポイントなど）は標準出力に書き出します。記述にないものは、それを名指しするエラーになり、推測で補うことは決してありません。

```
cobaltite run --input orders.toml ORDERS.cbl
```

```toml
format = 1

[ims]
psb = "ORDPSB"                         # only for SCHD in CICS

[[ims.pcbs]]                           # in the order of the PSB
type = "io"
[[ims.pcbs]]
type = "db"
name = "SHOP"                          # PCBNAME, for the AIB
database = "SHOPDB"
procopt = "AP"                         # "A" if it is not there

[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 10, key = { name = "CUSTNO", start = 1, length = 3 },
    fields = [{ name = "CNAME", start = 4, length = 7 }] },
  { name = "ORDER", parent = "CUST", length = 8, key = { name = "ORDNO", start = 1, length = 4 } },
  { name = "NOTE", parent = "CUST", length = [6, 40] },     # variable: LL first
]
records = [
  ["CUST", "001ALICE  "], ["ORDER", "0001AAAA"],
  ["CUST", "002BOB    "], ["NOTE", { hex = "000A" }, "HELLO!"],
]
```

根拠は IBM の IMS Application Programming APIs と IMS Application Programming です。IMS と比較したものは何もありません。

## 記述

文字は、テキスト、`{ hex = "00FF" }`、またはそれらを順に並べたリストです。

| `ims` の中 | |
| --- | --- |
| `psb` | PSB の名前。CICS では `EXEC DLI SCHD` がこれを指定しなければなりません |
| `pcbs` | PSB の順の PCB：まず I/O PCB（あれば）、次に代替 PCB、次に DB PCB |
| `databases` | `name`、`organization`（`HSAM`、`SHSAM`、`HISAM`、`SHISAM`、`HIDAM`、`PHIDAM`、`HDAM`、`PHDAM`、`DEDB`）、`segments`、`records` |
| `messages` | 入力メッセージ。プログラムが受け取る順です：`terminal`、そして `text` か `segments`。プログラムが参照するなら `user`、`group`、`mod` も |
| `mode` | MODE=SNGL と同じく各メッセージが一つの作業単位なら `"single"`、チェックポイントだけが作業単位を終わらせるなら `"multiple"`。メッセージが複数ある場合に必要です |
| `status` | 状況コードで終わる呼び出しとコマンド。後述を参照してください |

| PCB の中 | |
| --- | --- |
| `type` | `"io"`、`"alternate"`、`"db"` |
| `name` | AIB が指定する PCBNAME。I/O PCB は `IOPCB` です |
| `database`、`procopt`、`segments` | DB PCB 用：データベース、PROCOPT、センシティブセグメントの名前（なければすべて） |
| `destination`、`modifiable`、`express` | 代替 PCB 用：LTERM、`CHNG` がそれを変更できるかどうか、`PURG` がすぐに送信するかどうか |

セグメントは、`name`、`parent`（ルートにはありません）、`length`、`key`（`name`、`start`（1 が最初のバイト）、`length`、そして複数が同じキーを持ちうる場合は `unique = false`）、そしてセグメント検索引数と `WHERE` が指定できる `fields` を持ちます。可変長のセグメントは `length = [shortest, longest]` を持ち、2 バイトの長さで始まります。`insert` は `"first"`、`"last"`、`"here"` で、DBD の RULES と同じく、ほかと同じキーを持つセグメントや、キーのないセグメントを `ISRT` がどこに置くかを指定します。なければ最後です。コマンドコード `F` または `FIRST` は `"here"` に、`L` または `LAST` は `"here"` と `"first"` に効きます。ルートでは `HDAM` と `PHDAM` だけに効きます。セグメントは階層順に並びます：あるセグメントの子はそのセグメントの後、同じレベルの次のセグメントの前です。

`records` は、階層順に並べたデータベースのセグメントです：それぞれがその親の後に来ます。

```toml
[[ims.status]]
call = "GU SHOP CUST ..."             # the function, the PCB, the segments; `...` stands for anything
status = "AO"
repeat = true                         # each time, not only once
```

このような状況の PCB は、PCB の名前、それがなければ DB PCB ではデータベースの名前、`IOPCB`、または宛先です。そのような呼び出しはほかに何もしません。記述のうち使われなかったものは最後に報告されます。

## 書き出されるもの

```
DL/I message to LTERM1: 'OK, SHIPPED'
DL/I message to PRINTER1 MOD(MOD1): 'line 1' 'line 2'
DL/I CHKP 'CHKP0001'
DL/I SYNC
DL/I ROLB
DL/I LOG X'A1' 'text'
```

出力メッセージは作業単位が終わるときに書き出されます：チェックポイント、`SYNC`、`mode = "single"` での次のメッセージ、CICS の同期点、そしてプログラムの正常終了の時点です。`ROLB` はそれらとデータベースの変更を破棄します。高速 PCB のメッセージは `PURG` の時点で書き出されます。

## 呼び出しとコマンド

| | 状態 |
| --- | --- |
| パラメータとしての PCB：`ENTRY 'DLITCBL' USING`、`PROCEDURE DIVISION USING` | ✔ 記述の PCB がその順で対応します |
| 引数の個数付きまたはなしの `CALL 'CBLTDLI'` | ✔ `RETURNING` の後の項目は、形式にないので拒否します（[UCA040](../unspecified-behaviour.md#登録済みの点)） |
| `CALL 'AIBTDLI'` | ✔ PCB はその名前で。`AIBRETRN`、`AIBREASN`、`AIBOAUSE`、および `AIBRSA1` の PCB のアドレスを設定します |
| `GU`、`GHU`、`GN`、`GHN`、`GNP`、`GHNP`、`ISRT`、`REPL`、`DLET` | ✔ セグメント検索引数付き。`=`、`>=`、`<=`、`>`、`<`、`NE` とそれらの別の綴り、`*` `&` `+` `\|` による修飾を含みます |
| コマンドコード `D`、`F`、`L`、`N`、`P`、`U`、`V`、`C`、`Q`、`-` | ✔ `Q` のロッククラスは検査します。それ以外は、ほかのプログラムによってロックされることはありません |
| メッセージ：I/O PCB と代替 PCB による `GU`、`GN`、`ISRT`、`PURG`、`CHNG` | ✔ |
| `CHKP`、`SYNC`、`ROLB`、`ROLL`、`LOG`、`XRST`、`DEQ` | ✔ `XRST` は通常の開始の場合だけ。シンボリック `CHKP` は `XRST` の後だけ。`ROLL` はプログラムを U0778 で終了させます |
| `EXEC DLI GU`、`GN`、`GNP`、`ISRT`、`REPL`、`DLET` | ✔ `SEGMENT`、`WHERE`、`FIELDLENGTH`、`KEYS`、`KEYLENGTH`、`INTO`、`FROM`、`SEGLENGTH`、`FIRST`、`LAST`、`CURRENT`、`SETPARENT`、`LOCKED`、`LOCKCLASS`、`KEYFEEDBACK`、`FEEDBACKLEN`、およびパス付き。連結キーより短い `KEYS` は拒否（[UDL004](../unspecified-behaviour.md#登録済みの点)） |
| `EXEC DLI SCHD`、`TERM` | ✔ CICS の中だけ。`SYSSERVE` と `NODHABEND` 付き |
| `EXEC DLI CHKP`、`SYMCHKP`、`XRST`、`ROLB`、`ROLL`、`LOG`、`DEQ`、`ACCEPT`、`QUERY`、`REFRESH`、`RETRIEVE` | ✔ |
| DIB：`DIBSTAT`、`DIBSEGM`、`DIBSEGLV`、`DIBKFBL`、`DIBDBDNM`、`DIBDBORG` | ✔ `DIBVER` は設定しません |
| `LOAD`、PROCOPT `L`、`POS`、`STAT`、`SETS`、`SETU`、`ROLS`、`INIT`、`INQY`、`GSCD`、`ICAL`、`APSB`、その他の呼び出し | ✘ |
| サブセットポインタ（`MOVENEXT`、`GETFIRST`、`SET`、`SETCOND`、`SETZERO`、コマンドコード `M`、`R`、`S`、`W`、`Z`）、`OFFSET`、論理関係、二次索引、GSAM | ✘ |
| CICS の中の `CALL 'CBLTDLI'` と `'AIBTDLI'`。呼び出し `PCB` と UIB を使うもの | ✘ |
| 独立 AND `#` | ✘ |

`CALL` は使うバイトだけに値を求め、何かをする前に調べます：[一部だけ値を入れた I/O 域](../using/input/README.md#一部だけ値を入れた-io-域)。

サポートしない呼び出し、コマンド、オプションは、その名前を挙げて拒否します（エラーにします）。Java への変換は `EXEC DLI` を拒否します。

## 仕組み

- 各 PCB のデータベース中の位置は、IMS が記述するとおりに保持します：Get の後はそのセグメントの直後、`DLET` の後は削除したセグメントがあった場所、`ISRT` の後は新しいセグメントの後、状況 `GE` の後は最後に調べたセグメントの後です。`GB` は先頭からやり直します。親子関係（parentage）は `GU` と `GN`、または `P` と `SETPARENT` で設定します。何も見つからない `GU` や `GN` は親子関係を終わらせ、`P` によるものも同じです。ただし `GE` の後で、`P` か `SETPARENT` のあるレベルが見つかっていれば、そのレベルのセグメントが親になります。拒否された `GU` や `GN` は親子関係を終わらせ、その呼び出しの `P` も設定しません。親の下にないセグメントの `ISRT` は、`GU` と `GN` による親子関係を終わらせ、`P` と `SETPARENT` によるものは終わらせません。`CHKP`、`SYNC`、`ROLB` はすべての位置を失わせます。
- 上位のレベルに対するセグメント検索引数のない `GU` は、そのレベルで PCB がいるセグメントがあれば、その下にとどまります。一意キーの `=` による修飾は、その親の下の一つのセグメントだけを調べます。
- `HDAM`、`PHDAM`、`DEDB` のルートは `records` の順です。ランダマイジングルーチンの順序は分からないからです。ルートを挿入した後でほかのルートへ進むことは拒否します。
- `REPL` と `DLET` には、同じ PCB での Get Hold が先に必要で、なければ `DJ` です。その PCB へのほかの呼び出しは、拒否されたものも、保持を終わらせます。`REPL` の後は、その状況にかかわらず、さらに `REPL` をいくつでも、`DLET` を一つ続けられます。`EXEC DLI` では Get ごとに `REPL` か `DLET` は一つです。キーを変更する `REPL` は `DA` を返します。
- `EXEC DLI` は DIB を設定します。IMS がプログラムに返さない状況はプログラムを終了させます：バッチでは U1041、CICS では DHxx アベンドです。そのアベンドは、コードが分からないので、ここでは `HANDLE ABEND` が受け取るものではありません。
- CICS では、`SCHD` がほかのコマンドより先に来て、`SYNCPOINT` または `TERM` がコミットして PSB を終わらせます。`SYSSERVE` がなければ、I/O PCB は `USING PCB(n)` の PCB に含まれません。
- `USING PCB` のない `EXEC DLI` は、PSB の唯一の DB PCB に対するものです。DB PCB が複数あれば拒否します。
- 状況 `AM` は PROCOPT から来ます：機能に対しては `G`、`I`、`R`、`D`、`A`、パス呼び出しに対しては `P` です。
- I/O PCB の `GU` は、`now` からの日付と時刻、順序番号、`mod`、`user`、`group` を設定します。拡張タイムスタンプのタイムゾーンのオフセットは設定しません。
- バイトは、プログラムのほかの部分と同じく ASCII または UTF-8 であり、EBCDIC ではないので、キーはこの順序です。
- IMS の名前は ASCII です。記述の名前（`must have from 1 to 8 characters of ASCII`）と、プログラムがバイトで与える名前をバイトとして比べます。
  - ほかのバイトを含む名前（Shift_JIS や EUC-JP で読んだソースの日本語の文字や、文字でないバイト）は何も指さないので、呼び出しは IMS が知らない名前に対して終えるとおりに終わります：SSA のセグメントなら `AC`、そのフィールドなら `AK`、機能なら `AD`。別の文字としては決して読みません（U+FFFD として読むとそうなります）。
  - ASCII でない宛先への `CHNG` は拒否されます。
  - テスト `names_which_are_not_ascii_name_nothing`、`names_of_the_description_are_ascii`、`chng_to_a_destination_which_is_not_ascii`（crates/cobaltite-interp/tests/dli.rs）。
- `CHARSET"EBCDIC"` では、`EXEC DLI` はプログラムのコンパイル時に、記述の `ims` はプログラムの開始前に拒否するので、`CALL 'CBLTDLI'` も拒否します。記述のセグメントとキー、プログラムの機能コード、セグメント名、検索引数、DIB と PCB の状況コードと名前は変換されません。

<a id="calls-which-changed"></a>

## 以前の Cobaltite と結果が違う呼び出し

| 影響を受けるプログラム | 以前の Cobaltite | 現在 | 対処 |
| --- | --- | --- | --- |
| `REPL` の後の `REPL` か `DLET`：`DJ` を期待する | `DJ`。データベースは変わらない | 空白で、変更が行われる。`EXEC DLI` は以前と同じく Get ごとに `REPL` は一つ | 最初の状況を調べる。二つ目の呼び出しを書かない |
| 検索引数の誤りなどで拒否された、同じ PCB の呼び出しの後の `REPL` か `DLET` | 空白 | `DJ` | `REPL` の前にもう一度 Get Hold |
| `insert = "here"` のセグメントの `ISRT` の `F`、`L`、`FIRST`、`LAST`、または `"first"` での `L` と `LAST` | コードは使われず、何も知らせなかった | 最初か最後の場所 | 以前の順序にするにはコードを書かない |
| `HDAM`、`PHDAM`、`DEDB` の同じキーのルート：`insert = "first"` か `"here"` での `ISRT`。`HDAM` と `PHDAM` では `F` 付きも | それらの後 | それらの前 | `insert = "last"` |
| 同じ型のセグメントがすでにある `insert = "here"` のセグメントの `ISRT` で `F` と `L` を一緒に使う | 使われなかった | 止まる（`UDL005`） | どちらか一つ |
| `P`、`SETPARENT`：コードのレベルより下で `GE` に終わる `GU`、`GN`、`GNP`、そして `GNP` | `GP`。`GNP` では前の親の下の次のもの。`EXEC DLI` はプログラムを終わらせた | コードのあるセグメントの従属セグメント | 最初の呼び出しの状況を調べる |
| 検索引数の誤りなどで拒否された `GU`、`GN`、`GHU`、`GHN` の後の `GNP` | 前の親の下の次のもの | `GP` | 最初の呼び出しの状況を調べる。もう一度 `GU` か `GN` |
| 親の下にないセグメントの `ISRT` の後の `GNP` | 前の親の下の次のもの、または `GE` | `GP`。`EXEC DLI` は `GP` を受け取らないので、プログラムが終わる | もう一度 `GU` か `GN`、または親に `P` か `SETPARENT` |
| `P` と別のところの `ISRT` の後の、検索引数付きの `GNP` | PCB のキーとレベルが誤り、またはクラッシュ | そのセグメントのもの。修飾された引数のレベルに位置がなければ `GE` | 親とその上の引数を書かない |
| 検索引数のない `ISRT`：`AJ` を調べる | `AJ` | `AH` | `AH` を調べる |

例は次の入力の記述とプログラムを使います。それぞれの呼び出しは `GOBACK` の前に入ります：

```toml
format = 1

[ims]
[[ims.pcbs]]
type = "db"
name = "SHOP"
database = "SHOPDB"
procopt = "AP"

[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 6, key = { name = "CUSTNO", start = 1, length = 3 } },
  { name = "ORDER", parent = "CUST", length = 6, key = { name = "ORDNO", start = 1, length = 4 } },
  { name = "ITEM", parent = "ORDER", length = 5 },
  { name = "NOTE", parent = "CUST", length = 5, insert = "here" },
]
records = [
  ["CUST", "001AAA"], ["ORDER", "0001AA"], ["ITEM", "item1"], ["NOTE", "note1"], ["NOTE", "note2"],
  ["CUST", "002BBB"], ["NOTE", "note3"],
]
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOLDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GU PIC X(4) VALUE 'GU'.
       01 GHU PIC X(4) VALUE 'GHU'.
       01 GN PIC X(4) VALUE 'GN'.
       01 GNP PIC X(4) VALUE 'GNP'.
       01 ISRT PIC X(4) VALUE 'ISRT'.
       01 REPL PIC X(4) VALUE 'REPL'.
       01 SEGM PIC X(12).
       LINKAGE SECTION.
       01 SHOP-PCB.
          05 FILLER PIC X(10).
          05 STAT PIC XX.
          05 FILLER PIC X(24).
       PROCEDURE DIVISION USING SHOP-PCB.
           GOBACK.
       SHOW-IT.
           IF STAT = SPACES
               DISPLAY '[' STAT '] ' SEGM(1:6) '|'
           ELSE
               DISPLAY '[' STAT ']'
           END-IF.
```

**一つの Get Hold の後のいくつかの呼び出し。**「After one Get Hold call, multiple REPL calls or a DLET call following a REPL call are valid, but multiple DLET calls are not」（IMS/ESA 6 Messages and Codes、GC26-8739-05、1028 ページ）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE '001XXX' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
           MOVE '001YYY' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
```

結果：

```
[  ] 001AAA|
[  ] 001XXX|
[  ] 001YYY|
```

**拒否された呼び出しも保持を終わらせます。** その PCB のほかの呼び出しと同じです（IMS 13 Application Programming APIs、SC19-3647-01、8-9、15 ページ）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GN SHOP-PCB SEGM
               'NONE    '
           PERFORM SHOW-IT
           MOVE '001XXX' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
```

結果：

```
[  ] 001AAA|
[AC]
[DJ]
```

**`L` と `insert = "here"`**：新しい NOTE は最後になります（SC19-3647-01、28、220 ページ）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    '
           PERFORM SHOW-IT
           MOVE 'note9' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *L'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *L'
           PERFORM SHOW-IT
```

結果：

```
[  ] note1 |
[  ] note9 |
[  ] note9 |
```

**`F` と `L` を一緒に**（`UDL005`）。どちらか一つを書きます：

```cobol
           MOVE 'note9' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *FL'
           PERFORM SHOW-IT
```

結果：

```
not supported: ISRT of NOTE, which has insert = "here", with the command codes F and L together, as no manual tells which of them counts
```

**満たされたレベルの `P` は `GE` の後も有効です**（SC19-3647-01、222 ページ）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    *P(CUSTNO  = 002)'
               'ORDER   '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

結果：

```
[GE]
[  ] note3 |
```

**拒否された `GU` か `GN` は親子関係を終わらせます**：「An unsuccessful GU or GN call cancels parentage」（SC19-3647-01、18 ページ）。`P` によるものも同じです（222 ページ）：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GN SHOP-PCB SEGM
               'NONE    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

結果：

```
[  ] 001AAA|
[AC]
[GP]
```

**別のところの `ISRT` は親子関係を終わらせます**（SC19-3647-01、18 ページ）。最初の呼び出しが `CUST    *P(CUSTNO  = 002)` なら残り、`GNP` は `note3` を与えます：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 002)'
           PERFORM SHOW-IT
           MOVE '0009XX' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'ORDER   '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

結果：

```
[  ] 002BBB|
[  ] 0009XX|
[GP]
```

**そのような `ISRT` の後の、親の引数を持つ `GNP`**：位置は新しいルートにあるので、ORDER のレベルには位置がありません。その引数がなければ、親の下を探します：

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'ORDER   *P(ORDNO   = 0001)'
               'ITEM    '
           PERFORM SHOW-IT
           MOVE '000NEW' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
               'ORDER   (ORDNO   = 0001)'
               'ITEM    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
               'ITEM    '
           PERFORM SHOW-IT
```

結果：

```
[  ] item1 |
[  ] 000NEW|
[GE]
[  ] item1 |
```

**検索引数のない `ISRT`**（GC26-8739-05、1020 ページ）。セグメントを、`CUST` と四つの空白で指定します：

```cobol
           MOVE '003CCC' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
           PERFORM SHOW-IT
```

結果：

```
[AH]
```
