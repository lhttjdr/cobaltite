# プログラムのコンパイル：その仕組み

この文書は英語版 [`docs/translation/native.md`](../../translation/native.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `2bf62d21` です。

`cobaltite compile` が LLVM でネイティブ プログラムをどう作るかを、それを変更する人向けに説明します。

関連：[java](java.md) · [compatibility](../dialects/compatibility/README.md) · [文書の目次](../README.md#文書の目次)

`cobaltite compile` は、LLVM を使って COBOL プログラムからネイティブプログラムを作ります。サポートされているものは [compatibility.md](../dialects/compatibility/README.md#プログラムのコンパイル) にあり、それ以外は拒否します。この文書は `crates/cobaltite-llvm` と `crates/cobaltite-native` を変更する人のためのものです。

## 使い方

    cobaltite compile PROG.cbl SUB.cbl --dialect IBM -o prog
    ./prog < input

プログラムは、同じソースに対して `cobaltite run` が行うのと同じことを行います：同じ出力、ファイル、メッセージ、終了コードです。

- ソースを読むための `cobaltite run` のオプション（`--dialect`、`--preprocess`、`-I`、`--project` など）と、プログラムが最初に持つスイッチを与える `--switches` を受け付けます。
- 最初のプログラムが主プログラムです。互いに呼び出すプログラムは一緒にコンパイルしなければなりません。
- まだコンパイルできないものは、文の位置とともに `not supported when compiling: …` として拒否し（エラーにし）、その場合は何も書き出しません。

### プログラムの実行時

`cobaltite run` がプログラムの実行中に受け取るものを、コンパイルしたプログラムは実行時に受け取ります：

- 引数はプログラム名の後に続くもの（`ACCEPT … FROM ARGUMENT-VALUE` など）です。
- `COBALTITE_DEBUGGING=1` は `--debugging` と同じく `USE FOR DEBUGGING` を有効にします。`0`、またはその変数がない場合は無効のままです。それ以外の値ではプログラムは開始前に終了します。
- `COBALTITE_INPUT=case.toml` は、`--input` と同じく[入力の記述](../using/input/README.md)を与えます（下記参照）。
- `COBALTITE_MCS` は、`--mcs` と同じくメッセージ制御システムを与えます：ファイル、またはポート付きのホストです。
- `COBALTITE_STARTED_BY` と `COBALTITE_STARTED_BY_TERMINAL` は `--started-by` と `--started-by-terminal` に相当します。

入力の記述は、インタプリタも使う `cobaltite-description` によるものです。記述が与えるものは次のとおりです：

- `ACCEPT` の値
- `tick` 付きの日付と時刻
- スイッチ（プログラムのコンパイル時に指定したものの代わり）
- `debugging`
- 引数、環境、ファイル
- 通信モジュールのメッセージ（`communication`）
- 最初のプログラムを呼び出すときの引数（`parm` と `parameters`）
- 存在しないプログラムが何をするか（`calls`）
- `opentp1` があれば、OpenTP1 の単一プロセス部分を実行します（下記参照）。

`--input` と同じく、その場合には引数も `COBALTITE_DEBUGGING` も使えず、記述にあったのに使われなかったものは最後に報告されます。

特定の文について記述が持つものは、`cobaltite run` の場合と同じです：

- `sql` があれば、記述は `cobaltite run` の場合と同じく `EXEC SQL` への応答を持ちます。`EXEC SQL` を含むプログラムには記述が必要で、ない場合は `cobaltite run` と同じく開始前に終了します。
- `cics` があれば、記述は `cobaltite run` の場合と同じく、コンパイルしたプログラムが持つコマンド（下記参照）について CICS が与えるものを持ちます。
- `ims` があれば `EXEC DLI` について IMS が与えるものを持ちます。
- `keys` があれば、記述は画面で入力されるものを持ち、画面は端末のない `cobaltite run` の場合と同じく標準出力に書き出されます。
- `keys` がなければ、`cobaltite run` と同じく、標準入力と標準出力が端末であるときは画面は端末です。どちらもなければ、画面に対する文で実行が終了します。

### clang、LLVM、ランタイム

- `--clang <file>`：使う clang。なければ `COBALTITE_CLANG` が指すもの、それもなければ `PATH` 上のものです。clang は LLVM IR をコンパイルし、プログラムをリンクします。
- `--native-lib <file>`：ランタイム、`libcobaltite_native.a`（Windows では `cobaltite_native.lib`）。デフォルトでは `cobaltite` の実行ファイルの隣にあるものです。そこは `cargo build -p cobaltite-native` がそれを置く場所です。
- `--emit-llvm`：LLVM IR を `<program>.ll` に書き出すだけで、clang は呼び出しません。
- `--optimize <level>`：clang に渡す最適化レベル。`0`、`1`、`2`、`3`、`s`、`z`、`fast` のどれかで、省略すると `-O2` です。

LLVM は cobaltite にリンクされておらず、一緒にビルドする必要もありません：IR は不透明ポインタを使うので、LLVM 17 以降の clang であれば何でもかまいません。テストでは Linux 用の LLVM 20.1.8 の公式ビルドを使っています。

プログラムは、ランタイムが必要とするシステムのライブラリとともに `-O2`（または `--optimize` の値）でリンクされ、Windows 以外ではストリップされます。Linux と Windows で試しています。Windows について分かっていることは [Windows](#windows) にあります。

`--native-lib` には共有ライブラリ（`libcobaltite_native.so`）も渡せます。プログラムはそれを動的にリンクし、実行時にはそのフォルダの rpath で見つけます。Linux のテストは clang で `libcobaltite_native.a` から一度だけ共有ライブラリを作り（`-shared -Wl,--whole-archive`）、各プログラムを `--optimize 0` でリンクします。アーカイブへのリンクは 1 プログラム 0.5 秒、共有ライブラリへは 0.1 秒で、最適化なしなら clang は大きなプログラムを 3 倍速くコンパイルします。プログラムの動作は変わりません（tests/native/mod.rs）。

## 作られ方

```
sources ──cobaltite run's front end──▶ cobaltite_ir::Program ──cobaltite-llvm──▶ .ll ──clang──▶ program
                                                                                            ▲
                                                           libcobaltite_native.a ───────────┘
```

`cobaltite-llvm` は、インタプリタと同じプログラムを `cobaltite_ir::lower()` から受け取り、LLVM IR をテキストとして書き出します。生成されたコードが自分で行うことは次のとおりです：

- **データ。** 各プログラムは、中間表現の初期値を持つグローバル配列 `@m<n>` を自分のメモリとして持ちます。`INITIAL` プログラムとその中のプログラムは、定数のコピー `@first<n>` も持ち、戻った後にはそこから作り直されます。
- **呼び出しごとに固有のもの。** `LOCAL-STORAGE`、見出しの `RETURNING` の後のデータ項目、そして `RECURSIVE` プログラムが呼び出すプログラムのために作る `BY CONTENT` と `BY VALUE` のコピーは `Program::local` です：各呼び出しで最初の状態になり、呼び出しごとに固有のものです。Micro Focus では、`RETURNING` の後の項目はもう一つのパラメータ、つまり `CALL` または `INVOKE` の項目です（HRLHLHDPF602、`Program::returning_storage`）。自分の記憶域を使うのは、クラスライブラリが呼ぶメソッドだけです。呼び出しごとに自分の記憶域を持つプログラムで、`LOCAL-STORAGE` または `LINKAGE` の表の指標は `Program::local` にあります（下記の呼び出しごとの指標）。プログラムが実行中に再び呼び出されうるとき、文が実行中に保持する場所（`PERFORM … TIMES` の回数、節の結果、`IF` の条件など）もそこにあります。
  - `cbl_enter` の後、`cbl_activation` がそれらを `@first<n>` から最初の状態に作ります：活動中でないプログラムの呼び出しでは `@m<n>` の中に、`RECURSIVE` プログラムがまだ戻る前の呼び出しではランタイムの記憶域の中に作ります。
  - プログラムの関数は、その呼び出しがそれらをどこに持つかをランタイムに問い合わせ（`cbl_local`、`%local`）、それらの場所は `@m<n>` ではなくそこから求めます。`cbl_came_back` がその記憶域を手放します。
  - インタプリタは `Frame::local` と `area_at` で同じことを行います。
  - `PERFORM` のフレームは `TIMES` の回数と、自分自身を実行する節のパラメータを保持し、その前に `cbl_save_frame` で保存し、その後に `cbl_restore_frame` で戻します。`Program::frames` の各範囲が `Program::local` にあればその呼び出しの記憶域から、なければプログラムの記憶域から取ります。
- **ポインタ。** アドレスは機械のアドレスではなく、インタプリタも使う `cobaltite_runtime::pointer::Addresses` のアドレスです。
  - プログラムのレコード（`ProgramMeta::records`、`cbl_memories` から）、`EXTERNAL` レコード、最初のプログラムを呼び出すときの引数、または `ALLOCATE` が与えたものは、初めて問い合わされたとき（`cbl_address_of`）にアドレスを得ます。なくなった記憶域のアドレスを再び与えるのは、未使用のアドレスが残っていないときだけです。
  - ポインタが指す場所にあるレコードは `cbl_based` で見つけます。これはバイト数も知らせ、パラメータと同じ検査に使われます。
  - なくなった記憶域（`cbl_came_back` が手放す呼び出し固有のもの、`CANCEL` と `FREE`、呼び出し後の `BY CONTENT` のコピー（`cbl_forget_copy`））はアドレスを失います。そこにあったパラメータは `@cbl_gone` を得て、コードは使う前にそれを検査します。そのために、プログラムがポインタを持つ場合、ランタイムは各呼び出しが何を持つかを知っています（`cbl_frame_enter`）。
  - ポインタを持つプログラムは、インタプリタと同じく、戻る前に再び呼び出されることはありません。
  - プログラムへのポインタは同じ `Addresses` のアドレスを持ちます：`cbl_program_address` は、データ項目にある名前の `CALL` と同じく、文の実行時に `SET … TO ENTRY` のプログラムを見つけ、インタプリタと同じく `cobaltite_runtime::pointer::entry` で、それが何のアドレスを持つかを決めます（入力の記述が述べるプログラムのアドレスもありえます）。
  - [MF] `cbl_outermost_address` は `ADDRESS OF PROGRAM` のものです。独立したプログラムだけを探し、未知の名前では 0 を返し、プログラムの終わりに警告を出します。
  - それを通じた `CALL` は、それがどのプログラムかを `cbl_called` に問い合わせ、データ項目にある名前の場合と同じくプログラムに対して switch します。
  - `CANCEL` は、取り消すプログラムの規則がそう定める場合に、プログラムのアドレスを取り去ります（`Addresses::cancelled`）。
- **制御の流れ。** 各プログラムは LLVM 関数 `@p<n>` であり、その基本ブロックは中間表現のブロック `b<id>` です。
  - `IF`、`EVALUATE`、`GO TO`、`GO TO … DEPENDING ON`、`ALTER` は分岐と switch になります。
  - `PERFORM` は、インタプリタと同じく、そのスタックをランタイムに置きます（`cbl_perform`、`cbl_return`）。そのため、別の `PERFORM` と重なる `PERFORM` はインタプリタが終わらせるところで終わります。戻りのジャンプは、`PERFORM` が戻りうるブロックに対する switch です。
- **CALL と CANCEL。** リテラルの `CALL` は、インタプリタと同じ関数（`cobaltite_runtime::programs::find_program`）でコンパイル時に解決します。
  - 英数字項目にある名前の `CALL` はランタイムに問い合わせます（`cbl_find_program`）。ランタイムはメタデータに名前、各プログラムを囲むプログラム、`COMMON` を持っており、コードは見つかったプログラムの呼び出しへとプログラムに対して switch します。
  - 引数はポインタの配列と長さの配列です：プログラムがそこから使ってよいバイト数です。
  - 引数がパラメータと合うかどうか（`BY VALUE` かどうか）、`BY VALUE` のコピーのバイトを逆順にするかどうか（`cbl_reverse`）は、インタプリタの関数（`cobaltite_ir::passed`）でコンパイル時に求めます。`RETURNING` がプログラムと合うかどうか（`cobaltite_ir::check_returning`）も同様です。合わない場合、コードはインタプリタのメッセージで実行を終了させます。
  - `RETURNING` がある場合、プログラムが返すものは `MOVE` と同じようにそのデータ項目に転記されます（Micro Focus では両方が同じ記憶域なので、転記しません）。ない場合、呼び出されたプログラムの RETURN-CODE が呼び出し側の RETURN-CODE になります。そのバイトを写し、二つの方言のように両者の記述が違うとき（`cobaltite_ir::is_same_number`）は `MOVE` と同じように転記します。
  - プログラムが戻ったかどうか、呼び出されたかどうか、最初からやり直すかどうかはランタイムに保持されます：
    - `cbl_calls` は、IBM のプログラムが `NODYNAM` の下でリテラルによっても動的にも呼び出された場合に、`cbl_called_again` は、`RECURSIVE` でないプログラムが戻る前に呼び出された場合に、引数の後で、インタプリタと同じく実行を終了させます。
    - `cbl_enter` は、プログラムが `INITIAL` である、その中にある、または取り消されたために最初からやり直すかどうかを知らせ、その場合コードはデータを最初の状態にコピーし、`ALTER` が行ったことを元に戻します。実行中に再び呼び出されるプログラムに `ALTER` があるとき、`cbl_enter` は前の呼び出しの値を `Ctx::altered[id]`（プログラムごとに一つのスタック、`activations` の隣）に保存し、`GO TO` を -1 にします。`cbl_came_back` がそれを取り除きます。`cbl_alters` の表はこれらのグローバル量の場所を示し、CICS のリンクのない再帰的なプログラムにもあります。
  - 存在しないプログラムは、入力の記述が述べているものである場合があります：`cbl_described` がそうかどうかを知らせ、そうであればコードは `BY REFERENCE` の引数を求め、`cbl_described_call` が、インタプリタも使う `cobaltite_description::given` の関数で、記述の指定どおりに設定します。そのためにメタデータは、存在しないプログラムを呼び出すプログラムと、それを囲むプログラムのデータ項目を持ちます。
  - `CANCEL`（`cbl_cancel`）はそのプログラムとその中のプログラムのファイルを閉じ、それらは次の呼び出しで最初からやり直します。`NODYNAM` の下でリテラルでしか呼び出されていない IBM のプログラムには何もしません。
- **場所。** データ項目は、そのプログラムの配列の中のオフセットです。
  - 添字は `cbl_occurrence` を通り、そこで検査されます。部分参照は `cbl_part` を通ります。
  - `OCCURS DEPENDING ON` が場所を動かしたり長さを変えたりする場合、コードはインタプリタの `within` と同じく、省かれる部分を回数ごとに計算し、`cbl_occurrences` が各回数を検査します。
  - プログラムがそれを伴って呼び出されなかったパラメータや、短すぎるパラメータは、インタプリタのメッセージで実行を終了させます。
  - このプログラムを囲むプログラムのパラメータ（その `LINKAGE SECTION` にある `GLOBAL` 項目）は、インタプリタの `parameter` が見つけるのと同じく、そのプログラムのまだ戻っていない最後の呼び出しにあります：コードはそれをランタイムに問い合わせます（`cbl_frame`）。ランタイムは、ほかのプログラムの中にプログラムがある場合、各呼び出しが何を持つかを知っています（`cbl_frame_enter`）。そのようなデータ項目を指定する入力の記述も、同じ方法でそれを見つけます。
- **コード中の数値。** 算術はランタイムを通ります（`cbl_n_item`、`cbl_n_binary`、`cbl_store` など）。インタプリタが計算に使う数値によります。それと同じになるとコンパイル時に分かる場合は、コードが 128 ビットの整数で自ら行います（`cobaltite-llvm` の `emit/inline.rs`）。
  - コードで行うもの：すべてのデータ項目が 2 進数（`BINARY`、`COMP`、`COMP-4`、`COMP-5`、`COMP-X`）、ゾーン 10 進数（`DISPLAY`）、またはパック 10 進数（`COMP-3`）で、演算子が `+`、`-`、`*` であるときの、`ROUNDED` と `ON SIZE ERROR` の有無を問わない `COMPUTE`、`ADD`、`SUBTRACT`、`MULTIPLY`、数値の比較、添字です。
  - 除算は、0 でない定数による場合で、かつ規則が商の小数の桁をその形式の中に限る場合にだけコードに入ります。これは IBM のやり方です：GnuCOBOL と Micro Focus は商を 38 桁と 40 桁の小数で計算し、128 ビットには収まりません。
  - 各式は、ランタイムが読むとおりのデータ項目のバイトから得た、その値の範囲を持ちます。どの値も 38 桁を超えず、規則が桁数の限られた 10 進数で計算する場合はその形式の桁数も超えない場合にだけ行うので、データ項目が格納される場所以外では何も失敗せず、何も切り捨てられません。
  - 和は小数の桁が多いほうの被演算数の桁を、積は両方の桁の和を、商はその形式の桁を持ちます。データ項目が値より小数の桁が少なければ切り捨てられ、多ければ 0 で埋められます。
  - `ROUNDED` は、切り捨てられる最後の小数の半分を、切り捨てる前に零から遠ざかる向きに動かします。`Number::put` の丸めと同じです。
  - `ON SIZE ERROR` は、格納する前に、その値がデータ項目に収まるかどうかを、下と同じ桁数かバイトで判断します。バイト単位の符号付き項目では、零の両側の範囲が同じではありません。収まる値はコードで格納され、収まらない値は定数としてランタイムに戻り（`cbl_n_literal`）、その後、サイズエラーがいつも通る道を `cbl_store` がたどります。そのため、コードがランタイムの規則を二重に持つことはありません。
  - 格納は `cobaltite_runtime::Number::put` と同じく行います：符号がなければ絶対値、`TRUNC(STD)` などの下の `BINARY` では PICTURE の桁数、それ以外ではバイトに収まるものです。
  - ゾーン 10 進とパック 10 進の項目は `Number::get` と `Number::put` と同じように読み書きします：符号は最初か最後の桁の中、独立した 1 文字、または最後の半バイトにあります。数字でないバイトは、`cbl_n_item` が終了させるのと同じように実行を終了させます（`cbl_not_a_number`）。
  - 添字は小数の桁がない場合にだけコードに入ります。表の範囲内にない添字は、`cbl_occurrence` のメッセージで実行を終了させます（`cbl_bad_occurrence`）。ランタイムが計算する式の中の添字はランタイムに任せます。障害の後にはランタイムはそれらを検査しないからです。
  - 次の場合は、まったく行いません：
    - プログラムが未定義のバイトを追跡する場合（ランタイムは何かを格納するときにそれらを忘れるため）
    - `USE FOR DEBUGGING` がある場合
    - テストが使う `COBALTITE_NO_INLINE` がコンパイル時に設定されている場合
- **順序。** インタプリタは、文がそこに来たときに各場所を求めます。これは、GnuCOBOL の `UNSTRING … INTO I A(I)` のように、添字がその文が前に格納したものに依存する場合に問題になります。方言が最初に一度だけ評価する場合（`run.string-subscripts`）は、その値を文の前にプログラム自身の項目に保存します。オペランドが進むにつれて求められる文（`STRING`、`UNSTRING`、`INSPECT`、組み込み関数）は、そのため複数の呼び出しになります：開始のための 1 回、コードが各オペランドを求めた直後にそれぞれ 1 回、終了のための 1 回です。
- **独立セグメント。** 規則が独立セグメントを更新する場合、あるセグメントから独立セグメントへの経路は、インタプリタの `renew_segment` と同じく、そこで `ALTER` が行ったことを元に戻すブロックを通ります。`PERFORM` からの戻りは通りません。
- **宣言部分。** ファイルに対する文の後、`cbl_declared` は、`connection::done` が決めるとおりに、状態がどの宣言手続きを求めるかを知らせます。宣言手続きは段落のように実行され、そこからの戻り先は失敗した文の次の文です。
  - ファイルのプログラムを囲むプログラムの宣言手続き（`USE GLOBAL`）は別の関数にあります：そのような宣言手続きを持つプログラムの関数は、その番号を最後の引数として受け取り（呼び出しでは -1）、宣言手続きに行き、`cbl_return` が `DECLARED` を返すその終わりで戻ります。
  - その関数は、そのプログラムを呼び出したときの引数を受け取ります。ランタイムはそれを呼び出しから保持しています（`cbl_frame_enter`、`cbl_frame`）。インタプリタのフレームが持っているのと同じです。
  - 宣言手続きが終わりに達する前に必要になるかどうかは、まだ戻っていないすべての呼び出しにわたって求めます（`cbl_performing`）。各呼び出しはその `PERFORM` 文をランタイムに保持しているからです。
- **USE FOR DEBUGGING。** デバッグ用の節は `cbl_debug` で実行されます。これは、戻るまで直前の文に関する条件を保持します。実行するかどうかの条件（`cbl_debugs`）は、スイッチと、プログラムの中でまだ実行中のものがないことです。
- **EXTERNAL のデータとファイル。**
  - プログラムのどの EXTERNAL レコードが同じものかは、インタプリタの関数（`cobaltite_ir::externals`）でコンパイル時に求めます。それぞれは最大の大きさのグローバル `@x<n>` です。
  - 同じ名前の EXTERNAL ファイルは、ランタイムの一つのファイルです。
  - 大きさと記述が合うかどうかは、どのプログラムが最初に呼び出されるかに依存するので、ランタイムがプログラムの最初の呼び出し時に、コンパイラが二つの記述の組ごとに求めた結果を使って、インタプリタと同じく検査します。
- **EXEC SQL。** ランタイムは、インタプリタも使う `cobaltite_description::sql` で文を実行します（`cbl_sql`）：文とその部分は `cobaltite_runtime::sql` で、ホスト変数の場所について汎用であり、共有コードはその `Memory` トレイトを通じて記憶域に到達します。
  - メタデータは各文をそのカーソルとそのプログラムの SQLCA とともに持ち、それらの場所は文の表へのインデックスで、表は各場所の名前と記述を持ちます。
  - インタプリタは文が場所を使うときに初めてそれを求め、それは文が記憶域に何かを入れた後のこともあるので（たとえば `FETCH` が表の後のホスト変数より前に設定する `OCCURS DEPENDING ON` の回数）、コードは文とともに独自の関数 `@sql<n>` を与え、ランタイムは場所を使うときにそれを呼び出します。この関数は、プログラムのほかの文と同じく、このプログラム呼び出しが持つものを使って場所を求めます。したがって添字、部分参照、`OCCURS DEPENDING ON`、ポインタ、プログラムとそれを囲むプログラムのパラメータを扱い、たとえばプログラムがそれを伴って呼び出されなかったパラメータについては、インタプリタと同じく実行を終了させます。
  - 表のホスト変数については、ランタイムが出現番号を与え、それが最も内側の添字になります。16 進浮動小数点のホスト変数については、関数はインタプリタと同じく、プログラムの算術が計算するとおりの値を与えます。
  - `SQLDA` が指す場所は、インタプリタと同じく `cobaltite_runtime::pointer` のアドレスで求め、16 進浮動小数点の場所の値は、メタデータがその算術のために指定する数値で求めます。
  - `WHENEVER` は直前の文がどう終わったかを問い合わせます（`cbl_sql_ended`）。
- **OpenTP1。** OpenTP1 のプログラムの `CALL`（`cbl_opentp1_call`）は、インタプリタも使う `cobaltite_description::opentp1::execute` を、`Around`、`Session`、`Files` とともに使います。記述は単一プロセスのもの（`OpenTp1::is_single_process`：`requests`、RPC か XATMI のサービスプログラム、MCF、DAM/TAM ファイルがない）でなければならず、範囲外の記述はプログラムの開始前に `not supported: [opentp1] in the description of a compiled program`（`OPENTP1_NOT_YET`）で、`texts_in_ebcdic` より前に終了します。コンパイラは拒否するプログラムのリテラル `CALL` を `Meta::opentp1_refused` に格納します（`Meta::VERSION` は 56）。開始時は、mq の拒否、単一プロセスの記述では opentp1 の拒否（EBCDIC、次にリテラル）と `Files::new`（S1 にはファイルがない）、mq クライアントのオープン、次に単一プロセス範囲外の記述についてだけ D2 の拒否（`texts_in_ebcdic` より前）の順です。単一プロセスの記述は D2 で拒否されず、ファイルも読みません。フックは `emit/opentp1.rs` と `native/opentp1.rs` にあり、引数は `native/args.rs` の共有の `Argument` と `Args` を使います。実行の終わりには `cbl_stop` で `opentp1_ends` を呼び出します。
- **EXEC CICS。** ランタイムは、インタプリタも使う `cobaltite_description::cics::exec` でコマンドを実行します（`cbl_cics`）：コマンドは `cobaltite_runtime::cics::Command` で、オプションが持つものについて汎用であり、共有コードはその `Executes` トレイトを通じて記憶域、EIB、記述に到達します。
  - `EXEC SQL` と同じく、メタデータは各コマンドをそのオプションとともに場所の表へのインデックスとして持ち、コードはそれとともに独自の関数 `@cics<n>` を与えます。この関数はランタイムが場所を使うときにそれを求めます：その場所、そのレコードがそこからどこまで続くか（長さ `EIBCALEN` の `COMMAREA` の場合など）、プログラムがそれについて計算する数値、またはそのアドレスです。
  - リテラルまたは表意定数である名前はプログラムのコンパイル時に分かり、`SEND MAP FROM` のレコードのフィールドも同様です。
  - EIB は EXTERNAL レコード `DFHEIBLK` で、最初のプログラムはトランザクションのプログラムとして、`cics.commarea` の COMMAREA で開始します。`CALL` が呼び出す CICS 用のプログラムは、まず EIB と DFHCOMMAREA を受け取ります（`cbl_cics_called`）。
  - `HANDLE CONDITION`、`HANDLE AID`、`HANDLE ABEND` はラベルに行きます：コマンドの後にランタイムが返すものはラベルのブロックの番号であることがあり、その場合コードはそこに行きます。何も処理しないアベンドは、そのメッセージで実行を終了させます。
- **LINK、XCTL、RETURN。** ランタイムは、インタプリタと同じくリンクレベルを保持します。
  - `LINK` では、ランタイムはレベルを開始してプログラムの番号を返し、コマンドの後のコードは、ランタイムがそのために持つもの（`cbl_cics_arguments`）を使って、それをその実行単位の主プログラムとして呼び出します：`EXIT PROGRAM` はそこで続行します。
  - `XCTL` と `RETURN` はジャンプしません：ランタイムはプログラムがどこまで抜けるかを記録し（`cobaltite_native::cics` の `unwinding`）、各関数は、コマンドや呼び出しがそれを返したとき（`CALL` の後と外側のプログラムの宣言手続きの後の `cbl_unwinding`）、ほかの理由で抜けるときに行うこと、つまりその `PERFORM` とフレームの終了を行って抜けます。
  - `LINK` の後のコードは、次にどうするかをランタイムに問い合わせます（`cbl_cics_linked`）：その後で続行するか、抜けるか、または `XCTL` がそのレベルで開始したプログラムで、コードは次にそれを呼び出します。`main` はリンクレベル 0 で同じことを行います（`cbl_cics_main`）。
  - リンクレベル 0 での `RETURN` は、`START` が開始したタスクがこの後に続くのでない限り（下記参照）、そこにあるプログラムの `RETURN-CODE` で実行を終了させます。その場所はメタデータにあります。
  - `HANDLE ABEND` のラベルが、現在のプログラムを `LINK` で開始したプログラムにあるアベンドも、同じようにプログラムをそのプログラムまで抜けさせ、そのプログラムは `LINK` の後でラベルのブロックに行きます。
  - インタプリタでは、各レベルはそのプログラムと EXTERNAL レコードを新しい記憶域に持ちます。コンパイルしたプログラムはメモリ `@m` を一つしか持たないので、前のレベルが使うプログラムを使うレベル（`Ctx::load`）は、そのプログラムが持つものを保存し、プログラムは `@first` から最初の状態で開始します。レベルが終わると元に戻します。保存するのは、そのバイト、`ALTER` がその `GO TO` をどこに行かせたか（グローバル `@alt`。`main` が `cbl_alters` でランタイムに知らせます）、そのファイル、そしてその呼び出しについてランタイムが知っていること（`crate::levels`）です。
  - EXTERNAL レコードは、インタプリタと同じくゼロで開始します。なくなったレベルだけが使ったプログラムは次回は最初からやり直し、そのファイルは実行の終わりに閉じられます。インタプリタではそれまで開いたままだからです。
  - 二つの場合はこの方法ではできず、"not supported" で実行を終了させます：
    - プログラムの記憶域がリンクレベルの COMMAREA を持ち、前のレベルがそれをそのまま見なければならない場合。
    - またはそのアドレスが与えられていて、それが別の記憶域のアドレスになってしまう場合。
- **START。** `START` が開始したタスクは、インタプリタと同じ順（`cobaltite_description::cics::exec::Tasks`）で、最初のタスクの後に一つずつ続きます。
  - 後に続くタスクがある状態でタスクが終わるとき、つまりリンクレベル 0 のプログラムが戻ったとき、そこでの `RETURN`、または任意のプログラムでの `STOP RUN`（プログラムが `START` を持つ場合は `cbl_stop` の代わりに `cbl_stop_task`）によって終わるとき、プログラムはレベル内の `RETURN` と同じく `main` まで抜け、`cbl_cics_main` が次のタスクを開始してそのプログラムを返し、`main` はそれをリンクレベル 0 で呼び出します。
  - 前のタスクのプログラムと EXTERNAL レコードが持っていたものは、レベルの終わりと同じくなくなり、`GETMAIN` と `ALLOCATE` の記憶域もなくなります：それらは最初の状態で開始します。
  - 最後のタスクは、そのプログラムの `RETURN-CODE` で実行を終了させます。
- **EXEC DLI。** ランタイムは、インタプリタも使う `cobaltite_description::dli::exec` で、その `Executes` トレイトを通じてコマンドを実行します（`cbl_dli`）。コマンドは `cobaltite_runtime::dli::Command` で、その場所は `EXEC CICS` と同じく、コードの関数 `@dli<n>` が求めます。
  - PCB のマスクはランタイムの記憶域です：バッチプログラムはそれらを PSB の順にパラメータとして受け取ります。
  - 実行が正常に終わると（`cbl_stop`）、プログラムが行ったことはコミットされ、メッセージが送り出されます。CICS の同期点も、`EXEC DLI TERM` と同じくコミットまたはロールバックします。
  - `CALL 'CBLTDLI'` と `CALL 'AIBTDLI'` は存在しないプログラムの呼び出しです：`cbl_described` の前に、コードはインタプリタと同じく、それが DL/I の呼び出しかどうかを `cbl_is_dli` に問い合わせ、そうであれば `cbl_dli_call` が、すべての引数の場所と名前を使ってそれを行います。最初の引数が 2 進数であれば、それは残りの引数の個数です。呼び出しは、ライブラリのルーチンと同じく、使うバイトを自分で調べます。
- **画面。** 画面に対する `DISPLAY` と `ACCEPT`、`SCREEN SECTION`、Micro Focus の `CALL X"AF"` は、インタプリタも使う `cobaltite_description::screens` で、その `Executes` トレイトを通じて、Micro Focus の規則と GnuCOBOL の規則の両方についてランタイムが実行します（`cbl_screen`）。
  - 文はインタプリタと同じく `cobaltite_runtime::screen::program` で、場所の番号を伴います。場所は `EXEC CICS` と同じく、コードの関数 `@scr<n>` が求めます。
  - コンソール向けの `DISPLAY`、`ACCEPT`、リテラル付きの `STOP` は、インタプリタと同じく、画面が使われている間は画面に行くので、`cbl_display_end` と `cbl_pause` はプログラムを受け取ります。
  - 端末は、`cobaltite run` も使う `cobaltite_console::Console` です。実行が終わると、実行がその終わりに出すものより前に、端末は元の状態に戻ります。
- **XML と JSON。** `JSON GENERATE`、`JSON PARSE`、`XML GENERATE` は、インタプリタも使う `cobaltite_description::markup` で、その `Executes` トレイトを通じてランタイムが実行します（`cbl_markup`）。
  - 文はインタプリタと同じく `cobaltite_runtime::markup` で、その場所は `EXEC CICS` と同じくコードの関数 `@mk<n>` が求めます。この関数は出現番号も受け取ります：集団項目の中のデータ項目は、それを囲む表の出現番号によって求められ、ランタイムがそれらを与えます。その場所の最初の添字はそれらの番号です（`cbl_given_occurrence` が各番号を添字として検査します）。ランタイムは集団項目のほかの添字もコードから受け取ります。
  - `XML PARSE` では、`cbl_xml_start` が文書を開始し、次のイベントを探すブロックの終わりで `cbl_xml_event` がイベントがあるかどうかを知らせます：あればコードは処理手続きを実行し、それは `PERFORM` と同じくそのブロックに戻ります。なければ文は終わります。
  - ランタイムは、インタプリタと同じく、呼び出しの深さとその呼び出しの `PERFORM` のスタックによって文書を保持します。
- **オブジェクト。** Micro Focus のネイティブ OO COBOL は `cobaltite run` と同じように実行される。まだコンパイルされないもの：IBM のオブジェクト指向 COBOL。
  - ランタイムは、オブジェクト、各クラスのクラスオブジェクト、およびまだ戻っていない各メソッドのオブジェクトを持つ（`objects.rs`、インタプリタの `objects.rs` と同じ）。オブジェクト参照はそのオブジェクトの番号を持つので、"hash" は `cobaltite run` と同じ値を返す。
  - `OBJECT` または `CLASS-OBJECT` 段落のデータは現在のオブジェクトのデータであり、`cbl_object_data` がそれを返す。そのような段落の `@m<n>` は初期状態のままで、各オブジェクトがそれを複写する。`WITH DATA` で継承するクラスは継承元と一つの複写を共有する。
  - `INVOKE` は `cbl_invoke` に問い合わせ、それはインタプリタの順序で名前によってメソッドを探し、クラスライブラリの Base と Behavior が行うことを行い、コードが呼び出すメソッドを伝える。コードはそれを `CALL` の引数でプログラムと同じように呼び出し、その名前を持ちうるメソッドの上で switch する。クラスが最初のメッセージを受け取る前に、`cbl_invoke` はコードにそのクラスのプログラム、つまり `PROCEDURE DIVISION` を呼び出させ、それから `INVOKE` をもう一度実行させる。
  - メソッドは `cbl_self` で始まり、これがオブジェクトを `SELF` に、そのクラスオブジェクトを `SELFCLASS` に入れ、`cbl_method_back` で終わる。`ProgramMeta::unit` がランタイムにクラスとメソッドを伝える。
  - クラスライブラリのほかのクラスと NilObject が行うことは `cobaltite-runtime` のクラスライブラリ（`objects.rs`）が行い、インタプリタもそれを使う。`cbl_invoke` は引数を、各データ項目が何かを表す `SHAPE_*` のビットとともに、`RETURNING` の後のデータ項目とあわせて渡すので、`run` と同じように検査される。
  - Callback、entryCallback、ExceptionManager は `objects/callbacks.rs` にあり、インタプリタと同じである。Callback や entryCallback の `invoke`、および例外ハンドラが Callback である Base の "raiseException" について、`cbl_invoke` は `LEFT_CALL` にプログラムの数を掛け、呼び出すメソッドまたはプログラムを足した値を返す。その引数は `cbl_left_arguments` が返すアドレス（格納されたものが先）で、コードはそれをプログラムと同じように、`INVOKE` の `RETURNING` の後のデータ項目とともに呼び出す。メソッド名がこれらのいずれかでありうる `INVOKE` にもこれらの分岐がある。各引数は渡し方をランタイムに伝えるので、BY CONTENT と BY VALUE はインタプリタが拒否するところで拒否される。SUPER は `SELF` を渡し、例外ハンドラがそれを受け取る。
  - SortedCollection は `objects/sorted.rs` にある。その並べ替えメソッド、または要素の "lessThanOrEqual" に問い合わせるため、`cbl_invoke` は `SORT_CALL` にプログラムの数を掛けてそのメソッドを足した値を返し、コードはそれを二つのオブジェクト参照で呼び出し、返した値を数として `cbl_sort_answer` に渡し、`INVOKE` をもう一度実行する。並べ替えはそこから続く。インタプリタと同じである。
  - 存在しないプログラムの `CALL` は、まず `cbl_extension` にそれがクラス拡張かどうかを問い合わせ、そうであればそのメソッドを登録する。
- **報告書作成機能。** インタプリタの場合と同じく、通常の文と `PRINT` に変換され、`cbl_print` と `cbl_print_page` が出力します。
- **終わり。** `main` は `cbl_start` を呼び出し、各プログラムと各 EXTERNAL レコードのメモリの場所をランタイムに知らせ（`cbl_memories`）、記述が与えるパラメータで最初のプログラムを呼び出し（`cbl_parameters`、メタデータ中のそのプログラムのデータ項目を使います）、その後その RETURN-CODE で `cbl_stop` を呼び出します。

それ以外はすべてランタイムの呼び出しです：数値、`MOVE`、比較、`DISPLAY`、`ACCEPT`、ファイルです。インタプリタと異なることをしうるものは、何もインラインでは行いません。

## ランタイム

`cobaltite-native` は、`extern "C"` 関数 `cbl_*` をエクスポートする静的ライブラリです。これらは、同じ Rust の関数を呼び出すことで、インタプリタと同じことを行います：

- `cobaltite-runtime` の関数（`statements.rs`、`strings.rs`、`calls.rs` には、このためにインタプリタから移された関数があります）
- 規則に依存する判断のための `cobaltite-ir` の関数（`arithmetic.rs`：どの種類の数値で計算するか）

そのため、文の動作の変更は 1 か所で済みます。

ランタイムが知る必要があり、プログラムが知らないものは**メタデータ**にあります：

- データ項目の記述（`Kind`）
- 各プログラムの規則と照合順序
- 定数、テキスト、位置、ファイル
- スイッチの初期状態
- 組み込み関数の各呼び出しが何であるか

`cobaltite-llvm` はそれを postcard でグローバル配列に書き出し、`cbl_start` がそれを読みます。コードはその各部分をインデックスで参照します。形式は `cobaltite_native::Meta` で、ランタイムが検査するバージョンを持ちます。プログラムとそのランタイムは同じバージョンの cobaltite のものでなければならないからです。

### ABI

- すべての関数は、`PERFORM` に関するものを除き、`cbl_start` が返すコンテキスト `ctx` を受け取ります。
- ブール値は `i1 zeroext`、`u32` は `i32`、`u64` は `i64` です。
- 数値はコンテキストのアリーナへのハンドル（`i32`）で、`cbl_at` が文ごとにアリーナを空にします。数値の種類 `ty` は、40 桁が 0、厳密が 1、浮動小数点が 2、10 進が 3 で、`cobaltite_ir::arithmetic::Numbers` が計算ごとに決めます。
- ソースはタグ、インデックス、ポインタ、長さです：
  - データ項目（タグ 0、その `Kind` のインデックス）
  - 定数（1、メタデータ中のインデックス）
  - またはこの文で関数が与えたもの（2、これも `cbl_at` が忘れます）

| 関数 | 何をするか |
| --- | --- |
| `cbl_start(meta, len) -> ctx` | メタデータを読み、標準入力と標準出力を開きます。 |
| `cbl_at(ctx, position)` | 今実行している文。メッセージ用です。 |
| `cbl_fail(ctx, text)` | メッセージとともに実行を終了させます。終了コードは [Micro Focus の実行時エラー](../using/status.md#a-run-time-error-ends-with-255)では 255、Windows では 32、それ以外は 3 です。 |
| `cbl_run_time_error(ctx, text)` | コンパイラがテキストを作る実行時エラーのための同じもの。 |
| `cbl_stop(ctx, kind, ptr, len)` | ファイルを閉じ、`ptr` にある RETURN-CODE で終了します。 |
| `cbl_n_literal`、`cbl_n_item`、`cbl_n_binary`、`cbl_n_negate`、`cbl_n_decimal`、`cbl_not_a_number` | 数値。 |
| `cbl_arithmetic`、`cbl_computed`、`cbl_store`、`cbl_compute_start`、`cbl_compute_end` | 算術文。`ON SIZE ERROR` を含みます。 |
| `cbl_limited_division`、`cbl_whole_quotient`、`cbl_remainder`、`cbl_puts_remainder` | `DIVIDE … REMAINDER`。 |
| `cbl_area_kept` | 直前の `WRITE` がレコード領域を変えなかったかどうか。変えなかったなら、Micro Focus の `FDCLEAR` は領域をクリアしません。 |
| `cbl_outcome`、`cbl_succeed` | 直前の文が失敗したかどうか。`ON SIZE ERROR`、`AT END` などのためのものです。 |
| `cbl_occurrence`、`cbl_bad_occurrence`、`cbl_occurrences`、`cbl_part`、`cbl_beyond_parameter`、`cbl_missing_parameter` | 場所。 |
| `cbl_order`、`cbl_order_floating`、`cbl_compare`、`cbl_class`、`cbl_characters`、`cbl_switch`、`cbl_target` | 条件と `GO TO … DEPENDING ON`。`cbl_compare` は照合順序のためにプログラムを受け取ります。 |
| `cbl_set_switch` | スイッチの `SET`。 |
| `cbl_fill` | 長さが変わるデータ項目の `INITIALIZE`。 |
| `cbl_move_from`、`cbl_move_to` | データ項目または定数の、一つ以上のデータ項目への `MOVE`。 |
| `cbl_display_item`、`cbl_display_constant`、`cbl_display_end` | `DISPLAY`。`cbl_display_end` はプログラムを受け取ります。画面が使われている間はコンソールは画面にあるからです。 |
| `cbl_accept`、`cbl_accept_clock` | 1 行または 80 文字のレコードの `ACCEPT`。日付、曜日、時刻の `ACCEPT`。 |
| `cbl_string_start`、`cbl_string_item`、`cbl_string_pointer` | `STRING`。 |
| `cbl_unstring_start`、`cbl_unstring_delimiter`、`cbl_unstring_more`、`cbl_unstring_field`、`cbl_unstring_end`、`cbl_unstring_count` | `UNSTRING`。 |
| `cbl_inspect_start`、`cbl_inspect_start_text`、`cbl_inspect_operand`、`cbl_inspect_phrase`、`cbl_inspect_search`、`cbl_inspect_tallied`、`cbl_inspect_put` | `INSPECT`。 |
| `cbl_call_begin`、`cbl_call_number`、`cbl_call_text`、`cbl_call_currency`、`cbl_call_integer`、`cbl_call_seconds` | 組み込み関数の引数。`cobaltite_ir::NumberCall::steps` などの順です。 |
| `cbl_every_begin`、`cbl_every_table`、`cbl_every_texts`、`cbl_every_numbers` | 添字 `ALL` が表す引数。 |
| `cbl_number_function`、`cbl_n_from`、`cbl_text_function`、`cbl_as_stored`、`cbl_result_part`、`cbl_display_result` | 組み込み関数と、その結果に対して行うこと。 |
| `cbl_shown_begin`、`cbl_shown_again`、`cbl_call_shown`、`cbl_every_shown`、`cbl_shown_argument` | GnuCOBOL 用の、`MAX`、`ORD-MAX`、`MEDIAN`、`ABS` などが表す引数の `DISPLAY`：それを選ぶ数値、次に各引数について `DISPLAY` が示すもの。インタプリタは二度計算するので、乱数は前と同じものを使います。 |
| `cbl_open`、`cbl_page`、`cbl_open_page`、`cbl_close` | ファイルを開くことと閉じること。`cbl_open` はファイルが LINAGE 句を持つとき真を返し、プログラムはその値を評価して `cbl_page` に与え、その後 `cbl_open_page` が `OPEN` を終えます。 |
| `cbl_read`、`cbl_write_begin`、`cbl_write`、`cbl_rewrite`、`cbl_delete`、`cbl_start_key`、`cbl_unnamed_key`、`cbl_unlock` | 順ファイル、行順ファイル、相対ファイル、索引ファイルのレコードに対する文。`NOKEYCHECK` のファイルでは、`KEY` のない `READ` と `START` の前に `cbl_unnamed_key` を呼びます。`cbl_write_begin` は改行指定を受け取り、LINAGE がある場合はその後に `cbl_page` が続きます。インタプリタがそれらをレコードより前に評価するからです。 |
| `cbl_sort_begin`、`cbl_sort_using`、`cbl_sort_records`、`cbl_sort_giving`、`cbl_sort_end`、`cbl_release`、`cbl_return_record`、`cbl_stop_sort`、`cbl_sort_table` | `SORT` と `MERGE`。インタプリタも使う `cobaltite_runtime::sorting` によります。キーはメタデータにあります。SORT-RETURN はデータ項目として与え、プログラムが持たない場合はヌルポインタです。`cbl_stop_sort` は、プログラムが SORT-RETURN に 16 を入れた場合に `SORT` の後のブロックを返し、そのために実行されていたものから抜けます。 |
| `cbl_some_undefined`、`cbl_used`、`cbl_used_behind`、`cbl_answered`、`cbl_used_by_answer`、`cbl_defines`、`cbl_writing`、`cbl_read_marks`、`cbl_read_refused`、`cbl_carry_take`、`cbl_carry_put` | `READ` が未定義のまま残したバイト。`cobaltite_ir::undefined` の規則によるもので、それを持ちうるファイルを持つプログラムだけのものです：使われる場所の検査（場所を探すのは、未定義のバイトがある間だけです）、`INITIALIZE`、続く `WRITE` や `REWRITE` のレコード、`READ` の後の印（外側のプログラムの `GLOBAL` ファイルまたは `EXTERNAL` ファイルで短いレコードを読んだ場合は、追跡しないため実行を終える）、そして文字の `MOVE` が送り出し項目から各受け取り項目へ運ぶ印です。すべての印を消す文はありません。印は値が入る場所と記憶域がなくなる場所で消え、`CALL`、`INVOKE`、`EXEC CICS LINK` では `BY REFERENCE` の引数（`LINK` の `COMMAREA`）の印だけを忘れ、`RETURNING` の項目の印は値を受け取る場所で忘れます。引数の後ろにあるレコードの残りは、何を呼ぶかがわかってから検査します。仮引数のほうが長いプログラムでは `cbl_used_behind`、`[[calls]]` ではレコードの終わりまで（`cbl_used_by_answer`）です。DL/I と MQ は使うバイトを自分で求めます（`cbl_dli_call`、`cbl_mq_call`）。その他の `EXEC CICS` コマンドと `EXEC DLI` では、項目にある名前や数値をまず検査します；これらと `EXEC SQL` は前もって印を忘れず、ランタイムが CICS、DL/I、SQL の入れたバイトの印をその場所で取り除き、記憶域から取り出すバイトちょうどを取り出す場所で検査します。記憶域に何かを入れる関数は、そこの印を自分で取り除きます。 |
| `cbl_declared`、`cbl_perform_declarative`、`cbl_performing` | 宣言手続き：直前の文がどれを求めるか、そしてその `PERFORM`。これが失敗した文の次の文への戻りになります。`cbl_performing` はまだ戻っていないすべての呼び出しを見ます。 |
| `cbl_declaring`、`cbl_frame_enter`、`cbl_frame_leave`、`cbl_frame` | 宣言手続きを持つプログラムの中のプログラムが実行する宣言手続き：そのためのそのプログラムの関数の呼び出しと、そのプログラムを呼び出したときの引数。 |
| `cbl_performs`、`cbl_performs_end`、`cbl_perform`、`cbl_return` | プログラムの呼び出しの `PERFORM` のスタック。ランタイムはそのプログラムを知っています。`cbl_return` は、呼び出しが対象とする宣言手続きの終わりで `DECLARED` を返します。 |
| `cbl_save_frame`、`cbl_restore_frame` | `PERFORM` のフレーム。`TIMES` の回数と自分自身を実行する節のパラメータを保持します：`Program::frames` の範囲を前に保持し、後に戻します。`Program::local` の範囲はその呼び出しの記憶域から、それ以外はプログラムの記憶域から取ります。 |
| `cbl_debug`、`cbl_debugs` | `USE FOR DEBUGGING`：そのための節の `PERFORM`（直前の文に関する条件を保持します）と、実行するかどうか。 |
| `cbl_outside_operand`、`cbl_outside`、`cbl_choose_argument` | 引数、コマンド行、環境。インタプリタも使う `cobaltite_runtime::outside` によります。 |
| `cbl_print`、`cbl_print_page` | 報告書の行とページ。 |
| `cbl_invoke`、`cbl_self`、`cbl_method_back`、`cbl_object_data`、`cbl_set_object`、`cbl_set_class`、`cbl_same` | [MF] `INVOKE`、メソッドの開始と終了、現在のオブジェクトのデータ、オブジェクト参照の `SET`、および二つのオブジェクト参照が同じオブジェクトを指すかどうか。 |
| `cbl_pause` | リテラル付きの `STOP`。その `DISPLAY` の後に呼ばれます。インタプリタと同じく、オペレータがいる場合だけ 1 行を待ち、画面が使われている間は画面で待ちます。 |
| `cbl_screen`、`cbl_accept_escape_key` | 画面に対する `DISPLAY` と `ACCEPT`、および `CALL X"AF"`：メタデータの文 `n`。`cbl_cics` と同じく、その場所を求める関数を伴います。また GnuCOBOL の `ACCEPT … FROM ESCAPE KEY`。 |
| `cbl_markup`、`cbl_xml_start`、`cbl_xml_event`、`cbl_given_occurrence` | `JSON GENERATE`、`JSON PARSE`、`XML GENERATE`、`XML PARSE`：メタデータの文 `n`。`cbl_cics` と同じく、その場所を求める関数を伴い、この関数は出現番号も受け取ります（`cobaltite_native::markup::MarkupLocate`）。`cbl_xml_event` は、別のイベントについて処理手続きを実行するかどうかを返します。 |
| `cbl_receive`、`cbl_message_count`、`cbl_send_advances`、`cbl_send_lines`、`cbl_send`、`cbl_purge`、`cbl_switch_paths` | 通信モジュール。インタプリタも使う `cobaltite_mcs::cd` によります。プログラムは CD の領域を与え、その名前と方向はメタデータにあります。`ADVANCING` の行数は、意味を持つときにだけ評価されます。末尾のデータ項目については `cbl_send_advances` がそれを知らせます。 |
| `cbl_is_new`、`cbl_initial_cd` | プログラムが作り直されるときの、`INITIAL` 付きの CD の領域。実行が開始したプログラムでは、何のために実行が開始されたかを知らせます。 |
| `cbl_find_program`、`cbl_no_program`、`cbl_calls`、`cbl_called_again`、`cbl_enter`、`cbl_came_back`、`cbl_leave`、`cbl_cancel` | `CALL` と `CANCEL`。インタプリタも使う `cobaltite_runtime::programs` によります。`cbl_came_back` はプログラムが返すものを受け取った後、`cbl_leave` はそれを行き先に置いた後に呼ばれます。 |
| `cbl_with_1024` | Micro Focus の呼び出し規則 1024 で、項目中の名前の `CALL` に当たるプログラムがないとき：それが実行時システムのルーチンなら実行を終わらせます（`UCA021`）。インタプリタと同じく `cobaltite_description::services` が判断します。 |
| `cbl_returning_from` | 実行時システムのルーチンの `CALL` で `RETURNING` の後に項目があるとき、ルーチンが何かをする前に実行を終わらせます（`UCA040`）。インタプリタと同じく `cobaltite_description::services` が判断します。受け入れるレベルではプログラムは先へ進み、警告は実行の終わりに出ます。 |
| `cbl_activation`、`cbl_local` | プログラムの呼び出しごとに固有のもの：呼び出しのためにそれを最初の状態に作ることと、まだ戻っていない最後の呼び出しがそれを持つ場所。 |
| `cbl_reverse` | `BY VALUE` のコピーのバイトを逆順にします。 |
| `cbl_get_address`、`cbl_outermost_address`、`cbl_put_address`、`cbl_address_of`、`cbl_based`、`cbl_based_address`、`cbl_moved_address`、`cbl_allocate`、`cbl_free`、`cbl_forget_copy`、`cbl_beyond_address`、`cbl_storage_gone`、`cbl_program_address`、`cbl_called` | ポインタ。上記を参照してください。 |
| `cbl_caller`、`cbl_caller_back` | `CALL` と外側のプログラムの `GLOBAL` 宣言手続きの前後：インタプリタと同じ呼び出し元のスタック。`MODULE-CALLER-ID` のためのものです。 |
| `cbl_described`、`cbl_described_call` | 入力の記述が述べている、存在しないプログラムの `CALL`。`cbl_described` は `CALL` が返されるものをどう受け取るか（`RETURNS_NONE` など）を受け取り、`cbl_described_call` は `RETURNING` のデータ項目を受け取ります（ない場合はヌルポインタ）。 |
| `cbl_opentp1_call_kind`、`cbl_opentp1_refused_call`、`cbl_opentp1_call` | OpenTP1 のプログラムの `CALL`：そのどれか（`0` なし、`1` 実行、`2` 呼び出しの時点で拒否）、CALL の位置での拒否プログラムのメッセージ、および引数配列を伴う呼び出し（`cobaltite_native::opentp1`、`native/args.rs` の共有の `Arguments`）。`cbl_mq_call` と同じです。 |
| `cbl_sql`、`cbl_sql_ended` | `EXEC SQL`：メタデータの文 `n`。その場所を求める関数（`cobaltite_native::sql::SqlLocate`）と、その関数が呼び出しから受け取るものを伴います。また `WHENEVER` のために、直前の文が `NOT FOUND`（0）、`SQLERROR`（1）、`SQLWARNING`（2）のどれで終わったか。 |
| `cbl_cics`、`cbl_cics_called` | `EXEC CICS`：メタデータのコマンド `n`。その場所を求める関数（`cobaltite_native::cics::CicsLocate`）と、その関数が呼び出しから受け取るものを伴います。プログラムが続行するか（`GOES_ON`）、抜けるか（`LEAVES`）、`LINK` が開始するプログラムを呼び出すか（`CALLS` からそのプログラムの番号を引いたもの。`cobaltite_native::cics::CALLS` を参照）を返します。また CICS 用のプログラムの `CALL`：それが EIB の何を使うかが分かっていなければならず、ソースの最初のプログラムはまず EIB と DFHCOMMAREA を受け取ります。 |
| `cbl_cics_linked`、`cbl_cics_main`、`cbl_cics_arguments`、`cbl_unwinding`、`cbl_alters`、`cbl_stop_task` | リンクレベルとタスク（上記参照）：レベルのプログラムが戻った後に、`LINK` の箇所と、次のタスクが開始する `main` で呼ばれるもの。そのプログラムを呼び出すときの引数。プログラムが呼び出しの後に抜けるか、`HANDLE ABEND` のラベルに行くか。`ALTER` が変更する `GO TO` の行き先。CICS のリンクのない再帰的なプログラムにもあります。タスクがこの後に続く場合の `STOP RUN`。 |
| `cbl_dli` | `EXEC DLI`：メタデータのコマンド `n`。`cbl_cics` と同じく、その場所を求める関数を伴います。プログラムはその後で続行するか、その状態が示すアベンドで実行が終わります。 |
| `cbl_is_dli`、`cbl_dli_call` | 存在しないプログラムの `CALL`：それが DL/I の `CALL 'CBLTDLI'` または `CALL 'AIBTDLI'` かどうか、そしてその呼び出し。引数のポインタ、長さ、名前、および最初の引数が 2 進数、つまり個数であればその型、そうでなければ `u32::MAX` を伴います。 |
| `cbl_memories`、`cbl_parameters`、`cbl_parameter_addresses`、`cbl_parameter_lengths` | プログラムと EXTERNAL レコードのメモリの場所、および記述が述べる、最初のプログラムを呼び出すときの引数。 |

ファイルに対する文は `Areas` を受け取ります。これは、ファイルがプログラムのメモリから必要とするものの構造体です：

- `ASSIGN` の名前（データ項目の場合）
- FILE STATUS
- レコード領域とそのための `Reach`
- ポインタ、長さ、`Kind` のインデックス、名前の位置からなる 4 つのデータ項目（RELATIVE KEY、`RECORD VARYING DEPENDING ON` のデータ項目、読み込んだ長さを受け取るデータ項目、LINAGE-COUNTER）。ファイルが持たないものはヌルポインタです。

名前、FILE STATUS、4 つのデータ項目のそれぞれの後には、パラメータの中にあるものについて `Reach` が続きます：

- プログラムがその全体を伴って呼び出されたかどうか
- メッセージ用の名前
- データ項目の終わり
- パラメータの長さ

ランタイムは、そのようなデータ項目を使おうとして使えない場合に実行を終了させます。インタプリタはデータ項目を使うときになって初めてその場所を求めるからです。

同じ理由で、いつも同じ場所にあるとは限らないデータ項目と、固定の場所にないレコード領域は、その `Reach` で `LOCATED` になります。いつも同じ場所にあるとは限らないデータ項目とは、次のものです：

- 添字付き
- 部分参照付き
- `OCCURS DEPENDING ON` で動かされるもの
- `LOCAL-STORAGE SECTION` にあるもの
- ポインタが指す場所にあるレコードの中のもの
- またはこのプログラムを囲むプログラムのパラメータ

ランタイムは、それを使うたびに、その文がそれまでに行ったことの後で、ファイルのためのプログラムの関数 `@loc<program>.<file>` を使ってそれを求めます。この関数は、それがどのデータ項目か（`ASSIGNED`、`STATUS` など）と、プログラムの呼び出しが持つもの（その引数）を受け取り、文と同じコードで場所を求めます。

続いて、次のものが来ます：

- メタデータ中のその文の宣言手続きのインデックス（`OPEN` の各モードの宣言手続きで、`connection::done` がそこから選びます）
- その関数とそれが受け取るもの、またはヌルポインタ

ランタイムがファイルに対して行うことは、インタプリタも使う `cobaltite_runtime::connection` にあります：

- `Connection` はモードとロックを伴うコネクタのファイル
- `Opened` は順、キー付き、整列のファイル
- `Shape` は開くときに知る必要があるもの（`cobaltite_ir::shape` が作ります）
- `done` は状態が何をするか（続行する、宣言手続きを実行する、実行を終了させる）

シグネチャは `crates/cobaltite-llvm/src/emit.rs` の `DECLARATIONS` と `crates/cobaltite-native/src/lib.rs` にあります。ABI はこのバージョンの cobaltite だけのものです：古いバージョンがコンパイルしたプログラムが新しいランタイムで動くという約束はありません。

## Windows

GitHub Actions のテストは Windows（`windows-latest`）で実行され、そこでは clang が `PATH` 上にあるので、`tests/compile.rs` はそこでもプログラムをコンパイル、リンク、実行し、プログラムは `cobaltite run` と同じことを行います。分かっていることは次のとおりです：

- **コード。** LLVM IR はターゲットトリプルを持たないので、clang はそれが動いているマシン用、つまり `x86_64-pc-windows-msvc` 用にコンパイルします。ランタイムの呼び出しはポインタと 64 ビットまでの整数しか渡さず、二つの呼び出し規約はそれらを同じように渡します。
- **ランタイム。** Windows での `cargo build --release -p cobaltite-native` は `target\release\cobaltite_native.lib` を作り、`--native-lib` はそれを `cobaltite.exe` の隣に見つけます。
  - ランタイムはプログラムと同じターゲット用にビルドしなければなりません：`x86_64-pc-windows-msvc` の Rust では、clang は Visual Studio のリンカとライブラリ（そのターゲットの Rust がいずれにせよ必要とする Build Tools と Windows SDK）でリンクします。
  - `x86_64-pc-windows-gnu` の Rust では、代わりに MinGW 用の clang が必要になるでしょう。
- **リンク。** `cobaltite compile` は clang に `cobaltite_cli::link::LIBRARIES` のライブラリを与えます。これはシステムによって異なります。
  - Windows では、ランタイムの画面である crossterm に対して winapi が挙げるもの（`user32` など）もそれに含まれます。
  - macOS では rustc が `-framework CoreFoundation` も示し、それは `cobaltite_cli::link::FRAMEWORKS` にあります。
  - テストは、各システムで、それらがランタイムに必要だと rustc が示すライブラリであることを確認します：

        cargo rustc -p cobaltite-native --lib -- --print native-static-libs

  - `compile` は、`tests/compile` のプログラムをコンパイルするとき、仮定しているだけの規則以外は何も示してはならないので、リンカが警告するとテストは失敗します。
  - Rust のライブラリは DLL の C ランタイム（`/MD`。その一覧の `/defaultlib:msvcrt` がこれを表します）に対してビルドされますが、MSVC 用の clang は、`-fms-runtime-lib=dll` を受け取らない限り静的なもの（`libcmt`）をリンクします。リンカがそれについて警告するかどうかは、GitHub Actions のテストで確認することになります。
- **プログラム。** clang が `-o prog` に `.exe` を付けるかどうかはまだ確認していません：テストはプログラムに `.exe` なしの名前を付けており、Windows はどちらでも見つけます。MSVC のリンカはストリップしないので、Windows では `-s` を与えません。プログラムは引数を Rust のライブラリから（`GetCommandLineW`）受け取り、`cobaltite run` が使うパスと変数でファイルを見つけます。
- **COBOL 85 テストスイート**は、Windows ではまだコンパイルしていません。

## テスト

- `apps/cobaltite-cli/tests/compile.rs` は、`tests/compile` のプログラムをコンパイルして実行し、その出力、メッセージ、終了コード、ファイルが `cobaltite run` のものと同じであることを確認します。また、次のことを確認します：
  - サポートされていないものが報告されること
  - `tests/inline` のプログラムが、`cobaltite run` でも、コンパイルしても、`COBALTITE_NO_INLINE` 付きでコンパイルしても同じことを行うこと。これを `<name>.rules` が指定する `tests/inline/rules` の各規則で確認します：IBM、Micro Focus、GnuCOBOL の規則、PICTURE による 2 進数またはバイトによる 2 進数、そして制限付き、厳密、または 40 桁の算術です。
- `COBALTITE_NIST_COMPILE=1` を指定すると、`tests/nist.rs` は COBOL 85 テストスイートのプログラムを `cobaltite run` で実行する代わりにコンパイルします：

      COBALTITE_CLANG=…/clang COBALTITE_NIST_COMPILE=1 COBALTITE_NIST=NC \
          cargo test --release -p cobaltite-cli --test nist -- --nocapture

  - コンパイルされたものは `cobaltite run` の表の行を出さなければなりません。`target/tmp/nist-compiled/<dialect>/messages.tsv` は、残りのプログラムのコンパイルを妨げているものを、妨げているプログラムの数とともに示します。
  - コンパイルされたプログラムは、その行が表の行と同じになると取り除かれ、異なるものだけがそこに残ります。
  - 拒否されたこと以外の理由（ディスクがいっぱい、リンカの失敗など）でコンパイルされなかったプログラムは、その名前とともにテストを失敗させます。

どちらもまずランタイムをビルドします。clang がない場合、`tests/compile.rs` はスキップされます。`tests/nist.rs` はそのとき、およびランタイムをビルドできない場合に失敗します。コンパイルが求められているからです。`COBALTITE_GOLDEN=full` がない場合は、`COBALTITE_NIST_COMPILE` がない場合と同様に、ほんのいくつかのプログラムだけを対象にします。
