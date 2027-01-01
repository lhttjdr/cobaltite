# プログラムの実行

[English](../../../dialects/compatibility/execution.md) · [简体中文](../../../zh/dialects/compatibility/execution.md) · 日本語

この文書は英語版 [`docs/dialects/compatibility/execution.md`](../../../dialects/compatibility/execution.md) の翻訳です。正式なのは英語版です。

[バージョンとサポート範囲](README.md) の一部です。関連：[文書の目次](../../README.md#文書の目次)

`cobaltite run` は、サポートしていないものを含むプログラムを拒否（エラーに）します。既定の `--dialect IBM`、`--dialect MF`、`--dialect GC`、`--dialect ISO:1985` の規則に従い、その他の方言は拒否します。

- IBM と Micro Focus の規則はそれぞれのマニュアルによるもので、GnuCOBOL の規則は cobc 3.2 が既定の構成で行うものです。規格については[前述](README.md#方言とバージョン)の ¹¹ を参照してください。
- `--dialect RM` には RM/COBOL の記憶の規則と、実行の規則 63 のうちマニュアルによる 36 があります（[RM-run.toml](../../../../crates/cobaltite-rules/rules/RM-run.toml)）。中間結果が何桁を保つかなど、残りはマニュアルにないため、そのプログラムはこれらの規則の名前とともに拒否されます。
- `--dialect HITACHI` には、マニュアルとそのマニュアルが挙げる規格による実行の規則があります（[HITACHI-run.toml](../../../../crates/cobaltite-rules/rules/HITACHI-run.toml)、[HITACHI.toml](../../../../crates/cobaltite-rules/rules/HITACHI.toml)）：プログラムは値のある規則で実行します。ファイルはまだ実装しておらず、ファイルを持つプログラムはファイルの規則に値があるまで拒否されます。値のない規則に依存するものは、名とページとともに拒否されます。`run.communication` は `"none"` です：Hitachi の `CD`、`SEND`、`RECEIVE` は OpenTP1 のもので、OpenTP1 のうち実行するのは `CALL` インタフェースだけで、`MF` などほかの方言の規則が必要です（[input.md](../../using/input/README.md#opentp1)）。これらの文は実行しません。
- `--dialect FUJITSU` にはマニュアルによる `run.communication` だけがあります（[FUJITSU-run.toml](../../../../crates/cobaltite-rules/rules/FUJITSU-run.toml)）：標準の通信モジュールはありません。ほかの規則はまだ分からないため、そのプログラムはこれらの規則の名前とともに拒否されます。

IBM と GnuCOBOL が異なる点は [run.rs](../../../../crates/cobaltite-rules/src/run.rs) に一覧があります。無効な数値と範囲外の添字は、どちらでもエラーでプログラムを終了させます。`USING` または `GIVING` のファイルが読み書きできない場合も、そのファイルの `USE` 手続きがなければ同様です（GnuCOBOL を除く。[sort-files.md](../../using/sort-files.md) を参照）。開けない場合に限り、GnuCOBOL はそのファイルを除外し、`SORT-RETURN` に 16 を入れます。

`--input` を付けると、入力はそれを記述したファイルから来ます。[input.md](../../using/input/README.md) を参照してください。そこに書かれていないものはエラーです。`--input` がない場合、与えられたソースにないプログラムの `CALL` も、`ON EXCEPTION` がない限りエラーです。

## BY VALUE と RETURNING

これは規則 `by-value` です。IBM のマニュアルや cobc が未定義のままにしている点は推測しません：プログラムは拒否されるか、`CALL` の時点でエラーで終了します。

| | IBM、その Language Reference による | GnuCOBOL、cobc 3.2 の動作 |
| --- | --- | --- |
| `BY VALUE` | 2 進項目、`COMP-1`、`COMP-2`、1 文字（国別文字も含む）、`LENGTH OF`、9 桁までの整数は 4 バイトとして、浮動小数点定数は `COMP-2` として | 任意の数値を、小数点を除いた 8 バイトの整数として：-1.25 は -125 として渡される。`COMP-3` と `DISPLAY` の項目では、そのうち最後の 4 バイトだけが使われる。`COMP-1` と `COMP-2` はそのまま。その他の項目は `BY CONTENT` で渡される |
| パラメータ | 同じく `BY VALUE` で、大きさと種類が同じもの | 同じく `BY VALUE` で、`COMP-5`（短くてもよい）、または同じ `COMP-1` か `COMP-2` |
| `BY REFERENCE` または `BY CONTENT` の数字定数 | 拒否 | 4 バイトの `COMP-5` 項目。小数部がある場合や大きい場合は 8 バイト |
| `CALL ... RETURNING` | 相手のプログラムの見出しの `RETURNING` の後の項目。同じ記述が必要。`MOVE` の規則で戻る（Enterprise COBOL 6.5、332 ページ）ので、編集項目はもう一度編集される | 相手のプログラムの `RETURN-CODE` |
| プログラムがその項目の添字を変えたとき | プログラムが戻ったときに添字が指す要素。値は `MOVE` の規則で転記され、添字と長さは "evaluated immediately before the data is moved into that receiving field"（Enterprise COBOL 6.4 Language Reference の 323 ページと 401 ページ） | プログラムが戻ったときに添字が指す要素 |
| 見出しの `RETURNING` | 呼び出されるプログラムで、入れ子でないもの | 拒否：cobc はその項目に記憶域を割り当てず、使うとクラッシュする |

RM/COBOL について（`by-value = "giving-by-reference"`、RM/COBOL 12 の Language Reference Manual の 189-191 ページと 283 ページ）：`BY VALUE` はありません。`CALL` と見出しの `GIVING` または `RETURNING` は、`USING` の後のもう一つの `BY REFERENCE` の引数です。見出しでは `USING` の前にも書け、その項目は `LINKAGE SECTION` のレベル 01 か 77 で、`REDEFINES` のないものです。`CALL` の `USING` の引数が少なくても、項目は `GIVING` の項目に渡ります。見出しに `GIVING` がなければ `CALL` の項目は変わらず、`CALL` になければ見出しの項目は `ADDRESS OF` の作用対象にしかならず、それは `NULL` です。これはまだ実行できません：RM/COBOL では、プログラム名の大文字と小文字を区別するかどうかがどのマニュアルにもないので（`URR042`）、`run` とコンパイルしたプログラムはすべての `CALL` を拒否し、`run.pointers` の規則がないので `ADDRESS OF` も拒否します。Java は RM/COBOL を拒否します。

Micro Focus については、その Language Reference によります：

- システム領域はアドレスの大きさを持ちます：4 バイト、またはアドレスが 8 バイトの規則では 8 バイトです。どちらの大きさも、インタプリタとコンパイルしたプログラムでテストしています（`apps/cobaltite-cli/tests/compile` の `giving-address-mf` と `giving-address-8-mf`。後者はアドレスが 8 バイトの規則を使います）。
- `BY VALUE` は数字定数、`ZERO`、`LENGTH OF` を、システム領域のバイト数の符号付き `COMP-5` として、小数点を除いて渡します。パラメータはその大きさの 2 進項目で、用途と PICTURE は任意です。後に `SIZE` があれば、数字定数はそのバイト数を持ちます。バイト数は 1 から領域の大きさまでです。
- `BY VALUE` の数字定数は、そのバイトのすべてのビットを使えます（HRLHLHPDF804）。1 バイトなら -128 から 255 までです。符号のないパラメータは 255 を 255 として、-1 も 255 として受け取り、符号のあるパラメータは最上位のビットを符号とします。もっと多くのバイトが要る定数は実行の前に拒否します。
- 2 進項目は `COMP-5` として渡します。パラメータは用途を除いて同じ記述を持ち、用途は `BINARY`、`COMP`、`COMP-4`、`COMP-5`、`COMP-X` のいずれかでよく、バイトはその順序で入れられます。
- その他の項目と、システム領域の大きさまでの定数は、そのまま、同じ記述を持つパラメータに渡されます。英数字定数と国別定数は、さらに 8 文字未満でなければなりません。
- 浮動小数点の項目、それより大きい項目、および項目の一部は拒否されます。
- `BY REFERENCE` または `BY CONTENT` で渡される数字定数は、小数点を除いた 32 ビットの整数です：負でなければ `COMP-X`、負なら `COMP` になります。パラメータは同じ記述でなければなりません。アドレスが 8 バイトでも同じです：Visual COBOL と Enterprise Developer 4.0 から 11.0 の HRLHLHPDF804 ではこの文に条件がなく、隣の `BY VALUE` についての文は 32 ビットと 64 ビットを区別しています。Visual COBOL と Enterprise Developer 3.0、Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 では、そこに数字定数はまったく使えません。
- NetCOBOL には `CALL` の引数に数字定数がありません（その Language Reference の 6.4.6、構文規則 8、V11.0 から V12.2。V10.2 の COBOL文法書の 262 ページと V10.5 の 264 ページも同じ規則です）。そのため NetCOBOL はそこで拒否されます。COBOL2002 は数字定数を `BY VALUE` と `BY CONTENT` で 4 バイトの 2 進数として渡し、`BY REFERENCE` では定数を取りません（拡張仕様編の 25.4.5、使用の手引 手引編の 17.1.3）。`BY CONTENT` ではパラメータと比べます（[下記](README.md#constants-as-arguments-of-call-in-cobol2002)）。
- `GOBACK`、`EXIT PROGRAM`、`STOP RUN` は `GIVING` または `RETURNING` を持つことができ、この二つは同じ意味です。その値はシステム領域に入り、プログラム自身の `RETURN-CODE` はそのまま残ります。この句がない場合、システム領域には `RETURN-CODE` が、その大きさの `COMP-5` への `MOVE` と同じように入ります。
  - 後に書けるもの（HRLHLHPDF907、HRLHLHPDF908、HRLHLHPDFC06）：整数、数字定数の代わりになる `ZERO`（HRLHLHCLANU014F004）、レベル 78 の定数、項目の `LENGTH OF`、または項目です。項目は修飾、添字、参照変更を伴ってもかまいません。`GOBACK` と `EXIT PROGRAM` は、項目の `ADDRESS OF` と `USAGE POINTER` の項目も受け付けます。ほかの定数や表意定数は拒否されます。
  - 項目にはシステム領域の大きさが必要です。`GOBACK` と `EXIT PROGRAM` の後の英数字項目は短くてもよく、文字位置の数は "as is required to hold the return value" です（HRLHLHPDF907、例 HRLHLHEXAM03）。項目の一部には領域の大きさが必要です。`E(1:N)` のように長さが計算されるときは、長さが違えばプログラムはその文で終わります。
  - `STOP RUN` はその値で実行を終えます。呼び出されたプログラムでも、見出しに `RETURNING` があるプログラムでも同じです。最初に実行されるプログラムの `GOBACK` も同じです（HRLHLHPDF908）。どちらもファイルを閉じる前に値を取るので、`HOSTFD` では項目が開いているファイルのレコード領域にあってもかまいません。
  - 最初に実行されるプログラムの `EXIT PROGRAM` は、次の文に進み、オペランドを何も評価しません（HRLHLHPDF907）。添字は検査されず、パラメータがなくてもかまいません。ただし `EXITPROGRAM"GOBACK"` があれば `GOBACK` になります。
  - Visual COBOL 3.0 から、実行の状態の大きさは `RETURN-CODE` の大きさで、`RTNCODE-SIZE` が決めます（HRLHLHPDFC06、HRCDRHCDIR5S）。それより前のマニュアルと、Server Express と Net Express のマニュアルはこの指令に触れていません。そこでは項目は S9(9) `COMP-5` か、アドレスの大きさです。`RETURN-CODE` そのものはどの大きさでも使え、`GIVING` がないときと同じく `COMP-5` に `MOVE` します。ほかのプログラムから呼び出されたプログラムでも同じです。
  - プログラムがほかのプログラムに返すものの大きさは、アドレスの大きさです（HRLHLHPDF804）。状態としてだけ合う項目や整数は、呼び出されたプログラムではその文で実行を終えます。呼び出し元にだけ合うものは、そのプログラムから始まる実行の前に拒否します。
  - 状態には `COMP-5` の項目が必要です。HRLHLHPDFC06 はオペレーティングシステムが期待する型と用途を求めており、ほかのものから何が渡されるかは示していません。ほかの数値（`PICTURE` に小数部や `P` のある `COMP-5` の項目を含む）、文字、集団項目、項目の一部は [UCA041](../../unspecified-behaviour.md#登録済みの点) です。どのプログラムの `STOP RUN` も、最初に実行されるプログラムの `GOBACK` も、何かが動く前に拒否します。呼び出されるだけのプログラムには影響しません。ポインターはどのレベルでも拒否します。代わりに何を書くかは[使い方のページ](../../using/status.md)にあります。
  - `STOP RUN` の整数の後の `SIZE` は拒否されます：構文図にしかないからです（HRLHLHPDFC20IMG）。
- `CALL ... GIVING`（または `RETURNING`。`INTO` の有無は問わない）は、相手のプログラムの見出しに `RETURNING` がない場合、システム領域の大きさを持つ項目を必要とし、領域のバイトを受け取ります。`GIVING` がない場合、`RETURN-CODE` は、プログラムが返したものを、その用途が何であっても `MOVE` として受け取ります。プログラムが戻ったとき、その項目は返されたものの型と用途を持つ必要があります：整数または `RETURN-CODE` については `COMP-5`、`ADDRESS OF` については `USAGE POINTER`、それ以外は `GIVING` の後の項目の型と用途です。数値については用途だけが問題になります。そうでなければ実行はエラーで止まります。`COMP-5` と `COMP-X` はバイトの順序で区別するので、上位バイトが先にあるマシンではできません。`RETURNING` を持つプログラムでは、IBM と同じく、両方の項目の記述が同じでなければなりません。
  - `GIVING` のない `CALL` に返す文字は、項目の一部、ポインタ、アドレスのものも含めて、数字でなければなりません。そうでなければ実行はエラー 163 で終わります。未対応：オブジェクト参照を返すプログラムを Java は拒否します。Java ではオブジェクト参照にバイトがないからです。
  - `GIVING` の後の項目は、`CALL` の前に添字が指していたものです。プログラムが添字を変えても同じです：ANSI X3.23-1985 の 4.3.8、IV-18 ページ（[証拠](../../../evidence/README.md#subscript-of-returning)）。`run`、コンパイルしたプログラム、Java は同じ動作をします。プログラムが `LINKAGE SECTION` の項目のアドレスを設定すると、値は `CALL` の後に項目がある場所に入ります。プログラムの見出しに `RETURNING` があれば、項目は `CALL` のときから見出しの項目の記憶域です（HRLHLHDPF602）：値は `CALL` のときに項目があった場所に入り、アドレスがなければ実行はそこで終わります。そのような項目の `ADDRESS OF` を引数にするプログラムは、Java はまだ対応せず拒否します。
  - `GIVING` や `RETURNING` の後には、`T(2:4)` のように項目の一部を書けます。部分参照は、英数字項目を書けるところならどこでも使えます（HRLHLHCLANU045F005）。設定されるのはその部分だけで、開始位置は `CALL` の前の値です。その部分は返される値と同じ大きさでなければならないので、長さを項目や式で書いた場合も、`CALL` の前の値を使います。大きさが違うか、項目の終わりを越えると、実行はプログラムに入る前にそこで終わります。`INVOKE` の `RETURNING` の後にも項目の一部を書けます（HRLHLHPDF90D）。クラスライブラリのメソッドでも同じで、返すものはその部分より短くてもかまいません。`INVOKE` の項目は、クラスの初期化の前、またクラスライブラリが "hash" などのメソッドを呼ぶ前に、一度だけ決まります。IBM は `CALL` でも `INVOKE` でも項目の一部を認めず（Enterprise COBOL 6.4 Language Reference の 323 ページと 364 ページ）、cobc 3.2 も `CALL` で受け付けません。
  - `GIVING` の後の英数字項目は、システム領域より短くてもかまいません。同じ大きさの英数字項目か、整数の先頭のバイトを受け取ります（HRLHLHPDF907、HRLHLHEXAM03）。大きさが違えば、プログラムが戻ったときに実行を終えます。短い項目を返すプログラムを `GIVING` なしで `CALL` すると、どのレベルでも実行を終えます。`RETURN-CODE` がその数を受け取るのか文字を受け取るのかを示すページがないためです（[UCA050](../../unspecified-behaviour.md#登録済みの点)）。
- プログラムまたはメソッドの見出しの `RETURNING` の項目は、`CALL` または `INVOKE` の `RETURNING` の後の項目の記憶域そのものです："the storage for the returning item is allocated in the activating source unit"（HRLHLHDPF602、古い版では HRLHLHPDF307、[証拠](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)）。数字でもほかの項目でも、どの版でも同じです：
  - 呼ばれるプログラムからは、項目がもともと持つ値が見えます。2 回目の呼び出しでも、再帰呼び出しでも同じです。項目を設定しなければ、値はそのまま残ります。
  - そこに入れたものはすぐに反映され、別の名前からも見えます。たとえば `USING` の後にもある同じ項目や、メソッドが使うオブジェクトのデータです。
  - 表のどの要素かは、プログラムが動く前に決まります。プログラムが添字を変えても同じです。
  - クラスライブラリが呼ぶメソッドは、この項目のために自分の記憶域を持ちます。項目を渡す `CALL` や `INVOKE` がないからです。
  - コンパイルしたプログラムも同じです。プログラムから別の名前で項目が見えるときは、Java でも記憶域は一つです。`USING BY REFERENCE` の後にもある同じ項目、`EXTERNAL` の項目、オブジェクトのデータがそうです。それ以外では、Java は呼び出しの前と後に項目をコピーするので、ポインタを通して見えるものは呼び出しの後で初めて変わります。`INVOKE` のオブジェクト参照は常にコピーします。同じものが `USING` と `RETURNING` の両方の後にあるときは、メソッドが返すものを設定する前だけパラメータを使う場合を除いて拒否します。
- `CALL` の `GIVING` または `RETURNING` の後の項目は、数字でなくてもかまいません：
  - 返されたもののバイトを受け取り、`RETURN-CODE` はそのままです。見出しに `RETURNING` があるときは、両方の項目の記述が同じか、一方が集団項目でもう一方が同じ大きさの英数字項目です（HRLHLHPDF620S007、HRLHLHPDF620S008）。そうでなければ実行は `CALL` で終わります。
  - システム領域（4 バイト、アドレスが 8 バイトなら 8 バイト）より大きい項目は実行の前に拒否します（[UCA022](../../unspecified-behaviour.md#登録済みの点)）。`OCCURS DEPENDING ON` のある項目は最大の長さになります（HRLHLHPDF620S007）。表がその後のものを動かす項目（`ODOSLIDE`）は、バイトの位置が決まらないので拒否します。
  - RM/COBOL からの移行についての sjz1742952238557（GUID-DE0AF376）は、規則 1024 のときを除き、ここに数字を求めています。言語リファレンスにそのような規則はないので、これには従いません（[証拠](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)）。
  - コンパイルしたプログラムも同じです。`NCHAR` クラスの項目は使え、`USAGE NATIONAL` の項目はほかの場所と同じく拒否します。Java は、DBCS 文字の項目、オブジェクト参照、記述の異なる項目を実行の前に拒否します。
- 実行時システムのルーチンの `CALL` は、`RETURNING` または `GIVING` の後の項目に何も返しません。そのため、ルーチンが何かをする前に拒否します（[UCA040](../../unspecified-behaviour.md#登録済みの点)）。"It is an error to specify the GIVING phrase for a called program that does not return a value"（HRLHLHPDF804）。`RETURNING OMITTED` は項目を指定しないので使えます。
  - 単体テスト ルーチン：ページの `CALL` にこの句はなく、出力パラメータもありません（GUID-4F11D926、GUID-E42A30E9、GUID-7412461D、GUID-655B7E7E）。
  - DL/I の `CBLTDLI` と `AIBTDLI`：COBOL の形式に戻り値はなく、状況は PCB か AIB にあります（IMS 10 Application Programming Guide、SC18-9698-01、45-48 ページ）。
  - Pro*COBOL の SQLLIB：関数が `RETURN-CODE` に残すものは "unpredictable" です（Programmer's Guide 10.2、A-2）。
  - OpenTP1：ステータスコードは最初の引数にあり、`RETURN-CODE` は設定されません（3000-3-D55-A0、39 ページ）。
  - MQI："No parameter is returned as the value of the function"（IBM MQ 9.4 Developing Applications Reference、201 ページ）。
  - `CALL X"AF"` には `USING` しかありません（HRCLRHCALL6W）。
  - `UCA040=unguaranteed` では、項目はそのままで、実行の終わりに警告を出します。`run`、`cobaltite test`、コンパイルしたプログラム、Java のどれでも同じです。DL/I、OpenTP1、MQI の `CALL` に記述の `calls` が答えるときは、項目はそこに書かれた値になります。
- <a id="objects-after-returning"></a>Micro Focus の `CALL` または `INVOKE` の `RETURNING` で、あるクラスのオブジェクト参照に返るオブジェクトは、`SET` と同じく、そのクラスか、それを継承するクラスのものでなければなりません（HRLHLHPDF620S008）。そうでなければ実行はそこで終わります。検査するのは `CALL` または `INVOKE` がオブジェクトを入れた場所で、プログラムやメソッドが項目の添字を変えていても同じです。呼出し規約 1024 では、その場所は最初の引数です（HHMXCHMIXL19）。クラス ライブラリのクラスのようにソースの中にないクラスの参照と、`FACTORY` または `ACTIVE-CLASS` の付いた参照は検査しません。
- `CALL ... GIVING ADDRESS OF` は、`LINKAGE SECTION` のレコードのアドレスを、システム領域にあるものに設定します。それはアドレスでなければなりません。
- Java への変換は、システム領域を通してこれらすべてを与え、受け取ります。ただしオブジェクト参照は、実行の前に拒否します。

<a id="the-call-convention-1024"></a>
### 呼び出し規則 1024

Micro Focus の呼び出し規則 1024 では、`CALL` の `RETURNING` または `GIVING` の項目が最初のパラメータとして、`USING` のものより前に `BY REFERENCE` で渡されます："The first parameter is always the RETURNING item for the CALL"（Enterprise Developer 2.1 から 11.0 の HHMXCHMIXL19、12.0 の rmz1742952253454）。`run` とコンパイルしたプログラムはこのとおりに動きます。

- どの規則が使われるか：
  - `CALL`（HRLHLHPDF804）または `PROCEDURE DIVISION` 見出し（HRLHLHDPF602）にある `CALL-CONVENTION` の呼び名。プログラムの呼び名は、その中のプログラムでも有効です（HRLHLHPDF205）。
  - なければ `DEFAULTCALLS` の規則（HRCDRHCDIR2M）で、既定は 0 です。値がなければ、見出しが挙げる規則です。
- 何が変わるか：
  - 呼ばれたプログラムは項目が持っていた値を見ます。そこに入れたものはすぐに項目に入ります。
  - `CALL` の項目は任意の型と大きさにできます（sjz1742952238557）。
  - 呼んだプログラムの `RETURN-CODE` は、すべての `GIVING` と同じくそのままです（HRLHLHPDF804）。
  - どちらにも `RETURNING` がなければ、標準の規則と変わりません。
- 1024 では、見出しの項目は数字、ポインタ、オブジェクト参照のいずれかでなければなりません。ただし、規則が 1024 であるそのプログラムのプロトタイプ（`EXTERNAL` か `PROTOTYPE`）がソースにあれば、どの型でもかまいません。なければ、ほかの型は実行の前に拒否します："Procedure Division headers that specify a nonnumeric returning or giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)"（sjz1742952238557、`DIALECT"RM"` のないプログラムについて）。`DIALECT"RM"` のあるプログラムは、この方言が変えるほかの動作をここで全部は実装していないため、実行の前に拒否します。標準の規則ではこのページに従わず（[理由](../../evidence/README.md#micro-focus-call-convention-1024-t0595-2026-12-26)）、項目はどの字類でもかまいません。言語リファレンスが字類を制限するのは `BY VALUE` の項目だけで（HRLHLHDPF602）、`RETURNING` の後の集団項目についての規則もあります（HRLHLHPDF620S007）。
- 16 ビットのうち受け付けるのは 0 と 1024 だけです。ほかのビットは、単独でも 1024 と一緒でも、`CALL`、見出し、`DEFAULTCALLS` にある箇所で拒否します。Enterprise Developer と Visual COBOL 2.1 より前では 1024 を拒否します。
- 版：
  - 2.1 から 2.3 の本は、ビット 10 を「RM(GIVING) を使用するとき」のこととして述べています。2.3 Update 1 からはこの条件がありません。このビットについてほかに何も書かれていないので、どの版も条件なしと読みます。
  - Object COBOL 4.1 と Server Express 2.0 ではビット 10 は予約です（`prenvi`）。Net Express 4.0 から 5.1 と Server Express 4.0 から 5.1 のページは見つかりませんでした。そこでも予約だというのは推定です。
- ページが決めていないものは拒否します：一方だけの `RETURNING`（`UCA018`）、呼ばれるプログラムの別の規則（`UCA019`）、`RETURNING ADDRESS OF`（`UCA020`）、実行時システム（`UCA021`）。[登録済みの点](../../unspecified-behaviour.md#登録済みの点)を参照してください。
- Java への変換は 1024 を拒否します：Micro Focus の `DEFAULTCALLS` はネイティブ COBOL だけのものです（HRCDRHCDIR2M）。

<a id="call-prototypes-of-micro-focus"></a>
### Micro Focus の呼び出しプロトタイプ

呼び出しプロトタイプ（`PROGRAM-ID. X IS EXTERNAL.`、HRLHLHPDFX02）のあるソースは、実行、コンパイル、Java への変換ができます。プロトタイプは実行されず（HRLHLHPDF601）、実行はプロトタイプでない最初のプログラムから始まります。プロトタイプだけのソースは `run` が拒否します。

プロトタイプは、その `PROGRAM-ID` のプログラムと、その中の各 `ENTRY` 文のプログラムを記述します（HRLHLHPDF902）。同じソースの中で、その名前の定数による `CALL` に対して働き、項目に入った名前やポインタの `CALL` には働きません（HRLHLHPDF804）。`CASE` では二つの名前の大文字と小文字を区別します（[小文字](../../using/program-names.md#small-letters-with-case)）。

`CALL` がプロトタイプから取るもの（HRLHLHDPF602）：

| `CALL` にあるもの | 動作 |
| --- | --- |
| 呼び出し規則がない | プロトタイプの規則 |
| すぐ前に句のない引数 | パラメータと同じ `BY REFERENCE` または `BY VALUE`。別の句のある引数の後でも同じ |
| `BY VALUE` の 2 進パラメータに対する整数、`ZERO`、`LENGTH OF` | パラメータの大きさで渡す（HRLHLHEXAM02、例 4） |
| パラメータと大きさや用途が違う `BY VALUE` の 2 進項目 | パラメータに合わせて切り捨てか拡張。既定の `PROTOTYPE"RELAXED"` のとおり（HRCDRHCDIR7K、HHCLCHCALL14） |
| プロトタイプと大きさや用途が違う、`RETURNING` の後の 2 進項目 | プログラムは項目の値を受け取る。返った値は、`NOT ON EXCEPTION` の文の前に、項目に合わせて切り捨てか拡張（HRCDRHCDIR7K）。プログラムが添字を変えても、項目は `CALL` のときの場所のまま（HRLHLHDPF602） |
| `DELIMITED` のパラメータに対する引数 | 複写を渡し、空白でない最後の文字の後に x"00" を置く。`BY SIZE` では複写全体の後 |

- HRLHLHEXAM02 の例 9 は、`DELIMITED` だけのときに x"00" を項目の終わりに置いています。ここでは HRLHLHDPF602 の一般規則に従います。
- 省略された仮パラメータを `DELIMITED` のパラメータに渡すと、省略されたまま渡します（HRLHLHPDF60L、一般規則 1c）。複写は作りません。
- データフローと `CALL` の検査も、プロトタイプの句を使います。

実行の前に、呼び出しプロトタイプとプログラム プロトタイプに対して検査するもの：規則、句、引数の数、引数の記述、`DELIMITED`、そして `RETURNING` が両方にあるか両方にないか。

- プロトタイプに合わない `CALL` は未規定の点 `UCA030` で、既定では拒否し、コンパイラのメッセージの番号があれば示します（`COBCH1056` から `COBCH1061`、`COBCH1964`）。コンパイラはレベル E のエラーを出したうえでコードを作りますが（HHCLCHCALL12）、そのコードが何をするかを述べるページはありません。
- `RETURNING` の集団項目は、同じ項目が同じ順にある集団項目に合います。名前は問いません。
- `RETURNING` の後のオブジェクト参照は、集団項目の中でもクラスまで比べます。項目には同じデータ定義が必要だからです（HRLHLHDPF602）。クラスがプロトタイプと違えば `UCA030` です。1 つの名前のプロトタイプがいくつかあってクラスが違えば `UCA032` で、どのプロトタイプが有効かを述べるページはありません（HRLHLHPDF101 はいくつあってもよいとしています）。引数のクラスは問いません。
- 長さの変わる英数字の引数（計算による部分参照や `OCCURS DEPENDING ON`）は、ありうる最小の長さで比べます。`MSG(1:LEN)` は `PIC X DELIMITED` に合います。それがパラメータより短ければ、両者の記述が同じでない限り `CALL` を拒否します。
- 部分参照の開始位置や長さがレベル 78 の定数なら、実行の前にわかります。DBCS 項目の部分参照は、1 文字を 2 バイトとして数えます。
- `ANY` では記述を検査しません（HHCLCHCALL13）。プロトタイプの `TYPEDEF` で記述した項目はプロトタイプに合います（HHCLCHCALL15）。
- 既定の `NSYMBOL"DBCS"` では `PIC N` は DBCS 項目で（HRCDRHCDIR8A）、`PIC G` と同じように比べます。英数字の字類で、1 文字が 2 バイトです。定数 `N"..."` と `G"..."` も同じです（HRLHLHDBCS01S014）。`NSYMBOL"NATIONAL"` では各国文字の字類で、同じ記述のパラメータにだけ合います。そうでなければ `UCA034`、英数字のパラメータに対しては `UCA030` です。
- ページが決めていないものは `UCA031` から `UCA037` です。[登録済みの点](../../unspecified-behaviour.md#登録済みの点)を参照してください。

検査の厳しさは指令 `PROTOTYPE`（HRCDRHCDIR7K）で決まります。

| 値 | 動作 |
| --- | --- |
| `RELAXED`、既定 | 上のとおり |
| `NORMAL` | `BY VALUE` か `RETURNING` の後の 2 進項目は、大きさや用途がプロトタイプと違えば合わない |
| `STRICT` | `NORMAL` と同じで、さらに `CALL` はプロトタイプから何も取らない。句と定数の大きさはプロトタイプのないときの規則に従い、呼び出し規則を書いていない `CALL` は呼び出しプロトタイプに合わない。`DELIMITED` のパラメータに対する引数は、複写を作るかどうかをページが述べていないので拒否 |
| `REQUIRED` | 定数の `CALL` に対する呼び出しプロトタイプもプログラム プロトタイプもソースにないこともエラーで（COBCH1956）、未規定の点 `UCA030`。`INFO` と `WARNING` ではエラーでない。既定は `OPTIONAL` |
| `SEVERE` | プログラムが作られないので、合わない `CALL` を `--unspecified` のどのレベルでも拒否。`INFO`、`WARNING`、既定の `ERROR` では `UCA030`。プログラム プロトタイプに合わない `CALL` は `INFO` と `WARNING` では動き、`check` が知らせる（CAL002）。`UCA034` と `UCA035` は、エラーかどうかを述べるページがないので、どの重大度でもそれぞれのレベルに従う |

`REQUIRED`、`OPTIONAL`、重大度は、それより前のページには検査のレベルしかないので、Visual COBOL と Enterprise Developer の 6.0（レベル 21）から受け付けます。

**定数の `CALL` は、その名前のプログラム プロトタイプ（`PROGRAM-ID. X IS PROTOTYPE.`、HRLHLHPDFX02）に対しても検査します。** コンパイラもそうします（Rocket コミュニティの記事 27962、Visual COBOL、ソースとメッセージつき）。メッセージごとの対処は[呼び出しの手引き](../../using/calls.md#a-call-beside-a-program-prototype)にあります。

- 名前は `PROGRAM-ID` の `AS` の後の定数で、なければ自身の名前です（HRLHLHPDFX02）。項目による `CALL` は検査しません（HRLHLHPDF804）。中に含まれるプログラムに届く `CALL` も検査しません。
- 制御が来ない `CALL` も、何も実行する前に検査します。
- 数えるのは `LINKAGE SECTION` と手続き部の見出しで、`ENTRY` は数えません（HRLHLHPDF101）。`PROCEDURE DIVISION` がなければ何も比べません。
- 同じ名前の呼び出しプロトタイプがあれば、それが決めます（HRLHLHPDFX02、書き方 3）。そのときプログラム プロトタイプに合わないことは `check` と `lint` が知らせます。
- `CALL` はプログラム プロトタイプから何も取りません。ページがそう述べているのは呼び出しプロトタイプについてだけです（HRLHLHDPF602）。プロトタイプによって別の `CALL` になるものは `UCA037` で、見出しに `DELIMITED`、`ANY`、`REPEATED` があるときも同じです。
- 実行の前に比べられないもの、たとえば `X10(1:N)`、`BY REFERENCE` の数字定数、見出しの `OPTIONAL` は動き、`check` と `lint` が知らせます（CAL002）。
- レベル 12 より前の本に `IS PROTOTYPE` はありませんが、そのレベルでも同じように読んで検査します。拒否するのは `--strict` だけです。

プログラム プロトタイプは、`CALL 名前 AS X` と `CALL X` でも使います。中に含まれるプログラムや共通プログラムには `CALL "名前" AS NESTED` を使います（HRLHLHPDF804）。レベル 12 から使えます。

- `X` は `REPOSITORY` 段落のプログラム指定子（`PROGRAM X`）に書きます。それが指すのは、プログラム自身かそれを囲むプログラム、ソースのプログラム プロトタイプ、またはソースでこのプログラムより前にあるプログラムです（HRLHLHPDF206）。`CALL X` は、プロトタイプの `PROGRAM-ID` の `AS` の後の定数が示すプログラムを呼び、その定数がなければ `X` を呼びます。
- 呼び出し規則は見出しのものです。
- 句はその後のすべての引数に効きます。句のない引数は、パラメータが `BY VALUE` なら `BY VALUE`、そうでなければ `BY REFERENCE`、定数なら `BY CONTENT` です。
- 引数とパラメータの数は違ってもかまいません。余分な引数は無視します。引数のないパラメータをプログラムが参照すると、実行はそこでメッセージを出して終わります（HRLHLHPDF620S001、HRLHLHPDF804）。
- `BY REFERENCE` の引数には、パラメータと同じ記述が必要です。どちらかが集団項目なら、もう一方は集団項目か英数字項目で、引数はパラメータ以上の長さです（HRLHLHPDF620S002、HRLHLHPDF620S004）。
- `BY CONTENT` で記述の違う引数は、パラメータと同じ記述の複写に入ります。パラメータが数字なら `COMPUTE`、そうでなければ `MOVE` のとおりです（HRLHLHPDF620S005。`NESTED` については Server Express 4.0 SP2 の lhpdf602）。`PIC A` への数字のように `MOVE` 文で転記できないものは、実行の前に拒否します。
- `RETURNING` の後の項目は、見出しのものに適合します（HRLHLHPDF620S006 から HRLHLHPDF620S008）。オブジェクト参照は `SET` の規則に従います（HRLHLHPDFC03）。汎用の参照か、見出しのクラスまたはそのスーパークラスの参照です。ソースにそれらのクラスがなければ、[ほかの `RETURNING`](#objects-after-returning) と同じく、オブジェクトが返ったときに検査します。
- 適合しないものは、`--unspecified` のどのレベルでもエラーです。

まだサポートしていないもの：

- `CALL ... AS` の次のもの：外部リポジトリ、`OPTIONAL`、`REPEATED`、`DELIMITED` のある見出し、`ANY LENGTH` や `OCCURS DEPENDING ON` のあるパラメータ、記述の違うポインタやオブジェクト参照の `BY CONTENT`、記述の違う項目の `BY VALUE`、2 進整数でないパラメータに対する定数の `BY VALUE`、記述の違う各国文字や DBCS 文字、`RETURNING` の後のオブジェクト参照のうち、`ACTIVE-CLASS` のあるもの、見出しと違うインターフェイスのもの、`FACTORY` があってスーパークラスがソースから分からないもの。実行の前に拒否します。
- プロトタイプと大きさや用途の違う 2 進項目の `RETURNING` で、呼出し規約が 1024 のもの、どちらかがアドレスより大きいもの、または項目の場所をポインタが示すもの。実行の前に拒否します。
- 記述が実行の前にわからないかパラメータより短くなりうる引数、プロトタイプの `OPTIONAL` と `CONSTANT`、アドレスより大きい `BY VALUE` の 2 進項目やパラメータ、`BY VALUE` と `DELIMITED` の両方があるパラメータ。実行の前に拒否します。
- `CHARSET"EBCDIC"` での `DELIMITED`。
- Java での、`DELIMITED` の複写、`BY VALUE` と `RETURNING` の後の大きさの違う 2 進項目の複写、`CALL ... AS` でパラメータと記述の違う `BY CONTENT` の引数の複写と、引数が少なく、翻訳に検査のない所でプログラムが引数のないパラメータを使う `CALL`（[Java への変換](../../translation/java.md#プログラムと呼び出し)）。

`CALL` が拒否されたときに直すことと設定することは、[使い方のページ](../../using/calls.md)にあります。

テスト：`crates/cobaltite-interp/tests/micro_focus_prototypes.rs`、`crates/cobaltite-semantics/tests/prototypes.rs`、`crates/cobaltite-interp/tests/micro_focus_conventions.rs`（1024）、`crates/cobaltite-interp/tests/micro_focus_dbcs.rs`（`PIC N`）、`call_prototypes_hrlhlhdpf602_hrlhlhpdf804_uca030` と `call_as_hrlhlhpdf804_hrlhlhpdfx02_hrlhlhpdf620s001_hrlhlhpdf620s005`（Java）、`call-prototypes-mf.cbl`、`call-prototypes-as-mf.cbl`、`call-prototypes-missing-mf.cbl`、`call-prototypes-dbcs-mf.cbl`（コンパイル）。検索の記録は[証拠](../../evidence/README.md#mf-prototypes)にあります。

### `RETURN-CODE` と省略されたパラメータ

`RETURNING` を使うと、`RETURN-CODE` は `CALL` によって変わりません。IBM では、相手のプログラムが返すものは、そのプログラムが設定するまでは `LOW-VALUES` です。マニュアルがこれを未定義としているためです。Micro Focus では、`CALL` の項目が持つ値です（[前述](#by-value-と-returning)）。`OMITTED` のパラメータを使うことはエラーで、`CALL` の `SIZE` と `UNSIGNED` はサポートしていません。条件 `IF X IS OMITTED` は IBM の規則では拒否します（[後述](#the-omitted-argument-condition)）。

実行時エラーは、`RETURN-CODE` の値にかかわらず、Micro Focus のプログラムを UNIX では状態 255、Windows では 32 で終わらせます（Server Express 2.0 と 4.0 SP2 の emrunt 4.2.6 "Return-code Values"。Rocket コミュニティーの旧 KB 14751 は 255 だけを挙げています）。Cobaltite が行わないものと、どのページにも数のないほかの方言のエラーは 3 で終わります（[変わること](../../using/status.md#a-run-time-error-ends-with-255)）。

Micro Focus では、含まれるプログラムごとに自分の `RETURN-CODE` を持ちます（HRLHLHCLANU020）。IBM と GnuCOBOL では、外側のプログラムとその中のプログラムが一つを共用します（[影響するもの](../../using/directive-results.md#含まれるプログラムの-return-code)）。

一つのパラメータに二つの引数が渡る場合、プログラムと関数の見出しについて（[すること](../../using/calls.md#1-つのパラメーターに-2-つの引数)）：

- Micro Focus：`USING` の後に同じ名前を複数回、または記憶域が同じ二つの項目（一方が他方を再定義するか、両方が同じレコード領域のレコード）を書けます（HRLHLHDPF602）。`CALL` または関数の参照が両方に同じ記憶域を渡すとき、プログラムは動きます。二つの記憶域は、どちらが有効かを述べるページがないため、[`UCA066` と `UCA067`](../../unspecified-behaviour.md#登録済みの点) で拒否します。関数では参照が実行の前に拒否され、パラメーターと返却項目の間でも同じです。
- IBM：最後に渡した値が有効で、名前ごとに自分の引数を持ちます（Enterprise COBOL 6.4 Language Reference、p. 261）。
- GnuCOBOL：cobc 3.2 と同じく、どちらも拒否します。ほかの方言：拒否します。
- Micro Focus：`USING` の後の名前は 62 個までです（HRLHLHDPF602、HRLHLHPDF902）。
- IBM と Micro Focus：ただ一つのパラメーターが再定義する項目への `SET ADDRESS OF` は、両方を移します（Enterprise COBOL 6.4 Language Reference、pp. 225、264、HRLHLHPDF40K、HRLHLHPDFC03）。そのパラメーターを再定義する項目への `SET ADDRESS OF` も同じです（[手引き](../../using/calls.md#setting-the-address-of-a-redefining-item)）。複数のパラメーターが一つの記憶域を共有するとき、または `STICKY-LINKAGE` を使うときのアドレスは、点 [`UCA078`](../../using/calls.md#address-beside-redefined-parameters) です。

`CALL PROGRAM` はどの方言でも拒否します（[理由](../../using/calls.md#the-word-program-after-call)）。

テスト：`apps/cobaltite-cli/tests/call_cases.txt` の calls-900 から calls-954、calls-1020 から calls-1023、calls-1040 から calls-1055、calls-1059 から calls-1061、calls-1114 から calls-1179、calls-1250 から calls-1275、および同じフォルダーの `address_cases.txt`。

<a id="the-omitted-argument-condition"></a>
### 省略引数条件

`data-name-1 IS [NOT] OMITTED` は Micro Focus と GnuCOBOL の規則で実行し、ほかの方言の規則では拒否します。`CALL` が `OMITTED` を与えたとき、末尾の引数を省略したとき、またはこの条件が真である自分のパラメータを全体のまま渡したときに真です。

- Micro Focus：HRLHLHPDF60L。ISO/IEC FCD 1989:2001 8.8.4.1.7 と同じ。data-name-1 はプログラムの仮パラメータでなければなりません（構文規則 1）。ほかの項目はプログラムの実行前に拒否します。
- Micro Focus、渡すこと：一般規則 1c は渡し方を指定していません。そのため、省略されたパラメータを全体のまま `BY REFERENCE`、`BY CONTENT`、`BY VALUE` で渡すと、呼ばれたプログラムでも省略されています。このときコピーは作りません。
- Micro Focus、`SET ADDRESS`：省略されたパラメータに `SET ADDRESS` でアドレスを与えてから渡したとき、呼ばれたプログラムが何を得るかを述べるページはありません。その `CALL` は拒否します。
- Micro Focus、版：この条件は Net Express 4.0 と Server Express 4.0（レベル 12）からです。その Language Reference は単純条件の中にこれを挙げています（lrpdf6）。Net Express 3.0 と 3.1、Server Express 1.0 から 2.2 SP1、Object COBOL 4.1 のものは関係条件、字類条件、条件名条件、スイッチ状態条件、符号条件だけを挙げています。レベル 12 未満ではプログラムの実行前に拒否します。
- GnuCOBOL：3.2 のマニュアルにはありません。OpenCOBOL 1.1 Programmers Guide（2009）はこれを字類条件として持ち、その項目は「must be a LINKAGE SECTION item defined on the USING clause」です（6.1.4.2.2、注 6、p. 6-6）。cobc 3.2 はほかの項目も受け付けますが、ガイドが認めないのでここでは拒否します。
- GnuCOBOL、文書が述べていないこと：[未規定動作のポリシー](../../unspecified-behaviour.md#登録済みの点)の二つの点で、既定では拒否し、`measured` は cobc 3.2 と同じに動きます（`-std=default` と `mf` で測定）。
  - `UCA001`：省略されたパラメータを全体のまま `BY REFERENCE` で渡すこと。それを渡す `CALL` で拒否します。
  - `UCA002`：引数としての空アドレス（`NULL`、またはアドレスのない `BASED` 項目）と、`SET ADDRESS` でアドレスが変わったパラメータ。`IS OMITTED` を評価する箇所で拒否します。`measured` では、cobc 3.2 と同じく条件はパラメータの今のアドレスに従います：省略されたパラメータにアドレスを与えると偽、あったパラメータを `NULL` にすると真です。渡すときは、そのアドレスで渡します。
  - 省略されたパラメータの `BY CONTENT` のコピーで cobc 3.2 はシグナルで止まります。ここでは、パラメータにない記憶域をコピーが使うので、`CALL` はエラーで終わります。
- `USING` 付きの `ENTRY` を `CALL` した後は、その `CALL` の引数について述べます（HRLHLHPDF902）。`ENTRY` に書かれていないパラメータは省略されています。
- プログラムの実行前に拒否：CICS のプログラム（CICS が DFHEIBLK と DFHCOMMAREA を与える）。
- 評価する場所で拒否：どの `CALL` も起動していない主プログラム。cobc 3.2 は `USING` のあるプログラムから実行可能プログラムを作りません。
- ほかの方言：省略されたパラメータは渡されません。その `ADDRESS OF` のレコードとしても渡されず、`CALL` はエラーで終わります。
- Java とコンパイル済みプログラムはこの条件を、そのページを示して拒否します。
- 渡すこと：コンパイル済みプログラムは `run` と同じです。Micro Focus ではパラメータを省略として渡し、GnuCOBOL ではそれを渡す `CALL` で `UCA001` を拒否します。`UCA001` を受け入れたときは、GnuCOBOL のパラメータを全体のまま `BY REFERENCE` で渡すすべての `CALL` について、一度も省略されないものも含めてコンパイルを拒否します。コンパイル済みプログラムはその警告を出せないためです。`SET ADDRESS` の後はパラメータの今のアドレスを渡し、Micro Focus では `run` と同じく、アドレスを与えられた省略パラメータを拒否します。Java は、そこで省略されうるパラメータを渡す `CALL` や `INVOKE` を、何かを実行する前に拒否します：最初のプログラムのパラメータと、`ADDRESS OF` を使うパラメータです。プログラムやメソッドが使うほかのパラメータは、Java が翻訳するどの `CALL` と `INVOKE` も与えます。
- 渡すことのテスト：`omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l_uca001` と `set_address_of_omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l`（cobaltite-cli、`tests/compile.rs`）、`omitted_parameter_and_set_address_hrlhlhpdf60l_uca002`（cobaltite-interp、`tests/programs.rs`）、`omitted_parameter_passed_on_is_not_translated_hrlhlhpdf60l`（cobaltite-java、`tests/micro_focus.rs`）。
- テスト：`omitted_argument_condition_hrlhlhpdf60l`、`omitted_argument_condition_of_gnucobol_uca001_uca002`、`omitted_parameter_is_not_passed_on_by_ibm_rules_hrlhlhpdf60l`、`omitted_argument_condition_refused_hrlhlhpdf60l`、`conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l`（cobaltite-interp、`tests/programs.rs`）、`micro_focus_instance_of_hrlhlhpdf60m`（メソッドの中、`tests/objects.rs`）、`omitted_argument_condition_is_not_translated_hrlhlhpdf60l`（cobaltite-java、`tests/micro_focus.rs`）、`omitted_and_instance_of_are_not_supported_hrlhlhpdf60l_hrlhlhpdf60m`（cobaltite-cli、`tests/compile.rs`）。

`SORT` は、キーが同じレコードおよび出現の順序を常に保ちます。cobc 3.2 は表についてはそうせず、`DUPLICATES` があっても同様です。プログラムの二つの `SORT` が同じ作業ファイルを使い、二つ目にだけ `COLLATING SEQUENCE` がある場合、cobc はそれを両方に使います。

次の行に続く定数は、72 桁目までのすべての空白を含みます。エディタが空白を取り除いたためにファイルにそれがない場合でも同様です。VARIABLE 形式では cobc 3.2 と同じく 250 桁目です。その後のテキストはプログラムテキストではなく、GC は無視し、その他の方言は拒否します（[input.md](../../using/input/README.md#ソースのエンコーディング)）。`REPLACING` と `REPLACE` は、IBM のマニュアルに従い、`D` がないものとしてデバッグ行の語を見つけます。GnuCOBOL 以外のすべての方言でも同様です：cobc 3.2 ではこれらの行は注記です。`run`、コンパイルしたプログラム、Java は、プログラムか外側のプログラムが `WITH DEBUGGING MODE` であればそれらを実行し、`check`、lint、エディタ、`analyze` もそのように読みます。この句は、それを持つプログラムの終わりまでです（HRLHLHPDF203）。cobc では、ファイル内でその後に続くすべてのプログラムにも適用され（RM/COBOL も同じで、マニュアルどおりにはまだなっていない）、Hitachi では注記にすぎません（[デバッグ行](../../using/other-results.md#デバッグ行)）。`REPLACING` と `REPLACE` が比較する原文では、規格（4.2.1、分離符）と Micro Focus の言語リファレンスのとおり、ハイフンは分離符ではありません：`==AB1234==` は `AB1234-NAME` の中では一致しません。かっことコロンは分離符なので、Micro Focus の部分語置換の例のとおり、`==(TAG)==` のような仮原文は `(TAG)-WEEK` の中で一致します。IBM も同じです："parenthesis can also be used as delimiters, as in (TAG)"（Enterprise COBOL 6.4 Language Reference、SC27-8713-03、693-694 ページ）。そのため IBM 方言でも、`(TAG)-ERR-NO` は `REPLACING ==(TAG)== BY ==X==` で `X-ERR-NO` になります（テスト `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694`）。登録集原文では、部分語置換のためにコロンで囲んだプレースホルダー（`:TAG:-NAME` の `:TAG:`）を置けます（Visual COBOL 11.0 の HRLHLHCOMP02、"The COPY Statement"）：REPLACING はこれを三つの原文語として比較します。何も入れられていないときは、パーサーはこれと名前の残りを一つの名前として読み、段落名でも同様です（`:TAG:-SQL-ERROR-00.`）。単独で置いた場合は（`:CLAUSES:`）、REPLACING がそこに入れるテキストとして扱います（テスト `placeholder_paragraph_names` と `issue_66_and_54_replacing`、crates/cobaltite-parser/tests/issues.rs）。

<a id="text-words-of-replacing-and-replace"></a>
どの方言でも、`_` はそれを含む原文語の文字の一つで、コロンは単独の原文語です。

| 原文 | 現在 | これまでの別の結果 | 出典 |
| --- | --- | --- | --- |
| `W_A` や `A_W` と `==W== BY ==V==` | 置き換えない | `V_A`、`A_V` | GnuCOBOL：cobc 3.2 で実測。IBM：語は `_` を含めるが、先頭には置けない（Enterprise COBOL 6.5 Language Reference、第 3 章、11 ページ）。Micro Focus：HRLHLHCLANU005 |
| `W#A` と `==W== BY ==V==` | `V#A`。Micro Focus では `#` が名前の一部なので置き換えない | すべて `V#A` | cobc 3.2 で実測。tzq1742952433174 |
| `:TAG:` と `==:TAG== BY ==X==` | `X:` | 置き換えない | cobc 3.2 で実測。IBM："The colons serve as separators and make TAG a stand-alone operand"（6.5、709 ページ）。Micro Focus：HRLHLHCLANU904 |
| `:TAG:` と `==:== BY ==X==` | `XTAGX` | `:TAGX` | 同上 |
| `LEADING ==:TAG:==`、`TRAILING ==A B==`：語の一部に二つ以上の原文語があるもの | GnuCOBOL、IBM、Micro Focus で拒否。RM/COBOL などほかの方言では受け付ける | 受け付けていた | cobc 3.2：構文エラー。IBM："partial-word-1 consists of one text word"（6.5、707 ページと 717 ページ）。Micro Focus：HRLHLHCOMP02、HRLHLHCOMP03 |

- **以前の結果が必要なときは、** `==W_A== BY ==V_A==` のように名前全体を書くか、`LEADING ==W== BY ==V==` と書きます。`:TAG:` には `LEADING` を付けずに `==:TAG:==` と書きます。
- **RM/COBOL：** その Language Reference では語に `_` がありません。ここでの原文語はほかの方言と同じです。
- テスト：apps/cobaltite-cli/tests/conditions.rs の `text_words_of_gnucobol_and_ibm_measured` と `parts_of_words_with_colons_of_rm`、および[ケースの表](../../../../design/cases/copy-replace.tsv)の行。

`COPY REPLACING` と `REPLACE` の処理が済むと、左かっこの直前のハイフンはマイナス記号です：`X(A-(B + 1):1)`、`COMPUTE C = A-(B)-D`、EXEC SQL の `:A-(B)` と `:A-:B:C`、EXEC CICS の `LENGTH(A-(B))`。
- 語はハイフンで終わりません（ISO/IEC FCD 1989:2001 8.3.1.1、68 ページ）。cobc 3.2 もここで引き算をします。
- `REPLACING` と `REPLACE` が比較する語は、cobc 3.2 と同じくハイフンを含みます：`==WS-==` は `WS-(TAG)-X` の中で一致し、`==A==` は `A-(B)` の中では一致しません。
- プレースホルダーがまだ置き換えられていないところでは、`A-(TAG)-D` は 1 つの語です：単独で読む登録集と、`REPLACE` 文があり `--preprocess` なしで読むプログラムです。ほかのところではエラーで、メッセージが[そのプレースホルダー](../../using/input/README.md#placeholders)を示します。
- この 2 つのテスト：`replacing_compares_words_with_their_last_hyphen_hrlhlhcomp02`（crates/cobaltite-parser）と `a_placeholder_which_nothing_filled_in_hrlhlhcomp02`（crates/cobaltite-interp）。
- テスト：`a_hyphen_before_a_parenthesis_is_the_minus_sign_8_3_1_1`（run と Java）、crates/cobaltite-parser/tests/issues.rs の `a_placeholder_in_parentheses_or_a_difference_hrlhlhcomp02`、`a_difference_with_a_parenthesis_8_3_1_1` と `a_difference_with_an_indicator_4_19`（SQL、run と Java）、`a_difference_with_a_parenthesis_in_an_option_8_3_1_1`（CICS）。

`REPLACING` と `REPLACE` は文字ごとに原文を照合し、1 つの文字の 2 つのコードは 2 つの文字です。
- 例：Shift_JIS の ≒ は X'8790'（NEC 13 区）と X'81E0'（JIS X 0208）、纊 は X'ED40' と X'FA5C' です。デコードすると各組は Unicode の 1 文字になるので、読み込み時にこうした文字のコードを保持し、一方のコードを含む仮原文・語・定数は、もう一方のコードを含む登録集原文と一致しません。`LEADING` と `TRAILING` も同様です。
- Micro Focus：COPY（HRLHLHCOMP02）と REPLACE（HRLHLHCOMP03）は "if, and only if, ... equal, character for character" のときだけ一致し、1 つの文字の 2 つの表現は等価とみなされません（HRLHLHDBCS01S007）。IBM Enterprise COBOL 6.4 言語リファレンス p.702 も同じです。調査記録は [evidence.md](../../evidence/micro-focus.md#two-code-characters) にあります。
- ファイルから読み込まれていないテキスト（エディタ）は Unicode の文字しか持たず、異なるエンコーディングで読み込んだファイルのコードは比較できません：その場合はテキストで判断します。
- テスト：crates/cobaltite-parser/tests/two_codes.rs。

利用者語と定数の比較も、この 2 つのコードを区別します。
- 名前：データ名、条件名、ファイル名、段落名と節名で、こうした文字のコードだけが異なるものは 2 つの名前です。参照は同じコードで書かれた定義を見つけます。修飾語（`OF`、`IN`）も同じコードで書かれた集団・ファイル・節を見つけます。そのコードの定義がない参照は未定義で、メッセージは同じ文字で別のコードの名前があることを伝えます（HRLHLHDBCS01S007）。
- 定数はソースのコードを保持するので、比較条件、`88 VALUE ... THRU`、`EVALUATE` はバイトを比較します：DBCS 定数 `G"..."` はコードの 2 進値で（HRLHLHDBCS0ZU902）、英数字定数は既定の照合順序で（HRLHLHPDF60C）。こうした文字を含む DBCS 定数は、どちらのコードでも DBCS 定数です。
- こうした文字を含む国別定数は拒否します：変換表が示されていないためです（HRLHLHCLANU014F003、テスト `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`）。
- テスト：crates/cobaltite-interp/tests/two_code_comparisons.rs。

`USE FOR DEBUGGING` を持つ節は、`--debugging` を付けた場合にだけ実行されます。GnuCOBOL の `COB_SET_DEBUG=1`、IBM の実行時オプション `DEBUG` に相当します。`cobaltite java` はこれらの節を省きます。Java にはそのようなスイッチがないためです。`DEBUG-ITEM` が持つ内容は規則 `debug-item` です。IBM のマニュアルは、`DEBUG-LINE` が行をどのように持つか、`DEBUG-CONTENTS` の長さがどれだけかを示していません。ここでは行を前ゼロ付きで入れ、`DEBUG-CONTENTS` には 30 文字を入れます。次の場合には cobc 3.2 の動作に従いません。誤りに違いないためです：

- cobc では `LENGTH OF DEBUG-ITEM` が常に 86 で、ある項目について `DEBUG-CONTENTS` がそれより長い場合も同様です。
- `DEBUG-SUB-1` から `DEBUG-SUB-3` と `DEBUG-NAME` の修飾語は、`PERFORM` の中の項目についても設定されます。cobc はそれらを省くか、前の文の添字を入れます。添字がない場合は空白で、`DISPLAY` はそれをそのまま空白として表示します。
- 節がデバッグ用の節の外にある段落を実行した場合、次回も `DEBUG-LINE` は文そのものの行です。cobc ではその段落の中の行になります。
- `ON SIZE ERROR` その他の句は、文そのものに従います。cobc ではデバッグ用の節の中のエラーもそれらに数えられます。
- `WRITE` と `DELETE` の `INVALID KEY` 句の中の文は、他の場所と同じように数えられます。

`DEBUG-SUB-1` と `DEBUG-CONTENTS` は文の後で取得されます。`INITIALIZE` では、文が添字を変えたときも、設定した要素のものです。`K` が 3 のとき、`INITIALIZE K E(K) REPLACING NUMERIC BY 2` は `E` について `+0003` と `2` になります（HRLHLHDEBU0A、X3.23-1985 XV-8 規則 14）。GnuCOBOL では、cobc 3.2 と同じく新しい添字の要素のものです。`INITIALIZE` が何も設定しない項目に対する `ALL REFERENCES OF` は、まだそうなっていません。たとえば `INITIALIZE K CX(K) REPLACING NUMERIC BY 2` の英数字項目 `CX(K)` では、前の添字をほかに必要とするものがないため、新しい添字の要素のものになります。ほかの文が自分の添字を変えてそれが表の範囲外になった場合、たとえば `MOVE T (I) TO I` でそうなりうる場合、プログラムはエラーで終了します。

文字は IBM でも ASCII です。したがって `COLLATING SEQUENCE` がない場合の順序は ASCII のものであり、`ALPHABET` 句の数値は ASCII 文字の番号です。

国別項目（`USAGE NATIONAL`、`N"…"`、`NX"…"`、`GROUP-USAGE NATIONAL`）は IBM の規則でだけ実行され、マニュアルのとおり、先頭バイトが先の UTF-16 で表されます。その他の文字は国別文字に変換されるときに UTF-8 とみなされ、再び UTF-8 に戻ります：ASCII と、UTF-8 のソースの定数はもともと UTF-8 です。したがって、EBCDIC のコードページでは 1 バイトである 1 文字が、英数字項目の数バイトを占めることがあります。

- 有効な UTF-8 でないテキストと、サロゲートペアの片方は、プログラムをエラーで終了させます。定数の場合は拒否されます。メインフレームではコードページに依存する置換文字になります。
- `NATIONAL-OF` と `DISPLAY-OF` の第 2 引数は 1208（UTF-8）だけです。
- `DISPLAY` は国別文字を UTF-16 のままで書き出します。マニュアルのとおり、`UPON CONSOLE` の場合だけ変換します。`ACCEPT` は `FROM CONSOLE` の場合に変換し、その他の装置からの場合は拒否されます。
- ソースに `NSYMBOL` がない場合、`USAGE` のない `PIC N` は IBM では国別です。IBM の既定は `NSYMBOL(NATIONAL)` だからです。Micro Focus では DBCS です。そこでは `NSYMBOL"DBCS"` が既定だからです（Visual COBOL 8.0、HRCDRHCDIR8A）。`N"…"` 定数も同様です。
- `HIGH-VALUE` は `NX"FFFF"` です。`PROGRAM COLLATING SEQUENCE` を持つプログラムでは、これと `LOW-VALUE` を国別文字とともに使うと拒否されます。それは国別文字の比較には影響しません。

拒否されるもの：国別文字に対する `ORD`、`SUBSTITUTE`、`CONCATENATE`、`STORED-CHAR-LENGTH`、`HEX-TO-CHAR`、`BIT-TO-CHAR`、`LINE SEQUENTIAL` ファイルと報告書の中の国別項目、および符号付きの国別数字項目に対する `STRING`、`UNSTRING`、`INSPECT`。`USAGE DISPLAY-1` の項目はコードページがわかりません。したがって、長さがそれ以下の他の項目への転記、同じ長さの場合の比較、および集団項目、ファイル、`CALL` の中での使用しかできません：`VALUE`、`DISPLAY`、空白、`G"…"` などの定数は拒否されます。`PIC U` の項目も拒否されます。

GnuCOBOL ではこれらすべてが拒否されます：cobc 3.2 はその国別項目が未完成であると警告し、他の項目からの `MOVE` では 1 バイトの文字を入れますが、`N"…"` からは 2 バイトの文字を入れます。

### 他の方言の国別項目と DBCS 項目

NetCOBOL と COBOL2002 のマニュアルは、国別項目がどのエンコードをとるかを述べています：翻訳オプションが Shift_JIS と UTF-16（NetCOBOL では UTF-32 も）から選ぶので、プログラムだけではわかりません。Cobaltite はこれらの国別項目をどれも実行しません：`cobaltite run` は NetCOBOL のプログラムを丸ごと拒否し（`FUJITSU-run.toml`）、COBOL2002 のプログラムはその規則で実行しますが、国別項目は項目のところで拒否されます（`-UniObjGen`）。ACUCOBOL-GT、RM/COBOL、1985 年の規格には国別項目がありません。探した記録は [evidence.md](../../evidence/README.md#national-items-of-other-dialects) にあります。

プログラムが国別項目や DBCS 項目まで進んだときは——COBOL2002 は自分の規則で、ほかの方言は規則ファイルが実行の規則を補ったときに——拒否のメッセージがその方言のどの規則が欠けているかを述べます（`crates/cobaltite-ir/src/national.rs`、テストは `crates/cobaltite-interp/tests/national.rs`）：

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

- `reference/` のマニュアルの中で `PIC U` があるのは Enterprise COBOL 6.4 と、Visual COBOL と Enterprise Developer 6.0 からの Micro Focus です（[Micro Focus](national-dbcs.md#utf-8-items-of-micro-focus) を参照）。IBM の `PIC U` は CODEPAGE にかかわらず常に UTF-8、CCSID 1208 です（Language Reference 6.4、pp. 7–8；Programming Guide 6.4、p. 353）。上の方言にはどれもありません。
- IBM の `PIC U` 項目と `U"…"` 定数は、これらのページを挙げて拒否します：実行時には三つの形、つまり 1 文字 4 バイトで UTF-8 の空白で埋める `PIC U(n)`（p. 176）、`BYTE-LENGTH`（p. 207）、`DYNAMIC LENGTH`（p. 195）のどれもなく、それらの転記、比較、関数もありません。IBM と Micro Focus 以外の方言では、この二つにだけある項目として拒否します。
- IBM の DBCS 項目（`USAGE DISPLAY-1`）は CODEPAGE の CCSID の DBCS 部分にあり、その CCSID は表 47 の混合 EBCDIC コードページ 930、939、1390、1399、5026、5035、933、1364、935、1388、937 のどれかでなければなりません。既定の 1140 には DBCS 部分がありません（Programming Guide 6.4、pp. 353–354）。Cobaltite は IBM のプログラムを ASCII で実行するので、上の DBCS 項目の拒否はそのままです。

- [Micro Focus の国別項目と DBCS 項目](national-dbcs.md)

## 文字が数字でない数

`USAGE DISPLAY` の数字項目が数字でない文字を持ち、文がそれを数として読むとき（算術、比較、他の用途の数への `MOVE`、添字、`SORT` のキー）、何が起きるかは規則 `run.invalid-zoned` が決めます。対象は各桁、符号を含む文字、および独立した符号です：

- GnuCOBOL は `"low-four-bits"` で、cobc 3.2 により `-std` のすべての値で実測しました（`PROBE62`）。各桁はその文字の最後の 4 ビットで、10 から 15 も含み、エラーにはなりません。`'AB1'` は 121、`' 1 '` は 10、`'1:2'` は 202、`PIC 999` の `'-12'` は 1312 です。符号を含む文字は、ゾーンが負のもののゾーン X'7_' なら負です：`PIC S999` の `'12}'` は -133 です。独立した符号は `-` のときだけ負なので、`'*012'` は 12 です。
- IBM と COBOL 85 標準は `"error"` で、根拠は `open` です：このようなデータの結果は未定義です。標準の VI-70 と XVII-96、および Enterprise COBOL 6.4 の Programming Guide の 53 ページの "Checking for incompatible data"（デフォルトの `NOINVDATA` では結果が `OPTIMIZE` にさえ依存します、377 ページ）を参照してください。プログラムはエラーで終わり、エラーは項目とそのバイトを示します。桁は `0` から `9`、符号を含む文字はその項目の符号のいずれか、独立した符号は `+` か `-` でなければなりません。`INVDATA` と `NUMCHECK` には従いません。
- Micro Focus は `"error-163"` で、そのマニュアルによります：中間コードはデフォルトで実行時エラー 163 で終わります。デフォルトでオンの実行時スイッチ `F` がそれを検査するためです（Visual COBOL 8.0 と 11.0 の HRRTRHRTSW0E、COBRT163 "Illegal character in numeric field"）。`CHECKNUM` なし（デフォルト）のネイティブコードはデータを有効とみなし、結果は未定義です（"Incompatible Data"、HRLHLHDPF60RU033、旧ナレッジベース記事 3791 と 2343）。そのため `cobaltite run` は中間コードと同じように実行します。無効な文字は IBM と同じで、エラーは項目とそのバイトを示し、続けて `(error 163, COBRT163: the characters of a numeric item do not agree with its picture)` を示します。`SPZERO` はデフォルトではないので、空白もゼロではありません（HRCDRHCDIR64）。`CHECKNUM` とスイッチ `-F` には従いません。ソース中の `SPZERO` には従います。下の「SPZERO」を参照。

オンラインの資料でも IBM は open のままで、Micro Focus については上のページが見つかりました（ページは `reference/` にあり、その README を参照）：

- IBM：ibm.com/docs の Enterprise COBOL 6.4 の `ZONEDATA` のページ：既定の `PFD` ではすべてのデータが有効とみなされ、`MIG` と `INVDATA(FORCENUMCMP)` だけが比較でゾーンを無視します。IBM Support の technote 531373（無効なデータでは結果は保証されず、`OPT` レベルによっても異なりうる）と APAR PH37328（`NOINVDATA`：プログラムは無効なデータを処理しない）。z/Architecture Principles of Operation SA22-7832-13 の `PACK` はゾーンを無視しますが、コンパイラがそれを使うとは限りません。
- Micro Focus：実行時スイッチ `F`（amc.rocketsoftware.co.jp の Visual COBOL 8.0 と 11.0 の HRRTRHRTSW0E）は中間コードと `CHECKNUM` で生成したコードだけを検査し、それ以外では結果は有効ではありません。旧ナレッジベース記事 3791 と 2343（現在は community.rocketsoftware.com）：`CHECKNUM` なしのネイティブコードはデータを有効とみなし、結果は未定義です。既定でエラー 163 になるのは中間コードだけです（COBRT163、microfocus.com の Reuze Developer 6.0 のヘルプ）。
- 見つからなかったもの：microfocus.com/documentation の Visual COBOL のページは 403 か 444 を返します。Wayback Machine には HRRTRHRTSW0E と HHPFCHPERF0E の写しがなく、HHPFCHPERF0E は amc.rocketsoftware.co.jp にもありません（404）。
- 使った検索語：記録は [evidence.md](../../evidence/README.md#invalid-zoned-search-terms) にあります。

字類条件 `NUMERIC` はこの規則に依存しません。Java はこのような数を同じように読みます（`Cobol.fromZoned`）。Micro Focus ではエラー 163 になるのも同じです。コンパイルしたプログラムも、コードが自分で数を読むところを含めて同じです。このような項目から別の `USAGE DISPLAY` の数字項目への `MOVE` には独自の規則があります。次の節を参照してください。

## 文字が数字でない DISPLAY の数の MOVE

GnuCOBOL では、`USAGE DISPLAY` の数字項目から別のそのような項目への `MOVE` は、小数点で位置を合わせて文字を転記します。文字が数字でなくても同じです（`run.zoned-moves = "by-characters"`）。Micro Focus、IBM と規格は `"by-value"` です：数値を転記するので、そのような文字は `run.invalid-zoned` によりプログラムを終了させます。

cobc 3.2 で実測し、`-std` のどの値でも同じでした（`acu` と `acu-strict` は `-fno-console-is-crt` を付けて実行）：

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
- 添字を持つ送出し側を複数の項目へ転記するときは写しから送ります（`MOVE ZS(I) TO I A4`）：符号は写しの中で直され、その後の項目に使われますが、送出し側は変わりません。送出し側とバイトを共有する項目には、送ったものが入ります。
- 英数字と英数字編集の受取り側は上のとおり読んだ数字を受け取り、符号の位置の空白は残ります。送出し側は zoned の受取り側と同じく有効に直されます。集団項目の受取り側はバイトをそのまま受け取ります。
- 2 進と浮動小数点の受取り側は `run.invalid-zoned` が読む数値を受け取ります。

次の場合は理由を示して拒否します。cobc 3.2 が文字を転記する規則にまだ従っていないためです：

- 数字編集項目へ：空白は残り、浮動挿入記号は空白の後に来ます（`' 1 '` を `$$$9` へ転記すると `  1$`）。
- パック 10 進項目へ：最後の桁が `-std` によって違います（`'12:'` は `default` で 0120、`ibm` で 012:）。
- 日本語（national）項目と DBCS 項目へ：cobc 3.2 は `USAGE NATIONAL` が未完成だと言い、1 バイトの文字を転記します。
- 送出し側とバイトを共有する項目へ（`REDEFINES` による）。記述が同じ場合と、上のように写しから送る場合は除きます：cobc はゼロか送出し側のバイトを返し、数字でも同じです（`PIC S999` の `123` を重なる `PIC 9999` へ転記すると `0000`、`-123` を `PIC 999` へ転記すると `00p`）。
- PICTURE に `P` がある項目から、またはその項目へ。実測していません。

GnuCOBOL では、文字を数へ `MOVE` すると cobc 3.2 と同じ数になります：数字、その前の符号 1 つ、小数点 1 つで、空白、タブ、行末、コンマはどこにあってもかまいません。ほかの文字への対処は[ガイド](../../using/characters-to-numbers.md)にあります。

| 送出し側、`PIC X(4)` | `COMP-3` と `COMP-5` | `PIC S9(4)V99` と `PIC --9.99` |
| --- | --- | --- |
| `"12  "`, `" 1 2"`, `"1,2 "` | 12 | 12 |
| `"-12 "`, `"- 12"` | -12 | -12 |
| `"-1.5"`, `".125"` | -1, 0 | -1.50, 0.12 |
| `"12-"`, `"12A"` | 0 | 0 |

- `USAGE DISPLAY` の整数も同じ数を受け取ります。数でない文字のときは cobc が数字の一部かゼロをそこに残すため、その文で拒否します。
- 数字以外を含む文字定数は、`USAGE DISPLAY` の整数と `COMP-3` へは実行前に拒否します。cobc は定数の文字をそのまま置きます。
- `DECIMAL-POINT IS COMMA` ではコンマが小数点になり、ピリオドは無視されます。実行を始めたプログラムではなく、文のあるプログラムの句に従います。
- `COMP-1` と `COMP-2` へは、各文字を下位 4 ビットによって 1 桁の数字とみなします。
- `READ INTO` と `RETURN INTO` は、レコードの記述にかかわらず、集団項目でも、レコードの文字をこの方法で転記します。

`cobaltite run` とコンパイルしたプログラムはこのとおりに動きます（cobaltite-interp のテスト `zoned_moves`、`zoned_moves_to_characters` と `zoned_moves_refused`、`tests/compile/zoned-moves-gc.cbl`）。Java ができることはそれより少なくなります（cobaltite-java の `zoned_moves`）：

- 文字が数字なら数値を転記します。文字の項目へも同じです。
- 数字でない文字を zoned の項目または文字の項目へ転記するときは Java 独自の文で拒否します。`run` は cobc と同じくそれを転記します（`PIC S999` の `'1A2'` を `PIC XBXXX` へ転記すると `1 A2 `）。
- 負のゼロを符号付きの zoned の項目へ転記するときは Java 独自の文で拒否します。cobc と `run` では負のまま残ります（`-000` は `00p`）。
- 上で拒否する場合は同じ文で拒否します。

## パック数字の使わない半バイト

桁数が偶数の `COMP-3` 項目と、桁数が奇数の `COMP-6` 項目には、どの桁も使わない半バイトが先頭にあります。それがゼロでないとき：

| コンパイラ | 数の読み取り | `NUMERIC` |
| --- | --- | --- |
| Micro Focus | ◐ 点 [UAR020](../../unspecified-behaviour.md#登録済みの点)：拒否、またはその半バイトを除く | 同じ点 |
| IBM、ISO 1985 | ◐ 点 [UAR027](../../unspecified-behaviour.md#登録済みの点)：同上 | 同じ点 |
| RM/COBOL | ◐ 点 UAR027 | ✔ 真（Language Reference 12、Class Condition） |
| GnuCOBOL | ✔ その半バイトを除く（cobc 3.2 で実測）。二つのパック項目の一部の比較と、`SORT` や `MERGE` のキーは別で、下を参照 | ✔ 真 |

そこが `A` ～ `F` の項目は `NUMERIC` ではありません。それを読むと、GnuCOBOL 以外では実行が終わります。

GnuCOBOL の場合（cobc 3.2 で実測）：

- 絶対値が増えるとき、`ADD`、`SUBTRACT`、`PERFORM VARYING` の増分はその半バイトも含めて計算します。条件は、小数のない 18 桁までの `COMP-3` で、加える数が 9 桁または 4 バイトまでの整数 1 つであり、`ROUNDED` も句もないことです。絶対値が減るときは、その半バイトがゼロになります。
- `ON SIZE ERROR` または `NOT ON SIZE ERROR` があり、加える数が 1 つのとき、ゼロでない半バイトは桁あふれです。
- 未対応：`PIC 9(4)P` のように `PICTURE` の末尾に `P` がある項目への、一つの数の `ADD`、`SUBTRACT`、`PERFORM VARYING` の増分で、その半バイトが 0 でないとき、または上の句があって `PICTURE` を超えた和の数字が半バイトに入るとき。cobc 3.2 は加える数によって半バイトを数えたり数えなかったりします。実行はその文で止まります。
- 同じ記述のパック項目への `MOVE` はバイトをそのまま写します。整数部の桁数がより多いパック項目へは、その半バイトも 1 桁として移します。
- 数を格納するほかの文は、その半バイトをゼロにします。
- `SORT` や `MERGE` のキーでは、その半バイトをもう 1 桁として数えます。`A` ～ `F` は 10 ～ 15 です。
- 比較では除きます。ゾーン項目、2 進項目、定数、式との比較と、小数がなく 18 桁までの二つのパック項目の比較です。
- 未対応：二つのパック項目の比較で一方のそこに数字があり、一方に小数か `P` がある、18 桁を超える、または両方が桁数の同じ奇数の `COMP-6` であるとき。パック項目と、パック項目の `ABS`、`MAX`、`MIN`、`MEAN`、`MEDIAN` との比較も同じです。`P * 1` と `P + 0` は `P` と見なします。cobc 3.2 はその一部で数えます。実行はその比較で止まります。`MAX(T(ALL))` のように、このような関数がそのような半バイトを持つ項目の表を添字 `ALL` で受け取るときは、実行の前に拒否します（[対処](../../using/numbers.md#gnucobol-の場合)）。

## ポインタ

規則 `run.pointers` は、プログラムがどのポインタを持つかを示します：`ibm` は Enterprise COBOL 6.4 の Language Reference によるもの、`gnucobol` は cobc 3.2 の動作、`micro-focus` は Visual COBOL 8.0 の Language Reference によるものです。そのバイトの順序は `COMP-5` のものです（上記を参照）。

| | IBM | GnuCOBOL | Micro Focus |
| --- | --- | --- | --- |
| `USAGE POINTER`、`POINTER-32` | 4 バイト | 8 バイト | 4 バイト |
| `PROCEDURE-POINTER`、`FUNCTION-POINTER`、`PROGRAM-POINTER` | 8、4、✘ | それぞれ 8 | 4、✘ マニュアルにない、4 |
| 送出し側としての `ADDRESS OF` | `WORKING-STORAGE`、`LOCAL-STORAGE`、`LINKAGE` の項目 | `BASED` 項目も | `FILE SECTION` のものも |
| `SET ADDRESS OF` | `LINKAGE` のレベル 01 または 77 のレコード。[`REDEFINES` を持つもの](../../using/calls.md#setting-the-address-of-a-redefining-item)も可 | および `BASED` 項目；外側のプログラムの `GLOBAL` 項目は不可（cobc がコンパイルしない） | IBM と同じ |
| `SET ... UP BY`、`DOWN BY` | ✘ マニュアルにない | ✔ | ✔ レコードの中で。その外ではエラー |
| 比較 | `=` と `NOT =`、`NULL = NULL` は不可 | `<`、`>` なども | IBM と同じ |
| `MOVE`、`MOVE CORRESPONDING`、`INITIALIZE` | 認められていない；除外される | 転記される；`NULL` に設定される | `MOVE` はレベル 16 から [`SET` と同じ](../../using/other-results.md#set-と-move-の-as-と-typedef)、それより前は認められていない；`REPLACING` なしでは `NULL` に設定される |
| `DISPLAY` | 10 桁；手続きポインタと関数ポインタは不可 | `0x` と 16 進 16 桁 | 認められていない |
| `BY REFERENCE`、`BY CONTENT`、`BY VALUE` | ✔ `ADDRESS OF` も | ✔ ただし `BY VALUE ADDRESS OF` は不可（cobc 3.2 が誤って扱う） | IBM と同じ |
| `ALLOCATE`、`FREE` | ✔ `CHARACTERS` または `LINKAGE` のレベル 01 か 77 のレコード、`INITIALIZED`、`LOC 24` と `31`、`RETURNING` | ✔ `BASED` 項目の。小数部を持つ長さは不可 | IBM と同じ |
| `SET ... TO ENTRY`、ポインタによる `CALL` | ✔ `ENTRY` 文の入口点も可、入れ子プログラムのものは不可。Micro Focus では `ADDRESS OF PROGRAM` も可、未知の名前は `NULL` | ✔ 未知の名前は `NULL` になる | IBM と同じ |
| Java | ◐ [Java への変換](README.md#java-への変換)を参照 | ◐ 同左 | ◐ 同左 |

Micro Focus の `USAGE EVENT-POINTER`、`MONITOR-POINTER`、`MUTEX-POINTER`、`SEMAPHORE-POINTER` は拒否されます。`THREAD-POINTER` はアドレスと同じ長さです（注 ⁶）。それ以外の大きさを示すマニュアルはありません：Visual COBOL と Enterprise Developer 3.0 から 11.0 の `USAGE` 句にも、Net Express 3.1、4.0 と Server Express 2.0 のものにも、こうしたハンドルを受け取るライブラリのルーチンのページにもありません（[証拠](../../../evidence/README.md#mf-sync-pointer-size)）。

Micro Focus のスレッドは実行しません：

- この 4 つの用途の項目に対する `OPEN`、`SET`、`WAIT` は、項目の大きさがないため、実行前に拒否します。
- スレッドの `START` と、`THREAD-POINTER` を使う `WAIT` は実行前に拒否します。`START N` と `START PP`（項目の中のプログラム名、または手続きポインター）は正しい書き方ですが（HRLHLHPDFC05）、ファイルの `START` として扱うため、メッセージは `N is not a file` です。
- 名前が `CBL_EVENT_`、`CBL_MUTEX_`、`CBL_SEMAPHORE_`、`CBL_MONITOR_`、`CBL_THREAD_` で始まるルーチンの `CALL` は、最初の文の前に警告で知らせ、実行はその `CALL` で終わります（[ライブラリのルーチン](../../using/library-routines.md)）。
- プログラムの `THREAD-LOCAL-STORAGE SECTION` は `WORKING-STORAGE` として実行します（HRLHLHPDF304）。メソッドのものはまだで、実行前に拒否します。

アドレスはコンピュータのものではなく、インタプリタのものです：項目のバイトに入った数値なので、集団項目やファイルの `MOVE` で保たれます。

- なくなった記憶域のアドレスを再び割り当てるのは、未使用のアドレスが残っていないときだけです。4 バイトのポインタでは合計 4 GiB の後で、最も前になくなったものから使い、隣り合う空きをまとめる必要があった後はアドレスの順に使います。8 バイトでは起こりません。そのため、なくなった記憶域へのポインタ、たとえば終了したプログラムの `LOCAL-STORAGE`、取り消されたプログラムの記憶域、`FREE` が返した記憶域へのポインタは、使われた場所でエラーになります。アドレスを持たない `LINKAGE` の項目、`NULL` の `CALL`、`ALLOCATE` が与えたものでないアドレスの `FREE` も同様です。IBM のマニュアルはその場合に何が起こるかは定義されていないとしており、cobc 3.2 は他の記憶域を読むか、クラッシュするか、何もしません。GnuCOBOL についてわかっている違いは、アドレスの数値が異なることを除けば、これだけです。
- `INITIALIZED` のない `ALLOCATE` はゼロを与えます。
- 呼び出し側が渡さなかったパラメータは、IBM ではマニュアルのとおりアドレスを持たず、GnuCOBOL では cobc 3.2 と同じくその `ADDRESS OF` が `NULL` です。

Micro Focus での、ポインタを含む `INITIALIZE`：

- ポインタとオブジェクト参照を `NULL` にするかどうかは、レベルと、指令 `INITPTR`、`NOINITPTR` で決まります。しない場合はそのまま残します：
  - 2.1 以降の既定では、`LANGLEVEL"15"` 以上で設定し、それより下と、`NOMF`（メインフレーム方言がそうです）では設定しません。`INITPTR` と `NOINITPTR` はどのレベルでも有効です（HRLHLHPDF90B、GUID-71314EC2）。
  - レベル 12 の製品では常に設定し（lhpdf90b）、レベル 11 までの製品ではポインタを設定しません（lrpdf9）。
  - レベル 13 と 14 の製品では拒否します。レベル 14 の 2 つの手引きが一致しないからです（[UDI071](../../unspecified-behaviour.md#登録済みの点)）。`unguaranteed` では設定します。
  - レベル 11 までの製品では、オブジェクト参照を拒否します。lrpdf9 がそれを挙げていないからです（[UDI072](../../unspecified-behaviour.md#登録済みの点)）。`unguaranteed` ではそのまま残します。
  - ほかの項類の `REPLACING` はこれらに及ばないので、どちらも拒否しません。
  - テスト：`initialize_pointers_by_the_level_hrlhlhpdf90b_guid_71314ec2`、`initialize_pointers_at_level_14_udi071_lhpdf90b_hrlhlhpdf90b`、`micro_focus_initialize_objects_up_to_level_11_udi072_lrpdf9`（cobaltite-interp）、`initialize_and_alphabetic_by_the_level_hrlhlhpdf90b_guid_71314ec2`、`initialize_pointers_at_level_14_udi071_lhpdf90b`（cobaltite-java）、`langlevel-14-pointers-mf`（コンパイル）。
- `INITIALIZE ... REPLACING DATA-POINTER BY` または `PROGRAM-POINTER BY` と項目を指定すると、その種類の各ポインタを、`SET` と同じようにその項目に設定します。
- 指令 `FASTINIT`（3.0 からは既定で有効。2.3 Update 2 までは既定が NOFASTINIT。レベル 16 より前は NOFASTINIT として扱う：レベル 12 までは FASTINIT がなく（cyadir）、INITIALIZE は FILLER を変えない（Object COBOL 4.1 の lrpdf9.htm）、レベル 13 ～ 15 は 12 と 16 の両方にあるものを採る。テスト `fastinit_default_from_3_0_guid_4addae29`）では、集団項目の各表で、項目が設定される前に、最初の要素がその `FILLER` 項目とポインタを他の要素に与えます；`OCCURS DEPENDING ON` を持つ表の後、および可変長の項目の中では行いません。`NOFASTINIT` ではそれらをそのまま残します。
- `FASTINIT` が何をするかについては、ここにあるマニュアルには HRLHLHPDF90B のその一文しかありません：その指令のページ（Enterprise Developer 2.1 ～ 5.0 と 11.0 の GUID-4ADDAE29）は、通常の `INITIALIZE` が変えない内容を未定義にすると言い、既定値を示すだけなので、上の場合は引き続き拒否されます。
- `REPLACING OBJECT-REFERENCE` は、オブジェクト参照が IBM についてしか実行されないため拒否され、`REPLACING FUNCTION-POINTER` はすべてについて拒否されます。IBM と GnuCOBOL についてのポインタの種類も同様に拒否されます。

`FUNCTION-POINTER` の大きさはどのページも述べていないので、そのような項目は拒否されます：

- Visual COBOL と Enterprise Developer 3.0 から 11.0 では、予約語の表（MF12）、`JSON GENERATE`、`JSON PARSE`、`XML GENERATE` が扱わないもの、そして `PIC S9(9) COMP-5` をそれで再定義する `JSON GENERATE` の例（GUID-7D25F3CC）にしかありません。
- Net Express 3.0 から 4.0、Server Express 2.0、Object COBOL 4.1 には C の関数ポインタしかありません。

[CICS](../../execution/cics.md) では、`ADDRESS OF DFHCOMMAREA` は COMMAREA のアドレスであり、`EXEC CICS ADDRESS COMMAREA` が与えるものも同様です。`LINK` が実行したプログラムの記憶域はその後なくなりますが、`GETMAIN` が与えたものはなくなりません。

- [Micro Focus の画面](screens.md#micro-focus-の画面)
- [GnuCOBOL の画面](screens.md#gnucobol-の画面)

## XML と JSON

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
- このような文書は、処理手続きがどのイベントについても実行される前に拒否されます。Micro Focus でも同じです（`UXJ005`、`UXJ023`、`UXJ028` とサポートしないもの）。パーサーはその箇所より前のイベントを先に返しますが、`XML PARSE` はまずセグメントの終わりまでのイベントを読みます。
  - 文をより早く終えるはずのプログラム（`XML-CODE` に -1 を入れる）も同じく拒否されます。
  - `END-OF-INPUT` の後は処理手続き次第です：次のセグメントは処理手続きが渡した時点で読むため、拒否される時には前のセグメントのイベントは実行済みです。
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
  - 全文があるのは小さい二つのコピーブックだけで、中身は呼び出しではなく XML 文なので役に立ちません：`lixmltrm.cpy` は `XML-Status` を表示し、`Display-Status` を実行し、`XML TERMINATE` を実行してから、もう一度 `Display-Status` を実行します（GUID-4119B965）。`lixmldsp.cpy` は段落 `Display-Status` で、`XML-IsSuccess` が偽のとき `XML-NoMore` になるまで `XML GET STATUS-TEXT` と `Display XML-StatusText` を繰り返します（GUID-AAA1CAEE）。
  - 探した記録：[evidence.md](../../evidence/micro-focus.md#mf-xml-extensions)、および[登録集を探した記録](../../../evidence/README.md#micro-focus-the-copybooks-of-the-xml-extensions-searched-again)。
- GnuCOBOL について：属性としての `COMP` と `COMP-3` の項目（cobc はそのバイトをそのまま書き出す）、`COMP-1` と `COMP-2`、および有効でない数値。また、`TYPE` `ATTRIBUTE` または `CONTENT` と一緒に `WHEN` を伴う `SUPPRESS`：これがあると cobc 3.2 はディスクがいっぱいになるまで書き続けることがあります。

ページが何も書いていないことによる拒否は、「マニュアルが定めない動作」の登録簿の点です：`UXJ001` から `UXJ042`（[unspecified-behaviour.md](../../unspecified-behaviour.md#登録済みの点)）。

- メッセージは、プログラムがそこで行うことの後に、コード、点、調べたものを示します。
- `[unspecified]` と `--unspecified` のどのレベルも受け入れません。文に取れる値がないためです。値があるのは `UXJ029`、`UXJ030`、`UXJ032` から `UXJ035`、`UXJ039` から `UXJ042` の `unguaranteed` だけです。
- 実行中に出会う点は実行前に決まるので、コンパイルしたプログラムも同じ文で拒否します。
- テスト：`crates/cobaltite-interp/tests/unspecified_markup.rs` の `markup_points_are_refused_at_every_level` と、`apps/cobaltite-cli/tests/compile` の `markup-unspecified-mf`。

### Micro Focus の JSON

Visual COBOL と Enterprise Developer の `JSON GENERATE`（GUID-EA039140、3.0 以降）と `JSON PARSE`（GUID-B0078DBA、5.0 以降）のページとその付録、コード（GUID-199F7690、GUID-77942915）、特殊レジスタ（HRLHLHCLANU020。`JSON-CODE` と `JSON-STATUS` は `S9(9) BINARY`）は IBM のものの翻訳です：数字とテキストの変換とトリミング、名前、エスケープ、`NAME`、`SUPPRESS`、`CONVERTING … BOOLEAN`、`OMITTED`、`COUNT`、`JSON-CODE` 1。そこで IBM の実装を使い、次の点が異なります：

- テキストは UTF-8、国別の受け取り側なら UTF-16 です。`ENCODING` はなく、エラーです。国別項目は[拒否されます](national-dbcs.md#micro-focus-の国別項目と-dbcs-項目)。
- `INDICATING`、`IGNORING`、`CONVERTING … NULL` と集団項目の添字 `ALL` は、Visual COBOL 11.0（レベル 24）のとおりです（c5hUvFM3~REdTprn24lLIg、rO5PKRtYxXpyRfrc_2cbqw、ap9ZLBEBQgJvQ8RYDXbucA）：
  - 句の働きは IBM 6.4 と同じです。`CONVERTING` のある項目に `IGNORING` を書くとエラーです。IBM では `NULL` からの変換のときだけエラーです。
  - `JSON PARSE` の標識は集団項目の外にあってもかまいません。項目の名前がテキストにないときも「null ではない」の値が入ります。
  - どのページも述べていないものは拒否します：標識の付いた null の後の `JSON-STATUS`、表より短い配列、標識への `NAME` や `SUPPRESS`、テキストにある標識の名前（`UXJ032` から `UXJ035` と `UXJ039` から `UXJ042`。`unguaranteed` に値があります）、互いに矛盾する句（`UXJ036`、`UXJ037`）、名前のある表への `ALL`（`UXJ038`）。[プログラムへの影響](../../using/json-null.md)。
- `JSON PARSE` は `CONVERTING` のない `true` または `false` に `JSON-CODE` 105 を（IBM：107）、`SUPPRESS` が除く項目の名前に `JSON-STATUS` 2 を与えます（その付録 E）。その項目がないかのように扱います。
- `JSON-CODE` には 102、103、107、108 がなく、`JSON-STATUS` 4 もありません。そこでプログラムの実行時に次を拒否します：JSON の値の後のテキスト、一つのオブジェクトに二度ある名前、配列である JSON テキスト。数字でない項目への JSON の数（IBM は整数として転記します）と、名前がテキストにない項目の `SUPPRESS`（唯一の例では名前があります）も拒否します。
- データ名の先頭の `#` は JSON の名前に含まれません（Visual COBOL 11.0 の AseJ0ppO6JrB4gBS5rE5FA、c5hUvFM3~REdTprn24lLIg）。除かれるのは一つだけで、`XML GENERATE` でも同じです（Su1UnFQnEH6nn8hS27gU_Q）。`NAME` で指定した名前では残ります。それより古い版は触れておらず、ここでは同じ規則です。[プログラムへの影響](../../using/json-names.md)。
- 出現のない表に、`JSON GENERATE` は `[]` を書きます（Visual COBOL 11.0 の c5hUvFM3~REdTprn24lLIg、一般規則 8。Enterprise Developer 12.0 のチュートリアルの出力、cpb1742952288102）。JSON GENERATE の付録 B（GUID-6466D4E3）は、そのような表だけを持つ集団項目を `null` とします。チュートリアルはその集団項目を `"children":{"child":[]}` と示すので、付録 B では決まりません。
- `OCCURS DEPENDING ON` のある表の後の項目：
  - 省略値の `NOODOSLIDE` では、`JSON GENERATE`、`JSON PARSE`、`XML GENERATE` はそのような項目のある集団項目を受け付けます。表は実際にある出現だけになり、後の項目はすべての出現の領域の後にあるままです（Enterprise Developer 2.1 の HRLHLHPDF40F）。`ODOSLIDE` では出現のすぐ後にあります。Java はこれにまだ対応していません。
  - 出現の数は `OCCURS` の integer-1 から integer-2 まででなければなりません（同じページの一般規則 4b）。`1 TO` では、チュートリアルのとおり 0 でもかまいません（abk1742952287635）。それ以外の数では、実行がその文で終わります。0 以上の小さい数は受け入れることができます（`URR060`）。[プログラムへの影響](../../using/json-tables.md)。
  - `ODOSLIDE` がなければ、`DEPENDING ON` のある表を中に持つ表は拒否します（GUID-C0AA0079）。
  - `MOVE` などほかの文では、`NOODOSLIDE` で表の後に項目がある集団項目はすべての反復を持ちます（[影響を受けるプログラム](../../using/occurs-count.md)）。
  - 受け取り項目、`COUNT` の項目、テキストのどれかが、表に今はない出現の領域にあり、表の後に項目が続くと、実行が終わります。`NOODOSLIDE` では集団項目がすべての出現を持ち、重なるためです。
- `JSON PARSE` はプログラムの実行時に、英数字項目への ASCII 以外の文字を拒否します。そこでのコードページを述べるページがないためです（`UXJ029`）。`--unspecified UXJ029=unguaranteed` はソースのエンコーディングで入れます。
- `JSON GENERATE` の `SUPPRESS` が最も外側の集団項目に何も残さないとき、4.0 以降はその値として空のオブジェクト `{"G":{}}` を書き（GUID-EA039140、12.0 の bo4qNheOXKz7ZQdSPlaI1g）、3.0 は `{"G":null}` を書きます（3.0 の GUID-EA039140）。規則は `run.json-all-suppressed` です。その下にあって何も残らない集団項目は、どの版でも省きます。[例](../../using/json-null.md#suppress-が集団項目に何も残さないときmicro-focus)。
- `JSON GENERATE` はプログラムの実行時に、英数字項目の ASCII 以外の文字を拒否します（どのコードページから UTF-8 になるかを述べるページがありません）。実行前には `COMP-1` と `COMP-2` を拒否します。付録 C が `COMP-2` に与える PICTURE を自ら無効とし、`COMP-1` の丸め方も述べていないためです。`NAME` の ASCII 以外の名前は文字と同じ理由で拒否します。
- `JSON PARSE WITH DETAIL` は、書くメッセージがなければ、この句がないときと同じに実行します（ap9ZLBEBQgJvQ8RYDXbucA）。
  - `JSON-CODE` や `JSON-STATUS` の理由ごとに一つのメッセージがあり、どこに、どの順で書かれ、オフセットをどう数えるかを述べるページがありません（`UXJ030`）。そのとき実行はこの文で終わります。
  - `--unspecified UXJ030=unguaranteed` は警告を出し、コードの表（XFDxownIyb4srCaYz71Jpw、fuBtLnZ~pzGPW_x~V7aQ5g）の文をエラー出力に書きます。

### Micro Focus の XML

指令 `XMLPARSE`（GUID-958A71F1）は Visual COBOL 3.0 から 11.0 で既定が `XMLSS` で、これは「IBM Enterprise COBOL Version 4 の情報とイベント」を返します（GUID-DC36414C）。そのイベントの表（HRLHLHCLANU020）は IBM のものと同じで、`XML-CODE` は `S9(9) COMP`、`XML-INFORMATION` は `S9(9) BINARY` です。`XML GENERATE` のページ（HRLHLHPDFC0G）が述べる数字とテキストの変換とトリミング、エスケープは IBM と同じで、既定の `PRESERVECASE`（HRCDRHCDIRC9）は名前の大文字小文字を保ちます。そこで IBM の実装を使い、次の点が異なります。`XMLPARSE"COMPAT"` は拒否し、`NOPRESERVECASE` では `XML GENERATE` のデータ名を大文字にします（「未定義の場合は起きたときに拒否」を参照）：

- `XML PARSE` は `&` を含む文書をプログラムの実行時に拒否します：参照について `XMLPARSE` のページは、ネイティブコードの `COMPAT` がそれを別のイベントとして返し、JVM の `XMLSS` がテキストとつなげることしか述べておらず、ネイティブコードの `XMLSS` がどうするかは書かれていません。宣言されていない接頭辞も拒否します：IBM はこれに警告を返しますが、XMLSS のコード（HRLHLHAXME01）には戻りコード 0、`C`、10、18 しかありません。一致しない終了タグは IBM と同じく `000C3035` です。
- `XML GENERATE` は XML が持てない文字を、`hex.` に名前を続けた要素にバイトの 16 進で書きます。IBM と同じですが、`XML-CODE` は 0 のままです。400 が唯一のコードだからです。16 進の数字がすべて 0 から 9 のバイトだけをこのように書きます。英字が大文字か小文字か、属性と内容ではどうするかをページが述べていないためです。それ以外はプログラムの実行時に拒否します。
- `ENCODING` は注記にすぎず、テキストは UTF-8 です。国別の項目、`RETURNING NATIONAL`、`XML-NTEXT`、`XML-NNAMESPACE`、`XML-NNAMESPACE-PREFIX` は[拒否します](national-dbcs.md#micro-focus-の国別項目と-dbcs-項目)。
- ページが述べていないため拒否するもの：`WITH XML-DECLARATION`（エンコーディングは国別の受け取り側についてしか書かれていない）；中身のない要素（`XML GENERATE` がプログラムの実行時に拒否する）；`xml` で始まる名前（数字で始まる名前に `_` が付くことしか書かれていない）；ASCII 以外の文字；JSON と同じく `COMP-1` と `COMP-2`；出現のない表（`UXJ002`）。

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

4 つの点はウェブでも検索し、Enterprise Developer と Visual COBOL の 2.1 から 2.3 のページ（3.0〜11.0 と同じ文章で、`GUID-958A71F1` のページはありません）、Net Express 5.1 WS1 と 6.0、Server Express 5.1 と 6.0 でも再度調べましたが、決め手になるものはありません。見つかったもののうち、Visual COBOL 4.0 の「XML considerations」（GUID-FC9A4AF5）は XML Extensions についてで、この構文のものではありません。探した記録は [evidence.md](../../evidence/micro-focus.md#mf-xml-four-points) にあります。したがって拒否はそのままで、それぞれテスト `xml_of_micro_focus` で固定されています。

## IBM のオブジェクト指向 COBOL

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

GnuCOBOL はオブジェクト指向を持たないので、これらは拒否されます。Micro Focus は独自のものを持ちます。[後述](oo-micro-focus.md#micro-focus-のオブジェクト指向-cobol)を参照してください。

- [Micro Focus のオブジェクト指向 COBOL](oo-micro-focus.md)

## コマンドラインと環境

`--dialect GC` と `MF` では、`cobaltite run PROG.cbl -- one "two 2"` のように `--` の後に来るもの、およびコンピュータの環境変数がプログラムに渡されます。`--input` を付けると、どちらも[記述の中](../../using/input/README.md)にあります。

| | GnuCOBOL | Micro Focus |
| --- | --- | --- |
| `ACCEPT ... FROM ARGUMENT-NUMBER`、`ARGUMENT-VALUE`、`COMMAND-LINE`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `DISPLAY ... UPON ARGUMENT-NUMBER`、`COMMAND-LINE`、`ENVIRONMENT-NAME`、`ENVIRONMENT-VALUE` | ✔ | ✔ |
| `ACCEPT ... FROM ENVIRONMENT "X"` | ✔ | ✔ `ACCEPT` の書き方 6（Enterprise Developer 4.0 から 11.0 の HRLHLHPDF801）。名前はリテラルでなく英数字データ項目に入れ、受け取り側も英数字項目とする。`DISPLAY ... UPON ENVIRONMENT-NAME` と `ENVIRONMENT-VALUE` で設定した値が優先される。環境変数が存在しないときは `ON EXCEPTION` を実行し、受け取り側の値は不定となる（Visual COBOL と Enterprise Developer 4.0 から 11.0。3.0、Net Express、Server Express、Object COBOL にはこの書き方がない）。ここでは受け取り側を変えず、それを読む `ON EXCEPTION` の文は拒否する。その後、何かを入れる前に使うとプログラムは終了する。規則は `READ` が未定義のまま残すバイトと同じ（`cobaltite run` とコンパイルしたプログラム。Java はこの文を実行しない） |
| `SET ENVIRONMENT` | ✔ | ✘ マニュアルにない |
| 変数に設定する値の末尾の空白 | 切り取られる | 値の一部になる |
| 引数が存在しない番号の `DISPLAY ... UPON ARGUMENT-NUMBER` | 例外 | マニュアルでは未定義なので、プログラムはエラーで終了する |

GnuCOBOL についてはこれが cobc 3.2 の動作です。Micro Focus についてはそのマニュアルによるものですが、マニュアルは次の三点を示していないので、GnuCOBOL と同じように扱います：`COMMAND-LINE` はプログラム名を除いた引数を、間に空白を一つ入れて持つこと；それ以上引数がなければ項目はそのまま残ること；そのような変数がなければ空白を受け取ること。プログラム名（引数 0）はサポートしていません。プログラムが設定したものはそのプログラム自身にだけ有効で、そのファイルを見つけるためにも使われます。

- [ソース中のオプション](options.md)

## cobc のオプション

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

GnuCOBOL の予約語、および `-freserved-words` の一覧（`acu`、`bs2000`、`cobol85`、`cobol2002`、`cobol2014`、`gcos`、`ibm`、`mf`、`mvs`、`realia`、`rm`、およびそれがない場合と同じ `default`）は、3.2 の `cobc --list-reserved` がそれらとともに出すもので、cobc が文脈依存と呼ぶものを除きます。独自のファイルにある一覧はサポートしていません。`[names.words]` は一覧の語を変更します。GnuCOBOL が予約し、これらの一覧が予約しない語は、ソースがそれを宣言している場所では名前です；キーワードとして使われると厳格モードが報告します。その場合 cobc は何もコンパイルしないためです。`OVERRIDE` を伴う `$SET` が解放するものは、そこでは見ません。`names.reserved-words` はその他の方言では拒否され、`[names.words]` は GnuCOBOL と Micro Focus 以外では拒否されます；Micro Focus は指令でも予約語を変更します（[ソース中のオプション](options.md#ソース中のオプション)を参照）。

`intrinsics` を使うと、組込み関数の名前は `FUNCTION` なしでその関数を表します。項目がその名前を持つ場所でも同様です。`check` はそれを知っています；`run` と `java` は、`REPOSITORY` の中の `FUNCTION ALL INTRINSIC` と同じく、そのような関数を拒否します。後者を実行するのは `--dialect MF` だけです。

オプションがなくても cobc 3.2 は次のことも行い、こちらも `--dialect GC` で同じようにします：

- `COPY ... IN` または `OF` が指定するライブラリにない登録集は、ライブラリの指定がないものとして別の場所から取り込まれ、警告が出ます。
- 定義されていない名前に対して警告しか出ないのは、整数、文字の定数、定数からなる決して真にならない条件の後、たとえば `78 K VALUE 115` のときの `IF K < 16` の後です：その後の文で、次の条件または `ELSE` まで、`END-IF` の後も、記述文の終わりまでです。モデルは `crates/cobaltite-semantics/src/never.rs` にあり、`EVALUATE`、`WHEN`、`PERFORM ... UNTIL` を含みます；規則は `names.warn-after-constant-conditions` です。`check` はそれについて注記を出し、`run` は拒否します。

## Micro Focus の LINE SEQUENTIAL ファイル

そのマニュアルにより、既定の実行時スイッチ N（オン）と T（オフ）で：x"1F" までの各文字の前に NUL が書き出され、読み込むときに再び取り除かれます；NUL のないタブは、8 の倍数の次の桁まで空白になります；空白はタブとして書き出されません。行の終わりは Windows では x"0D0A"、UNIX では x"0A" です（BKFHFHORGSS005）。どちらになるかは、Cobaltite を動かすマシンではなく規則の `platform` で決まります（[semantic-rules.md](../../execution/semantic-rules.md)）。`platform` がなければ、このようなファイルは読みも書きもしません。そのようなファイルは `I-O` で開くことができ、`REWRITE` は最後に読んだ行を、ディスク上で同じ長さの行で置き換えます。長ければ 44 を返します。マニュアルが示していないことは、サポートしていないものとしてプログラムを終了させます：レコードより長い行（その残りは次の `READ` が受け取る）、および前に NUL のない制御文字。ディスク上でより短い行での `REWRITE` の後に古い行の何が残るかは、既定で拒否する点 `UFI009` です（[ファイル状態](../../using/file-statuses.md)）。Java も同じです。

形式 1 はこのファイルにも使えるので、Object COBOL 4.1 から `WRITE` に `ADVANCING` を付けられます（HRLHLHPDFC0E）：

- `BEFORE ADVANCING 1 LINE` は、この句のない `WRITE` と同じく行を終えます。`platform = "unix"` では、2 行以上の `BEFORE ADVANCING n LINES` はその後に n - 1 行の空行を残し、それぞれ x"0A" です。
- `platform = "windows"` では、2 行以上を既定で拒否します（`UFI042`）。空行が x"0D0A" か x"0A" かを述べたページがないからです。`--unspecified UFI042=unguaranteed` では x"0D0A" を書きます。
- `AFTER ADVANCING`、`BEFORE ADVANCING PAGE`、`BEFORE ADVANCING 0 LINES` は既定で拒否します（[`UFI042`](../../unspecified-behaviour.md)）。各行の行末のほかに制御文字を書きますが（COBOL for UNIX 5.0 の system-reference-2-54）、どの文字かを述べたページがないからです。`--unspecified UFI042=unguaranteed` では、レコードの前に行ごとの x"0A"、改ページには x"0C" を書き、どのレコードの後にも行末を書きます。
- COBOL 3.2 以前では、このファイルの `ADVANCING` をすべて拒否します。「must not use the BEFORE or AFTER clause」とあるからです（3.2 の file.1）。3.2 より前の版にはこのページがなく、3.2 と同じに扱います。

## Micro Focus で存在しないファイル

既定の指令 `OPTIONAL-FILE`（HRCDRHCDIR4W）では、`OPEN I-O` と `OPEN EXTEND` はファイルを `OPTIONAL` として扱います（HRLHLHPDFA07 の `OPEN`）。存在しないファイルは作られ、状態は 05 になります。これは存在しなかった `OPTIONAL` ファイルの状態です。`NOT OPTIONAL` があると、`OPEN I-O` は 35 です。`EXTEND` にはこの指定は効きません（HRLHLHPDF209）。順ファイル、行順ファイル、相対ファイル、索引ファイルのどれでもそうです。IBM と GnuCOBOL では `OPTIONAL` の付いたファイルだけが作られ、それ以外は 35 になります。`NOOPTIONAL-FILE` ではどちらも 35 になります。`RM` がこの指令を設定する場合も同じです（BKCGCGRMCIS002F015、Enterprise Developer 2.3 Update 1）。

## 開かれていないファイルへの長さが有効でないレコード

レコードの長さが有効でなく、しかもファイルがその文のために開かれていないか、`REWRITE` の前にレコードが読まれていないとき、`WRITE` や `REWRITE` の状態は 2 つ考えられます。GnuCOBOL では `cobc` 3.2 と同じくファイルの状態 48、49、43 です。ほかのすべての方言では点 `UFI056` で、既定ではその文で拒否し、`unguaranteed` では GnuCOBOL と同じになります（[evidence](../../../evidence/README.md#state-before-length)）。

## IBM のファイルの環境変数

ファイルは、環境変数 `DD_` と名前、または名前だけの環境変数が示す場所にあり、どちらもなければ名前そのものです。IBM ではその名前は assignment-name の外部名で、`label-` と `S-` または `AS-` の後ろの部分です（SC27-8713-03 の 142 ページ）。インタープリター、ネイティブ・コード、Java は同じ動作をします。

IBM では名前だけの変数は、パスではなく動的割り振りのオプションを持ちます（規則 `run.files.variable-contents = "allocation"`、"Assignment name for environment variable"、143-145 ページ）：

- QSAM ファイルと行順ファイルでは `PATH(` と絶対パスで、それがファイルになります。
- または `DSN(` と z/OS のデータ・セットで、144 ページと 145 ページが QSAM ファイルと VSAM ファイルについて描くオプションを伴います。ここではデータ・セットを割り振れないので `OPEN` は状態 98 を返し、オプションが正しくない場合も同じです（143 ページ）。`SORT ... USING` と `GIVING` でも同様です。オプションは図のとおりに調べ、値そのものは z/OS のものです。

ほかの方言は値をパスとして扱います：

- GnuCOBOL（cobc 3.2 の `-std=default` と `ibm`、手で測定）は値をパスとして扱い、`"path"` です。RM/COBOL も同じです（RM/COBOL 12 の User's Guide の 24-25 ページと 68-70 ページ）。このとき `PATH(...)` は存在しないフォルダー `PATH(` の中の名前になります。
- Micro Focus も値をパスとして扱いますが、探し方が異なります（次の節）。

<a id="environment-variables-of-files-for-micro-focus"></a>

## ファイルの環境変数：Micro Focus

Micro Focus は、ファイル名（定数、データ項目の内容、または `ASSIGN TO EXTERNAL` の名前）を要素ごとにマップします（規則 `run.files.variable-contents = "micro-focus"`。Enterprise Developer 11.0 の「ファイル名マッピング」BKFHFHNAMEU002、Visual COBOL 11.0 の Filename Mapping、xyn1742952235418 と同じ）。

要素のマップのしかた：

- 要素は区切り文字の間の部分で、区切り文字は Windows では `\`、UNIX では `/` です。
- 各要素について、前の `$` を除き、環境変数 `dd_` と要素、次に `DD_` と要素を探し（Server Express 4.0 SP2 の mgfile の「Filename Mapping」、例 1 と例 2）、要素だけの変数は `ASSIGN TO EXTERNAL` か `$` があるときだけ探します。
- 見つかった値が要素に代わり、なければ要素はそのままです。ただし、区切り文字の前の `$` 付きの要素は、その区切り文字とともに除かれます。マップされない `$` 付きの最後の要素は、`$file1` 単独と同じくそのままです。最初の要素が除かれるのは、`$` で始まり区切り文字を含む名前だけです（Visual COBOL 2.3 Update 2 と 11.0 の BKFHFHNAMEU002。HHFLCHNAME06）。したがって何も設定されていなければ `A/$X` は `A/$X` です。
- したがって `ASSIGN TO "$file1"` は `dd_file1`、次に `file1` の場所にあり、なければ `$file1` です（HHFLCHNAME06）。定数 `"F"` は変数 `F` を使いません。
- `ASSIGN TO EXTERNAL UT-S-MASTER` の名前は最後のハイフンの後ろ、`MASTER` です（HRLHLHPDF209、BKFHFHNAMES006）。その後ろに何もなければプログラムは実行しません。
- IBM のオプション `PATH(` と `DSN(` は読みません。
- 区切り文字はプラットフォームのもので、プラットフォームは規則が示します（`platform = "windows"` または `"unix"`）。プログラムを実行するコンピューターではありません。わからないときは、両者でマップの結果が異なる名前は開かず、プログラムは理由を示して止まります。

サポートせず、現れたら拒否するもの：

- `$$` と Fileshare サーバー。
- Windows でのパイプ、またはプラットフォームがわからないときのパイプ：[Micro Focus のパイプ](#micro-focus-のパイプ)を参照。

`;` を含む値は複数のパスを示し、Windows でも UNIX でも同じです（複数パス、Visual COBOL 2.3 Update 2 と 11.0 の BKFHFHNAMES009。Server Express 1.0 から 2.2 と Net Express 3.0 から 4.0 の fhname の 3.3.1。Server Express 4.0 SP2 から 5.1 と Net Express 5.0、5.1 の fhname）。要素は各パスに順に置き換えられ、名前の残りがその後に続きます。どのパスを取るかは OPEN によります：

- `INPUT`、`I-O`、`EXTEND` は、ファイルが見つかった最初のパスを取ります（"対象のファイルが検出された最初のパスに展開されます"）。次のパスに進むのは「ファイルが見つからない」ときだけで、それ以外のエラーはその OPEN のエラーです。
- どのパスにもないファイルは、それを作る `I-O` と `EXTEND` が最初のパスに作ります。`INPUT` は 35 です。
- Server Express 4.0 SP2 と Net Express 5.0 からは、`OUTPUT` と `SORT ... GIVING` は最初のパスを取ります（"定義されている最初のパス"。"expanded to the first path named"、Server Express 4.0 SP2 の fhname）。ただし、ファイル ハンドラー構成ファイルの `[XFH-DEFAULT]` に `SEARCHONCREATE=ON` があれば（HRFLRHEXFH29）、ファイルが見つかった最初のパスを取ってそのファイルを上書きし、なければ最初のパスです。
- それより前、Server Express 1.0 から 2.2、Net Express 3.0 から 4.0 とレベル 11 では、`OUTPUT` もファイルを探します。「I/O、OUTPUT または EXTEND として開かれたファイルについて、パスのどの部分でもファイルが見つからない場合、このファイルは、検索順序の最初にあるディレクトリに作成されます」（Server Express 2.2 の fhname の 3.3.1。英語版の各バージョンも同じ）。
- `dd_dir=/a;/b;` でファイルが `/b` にだけあるとき、`dir/f` の `INPUT` と `EXTEND` は `/b/f` を使い、`OUTPUT` は `/a/f` を作ります（`MF:SX-2.2` と `MF:NE-3.1` では `/b/f`）。
- レベル 13 から 24 では `:` はパスの区切りではありません。UNIX の `dd_C=d:x` はパス `d:x` です（`:` を使うのは COBOL 3.2 だけです）。

OPEN のとき、ファイルを作る前に拒否するもの：

- レベル 12（Net Express 4.0、または 5.0 と Server Express 4.0 SP2）と Server Express 4.0 SP1（英語版の File Handling がどのミラーにもありません）で、最初以外のパスにあるファイルの `OUTPUT`。上の二つの規則が異なるファイルを示すためです。
- 1 つの名前の 2 つの要素にあるリスト。ページが述べるのは 1 つです。
- 最後より前の空の項目。最後の空の項目（ページ自身の `dd_dir=/a/b;/c/d;` のように）は無視しますが、ファイルがどのパスにもなく、リストの要素を除いた名前の場所にあるときは拒否します。その空の項目はカレント ディレクトリを表すかもしれず、ページは述べていないためです。
- ライブラリ、つまり `.lbr` を含む項目（ライブラリ名、BKFHFHNAMES010）。ここでは行いません。
- COBDATA が設定されているとき：区切り文字のないリストのパス、または `DIALECT"ACU"` でのリスト全般。COBDATA がリストのパスにも適用されるかをどのページも述べていないためです。
- Java では、`SEARCHONCREATE` が最初以外のパスまたは上の拒否のどれかを示しうる `OUTPUT` で、ファイル ハンドラー構成ファイルがあるとき。Java はその中の `SEARCHONCREATE` を読まないためです。

Object COBOL 4.1 と COBOL 3.2 には複数パスの独自の規則があります（下記）。テスト：`cobaltite-runtime` の `mapping_of_2_x_bkfhfhnameu002_bkfhfhnames009`、`cobaltite-interp` の `micro_focus_2_3_files` のプログラム（`path_lists_of_2_3_bkfhfhnames009`、`path_lists_refused_bkfhfhnames009`、`search_on_create_hrflrhexfh29`、`output_of_lists_before_4_0_sp2_fhname`）、`cobaltite-java` の `path_lists_bkfhfhnames009` と `path_lists_refused_bkfhfhnames009`。

引用符とエスケープ文字。どちらも実行時構成で設定します（下記）：

- 空白を含む名前は引用符で囲み、引用符は名前の一部ではありません（「ファイル名の動的割り当て」BKFHFHNAMES005 の例 2）。これはどのプラットフォームでも同じです。引用符はチューナー `filename_quote_char` で、デフォルトは `"` です。二つ続く引用符は一つの引用符を表します（HRRTRHRTCF11。プラットフォームを示していません）。
- チューナー `filename_escape_char` があれば、その後ろの文字はそのまま名前の一部になり、エスケープ文字自身はなりません（HRRTRHRTCF12）。`$`、`\`、`/` の前のエスケープ文字と末尾のエスケープ文字は拒否します。マップがそれをどう扱うかをどのページも述べていないためです。

マッピングの手順は、規則が示すバージョン（`syntax = "MF:<version>"`）のものです。バージョンがなければ最新のもの、つまり上に書いたものです。バージョンごとのマニュアルは三点で異なり、各バージョンは自分のマニュアルに従います。

- Server Express 4.0 SP2 と Net Express 5.0 以降は、すべての要素をマップします（Server Express 4.0 SP2 と 5.0、Net Express 5.0 の fhname。Net Express 5.1 WrapPack 1 と Server Express 5.1 WrapPack 2 の fhname_7。Enterprise Developer 3.0 から 11.0 の BKFHFHNAMEU002）。Enterprise Developer と Visual COBOL 2.1 から 2.3 Update 2（レベル 16 から 18）も同じです：Visual COBOL 2.3 Update 2 のファイル名マッピング BKFHFHNAMEU002、および Enterprise Developer 2.1 から 2.3 Update 1 の Windows 向けの `BKFHFHNAME`。そこでは `DD_` が Windows の環境変数に挙げられ（2.1 から 2.3 Update 2 の HRENRHENVV01）、Server Express 4.0 SP2 の mgfile のとおり `dd_` の後です。テスト：`cobaltite-interp` の `elements_of_2_3_bkfhfhnameu002`。
- Server Express 1.0、2.0、2.2 と Net Express 3.0、3.1、4.0 は、最初の要素だけをマップします（それぞれの fhname。Server Express 2.2 は見つかった唯一のページである日本語版）。名前の残りは書かれたとおりです。
- Server Express 4.0 SP2 以降は `dd_` の次に `DD_` を探します（4.0 SP2 の mgfile、BKFHFHNAMEU002）。それより前の fhname は `dd_` だけを挙げますが、`DD_` を探さないとは述べていません（Object COBOL 4.1 は両方を探します）。そのため、これらのバージョンでは `DD_` の変数だけがマップする名前を拒否します。
- Server Express 1.0 から 2.2 では、要素の `.` を変数名で `_` と書きます（"you must replace the "." with the underscore character"、fhname）。Net Express と Server Express 4.0 SP2 以降はそうしません。

Object COBOL 4.1（`MF:OC-4.1`）には独自の手順があります（その fhname の 2.3）。

- 最初の要素だけを、`.` を `_` として `dd_` または `DD_` でマップし、`ASSIGN TO EXTERNAL` では要素そのものでもマップします。
- 区切り文字、`-` または数字で始まる名前はマップしません。
- 先頭の `$` はマッピングを強制します（2.3.5）。`"$file1"` は `dd_file1` か `DD_file1`、次に `$file1` の場所で、どれもなければ OPEN は 35 になり、ファイルは作りません。先頭の `$` だけが特別で、`x/$y` は `x` だけをマップします。
- `dd_` の値が `;` を含むとパスのリストです（2.3.1）。そのファイルがある最初のパス、なければ最初のパスを選び、OPEN I-O、OUTPUT、EXTEND でも同様で、どこにもないファイルは最初のディレクトリに作ります。COBDATA は区切り文字を含むパスには働きません。
- EXTERNAL の名前は最後のハイフンより後の部分でマップします（"only the last element of the filename following the final hyphen is significant"、2.3.2）。`dd_` か `DD_`、次にその `$` の変数、次に変数そのものを探すので、`UT-S-MASTER` は `dd_MASTER` です。
- 拒否するもの：`$` の値にリスト（`;`）、パイプ、`&` がある場合（2.3.5 の文を付けます）。`file1` だけがある `$file1`（ページは `file1` を探さないが、後のページは探します）。`$` だけ、または `$dir/file1`。リストの最後以外の空の要素、または `;` で終わりファイルがその要素を除いた名前にある場合。COBDATA があるときのリスト中の区切りのないパス。どの変数もマップしないハイフン付きの EXTERNAL の名前。`dd_` と `DD_` が両方とも異なるパスに設定されている場合。

COBOL 3.2（`MF:COBOL-3.2`）にも UNIX での独自の手順があります。Micro Focus COBOL System Reference 第 1 巻（HP B2433-90044、Issue 2 April 1994。COBOL 3.2.20 の `main.1` が挙げる本）第 11 章 External File-name Mapping の "Operation"、51 ページで、COBDATA は第 2 巻（B2433-90046）の 72 ページにもあります。実質は Object COBOL 4.1 の手順で、違いは次のとおりです。

- 値の中の複数のパスは `:` で区切り、順に探します。先頭の `:` はカレントディレクトリです。どこにもないファイルは最初のパスで開くか作ります（"it will be created in the first directory in the search sequence"、"If no file is found, the first directory is used if a file is to be created"、72 ページ）。EXTEND を含め、どの開き方でも同じように探します。72 ページは開き方を区別せず、51 ページは複数のパスを "for files OPENed for INPUT or I/O" とするものの、次の文で OUTPUT にも使っています。
- `ASSIGN TO EXTERNAL`：変数は最後のハイフンより後の部分です（`a-b-c-defg` は `dd_defg`、次に `$defg`、次に `defg`）。
- 先頭の `$` はマッピングを強制します。`"$file1"` は `dd_file1` か `DD_file1`、次に `$file1` で、どれもなければ OPEN は 35（"file not found"）になります。ページがマップされない名前は探さないと述べるためです。値は一つのファイル名でなければならず、`:` のリスト、パイプ、`&` は 51 ページの文を付けて拒否します。
- 空の変数はマップしません（"the contents of this are not set"）。
- COBDATA（`:directory:directory...`）は、名前をマップする変数がないときだけ使います（"The full mapping order for files is: 1. Any dd_ or cobcap environment mappings 2. Any ASSIGN TO EXTERNAL mappings 3. Any COBDATA environment mappings"、72 ページ）。`/` を含む名前にも使います。`/` か `-` で始まる名前は、COBDATA があってもそのままです。
- 数字で始まる名前は `dd_` ではマップしませんが、ページが `/` と `-` しか挙げない COBDATA はマップします。
- COBCONFIG がないときの実行時構成ファイルは `$COBDIR/cobconfig` です（下記）。

`MF:COBOL-3.2` で OPEN のときに理由を示して拒否するもの：

- UNIX 以外のプラットフォーム、またはわからないプラットフォーム：本は UNIX のものです。
- `dd_` と `DD_` が両方とも異なるパスに設定されている場合。
- パスのリストへの `$`、その値にパイプか `&` がある `$`、`/` を含む名前の前の `$`（"supported only when mapping is to a file-name"）。`dd_file1`、`DD_file1`、`$file1` がなく `file1` がある場合（ページは `file1` を探さないが、後のページは探します）。
- どの変数もマップしないハイフン付きの EXTERNAL の名前。
- 1 要素の名前に対するパスのリスト中の空のパス。COBDATA があるときのパスのリスト。
- `dd_` がマップした相対パスがカレントディレクトリになく COBDATA の別のディレクトリにある場合（72 ページは COBDATA がそれにも働くかを述べません）。`:` で始まらない COBDATA（"the search will not work"）。
- ここでは行わない `%NLS%`、値の先頭の `&`（索引とデータを別にする）、パイプ（`<`、`>`、`|`）。
- 外部ファイルマッパー（`environment_mapper`、HRRTRHRTCF06）。3.2 のどのページも述べません。
- 実行時構成ファイルの `setenv` が環境と異なる値を与えた変数：その値は "override values already set in the environment"（第 2 巻 19 ページ）ですが、マッピングは cobconfig の変数より先に `dd_` の環境変数を見ます。

水準 10（`MF:LEVEL-10`）だけのときは COBOL 3.2 か Object COBOL 4.1 です。両方の手順が同じファイルを与えるとき（変数がない `$` でどちらも状態 35 になるときを含む）だけ名前を開き、そうでなければ製品（`MF:COBOL-3.2` か `MF:OC-4.1`）を求めて拒否します。

Java にはまだ 3.2 の手順がありません。`MF:COBOL-3.2` や水準 10 だけのファイルは、プログラムを翻訳するときに拒否します。

テスト：`cobaltite-runtime` の `mapping_of_cobol_3_2_bb243390044_15145_51` と `mapping_by_version`、`cobaltite-interp` の `micro_focus_3_2_files` のプログラム、`cobaltite-java` の `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51`、`path_lists_bkfhfhnames009`、`external_names_of_object_cobol_4_1`、`cobaltite-cli` の `files_as_the_guide_tells` のプログラム。

水準 11（`MF:LEVEL-11`）だけのときは、Windows では Net Express 3.0、3.1、UNIX では Server Express 2.0、2.2 で、規則のプラットフォームが決めます。

マニュアルがバージョンを区別できないときは、そのバージョンのとりうるすべての手順が同じファイルを与える場合だけ名前を開きます。そうでなければプログラムは止まり、各手順が与えるファイルを示します。

- 水準 12：Net Express 4.0 は最初の要素だけを、Server Express 4.0 SP2 はすべての要素をマップします。
- Server Express 4.0 SP1（`MF:SX-4.0-SP1`）：英語の File Handling はどのミラーにもなく、Wayback Machine にもありません。日本語の fhname は 2.2 のものとバイト単位で同じで、Server Express 5.0 と 5.1 の日本語ページは英語ページがすべての要素と書くところをまだ最初の要素と書いています。そのため 2.2 より後の日本語ページは手順を示しません。
- 水準 1 から 9：`dd_` によるマッピングはあります（DG/UX の COBOL 4.0.5）が、その手順のページは見つかっていないので、上のすべての手順が対象です。

`ASSIGN TO DYNAMIC data-item` は、ファイルを開くときにデータ項目からファイル名を取り（HRLHLHPDF209。BKFHFHNAMES005 とその例 HHFLCHNAME02）、ほかのデータ項目の内容と同じくマップします。つまり `dd_` と `DD_` を使い、名前だけの変数は使いません。定数は指定できません（HRLHLHPDF209）。プログラムがデータ項目を宣言していないとき、Micro Focus のコンパイラは PIC X(255) のデータ項目を自動的に作り（BKFHFHNAMES005）、Cobaltite も同じようにします。作業場所節に、VALUE のないレベル 77 のデータ項目を作り、プログラムはそこへ MOVE できます。`DYNAMIC` がないときも、`PRINTER` の後でも、`ASSIGN"EXTERNAL"` を指定しない限り同じです（HRLHLHPDF209、HRCDRHCDIR1D）。

- `SELECT F ASSIGN TO OUTNAME` は、宣言の有無にかかわらず、プログラムが `OUTNAME` に入れた名前のファイルを開きます。`OUTNAME` という名前のファイルではありません。
- プログラムは `OPEN` の前に項目へ値を入れる必要があります（BKFHFHNAMES005）。値がないと名前は空白だけになり、そのときの動作を述べたページはないため、`COBDATA` を設定していてもいなくても、実行は `OPEN` でそのメッセージを出して終わります。
- 項目の大きさは、`DYNAMIC` があるときも含めて次のとおりです。
  - Net Express 3.0 と Server Express 1.0 からは PIC X(255) です（Net Express 3.0 から 5.1 と Server Express 1.0 から 5.1 の fhname、BKFHFHNAMES005）。
  - レベル 10 の COBOL 3.2（System Reference Vol 1、B2433-90044 の Dynamic File Assignment）と Object COBOL 4.1（fhname の 2.2.2）では PIC X(65) です。
  - レベル 1 から 9 については大きさを述べたページがなく、点 `UFI032` として、既定では何も実行しないうちに拒否します。`unguaranteed` は PIC X(65) とします。
- `SELECT` 自身のファイル名（`SELECT F ASSIGN TO F`）はファイルの名前そのもので、`select filename-1 assign to printer filename-1` と同じです（HRCDRHCDIR1E）。ほかのファイルの名前は拒否します。

`ASSIGN` にしか現れない語には値を入れられず、ページの間で記述が食い違います。たとえば、プログラムが `OUTNAME` を宣言せず、文にも報告書の `SOURCE` にも書いていないときの `SELECT F ASSIGN TO OUTNAME` です。

- 2.3 Update 1、2.3 Update 2、6.0：ファイルの名前は、書かれたとおりの語です。これらの版の HRCDRHCDIR1D は、既定の `ASSIGN"DYNAMIC"` で句に外部ファイル参照が入るとしています。ほかの版とは違うため、`check` と `lint` は警告 `PRT004` で知らせます。
- ほかのすべての版：点 `UFI027` で、既定では何も実行しないうちに拒否します。HRCDRHCDIR1D ではデータ名であり、プログラムが値を入れられない項目で `OPEN` が何をするかを述べたページはありません。`unguaranteed` はその語の名前のファイルを開きます。
- Micro Focus 9.0 のみ：メッセージは、コンパイラがその語のために `PIC X(255)` の項目を作り、プログラムが `OPEN` の前に値を入れる必要があること（eci1743705375553、HRLHLHPDF209）と、リテラル、宣言した項目、`EXTERNAL` の三つの方法を示します。ほかの版は上のメッセージのままです。
- どの版でも語の名前のファイルを開くには、リテラルで `ASSIGN TO "OUTNAME"` と書くか、項目を宣言して名前を転記します。[ASSIGN](../../using/input/README.md#assign) を参照してください。
- 語の前の `EXTERNAL` と `ASSIGN"EXTERNAL"` は、別のファイルを指すことがあります。Net Express 3.0 と Server Express 1.0 からは最後のハイフンの後を大文字にしたものが名前になるため、`EXTERNAL OUT-FILE` は `FILE` です（HRLHLHPDF209、HRCDRHCDIR1D）。レベル 10 では、変数がマップしない、ハイフンのある語を `OPEN` で拒否します（B2433-90044 の 51 ページ、fhname の 2.3.2）。
- この `SELECT` か別の `SELECT` で語の前に `DYNAMIC` があれば、どの版でもデータ項目です。
- `SORT` の作業ファイルは名前で開かれないため、その語は拒否しません。
- 版ごとのページは [evidence](../../evidence/README.md#mf-assign-undeclared-word) にあります。

HRLHLHPDF209（Server Express 4.0 SP2 の lhpdf209、Object COBOL 4.1 の lrpdf2 も）の一文 "If the DYNAMIC option is used, the word specified for the external file-name is interpreted as external-file-reference" は、同じページ（"the value of literal-1 or data-name-1 ... is the specified file's name"）と BKFHFHNAMES005 に反します。後の二つに従います。

COBDATA はいくつかの場所を示し、区切り文字は Windows では `;`、UNIX では `:` です。上のマップの後で名前に `\` も `/` もないファイルは、これらの場所で探します（Visual COBOL 11.0 の「環境変数」HRENRHENVV01、4.0 から同じ）。

- そのページが述べていない点は Server Express 4.0 SP2 の COBDATA（cyaenv、付録 A）によります。空の場所はカレント ディレクトリで、ファイルを読める最初の場所を使い、どこにもないファイルは最初の場所に作ります。
- COBDATA が設定されているとき、`-` で始まる名前は拒否します。そのページは `dd_` も COBDATA もそれをマップしないとし、11.0 のページは述べていないためです。プラットフォームがわからないときは、場所の区切り文字がそれによるので、どの名前も拒否します。
- Windows では、Enterprise Developer 2.1 から 2.2 Update 2 は COBDATA を "システムで使用するために予約されています" とします（2.1、2.2、2.2 Update 1、2.2 Update 2 の HRENRHENVV01）。そのため、これらのバージョンで COBDATA が設定されているとファイルは拒否します。製品のないレベル 16 から 18 も同じです（18 は 2.2 Update 2 か 2.3）。2.3 からはデータ ファイルの場所を示し（2.3 から 2.3 Update 2 の HRENRHENVV01）、UNIX ではこれらのバージョンすべてでそうです（BKCYCYAENV）。テスト：`cobaltite-interp` の `cobdata_on_windows_hrenrhenvv01` と `cobaltite-java` の `path_lists_refused_bkfhfhnames009`。

`DIALECT"ACU"` でコンパイルすると、サブパスを含む名前も、含まない名前と同じく COBDATA の各場所で探します。「RM/COBOL または ACUCOBOL-GT レガシー コードを最新化するユーザーはファイルの割り当てでサブパスを使用できますが、各ファイル処理システムの関連する DIALECT 値または IDXFORMAT 値を使用してコンパイルする必要があります」（Enterprise Developer と Visual COBOL 3.0 から 11.0 の HRENRHENVV01）。

- そのため `COBDATA=/a:/b` のとき、`d/in.txt` は `/a/d/in.txt` と `/b/d/in.txt` のうち最初に読めるものです。
- ここでそうするのは `DIALECT"ACU"` だけです。`DIALECT"RM"` のあるプログラムは実行の前に、`"0"`、`"8"`、`"21"` 以外の `IDXFORMAT` は索引ファイルを開くところで拒否し（[ファイル ハンドラー構成](#micro-focus-のファイル-ハンドラー構成)参照）、`ACU` 指令だけでは DIALECT ではありません。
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

調べて何も述べていなかったもの：Server Express 1.0 から 5.1、Net Express 3.0 から 5.1 WrapPack 1、Server Express 5.1 WrapPack 2 の fhname、Object COBOL 4.1（fhname 2.3、2.3.5、pradva 2.4、prwrit 1.12）、Enterprise Developer 3.0 から 11.0（BKFHFHNAMEU002、BKFHFHNAMES016 から BKFHFHNAMES019、HRLHLHPDF209、HRLHLHCLANU005、HRRTRHRTCF06）、Enterprise Developer 11.0 の英語 File Handling ページ、Server Express 4.0 SP2 の cyaenv と cyconf、Personal COBOL 1.1（1996）のサンプルと `oocobol.err`：

- `dd_` に渡す `ASSIGN TO EXTERNAL` の語の大文字小文字：HRLHLHCLANU005 は COBOL の語では小文字を大文字と等しいものとし、定数のない外部名は大文字に畳むとしていますが、external-file-reference は挙げていません。`dd_` が受け取る大文字小文字を述べるページはありません。Cobaltite はこの語を大文字として扱います。
- マッパーと環境変数とで値が異なる場合、および大文字小文字の違いでだけ一致する名前：fhname の Mapper File Location と BKFHFHNAMES017 は、ファイルがなければ環境変数だけを見ると述べ、BKFHFHNAMEU002 はマッパーの項目を拡張環境変数と呼びますが、両方にその名前があるときどちらが優先するかは述べていません。
- 物理名の後ろのオプション：BKFHFHNAMES016 と Net Express 5.1 の fhname の Mapper File Structure は、ファイル ハンドラー オプションの置き場所として `myfile "my file name(printer)"` を示しますが、これらのバージョンのどのページも、どんなオプションがあり何をするかを述べていません。

## Micro Focus のデバイス名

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

## Micro Focus のパイプ

UNIX では、名前が `>`、`<`、`|` で始まるファイルはファイルではなく、その文字の後のコマンドで、OPEN が起動します（Visual COBOL 2.3 Update 2 の「パイプの設定」BKFHFHNAMES012。Net Express 3.0 と Server Express 1.0 以降の fhname の "Setting Up Pipes"）。

| 名前 | OPEN | プログラムがすること |
| --- | --- | --- |
| `>command` | `OUTPUT`。`EXTEND` も同じ（Object COBOL 4.1 の fhname の 2.3.6.1） | `WRITE`：レコードはコマンドの標準入力に送られます（BKFHFHNAMES013） |
| `<command` | `INPUT` | `READ`：レコードはコマンドの標準出力から、その終わりまで得られます（BKFHFHNAMES014） |
| `\|command` | `I-O` | 両方（BKFHFHNAMES015） |

名前の出どころ：

- リテラル：名前の全体がコマンドで、その要素はマップされません。
- 項目：同じです。ただし空白のある名前は、ほかの空白のある名前と同じく、項目の中で引用符で囲む必要があります。`'">lp -d x"'` のように書きます（HRRTRHRTCF11）。引用符がなければ `OPEN` を拒否し、何も起動しません。
- ファイル名マッピングの環境変数の値：`dd_fname="<cmd"`（HHFLCHNAME07）。`ASSIGN TO EXTERNAL`（HHFLCHNAME08）でも、プリンターの `dd_LPT1=">lp"`（BKCGCGRMCIS002F004）と `dd_LPT2` でも使えます。

動作：

- コマンドは `/bin/sh -c` で実行します。COBOL 3.2 が、パイプは "set up using the UNIX popen() library routine" だと述べているためです（B2433-90044 の p. 51）。コマンドには、プログラムが設定した変数を含む実行単位の環境と、残りの標準ストリームが渡ります。プログラムが先に表示した内容は、コマンドの出力より前に出ます。
- `WRITE` は各レコードをすぐにコマンドに渡します。`CLOSE` はコマンドの入力を終わらせ、その終了を待ちます。実行の終わり（`STOP RUN`、最初のプログラムの `GOBACK`）と `CANCEL` も、開いたままのパイプを暗黙の `CLOSE` で同じように閉じます（HRLHLHPDFC06、HRLHLHPDF805）。`USE` 手続きは実行しません。
- 終了したコマンドへの `WRITE` の状態は 9/042 です（HRERRHRERR18、"Attempt to write on broken pipe"）。`FILE STATUS` の 2 バイト目は数値 42 です。その後の `OPEN` は、ページが勧めるとおりコマンドをもう一度起動します。前に `CLOSE` があってもなくてもかまいません。
- コマンドが標準出力と標準エラーに書いたものは、実行単位の標準出力と標準エラーに出ます。`run --json` と `test --json` はそれを取っておき、文書の `CLOSE` の位置に入れます。
- 実行の終わりには、エラーの後でも、パイプを閉じてコマンドを待ちます。そのため、終わらないコマンドがあると実行も終わりません。
- コマンドが書き終わる前に入力パイプを閉じても、コマンドの失敗にはなりません。
- `SORT` は `USING` と `GIVING` でパイプを読み書きします。

どのページにも書かれていないことは、起きた箇所で拒否します。それぞれが登録簿の点で、調査の記録は[証拠](../../evidence/README.md#mf-pipes-t0640)にあります。

- `UFI019`：表と異なるモードでの `OPEN`。どのレベルも拒否します。
- `UFI020`：コマンドが 0 以外の終了コードで終わったときの `CLOSE`。コマンドはすでに実行され、すべてのレコードを受け取っています。そのためジョブは印刷済みかもしれず、プログラムをもう一度実行すると、もう一度印刷されます。`UFI020=unguaranteed` は状態 00 で先へ進みます。開いたままのパイプは、実行の終わりと `CANCEL` でも同じように拒否し、終了コードはプログラムのものではなく 3 です。エラーの後は、実行はそのエラーで終わり、拒否のメッセージはその前の行に出ます。
- `UFI021`：双方向パイプへの `X"1A"` だけの行。ページは最後のレコードの後にこれを書いていますが、Windows のコマンドについてです（BKFHFHNAMES015、HHFLCHNAME09）。`unguaranteed` はこれを入力の終わりとみなすので、`| sort` は結果を返します。
- `UFI022`：双方向パイプでの `REWRITE`。どのレベルも拒否します。

次のものも拒否します。

- 相対ファイル、索引ファイル、可変長のレコード：パイプは LINE SEQUENTIAL か RECORD SEQUENTIAL です（BKFHFHNAMES012）。
- 要素が複数ある名前や `$` のある名前で、変数がプロセスを起動するもの（Object COBOL 4.1 の fhname の 2.3.6.1）。
- Windows（そのコマンドはここでは実行しません）と、プラットフォームのない規則。
- COBOL 3.2、Object COBOL 4.1、レベル 10：これらのページは変数によるパイプだけを認め、複数のレコードや `RECORDING MODE` のあるファイルを除いていますが、ここではそれを調べていません。レベル 10 より前は、ファイル処理がここにありません。

双方向パイプについて：

- プログラムは、読む前にいくつでもレコードを書けます。その間にコマンドが書いたものは取っておかれます。
- `READ` は、コマンドが何かを書くか終わるまで待ちます。`sort` のように自分も入力の終わりを待つコマンドは、いつまでも答えません。遅いコマンドも同じに見えます。
- ページでは `X"1A"` だけの行が入力を終わらせます（BKFHFHNAMES015。UNIX では `UFI021`）。古い例、Server Express 1.0 と 2.0 の fhname にある 1 回の `WRITE` と 1 回の `READ` の `| sort` にはマーカーがなく、そこで何が入力を終わらせるかを書いたページはありません。このプログラムはここでは待ち続けます。
- 出力がないまま 30 秒たつと、標準エラーに警告を 1 回出し、そのこととマーカーを知らせます。
- `COBALTITE_PIPE_WAIT=<秒数>` は無人の実行のためのもので、このような `READ` をエラーで終わらせます。設定しなければ `READ` に最長時間はありません。
- `COBALTITE_PIPE_WARNING=<秒数>` はテストのためのもので、この警告を出すまでの時間です。設定しなければ 30 です。
- どちらかが 1 以上の秒数でなければ、双方向パイプの `OPEN` を拒否します。

Java とコンパイルしたプログラムも同じ動作をします。テスト：`crates/cobaltite-interp/tests/mf_pipes.rs`、`crates/cobaltite-java/tests/micro_focus.rs` の `pipes_*`、`apps/cobaltite-cli` の `tests/compile/pipes-mf.cbl`、`run_keeps_the_order_of_a_pipe_*`、`run_waits_for_a_two_way_pipe_*`、`run_keeps_what_a_command_writes_*`。

## 1 つのパスで開いた 2 つの Micro Focus ファイル

1 つの実行単位の 2 つのファイルが同じパスを同時に開けるのは、どちらも `INPUT` で開くときだけです。ほかのファイルが開いているパスに対するそれ以外の `OPEN` は、状態が 9/065 になり、ディスク上のファイルには何も起こりません。Net Express 3.0 と Server Express 1.0 から、2.3 Update 2 も含めてこうなります。`run`、コンパイルしたプログラム、Java で同じです。

| 新しい OPEN \\ もう一方の開き方 | INPUT | OUTPUT | I-O | EXTEND |
| --- | --- | --- | --- | --- |
| INPUT | 00 | 9/065 | 9/065 | 9/065 |
| OUTPUT | 9/065 | 9/065 | 9/065 | 9/065 |
| I-O | 9/065 | 9/065 | 9/065 | 9/065 |
| EXTEND | 9/065 | 9/065 | 9/065 | 9/065 |

- 規則は共有モード（HRLHLHCPRO01U019、BKFHFHSHAFS002）と `OPEN` の表（HRLHLHPDFA07）によります。同じプログラムのファイル、実行単位のほかのプログラムのファイル、`SORT` と `MERGE` の `USING` と `GIVING` に適用されます。
- これはファイルの利用者の間の規則なので（BKFHFHSHAFS002）、OpenTP1 のサービスプログラムがある実行のプロセスの間にも当てはまります（[input.md](../../using/input/README.md#opentp1)）。`AUTOLOCK`、`FILESHARE`、`MS`、`LOCK MODE`、`SHARING` では、二つのプロセスは一つの実行単位の二つのファイルと同じように、レコードごとのロックを使ってファイルを同時に開けます。
- 状態の 2 バイト目は数値の 65、X"41" です（BKFHFHSHAFS012）。`FILE STATUS` も宣言部分もなければ、実行は `failed with the status 9/065` で終わります。
- 同じパスとは、ディスク上の同じファイルのことです。シンボリック リンク、ハード リンク、パスの別の書き方、名前のない 2 つのプリンターがともに `LPT1` になる場合も含みます。`/dev/null` のようなデバイスはレコードを保存しないので含みません。
- もう一方のファイルを `CLOSE` した後、またはそのプログラムを `CANCEL` した後は、`OPEN` が成功します。`EXTERNAL` ファイルはすべてのプログラムで 1 つのファイルなので、2 度目の `OPEN` の状態は 41 です。存在しない `OPTIONAL` ファイルは、`INPUT` ではどのファイルも開いていません。`I-O` と `EXTEND` はファイルを作り、その後はほかのファイルと同じく開いています。
- `AUTOLOCK` または `FILESHARE`（HRCDRHCDIR1F、HRCDRHCDIR36）では、`INPUT`、`I-O`、`EXTEND` で開いたファイルがパスを共有します。順ファイルも同じです。[レコードのロック](#micro-focus-のレコードのロック)を参照してください。`OUTPUT` と、相対ファイルまたは索引ファイルの `EXTEND` は排他のままで、状態は 9/065 です。
- 指令 `MS` では、相対ファイルと索引ファイルは `LOCKING IS AUTOMATIC` か `MANUAL` で、やはりレコードをロックします（HRLHLHDMSO01U913）。扱いは同じです。この句のない順ファイルでは、上の表のとおりです。
- 2 つのファイルのどちらかで、`SELECT` に `LOCKING IS EXCLUSIVE`（HRLHLHDMSO01U913）、または `OPEN` に `LOCKING IS EXCLUSIVE` か `NO LOCKING`（HRLHLHDMSO01U914）を書くと、ほかの誰もそのパスを開けません。2 つとも `INPUT` でも、2 つ目の `OPEN` は 9/065 になります（HRLHLHPDF61F）。行順ファイルでは何も変わりません。`INPUT` にそのようなロックはなく（HRLHLHPDF61FU904）、上の表のとおりです。`OPEN` の `LOCKING` は `SELECT` のものより優先します。影響するプログラムは[使い方の説明](../../using/directive-results.md#ms-での-locking-is-exclusive)にあります。
- `LOCK MODE`、`SHARING`、`OPEN` の `WITH LOCK` は上の表を変えます。[下](#micro-focus-の-lock-mode-と-sharing)を参照。
- 同じ `EXTERNAL` ファイルを持つプログラムの間で、`AUTOLOCK`、`FILESHARE`、`MS`、`LOCKING`、`LOCK MODE`、`SHARING` が違っていてもかまいません。どのプログラムのものが有効かを書いたページはないので（HRCDRHCDIR1F、HRLHLHDMSO01U913）、ほかのファイルがパスを開いていて結果がそれで決まる `OPEN` を拒否します。呼び出されたあるプログラムによれば 9/065、別のプログラムによれば両方が開ける場合です。そのうち 1 つのプログラムだけがファイルを独占するときは、`CALL` を拒否します（[下](#micro-focus-の-lock-mode-と-sharing)を参照）。それ以外では、ファイルを開きます。
- 実行時チューナー `intra_process_record_locking`（HRRTRHRTCF0S）と `strict_file_locking`（GUID-0DC41FD2）の既定は TRUE で、それがここに述べた動作です。FALSE は拒否します。
- 1 つの索引ファイルを同時に開いているファイルは、メモリ上のレコードを共有し、位置はそれぞれが持ちます（HRLHLHCPRO01U019）。`INPUT` で開き、キーやレコード長の記述が異なるファイルは、それぞれ別にレコードを持ちます。その間にほかのものがディスク上のファイルを変更した場合、すべてが `INPUT` なら次の `OPEN` はファイルを読み直し、そうでなければ拒否されます。
- COBOL 3.2、Object COBOL 4.1、レベル 10 以前では、このような `OPEN` は検査されず、レコードがどうなるかを述べたページはありません。これは点 `UFI024` で、既定では `OPEN` で拒否します。`unguaranteed` では両方を開き、それぞれが独立して読み書きします。両方が `INPUT` のファイルはここでも許されます。
- 2 つの相対ファイル、または Micro Focus、IBM、ISO 1985 の 2 つの索引ファイルが同じパスを `I-O` で開いていると、一方が読んだレコードをもう一方が削除できます。その後の順アクセスの `REWRITE` または `DELETE` の状態を述べたページはありません。これは点 `UFI028` で、既定ではその文で拒否します。`unguaranteed` では 23 になり、何も変更しません。GnuCOBOL 以外のすべての方言に当てはまります。GnuCOBOL では点 `UFI030` で、既定では拒否し、`measured` では `cobc` 3.2 と同じく 00 になり、何も変更しません（[evidence](../../evidence/README.md#change-of-a-deleted-record)）。

調査の記録は [evidence](../../evidence/README.md#mf-one-path-t0641) にあります。

### Micro Focus の LOCK MODE と SHARING

`LOCK MODE`、`SHARING`、`OPEN` の `WITH LOCK`、`READ` のロックの句、`COMMIT`、`ROLLBACK` を実行します。1 度だけ開いているファイルでは、ほかの誰もファイルを開けないので、何もロックする必要がありません。1 つの実行単位の 2 つのファイルを同時に開いているとき、そのレコードをロックします。[下](#micro-focus-のレコードのロック)を参照してください。同時に進む実行については[下](#1-つの-micro-focus-相対ファイルまたは索引ファイルを使う-2-つの実行)を参照してください。そのほかの場合は、2 つ目の `OPEN` もファイルを開けて、レコードごとのロックが必要になるとき、その場所で拒否します。

ファイルの共有のしかたは、次のうち最初にあるもので決まります（HRLHLHCPRO01U019、BKFHFHSHAFS002）：

| 句 | ほかに誰がファイルを開けるか |
| --- | --- |
| `OPEN` の `SHARING`（HRLHLHPDFA07）、次に `SELECT` の `SHARING` | `NO OTHER`：なし。`READ ONLY`：`INPUT`。`ALL OTHER`：すべて |
| `OPEN` の `WITH LOCK` | なし。`LOCK MODE IS EXCLUSIVE` と同じ |
| `LOCK MODE IS EXCLUSIVE`（HRLHLHPDF209） | なし |
| `LOCK MODE IS MANUAL` か `AUTOMATIC` | すべて |
| `MS` の `LOCKING IS EXCLUSIVE` か `NO LOCKING`。行順ファイルを除く（HRLHLHPDF61F） | なし |
| `MS` の `LOCKING IS MANUAL` か `AUTOMATIC`、`AUTOLOCK`、`FILESHARE` | 上に述べたとおり |
| `RM`（HRCDRHCDIR5R）。行順ファイルを除く | すべて。`LOCK MODE IS AUTOMATIC` と同じ |
| どれもない | 上の表 |

- 両方のファイルが相手を許す必要があります。「なし」は両方が `INPUT` の場合にも当てはまり、2 つ目の `OPEN` の状態は 9/065 です。自分の実行単位のファイルを検査しない COBOL 3.2、Object COBOL 4.1、レベル 10 以前では、両方が開きます。
- `OUTPUT` と、相対ファイルおよび索引ファイルの `EXTEND` は常に排他です（HRLHLHPDFA07）。ところが `SHARING WITH ALL OTHER` か `READ ONLY` があると、同じページの表はそのようなファイルをほかが開くことを許します。これは点 `UFI025` で、既定では拒否し、`unguaranteed` では 9/065 になります。2 つの実行の間でも同じです。
- 行順ファイルでは `LOCK MODE` は注記です（HRLHLHPDF209）。指令とモードで決まります。そのため、`LOCK MODE IS AUTOMATIC` を書いてもほかはファイルを開けず、`LOCK MODE IS EXCLUSIVE` と `AUTOLOCK` では開けます。
- あるプログラムが `EXTERNAL` ファイルを独占し（`LOCK MODE IS EXCLUSIVE`、`LOCKING IS EXCLUSIVE`、`SHARING WITH NO OTHER`）、別のプログラムがそうでない場合は、`CALL` で拒否します。どちらが有効かを書いたページがないからです（HRLHLHPDF409）。
- 実行の前に拒否するもの：行順ファイルの `OPEN` の `SHARING`、`LOCK MODE` のないファイルでの `INPUT` 以外の `SHARING WITH ALL OTHER`（HRLHLHPDFA07）、`RETRY`、`MS` の `LOCKING` と `LOCK MODE` の併用。

`READ` の句（Visual COBOL 2.3 Update 2 の HRLHLHPDFB03）。表にないものは実行の前に拒否します：

| 句 | 使えるファイル | それ以外 |
| --- | --- | --- |
| `WITH LOCK` | `LOCK MODE IS MANUAL`。`MULTIPLE` があってもよい（HRLHLHPDF611） | `EXCLUSIVE` では `COBCH0351`（HRERRHSERR9W） |
| `WITH KEPT LOCK` | `LOCK ON MULTIPLE RECORDS` か `ROLLBACK` のある `MANUAL` | ロックが 1 つなら `COBCH0352`（HRERRHSERR9X） |
| `WITH NO LOCK` | `MANUAL`、`AUTOMATIC`、句がなければ `AUTOLOCK` か `RM` | `COBCH0350`（HRERRHSERR9V） |
| `WITH IGNORE LOCK` | 索引ファイルと、順に読む相対ファイル | |
| `WITH WAIT` | 行順ファイル以外のすべて | |

- 行順ファイルでは、これらの句はどれも使えません。
- `MS` で `LOCK MODE` がない場合、`WAIT` は注記で（HRLHLHDMSO01U915）、`LOCK` は `MS` が共有する相対ファイルと索引ファイルに使えます。
- `COMMIT` と `ROLLBACK` が解除するのはレコードのロックで、ファイルのロックではないので（HRLHLHPDF808、HRLHLHPDFB06）、1 度だけ開いているファイルでは何も変えません。Fileshare サーバーがないので、`WITH ROLLBACK` があっても、`ROLLBACK` は書いた内容を元に戻しません。

調査の記録は [evidence](../../evidence/README.md#mf-record-locks) にあります。

### Micro Focus のレコードのロック

1 つの実行単位の 2 つの相対ファイル、索引ファイル、またはレコード順ファイルを 1 つのパスで同時に開いているとき、互いにレコードをロックします。`run`、Java、コンパイルしたプログラムのどれでも同じです。もう一方のファイルがロックしたレコードに対する `READ`、`REWRITE`、`DELETE` の状態は 9/068 です（BKFHFHSHAFS010、BKFHFHSHAFS012）。2 つの実行の間でも、レコード順ファイル、相対ファイル、索引ファイルにレコードのロックがあります（[2 つの実行](#1-つの-micro-focus-相対ファイルまたは索引ファイルを使う-2-つの実行)）。`run` では、同じ版から、OpenTP1 のプロセスの間にもレコードのロックがあります。各プロセスは独立した実行単位です（PCBL0114、(9)）。`COMMIT`、`ROLLBACK`、`UNLOCK` は別のプロセスのロックに影響しないので（HRLHLHPDF808、HRLHLHPDFB06、HRLHLHPDFC0A）、`UFI036` は一つのプロセスの中でだけ問われます。別のプロセスを待つことになる `READ` は拒否します。`USING` のある `SORT` と `MERGE` にはレコードのロックがなく、それが必要な 2 つ目の `OPEN` を拒否します。

`I-O` で開いたファイルで、レコードをロックするのは次の文です。`INPUT` で開いたファイルは何もロックしません：

| 句または指令 | ロックするもの |
| --- | --- |
| `LOCK MODE IS AUTOMATIC`（HRLHLHPDF209） | `WITH NO LOCK` のあるもの以外のすべての `READ`（HRLHLHPDFB03） |
| 句のないファイルでの `AUTOLOCK`、`FILESHARE`、`RM`（HRCDRHCDIR1F、HRCDRHCDIR36、HRCDRHCDIR5R） | 同じ |
| `LOCK MODE IS MANUAL` | `READ WITH LOCK`、`WITH KEPT LOCK`、`WITH WAIT` |
| `MS` の `LOCKING`（HRLHLHDMSO01U913） | `AUTOMATIC`（既定）：すべての `READ`。`MANUAL`：`READ LOCK`、複数のレコード |
| `WRITELOCK` または `FILESHARE`（HRCDRHCDIR7C、HRCDRHCDIR36） | 複数のレコードをロックするファイルでは、`WRITE` と `REWRITE` も |

ロックを解除するもの（BKFHFHSHAFS008、BKFHFHSHAFS011、HRLHLHPDF611）：

- 1 つのレコードをロックするファイル：そのファイルに対する次の文。ただし `START` を除く。
- `LOCK ON MULTIPLE RECORDS` か `ROLLBACK` のあるファイルと、`MS` の `LOCKING IS MANUAL`：次の項目のものだけ。
- どちらでも：`UNLOCK`（HRLHLHPDFC0A）、`CLOSE`、そのレコードの `DELETE`（HRLHLHPDF80B）、すべてのファイルに対する `COMMIT` と `ROLLBACK`（HRLHLHPDF808、HRLHLHPDFB06）。

ロックされたレコードに対して、もう一方のファイルは次のようになります：

- `READ` は、自分がレコードをロックするかどうかにかかわらず 9/068 になります。それでもレコードはレコード領域に入り、次の `READ NEXT` は再び同じレコードに来ます。これはエラーで、`AT END` でも `INVALID KEY` でもありません。`INTO` は何も転記しません。`RELATIVE KEY` がその番号になるかを述べたページはありません。下の `UFI037` です。
- `REWRITE` と `DELETE` は 9/068 になり、何も変更しません（HRLHLHPDFB07、HRLHLHPDF80B）。`START` はロックを見ません（HRLHLHPDFC05）。
- `READ WITH IGNORE LOCK` はレコードを読みます。`NODETECTLOCK` のプログラムでは、何もロックしない `READ` も同じです（HRCDRHCDIR2N）。
- 待つことになる `READ` は拒否します。ロックを持つファイルが同じ実行の中にあり、解除できないからです。`WITH WAIT`（HRLHLHPDFB03）と、`RETRYLOCK`（`RM` も設定します）でのすべての `READ` です（HRCDRHCDIR5P）。次のファイルには `RETRYLOCK` の効果がなく、`READ` は指令がないときと同じく 9/068 になります。`ON INPUT` のようにモードに対する `USE` は、ファイルを指定したことにはなりません：
  - 2.3 Update 1 以降：`RM` のプログラムで、`FILE STATUS` と、そのファイルを指定した `USE` があるファイル。3 つすべてが必要です。レベル 18 までは `RM` での `FILE STATUS` を拒否するので、3 つがそろうのは 3.0（レベル 19）以降のプログラムだけです。
  - Server Express と、2.3 まで：`FILE STATUS` のないファイル、またはそのファイルを指定した `USE` があるファイル。
- どの `READ` も、ソースでその前にある最後の `RETRYLOCK` か `NORETRYLOCK` に従います（HRCDRHCDIR5P、HHBUCHCOMP08）。二つのプログラムがそのファイルを持つとき、どちらの `FILE STATUS` と `USE` が数えられるかを述べたページはなく、次はこのプロジェクトの決まりです（[根拠](../../../evidence/README.md)）：
  - `GLOBAL`：`USE` は、ファイルを記述したプログラムにあるものを数えます。`GLOBAL` の有無は問いません。内側のプログラムにあるものは数えません。
  - `EXTERNAL`：`READ` のあるプログラムの `FILE STATUS`、`USE`、指令を数えます。
- `MS` では `WAIT` は注釈です（HRLHLHDMSO01U915）。
- 状態の 2 バイト目は値 68、つまり X"44" です。`FILE STATUS` も宣言部分もなければ、実行は `failed with the status 9/068` で終わります。

順ファイル（HRLHLHPDF611、HRLHLHPDFB03、BKFHFHSHAFS003）：

- `I-O` で開いたレコード順ファイルは、上の表のとおりにロックします。9/068 の後、次の `READ` は同じレコードに来ます。
- 2 つのファイルが 1 つのファイルに同時に追加でき、その間にほかのファイルが読むこともできます。ロックは不要です。各レコードはすぐに、途切れずに、`WRITE` 文の順に書かれます。終わりに達した読み手は、ファイルを閉じるまで新しいレコードを読めません。次の `READ` の状態は 46 です。
- 行順ファイルのレコードはロックされません。`AUTOLOCK` では 2 つのファイルが同時に `I-O` で開け、それぞれ自由に書けます。
- `INPUT` のファイルは、もう一方が置き換えた内容も追加した内容も読みます。

制限：

- **版**。1 つの実行単位のファイルが互いのロックを見るのは `RUNITLOCKDETECT` の既定によります。Server Express 5.0 以降、すべての Visual COBOL、レベル 13 以降では ON です（HRFLRHEXFH1W）。それより前は OFF か、述べたページがなく（Net Express 4.0 から 5.1）、2 つ目の `OPEN` を拒否します。
- **どのページにもないこと**は既定で拒否します。拒否するのは、文がそれに左右されるときだけです。`unguaranteed` では、レコードがロックされていないものとして続け、`UFI037` では項目を元のままにします：
  - `UFI033`（2 つ目の `OPEN` で）：`I-O` で開き、`SHARING` だけによってほかが開けるファイルで、`LOCK MODE IS MANUAL` も `AUTOMATIC` もないとき、何をロックするか。
  - `UFI034`：`LOCK MODE IS AUTOMATIC` のファイルで、`READ WITH IGNORE LOCK` がレコードをロックするか。
  - `UFI035`：1 つのレコードをロックするファイルが、別の文の失敗の後もロックを持っているか。
  - `UFI036`：`UNLOCK` が、実行単位の別の `SELECT` が同じパスでロックしたレコードも解除するか。
  - `UFI037`：`READ NEXT` または `PREVIOUS` の後、`RELATIVE KEY` がロックされたレコードの番号になるか。項目がすでにその番号なら問題になりません。
    - プログラムは `READ` の後も続き、項目に何かが入る前に最初にそれを使う文で拒否します。レコードのロックが外れるまで読むだけのループは拒否しません。項目を元のままにする文は、何も入れていません。`ON SIZE ERROR`、`RETURNING` のある `CALL` の `ON EXCEPTION`、その項目に入れる文字のない `UNSTRING` がそうです。
    - 項目を含む集団項目の使用（その `MOVE` など）、項目への `STRING`、キーによる `READ`、`START`、順アクセスでない `WRITE`、`REWRITE`、`DELETE`、項目または同じレコードでその前にある項目を渡す `CALL` も使用です。
    - 使用を追跡できない場合は `READ` で拒否します。項目が `GLOBAL` か `EXTERNAL` のとき、`LOCAL-STORAGE`、`LINKAGE SECTION`、ファイルのレコードにあるとき、そのアドレスを取るとき、`CALL` が項目を `BY REFERENCE` で渡し、実行中のプログラムのどれかが `LINKAGE` の項目のアドレスを取るか `STICKY-LINKAGE"2"` を使うとき、またはそのプログラムが戻る前に再び呼ばれうるとき、またはプログラムに画面の文、`XML`、`JSON`、`EXEC CICS`、`EXEC DLI`、`INVOKE`、`USE FOR DEBUGGING` があるときです。
- **レコードを共有しない場合**。2 つのファイルが互いのロックと変更を見るのは、メモリ上のレコードを共有しているときだけです。共有しない次の場合は、両方が `INPUT` でなければ 2 つ目の `OPEN` を拒否します：
  - 1 つのファイルの 2 つのハード リンクで開く場合。UNIX ではデバイスとファイルの番号で、Windows ではボリュームのシリアル番号とファイル インデックスで見分けます。一部のネットワーク ドライブのように Windows がこれらを返さないときは、両方が読むだけの場合か、2 つのファイルの作成日時が異なる場合を除いて、2 つ目の `OPEN` を拒否します。
  - 最初の `OPEN` の後に、ほかのもの（プログラムが起動したコマンドなど）がディスク上の索引ファイルを変更した場合。
  - 編成が違う場合。一方が相対ファイルで、もう一方が索引ファイルや順ファイルの場合などです。
  - 2 つの順ファイルのレコードの記述が違う場合。一方だけが行順、一方だけが可変長、または固定長のレコードの長さが違う場合です。
- **`EXTERNAL` ファイル**。そのファイルを持つプログラムの間でレコードのロックのしかたが違う場合、どれが有効かを述べたページはありません（HRLHLHPDF409、HRLHLHPDF209）。別のファイルもパスを開いている間は、その `OPEN`、または 2 つ目のプログラムを加える `CALL` を拒否します。
- **レコードの長さ**。相対ファイルか索引ファイルの 2 つ目の `OPEN` でレコードの長さが違うか、索引ファイルのキーが違い、どちらかが書けるとき、状態は 39 です（HRLHLHPDFA07、HRLHLPDF613U907）。これは 1 つ目が開いている間のことです。キーの違う閉じたファイルについては [options.md](options.md) の `KEYCHECK` を参照してください。

プログラムでの設定のしかたは[使い方](../../using/input/README.md#1-つの実行が-2-度開くファイルmicro-focus)にあります。

## Micro Focus の READ PREVIOUS

`ACCESS SEQUENTIAL` または `DYNAMIC` の相対ファイルと索引ファイルでは、どの版でも `READ ... PREVIOUS` を実行します（HRLHLHPDFB03）。`run`、コンパイルしたプログラム、Java の動作は同じです。順ファイルと `ACCESS RANDOM` ではエラーです。`READ` の形式 3 だけにあるためです。

| 直前の文 | 読むもの |
| --- | --- |
| `OPEN` | なし。`AT END` 条件で、状態は 10 |
| `START` | `START` が見つけたレコード。そのレコードがもうなければ、その前のもの |
| 成功した `READ` | 同じキーで、そのレコードの 1 つ前 |
| レコードがロックされていて 9/068 になった `READ` | 同じレコードをもう一度 |
| レコードが見つからなかった `READ` または `START` | なし。状態は 46 |

- **ファイルの先頭**では状態は 10 です。その後に使えるのは `READ NEXT` だけですが、どのレコードを読むかを述べたページはありません。既定では拒否します（`UFI038`）。`unguaranteed` では同じキーで最初のレコードを読みます。`START` とキーによる `READ` は使えます（[ガイド](../../using/input/README.md#ファイルを逆に読むmicro-focus)）。もう一度 `READ PREVIOUS` を実行すると状態は 46 で、その後の順次の `READ` もすべて 46 です。
- **ファイルの終わり**で `READ NEXT` の状態が 10 になった後は、`READ PREVIOUS` も `READ NEXT` も使えず、状態は 46 です（HRLHLPDF613U908）。最後のレコードから逆に読むには、先に `LESS THAN OR EQUAL` の `START` か、キーによる `READ` を使います。
- 副キーの**重複値**は逆の順に読みます。状態 02 は、そのキーで次のレコードが同じ値を持つことを示します（HRLHLPDF613U904）。`READ PREVIOUS` でも次のレコードのことなので、重複値の最初のレコードは 02、最後のレコードは 00 です。
- **`RELATIVE KEY`** にはレコードの番号が入ります。**ロック**とその句は `READ NEXT` と同じです（[レコードのロック](#micro-focus-のレコードのロック)）。

## 1 つの Micro Focus 相対ファイルまたは索引ファイルを使う 2 つの実行

ある実行が相対ファイル、索引ファイル、順ファイルを開いている間、別の実行はそれを開けません。どちらも `INPUT` で開く場合だけは別です。後の `OPEN` の状態は 9/065 になり、ファイルには何も起こりません。このため、別の実行が書いた内容を消してしまうことはありません。ロックできない場合も続け、書き込む実行では警告を出します。`run`、コンパイルしたプログラム、Java で同じで、互いの間でも同じです。

- どの `OPEN` が失敗するかは、[1 つのパスで開いた 2 つの Micro Focus ファイル](#1-つのパスで開いた-2-つの-micro-focus-ファイル)の表で決まります。規則は、どこにあるかを問わず、すべてのファイル結合子に適用されます（HRLHLHCPRO01U019、BKFHFHSHAFS002、HRLHLHPDFA07、BKFHFHSHAFS012）。`USING` のある `SORT` も同じように失敗します。
- どの版でも同じです。COBOL 3.2、Object COBOL 4.1、レベル 10 以前は、自分の実行単位のファイルは検査しませんが、ほかの実行単位のファイルは検査します（[evidence](../../evidence/README.md#mf-two-runs)）。
- `AUTOLOCK`、`FILESHARE`、`MS`、`RM`、`LOCK MODE`、`SHARING` では、レコードごとのロックを使って両方の実行がファイルを開けます（HRCDRHCDIR1F、HRCDRHCDIR36、HRLHLHDMSO01U913、HRCDRHCDIR5R、HRLHLHPDF209）。レコード順ファイル、相対ファイル、索引ファイルのどれでも同じです。一方の実行だけがこれらを使う場合、状態は 9/065 です。`OUTPUT` の場合と、相対ファイルまたは索引ファイルの `EXTEND` の場合も同じですが、`SHARING WITH ALL OTHER` か `READ ONLY` があるときは `UFI025` になります。
- `LOCK MODE IS EXCLUSIVE`、`MS` の `LOCKING IS EXCLUSIVE` と `NO LOCKING`、`SHARING WITH NO OTHER`、`OPEN ... WITH LOCK` では、`INPUT` でも実行がファイルを独占し、もう一方の `OPEN` は 9/065 になります。
- 書き込み側の `I-O` または `EXTEND` ファイルの `SHARING WITH READ ONLY` は読み手にだけ書かせ、読み手とだけ共有する読み手は読むだけです。これらは一緒に開けず、どちらもすべてと共有する書き手とは一緒に開けません。それぞれのグループはデータの横に印（`.cobaltite-writes`、`.cobaltite-reads`、`.cobaltite-for-readers`）を置き、一緒に開けないグループの印を見つけた 2 つ目の `OPEN` は 9/065 になります。すべてと共有する読み手は、すべてと共有するどの書き手とも開けます。表は両方を許すが一般規則は許さない場合（`SHARING` のある `OUTPUT`、または相対ファイルか索引ファイルの `EXTEND`）は `UFI025` です。読み手とだけ共有する 3 つ目の実行が読んでいるときは 9/065 です。
- レコード順ファイル、相対ファイル、索引ファイルは複数の実行が一緒に開けます。レコード順ファイルでは `EXTEND` と `I-O`、相対ファイルと索引ファイルでは `I-O` と、それに並ぶ `INPUT` です。そのため両方の実行に `LOCK MODE IS MANUAL` か `AUTOMATIC`、`RM`、`AUTOLOCK`、`FILESHARE` が必要です。行順ファイルでは `AUTOLOCK` と `FILESHARE` だけが効きます（HRLHLHPDF209、HRLHLHPDF611、HRCDRHCDIR1F）。
  - 読むだけの実行も、これらのどれかがあれば同時に開けます。何もない読み手は 9/065 になります。
  - レコード順ファイルでは、各レコードはすぐに、途切れずにファイルに書かれます。複数の実行のレコードの順序は決まっていません（HRLHLHPDFB03）。相対ファイルと索引ファイルでは、各変更は `<name>.cobaltite-records` の項目一覧に書かれ、最後に書ける実行が `CLOSE` でデータファイルに書き込みます。
  - その一方が `I-O` で開いているとき、1 つの実行の中と同じ規則でレコードをロックします（[レコードのロック](#micro-focus-のレコードのロック)）。もう一方の実行がロックしたレコードの `READ`、`REWRITE`、`DELETE` は 9/068 です（BKFHFHSHAFS010、BKFHFHSHAFS012、HRLHLHPDFB07、HRLHLHPDF80B）。`UFI033`、`UFI035`、`UFI036`、`UFI028`、`UFI037` は、そこに来た実行で決めます。
  - `READ WITH WAIT`（HRLHLHPDFB03）と、`RETRYLOCK` があるときのすべての `READ`（HRCDRHCDIR5P）は、もう一方の実行がレコードを放すまで、期限なしで待ち（"until no lock is found"、HRFLRHEXFH1T）、そのときのレコードを渡します。複数の実行が待つとき次がどれになるかはマニュアルになく、決めていません。互いに待つ 2 つの実行は終わりません。
  - `INPUT` の実行は、別の実行が後から置き換えた内容を読みます。先読みしたレコードでも同じで、相対ファイルと索引ファイルでは項目の変更も読みます。別の実行が書いている途中のレコードの一部を読むことはありません。
  - 同じ実行の別の `SELECT` とレコードを共有するファイルも同じです。その `SELECT` が句のない `INPUT` で、`CLOSE` までどの実行にも書かせなかった場合も含みます（HRLHLHCPRO01U019、HRLHLHPDFA07）。
  - 次の場合は 2 つ目の `OPEN` を拒否します。レコードの記述が互いに違う場合（相対ファイルと索引ファイルでは、キー、レコード長、相対と索引の違い）、`USING` のある `SORT`、レコードのロックがない版（そこでは `REWRITE` にファイルの独占が必要です）、1 つの `EXTERNAL` ファイルを持つプログラムの間でロックするものが違う場合です。`I-O` で開いたファイルが別の実行のそばで `LOCK MODE` なしに `SHARING` だけを持つときは `UFI033` で、既定では拒否し、`unguaranteed` では何もロックしません。
- GnuCOBOL、IBM、ISO 1985 の相対ファイルと索引ファイルは、句に関係なく同じロックを使います：1 つの実行が書くか、複数の実行が読みます。失敗した `OPEN` の状態は 61 か 93 で、ISO 1985 では実行が止まります：[手引き](../../using/other-results.md#別の実行が開いている相対ファイルと索引ファイル)を参照してください。したがって Micro Focus の実行とほかの方言の実行は互いを締め出し、それぞれ自分の状態を得ます。これらの方言の順ファイルはロックを作らず、調べもしません：まだ実装していません。cobc 3.2 は順ファイルにも 61 を返します。どの方言のどの `OPEN` も `<name>.cobaltite-records` を 1 度調べます。未反映の項目を適用できないプログラムは、`has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them` で拒否します。

実現の方法：

- 相対ファイルと索引ファイルは、`OPEN` から、ファイルを書き出す `CLOSE` まで、実行のメモリーにあります。その間、実行はデータの隣の空のファイル `<name>.cobaltite-lock` に対して、オペレーティング システムのロックを保持します。別の実行もファイルを開ける可能性がある場合は `<name>.cobaltite-shared` もあります。順ファイルでは、`<name>.cobaltite-writes`（ほかと共有できる実行が書き込み中）、`<name>.cobaltite-reads`（読み手とだけ共有する実行が読み込み中）、`<name>.cobaltite-for-readers`（読み手とだけ共有する書き手）、`OPEN` の間だけ `<name>.cobaltite-gate` もできます。別の実行も書ける場合は、`<name>.cobaltite-records` にレコードのロックがあり、それぞれの実行がどのように開いているかも伝えます。相対ファイルと索引ファイルでは、さらにヘッダと、`WRITE`、`REWRITE`、`DELETE` ごとに 1 つの項目があります（項目があるときのヘッダは `cobrec2` で始まります）。変更はどの実行が開いている間もデータファイルには書かれず、終了させられた実行は変更を残し、末尾の途中までの項目は切り取られ、最後の実行が `CLOSE` でデータファイルに書き込んでこのファイルを削除します。その実行が読むだけなら、次に `I-O` でファイルを開く実行に残します。終了させられた実行は空のファイルも残します。どの実行もそのロックを持っていないので、ほかの実行を妨げることはなく、次に同じ方法でファイルを共有する実行が削除します。失敗した `OPEN` がほかの実行を妨げることはありません。ファイルを開いている最後の実行がこれらを削除しますが、項目がある `<name>.cobaltite-records` は削除しません。
- シンボリック リンクやパスの別の書き方でも、ロックは同じです。`CLOSE` はリンクの先のファイルに書き、リンクはリンクのまま残ります。どの方言でも同じです。
- UNIX では、ハード リンクはここでも 1 つのファイルです（HRLHLHPDFA07）。
  - `OPEN` の表が両方の同時使用を認めない場合、別のハード リンクでファイルを開く実行の状態は 9/065 です。実行は `/var/tmp` の空のファイルで互いを見つけます。その名前は `cobaltite-` とファイルのデバイス番号とファイル番号で始まります。
  - 変更した相対ファイルや索引ファイルの `CLOSE` は、どの方言でもファイルを元の場所に書くので、すべての名前に変更が反映されます。ハード リンクで作った控えも一緒に変わります。バックアップには本当のコピーを使ってください。
  - `LOCK MODE` などで両方の実行が相対ファイルや索引ファイルを開ける場合、2 つ目の `OPEN` を拒否します。両方のプログラムで同じ名前を使ってください。別々の名前で順ファイルを共有する実行は、互いのレコードのロックに気付きません。
  - `CLOSE` がファイルを元の場所で書き換える前に、新しい内容のすべてを隣の控え `<name>.<process>.whole` に書きます。その瞬間に実行が強制終了されるかディスクが失敗すると、控えが残り、それを使うか削除するまで、そのファイルの `OPEN` をすべて拒否します：[対処](../../using/indexed-files.md#最後まで書かれなかったファイル)。実行がファイルを作れないフォルダーにあるファイルも同じで、控えは `/var/tmp` にあります。
  - `/var/tmp` が異なる実行は、別々の名前では互いを見つけられません。異なるコンテナー、`PrivateTmp` を使うサービス、NFS でファイルを共有する異なるホストの場合です。`/var/tmp` の印を作れない、または開けないときは、警告 `other runs are not kept from the file` を出します。
  - 実行がファイルを開いている間に作ったリンクは、次の `OPEN` から有効です。Windows では、実行の間でハード リンクを見つけられず、`CLOSE` はその名前に新しいファイルを作ります。
- 実行が終わると、強制終了の場合も、システムがロックを解放します。そのとき空のファイルが残ることがあります。2 つの実行が読み込みを同時に終えたときも同じです。ほかの実行の妨げにはならず、次の実行が削除します。
- `<name>.cobaltite-records` を使えない場合も、ファイルのロックは残ります。レコードの `I-O` はそのロックを独占し、別の実行がファイルを開いていれば拒否します。ほかのモードは一緒に続けます。どの場合も警告します。
- 新しい版の `<name>.cobaltite-records` には、まだデータに書かれていない変更があるかもしれないので、削除も変更もしません。その横のファイルの `OPEN` は、どの方言でもすべて拒否します。有効な版 2 の横のファイルに未反映の項目があるときは、Micro Focus の相対ファイルまたは索引ファイルのプログラムが適用します。適用できないプログラムは拒否し、データファイルの長さとチェックサムが項目の前後どちらとも合わないときは、どの方言でも拒否します。相対ファイルと索引ファイルの `OPEN OUTPUT` は、データファイルを空にするので、この版の横のファイルを捨てます。
- 1 つのファイルを複数のハード リンクで開いている実行は、それらの名前すべてのロックを決まった順に取るので、そのような 2 つの実行が互いに永久に待つことはありません。システムが `READ` や `REWRITE` の途中で実行を止めると、ほかの実行は、それが続くか終わるまで待ちます。
- ロックできない場合も、プログラムはそのまま続きます。`INPUT` 以外の `OPEN` は、ファイルごとに 1 回だけ警告します。警告はファイルの名前を示し、ほかの実行を締め出していないことを伝えます。実行がそのフォルダーにファイルを作れない場合、ファイル システムにロックがない場合、ロック用のファイルの名前が長すぎる場合、その名前を別のものが使っている場合、実行がそれを開けない場合がこれに当たります。
- ロックがない `OPEN INPUT` は警告しません。ほかの実行が書いた内容を失わせることがないからです。ただし、ほかの実行を締め出しもしないので、別の実行が書いている間は、古いレコードが見えたり、レコードが見えなかったりすることがあります。
- ロックがない `OPEN OUTPUT` は、別の実行が開いているかもしれないので、ファイルを空にしません。`CLOSE` が置き換えます。
- `CLOSE` は新しいファイルを書き、それで古いファイルを置き換えます。実行がフォルダーにファイルを作れなくても、そのファイル自体に書けるなら、`CLOSE` はその場で書き込みます。どの方言でも同じです。この方法はアトミックではなく、途中で中断すると、ファイルに新旧両方の内容が混ざることがあります。ファイルにも書けない場合、`CLOSE` の状態は 30 で、ファイルは元のままです。
- ほかのプログラムが開いているファイルを、Windows は置き換えさせません。たとえばウイルス対策ソフトです。Java のプログラムでは、別の実行が `OPEN` でファイルを調べている間も同じです。`CLOSE` は最長 5 秒間、繰り返し試します。それでもファイルが開いたままなら、`CLOSE` の状態は 30 で、ファイルは元のままです。
- <a id="the-status-of-a-full-disk"></a>ディスクがいっぱいのときの状態は、Micro Focus では 9/007、つまり文字 `9` と数値 7 の 1 バイトです。すべての編成と、書き込みを行うすべての文に当てはまります（Visual COBOL 2.3 Update 2 から 11.0 の BKFHFHFSTAS008、12.0 の hfq1742952287070、[根拠](../../evidence/micro-focus.md#mf-full-disk)）。ページが例に挙げるのは `WRITE` です。`REWRITE`、`DELETE`、`OPEN`、`CLOSE` でも返ることは、その一般規則についてのここでの解釈です。ページは ANSI'74 の状態でも同じだと述べていますが、それを求める `NOANS85` はここでは拒否します。`INVALID KEY` はこれを受け取らず、`USE` 手続きは受け取ります。`FILE STATUS` がなければ実行は終わり、メッセージに `failed with the status 9/007` が出ます（エラー 007、HRERRHRERR09）。ほかの方言では 34 です。
- `CLOSE` の状態が 30 のとき、またはディスクがいっぱいの状態のとき、実行が `OPEN` 以降にそのファイルへ行った書き込み、変更、削除はすべて失われます。各 `WRITE`、`REWRITE`、`DELETE` の状態が 00 であっても同じです。そのためプログラムは、`WRITE` の後だけでなく `CLOSE` の後にも `FILE STATUS` を確認する必要があります。共有の相対ファイルと索引ファイルでは変更が横のファイルの項目に残り、次の実行が書き込みます。
- 相対ファイルや索引ファイルを保存できなかったときは、標準エラーにも、1 回の実行でファイルごとに 1 回、警告が出ます。どの方言でも同じで、プログラムが閉じなかったファイルでも出ます：`warning: the file F (data) could not be saved, so the changes made to it since OPEN are lost: ...`。末尾にはシステムが示す理由が付きます。同じ実行の、書き込みのできる別のファイルが同じレコードを開いているときは、`lost unless another file of the run which has it open saves them at its CLOSE` となります。プログラムがファイルを閉じるときは、状態からも分かります。開いたままのファイルでは、実行の終わりや `CANCEL` の時点で知らせる状態がないので、実行は `F could not be written` を表示し、終了コード 3、Micro Focus では [255](../../using/status.md#a-run-time-error-ends-with-255)（Windows では 32）で終わります。`run`、コンパイルしたプログラム、Java のどれも同じです。
- <a id="open-output-and-folders"></a>Micro Focus の `OPEN OUTPUT` は、名前がフォルダーのものなら状態 9/021、ファイルを置くフォルダーがなければ 9/009 になります。文字 `9` と数値 21 または 9 の 1 バイトです（実行時エラー 021 と 009、Server Express 2.0 の emrunt）。どの編成でも、どの版でも同じです。021 の扱いはマニュアルの間で一致しません。Server Express と、Enterprise Developer 7.0、8.0、12.0 の英語の目次は致命的とし、6.0 から 11.0 の日本語の目次は回復可能とします。`FILE STATUS` があれば、どちらの I/O エラーも `9` とその番号を返すので（emrunt の 4.2.2）、そのとおりにしています。ほかの方言では 37 と 30 です。存在しないフォルダーにファイルを作ることになる `OPEN I-O` と `OPEN EXTEND` も 9/009 です（HRERRHRERR0B、[ファイル状態](../../using/file-statuses.md)）。プログラムが何を調べるべきかは [Micro Focus のファイル](../../using/files.md)にあります。
- <a id="writing-through"></a>Micro Focus では、指令 `WRITETHROUGH`（HRCDRHCDIR7D）とファイル ハンドラー構成ファイルの `WRITETHRU=ON`（HRFLRHEXFH26）により、各変更はその `OPEN`、`WRITE`、`REWRITE`、`DELETE` が終わる前にディスクに書かれます："Ensure that all modifications are flushed to disk before the completion of each operation that updates the file"（Server Express 2.0 の fhcnfg）。ディスクがいっぱいのとき 9/007 になるのは `CLOSE` ではなくその文で、その変更はファイルに残りません。こうして失敗した `WRITE` は `LINAGE-COUNTER` も動かしません。順ファイルの `REWRITE` がこうして失敗した後は、古いレコードと新しいレコードのどちらがあるかは分かりません。
  - 相対ファイルと索引ファイルでは、変更のたびに `CLOSE` と同じくファイル全体を書きます。共有のファイルでは、横のファイルの項目が文の終わる前にディスク上にあり、`CLOSE` がデータファイルを書きます。
  - `SORT` と `MERGE` は 1 つの操作です。`GIVING` のファイルは `CLOSE` でディスクに書かれます。
  - `WRITETHRU=ON` はどのタグの下でも実行のすべてのファイルに効き、1 つのプログラムの `WRITETHROUGH` は、同じ `EXTERNAL` ファイルを持つすべてのプログラムで効きます。指定がなければ変更は後で（"at a later stage"、yza1742952086742）書かれるもので、すぐに書いてもそれに反しません。
- <a id="a-full-disk-and-sequential-files"></a>順ファイルへの `WRITE` は、レコードをバッファーに残します。バッファーがディスクに書かれるのは、いっぱいになったときと `CLOSE` のときです。ほかの実行も追加できるファイルは別です。そのためディスクがいっぱいのとき、各 `WRITE` の状態が 00 で、`CLOSE` で初めてディスクがいっぱいの状態になることがあります。Micro Focus のマニュアルも、このようなバッファーについて述べています（`WRITETHRU`、HRFLRHEXFH26）。このとき、どのレコードがファイルにあるかは分かりません。どの方言でも、標準エラーに、1 回の実行でファイルごとに 1 回、警告が出ます：`warning: the end of the file F (data) could not be written, so records may be missing in it although their WRITE was successful: ...`。プログラムが閉じなかったファイルでは、実行は上と同じように終わります。

テスト：`apps/cobaltite-cli/tests/two_runs.rs`、`crates/cobaltite-runtime` の `run_lock.rs`、`run_records.rs`、`one_path.rs` のテスト、`crates/cobaltite-java/tests/run_records.rs`。

## Micro Focus の実行時構成

実行時構成ファイルは、実行の開始時、最初の文の前に、規則 `run.configuration = "micro-focus"` によって読みます（Enterprise Developer 11.0 の HRRTRHRTCF01）。

ファイルの場所：

- COBCONFIG がファイルを示します。COBCONFIG がなければ、UNIX では `$COBDIR/etc/cobconfig`（Server Express 4.0 SP2 の cyconf の 14.2）、Windows では `$COBDIR\cobopt.cfg`（Net Express 3.1 の fhname の 3.5.3）です。
- Windows では、Enterprise Developer と Visual COBOL 2.1 から 5.0（レベル 16 から 20）はそのファイルを COBCONFIG_ で示します（"COBCONFIG_ (Windows) または COBCONFIG (UNIX)"、Visual COBOL 2.3 Update 2 と Enterprise Developer 5.0 の HRRTRHRTCF01。2.1 から 5.0 の HRENRHENVV01）。6.0 からは再び COBCONFIG です（6.0 から 10.0 の HRRTRHRTCF01）。これらのバージョンで COBCONFIG が設定されていれば、COBCONFIG_ と並んでいても実行の開始時に拒否します。どちらが優先されるかをどのページも述べず、HODD00COMP はどちらも実行時エラーになりうるとするためです。プラットフォームがわからないときは、これらのレベルでどちらかの変数があれば拒否します。テスト：`cobaltite-runtime` の `where_the_file_of_2_1_to_5_0_is_hrrtrhrtcf01` と `cobaltite-interp` の `cobconfig_of_2_x_on_windows_hrrtrhrtcf01`。
- COBOL 3.2（`MF:COBOL-3.2`）は代わりに `$COBDIR/cobconfig` を読みます（"called $COBDIR/cobconfig if COBCONFIG is undefined"、その System Reference 第 2 巻 B2433-90046 の 19 ページ）。本は UNIX のものなので、Windows ではどちらかの場所にファイルがあれば拒否します。水準 10（`MF:LEVEL-10`）だけのときは、`$COBDIR/cobconfig` と `$COBDIR/etc/cobconfig` が同じでなければ拒否します（`cobaltite-runtime` のテスト `where_the_file_of_cobol_3_2_is_bb243390046_15153_19` と `cobaltite-interp` の `cobconfig_of_cobol_3_2_bb243390046_15153_19`）。
- プラットフォームがわからないときは、そのどちらかがある場合だけ実行を拒否します。
- COBDIR に複数のパスがあるときの扱いは[ファイル ハンドラー構成](#micro-focus-のファイル-ハンドラー構成)と同じです。そのどれかにファイルがあれば実行を拒否します。ファイルは COBCONFIG で指定できます。テスト：`cobaltite-runtime` の `a_cobdir_with_several_paths_bb243390046_15153_19` と `cobaltite-cli` の `cobconfig_with_several_paths_in_cobdir_hrrtrhrtcf01`。
- ファイルがないことはエラーではありません（HRRTRHRTCF01）。

ファイルの中身：

- 各行は HRRTRHRTCF01S001 のとおりです：`set tuner=value`、`setenv name value`、`#` のコメントと空行で、1 行は 80 文字までです。0 で始まる数は 8 進数、`0x` で始まる数は 16 進数です（cyconf の 14.3）。
- 誤った行や、チューナーの範囲外の値は、COBRT079 と同じく実行を止めます（HRERRHRERR1T）。ただし、それより前に `cobconfig_error_report` を FALSE にしていれば、その行は飛ばします（HRRTRHRTCF04）。
- チューナーでない名前は報告しません（cyconf の 14.4。COBOL 3.2 は除く、下記）。大文字小文字の異なるチューナーは、大文字小文字を区別するかをどのページも述べていないので拒否します。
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
| `filename_quote_char`、`filename_escape_char` | HRRTRHRTCF11、HRRTRHRTCF12 | 上のファイル名の引用符とエスケープ文字。NUL を引用符にするのは点 `URR050` |

日付として成り立たないもの、たとえば 30 日の月での `current_day=31` や、一部を動的に、一部を静的に設定した日付または時刻は、そのときどうなるかをページが述べていないので拒否します。

`mainframe_floating_point`（HRRTRHRTCF1I、デフォルトは FALSE、ネイティブ COBOL だけ）と、それより優先される環境変数 `MAINFRAME_FLOATING_POINT`（「環境変数の設定はチューナーの設定よりも優先されます」、HCOMCMFLTPRUNNING）は、COMP-1 と COMP-2 の形式を決めます。`true` なら IBM 16 進数形式、それ以外の値なら IEEE です（「「true」以外に設定した場合は、「false」に設定した場合と同じ効果があります」、HCOMCMFLTPS006、HCOMCMFLTPS007。Server Express 4.0 SP2 の cyaenv）。

- 受け付けるもの：チューナーの FALSE と `true` 以外の変数の値。Micro Focus の規則が与えるのは IEEE なので（デフォルトの NONATIVE-FLOATING-POINT、HRCDRHCDIRBD）。
- 構成ファイルの `setenv` は環境より優先されます。
- 実行のすべてのプログラムが `NATIVE-FLOATING-POINT` でコンパイルされているときは拒否しません。それらは変数やチューナーが何であれ IEEE になるためです（HRCDRHCDIRBD、HCOMCMFLTPS002、HCOMCMFLTPS007）。1 つでもそれを持たないプログラムがあれば、実行は下記のとおり拒否します。
- 実行の開始時に拒否するもの：16 進数形式。変数が `true` のとき、または変数が設定されずチューナーが TRUE のときです。ページはその範囲（HCOMCMFLTPS010）と、結果が「IBMメインフレームと互換性のある」こと（cyaenv）を述べますが、実行がそれでどう計算するかも、そのデータ項目を DISPLAY すると何が表示されるかも述べていません。ここでは形式はプログラムを下げるときに決まります。
- 拒否するもの：`TRUE`、`True` など `true` の別の書き方。それが `true` とみなされるかをページが述べていないためです。
- JVM COBOL では MAINFRAME-FLOATING-POINT 指令が形式を決めます（GUID-1A961A27）。

確認したもの：HRRTRHRTCF1I、HRCDRHCDIRBD、GUID-1A961A27、HRENRHENVV01、BKCYCYAENV、HCOMCMFLPT、HCOMCMFLTPUSING、HCOMCMFLTPS002、HCOMCMFLTPRUNNING、HCOMCMFLTPEVAR、HCOMCMFLTPS005 から HCOMCMFLTPS008、HCOMCMFLTPS010（Enterprise Developer 11.0）、Server Express 4.0 SP2 の cyaenv。

ほかの 38 のチューナーは、それぞれのページによって一つずつ決めました。ページによれば速度、メモリー、トレース、ログ、ダンプ、デバッガー、またはプログラムの外の環境だけを変えるチューナーは、ページが認めるどの値も受け付けます。構文が認めない値は COBRT079 のように実行を止めます：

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
| `acu_library` | GUID-DD639017 | TRUE は aculibs、つまり ACUCOBOL-GT 互換のライブラリ ルーチン、`C$RERR`、ファイル操作の拡張エラー情報を持つ F-ERRNO などの外部項目をロードするが、ここでは実装していない |
| `ansi_input_mode` | HRRTRHRTCF03 | TRUE は OEM ではなく Windows の ANSI 文字セットでキー入力を読むが、Windows のどちらの文字セットでのキー入力もここでは実装していない |
| `arguments_are_initial` | HRRTRHRTCF0P | TRUE はオペレーティング システムが渡す引数を与え、トリガー（`run`、`cobrun`）が引数 0、メイン プログラムが引数 1 になる。トリガーによる実行でも実行可能ファイルによる実行でもない実行をページは述べておらず、ここの実行はそれにあたる（点 `URR051`） |
| `command_line_linkage` | HRRTRHRTCF05 | リンクされた実行可能ファイルでだけ働く。COMMAND-LINE-LINKAGE 指令は実装済み。プラットフォームの既定値（Windows では FALSE、UNIX では TRUE）以外の値は点 `URR045`。プラットフォームがわからないときは既定値もわからないので、どの値も拒否 |
| `entry_point_mapper` | HRRTRHRTCF1E | マップする名前がどこから来るかを、ページは述べていない（点 `URR046`） |
| `error_on_duplicate_entry_point` | HRRTRHRTCF1T | RTS 119 はプログラムのロード時に起きるが、それがいつかをページは述べていない（点 `URR047`） |
| `intra_process_record_locking` | HRRTRHRTCF0S | FALSE はプロセス内で二度開いたファイルの共有とロックをオペレーティング システムに任せるが、ページはそれを述べていない（点 `URR048`） |
| `screen_cols`、`screen_lines` | HRRTRHRTCF0F、HRRTRHRTCF0G | 画面は端末の画面か入力の記述の画面。0 が何か、コンソールがその大きさにできないときどうなるかを、ページは述べていない。デフォルトは書ける値ではないので、どの値も拒否（点 `URR052`、`URR053`） |
| `strict_file_locking` | GUID-0DC41FD2 | FALSE が戻す以前のロックと共有は述べられていない（点 `URR049`） |

この構成はネイティブ COBOL のものです。JVM COBOL は COBCONFIGJVM を読みます。これは Java のプロパティ ファイルで、そのキーを挙げるページはありません（HRRTRHRTCF01）。そのため COBCONFIGJVM が設定されていると Java は実行を拒否します。`cobaltite-runtime` のテスト `tuners_of_the_configuration_file`、`where_the_file_is`、`date_and_time_of_the_configuration`（点は `points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11`）、`cobaltite-interp` の `run_time_configuration` と `tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11`、`cobaltite-java` の `configuration_of_jvm_cobol` がこれを固定します。ネイティブ・コードはインタープリターと同じです。

<a id="tunables-of-cobol-3-2"></a>

### COBOL 3.2 のチューナブル

COBOL 3.2（`MF:COBOL-3.2`）には上の 53 のチューナーではなく、独自の 14 のランタイム チューナブルがあります：System Reference Vol 2（B2433-90046）第 26 章 p. 19 の "Run-time Tunables"。そこにない名前は、後のレベルのチューナーも含め、実行の開始時に拒否します。

- 後のレベルと同じく、ページが同じことを述べているので実装：`cobconfig_error_report`（FALSE でその後の誤った行を省く）と `command_line_accept`（最初の ACCEPT がコマンド行を取る）。
- 実行の結果が変わらないので、ページが許す任意の値を受け入れます：

| チューナブル | 理由 |
| --- | --- |
| `dynamic_dictionary_limit`、`dynamic_memory_limit`、`shared_memory_segment_size`（8192 から） | メモリ。"the behavior of logical and real CANCELs is identical" |
| `isam_block_size`（512、1024、2048、4096） | ディスク上の索引ファイルのノード。ここの索引ファイルは独自の形式です。p. 19 は四つの値を許し、Vol 2 p. 54 とリリースノートは 512、1024、4096 だけを挙げます |
| `lock_mode`（0 から 2） | 他のプロセスのためにファイルにロックを置く方法 |
| `program_search_order`（1 から 3） | どの順序もまずランタイム システムにリンクされたプログラムを探し、ここでの実行のプログラムはそれにあたります。違うのはその後に探すフォルダーだけで、ここでの実行はフォルダーを探しません |

- 既定値だけを受け入れ、他の値はここでは実装していないとして拒否：`noretry_on_decl`（RETRYLOCK のロック レコードの再試行）、`skip_on_lock`（NODETECTLOCK でロックされたレコードの後の READ NEXT）、`same_proc_excl_detection`（TRUE では同じ実行単位の OPEN が他の実行単位と同じ検査を受け、"file locked" 9/065 になります：3.2 のリリースノート、User Guide pp. 35・36、Vol 1 p. 30。実行単位の中でのこの検査はここでは実装していません）。
- `isam_open_key_check` は両方の値を受け入れ、3.2 のプログラムが索引ファイルを OPEN するときにキーを検査するかを決めます。
  - TRUE は OPEN 時にキーを検査し、矛盾すれば 39 です（Language Reference p. 58 の OPEN 規則 6、p. 80 の状態 39、p. 85 の Fixed File Attributes、リリースノートの "ISAM Key Check"）。
  - 既定の FALSE は OPEN 時にキーを照合せず（p. 19）、そのとき OPEN や他の I/O がどうなるかを 3.2 のどのページも述べていません：キーがファイルのキーでないか、レコードと合わない OPEN は拒否します。これは点 `URR054` で、どのレベルも受け入れません（NOKEYCHECK は `URR055`）。レベル 10 だけの場合は普通の拒否のままで、製品の指定を求めます。合っていれば TRUE と同じです。
  - レベル 10 だけでは、TRUE なら 3.2 も Object COBOL 4.1 も 39 なので 39 です。FALSE ではそのような OPEN を、製品の指定を求めて拒否します。それより後のレベルは、このファイルの内容にかかわらずキーを検査します（KEYCHECK、HRCDRHCDIR3Z）。
  - Micro Focus のプログラムが作成する索引ファイルは自分のキーを記録し、違うキーのプログラムは 39 になります（HRLHLHPDF209、HRLHLPDF613U907）。`run`、コンパイルしたプログラム、Java のどれでも同じです。記録のないファイルは、レコードがキーと矛盾するときだけ 39 で、それ以外は 00 です：[索引ファイルとそのキー](../../using/indexed-files.md)。
  - `ALTERNATE RECORD KEY` の `SUPPRESS` は、どの版でも、`run`、コンパイルしたプログラム、Java で実行します（fhmisc、HRLHLHPDF209）。可変長レコードでも同じで、COBOL/2 1.2 からの機能です（COBOL 3.2 の changes.1）。キーが抑制する文字だけからなるレコードは、そのキーの索引に入らず、2 つ目の `WRITE` の状態は 00 です。異なる文字からなる値は拒否します（`UFI057`）。`DUPLICATES` のないキーも拒否します（`UFI058`）：[副キーの抑制される値](../../using/sparse-keys.md)。
  - `OPEN INPUT REVERSED`、`DELETE FILE`、`START WITH SIZE`、複数の部分からなるキー、`ASSIGN TO LINE ADVANCING FILE`、`ASSIGN TO DISK` は、`run`、コンパイルしたプログラム、Java で実行します（HRLHLHPDFA07、HRLHLHPDF80C、HRLHLHPDFC05、HRLHLHPDF209）。`REVERSED` は固定長レコードのレコード順ファイル、`SIZE` は索引ファイルのためのものです。相対レコード 0 の `WRITE` は 9/129 です。ページにないことは、既定で、またはどのレベルでも拒否します（`UFI064` から `UFI067`、`UFI069`）：[ファイル](../../using/files.md#実行が終わるファイルの文)。
  - 最初のプログラムが後のレベルの実行では、ファイルはそのレベルの規則で読まれ、その規則に `isam_open_key_check` はありません。そこでの 3.2 のプログラムはファイルの設定がわからないので、そのような OPEN は拒否し、メッセージはどのレベルがファイルを読んだかを示します。
  - Java は 3.2 とレベル 10 のすべてのファイルを実行前に拒否するので（上のファイル名マッピング）、そのような OPEN には至りません。コンパイルしたプログラムは `run` と同じです。
- 既定値だけを受け入れ、他の値は点 `URR044`（未規定の動作）です。ページが実行の結果を述べていないためです：`command_line_linkage=FALSE`（p. 19、User Guide p. 18 の Passing the Command Line）と `long_filenames=FALSE`（p. 19。Vol 1 p. 59 は長すぎる名前に "a file status error" とだけ述べ、コードはありません）。
- 点 `URR043`（すべてのレベルで拒否）：3.2 のチューナブルでない名前、コメント以外の 80 文字を超える行（ページは 80 をコメントについてだけ述べています）、行末を含めて 80 文字を超えるコメント（"The maximum number of characters permitted in a comment line is 80, including any new-line"）、0 で始まる数値（ページは "integer" とだけ言い、8 進と 16 進は Server Express 4.0 SP2 の cyconf 14.3 のものです）。
- チューナブルの構文が許さない値は、その行を示して実行を終えますが、ページが番号を挙げていないので COBRT079 の番号は付けません（"Any errors detected will be reported and the RTS will terminate"）。
- Windows と、プラットフォームが不明な場合は、ファイルのすべての行を拒否します。`set` も `setenv` も同じです：この本は UNIX 版で、3.2 がそこでどのファイルをどう読むかを述べていません。
- レベル 10 だけ（`MF:LEVEL-10`、3.2 または Object COBOL 4.1）では各行を両方で読み、読み方が違う行は製品の指定を求めて拒否します。プラットフォームが不明な場合は、3.2 がファイルを UNIX でしか読まないので、代わりにプラットフォームを挙げて拒否します。
- テスト：`cobaltite-runtime` の `tunables_of_cobol_3_2_bb243390046_15153_19` と `unchecked_keys_of_cobol_3_2_bb243390046_15153_19`、`cobaltite-interp` の `tunables_of_cobol_3_2_when_run_bb243390046_15153_19`、`isam_open_key_check_of_cobol_3_2_language_reference_58_80_85`、`cobconfig_of_level_10_without_platform_bb243390046_15153_19`、コンパイル テストの `keycheck-mf32` と `keycheck-on-mf32`、`cobaltite-java` の `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51`。検索の記録は [evidence](../../evidence/README.md#mf-3-2-tunables) にあります。

## Micro Focus のファイル ハンドラー構成

ファイル ハンドラー構成ファイルは、実行の開始時、実行時構成ファイルの後に、同じ規則 `run.configuration = "micro-focus"` によって読みます。プログラムから見える動作を変えるオプションはデフォルト値のときだけ受け付けます。索引ファイルの形式がデフォルト以外なら、索引ファイルを開く実行を開始時に拒否します。

ファイルの場所（特に記さないものは Visual COBOL 2.3 Update 2 のページ）：

- EXTFH が指定します。実行時構成ファイルの `setenv` が設定した EXTFH も含みます。それがなければ `extfh.cfg` です（BKFHFHCNFGU002）。
- `extfh.cfg` がどこにあるかを 2.3 のページは述べていません。述べているページは一致しています。UNIX では `$COBDIR/etc/extfh.cfg`、次にカレント フォルダー（Server Express 4.0 SP2 の fhcnfg 6.1、Visual COBOL 8.0 の BKFHFHCNFGU002）。Windows ではカレント フォルダー、次に `%COBDIR%\etc\extfh.cfg`（Visual COBOL 8.0 の BKFHFHCNFGU002）。
- このうち最初にあるものを使います。どれもなければエラーではありません。プラットフォームがわからないときは、後の二つが両方あるときだけ実行を拒否します。
- COBDIR に複数のパスがあるとき（区切りは Windows では `;`、UNIX では `:`、プラットフォームがわからないときは両方）：それぞれのパスでファイルを探すかどうかを述べるページはありません。どれかに `etc/extfh.cfg` があり、そのファイルが使われることになる場合は、実行を拒否します。どこにもなければ、COBDIR がないときと同じに実行します。EXTFH が最初なので、使うファイルは EXTFH で決められます。COBDIR のパス（1 つでも複数でも）を囲む引用符は、UNIX を除いて名前の一部とみなしません。引用符について述べるページはありません。インタープリター、ネイティブ コード、Java は一致します。テスト：`cobaltite-runtime` の `where_the_file_is_bkfhfhcnfgu002`、`cobaltite-cli` の `a_cobdir_with_several_paths_bkfhfhcnfgu002`、`cobaltite-java` の `where_the_handler_file_is_bkfhfhcnfgu002`。

ファイルの内容：

- 角括弧に入ったタグ。後に続くオプションがどのファイルに適用されるかを示します（`[XFH-DEFAULT]`、フォルダー、拡張子、ファイル名。GUID-040699E3）。そして `NAME=value` の形のオプション（HRFLRHEXFH0P）。
- タグがどのファイルに適用されるかは、ここでは決めません。拒否する値は、どのタグの下でも拒否します。
- 実行の開始時、最初の文の前に拒否するもの：タグでもオプションでもない行（このファイルのコメントを述べるページはありません）、最初のタグより前のオプション（どのファイルに適用されるかを述べるページはありません）、HRFLRHEXFH0P の 71 のオプションにもストライプ化の 6 つのオプション（BKFHFHCNFGS008）にもない名前（71 のオプションの大文字・小文字の違う書き方も含む）。ストライプ化オプションの名前と値は大文字・小文字を区別しません（「大文字と小文字を区別しません」、BKFHFHCNFGS008。BKFHFHCNFGS009 の `Striping=on`）。その他のオプションについてそう述べるページはありません。

77 のオプションは、それぞれのページで決めました（HRFLRHEXFH0Q ～ HRFLRHEXFH32、一覧の `GUID-` ページ、ストライプ化は BKFHFHCNFGS008）：

| オプション | 受け付けるもの |
| --- | --- |
| `COMMITFLUSH`、`FASTREAD`、`FILEPOINTERSIZE`、`FSIDXINTEGRITY`、`IDXDATBUF`、`INDEXCOUNT`、`LOADONTOHEAP`、`LOG`、`LOGFILENAME`、`NODESIZE`、`RELDATBUF`、`SEQDATBUF`、`TRACE`、`TRACEFILEEXTEND`、`TRACEFILENAME`（15 個） | どの値も。速度、メモリ、トレース、ログ、Fileshare、ディスク上でのファイルの持ち方だけを変えるため |
| `WRITETHRU` | デフォルトの `OFF` と `ON`（HRFLRHEXFH26）。どのタグの下でも、実行のすべてのファイルに効きます。[ディスクへの直接の書き込み](#writing-through)を参照。小文字の `on` を含むほかの値の働きを述べたページはないので、実行は始まる前に止まります。Java でも同じです |
| `IDXFORMAT` | デフォルトの `0` と、`0` と同じ `8`（「8 と同等」、HRFLRHEXFH15）。`17` ～ `21` は `[XFH-DEFAULT]` の下には置けず（HRFLRHEXFH15）、そこでは拒否します。その他の形式も受け付けますが、索引ファイルを開く文（`OPEN`、または `USING`、`GIVING` 付きの `SORT`、`MERGE`）を持つ実行を、開始時、最初の文の前に拒否します。ただしプログラムに `IDXFORMAT` 指令があり、それがこのファイルより優先する場合は除きます。どちらが優先するかは[リリースによります](#directives-and-the-file-handler-configuration-file) |
| `IDXNAMETYPE`、`LSFILETERM`、`LSRECDELIM`、`RELRECDELIM` | プラットフォームのデフォルトだけ（Windows では `0`、`ON`、`0D0A`、`0D0A`、UNIX では `1`、`OFF`、`0A`、`0A`）。プラットフォームがわからなければ拒否 |
| `C$FORMAT`、`CONVERTSTATUS`、`DATAFILE`、`FILESUFFIX`、`INDEXFILE`、`STRIPE-x` | まったく受け付けません。デフォルトがなく、その働きをここでは行わないため |
| `INTEROP` | `RM`。レコードの長さが同じレコード順ファイルだけを開くプログラムで使えます。ほかのファイルを開く実行は開始時に拒否します（[rm-files.md](../../using/rm-files.md)）。`ACU` は拒否し、ほかの値は無視します（GUID-D5474B13） |
| `MAXSTRIPEDIGITS`、`MAXSTRIPEFILES`、`MAXSTRIPESIZE`、`STRIPENAMETYPE`、`STRIPING`（ストライプ化、BKFHFHCNFGS008） | デフォルトだけ。`2`、`16`、`1073741824`（1 GB）、`0`、`OFF` |
| `SEARCHONCREATE` | デフォルトの `OFF`、および `[XFH-DEFAULT]` の下の `ON`。このとき OPEN OUTPUT はリストの各パスでファイルを探します（HRFLRHEXFH29、[ファイルの環境変数：Micro Focus](#ファイルの環境変数micro-focus) を参照）。ほかのタグの下の `ON` は拒否します："[XFH-DEFAULT] タグの下でグローバルに設定することだけが可能です" |
| その他の 43 個 | デフォルトだけ。たとえば `SPACEFILL=ON`、`KEYCHECK=ON`、`LOCKTYPE=0`、`FILEMAXSIZE=8`。書いた `KEYCHECK=ON` が `NOKEYCHECK` のあるプログラムに与える影響は[リリースによります](#directives-and-the-file-handler-configuration-file) |

<a id="directives-and-the-file-handler-configuration-file"></a>
**指令とファイル ハンドラー構成ファイル。** どちらに従うかはリリースによります：

| リリース | プログラムとファイルの `IDXFORMAT` | `NOKEYCHECK` とファイルに書いた `KEYCHECK=ON` |
| --- | --- | --- |
| COBOL 3.2 以前、レベル 13 から 15 | 未確定：拒否します。[UFI050](../../unspecified-behaviour.md#登録済みの点)。`unguaranteed` では指令 | 未確定：拒否します。[UFI051](../../unspecified-behaviour.md#登録済みの点)。`unguaranteed` では指令 |
| Object COBOL 4.1（レベル 10） | 指令。ただし指令が `"0"` ならファイル（Server Express の mgdirs） | 同上 |
| Server Express、レベル 11 | ファイル（mgdirs） | ファイル：キーが違えば `OPEN` で 39。`[XFH-DEFAULT]` 以外のタグの下にあれば、実行を開始時に拒否します |
| Net Express、レベル 12 | ファイル。これは当方の選択です。Net Express 5.1 の mgdirs は Server Express しか挙げていないので、同じ世代の Server Express と同じに扱います | 同上 |
| Enterprise Developer、Visual COBOL、レベル 16 以降 | 指令（HRCDRHCDIR3N、HRFLRHEXFH15） | 未確定：拒否します。UFI051。HRCDRHCDIR3Z と HRFLRHEXFH1C が矛盾するためです |

- このファイルが影響するのは、索引ファイルを開く文を持つ実行だけです。両方が `0` か `8` なら、結果は優先順位によりません。
- ここで扱わない形式の指令は、ファイルが優先する場合でも、プログラムの検査時に拒否します。
- `run`、コンパイルしたプログラム、Java の動作は同じです。Java のコードから `main` を通さずに起動した翻訳プログラムは、最初の文の前にこのファイルを読みます。
- その他のオプションのうち、Java が読むのは `WRITETHRU` と `CONVERTSTATUS` だけです。
- テスト：`cobaltite-cli` の `file_cases` の IXF-109 から IXF-111 と IXF-142 以降の行、`cobaltite-rules` の `every_release_has_its_order_of_directive_and_handler_file`。

`IDXFORMAT` 指令（HRCDRHCDIR3N）は 0 ～ 255 のどの整数も受け付けます。ただし `ANS85` と一緒に使えない `"2"` は除きます。`"0"` か `"8"` なら、プログラムは指令がないときと同じです。`"21"`（2.2 Update 2 から）では、索引ファイルの形式は指令がないときと同じで、RM/COBOL の形式ではなく、エラー出力がファイルごとに一度知らせます。RM/COBOL の印があるファイルは `OPEN` で拒否し、そのまま残します。その他の形式では、索引ファイルを開くプログラムはコンパイル時にその文で拒否し、索引ファイルを開かないプログラムはそのまま実行します。

`FILETYPE` 指令（Visual COBOL 11.0 の HRCDRHCDIR37、12.0 の nip1742952235334）は、`"0"`（既定値）と `"21"`（RM/COBOL のファイル）を受け付けます。`"21"` は Enterprise Developer と Visual COBOL の 2.2 Update 2 以降にあります（2.1 から 2.2 Update 1 のページでは 12 から 255 が予約済みです）。ほかの値は拒否します。`FILETYPE"integer"` は `IDXFORMAT"integer"` をただちに設定します：`"0"` は `IDXFORMAT"0"` を設定するので、ファイル ハンドラー構成ファイルとの優先順位は直接指定した `IDXFORMAT"0"` と同じで（`filetype-0-extfh-mf`）、後で指定した `IDXFORMAT` は `"21"` が設定した形式を変えます。`$SET`：任意。プログラムの中の `$SET FILETYPE"0"` は何も設定を変えないので、それのあるプログラムはないときと同じように実行します。プログラムの中の `$SET FILETYPE"21"` は `IDXFORMAT"21"` と同じく拒否します。

`FILETYPE"21"` では、索引ファイルだけが RM/COBOL の形式になります："By default, the File Handler handles all sequential and relative data files, but if you want to handle them through the RM/COBOL file handler, use the INTEROP=RM configuration option"（GUID-8F9ACEE9、GUID-D5474B13）。`INTEROP=RM` の働きは [rm-files.md](../../using/rm-files.md) を参照してください。そのため記録順ファイル、行順ファイル、相対ファイルは指令なしとバイトごとに同じです。索引ファイルは `IDXFORMAT"21"` のときと同じように保存し、警告を出します。既存の RM/COBOL ファイルに `FILETYPE"21"` を求めるページ（sjz1742952238557、GUID-DE0AF376）は編成を挙げていないので、編成を挙げているページに従います。`FILETYPE"21"` では、後で `IDXFORMAT` を指定しても、すべてのファイルの状態が RM/COBOL の状態になります："FILETYPE=21 コンパイラ指令が有効になっている場合は、常に、RM/COBOL ファイル状態コードが返されます"（2.3 Update 1 から 11.0 の BKCGCGRMSCS003、12.0 の uxs1742952241456）。ファイルの編成は問いません：[対応表](../../using/rm-files.md)。2.2 Update 2 のページはこの指令を挙げていないので、そこでは `FILE STATUS` との組み合わせを拒否します。`IDXFORMAT"21"` だけでは状態は変わりません。

同じ EXTERNAL 索引ファイルを記述するプログラムで `IDXFORMAT` が異なる場合は拒否します。どのプログラムの指令で開かれるかを述べるページがないためです。インタープリターとネイティブ コードは一致します。

- ファイル ハンドラー構成ファイルの `IDXFORMAT` がここで扱わない形式のとき、あるプログラムがそのファイルを開き、それを記述するプログラムのどれかに `IDXFORMAT` がなければ、どのプログラムが先でも実行は開始時に拒否します（`extfh-idxformat-external-mf`、`extfh-idxformat-external-first-mf`）。内側のプログラムでだけ開かれる `GLOBAL` ファイルも同じく拒否します（`extfh-idxformat-global-mf`）。
- 記述の形式が他と異なるプログラムは、EXTERNAL ファイルの記述の他の違いと同じく、呼ばれたときに拒否します（`external-idxformat-differs-mf`）。`"0"`、`"8"`、指令なしは同じ形式とみなします（`external-idxformat-same-mf`）。
- 調べたもの：EXTERNAL 句（HRLHLHPDF409）はファイル処理のマニュアルを参照させ、ファイル管理記述項（HRLHLHPDF209）は同じでなければならない句だけを挙げています。[検索記録](../../../evidence/README.md#micro-focus-idxformat-of-external-files)を参照してください。

JVM への翻訳は、ファイル ハンドラー構成ファイルのうち、今のところ `WRITETHRU` と `CONVERTSTATUS` だけを読みます。`cobaltite-runtime` のテスト `options_of_the_list_hrflrhexfh0p`、`lines_of_the_file_guid_040699e3`、`where_the_file_is_bkfhfhcnfgu002`、`cobaltite-interp` の `index_format_hrcdrhcdir3n`、`cobaltite-cli` のコンパイル テストの `extfh-idxformat-mf`、`extfh-idxformat-sort-mf`、`extfh-idxformat-none-mf`、`extfh-idxformat-given-mf`、上の 5 つの EXTERNAL と GLOBAL のケース、`extfh-option-mf`（インタープリターとネイティブ コード）がこれを固定します。

## 実行できるもの

| | 状態 |
| --- | --- |
| `MOVE`、`INITIALIZE`、`SET` | ✔ `OCCURS DEPENDING ON` を持つ集団項目の `INITIALIZE`：Micro Focus の 7.0 以降はありうるすべての反復を設定し、`ODOSLIDE` があると拒否する（HRLHLHPDF90B）。Net Express 4.0 から 6.0 までは現在の回数まで設定し、`ODOSLIDE` があると `URR059` とする。それより前の版と、IBM、X3.23-1985 では拒否する（[影響を受けるプログラム](../../using/initialize-depending.md)）。このような集団項目で `BY` の後に項目を持つ `INITIALIZE REPLACING` は、Micro Focus の 7.0 以降だけで使える。Micro Focus では `FILLER`、`VALUE`、`DEFAULT` も使える（HRLHLHPDF90B）。ポインター、オブジェクト参照、ビットデータ項目を持つ集団項目はまだです。Java はこの 3 つの句を拒否します。Java に翻訳した `INITIALIZE` は、まだゼロと空白を設定するだけだからです。他の方言もまだです。`INITIALIZE` は、Micro Focus、IBM、X3.23-1985、RM/COBOL では、最初の項目を設定する前に、すべての作用対象の添字と部分参照を一度だけ求める（[手引き](../../using/move-subscripts.md#initialize)）。GnuCOBOL は項目ごとに求め直す。`BY` の後が項目のときは cobc 3.2 と同じで、定数のときはまだ同じではない。`SET` は、GnuCOBOL を除き、最初の受取り側の前に送るものを一度だけ取り出し、受取り側は形ごとのページのとおりに求める（[手引き](../../using/move-subscripts.md#set)）。Micro Focus と IBM では、送るものが受取り側と記憶域を共有すると止まる（[`URR061`](../../using/overlapping-operands.md#set-が記憶域を共有するとき)）。IBM でまだのもの：レコードの `ADDRESS OF` の後ろにあり、添字がそのレコードの中にある受取り側に、文の実行前の添字を使うこと。 |
| `ROUNDED`、`ON SIZE ERROR` を伴う `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE` | ✔ Micro Focus（と RM/COBOL）では、マニュアルが値を未定義とする `ON SIZE ERROR` なしのサイズエラーでプログラムが終わります。`HOSTARITHMETIC`、`TRUNC`、バイトを保つ項目はそのページのとおり実行します（[semantic-rules.md](../../execution/semantic-rules.md#micro-focus)） |
| `IF`、`EVALUATE`、`PERFORM`、`GO TO`、`EXIT`、`CONTINUE`、`STOP RUN`、定数付きの `STOP`、`GOBACK` | ✔ |
| `MOVE`、`ADD`、`SUBTRACT` の `CORRESPONDING` | ✔ 項目のどれかが複数存在する名前を持つ場合、または転記のどれかが認められない場合は不可 |
| `ALTER` | ✔ `DEPENDING ON` を持つ `GO TO` のものは不可（cobc 3.2 は許す）。IBM と規格では、50 以降の節は、別の番号の節から制御が来るたびに最初の状態になる。ただしそれらの中の `PERFORM` から戻ってくる場合を除く。GnuCOBOL ではそれまでの状態のまま。IBM では `RECURSIVE` のあるプログラムとメソッドの ALTER は実行前に拒否する（Enterprise COBOL 6.4 Language Reference、317 ページ） |
| `STRING`、`UNSTRING`、`INSPECT` | ✔ IBM、ISO 1985、Micro Focus では、`STRING` と `UNSTRING` は添字、部分参照、長さ、関数を最初に一度だけ評価します。GnuCOBOL では cobc 3.2 と同じです。`INSPECT TALLYING` も同様で、RM/COBOL は IBM と同じです（[ガイド](../../using/string-subscripts.md)）。`INSPECT TALLYING` の項目は関数でもかまいません。`TRAILING` のある `INSPECT` は、Micro Focus のレベル 16 以降（HRLHLHPDF90C、書き方 5）と GnuCOBOL で使えます。`BEFORE` と `AFTER` を末尾から数える RM/COBOL 12 のものは使えません。Micro Focus では、マニュアルが禁じる書き方は受け付けない：集団項目への `STRING`、テキストに対して小さすぎる `POINTER`、`DELIMITED BY` のない `DELIMITER IN` と `COUNT IN`。IBM、ISO 1985、RM/COBOL では、それぞれのページが禁じる書き方は受け付けない。ISO 1985 と RM/COBOL では、項目の一部を `STRING` の受け取り側や `UNSTRING` の送り出し側にできない（[直し方](../../using/strings-functions.md)）。関数の `UNSTRING` は Micro Focus、IBM、ISO 1985、GnuCOBOL、どの `USAGE` の数への `UNSTRING` も Micro Focus と GnuCOBOL で使える。Micro Focus と IBM では、記憶域を共有する作用対象をデフォルトで拒否する。マニュアルが結果は定義されないとしているため（`URR061`、HRLHLHDPF60RU031。`MOVE`、算術、`INITIALIZE`、`INTO`、`FROM` も同じ。IBM のみ、どちらも変えない `INSPECT TALLYING` の被検査項目が `BEFORE` または `AFTER` の後ろのテキスト（identifier-4）と記憶域を共有する場合も対象です（Enterprise COBOL 6.4 Language Reference の 387 ページ）。[続くもの](../../using/overlapping-operands.md)） |
| `SEARCH`、`SEARCH ALL` | ✔ 文のない `WHEN`、および出現数を持つ項目を `VARYING` するものは不可 |
| `DISPLAY` | ✔ Micro Focus では、符号付きの `COMP-X` は不可。[メインフレームの指令と、4.0 より前のその方言](../../using/numbers.md#メインフレームの指令と-comp-3)では、符号付きの `COMP-3` も不可（`UDT078`） |
| `CALL`、`CANCEL`、入れ子プログラム、`LOCAL-STORAGE` | ✔ 与えられたソース間で。その他は `--input` の記述どおり。値のない項目を使うと警告する（[値のない LOCAL-STORAGE](../../using/other-results.md#local-storage-without-a-value)） |
| 最初のプログラムのパラメータ | ✔ `--input` の記述どおり。`PARM` としても |
| Micro Focus の `ENTRY` | ◐ 一番外側のプログラムの中で、そのプログラム自体が呼ばれた後に。`USING` 付きも可。見出しと違う呼び出し規則のもの、前の文から制御が来るときはサポートしません。[mfunit.md](../../execution/mfunit.md#entry) を参照 |
| `CALL` および `PROCEDURE DIVISION` の見出しでの `BY VALUE` と `RETURNING`、`OMITTED` | ◐ [後述](#by-value-と-returning)を参照 |
| 省略引数条件 `IS OMITTED` | ◐ Micro Focus と GnuCOBOL の規則で。[前述](#the-omitted-argument-condition)を参照 |
| Micro Focus の INSTANCE OF 条件 `IS INSTANCE OF` | ◐ COBOL で書かれたクラスとクラスライブラリのクラス。[oo-micro-focus.md](oo-micro-focus.md#the-instance-of-condition) を参照 |
| 順ファイルと `LINE SEQUENTIAL` ファイル、長さの異なるレコード、`FILE STATUS` | ✔ Micro Focus では、そのマニュアルが記述するヘッダ付きで。ただしファイルの作成時刻は除く。短いレコードはヘッダ込みで 8 バイトを占める（こちらの解釈による）。ディスクがいっぱいのとき、各 `WRITE` が 00 でも `CLOSE` は失敗することがある：[知らせ方](#a-full-disk-and-sequential-files) |
| 副キーを持つ索引ファイル | ✔ 順ファイルとして保持する；他の製品のものは読めない |
| 相対ファイル | ✔ GnuCOBOL と同じ形で保持する |
| ファイルの `SORT` と `MERGE`、`RELEASE`、`RETURN` | ✔ `RECORD VARYING DEPENDING ON` のある `SD` も使える（HRLHLHPDF40I。GnuCOBOL を除く）。GnuCOBOL を除き、宣言部分や `SORT`、`MERGE` の手続きの中には書けず、`MERGE` に同じファイルを 2 回書くこともできない（[影響を受けるプログラム](../../using/sort-files.md)） |
| 表の `SORT` | ✔ |
| `SORT-RETURN` | ✔ IBM では、何が起こるかマニュアルが示していない場合に 16 が入っているときは不可 |
| プログラム、`SORT`、`MERGE` の `COLLATING SEQUENCE` | ✔ `EBCDIC` は不可、索引ファイルについても不可 |
| `LINAGE`、`LINAGE-COUNTER`、`END-OF-PAGE` 付きの `WRITE` | ✔ `EXTERNAL` ファイルは不可。そのようなファイルを読むことも、プログラムが `LINAGE-COUNTER` を変えることもできない |
| `RECORD CONTAINS`。レコードと異なる長さのものと、数字の代わりに定数を書いたものも | ✔ |
| `RECORD DELIMITER`、`PADDING CHARACTER`、`VALUE OF`、`LABEL RECORDS` | ✔ Micro Focus 4.0 以降の `RECORD DELIMITER` が別の種類のファイルを示すと拒否：[`UFI053`](../../using/record-delimiter.md) |
| `VALUE OF FILE-ID` | ✔ Micro Focus では[ファイルの名前を決める](../../using/file-id.md)。RM/COBOL では `ASSIGN` に装置だけがある場合に限る。ほかの方言では `ASSIGN` の名前が有効。名前のない `ASSIGN TO PRINTER` との併用は不可 |
| `CODE-SET` | ✔ ASCII の文字を持つアルファベットについてのみ |
| `SAME RECORD AREA` | ✔ |
| `LOCK`、`REEL`、`UNIT`、`NO REWIND` 付きの `CLOSE`、`NO REWIND` 付きの `OPEN` | ✔ テープはないので、`REEL` と `UNIT` はファイルを開いたままにし、`FILE STATUS` は 07 になる |
| `OPTIONAL` ファイル | ✔ |
| スイッチ：`UPSI-0` から `UPSI-7`、GnuCOBOL では `SWITCH-0` から `SWITCH-36` も | ✔ 最初はオフ、または `--switches` か `--input` の指定どおり |
| `DISPLAY`、`ACCEPT`、`ADVANCING` のための `SPECIAL-NAMES` の装置名 | ✔ `SYSPUNCH` は不可。`ADVANCING` では、IBM についてここでは次ページへの `C01` と同じ行への `CSP` だけを持つ。その他はプリンタに依存するため。GnuCOBOL ではすべて次ページへ進む。Micro Focus では `C01` から `C12`、`S01` から `S05`、`CSP` が `AFTER ADVANCING 1 LINE` として働く |
| 連結式（`&`） | ◐ Micro Focus と GnuCOBOL で、定数とレベル 78 の定数の連結式：それらの値を順につないだ 1 つの定数で、表意定数はほかの作用対象と同じ字類の 1 文字です。英数字と各国の定数を混ぜたもの、数値や `ALL` 付きの表意定数を含むもの、Micro Focus では 160 文字を超えるものは不可（HRLHLHCLANU014F006。cobc 3.2 は `-std=mf` でもそれより長いものを受け付けます）。ほかの作用対象を持つものはマネージド COBOL のもので、理由を示して拒否します：文字列でない作用対象は `ToString` または `toString` で変換されます（Visual COBOL 8.0 の GUID-CF8F85BD。そう述べるのはこの版だけ）が、それが `PIC X` の項目（末尾の空白を含むかどうか）や数値に何を与えるかは、Visual COBOL と Enterprise Developer 3.0 から 11.0 のどの言語リファレンスも述べていません。それより古いマニュアルには定数のものしかありません。構文解析し、その中の名前は検査します |
| `SPECIAL-NAMES` の `CLASS` | ✔ 文字は ASCII のもので、その番号も同様 |
| `SPECIAL-NAMES` の `NUMERIC SIGN` | ✔ 自身にも属する集団にも `SIGN` 句がない項目に対して。cobc 3.2 は `TRAILING SEPARATE` だけを受け付けます。GnuCOBOL でもほかの形は拒否しません |
| `READ PREVIOUS` | ✔ [Micro Focus](#micro-focus-の-read-previous) の相対ファイルと索引ファイル、GnuCOBOL の索引ファイル（上述を参照） |
| `LOCK MODE`、`SHARING`、`UNLOCK` とロックの句 | ◐ GnuCOBOL では何もしない。Micro Focus では、1 度だけ開いているファイルについて（[LOCK MODE と SHARING](#micro-focus-の-lock-mode-と-sharing)）と、1 つの実行単位の相対ファイルと索引ファイルの間で（[レコードのロック](#micro-focus-のレコードのロック)） |
| デバッグ行、`USE FOR DEBUGGING`、`DEBUG-ITEM` | ✔ IBM ではそのマニュアルのとおり手続きについてのみ。GnuCOBOL と規格では項目とファイルについても。ただし cobc が項目を除外する場合は除く：`STRING`、`UNSTRING`、`INSPECT`、`ACCEPT`、`CALL`、`INTO`、`ADD` または `SUBTRACT CORRESPONDING` が変更するもの（`ALL REFERENCES` の場合を除く）；およびそれがある場合の `INTO`、`FROM`、`RELEASE`、`SORT` のキー、`UNTIL` 以外の `PERFORM` の句。項目の一部、および他の宣言部分の中でも不可 |
| ファイルのエラーに対する宣言部分：`USE AFTER ERROR` | ✔ `SORT` と `MERGE` の `USING` と `GIVING` のファイルにも使う（HRLHLHPDFC04、HRLHLHPDFA01、Enterprise COBOL 6.4 Language Reference p. 453、X3.23-1985 XI-11 と XI-19）。GnuCOBOL は除く。Micro Focus では、手続きが戻った後、`OPEN` や `CLOSE` の失敗なら `SORT` は先へ進み、`SORT-RETURN` が 16 なら次のレコードまでで終わる（次のレコードがもうないときは既定で拒否、`UFI060`）。`WRITE` がファイルの境界を越えたときはどちらも先へ進む。ほかは既定で拒否する（`UFI043`）。ほかの方言では、そこで実行が終わる。IBM で `SORT-RETURN` が 16 なら、終わるのは `SORT`（[SORT](../../using/sort-files.md)）。開いているファイルを別のモードで `OPEN` し、2 つのモードのそれぞれに `USE` があるときも、既定で拒否する（`UFI044`）。`INPUT`、`OUTPUT`、`I-O`、`EXTEND` に対するものは、そのモードで開いている、または開こうとしているファイルのためのもので、別の `USE` が名指すファイルには使われない（X3.23-1985、VII-51）。GnuCOBOL では `CLOSE` の後も使われる。文のあるプログラムが先で、次にそれを囲む各プログラムの `GLOBAL` のもの（X-34） |
| 報告書：`REPORT SECTION`、`INITIATE`、`GENERATE`、`TERMINATE`、`SUPPRESS`、`USE BEFORE REPORTING` | ✔ COBOL 85 のもの。`CODE`、`GLOBAL`、および後の規格にあるもの、たとえば `PRESENT WHEN`、`OCCURS`、複数の列、`SOURCE` の式は不可。プログラムは `LINE-COUNTER` を変えられない。[レポート名を書いた `GENERATE`](../../using/report-totals.md) では DETAIL は一つまでです（IBM と GnuCOBOL を除く）。集団と `SUM` のある項目は[レポート名で修飾できます](../../using/report-totals.md#二つのレポートに同じ名前がある場合)（GnuCOBOL を除く）。GnuCOBOL ではそれより少ない。上述を参照 |
| その他の宣言部分、宣言部分から外への `GO TO` | ✘ |
| 標準入力、日付、時刻からの `ACCEPT` | ✔ `--input` の記述どおりにも。IBM と規格では、80 文字を超える項目は 80 文字のレコードとして複数行を受け取る。ただし `FROM CONSOLE` は除く |
| 画面に対する `ACCEPT` と `DISPLAY`、`SCREEN SECTION` | ◐ Micro Focus（ACUCOBOL-GT のウィンドウ構文を含む）と GnuCOBOL について。[Micro Focus](screens.md#micro-focus-の画面) と [GnuCOBOL](screens.md#gnucobol-の画面) を参照 |
| コマンドラインと環境に対する `ACCEPT` と `DISPLAY` | ✔ GnuCOBOL と Micro Focus について。[上述](#コマンドラインと環境)を参照 |
| 通信モジュール：`CD`、`RECEIVE`、`SEND`、`ENABLE`、`DISABLE`、`PURGE`、`ACCEPT MESSAGE COUNT` | ✔ COBOL 85 規格について。GnuCOBOL でも同じように（cobc 3.2 はそれらに何もしない）；✔ レベル 12 までの Micro Focus（1985 年の部分は `COMS85` 付き）；✘ IBM（持っていない）；✘ Hitachi（その `CD` は OpenTP1 のデータコミュニケーション機能、3021-3-605-60 8 章）と Fujitsu（B1WD-3304-05ENZ0 2 章）も持っていない。[communication.md](../../execution/communication.md) を参照 |
| COBOL 85 のすべての組込み関数 | ✔ |
| `ABS`、`BIT-OF`、`BIT-TO-CHAR`、`BYTE-LENGTH`、`COMBINED-DATETIME`、`CONCATENATE`、`DATE-TO-YYYYMMDD`、`DAY-TO-YYYYDDD`、`DISPLAY-OF`、`E`、`EXP`、`EXP10`、`FORMATTED-CURRENT-DATE`、`FORMATTED-DATE`、`FORMATTED-DATETIME`、`FORMATTED-TIME`、`FRACTION-PART`、`HEX-OF`、`HEX-TO-CHAR`、`HIGHEST-ALGEBRAIC`、`INTEGER-OF-FORMATTED-DATE`、`LOWEST-ALGEBRAIC`、`NATIONAL-OF`、`NUMVAL-F`、`PI`、`SECONDS-FROM-FORMATTED-TIME`、`SECONDS-PAST-MIDNIGHT`、`SIGN`、`STORED-CHAR-LENGTH`、`SUBSTITUTE`、`SUBSTITUTE-CASE`、`TEST-DATE-YYYYMMDD`、`TEST-DAY-YYYYDDD`、`TEST-FORMATTED-DATETIME`、`TEST-NUMVAL`、`TEST-NUMVAL-C`、`TEST-NUMVAL-F`、`TRIM`、`YEAR-TO-YYYY` | ✔ 有効でない日付、時刻、数字に対しては、GnuCOBOL が空白や 0 を返すところで、プログラムはエラーで終了する |
| `SUM(T(ALL))` のような、任意個の引数を取る関数に対する添字 `ALL` | ✔ cobc 3.2 は持っていないが、`--dialect GC` でも |
| 数値を返す関数の `DISPLAY` | ✔ GnuCOBOL について；IBM のマニュアルにはない |
| その他の組込み関数 | ✘ |
| `DISPLAY`、`COMP`、`COMP-3`、`COMP-5`、編集項目 | ✔ |
| Micro Focus の `BINARY (n)`、`COMP-5 (n)` など、n バイトのもの。`IBMCOMP` では次の語のバイト数（2、4、8、16） | ◐ そのバイトが PICTURE のすべての値を保持できる場合は、ほかの 2 進項目と同じ；バイトがそれより少ない場合、収まらない数がどうなるかはどのページにもない（HRLHLHPDF40Q）；バイト数のある集団項目の中のテキスト項目（英字、英数字、編集項目）は `DISPLAY` |
| Micro Focus の式を持つレベル 78 定数 | ◐ 整数と、前に記述した定数。外側のプログラムの `GLOBAL` の定数も使える（同じ名前の定数がこのプログラムの後ろにあれば [UDT077](../../unspecified-behaviour.md#登録済みの点)）。左から右へ計算し、`LEVEL78-PREC` があれば算術式の順序で計算する（[options.md](options.md#level78-prec)）。11.0 からは `**`、`B-AND`、`B-OR`、`B-XOR` も使えるが、`B-NOT` は使えない。ほかに `OCCURS` のない項目（集団項目は次の項目で完結してから。[ガイド](../../using/data-descriptions.md#集団項目の長さ)）または定数の `LENGTH OF` と `SIZE OF`（定数の後の `PICTURE` が必要とする所でも計算する。`PIC X(L)` など、その項目がそこで完結している場合。テスト `length_of_an_item_in_a_picture_hrlhlhpdf40r`）、および `LINKAGE SECTION` または `EXTERNAL` レコードの項目の `NEXT` と `START OF`。そのときはそのレベル 01 項目から数える（HRLHLHPDF40R、HRLHLHEXAM0B）。それ以外では `DATA DIVISION` の先頭から数えるが、そのレコードがどこにあるかは書かれていないので、同じレコードの中の 2 つのそうしたオフセットの差だけを計算する。`NEXT - START OF R` などで、レコード自体の配置は決まっているからである（Personal COBOL 1.1 の `widget.cbl`）；`OCCURS` を持つ項目の `LENGTH OF` が 1 回分の長さかどうかも書かれていない。これらは定数を使う箇所（PICTURE、OCCURS、VALUE 句も含む）で登録簿の点 UDT047 と UDT048 として拒否される（テスト `constants_with_offsets_outside_linkage_and_lengths_of_tables_are_points_udt047_udt048_hrlhlhpdf40r`）。`DATE-COMPILED` はコンパイルを開始した日付で、YYYYMMDD 形式（5.0 から 11.0 の HRLHLHPDF40R）。ここでは解析の日付で、`run`、`java`、コンパイラーはまず解析を行う。環境変数 `SOURCE_DATE_EPOCH`（1970 年からの秒数、UTC）が設定されていればその日付。索引キャッシュはそれを使う単位をその日付も含めたキーで保つ（テスト `date_compiled_in_a_constant_hrlhlhpdf40r`）。3.0、4.0、2.3 Update 2 のページにはないので、厳密モードは 5.0 より前ではこれを報告する（テスト `micro_focus_date_compiled_in_a_constant_from_5_0_hrlhlhpdf40r`） |
| Micro Focus の算術式の `B-AND`、`B-OR`、`B-XOR`、`B-EXOR`、`B-NOT` | ◐ 符号のない 8 バイトまでの `COMP-5` と `COMP-X` の項目と数字定数。ほかの作用対象は、ページが許していないか、ビットを述べるページがないので拒否する（[ガイド](../../using/bitwise.md)）。`ARITHMETIC"OSVS"` では拒否する |
| `COMP-1`、`COMP-2` | ✔ ただし関数が整数を必要とする場所、`REMAINDER`、GnuCOBOL での `ROUNDED` は不可 |
| 国別項目、`PIC N` | ◐ IBM についてのみ。[上述](#プログラムの実行)を参照。Micro Focus では理由とともに拒否。[そこ](national-dbcs.md#micro-focus-の国別項目と-dbcs-項目)を参照。他の方言では必要なオプションを挙げるか、その項目がないことを述べて拒否。[そこ](#他の方言の国別項目と-dbcs-項目)を参照 |
| DBCS 項目、`PIC G` | ◐ IBM ではコードページに依存しないものだけ。Micro Focus では指令 `DBCS` のもと、ソースのコードページ（Shift_JIS または EUC-JP）で実行。拒否するものは[そこ](national-dbcs.md#micro-focus-の国別項目と-dbcs-項目)を参照 |
| `PIC U` | ✘ 三つの形のページを挙げて拒否（IBM：常に UTF-8。[そこ](#他の方言の国別項目と-dbcs-項目)を参照）。Micro Focus は 6.0（レベル 21）からそのページを挙げて拒否し、それより前はその版にないものとして拒否。[そこ](national-dbcs.md#utf-8-items-of-micro-focus)を参照 |
| `PIC X` と `PIC U` の `DYNAMIC LENGTH` | ✘ すべての方言でページを挙げて拒否：この項目の長さは実行時にゼロから `LIMIT` まで変わり、それを含む集団項目も同じです（IBM：Enterprise COBOL 6.4 Language Reference、pp. 177、195–196；Micro Focus：Visual COBOL 7.0 から 12.0 の GUID-281996F7；Hitachi：COBOL2002 言語 拡張仕様編 3021-3-605-60、22.5.1、p. 435；その他：ISO/IEC 1989:2014、13.18.19）。レイアウトはなく、`check` は `check.layout.length` を報告します。cobc 3.2 にはこの句がありません（どの `-std` でも構文エラー）。テスト：`crates/cobaltite-interp/tests/dynamic_length.rs` |
| Micro Focus で連絡節の項目を越える `L(1:N)` | ✔ 引数のレベル 01 の終わりまで、またはそのアドレスの記憶域の終わりまで。`SSRANGE"2"` か `"3"` では項目の終わりまで（[影響を受けるプログラム](../../using/directives.md#ssrange)）。Java では、呼ばれるプログラムを呼び出し側と一緒に変換したときだけ |
| ポインタ、`ADDRESS OF`、`ALLOCATE`、`FREE`、`BASED` | ◐ [上述](#ポインタ)を参照 |
| Micro Focus の添え字、`BOUND`、`NOBOUND`、`BOUNDOPT` | ✔ 表全体で検査するか、レコードやパラメーターの終わりまで（[影響を受けるプログラム](../../using/table-bounds.md)）。Java は、`BOUND` で表が Java の配列のときと、関数の中で `ALL` と並ぶときは未対応 |
| 集団項目の終わりにある `OCCURS DEPENDING ON` | ✔ 値は `OCCURS` の最初の数から 2 番目の数まで。Micro Focus は `1 TO` で 0 も、GnuCOBOL は 0 からのどの値も使える。それ以外の値では実行が終わる。0 以上の小さい値は受け入れられる（`URR060`）（[影響を受けるプログラム](../../using/occurs-count.md)）。`LINKAGE SECTION` の外の表で、その個数がその表を持つ集団項目であるものは、どの文も使わなくても実行前に拒否します：`A is not an integer`（HRLHLHPDF40F） |
| 後に何かが続く、または表の中にある `OCCURS DEPENDING ON` | ✔ IBM について：後にあるものは出現数とともに移動し、出現の長さはその中にあるものの長さになる。GnuCOBOL の `-std=ibm` では後に何かが続く場合だけで、レコードに `REDEFINES` がある場合は不可（cobc 3.2 がその場合に項目を見つけないため）。`NOODOSLIDE` の Micro Focus では、レコードの中で表の後に何かが続くと、その表を持つどの集団項目もすべての反復を持ち（HRLHLHPDF40F、[影響を受けるプログラム](../../using/occurs-count.md)）、別の可変長の表の中にある可変長の表には `ODOSLIDE` が要る。その他については不可：cobc は `-std=default` ではこれを拒否し、`-std=mf` では一貫していない。レコードに `SYNCHRONIZED` の 2 進項目もある場合、`RENAMES` の中、ファイルのキーとして、報告書の中、添字 `ALL` を伴う場合は不可。そのような項目の `INITIALIZE` は IBM ではエラー。個数が外側の表の同じ要素の中にある表は、文が使うと実行前に拒否します（Micro Focus では `ODOSLIDE` のとき）：`N cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON`（Enterprise COBOL 6.4 Language Reference、PDF 233 ページ；HRLHLHPDF40F）。IBM と RM ではどの表の要素も個数にできず、GnuCOBOL では添字の付いた要素を個数にできません：`N(2) cannot have a number of occurrences, as it is an element of a table`（RM/COBOL 12 Language Reference、メッセージ 0438、PDF 527 ページ）。cobc 3.2 は `-std=ibm`、`mf`、`rm` で、同じ要素の中にある添字のない個数を受け入れます。Cobaltite はまだです |
| `OCCURS UNBOUNDED` | ◐ Micro Focus の 3.0 以降（HRLHLHPDF40F）、IBM の 5.1 以降（Enterprise COBOL 6.5 Language Reference、pp. 208–210）、GnuCOBOL（実測）について、`run`、`compile`、`java` で（[ガイド](../../using/occurs-unbounded.md)）：`LINKAGE SECTION` の中で、パラメータとして、または `SET ADDRESS OF` による。記憶域は引数またはそのアドレスのもので、それを越えると実行が終わる。ページのとおり、`BY CONTENT`、`RETURNING` の後、`ALLOCATE`、`JSON PARSE` では使えず、`LENGTH`（IBM では `BYTE-LENGTH` も）以外の関数の引数にもできない。まだできないので拒否するもの：別の表の中にあるこのような表、その集団の `INITIALIZE` と `XML PARSE`。Java ではさらに、一つのレコードの中の二つのこのような表、この表の `SORT`、文字の関数の添字 `ALL`、`SSRANGE"3"` で長さが 0 になり得る部分参照、メソッド、`INVOKE`。Micro Focus では表の後に何かがあれば `ODOSLIDE` が必要で、反復回数を中に持つ集団は、`URR069` の点を受け入れたときだけ受取り側にできる。最大の長さになるはずだが、それがないため（[`types.unbounded-receiver`](../../execution/semantic-rules.md)） |
| `GLOBAL` のデータ、ファイル、宣言部分 | ✔ |
| `EXTERNAL` データ | ✔ IBM と Micro Focus では `VALUE` 付きは不可。より長いレコードによる `REDEFINES` は Micro Focus だけ |
| `EXTERNAL` ファイル | ✔ すべてのプログラムが同じように記述し（[パスの共有のしかた](#1-つのパスで開いた-2-つの-micro-focus-ファイル)は違っていてもかまいません）、その名前、キー、長さを持つ項目も `EXTERNAL` である場合 |
| `EXEC SQL`。`PREPARE`、`EXECUTE`、カーソルも | ◐ `--input` 付きでのみ。それが[返すもの](../../using/input/sql.md#sql)を持つ。Db2 の `FINAL TABLE (INSERT ...)` からの `SELECT` も実行し、内側のホスト変数を渡す（SQL Reference SC27-8859-02、1055 ページ） |
| 複数行の、または次の行以外の `FETCH`、複数行の `INSERT`、`UPDATE`、`DELETE`、ホスト変数としての表 | ◐ [`--input` 付きで](../../using/input/sql.md#複数の行と次でない行) |
| `DESCRIBE`、`PREPARE ... INTO` | ◐ Db2 の `SQLDA` について。`INPUT` とラベルは不可 |
| 記述子付きの `OPEN`、`FETCH`、`EXECUTE` | ◐ ポインタを伴う Db2 の `SQLDA` について。`SQLTYPE` 448、452、454、456、480、484、492、496、500、504。OpenESQL では COMP の項目に 8192、COMP の標識変数に 4096 を足したものも可（[バイト順](../../using/input/openesql.md#sqlda-order-of-bytes)、点 `USQ142` と `USQ143`）。448 と 456 の長さは Server Express 2.0 から COMP-5 で、それより前と 8192 を付けたときは点 `USQ143`。ホスト変数配列は `FETCH` の行セットと `FOR n ROWS` 付きの `EXECUTE` で可。コンパイルしたプログラムは IBM の 480（16 進）を拒否する |
| プロシージャの結果セット | ✘ |
| `EXEC CICS` | ◐ `--input` 付きでのみ；[一般的なコマンド](../../execution/cics.md#コマンド)。`START` が開始するタスクは一つずつ、Cobaltite 独自の順序で実行される。API リファレンスが順序を CICS に任せているため。記述のリモートシステムの `SYSID` を持つファイルとキューのコマンドは、そのシステムのファイルとキューにシップされる。そこへの `START` は書き出されるだけで、`LINK` と `CANCEL` は拒否される（[機能シップ](../../execution/cics.md#function-shipping)）。コンテナは IANA の名前か CCSID のコードページと `CONVERTST(NOCONVERT)` を受け付け、CCSID が変わるデータは拒否される。ただし UTF-16 の CCSID 1200、1201、1202 の間は変換する（[コンテナの変換](../../execution/cics.md#conversion-of-containers)）。`CHARSET"EBCDIC"` では、文字が名前と CICS の設定するテキストだけのコマンドだけを EIB を EBCDIC にして実行し、記述だけが伝えるプログラムへの `LINK` と `XCTL` も実行して、その値を EBCDIC に変換して入れます。残りは拒否します（[CHARSET"EBCDIC"](../../execution/cics.md#charsetebcdic)） |
| `EXEC DLI`、`CALL 'CBLTDLI'`、`CALL 'AIBTDLI'` | ◐ `--input` 付きでのみ。それが PCB、データベース、メッセージを持つ；[一般的な呼び出しとコマンド](../../execution/dli.md#呼び出しとコマンド) |
| `JSON GENERATE`、`XML GENERATE` | ◐ IBM、Micro Focus、GnuCOBOL について。[XML と JSON](#xml-と-json) を参照 |
| `JSON PARSE`、`XML PARSE` | ◐ IBM と Micro Focus について；cobc 3.2 は持っていない |
| オブジェクト指向 COBOL：クラス、メソッド、`INVOKE`、オブジェクト参照 | ◐ IBM について、COBOL で書かれたクラスの。[上述](#ibm-のオブジェクト指向-cobol)を参照。Micro Focus について、COBOL で書かれたクラス（クラス拡張も）とクラスライブラリの Base、Behavior、CharacterArray、ByteArray、Dictionary、IdentityDictionary、SystemDictionary、SymbolTable、CobolComp5Association、Bag、Array、OrderedCollection、SortedCollection、ValueSet、IdentitySet、COBOLComp5、SignedCobolComp5、cobolcompx、cobolpicx、CobolPicX32、PicXToObject、Callback、entryCallback、ExceptionManager、Filename、event の一部の、Server Express 2.0 による。[上述](oo-micro-focus.md#micro-focus-のオブジェクト指向-cobol)を参照 |
| `RECURSIVE` | ✔ IBM について。ただしポインタを伴うものは不可。Micro Focus では `LOCAL-STORAGE SECTION` を持つプログラムは再帰的であり、その中のプログラムも同様。`RECURSIVE` を持ち、その節を持たないプログラムは拒否する。マニュアルが、それは再帰的であるとも、`LOCAL-STORAGE SECTION` を持つプログラムだけが再び呼び出せるとも述べているため（HRLHLHPDFX02、HRLHLHPDF306） |
