# コピーブックが見つからないとき（Micro Focus）

この文書は英語版 [`docs/using/copybooks.md`](../../using/copybooks.md) の翻訳です。正式なのは英語版です。

既存の Micro Focus プロジェクトのコピーブックを Cobaltite が見つけられるようにするために、何を設定するかを説明します：名前の大文字と小文字、フォルダー、拡張子。

関連：[方言ごとのコピーブックを探す場所とその根拠](../dialects/compatibility/sources.md#コピーブックを探す場所) · [Micro Focus の指令](input/README.md#micro-focus-の指令) · [規則ファイルと `platform`](../execution/semantic-rules.md) · [文書の目次](../README.md#文書の目次)

**最も多いのは、プログラムに `COPY custrec.` と書かれていて、ファイル名が小文字の `custrec.cpy` である場合です。プロジェクト全体に `FOLDCOPYNAME"LOWER"` を設定してください**（[設定方法](#foldcopyname-を設定する)）。設定しなければ、Micro Focus は `CUSTREC` を探します。

## メッセージから設定へ

| メッセージの内容 | 理由 | 対処 |
| --- | --- | --- |
| `Missing copybook custrec; looked for as CUSTREC, as names without quotation marks are converted to upper case with NOFOLDCOPYNAME, the default … For files in lower case set FOLDCOPYNAME"LOWER"; …` | ファイル名が小文字か大文字小文字の混在で、UNIX では `CUSTREC` は別の名前になる | [`FOLDCOPYNAME"LOWER"` を設定する](#foldcopyname-を設定する)か、[名前を引用符で囲む](#どの方法を選ぶか) |
| `COPY custrec: the platform is not known …, and Micro Focus takes … on Windows … and none on UNIX …` | どのシステムのプログラムかが Cobaltite に伝えられておらず、ここではそれによって結果が変わる | [プラットフォームを設定する](#プラットフォームを設定する)。UNIX の場合、ファイル名が小文字なら `FOLDCOPYNAME"LOWER"` も設定する |
| `Missing copybook "CustRec"`（引用符付き）、または `Missing copybook CUSTREC` だけ | 探したフォルダーに、この名前に試した拡張子を付けたファイルがない | まずファイル名と大文字小文字を比べる。ファイル名が小文字なら、プログラムが大文字の `COPY CUSTREC.` でも、[`FOLDCOPYNAME"LOWER"` を設定する](#foldcopyname-を設定する)。次に[フォルダー](#フォルダー)と[拡張子](#拡張子)を確かめる |
| `Missing copybook …; tried with the extensions of COPYEXT"cbl,CPY,", which DIALECT can set too` | `DIALECT"MF"` がこの `COPYEXT` を設定し、そこに小文字の `cpy` がない | [`DIALECT` の後に `COPYEXT` を書く](#foldcopyname-を設定する) |
| `only … is there, which is not taken: a name with a folder is looked for only in that folder …` | `COPY "sub/custrec.cpy"` は、コピーブックのパスや COBCPY では探さない | [フォルダーの付いた名前](#フォルダーの付いた名前) |
| `not supported: the option FOLDCOPYNAME, as it needs a value, …` | `FOLDCOPYNAME` に `"LOWER"` も `"UPPER"` もないか、別の値がある | [値を書く](#foldcopyname-を設定する) |
| `… and … are both candidates …` または `it is … by one reading and … by the other …` | 2 つのファイルが当てはまり、Micro Focus がどちらを取るかをマニュアルが述べていない | プログラムに拡張子を書く、`COPYEXT` を短くする、または一方のファイルを除く |
| `run` が `something is missing here: COPY …` と報告し、コピーブックについてのメッセージがない | コピーブックをまったく読んでおらず、[それがないとプログラムは実行されない](#処理されなかった-copy-はプログラムを止める) | `--preprocess` を付ける。プロジェクトでは `expand = false` を外す |
| `run` が `something is missing here: COPY …` と報告し、その前にコピーブックについてのメッセージがある | コピーブックを探したが、使わなかった | コピーブックについてのメッセージに従って直す |
| `check` が `… was not read, so what … in is not known here` と報告する | コピーブックをまったく読んでいないので、一部の結果が不確か。1 つのメッセージが、ファイルの中のこうした文をすべて表す。理解できないテキストの中の文も含み、ソースを解析できなくなった場所より後ろの文も含む。場所によらない | `--preprocess` を付ける。プロジェクトでは `expand = false` を外す |

プロジェクトで見つからないコピーブックをすべて一覧にするには、`cobaltite export --project . -o out` を実行し、`out/missing-copybooks.csv` を開きます。

## 処理されなかった COPY はプログラムを止める

**`COPY` の内容がプログラムにないとき、その `COPY` がどこにあっても、プログラムは実行されません**。どの方言でも、`run`、`compile`、`java`、`test` は何かを実行する前に拒否します。内容がなければ別のプログラムになるからです。下の例では、項目の `VALUE` がなくなります。処理されなかった `REPLACE` も同じです。

**例。** `STATE.cbl` は、項目の `VALUE` をコピーブックに置いています。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-STATE PIC X(4) COPY "VAL.CPY".
       PROCEDURE DIVISION.
           DISPLAY ORDER-STATE.
           GOBACK.
```

同じフォルダーの `VAL.CPY`：

```cobol
           VALUE "GOOD".
```

`--preprocess` がないとコピーブックは読まれず、プログラムは拒否されます。

```
cobaltite run --dialect MF STATE.cbl
```

```
STATE.cbl:5:32: something is missing here: COPY "VAL.CPY". (its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)
```

付けると、プログラムは `GOOD` を表示します。

```
cobaltite run --dialect MF --preprocess STATE.cbl
```

**影響を受けるプログラム。** 次のプログラムは、これまで内容がないまま実行されていましたが、今は止まります。

| プログラム | これまでの結果 | 対処 |
| --- | --- | --- |
| 上の例のように、データ記述項の句の後に `COPY` があり、`--preprocess` なし、または `expand = false` で実行するもの | `VALUE` や `OCCURS` など、コピーブックの内容がない項目 | `--preprocess` を付ける。プロジェクトでは `expand = false` を外す |
| 同じプログラムで `--preprocess` があるが、コピーブックが見つからない、自分自身を複写する、または拒否されるもの | 同じ結果と、コピーブックについてのメッセージ | そのメッセージに従って直す |
| PROCEDURE DIVISION の文の外、または `WITH DEBUGGING MODE` のないプログラムの `USE FOR DEBUGGING` の節に `REPLACE` があり、`--preprocess` なしで実行するもの | `REPLACE` の前のままのテキスト | `--preprocess` を付ける。何も変えない `REPLACE` なら取り除く。`REPLACE OFF` だけではプログラムは止まらない |
| そのような `USE FOR DEBUGGING` の節に `COPY` があり、`--preprocess` なしで実行するもの、またはコピーブックが見つからないもの | プログラムは実行され、その節は実行されない | `--preprocess` を付ける、またはコピーブックについてのメッセージに従って直す。その節を取り除いてもよい |
| `EXEC SQL` のブロックの中に `COPY` があり、`--preprocess` なしで実行するもの、またはコピーブックが見つからないもの | プログラムは実行され、SQL には文字列 `COPY NOPE.` が入った | OpenESQL では `--preprocess` を付け、コピーブックのフォルダーを指定する。Pro\*COBOL と Db2 はそこの `COPY` を受け付けない：[ブロックに文字列を直接書く](input/procobol-options.md#procobol-exec-sql-in-replacing) |
| `PANVALET"2"` で注釈行に `++INCLUDE` があり、`--preprocess` なしで実行するもの | そのファイルがないプログラム | `--preprocess` を付ける。ただの注釈なら `NOPANVALET-INCLUDES-IN-COMMENTS` を設定する |

**`check` と `lint` は続行し、読まなかったものがあることをファイルごとに 1 回だけ報告します。** コピーブックによって変わりうる結果は、問題（problem）ではなく「不確か」（uncertain）になります。確かな問題が残らなければ終了状態は 0 です。`check --json --for` は、プログラムを実行できないので 1 で終わります。

| このような `COPY` や `REPLACE` があるプログラムでの結果 | 報告のしかた |
| --- | --- |
| 記述項にその `COPY` がある項目の長さ | 報告しない |
| 定義されていない名前 | 不確か：コピーブックにあるかもしれない |
| レベル 01 のないレベル 05 など、記述項の順序の誤りが `COPY` の前にある | 問題、終了状態は 1 |
| 同じ誤りが `COPY` の後にある | 不確か |
| 理解できない記述項のテキスト（[source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)）が `COPY` の前にある | 問題、終了状態は 1 |
| 同じものが `COPY` のある記述項の中か後にある | 不確か、文言は同じ |
| 同じものが、実行されなかった `REPLACE` の後にある。`REPLACE` が記述項の前に単独であっても、記述項の中にあっても同じ | 不確か、文言は同じ |
| 集団項目の `PICTURE` や長さのない項目が、DATA DIVISION の `COPY` の前または後にある | 不確か |
| 一度も使われない項目（`DAT010`）など、プログラム全体が必要なもの | 報告しない |
| `COPY` の直後にあり、`IDENTIFICATION DIVISION` のないプログラムの `PROGRAM-ID` | 報告しない：`analyze` や `export` でもそのままプログラム名になる。ほかの部（手前の `ENVIRONMENT DIVISION` など）の後にある場合や、原型（`IS EXTERNAL`、`IS PROTOTYPE`）の場合は異なり、従来の結果のままになる |
| `PROGRAM-ID` のないプログラムの `IDENTIFICATION DIVISION` の直前にあり、テキストがない `COPY` | 独立したユニットにならず、ファイル名を名前とする 1 つのプログラムになる。報告せず、状態 0 |

### 読まれなかった文がどこで報告されるか

**`check` と `lint` は、読まれなかった `COPY`、`REPLACE`、`EXEC SQL INCLUDE` を、どこにあってもすべて、ファイルごとに 1 つのメッセージで報告します**。最初の文とその行、残りの文の数を示します。`SQLCA` と `SQLDA` の `INCLUDE` は、項目が分かっているので数えません。`-INC` と `++INCLUDE` も数えません。それぞれに `not supported: -INC …, as its file was not included` というメッセージがあります。このメッセージで終了状態は変わりません。

次の 2 つの例では、文が見落としやすい場所にあります。

- `PRICE.cbl` は、コピーブックがないと構文解析できません。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRICE-STATE PIC X.
           88 IS-SET VALUE "A" COPY MORE.
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

- `STOCK.cbl` では、`REPLACE` が `FD` の前にあります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK-FILE ASSIGN TO "stock.dat".
       DATA DIVISION.
       FILE SECTION.
       REPLACE ==:LEN:== BY ==4==.
       FD STOCK-FILE.
       01 STOCK-RECORD PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

```
cobaltite check --dialect MF PRICE.cbl
cobaltite check --dialect MF STOCK.cbl
```

```
PRICE.cbl: preprocessing: COPY MORE. in line 6 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false
STOCK.cbl: preprocessing: REPLACE ==:LEN:== BY ==4==. in line 9 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false
```

**影響を受けるもの。** `--preprocess` なし、または `expand = false` の `check` と `lint` は、これらの場所の文について何も報告していませんでした。

| 文 | 今の報告 | 対処 |
| --- | --- | --- |
| 構文解析できないソースの中（`PRICE.cbl`） | エラーのほかにこのメッセージ。終了状態は以前と同じ 1 | まず `--preprocess` を付ける。この例のように、足りないテキストがエラーの原因かもしれない |
| `FD` の前や理解できないテキストの中の `REPLACE`（`STOCK.cbl`） | このメッセージ。終了状態は以前と同じ 0 | `--preprocess` を付ける。付けないと `run` がプログラムを拒否する |

### 注記項の中の COPY

**`AUTHOR.` の後などの注記項の中では、Micro Focus、IBM、ILE COBOL、GnuCOBOL、Fujitsu、RM/COBOL、NonStop、ISO 1985 にとって `COPY` という語はただのテキストです**。何も取り込まず、どのコマンドもコピーブックについて報告しません。`--dialect` がないときも同じです。`OSVS` か `DOSVS` を付けた Micro Focus（HRLHLHCOMP02、HRLHLHDDVS01）、ACUCOBOL-GT、Hitachi、2002 年以降の ISO では `COPY` 文です。それぞれのページは[設計](../../../design/copy-replace.md#decisions)にあります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WRITER.
       AUTHOR. COPY WHO.
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

次のコマンドは、コピーブック `WHO` があってもなくても `RAN` を表示します。

```
cobaltite run --dialect IBM --preprocess WRITER.cbl
```

**影響を受けるもの。** 上の方言のうち Micro Focus 以外で、`--preprocess` を付けたもの、またはプロジェクトの中のプログラム：

| コピーブック | 以前の結果 | 今 | 対処 |
| --- | --- | --- | --- |
| ある | そのテキストを取り込んだ。注記の後にある別の段落や部も含む | 取り込まない。そのコピーブックだけが記述する名前は定義されていない | `COPY` を注記項の後の行に、A 領域から書く |
| 見つからない | メッセージ `Missing copybook WHO` | メッセージなし | 何もしなくてよい |

`DOSVS` を付けた Micro Focus では逆になります。この語は以前はテキストでしたが、今はコピーブックを取り込むか、見つからないと報告します。ただの文章なら、`COPY` と名前を使わずに書き直してください。

## 大文字と小文字のどちらで探すか

**Micro Focus は、引用符のない名前を大文字に変換し、引用符で囲んだ名前は書かれたとおりに使います。** `COPY … OF lib` のライブラリ名も同じです。

| プログラムの記述 | 既定で探す名前 | `FOLDCOPYNAME"LOWER"` のとき | `FOLDCOPYNAME"UPPER"` のとき |
| --- | --- | --- | --- |
| `COPY custrec.` または `COPY CUSTREC.` | `CUSTREC` | `custrec` | `CUSTREC` |
| `COPY "CustRec".` | `CustRec` | `custrec` | `CUSTREC` |
| `COPY custrec OF lib.` | フォルダー `LIB` の `CUSTREC` | `lib` の `custrec` | `LIB` の `CUSTREC` |

`CUSTREC` でファイル `custrec.cpy` が見つかるかどうかは、プログラムのプラットフォームで決まります。Cobaltite を動かすコンピューターでは決まりません。

| プラットフォーム | ファイルが `custrec.cpy` のときの `COPY custrec.` |
| --- | --- |
| `unix` | 見つからない |
| 未設定 | エラー。**Windows で動かしても同じ**：Windows なら見つかり、UNIX なら見つからないため |
| `windows` | 見つかる。大文字と小文字は区別せず、何も設定しなくてよい |

名前が大文字で拡張子が小文字のファイル `CUSTREC.cpy` は、どのプラットフォームでも見つかります。`CUSTREC.CPY` には、UNIX の場合とプラットフォームが未設定の場合に `COPYEXT"CPY,CBL"` が必要です（[拡張子](#拡張子)）。

## どの方法を選ぶか

| ファイル名 | 設定 |
| --- | --- |
| すべて小文字 | プロジェクトに `FOLDCOPYNAME"LOWER"` |
| すべて大文字 | 引用符のない名前には、拡張子が小文字（`CUSTREC.cpy`）なら何も要らない。`CUSTREC.CPY` なら、UNIX の場合とプラットフォームが未設定の場合に `COPYEXT"CPY,CBL"`（[拡張子](#拡張子)）。プログラムが引用符付きの小文字で書いている場合は `FOLDCOPYNAME"UPPER"` |
| 混在（`CustRec.cpy`）、または大文字のものと小文字のものがある | `FOLDCOPYNAME` は設定しない。そうした名前を引用符で囲み、ファイル名とまったく同じに書く：`COPY "CustRec".` |
| プログラムが Windows 用 | [`platform = "windows"`](#プラットフォームを設定する) |

- `FOLDCOPYNAME` は引用符付きの名前も、フォルダーと拡張子を含めて変換します。`"LOWER"` では、`COPY "CustRec.cpy"` は `custrec.cpy` を探し、`CustRec.cpy` を見つけません。
- まず、お使いのビルドがすでに設定していないかを確かめてください。Cobaltite は `cobol.dir` を自動で読みます。makefile、スクリプト、IDE のプロジェクトファイルは読まないので、そこにある指令を書き写してください。
- `EXEC SQL INCLUDE` は `FOLDCOPYNAME` に従いません。Pro\*COBOL では、そのフォルダーは [INCLUDE](input/procobol-options.md#procobol-include-option) で指定します。

## FOLDCOPYNAME を設定する

値 `"LOWER"` か `"UPPER"` が必要です。`FOLDCOPYNAME` だけを書くと拒否されます。次のどれか 1 か所に書きます。

**プロジェクトファイル** `cobaltite.toml`。プロジェクト全体に効きます（最もよい場所です）：

```toml
[source]
dialect = "mf"
rules = ["unix.toml"]
directives = ['FOLDCOPYNAME"LOWER"']

[copybooks]
paths = ["copy"]
```

```
cobaltite check --project . src/PROG.cbl
```

**コマンドライン**。プロジェクトを使わないときに使います。括弧の書き方も意味は同じで、どのシェルでも同じように書けます（[値に空白があるとき](input/README.md#quotation-marks-on-the-command-line)）：

```
cobaltite check --dialect MF --rules unix.toml --preprocess -I copy --directives "FOLDCOPYNAME(LOWER)" src/PROG.cbl
```

**指令ファイル** `cobol.dir`。プロジェクトのフォルダーに、プロジェクトがなければ現在のフォルダーに置きます：

```
FOLDCOPYNAME"LOWER"
```

**1 つのプログラムだけ**。最初の行の前に書き、`$` は 7 桁目（自由形式では 1 桁目）に置きます：

```cobol
      $SET FOLDCOPYNAME"LOWER"
```

- 後のものが優先します：`cobol.dir`、次に `cobaltite.toml` またはコマンドライン、最後に `$SET`。
- `DIALECT"…"` も `FOLDCOPYNAME` と `COPYEXT` を設定します。`DIALECT"MF"` は変換なしに、`DIALECT"OSVS"` などメインフレームの方言は `"UPPER"` にします。自分の設定はその後に書いてください。`DIALECT"MF"` が設定するのは `COPYEXT"cbl,CPY,"` なので、UNIX で拡張子が小文字の `.cpy` のファイルには、`FOLDCOPYNAME` のほかに `COPYEXT` も必要です（Server Express 4.0 より前では不要です。その `DIALECT"MF"` は `COPYEXT` を設定しません）：

```toml
directives = ['DIALECT"MF"', 'FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,cbl"']
```

- プロジェクトの一部のフォルダーだけに設定するには、`[[override]]` を使います。その `directives` は `[source]` のものに置き換わるので、それらのプログラムにまだ必要な指令はもう一度書いてください：

```toml
[[override]]
files = "src/old/**"
directives = ['FOLDCOPYNAME"UPPER"']
```

## プラットフォームを設定する

プラットフォームは自分の規則ファイルに書き、`cobaltite.toml` の隣に置きます。次の内容を `unix.toml` として保存してください：

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

`[source]` の `rules = ["unix.toml"]` か、`--rules unix.toml` で指定します。Windows 用のプログラムでは `platform = "windows"` と書きます。

メッセージを消すための値ではなく、プログラムをコンパイルする対象のシステムを書いてください。ファイルの行末、[実行時エラー](status.md#a-run-time-error-ends-with-255)の終了コード、`__unix` と `__windows` のどちらが定義されるかなど、ほかのこともこれで決まります（[そのすべて](../execution/semantic-rules.md)）。`platform = "unix"` はまた、レベル 16 以降と `MF` だけのときにプログラム名の既定を `CASE` にします（[UNIX での既定](program-names.md#the-default-on-unix)）。

## フォルダー

名前にフォルダーのないコピーブックは次の順に探し、最初に見つかったファイルを取ります。

| バージョン | 1 番目 | 2 番目 | 3 番目 |
| --- | --- | --- | --- |
| 4.0 以降、およびバージョンのない `MF` | 主プログラムのフォルダー | コピーブックのパス（書いた順） | COBCPY のフォルダー（書いた順） |
| 2.1 から 3.0 | コピーブックのパス | 主プログラムのフォルダー | COBCPY |
| 2.1 より前 | 主プログラムのフォルダー | コピーブックのパスと COBCPY。両者に異なるファイルがあれば、その `COPY` を拒否する | |

**Cobaltite は COBCPY を環境変数から読みません。指定してください。**

| | プロジェクト（`[copybooks]`） | コマンドライン |
| --- | --- | --- |
| コピーブックのパス | `paths = ["copy", "../shared/copy"]` | `-I copy -I ../shared/copy` |
| COBCPY | `cobcpy = ["copy", "../shared/copy"]` | `--cobcpy "$COBCPY"` |

- UNIX では、Micro Focus の `cobopt` または `COBOPT` の行 `set COBCPY=…` が、ここで与えた COBCPY の代わりになります。フォルダーが違うときは警告が出ます（[詳細](directives.md#cobol-dir-and-cobopt-by-version)）。
- 相対パスはプロジェクトのフォルダーから、コマンドラインでは現在のフォルダーからのものです。
- その下のフォルダーは探しません。コピーブックのあるフォルダーをすべて書いてください。
- `paths` にある存在しないフォルダーは、メッセージなしに飛ばされます。書き間違いがないか確かめてください。`-I` に存在しないフォルダーを指定するとエラーになります。
- コピーブックがコピーするコピーブックも同じフォルダーで探します。コピー元のコピーブックの隣では探しません。
- `COPY custrec OF lib` の `lib` は、プログラムのフォルダーと各コピーブックのパスの下にあるフォルダーです。COBCPY のフォルダーの下のものではありません。
- 指令 `COPYPATH` と `COPYSEARCH` は探すフォルダーを変えます：[詳細](../dialects/compatibility/sources.md#cobcpy-と-copypath)。
- 11.0 以降と、バージョンのない `MF` では、`COPYDIR"folder"` で、COBCPY と COPYPATH より先に探すフォルダーを加えられます。ソースの中にも書けます。

```cobol
      $SET COPYDIR"copy/new"
```

- フォルダーごとに `COPYDIR` を 1 つ書きます。プログラムのフォルダーかコピーブックのパスに同じ名前の別のファイルがあると、その `COPY` を拒否します。どちらが先かを書いた Micro Focus のページがないためです（`it is … by one reading and … by the other`）。どちらかのファイルを削除するか、もう一方のフォルダーをコピーブックのパスではなく COBCPY として指定してください。

### フォルダーの付いた名前

**`COPY "sub/custrec.cpy"` は、そのフォルダーだけで探します。** 起点は、コンパイラーの現在のフォルダー（プロジェクトではプロジェクトのフォルダー）と、主プログラムのフォルダーです。コピーブックのパスと COBCPY は使いません。これは Object COBOL 4.1（`MF:LEVEL-10`）以降と、バージョンのない `MF` に当てはまります。それより前（`MF:COBOL-3.2`、`MF:LEVEL-1` から `MF:LEVEL-9`）では、そのフォルダーの後にそれらも探します（[詳細](../dialects/compatibility/sources.md#cobcpy-と-copypath)）。

- `sub` が見つかるフォルダーでビルドがコンパイルしているなら、`cobaltite.toml` をそのフォルダーに置きます。プロジェクトがなければ、そこから Cobaltite を実行します。プログラムは変更しません。
- そうでなければ、下の例のように `COPY` を書き換えます。
- `\` がフォルダーを区切るのは `platform = "windows"` のときだけです。`/` はいつでも区切ります。

**例：フォルダーがコピーブックのパスの下にしかない場合。** ここでは `paths = ["copy"]`（または `-I copy`）では `SUB/BOOK` が見つからず、メッセージが `copy/SUB/BOOK.cpy` を示します：

```
project/cobaltite.toml
project/src/PROG.cbl         COPY "SUB/BOOK".
project/copy/SUB/BOOK.cpy
```

フォルダーを `COPY` のライブラリ名にします。ライブラリは各コピーブックのパスの下で探すので、`paths = ["copy"]` はそのままで構いません：

```cobol
           COPY BOOK OF "SUB".
```

プログラムを変更できなければ、プロジェクトを使わずに、`SUB` のあるフォルダーから Cobaltite を実行します：

```
cd project/copy
cobaltite check --dialect MF --rules ../unix.toml --preprocess ../src/PROG.cbl
```

- ライブラリは COBCPY のフォルダーの下では探しません。`copy` が `cobcpy` にあれば、`paths` に移してください。
- `FOLDCOPYNAME"LOWER"` を設定すると、フォルダーも変換されます。どちらの書き方でも `sub/book` を探します。

## 拡張子

拡張子の付いた名前 `COPY "custrec.cpy"` は、そのファイルだけを指します。拡張子のない名前では、指令 `COPYEXT` の拡張子を順に試します。

| プラットフォーム | `COPYEXT` がないとき |
| --- | --- |
| `unix` | 拡張子なし、`.cbl`、`.cpy` |
| `windows` | `.cbl`、`.cpy`。大文字と小文字は区別しない |
| 未設定 | 両方を試す。同じファイルが見つからなければならない |

**UNIX で `custrec.CPY` や `custrec.inc` のようなファイルがあるときは、`COPYEXT` を設定してください。** 拡張子の大文字と小文字も区別し、`FOLDCOPYNAME` は `COPYEXT` の拡張子を変えません。

```toml
directives = ['FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,CPY,inc"']
```

- 試すのは一覧にある拡張子だけです。`COPYEXT",cbl,cpy"` のような空の項目は、拡張子のない名前を表します。
- `cobaltite.toml` の `[copybooks]` の `extensions` は、Micro Focus の `COPY` には効きません。

## 1968 年の規格の COPY：OLDCOPY

**`OLDCOPY` があると、`01 name COPY member` または `77 name COPY member` の記述項全体を、コピーブックの最初の記述項で置き換えます。名前は `COPY` の前のもののままです。** OS/VS COBOL（`LANGLVL(1)`）のプログラムはこのように書かれています。データ記述項の外の `COPY` は、この指令がないときと同じです。

```cobol
      $SET OLDCOPY
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRODUCT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT-CODE COPY COPYPROD.
       PROCEDURE DIVISION.
           DISPLAY PRODUCT-CODE.
           GOBACK.
```

`COPYPROD.cpy`：

```cobol
       01 PROD-CD.
          05 ITEM-NAME PIC X(5) VALUE "SCREW".
          05 ITEM-NUMBER PIC 9(5) VALUE 35.
```

```
cobaltite run --dialect MF --preprocess PRODUCT.cbl
```

`SCREW00035` を表示します。`PRODUCT-CODE` は `PROD-CD` の項目を持ち、`PROD-CD` は定義されません。

- 記述項の前に `$SET OLDCOPY` を書くか、`--directives OLDCOPY` を付けます。プロジェクトでは `directives = ['OLDCOPY']` です。`$SET NOOLDCOPY` まで効きます。`DIALECT` はこれを無効にするので、その後に書いてください。
- 先に `REPLACING` を行い、そのとき名前はコピーブックのままです。最初の記述項を取り除く句 `REPLACING ==01 OLD== BY == ==` は、`OLDCOPY` のないプログラムのためのものです。
- コピーブックの中で最初の記述項を参照する名前は変わりません。`DEPENDING ON N OF OLD` には、`REPLACING OLD BY` と自分の名前を書きます。
- Pro\*COBOL にとって、このような項目の記述はコピーブックの中にあるので、ホスト変数にはできません（[EXEC SQL と COPY](input/procobol-options.md#procobol-exec-sql-in-copy)）。

**影響を受けるプログラム。** `OLDCOPY` がなければ何も変わりません。`OLDCOPY` を使い、この 2 つの形だけを持つプログラムは実行されます。次の場合は、マニュアルが結果を述べていないか、まだ対応していないので、プログラムは拒否され、メッセージは `not supported: COPY M with OLDCOPY` で始まります。

| メッセージにあるもの | 記述項 | コピーブック `M` の始まり | 書き換え |
| --- | --- | --- | --- |
| `no page tells whether it replaces an entry of level 05 or goes on with it` | `05 X COPY M.` | `PIC X(5).` | `$SET NOOLDCOPY` `05 X COPY M.` `$SET OLDCOPY` |
| `it is in the Screen Section` | `01 S COPY M.` | `01 OLD.` `05 LINE 1 VALUE "s".` | `$SET NOOLDCOPY` `01 S COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `a report group, not yet` | `01 D COPY M.` | `01 OLD TYPE DETAIL LINE PLUS 1.` `05 COLUMN 1 PIC X VALUE "x".` | `$SET NOOLDCOPY` `01 D COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `the entry of level 01 before it has no data-name` | `01 COPY M.` | `NAMED PIC X(5).` | `$SET NOOLDCOPY` `01 COPY M.` `$SET OLDCOPY` |
| `the entry before it has REDEFINES` | `01 X REDEFINES Y COPY M.` | `01 OLD.` `05 R PIC X(4).` | `$SET NOOLDCOPY` `01 X REDEFINES Y COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `the entry before it has more than its level-number and its data-name` | `01 X PIC X(4) COPY M.` | `VALUE "abcd".` | `$SET NOOLDCOPY` `01 X PIC X(4) COPY M.` `$SET OLDCOPY` |
| `the copybook begins with COPY ELEM, not with an entry` | `01 X COPY M.` | `COPY ELEM.` | `01 X COPY ELEM.` |
| `the copybook begins with PIC, not with a data description entry` | `01 X COPY M.` | `PIC X(5).` | `$SET NOOLDCOPY` `01 X COPY M.` `$SET OLDCOPY` |
| `after REPLACING the copybook begins with PIC` | `01 X COPY M REPLACING ==01 OLD== BY == ==.` | `01 OLD PIC X(5).` | `01 X COPY M.` |
| `the copybook begins with an entry of level 05, not 01 or 77` | `01 X COPY M.` | `05 F PIC X(5).` | `01 X.` `COPY M.` |
| `the entry has level 77, that of the copybook 01 and items below it` | `77 X COPY M.` | `01 OLD.` `05 F PIC X(5).` | `01 X COPY M.` |
| `the first entry of the copybook has no data-name` | `01 X COPY M.` | `01 FILLER PIC X(5).` | `$SET NOOLDCOPY` `01 X COPY M REPLACING ==01 FILLER== BY == ==.` `$SET OLDCOPY` |

記述項の代わりに、最後の列のものを書きます。それぞれの部分を 1 行に書きます。`PREFIXING`、`SUFFIXING`、`JOINING` のある `COPY` には `REPLACING` を併記できません。そのときはメッセージのとおり、レベル番号と名前をコピーブックから取り除いてください。

## プロジェクトの完全な例

UNIX 用のプログラムが `src` に、小文字のコピーブックが `copy` と `../shared/copy` にあり、その一部は拡張子が `.inc` です。`unix.toml` は[上](#プラットフォームを設定する)と同じです：

```toml
[project]
sources = ["src"]

[source]
format = "fixed"
dialect = "mf"
rules = ["unix.toml"]
directives = ['FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,cbl,inc"']

[copybooks]
paths = ["copy", "../shared/copy"]
```

**1 つの `cobaltite.toml` がすべてのコマンドに効きます**：`--project <フォルダー>` を付けた `check`、`lint`、`run`、`java`、`compile`、`export`、`find`、`analyze`、それに言語サーバーとデスクトップアプリケーションです。`--project` を付けると、`--directives`、`--rules`、`-I` などのオプションは拒否されます。このファイルに書いてください。

`--json` の出力では、見つからないコピーブックは `id` が `check.preprocessing.problem` の診断になり、テキストは同じです（[json](json.md)）。
