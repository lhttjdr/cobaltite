# 何も実行しないソース

Micro Focus のプログラムが状態 0 で終わって何も表示せず、今は拒否されるとき、または `check` がプログラムがないと言うときに、何をするかを示します。見出しがプログラム名の後ろや注記の中にあるときに何をするかと、記述項の一部だけの copybook の調べ方も示します。

関連：[CALL が見つけるプログラム](program-names.md) · [JSON 出力](json.md) · [グラフの出力](../ai/graph-export/units.md) · [文書の目次](../README.md#文書の目次)

**新しく拒否されるのは、プログラムの前のテキスト、つまり実行を始めるプログラムやクラスの見出しより前にある部またはその一部と、プログラム名の後ろや `AUTHOR.` などの後ろにテキストがある[三種類のプログラム](#three-kinds-of-programs-which-are-refused)です。** Micro Focus では以前、プログラムの前のテキストが独立したプログラムとして実行されて何もせず、後ろのプログラムは始まりませんでした。**ほかのソースの結果は以前と同じです。ただし、ファイルの名前の `CALL` はそのようなテキストを見つけなくなりました。一部には新しい警告が出ます。** 記述項の一部だけの copybook は、エラーではなくなりました。

| ソースにあるもの | 方言 | 以前の結果 | 今の結果 | すること |
| --- | --- | --- | --- | --- |
| プログラムの前のテキスト：実行を始めるソースで、プログラムの見出し `IDENTIFICATION DIVISION` より前にある環境部またはデータ部の内容、またはその見出しの重複 | Micro Focus | 状態 0 で、何も実行しない。`SELECT` と `FD` の一方だけがあるときは拒否された | `run`、`compile`、`java`、`check`、`lint` が状態 1 で拒否する | [そのテキストをメッセージが示す場所に置く](#text-before-the-program) |
| 同じテキストが `PROGRAM-ID` のすぐ前にあり、その見出しがないもの：`CLASS-CONTROL. … PROGRAM-ID. SHOW.` | Micro Focus | 拒否されたが、メッセージは原因を示さなかった。`FILE SECTION` と `SCREEN SECTION` では `check` は何も言わなかった。見出し `ENVIRONMENT DIVISION` だけの場合と、データ部のほかの節の場合は、最初の行、またはほかのソースの行と同じ | 拒否される。メッセージが原因を示す | [そのテキストをメッセージが示す場所に置く](#text-before-the-program) |
| 一つのソースの二つのプログラムの間のテキスト。それを必要とするクラスの前の `CLASS-CONTROL` | Micro Focus | 拒否されたが、メッセージは原因を示さなかった | 拒否される。メッセージが原因を示す | [そのテキストをメッセージが示す場所に置く](#text-before-the-program) |
| プログラムの前のテキストが実行のほかのソース（`run MAIN.cbl LIB.cbl` の `LIB.cbl`）にあり、以前に拒否されたものではない場合 | Micro Focus | 実行は続いた。ファイルの名前 `LIB` の `CALL` はそのテキストを見つけ、何もしなかった | 実行は続き、警告が出る。`CALL` にとってプログラム `LIB` はない：`ON EXCEPTION` を実行するか、実行がそこで止まる。`check` と `lint` は問題として知らせ、状態は 1 | 同じ。以前と同じく、ほかのソースの `CALL` がテキストの後ろのプログラムを見つけるのは、それに見出し `IDENTIFICATION DIVISION` がないときだけ。見出しがあると、テキストの中に含まれる |
| 同じものを `--rules MF` で実行する場合 | ほかの方言。`--dialect IBM` など | Micro Focus と同じ | Micro Focus と同じ。メッセージにページはない | 同じ |
| `END PROGRAM` のないプログラム `SHOW` が、環境部の節や段落、`FILE SECTION`、`SCREEN SECTION` のどれかで終わり、すぐ後ろに次のプログラムの `PROGRAM-ID` があるもの | Micro Focus | 拒否されたが、メッセージは原因を示さなかった。`FILE SECTION` と `SCREEN SECTION` では `check` は何も言わなかった | 拒否される。メッセージが原因を示す | その `PROGRAM-ID` の前に `END PROGRAM SHOW.` を書く |
| そのほかの、手続き部も `END PROGRAM` もないプログラム `SHOW` と、その後ろの別のプログラム | Micro Focus | 状態 0 で、何も実行しない | 同じで、警告が出る：`SHOW has neither a PROCEDURE DIVISION nor END PROGRAM before …, so it does nothing` | 何もしないプログラムなら `END PROGRAM SHOW.` を書く。そうでなければその `PROCEDURE DIVISION` を書く |
| 手続き部がないのに別のプログラムを含むプログラム `SHOW` | Micro Focus | 状態 0 で、何も実行しない | 同じで、警告が出る：`SHOW has no PROCEDURE DIVISION, so it does nothing, and … in it is not executed` | 内側のプログラムの前に `PROCEDURE DIVISION` を書く |
| 固定形式か可変形式で、プログラム名の後ろの同じ行、または次の行の 12 桁目以降にある見出し：`PROGRAM-ID. SHOW. PROCEDURE DIVISION.` | すべて | 見出しは注記だった。Micro Focus では状態 0 で、何も実行しない。ほかの方言は拒否した：`SHOW has no PROCEDURE DIVISION`。そこにある `LOCAL-STORAGE SECTION` や `LINKAGE SECTION` の項目は WORKING-STORAGE SECTION のものになった | 見出しは有効で、プログラムは実行される | 直すものはない：[プログラム名の後ろの見出し](#a-header-behind-the-program-name-or-in-a-comment) |
| 注記の中の見出し：`AUTHOR. ME. PROCEDURE DIVISION.`、または見出しなしでプログラム名の後ろにある文 | すべて | Micro Focus では状態 0 で、何も実行せず、何も知らせなかった。ほかの方言は拒否した：`SHOW has no PROCEDURE DIVISION` | 同じで、メッセージが場所を示す。Micro Focus では警告 | [見出しを独立した行に書く](#a-header-behind-the-program-name-or-in-a-comment) |
| 前の行が `AUTHOR. ME.` で、8 から 11 桁目に、その部の見出しなしで節、環境部の段落（`SPECIAL-NAMES. DECIMAL-POINT IS COMMA.` など）、またはレベル 01、77、78 の項目があるもの | すべて | 注記だった：`X is not defined`。その節の句も有効でなかった | 有効で、プログラムは実行される | 直すものはない |
| プログラム名の後ろの、見出しの形をした注記。`AUTHOR. ME.` の後ろの 8 から 11 桁目で始まり、見出しでない行。プログラム名の後ろの `LINKAGE SECTION` で、項目がパラメーターでないもの | すべて。二つ目は Micro Focus の `OSVS` と `DOSVS`、Hitachi、Fujitsu を除く | 実行された | 状態 1 で拒否される | [拒否される三種類のプログラム](#three-kinds-of-programs-which-are-refused) |
| 環境部またはデータ部だけのソース、またはそれに自分の `END PROGRAM` があるもの | Micro Focus | 状態 0 で、何も実行しない | 同じで、警告が出る：`a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | copybook なら直すものはない。そうでなければ `PROGRAM-ID` と `PROCEDURE DIVISION` を書く |
| 最後の `END PROGRAM` の後ろの文、または `PROGRAM-ID` のない別のプログラムのテキスト | すべて | `run` は拒否し、`check` と `lint` は何も言わなかった | `check`、`lint`、`analyze` も知らせる | プログラムに `PROGRAM-ID` を書くか、テキストを消す |
| プログラムがない：空のファイル、注記だけ、データ記述項だけ | すべて | `run` は拒否し、`check`、`lint`、`analyze` は何も言わなかった | `check`、`lint`、`analyze` が警告する：`there is no program; if this is a copybook, …`。状態は 0 のまま | copybook なら直すものはない。copybook の拡張子（`.cpy`）を付けるか、そのフォルダーを `-I` か `[copybooks]` の `paths` で指定すれば、何も出ない。`.cob` という名前の `EXEC SQL INCLUDE` のメンバーも同じ |
| 記述項や文の一部だけの copybook（`PIC X(20).` など）を、単独で、またはフォルダーごと調べる場合 | すべて | `check` と `lint` は拒否した：`Could not parse NAMEPIC.cpy`、状態 1 | 何も出ず、状態は 0。`--json` では `info` になる | [プログラムを copybook と一緒に調べる](#a-copybook-which-is-a-part-of-an-entry) |

最初の行のソースを実行するスクリプトは、以前は状態 0 を、今は 1 を受け取ります。プログラムの前にテキストがあるソースを `check` や `lint` で調べるスクリプトも同じです。ほかのソースにそのようなテキストがあると、以前は何もしなかった `CALL` で実行が止まることがあります。記述項の一部だけの copybook があるフォルダーでは、ほかに誤りがなければ、`check`、`lint`、`format`、`unknown`、`detect` の状態は以前の 1 から 0 に変わります。[理解できない記述項のテキスト](#a-copybook-which-is-a-part-of-an-entry)があるソースでは、`check` と `lint` の状態は以前の 0 から 1 に変わります。上に挙げた三種類のプログラムの状態は、以前の 0 から 1 に変わります。そのほかに状態が変わるものはありません。

<a id="text-before-the-program"></a>
## プログラムの前のテキスト

**プログラムの部の順序は一つだけです：見出し部、環境部、データ部、手続き部**（HRLHLHPDF101）。`CLASS-CONTROL` は環境部の段落です（HRLHLHOOXT04）。実行は `SHOW.cbl` で始まるので、拒否されます：

```cobol
       CLASS-CONTROL.
           Account IS CLASS "account".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```sh
cobaltite run --dialect MF SHOW.cbl
```

```text
SHOW.cbl:1:8: the text before PROGRAM-ID SHOW is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); write it behind PROGRAM-ID SHOW, each part in the division it belongs to, which is there once
```

- **対処：** メッセージのとおり、そのテキストを `PROGRAM-ID` の後ろに書きます。すると `SHOW.cbl` は `shown` を表示します：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       CLASS-CONTROL.
           Account IS CLASS "account".
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- **部も、その中の見出しも、それぞれ一度だけです。** プログラム自身にその部があるときは、テキストの見出しを除き、残りをプログラムの見出しの下に書きます。`DATA DIVISION` は環境部の後ろに置きます。
- 二つ目の見出し `IDENTIFICATION DIVISION` は消します。
- 見出し部の後ろでも、見出し `ENVIRONMENT DIVISION` は省けます。ベンダーの例もそうしています。
- 注記、指令（`$SET`、`$IF`）、`REPLACE` はプログラムの前に書けます。
- テキストが copybook にあるときは、メッセージは copybook の行を示します。

<a id="a-copybook-which-is-a-part-of-an-entry"></a>
## 記述項の一部だけの copybook

**単独で読めない copybook は、`check` と `lint` のエラーではありません。** `COPY` は語を書けるところならどこにでも書け、登録集原文だけでは正しいかどうかが分かりません（HRLHLHCOMP02）。`src/NAMEPIC.cpy` と `src/CUST.cbl`：

```cobol
           PIC X(20).
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTNAME
           COPY NAMEPIC.
       PROCEDURE DIVISION.
           MOVE "Smith" TO CUSTNAME
           DISPLAY CUSTNAME
           GOBACK.
```

```sh
cobaltite check --dialect MF --preprocess src
```

このコマンドは何も出さず、状態 0 で終わります。`--json` には、重大度が `info`、ID が `check.syntax.copybook-part` の診断が一つあり、位置は構文解析器が止まったところです。

- **単独では、誤りがあるかどうか区別できません。** プログラムを `--preprocess` を付けて調べるか、`--project` で調べてください。`--project` は、`expand = false` でなければ copybook を読みます。文の誤り（`MVOE 2 TO A.` など）は、それを複写するプログラムのエラーになります。記述項の誤り（`PIC X(20) VALU "A".` など）も同じです。`check` と `lint` は copybook の中の位置を `run` と同じ文言で示します：`src/NAMEPIC.cpy:1:27: problem: not understood: "A"`。続いて、プログラムの記述項の位置に `uncertain` として `the length of CUSTNAME is not known: part of this entry was not understood` が出ます。二回複写した copybook は一回だけ示します。
- **理解できない記述項のテキストがあると、`check` と `lint` は 1 で終わります。** プログラム自体でも copybook でも同じです。`check` の失敗で止まるスクリプトは、こうしたプログラムで止まります。`run` もこれらを拒否します。これは誤りか、Cobaltite がまだ受け付けない書き方（マネージ COBOL の `01 D type "System.DateTime".` など）です。誤りは直してください。正しい書き方でも実行や変換はできません。そのプログラムを `check` に渡すソースから外すか、`--json` を読むビルドで ID `check.syntax.not-understood` を無視してください。
- **`uncertain` にとどまり状態が 0 になるのは**、ソースを記述項の終わりまで読む間に、拒否されたもの、不明なもの、見つからないもの、実行されなかったものが見つかった場合です。その記述項は正しいかもしれません。`--preprocess` のない `COPY`、拒否された指令、`NOSUCH` の値がない `$IF NOSUCH = 1` などです。先にそれを直してください。この例では `--directives "CONSTANT NOSUCH(1)"` です。
- **`--preprocess` がないと** copybook を読みません。状態は 0 で、`CUST.cbl` に警告が出ます：`COPY NAMEPIC. in line 6 was not read, so what it brings in is not known here`。
- **copybook とみなすもの：** copybook の拡張子（`.cpy`）を持つファイル、または `COPY` が探すフォルダーにあって `PROGRAM-ID` のないファイルです。そのフォルダーは、`-I` と `[copybooks]` のもの、それに COBCPY のある方言では COBCPY のもので、`COBOPT` や `COPYPATH` で設定したものも含みます。ほかのファイルは、解析できなければエラーです。
- **今もエラーになるもの：** 解析できず、プログラム、クラス、関数などのソース単位の始まりがある copybook です。始まりとは、`PROCEDURE DIVISION USING A.` のような部の見出しか、`PROGRAM-ID` のような段落です。Micro Focus のプログラムには、ほかの見出しは要りません（HRLHLHPDF101）。
- **copybook のフォルダーにあって、見出しが一つもない Micro Focus のプログラム**は、copybook とみなされます。文だけのファイルや、`WORKING-STORAGE SECTION` で始まるファイルです。その誤りは以前は状態 1 で示されましたが、今は情報だけで、状態は 0 です。最初の部の見出し `PROCEDURE DIVISION.` か `DATA DIVISION.`、または `PROGRAM-ID` を書くか、copybook のフォルダーに置かないでください。そうすれば、またエラーになります。
- **`run`、`compile`、`java`、`check --for` は**、ソースとして渡されたそのような copybook を以前と同じく拒否します。`layout`、`flow`、`uses`、`parse`、`query`、`dialects` も同じで、`batch` は失敗に数えます。
- **`format`、`unknown`、`detect`** はその copybook の名前を示し、状態 0 で終わります（以前は 1）。`format` はそのままにして、整形しなかったファイルに数えます。`unknown` は別に数え、`detect` は `Failed` ではなく `Parts` の行に示します。言語サーバーとデスクトップアプリケーションは、このメッセージをエラーではなく情報として示します。

<a id="a-header-behind-the-program-name-or-in-a-comment"></a>
## プログラム名の後ろ、または注記の中の見出し

**プログラム名のすぐ後ろにある見出しは、その部、節、段落を始めます。同じ行でも次の行でもよく、次の行では 12 桁目から始まってもかまいません。** 自由形式でも同じです。`SHOW.cbl` は `shown` を表示します：

```cobol
       PROGRAM-ID. SHOW. PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- **ページ：** 見出しは「B 領域から始めてもよい」（HRLHLHCPRO01U984）。プログラム名の後ろの注記は、`PROGID-COMMENT` が選ぶ書き方にだけあります（HRLHLHPDFX02、HRCDRHCDIR94）。IBM と ISO 1985 は見出しを 8 から 11 桁目に求めます。このようなプログラムは実行され、`--strict` が知らせます。
- **変わること：** そこにある `LOCAL-STORAGE SECTION` のカウンターは、`CALL` のたびに最初から始まります。そこにある `SPECIAL-NAMES. DECIMAL-POINT IS COMMA.` は有効です。固定形式、可変形式、TANDEM 形式では、プログラム名の行または次の行の 12 列目以降にある `OPTIONS.` とその句は、OPTIONS 段落がある言語である GnuCOBOL と ISO 2002 以降では読まれます。Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop、ILE では今も注記です。Fujitsu と Hitachi にはページがなく、そこでも今も注記です。次の行のプログラム名の後ろの注記が終わる位置（8 列目から 11 列目。TANDEM 形式では 2 列目から 11 列目）から始まる `OPTIONS.` と、自由形式でプログラム名の後ろ（同じ行または次の行）にある `OPTIONS.` は、句があっても `OPTIONS.` だけでも、どの方言でも OPTIONS 段落です。OPTIONS の句でない語、または `OPTIONS.` だけの後ろに続けられない語は、その語のところで構文解析により止まります（`Incomplete parse`）。欠けた終止句読点は次の語で知らせます（`PROCEDURE DIVISION.`）。句と `OPTIONS.` だけは実行され、`--strict` は Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop、ILE では `does not have this options paragraph` と知らせ、GnuCOBOL、ISO 2002 以降、Fujitsu、Hitachi では何も言いません。そこにある `COPY` の copybook が見つからないときは、`--preprocess` がなくても知らせます。
- **今も注記であるもの：** 見出しの完全な形をしていない語、たとえば `PROCEDURE DIVISION OF THE OLD PROGRAM.` や `THIS IS A COMMENT.`。また、同じ部、節、段落が下の 8 から 11 桁目で始まる見出し。プログラムにはそれぞれ一つしかないためです。

**`AUTHOR.` などの後ろの 12 桁目以降にあるものは、見出しも含めて注記です。** 次のプログラムは以前と同じく何もせず、今はそのことを知らせます。Micro Focus では状態は 0 のままです：

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH. PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl:2:23: warning: SHOW has no PROCEDURE DIVISION, so it does nothing: this one is in the comment behind AUTHOR (HRLHLHPDFX01); begin it in area A, columns 8 to 11, on a line of its own
```

- 注記の中のほかの部や節も、プログラムにほかになければ知らせます：`LOCAL-STORAGE SECTION is in the comment behind AUTHOR here`。
- ほかの方言は、以前と同じく手続き部のないプログラムを拒否します。拒否のメッセージが場所を示します。
- `check` と `lint` は `uncertain` として、ID `check.program.lost-header` で知らせます。

<a id="three-kinds-of-programs-which-are-refused"></a>
### 拒否される三種類のプログラム

**これらは以前は実行され、今は `run`、`compile`、`java` が状態 1 で拒否します。**

**1. プログラム名の後ろにデータ部の節があり、その中の記述項がその節のものでない場合。** 以前は WORKING-STORAGE SECTION の項目として読まれていました。LINKAGE SECTION の項目でパラメーターでないものには、記憶領域がありません（HRLHLHPDF307）：

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. LINKAGE SECTION.
       01 WORD PIC X(5).
       PROCEDURE DIVISION.
           MOVE "shown" TO WORD
           DISPLAY WORD
           GOBACK.
```

```text
SHOW.cbl:4:28: not supported: WORD, as it does not have storage of its own
```

- `FD`、`RD`、`CD` のない記述項がある `FILE`、`REPORT`、`COMMUNICATION SECTION` と、`SCREEN SECTION` も同じです。
- **すること：** `WORKING-STORAGE SECTION` と書くか、その項目を `PROCEDURE DIVISION USING` に書きます：

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. WORKING-STORAGE SECTION.
       01 WORD PIC X(5).
       PROCEDURE DIVISION.
           MOVE "shown" TO WORD
           DISPLAY WORD
           GOBACK.
```

**2. プログラム名の後ろの注記が見出しの形をしていて、その部、節、段落がプログラムの下のほうにない場合。** `PROGID-COMMENT` がなければ、どの方言もそこに注記を持ちません（HRLHLHPDFX02）：

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. SEE THE BOOK.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl: error: 1:41: Incomplete parse.
```

- 段落の場合、たとえば `SPECIAL-NAMES. NONE.` では、メッセージは `not understood: NONE` です。
- プログラム名の後ろの同じ行、または次の行の 12 列目以降にある `OPTIONS.` は、固定形式、可変形式、TANDEM 形式では、OPTIONS 段落がある GnuCOBOL と ISO 2002 以降ではそこの見出しです。自由形式では、また次の行のプログラム名の後ろの注記が終わる位置（8 列目から 11 列目。TANDEM 形式では 2 列目から 11 列目）では、どの方言でも OPTIONS 段落として読まれます。OPTIONS の句でない語、または `OPTIONS.` だけの後ろに続けられない語は、`AUTHOR.` の後ろの独立した行と同じく、その語のところで構文解析により止まります（`Incomplete parse`）。句の後に欠けた終止句読点は次の語で知らせます（`PROCEDURE DIVISION.`）。
- **すること：** 注記行にします（自由形式では行の前に `*>` を付けます）。固定形式または可変形式では、Micro Focus で指令 `PROGID-COMMENT` を使えばそのまま残せます：

```cobol
       PROGRAM-ID. SHOW.
      * DATA DIVISION. SEE THE BOOK.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

**3. `AUTHOR.` などの後ろに、8 から 11 桁目で始まり、見出しではない行がある場合。** 「A 領域で始まる次の行が、注記でない次の項を始める」（HRLHLHPDFX01）：

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH.
       OF THE LONDON OFFICE.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl:3:8: this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header (HRLHLHPDFX01); begin it in column 12, or make it a comment line with * in column 7
```

- Micro Focus の `OSVS` と `DOSVS` では、このような行は今も注記です。Hitachi と Fujitsu でも同じです。読んだページに別の記述がないためです。そこでも見出しは注記を終わらせます。
- 言語に OPTIONS 段落があるときは、`OPTIONS.` とその句が見出しです：GnuCOBOL（cobc 3.2 での実測。INTERMEDIATE ROUNDING は手引のみ）と ISO 2002 以降です。そこでは行が注記を終わらせ、段落が読まれます。OPTIONS の句でない語、または `OPTIONS.` だけの後ろに続けられない語（`OPTIONS. NONE.` など）は、その語のところで構文解析が止め、上のメッセージではありません。句の終わりの句点がないときは、次の語のところで報告します（次の行の `PROCEDURE DIVISION.`、固定形式は 4:8、自由形式は 4:1）。Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop、ILE には OPTIONS 段落がないので、見出しでないほかの行と同じく上のメッセージが出ます。Fujitsu と Hitachi には、その段落があるかを示すページがありません：`AUTHOR.` の後ろでは以前と同じく注記のままで、`PROGRAM-ID.` の後ろの独立した行では、句があるときと同じく段落が読まれ、`OPTIONS.` だけの場合も同じで、`--strict` は何も言いません。`SPECIAL-NAMES`、`SOURCE-COMPUTER`、`OBJECT-COMPUTER`、`REPOSITORY` はどの方言でも見出しです：独立した行と同じく解析され、句は有効になり（`SPECIAL-NAMES. DECIMAL-POINT IS COMMA.`、`SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`）、その句でない語は拒否されます（`SPECIAL-NAMES. NONE.`）。
- 自由形式では、注記は以前と同じくその行で終わります。メッセージは今は理由を示します：`in free format the comment-entry of AUTHOR ends with its line`。次の行の `OPTIONS.` とその句、または `OPTIONS.` だけは、GnuCOBOL と ISO 2002 以降では読まれます。Micro Focus、IBM、ISO 1985、RM/COBOL、ACUCOBOL-GT、NonStop、ILE、Fujitsu、Hitachi では、自由形式についての上のメッセージが出ます。固定形式で始まった注記の後ろにある自由形式の行も同じで、これは以前は実行されました。
- **すること：** その行を 12 桁目から始めます：

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH.
           OF THE LONDON OFFICE.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- `check`、`lint`、エディターは問題として、ID `check.syntax.text-behind-comment` で知らせます。

## 今もプログラムであるもの

- **見出し部がない**プログラムの名前は、ファイルの名前です（HRLHLHPDFX01）。指令 `CASE` では[大文字と小文字もファイル名のとおり](program-names.md)です。`PROGRAM-ID` をテキストがない `COPY` の直後に書いているときは、それがそのプログラムの名前です（HHCLCHCALL17）。ほかの部の後にある場合や、原型（`IS EXTERNAL`、`IS PROTOTYPE`）の場合はそうではなく、従来の結果のままになります。`PROGRAM-ID` のないプログラムの `IDENTIFICATION DIVISION` の直前に `COPY` があっても独立したユニットにならず、プログラムの名前はファイルの名前のままです。`PROCEDURE DIVISION` とその後の文が必要で、その前にほかの部があってもかまいません。
- **手続き部がない**プログラムは何もしません（HRLHLHPDF601）。名前と `END PROGRAM` があるとき、またはファイルにそれだけがあるときは、警告は出ません。
