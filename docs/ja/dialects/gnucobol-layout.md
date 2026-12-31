# GnuCOBOL のレコード配置

この文書は英語版 [`docs/dialects/gnucobol-layout.md`](../../dialects/gnucobol-layout.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `5bec3e5e` です。

GnuCOBOL 3.2 がレコードをどう配置するかを示します。`--dialect GC` はこれに従います。

関連：[semantic-rules](../execution/semantic-rules.md) · [typedef](typedef.md) · [compatibility](compatibility/README.md) · [文書の目次](../README.md#文書の目次)

cobc 3.2 が、デフォルトの構成（`-std=default`）、64 ビットでレコードをどう配置するかを示します。`--dialect GC` はこれに従います：大きさは [GC.toml](../../../crates/cobaltite-rules/rules/GC.toml) に、オフセットは [layout.rs](../../../crates/cobaltite-semantics/src/layout.rs) にあります。

- 直下にレベル 88 がある `PIC X(n) COMP-5` の項目は文字のままです。`MOVE 5` は `5 `（X"3520"）を格納し、`ADD` は拒否され、レベル 88 の `VALUE` は正しく動きます（cobc 3.2 で実測）。
## 規則

- `COMP`、`BINARY`、`COMP-4`、`COMP-5`：1、2、4、8 バイトのうち、桁を収める最も少ないもの。
- `COMP-X`、`COMP-N`：桁を収める最も少ないバイト数。3、5、6、7 もありえます。
- `COMP-6`：1 バイトに 2 桁、符号なし。
- `PIC X(n)` の `COMP-5`（n は 8 まで）：2、4、7、9、12、14、16、18 桁の数値と同じです。そのため `PIC X(3) COMP-5` は 4 バイトを占めます。
- `COMP-9` は `COMP-1` と同じで、`COMP-10` と `COMP-15` は `COMP-2` と同じです。
- 文字のリテラルを `VALUE` に持つデータ項目には PICTURE が要りません。
- `PIC LX(10) DEPENDING ON N` は、`N` が何であっても 10 バイトを占めます。
- `INDEX` は 4 バイト、`POINTER` と `PROGRAM-POINTER` は 8 バイトを占めます。
- `PIC 1` は、`DISPLAY` では 1 桁につき 1 バイトを占めます。`USAGE BIT` では桁が詰めて格納されますが、各データ項目はそれぞれ自分のバイトから始まります。
- 集団項目の `SYNCHRONIZED` は無視されます。その中のデータ項目はそれを継承しません。
- 遊びバイトは、データ項目の直前、その集団項目の内側に置かれます。表の要素は、最後のデータ項目の位置で埋められ、そのデータ項目は要素の終わりに移ります。
- `SIGNED-LONG`、`UNSIGNED-LONG`、`BINARY-C-LONG` は C の `long` で、64 ビット Windows では 4 バイト、64 ビット Linux では 8 バイトです。`GC` だけではこれらは不確かとして報告されます。`--rules GC,GC-LP64` はそれらに、Linux と macOS と同じく 8 バイトを与え、`GC,GC-LLP64` は、Windows と同じく 4 バイトを与えます。Linux x86-64 と Windows 上の MSYS2 の cobc 3.2 で測定しました：その場合、`SYNCHRONIZED` 付きでも、それぞれ `BINARY-DOUBLE` と `BINARY-LONG` と同じです。

cobc のソースだけでは判断できません：そこから読み取った規則は、測定するまで、`PIC 1`、`long` のデータ項目、集団項目の `SYNCHRONIZED` について誤っていました。

## コンパイラとの比較

[compare_layouts.rs](../../../crates/cobaltite-semantics/examples/compare_layouts.rs) は、ランダムなレコードをコンパイルして実行し、そのデータ項目の位置を比較します：

    cargo run --release -p cobaltite-semantics --example compare_layouts -- \
        --cobc <path of cobc> --seed 77 --programs 25

Windows では、cobc を自身のシェルから起動しない場合、`COB_CONFIG_DIR`（そのインストールのフォルダ `share/gnucobol/config`）が必要です。12,266 個のデータ項目で違いはありませんでした。

## OCCURS DEPENDING ON

さらに 11,509 個のデータ項目を、`-std=default`、`ibm`、`mf` で比較しました。そのとき、レコードの 3 分の 1 はそのような表で終わるようにしました。すべてあるべき場所にありました。しかし cobc 3.2 には、これらのレコードの長さに誤りがあり、私たちはそれに従いません：

- `-std=default` と `ibm` では、レコード中のデータ項目の長さを合計します。そのため表の前の遊びバイトが長さから抜け落ち、`REDEFINES` を持つデータ項目は二重に数えられます。そのようなレコードの `DISPLAY` はその後ろにあるバイトを表示し、`MOVE ALL` はそれらを上書きします。
- `-std=ibm` では、表の後のデータ項目の場所も同じ方法で求めます。そのため、そこにある `REDEFINES` を持つデータ項目は、それが再定義するデータ項目の後ろに来ます。

そのため、`REDEFINES` を持つレコードで表の後にデータ項目が続くプログラムは、これらの規則では実行しません。表の中に `OCCURS DEPENDING ON` を持つ表があるプログラムも同様です：`-std=ibm` では、cobc は出現を、それより前の出現にありうるものすべてを含めた場所に見つけますが、出現の中のデータ項目は、実際にある数だけを含めた場所に見つけます。

もう一つの違いは、`-std=ibm` では、数を中に持つ集団項目も、何かが転記されるとき、その数が示すだけの長さしか持たないことです。IBM のマニュアルは、レコードの中でその後に何かが続かない限り、それは収める余地のあるすべてを受け取ると述べています。

それ以外では、`-std=ibm` では、IBM のコンパイラと同じく、表の後のデータ項目は出現数とともに移動します。`-std=mf` では、それらはすべての出現のための領域の後ろにとどまります。これは Micro Focus がデフォルトで行うことですが、そのような表を中に持つ集団項目の後では移動します。`-std=default` では、表の後には何も置けません。

## その他の構成

cobc 3.2 のほかの `-std` も、同じ方法で、64 ビット、シード 77 と 4242、それぞれ 25 個のプログラムで測定し、その `-strict` の形も測定しました。次の規則では違いはありませんでした：

| `-std` | `--rules` | `-std=default` との違い |
| --- | --- | --- |
| `default`、`cobol2002`、`cobol2014`、`xopen` | `GC` | |
| `ibm` | `GC,GC+IBM` | `BINARY` と `COMP` は 2、4、8 バイトを占めます |
| `mf` | `GC,GC+MF` | 2 進項目は桁を収める最も少ないバイト数を占め、3、5、6、7 もありえます。`PIC X(n)` の `COMP-5` は n バイトを占めます。`SYNCHRONIZED` はどのデータ項目の前にも遊びバイトを置きません |
| `cobol85` | `GC,GC+COBOL85` | `SYNCHRONIZED` はどのデータ項目の前にも遊びバイトを置きません |
| `mvs`、`realia` | `GC,GC+MVS` | `BINARY` と `COMP` は 2、4、8 バイトを占めます |
| `bs2000` | `GC,GC+BS2000` | 配置は `mvs` と同じ。`COMP` は PICTURE に切られ、`PERFORM` は `-std=default` と同じく 1 個の数を共有して有効のまま残ります |
| `acu` | `GC,GC+ACU` | `COMP-1` は 2 バイトの 2 進項目です |
| `rm` | `GC,GC+RM` | 直前の二つの両方 |
| `gcos` | `GC,GC+GCOS` | 2、4、8 バイト、および用途を表すその語：`COMP` は `COMP-3`、`COMP-1` は `BINARY-SHORT`、`COMP-2` は `BINARY-LONG`、`COMP-5` と `COMP-8` は `PACKED-DECIMAL`、`COMP-9` は `FLOAT`、`COMP-10` は `FLOAT-LONG`、`COMP-15` は `FLOAT-EXTENDED` です |

プログラムは `GC,GC+MVS`、`GC,GC+BS2000` で実行され、`GC,GC+ACU` と `GC,GC+RM` でも実行されます。測っていないものは、プログラムが使うところで拒否されます：

- `run.accept`：どちらでも `ACCEPT` は画面に対して行われるため、コンソールと `SYSIN` からの `ACCEPT` は規則の名前とともに拒否されます。
- `GC,GC+ACU` では、`UPON` のない `DISPLAY` と `DISPLAY UPON CONSOLE` も拒否されます。これらも画面に出るからです（`acu-strict.conf` の `console-is-crt: yes`。探査プログラムは `-fno-console-is-crt` で実行しました）。`DISPLAY UPON SYSOUT` は実行されます。`-std=rm` は `console-is-crt: no` です。

その他にはまだ、すべてのプログラムが必要とする規則が欠けています。

レイアウトを測るために、このツールは `--std` を受け付け、それを独自の構成に入れて cobc に渡します：その構成はその `-std` の構成を取り込み、コンソールに書き出します。`acu` と `realia` は、そうしなければ `DISPLAY` を画面に表示するからです。データ項目の場所は `BINARY-DOUBLE UNSIGNED` と `ADDRESS OF` で求め、一部の構成が予約しない語には `-freserved` を使い、cobc がその `-std` でコンパイルしない用途は省きます。`cobol85` と `xopen` には `ADDRESS OF` がないので、これらでは `--words default` が cobc に `default` の予約語を与えます。それら自身の予約語は規格の別名しか持たないからです。`gcos` ではこれはできません。その語が用途の意味を変えるからです。パーサーは規則の語を受け取ります。

32 ビットは、そのための cobc がなかったので測定していません。

これらでプログラムがどう実行されるかは、その後 `cobaltite probe` のプログラム（`crates/cobaltite-rules/tests/probe/cobc-3.2-*.txt`）で測定しました。プログラムは `GC+MVS` で実行され、`bs2000` のプログラムは `GC+BS2000` で実行されます。ほかのものでは測定できなかった規則があるので、プログラムは拒否されます。それらの規則を必要なプログラムでだけ確かめることは、まだできません。
