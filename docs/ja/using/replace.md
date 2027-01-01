# COPY REPLACING と REPLACE が変えるもの（Micro Focus）

この文書は英語版 [`docs/using/replace.md`](../../using/replace.md) の翻訳です。正式なのは英語版です。

`REPLACE` と `COPY … REPLACING` がプログラムのどの文字列を、どこまで変えるか、そして Cobaltite が拒否したときの対処を説明します。

関連：[コピーブックが見つからないとき](copybooks.md) · [方言ごとの実行](../dialects/compatibility/execution.md) · [マニュアルに定めのない動作](../unspecified-behaviour.md) · [文書の目次](../README.md#文書の目次)

**`REPLACE` がプログラムの終わりの後、注記項の中、または演算子の一部に効くことを前提にしたプログラム、または下の書き方を含むプログラムが対象です。** 何を置き換えるかは言語リファレンスのページに従います。次のプログラムにはそれぞれの場合があります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       AUTHOR. REPLACE ==AMOUNT== BY ==TOTAL==.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC 9(3) VALUE 7.
       01 SHORT-NAME PIC X(4) VALUE "abcd".
       PROCEDURE DIVISION.
           REPLACE ==(1:2)== BY ==(3:1)==
                   ==>== BY ==<==
                   =="old"== BY =="new"==.
           DISPLAY SHORT-NAME(1:2).
           IF AMOUNT >= 6 DISPLAY "large" ELSE DISPLAY "small" END-IF.
           DISPLAY "old".
           DISPLAY "it"
      -    "s".
           CALL "TAIL".
           STOP RUN.
       END PROGRAM ORDERS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAIL.
       PROCEDURE DIVISION.
           DISPLAY "old".
           GOBACK.
       END PROGRAM TAIL.
```

```
cobaltite run --dialect MF --preprocess ORDERS.cbl
```

```
c
large
new
it"s
old
```

| 文字列 | 結果 | これまでの別の結果 | ページ |
| --- | --- | --- | --- |
| 別々に翻訳されるプログラムの `END PROGRAM` より後の `REPLACE`。`END PROGRAM` が前の文と同じ行にあるときも同じ（`GOBACK. END PROGRAM ORDERS.`） | そこで終わる。次のプログラムにもう一度書く | 最後の行が `new` | HRLHLHCOMP03 |
| `AUTHOR.` の後などの注記項の中の `REPLACE` や `COPY` | 注記の一部。`OSVS` と `DOSVS` では `COPY` を処理する | 実行していた | HRLHLHCOMP03、HRLHLHCOMP02、HRLHLHDDVS01 |
| `==(1:2)==`、`==W(1:==` | コロンは単独の原文語なので一致する | 一致しなかった | HRLHLHGLOS01、HRLHLHCLANU904 |
| `==:TAG==`、`==TAG:==`、`==:==` と `:TAG:` | `:TAG:` は三つの原文語なので一致する。`==:TAG:==` と `==TAG==` はこれまでどおり一致する | `==:TAG==` は一致せず、`==:==` は二つ目のコロンにだけ一致した | HRLHLHCLANU904 |
| `>=` に対する `==>==`、`**` に対する `==*==` | 置き換えない。`>=`、`<=`、`<>`、`**` はそれぞれ一つの原文語 | `<=` | HRLHLHGLOS01 |
| `==W==` と `W_A`、`==pid==` と `#pid`。`COPY … REPLACING` でも同じ | 置き換えない。`_` と、名前の前の `#` は原文語の一部 | `==W== BY ==V==` で `V_A` になった。`#"z"` になり拒否された | HRLHLHCLANU005、tzq1742952433174 |
| `"it"` と、ハイフンのある行の `"s"` | 引用符を一つ含む定数 `"it""s"` | `its` | HRLHLHCPRO01U070 |
| `EXEC SQL` の中の `/* it's */` | 注記 | 拒否 | GUID-EA15DD4C |

- **ほかの方言：** [`REPLACE` が終わる所](#end-of-replace)は方言によります。注記項の中では、どの方言でも注記の一部です。`_` と `:TAG:` の行はどの方言にも当てはまるので、`GC`、`IBM`、`RM` でも `==W==` は `W_A` を変えません。`#` は Micro Focus だけです。ページと実測は [REPLACING と REPLACE](../dialects/compatibility/execution.md#text-words-of-replacing-and-replace) にあります。
- **対処：** 以前の結果が必要なときは、`==W_A== BY ==V_A==` のように名前全体を書くか、`LEADING ==W== BY ==V==` と書きます。演算子全体を `==>=== BY ==<===` と書きます。二つに分けた定数では、ハイフンと二組目の引用符を取るか、`"it" & "s"` と書きます。

## EXEC SQL の中の REPLACE

**Pro\*COBOL では、`REPLACE` が `EXEC SQL … END-EXEC` の文字列を変える、作る、または取り除くプログラムは拒否されます。`EXEC ORACLE`、`EXEC TOOLS`、`EXEC IAF` でも同じです。** Pro\*COBOL のガイドは `COPY` だけを述べ（GUID-0499C071）、README は構文の読み取りの誤りについてだけ `REPLACE` を挙げ（バグ 706521、903909、7288085）、CP プリプロセッサのページは `REPLACE` の影響に関する情報を返すとだけ述べています（HRPPRHPREP0F）。Pro\*COBOL が読むのが `REPLACE` の前の文字列か後の文字列かを述べたページはないので、これは点 `USR013` です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLEANUP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       PROCEDURE DIVISION.
           REPLACE ==WORK_T== BY ==ORDERS_T==.
           EXEC SQL DELETE FROM WORK_T END-EXEC.
           STOP RUN.
```

```
cobaltite check --dialect MF --sql oracle --preprocess CLEANUP.cbl
```

```
not supported: REPLACE of text in EXEC SQL, at CLEANUP.cbl:8:33
```

```
cobaltite check --dialect MF --sql oracle --unspecified USR013=unguaranteed --preprocess CLEANUP.cbl
```

- **対処：** SQL に名前をそのまま書くか、その前に `REPLACE OFF` で `REPLACE` を終えます。
- **受け入れるには、** 二つ目のコマンドで置き換えた後の文字列を使います。警告が出ます。
- **登録集に対するもの：** `REPLACE` が `COPY` の登録集の文字列の上にブロックを書く場合は、`unguaranteed` を含むどのレベルでも拒否します：[EXEC SQL と COPY](input/procobol-options.md#procobol-exec-sql-in-replacing)。
- **登録集の中の `REPLACE`：** それ自体が `COPY` の登録集にある `REPLACE` 文は、Pro\*COBOL には見えません。それがプログラムのブロックや記述項を変える場合は、どのレベルでも拒否します。プログラムのそのブロックや記述項の前に `REPLACE OFF.` を書き、文字列を最終的な内容で書いてください。

**同じ理由で、`REPLACE` が記述項を変えるホスト変数も拒否します。** それを含む集団項目、その中の項目、`PICTURE` や `OCCURS` にあるレベル 78 の記述項でも同じで、その集団項目から項目を取り除く場合も同じです。以前の Cobaltite は、このようなプログラムを実行していました。メッセージのファイル名にはフォルダーが付きます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           REPLACE ==TEXT5== BY ==PIC X(5)==.
       01 CITY TEXT5.
           REPLACE OFF.
       PROCEDURE DIVISION.
           EXEC SQL SELECT C INTO :CITY FROM PLACES END-EXEC.
           DISPLAY CITY.
           STOP RUN.
```

```
not supported: the host variable CITY, whose entry is changed by REPLACE, at NAMES.cbl: line 7
```

- **対処：** 最終的な内容で記述項を書くか（ここでは `01 CITY PIC X(5).`）、その前に `REPLACE OFF` で `REPLACE` を終えます。
- **受け入れるには、** `--unspecified USR013=unguaranteed` で、以前と同じく `REPLACE` の後の記述項を使います。警告が出ます。
- **COMP5=YES では、** 記述項がこのように変わる `COMP`、`COMP-4`、`BINARY`、`VARYING` の項目を、SQL 文が使わなくても拒否します。`==COMP== BY ==COMP-3==` のように `COMP`、`COMP-4`、`BINARY` を取り除く `REPLACE` も拒否します：[COMP5](input/procobol-options.md#procobol-comp5)。
- **影響を受けないもの：** COMP5=YES がない場合の、どの SQL 文も使わない項目と、ほかの文字列だけを変える `REPLACE`（同じ集団項目で `CITY` の隣にある項目を変えるものなど）。

## 拒否される書き方

**`COPY` や `REPLACE` に、マニュアルのページが禁じる書き方があるプログラムが対象です。実行の前にメッセージを出して止まり、`check` も報告します。** 例：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LISTING.
       PROCEDURE DIVISION.
           REPLACE ==,== BY ====.
           DISPLAY "a", "b".
           STOP RUN.
```

```
cobaltite run --dialect MF --preprocess LISTING.cbl
```

```
not supported: REPLACE ==,==: the text to replace must not be a separator comma or semicolon alone (HRLHLHCOMP03)
```

- **対処：** 区切りのコンマは何も変えないので、この `REPLACE` を取り除くか、隣の語と一緒に置き換えます。

| 書き方 | 書くべきもの | ページ |
| --- | --- | --- |
| `====`、または空白か注記だけを対象とする `REPLACE`。`COPY … REPLACING` も同じ | 原文語を含む、置き換える文字列 | HRLHLHCOMP03、HRLHLHCOMP02 |
| コンマまたはセミコロン一つだけを対象とする `REPLACE` | その前後の語も含める | HRLHLHCOMP03 |
| 定数または二つ以上の原文語を持つ `LEADING`、`TRAILING`（`LEADING ==:TAG:==` など）。後者は `IBM` と `GC` でも拒否 | 語の一部。その代わりは一つの原文語か空。`:TAG:` には `LEADING` のない `==:TAG:==` | HRLHLHCOMP02、HRLHLHCOMP03 |
| `COPY … REPLACING` で複写するコピーブックの中の `COPY … REPLACING` | どちらか一方だけに `REPLACING` | HRLHLHCOMP02 |
| 置き換えそのものが作る `COPY` 文や `REPLACE` 文 | 文をソースに直接書く | HRLHLHCOMP02、HRLHLHCOMP03 |
| ハイフンのある行の 8 から 11 桁目の文字列。`X"41"` の `X` と引用符が二行に分かれたもの（`N`、`G`、`H` も同じ） | 文字列は 12 桁目から。二つの文字は同じ行に書く | HRLHLHCPRO01U070 |
| `REPLACE` のテキストに 322 文字を超える原文語があるもの。定数は引用符も数える | 短い原文語、または `COPY … REPLACING`。そのページにはこの制限がない | HRLHLHCOMP03 |
| 自由形式で UTF-8 で 256 バイトを超える行。3.0 より前のリリースを指定したときは 250 文字を超える行で、2 バイト文字は二つと数える。注記行はこれより長くてもよい | 二行に分ける | HRLHLHINTR01U008 |

## 自由形式の長い行

**自由形式のソースに UTF-8 で 256 バイトを超える行があると影響を受けます。`--dialect` に 3.0 より前のリリースを指定したときの上限は 250 文字で、2 バイト文字は二つと数えます。** この形式のページが行の最大長を定めています（HRLHLHINTR01U008）。

- **以前は検査なし：** 行全体が読まれ、プログラムは実行されました。
- **現在：** 何も実行しないうちにメッセージを出して止まり、`check` も報告します。
- **影響なし：** 注記行、行末の空白、ほかの形式、ほかの方言。

次のプログラムにはそのような行があります。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TOTALS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(3) VALUE 0.
PROCEDURE DIVISION.
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N DISPLAY N.
STOP RUN.
```

```
cobaltite run --dialect MF --format FREE TOTALS.cbl
```

```
not supported: a line of free format with 274 bytes, as a source line has at most 256 bytes in UTF-8 (HRLHLHINTR01U008)
```

- **対処：** 定数の外で、二つの語の間の空白で改行します。ほかの文字列は変わりません。

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TOTALS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(3) VALUE 0.
PROCEDURE DIVISION.
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N
ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N ADD 1 TO N DISPLAY N.
STOP RUN.
```

表示：

```
024
```

<a id="end-of-replace"></a>

## REPLACE の終わりと、同じ行でその後にあるもの

**`END PROGRAM` より後まで効く `REPLACE`、または注記項の中の `REPLACE` を前提にしたプログラムが対象です。どの方言でも同じです。** 同じ行で `REPLACE` の後にあるものは、独立した行として読みます。別の `REPLACE`、`END PROGRAM`、`EXEC SQL`、`AUTHOR.` などの段落です。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BILLS.
       AUTHOR. SMITH. REPLACE =="net"== BY =="gross"==.
       PROCEDURE DIVISION.
           REPLACE =="EUR"== BY =="GBP"==. REPLACE OFF.
           DISPLAY "net".
           DISPLAY "EUR".
           CALL "TAXES".
           GOBACK.
       REPLACE =="tax"== BY =="duty"==. END PROGRAM BILLS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXES.
       PROCEDURE DIVISION.
           DISPLAY "tax".
           GOBACK.
       END PROGRAM TAXES.
```

```
cobaltite run --dialect IBM --preprocess BILLS.cbl
```

```
net
EUR
tax
```

| プログラム | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| 1 行に二つの `REPLACE`、または `REPLACE` と `REPLACE OFF` | 拒否 | それぞれ実行する |
| `REPLACE` と `END PROGRAM` が同じ行にあり、二つ目のプログラムが続く。下の表の最初の行の方言 | 二つ目のプログラムも置き換えた：`duty` | `REPLACE` はそこで終わる |
| `END PROGRAM` だけの行にした同じもの。これらの方言のうち、正しかった Micro Focus を除く | `duty` | `REPLACE` はそこで終わる |
| 注記項の中の `REPLACE`。すべての方言。Micro Focus では下の二つの書き方だけで、ほかは正しかった | 実行していた：`gross` | 注記の一部 |
| 1 行に `REPLACE OFF. AUTHOR. SMITH.` があり、次の行の 12 桁目以降に `REPLACE … .` があるもの。すべての方言。以前は、同じ行で `REPLACE` の後に始まる段落やプログラムを認識していなかった | 二つ目の `REPLACE` を実行していた | 注記の一部 |
| `PROGRAM-ID. BILLS. REPLACE … .` の次の行が `AUTHOR. SMITH. REPLACE OFF.`。すべての方言 | `REPLACE OFF` を実行していた | 注記の一部 |
| `AUTHOR. SMITH.` の次の行の 8 桁目から `REPLACE … .` があり、同じ行の後に `REPLACE OFF.` があるもの。すべての方言。Micro Focus では、`REPLACE OFF.` がその次の行の 12 桁目以降にあるときも同じ | `REPLACE OFF` は注記の一部だった | 実行する |
| 固定形式で、記述項の後の 73～80 桁目にある `REPLACE` | `Could not parse …` と表示して動いた | 対象にしない |
| 次の行に続く `REPLACE` の 73 桁目にある終止符 | 拒否 | `REPLACE` を終わらせない |

| 方言 | 別の `REPLACE` が先に来ないときに `REPLACE` が終わる所 |
| --- | --- |
| Micro Focus、IBM Enterprise COBOL（`--dialect` がないときも同じ）、ISO 1985、Fujitsu、RM/COBOL、ACUCOBOL-GT、NonStop | 別々に翻訳されるプログラムの `END PROGRAM` |
| GnuCOBOL、2002 年以降の ISO、ILE COBOL、Hitachi | ソースの終わり |

- **対処：** 以前の結果が必要なときは、次のプログラムの前に `REPLACE` をもう一度書き、注記項では項の前に書きます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BILLS.
       REPLACE =="net"== BY =="gross"==.
       AUTHOR. SMITH.
       PROCEDURE DIVISION.
           DISPLAY "net".
           DISPLAY "EUR".
           CALL "TAXES".
           GOBACK.
       END PROGRAM BILLS.
       REPLACE =="tax"== BY =="duty"==.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXES.
       PROCEDURE DIVISION.
           DISPLAY "tax".
           GOBACK.
       END PROGRAM TAXES.
```

```
gross
EUR
duty
```
