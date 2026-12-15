# GnuCOBOL のレコード配置

> これは英語の `docs/gnucobol-layout.md` の翻訳です。正となるのは英語版です。コミット `50744e7` から翻訳しました。英語版：[gnucobol-layout.md](../gnucobol-layout.md)

cobc 3.2 が、デフォルトの構成（`-std=default`）、64 ビットでレコードをどう配置するかを示します。 `--dialect GC` はこれに従います：大きさは [GC.toml](../../crates/cobaltite-rules/rules/GC.toml) に、オフセットは [layout.rs](../../crates/cobaltite-semantics/src/layout.rs) にあります。

## 規則

- `COMP`、`BINARY`、`COMP-4`、`COMP-5`：1、2、4、8 バイトのうち、桁を収める最も少ないもの。
- `COMP-X`、`COMP-N`：桁を収める最も少ないバイト数。3、5、6、7 もありえます。
- `COMP-6`：1バイトに2桁、符号なし。
- `PIC X(n)` の `COMP-5`（n は 8 まで）：2、4、7、9、12、14、16、18 桁の数値と同じです。そのため `PIC X(3) COMP-5` は 4 バイトを占めます。
- `COMP-9` は `COMP-1` と同じで、`COMP-10` と `COMP-15` は `COMP-2` と同じです。
- 文字のリテラルを `VALUE` に持つデータ項目には PICTURE が要りません。
- `PIC LX(10) DEPENDING ON N` は、`N` が何であっても 10 バイトを占めます。
- `INDEX` は 4 バイト、`POINTER` と `PROGRAM-POINTER` は 8 バイトを占めます。
- `PIC 1` は、`DISPLAY` では1桁につき1バイトを占めます。`USAGE BIT` では桁が詰めて格納されますが、各データ項目はそれぞれ自分のバイトから始まります。
- 集団項目の `SYNCHRONIZED` は無視されます。その中のデータ項目はそれを継承しません。
- 遊びバイトは、データ項目の直前、その集団項目の内側に置かれます。表の要素は、最後のデータ項目の位置で埋められ、そのデータ項目は要素の終わりに移ります。
- `SIGNED-LONG`、`UNSIGNED-LONG`、`BINARY-C-LONG` は C の `long` で、 64 ビット Windows では 4 バイト、64 ビット Linux では 8 バイトです。`GC` だけではこれらは不確かとして報告されます。`--rules GC,GC-LP64` はそれらに、Linux と macOS と同じく 8 バイトを与え、 `GC,GC-LLP64` は、Windows と同じく 4 バイトを与えます。Linux x86-64 と Windows 上の MSYS2 の cobc 3.2 で測定しました：その場合、`SYNCHRONIZED` 付きでも、それぞれ `BINARY-DOUBLE` と `BINARY-LONG` と同じです。

cobc のソースだけでは判断できません：そこから読み取った規則は、測定するまで、`PIC 1`、`long` のデータ項目、集団項目の `SYNCHRONIZED` について誤っていました。

## コンパイラとの比較

[compare_layouts.rs](../../crates/cobaltite-semantics/examples/compare_layouts.rs) は、ランダムなレコードをコンパイルして実行し、そのデータ項目の位置を比較します：

    cargo run --release -p cobaltite-semantics --example compare_layouts -- \
        --cobc <path of cobc> --seed 77 --programs 25

Windows では、cobc を自身のシェルから起動しない場合、`COB_CONFIG_DIR`（そのインストールのフォルダ `share/gnucobol/config`）が必要です。12,266 個のデータ項目で違いはありませんでした。

## OCCURS DEPENDING ON

さらに 11,509 個のデータ項目を、`-std=default`、`ibm`、`mf` で比較しました。そのとき、レコードの3分の1はそのような表で終わるようにしました。すべてあるべき場所にありました。しかし cobc 3.2 には、これらのレコードの長さに誤りがあり、私たちはそれに従いません：

- `-std=default` と `ibm` では、レコード中のデータ項目の長さを合計します。そのため表の前の遊びバイトが長さから抜け落ち、`REDEFINES` を持つデータ項目は二重に数えられます。そのようなレコードの `DISPLAY` はその後ろにあるバイトを表示し、`MOVE ALL` はそれらを上書きします。
- `-std=ibm` では、表の後のデータ項目の場所も同じ方法で求めます。そのため、そこにある `REDEFINES` を持つデータ項目は、それが再定義するデータ項目の後ろに来ます。

そのため、`REDEFINES` を持つレコードで表の後にデータ項目が続くプログラムは、これらの規則では実行しません。表の中に `OCCURS DEPENDING ON` を持つ表があるプログラムも同様です：`-std=ibm` では、cobc は出現を、それより前の出現にありうるものすべてを含めた場所に見つけますが、出現の中のデータ項目は、実際にある数だけを含めた場所に見つけます。

もう一つの違いは、`-std=ibm` では、数を中に持つ集団項目も、何かが転記されるとき、その数が示すだけの長さしか持たないことです。IBM のマニュアルは、レコードの中でその後に何かが続かない限り、それは収める余地のあるすべてを受け取ると述べています。

それ以外では、`-std=ibm` では、IBM のコンパイラと同じく、表の後のデータ項目は出現数とともに移動します。 `-std=mf` では、それらはすべての出現のための領域の後ろにとどまります。これは Micro Focus がデフォルトで行うことですが、そのような表を中に持つ集団項目の後では移動します。`-std=default` では、表の後には何も置けません。
