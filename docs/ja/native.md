# プログラムのコンパイル：その仕組み

> これは英語の `docs/native.md` の翻訳です。正となるのは英語版です。コミット `50744e7` から翻訳しました。英語版：[native.md](../native.md)

`cobaltite compile` は、LLVM を使って COBOL プログラムからネイティブプログラムを作ります。サポートされているものは [compatibility.md](compatibility.md#プログラムのコンパイル) に、まだ残っている作業は [todo.md](../todo.md#compile-programs) にあります。この文書は `crates/cobaltite-llvm` と `crates/cobaltite-native` を変更する人のためのものです。

## 使い方

    cobaltite compile PROG.cbl SUB.cbl --dialect IBM -o prog
    ./prog < input

ソースを読むための `cobaltite run` のオプション（`--dialect`、`--preprocess`、 `-I`、`--project` など）と、プログラムが最初に持つスイッチを与える `--switches` を受け付けます。最初のプログラムが主プログラムです。互いに呼び出すプログラムは一緒にコンパイルしなければなりません。プログラムは、同じソースに対して `cobaltite run` が行うのと同じことを行います：同じ出力、ファイル、メッセージ、終了コードです。まだコンパイルできないものは、文の位置とともに `not supported when compiling: …` として拒否し（エラーにし）、その場合は何も書き出しません。

`cobaltite run` がプログラムの実行中に受け取るものを、コンパイルしたプログラムは実行時に受け取ります：引数はプログラム名の後に続くもの（`ACCEPT … FROM ARGUMENT-VALUE` など）であり、 `COBALTITE_DEBUGGING=1` は `--debugging` と同じく `USE FOR DEBUGGING` を有効にします（`0`、またはその変数がない場合は無効のままです。それ以外の値ではプログラムは開始前に終了します）。 `COBALTITE_INPUT=case.toml` は、`--input` と同じく[入力の記述](input.md)を与えます。これはインタプリタも使う `cobaltite-description` によるもので、`ACCEPT` の値、`tick` 付きの日付と時刻、スイッチ（プログラムのコンパイル時に指定したものの代わり）、`debugging`、引数、環境、ファイル、通信モジュールのメッセージ（`communication`）、最初のプログラムを呼び出すときの引数（`parm` と `parameters`）、存在しないプログラムが何をするか（`calls`）です。`--input` と同じく、その場合には引数も `COBALTITE_DEBUGGING` も使えず、記述にあったのに使われなかったものは最後に報告されます。コンパイルしたプログラムは、`keys`（画面を持たないため）、`cics`、`ims`、`sql` を含む記述を、プログラムの開始前に拒否します。`COBALTITE_MCS` は、`--mcs` と同じくメッセージ制御システムを与えます：ファイル、またはポート付きのホストです。`COBALTITE_STARTED_BY` と `COBALTITE_STARTED_BY_TERMINAL` は `--started-by` と `--started-by-terminal` に相当します。

- `--clang <file>`：使う clang。なければ `COBALTITE_CLANG` が指すもの、それもなければ `PATH` 上のものです。clang は LLVM IR をコンパイルし、プログラムをリンクします。
- `--native-lib <file>`：ランタイム、`libcobaltite_native.a`（Windows では `cobaltite_native.lib`）。デフォルトでは `cobaltite` の実行ファイルの隣にあるものです。そこは `cargo build -p cobaltite-native` がそれを置く場所です。
- `--emit-llvm`：LLVM IR を `<program>.ll` に書き出すだけで、clang は呼び出しません。

LLVM は cobaltite にリンクされておらず、一緒にビルドする必要もありません：IR は不透明ポインタを使うので、 LLVM 17 以降の clang であれば何でもかまいません。テストでは Linux 用の LLVM 20.1.8 の公式ビルドを使っています。プログラムは `-O2` でリンクされ、ストリップされます。試したのは Linux 上だけです。 Windows について分かっていることは [Windows](#windows) にあります。

## 作られ方

```
sources ──cobaltite run's front end──▶ cobaltite_ir::Program ──cobaltite-llvm──▶ .ll ──clang──▶ program
                                                                                            ▲
                                                           libcobaltite_native.a ───────────┘
```

`cobaltite-llvm` は、インタプリタと同じプログラムを `cobaltite_ir::lower()` から受け取り、 LLVM IR をテキストとして書き出します。生成されたコードが自分で行うことは次のとおりです：

- **データ。** 各プログラムは、中間表現の初期値を持つグローバル配列 `@m<n>` を自分のメモリとして持ちます。`INITIAL` プログラムとその中のプログラムは、定数のコピー `@first<n>` も持ち、戻った後にはそこから作り直されます。
- **呼び出しごとに固有のもの。** `LOCAL-STORAGE`、見出しの `RETURNING` の後のデータ項目、そして `RECURSIVE` プログラムが呼び出すプログラムのために作る `BY CONTENT` と `BY VALUE` のコピーは `Program::local` です：各呼び出しで最初の状態になり、呼び出しごとに固有のものです。 `cbl_enter` の後、`cbl_activation` がそれらを `@first<n>` から最初の状態に作ります：活動中でないプログラムの呼び出しでは `@m<n>` の中に、`RECURSIVE` プログラムがまだ戻る前の呼び出しではランタイムの記憶域の中に作ります。プログラムの関数は、その呼び出しがそれらをどこに持つかをランタイムに問い合わせ（`cbl_local`、`%local`）、それらの場所は `@m<n>` ではなくそこから求めます。 `cbl_came_back` がその記憶域を手放します。インタプリタは `Frame::local` と `area_at` で同じことを行います。
- **ポインタ。** アドレスは機械のアドレスではなく、インタプリタも使う `cobaltite_runtime::pointer::Addresses` のアドレスです：プログラムのレコード（`ProgramMeta::records`、`cbl_memories` から）、`EXTERNAL` レコード、最初のプログラムを呼び出すときの引数、または `ALLOCATE` が与えたものは、初めて問い合わされたとき（`cbl_address_of`）にアドレスを得ます。同じアドレスが二度与えられることはありません。ポインタが指す場所にあるレコードは `cbl_based` で見つけます。これはバイト数も知らせ、パラメータと同じ検査に使われます。なくなった記憶域（`cbl_came_back` が手放す呼び出し固有のもの、`CANCEL` と `FREE`、呼び出し後の `BY CONTENT` のコピー（`cbl_forget_copy`））はアドレスを失います。そこにあったパラメータは `@cbl_gone` を得て、コードは使う前にそれを検査します。そのために、プログラムがポインタを持つ場合、ランタイムは各呼び出しが何を持つかを知っています（`cbl_frame_enter`）。ポインタを持つプログラムは、インタプリタと同じく、戻る前に再び呼び出されることはありません。プログラムへのポインタは拒否します。
- **制御の流れ。** 各プログラムは LLVM 関数 `@p<n>` であり、その基本ブロックは中間表現のブロック `b<id>` です。`IF`、`EVALUATE`、`GO TO`、`GO TO … DEPENDING ON`、`ALTER` は分岐と switch になります。`PERFORM` は、インタプリタと同じく、そのスタックをランタイムに置きます（`cbl_perform`、`cbl_return`）。そのため、別の `PERFORM` と重なる `PERFORM` はインタプリタが終わらせるところで終わります。戻りのジャンプは、`PERFORM` が戻りうるブロックに対する switch です。
- **CALL と CANCEL。** リテラルの `CALL` は、インタプリタと同じ関数（`cobaltite_runtime::programs::find_program`）でコンパイル時に解決します。英数字項目にある名前の `CALL` はランタイムに問い合わせます（`cbl_find_program`）。ランタイムはメタデータに名前、各プログラムを囲むプログラム、`COMMON` を持っており、コードは見つかったプログラムの呼び出しへとプログラムに対して switch します。引数はポインタの配列と長さの配列です：プログラムがそこから使ってよいバイト数です。引数がパラメータと合うかどうか（`BY VALUE` かどうか）、`BY VALUE` のコピーのバイトを逆順にするかどうか（`cbl_reverse`）は、インタプリタの関数（`cobaltite_ir::passed`）でコンパイル時に求めます。 `RETURNING` がプログラムと合うかどうか（`cobaltite_ir::check_returning`）も同様です。合わない場合、コードはインタプリタのメッセージで実行を終了させます。`RETURNING` がある場合、プログラムが返すものは `MOVE` と同じようにそのデータ項目に転記されます。ない場合、呼び出されたプログラムの RETURN-CODE が呼び出し側の RETURN-CODE になります。プログラムが戻ったかどうか、呼び出されたかどうか、最初からやり直すかどうかはランタイムに保持されます：`cbl_calls` は、`RECURSIVE` でないプログラムが戻る前に呼び出された場合、および IBM のプログラムが `NODYNAM` の下でリテラルによっても動的にも呼び出された場合に、インタプリタと同じく実行を終了させます。`cbl_enter` は、プログラムが `INITIAL` である、その中にある、または取り消されたために最初からやり直すかどうかを知らせ、その場合コードはデータを最初の状態にコピーし、`ALTER` が行ったことを元に戻します。存在しないプログラムは、入力の記述が述べているものである場合があります： `cbl_described` がそうかどうかを知らせ、そうであればコードは `BY REFERENCE` の引数を求め、 `cbl_described_call` が、インタプリタも使う `cobaltite_description::given` の関数で、記述の指定どおりに設定します。そのためにメタデータは、存在しないプログラムを呼び出すプログラムと、それを囲むプログラムのデータ項目を持ちます。`CANCEL`（`cbl_cancel`）はそのプログラムとその中のプログラムのファイルを閉じ、それらは次の呼び出しで最初からやり直します。`NODYNAM` の下でリテラルでしか呼び出されていない IBM のプログラムには何もしません。
- **場所。** データ項目は、そのプログラムの配列の中のオフセットです。添字は `cbl_occurrence` を通り、そこで検査されます。部分参照は `cbl_part` を通ります。`OCCURS DEPENDING ON` が場所を動かしたり長さを変えたりする場合、コードはインタプリタの `within` と同じく、省かれる部分を回数ごとに計算し、 `cbl_occurrences` が各回数を検査します。プログラムがそれを伴って呼び出されなかったパラメータや、短すぎるパラメータは、インタプリタのメッセージで実行を終了させます。
- **順序。** インタプリタは、文がそこに来たときに各場所を求めます。これは、`UNSTRING … INTO A(I) COUNT IN I` のように、添字がその文が前に格納したものに依存する場合に問題になります。オペランドが進むにつれて求められる文（`STRING`、`UNSTRING`、`INSPECT`、組み込み関数）は、そのため複数の呼び出しになります：開始のための1回、コードが各オペランドを求めた直後にそれぞれ1回、終了のための1回です。
- **独立セグメント。** 規則が独立セグメントを更新する場合、あるセグメントから独立セグメントへの経路は、インタプリタの `renew_segment` と同じく、そこで `ALTER` が行ったことを元に戻すブロックを通ります。 `PERFORM` からの戻りは通りません。
- **宣言部分。** ファイルに対する文の後、`cbl_declared` は、`connection::done` が決めるとおりに、状態がどの宣言手続きを求めるかを知らせます。宣言手続きは段落のように実行され、そこからの戻り先は失敗した文の次の文です。ファイルのプログラムを囲むプログラムの宣言手続き（`USE GLOBAL`）は別の関数にあります：そのような宣言手続きを持つプログラムの関数は、その番号を最後の引数として受け取り（呼び出しでは -1）、宣言手続きに行き、`cbl_return` が `DECLARED` を返すその終わりで戻ります。その関数は、そのプログラムを呼び出したときの引数を受け取ります。ランタイムはそれを呼び出しから保持しています（`cbl_frame_enter`、`cbl_frame`）。インタプリタのフレームが持っているのと同じです。宣言手続きが終わりに達する前に必要になるかどうかは、まだ戻っていないすべての呼び出しにわたって求めます（`cbl_performing`）。各呼び出しはその `PERFORM` 文をランタイムに保持しているからです。
- **USE FOR DEBUGGING。** デバッグ用の節は `cbl_debug` で実行されます。これは、戻るまで直前の文に関する条件を保持します。実行するかどうかの条件（`cbl_debugs`）は、スイッチと、プログラムの中でまだ実行中のものがないことです。
- **EXTERNAL のデータとファイル。** プログラムのどの EXTERNAL レコードが同じものかは、インタプリタの関数（`cobaltite_ir::externals`）でコンパイル時に求めます。それぞれは最大の大きさのグローバル `@x<n>` です。同じ名前の EXTERNAL ファイルは、ランタイムの一つのファイルです。大きさと記述が合うかどうかは、どのプログラムが最初に呼び出されるかに依存するので、ランタイムがプログラムの最初の呼び出し時に、コンパイラが二つの記述の組ごとに求めた結果を使って、インタプリタと同じく検査します。
- **報告書作成機能。** インタプリタの場合と同じく、通常の文と `PRINT` に変換され、 `cbl_print` と `cbl_print_page` が出力します。
- **終わり。** `main` は `cbl_start` を呼び出し、各プログラムと各 EXTERNAL レコードのメモリの場所をランタイムに知らせ（`cbl_memories`）、記述が与えるパラメータで最初のプログラムを呼び出し（`cbl_parameters`、メタデータ中のそのプログラムのデータ項目を使います）、その後その RETURN-CODE で `cbl_stop` を呼び出します。

それ以外はすべてランタイムの呼び出しです：数値、`MOVE`、比較、`DISPLAY`、`ACCEPT`、ファイルです。インタプリタと異なることをしうるものは、何もインラインでは行いません。

## ランタイム

`cobaltite-native` は、`extern "C"` 関数 `cbl_*` をエクスポートする静的ライブラリです。これらは、同じ Rust の関数を呼び出すことで、インタプリタと同じことを行います：`cobaltite-runtime` の関数（`statements.rs`、`strings.rs`、`calls.rs` には、このためにインタプリタから移された関数があります）と、規則に依存する判断のための `cobaltite-ir` の関数（`arithmetic.rs`：どの種類の数値で計算するか）です。そのため、文の動作の変更は1か所で済みます。

ランタイムが知る必要があり、プログラムが知らないものは**メタデータ**にあります：データ項目の記述（`Kind`）、各プログラムの規則と照合順序、定数、テキスト、位置、ファイル、スイッチの初期状態、組み込み関数の各呼び出しが何であるかです。`cobaltite-llvm` はそれを postcard でグローバル配列に書き出し、 `cbl_start` がそれを読みます。コードはその各部分をインデックスで参照します。形式は `cobaltite_native::Meta` で、ランタイムが検査するバージョンを持ちます。プログラムとそのランタイムは同じバージョンの cobaltite のものでなければならないからです。

### ABI

すべての関数は、`PERFORM` に関するものを除き、`cbl_start` が返すコンテキスト `ctx` を受け取ります。ブール値は `i1 zeroext`、`u32` は `i32`、`u64` は `i64` です。数値はコンテキストのアリーナへのハンドル（`i32`）で、`cbl_at` が文ごとにアリーナを空にします。数値の種類 `ty` は、40桁が 0、厳密が 1、浮動小数点が 2、 10進が 3 で、`cobaltite_ir::arithmetic::Numbers` が計算ごとに決めます。ソースはタグ、インデックス、ポインタ、長さです：データ項目（タグ 0、その `Kind` のインデックス）、定数（1、メタデータ中のインデックス）、またはこの文で関数が与えたもの（2、これも `cbl_at` が忘れます）です。

| 関数 | 何をするか |
| --- | --- |
| `cbl_start(meta, len) -> ctx` | メタデータを読み、標準入力と標準出力を開きます。 |
| `cbl_at(ctx, position)` | 今実行している文。メッセージ用です。 |
| `cbl_fail(ctx, text)` | メッセージとともに、終了コード 3 で実行を終了させます。 |
| `cbl_stop(ctx, kind, ptr, len)` | ファイルを閉じ、`ptr` にある RETURN-CODE で終了します。 |
| `cbl_n_literal`、`cbl_n_item`、`cbl_n_binary`、`cbl_n_negate`、`cbl_n_decimal` | 数値。 |
| `cbl_arithmetic`、`cbl_computed`、`cbl_store`、`cbl_compute_start`、`cbl_compute_end` | 算術文。`ON SIZE ERROR` を含みます。 |
| `cbl_limited_division`、`cbl_whole_quotient`、`cbl_remainder`、`cbl_puts_remainder` | `DIVIDE … REMAINDER`。 |
| `cbl_outcome`、`cbl_succeed` | 直前の文が失敗したかどうか。`ON SIZE ERROR`、`AT END` などのためのものです。 |
| `cbl_occurrence`、`cbl_occurrences`、`cbl_part`、`cbl_beyond_parameter`、`cbl_missing_parameter` | 場所。 |
| `cbl_order`、`cbl_order_floating`、`cbl_compare`、`cbl_class`、`cbl_characters`、`cbl_switch`、`cbl_target` | 条件と `GO TO … DEPENDING ON`。`cbl_compare` は照合順序のためにプログラムを受け取ります。 |
| `cbl_set_switch` | スイッチの `SET`。 |
| `cbl_fill` | 長さが変わるデータ項目の `INITIALIZE`。 |
| `cbl_move_from`、`cbl_move_to` | データ項目または定数の、一つ以上のデータ項目への `MOVE`。 |
| `cbl_display_item`、`cbl_display_constant`、`cbl_display_end` | `DISPLAY`。 |
| `cbl_accept`、`cbl_accept_clock` | 1行または 80 文字のレコードの `ACCEPT`。日付、曜日、時刻の `ACCEPT`。 |
| `cbl_string_start`、`cbl_string_item`、`cbl_string_pointer` | `STRING`。 |
| `cbl_unstring_start`、`cbl_unstring_delimiter`、`cbl_unstring_more`、`cbl_unstring_field`、`cbl_unstring_end`、`cbl_unstring_count` | `UNSTRING`。 |
| `cbl_inspect_start`、`cbl_inspect_operand`、`cbl_inspect_phrase`、`cbl_inspect_search`、`cbl_inspect_tallied`、`cbl_inspect_put` | `INSPECT`。 |
| `cbl_call_begin`、`cbl_call_number`、`cbl_call_text`、`cbl_call_currency`、`cbl_call_integer`、`cbl_call_seconds` | 組み込み関数の引数。`cobaltite_ir::NumberCall::steps` などの順です。 |
| `cbl_every_begin`、`cbl_every_table`、`cbl_every_texts`、`cbl_every_numbers` | 添字 `ALL` が表す引数。 |
| `cbl_number_function`、`cbl_n_from`、`cbl_text_function`、`cbl_as_stored`、`cbl_result_part`、`cbl_display_result` | 組み込み関数と、その結果に対して行うこと。 |
| `cbl_shown_begin`、`cbl_shown_again`、`cbl_call_shown`、`cbl_every_shown`、`cbl_shown_argument` | GnuCOBOL 用の、`MAX`、`ORD-MAX`、`MEDIAN`、`ABS` などが表す引数の `DISPLAY`：それを選ぶ数値、次に各引数について `DISPLAY` が示すもの。インタプリタは二度計算するので、乱数は前と同じものを使います。 |
| `cbl_open`、`cbl_page`、`cbl_open_page`、`cbl_close` | ファイルを開くことと閉じること。`cbl_open` はファイルが LINAGE 句を持つとき真を返し、プログラムはその値を評価して `cbl_page` に与え、その後 `cbl_open_page` が `OPEN` を終えます。 |
| `cbl_read`、`cbl_write_begin`、`cbl_write`、`cbl_rewrite`、`cbl_delete`、`cbl_start_key`、`cbl_unlock` | 順ファイル、行順ファイル、相対ファイル、索引ファイルのレコードに対する文。`cbl_write_begin` は改行指定を受け取り、LINAGE がある場合はその後に `cbl_page` が続きます。インタプリタがそれらをレコードより前に評価するからです。 |
| `cbl_sort_begin`、`cbl_sort_using`、`cbl_sort_records`、`cbl_sort_giving`、`cbl_sort_end`、`cbl_release`、`cbl_return_record`、`cbl_stop_sort`、`cbl_sort_table` | `SORT` と `MERGE`。インタプリタも使う `cobaltite_runtime::sorting` によります。キーはメタデータにあります。SORT-RETURN はデータ項目として与え、プログラムが持たない場合はヌルポインタです。`cbl_stop_sort` は、プログラムが SORT-RETURN に 16 を入れた場合に `SORT` の後のブロックを返し、そのために実行されていたものから抜けます。 |
| `cbl_forget`、`cbl_used`、`cbl_defines`、`cbl_writing`、`cbl_read_marks` | `READ` が未定義のまま残したバイト。`cobaltite_ir::undefined` の規則によるもので、それを持ちうるファイルを持つプログラムだけのものです：追跡しない文でそれらを忘れること、使われる場所の検査、`INITIALIZE`、続く `WRITE` や `REWRITE` のレコード、`READ` の後の印です。記憶域に何かを入れる関数は、そこの印を自分で取り除きます。 |
| `cbl_declared`、`cbl_perform_declarative`、`cbl_performing` | 宣言手続き：直前の文がどれを求めるか、そしてその `PERFORM`。これが失敗した文の次の文への戻りになります。`cbl_performing` はまだ戻っていないすべての呼び出しを見ます。 |
| `cbl_declaring`、`cbl_frame_enter`、`cbl_frame_leave`、`cbl_frame` | 宣言手続きを持つプログラムの中のプログラムが実行する宣言手続き：そのためのそのプログラムの関数の呼び出しと、そのプログラムを呼び出したときの引数。 |
| `cbl_performs`、`cbl_performs_end`、`cbl_perform`、`cbl_return` | プログラムの呼び出しの `PERFORM` のスタック。ランタイムはそのプログラムを知っています。`cbl_return` は、呼び出しが対象とする宣言手続きの終わりで `DECLARED` を返します。 |
| `cbl_debug`、`cbl_debugs` | `USE FOR DEBUGGING`：そのための節の `PERFORM`（直前の文に関する条件を保持します）と、実行するかどうか。 |
| `cbl_outside_operand`、`cbl_outside`、`cbl_choose_argument` | 引数、コマンド行、環境。インタプリタも使う `cobaltite_runtime::outside` によります。 |
| `cbl_print`、`cbl_print_page` | 報告書の行とページ。 |
| `cbl_pause` | リテラル付きの `STOP`。その `DISPLAY` の後に呼ばれます。インタプリタと同じく、オペレータがいる場合だけ1行を待ちます。 |
| `cbl_receive`、`cbl_message_count`、`cbl_send_advances`、`cbl_send_lines`、`cbl_send`、`cbl_purge`、`cbl_switch_paths` | 通信モジュール。インタプリタも使う `cobaltite_mcs::cd` によります。プログラムは CD の領域を与え、その名前と方向はメタデータにあります。`ADVANCING` の行数は、意味を持つときにだけ評価されます。末尾のデータ項目については `cbl_send_advances` がそれを知らせます。 |
| `cbl_is_new`、`cbl_initial_cd` | プログラムが作り直されるときの、`INITIAL` 付きの CD の領域。実行が開始したプログラムでは、何のために実行が開始されたかを知らせます。 |
| `cbl_find_program`、`cbl_no_program`、`cbl_calls`、`cbl_enter`、`cbl_came_back`、`cbl_leave`、`cbl_cancel` | `CALL` と `CANCEL`。インタプリタも使う `cobaltite_runtime::programs` によります。`cbl_came_back` はプログラムが返すものを受け取った後、`cbl_leave` はそれを行き先に置いた後に呼ばれます。 |
| `cbl_activation`、`cbl_local` | プログラムの呼び出しごとに固有のもの：呼び出しのためにそれを最初の状態に作ることと、まだ戻っていない最後の呼び出しがそれを持つ場所。 |
| `cbl_reverse` | `BY VALUE` のコピーのバイトを逆順にします。 |
| `cbl_get_address`、`cbl_put_address`、`cbl_address_of`、`cbl_based`、`cbl_based_address`、`cbl_moved_address`、`cbl_allocate`、`cbl_free`、`cbl_forget_copy`、`cbl_beyond_address`、`cbl_storage_gone` | ポインタ。上記を参照してください。 |
| `cbl_caller`、`cbl_caller_back` | `CALL` と外側のプログラムの `GLOBAL` 宣言手続きの前後：インタプリタと同じ呼び出し元のスタック。`MODULE-CALLER-ID` のためのものです。 |
| `cbl_described`、`cbl_described_call` | 入力の記述が述べている、存在しないプログラムの `CALL`。`cbl_described` は `CALL` が返されるものをどう受け取るか（`RETURNS_NONE` など）を受け取り、`cbl_described_call` は `RETURNING` のデータ項目を受け取ります（ない場合はヌルポインタ）。 |
| `cbl_memories`、`cbl_parameters`、`cbl_parameter_addresses`、`cbl_parameter_lengths` | プログラムと EXTERNAL レコードのメモリの場所、および記述が述べる、最初のプログラムを呼び出すときの引数。 |

ファイルに対する文は `Areas` を受け取ります。これは、ファイルがプログラムのメモリから必要とするものの構造体です： `ASSIGN` の名前（データ項目の場合）、FILE STATUS、レコード領域、そしてポインタ、長さ、`Kind` のインデックス、名前の位置からなる4つのデータ項目（RELATIVE KEY、`RECORD VARYING DEPENDING ON` のデータ項目、読み込んだ長さを受け取るデータ項目、LINAGE-COUNTER）です。ファイルが持たないものはヌルポインタです。名前、FILE STATUS、 4つのデータ項目のそれぞれの後には、パラメータの中にあるものについて `Reach` が続きます：プログラムがその全体を伴って呼び出されたかどうか、メッセージ用の名前、データ項目の終わり、パラメータの長さです。ランタイムは、そのようなデータ項目を使おうとして使えない場合に実行を終了させます。インタプリタはデータ項目を使うときになって初めてその場所を求めるからです。同じ理由で、添字付き、部分参照付き、または `OCCURS DEPENDING ON` で動かされるデータ項目は拒否します。最後のフィールドは、メタデータ中のその文の宣言手続きのインデックスです：`OPEN` の各モードの宣言手続きで、`connection::done` がそこから選びます。ランタイムがファイルに対して行うことは、インタプリタも使う `cobaltite_runtime::connection` にあります： `Connection` はモードとロックを伴うコネクタのファイル、`Opened` は順、キー付き、整列のファイル、`Shape` は開くときに知る必要があるもの（`cobaltite_ir::shape` が作ります）、`done` は状態が何をするか（続行する、宣言手続きを実行する、実行を終了させる）です。

シグネチャは `crates/cobaltite-llvm/src/emit.rs` の `DECLARATIONS` と `crates/cobaltite-native/src/lib.rs` にあります。ABI はこのバージョンの cobaltite だけのものです：古いバージョンがコンパイルしたプログラムが新しいランタイムで動くという約束はありません。

## Windows

コンパイルしたプログラムは、まだ Windows でリンクしたことがありません。分かっていることは次のとおりです：

- **コード。** LLVM IR はターゲットトリプルを持たないので、clang はそれが動いているマシン用にコンパイルします。 `tests/compile` のすべてのプログラムの IR を clang 20.1.8 で `x86_64-pc-windows-msvc` 用にコンパイルしたところ（`clang --target=x86_64-pc-windows-msvc -O2 -c`）、毎回 COFF オブジェクトができました。ランタイムの呼び出しはポインタと 64 ビットまでの整数しか渡さず、二つの呼び出し規約はそれらを同じように渡します。
- **ランタイム。** Windows での `cargo build --release -p cobaltite-native` は `target\release\cobaltite_native.lib` を作り、`--native-lib` はそれを `cobaltite.exe` の隣に見つけます。ランタイムはプログラムと同じターゲット用にビルドしなければなりません： `x86_64-pc-windows-msvc` の Rust では、clang は MSVC 用にリンクし、それには Visual Studio のリンカとライブラリ（そのターゲットの Rust がいずれにせよ必要とする Build Tools）と、Windows 用の LLVM の clang が必要です。`x86_64-pc-windows-gnu` の Rust では、代わりに MinGW 用の clang が必要になるでしょう。
- **リンク。** `cobaltite compile` は Windows では clang に `-lws2_32 -luserenv -lntdll -lbcrypt -ladvapi32 -lkernel32` を与えます。これらは何も試す前に書いたもので、そのマシンで Rust の標準ライブラリが必要とするものと照らし合わせて確認する必要があります：

      cargo rustc --release -p cobaltite-native --crate-type staticlib -- --print native-static-libs

  これはライブラリを一覧表示します。`compile.rs` に足りないものはそこに追加してください（`dbghelp` が含まれることがあります）。Rust のライブラリは DLL の C ランタイム（`/MD`）に対してビルドされますが、 MSVC 用の clang は、指示しない限り静的なもの（`libcmt`）をリンクします：`libcmt` がほかのライブラリと衝突するとリンクが警告する場合や、C ランタイムのシンボルで失敗する場合、clang には `-fms-runtime-lib=dll` が必要です。これは、その一覧の `/defaultlib:msvcrt` が表すオプションです。
- **プログラム。** clang が `-o prog` に `.exe` を付けるかどうかはまだ確認していません。`-o prog.exe` が安全な名前です。`tests/compile.rs` と `tests/nist.rs` はプログラムに `.exe` なしの名前を付けているので、そこで確認が必要です。MSVC のリンカはストリップしないので、Windows では `-s` を与えません。プログラムは引数を Rust のライブラリから（`GetCommandLineW`）受け取り、`cobaltite run` が使うパスと変数でファイルを見つけます。

試すには：cobaltite とランタイムをビルドし、clang を `PATH` に置くか `COBALTITE_CLANG` に指定して、 `cargo test --release -p cobaltite-cli --test compile` を実行します。これは `tests/compile` のプログラムをコンパイルして実行し、`cobaltite run` と比較します。

## テスト

- `apps/cobaltite-cli/tests/compile.rs` は、`tests/compile` のプログラムをコンパイルして実行し、その出力、メッセージ、終了コード、ファイルが `cobaltite run` のものと同じであることを確認します。サポートされていないものが報告されることも確認します。
- `COBALTITE_NIST_COMPILE=1` を指定すると、`tests/nist.rs` は COBOL 85 テストスイートのプログラムを `cobaltite run` で実行する代わりにコンパイルします。コンパイルされたものは `cobaltite run` の表の行を出さなければなりません。`target/tmp/nist-compiled/<dialect>/messages.tsv` は、残りのプログラムのコンパイルを妨げているものを、妨げているプログラムの数とともに示します。

      COBALTITE_CLANG=…/clang COBALTITE_NIST_COMPILE=1 COBALTITE_NIST=NC \
          cargo test --release -p cobaltite-cli --test nist -- --nocapture

どちらもまずランタイムをビルドし、clang がない場合はスキップされます。
