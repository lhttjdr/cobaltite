# 速度とメモリー：測ったことと変えたこと

この文書は英語版 [`docs/performance.md`](../performance.md) の翻訳です。正式なのは英語版です。

速度とメモリーの各改善の裏付けとなる測定です。

関連：[corpus](corpus.md) · [graph-export](graph-export.md) · [文書の目次](README.md#文書の目次)

速度とメモリーのために行った変更の裏付けとなる測定を記録し、後の変更と比べられるようにします。どの段も 1 つのコミットで、前後に測り、木と出力が変わらないことを確かめました。リポジトリ全体のスキャンの速度は [compatibility.md](compatibility.md#ソース形式と埋め込み言語)、グラフ出力の速度は [graph-export.md](graph-export.md#圧縮と速度) にあります。

測定はすべてビルドマシン（128 CPU、64 コアでコアごとに 2 スレッド）で行いました。C6 のメモリーは release ビルドで測り（heaptrack）、単体テストは debug のテストバイナリです。

## COPY の多いプログラムのメモリー（2026-12-21）

**コピーの多い解析のヒープのピークは 717.3 MB から 537.4 MB に減りました（−25%）。1 語あたり約 0.93 KB で、以前は 1.1 KB でした。** この例は実務のプログラムでの利用から来ています（[corpus.md](corpus.md#実務のプログラム2026-12-19)）：150 行の登録集を 200 回コピーし、COPY の後で 578,000 語、625 MB でした。

- プログラム：`parse_speed generate-copies N` が書き、`parse_speed time copies` が解析します。
- heaptrack で測定（`cobaltite check --preprocess`）。段の前：ヒープのピーク 704 MB、RSS 751 MB（マージ後の main では 717 MB と 757 MB）。

段の前のメモリーの行き先：

- 木の葉（`TreeBuilder::leaf`、`add_child`）：約 190 MB
- 行をトークンに分けること（`subtoken`、`from_parts`）と `ProgramArea`：約 265 MB
- 各トークンを LAND か WATER と印を付けるためにコピーしていた `WaterTagger`（`with_tag_set`）：116 MB
- `holding_push`：24 MB、`read_all` の `Vec`：約 48 MB

| 段 | ヒープのピーク | RSS | テスト |
| --- | --- | --- | --- |
| 1. LAND と WATER を、`skipped` と同じくトークンの `Cell` に置き、トークンをコピーしない（`data.rs` の `Token::with_island`） | 717.3 → 656.6 MB | 775.6 → 709.9 MB（heaptrack の RSS ピーク 824.5 → 755.5 MB） | |
| 4. `up()` でノードの子を `shrink_to_fit` し、`read_all` で容量を正確にする（ソースの `Vec` は余った領域を返す） | 656.6 → 633.8 MB | 709.9 → 688.4 MB | |
| 2. 位置を小さく：`Position` は 48 B ではなく 24 B。ファイルと行の桁は共有の `Rc<Place>` に置く（桁はタブで違うときだけ） | 633.8 → 564.5 MB | 688.4 → 625.0 MB | `position_is_small` |
| 3. 葉を小さく：トークンごとの `Tree` は 96 B ではなく 80 B。親は `RefCell` ではなく `Cell` に、子の中の位置は 2 つのフラグと並べた `i32` に | 564.5 → 537.4 MB | 625.0 → 598.5 MB | `tree_is_small`、`parent_and_place` |

- 段の番号は計画したときの順で、表は測った順に並べています。
- 段 2 と 3 の後で golden full が通りました。
- 残る最大の部分は行のトークンの分割と結合（`subtoken`、`from_parts`）です。実際の大きさのプログラムにはこれ以上は要りません：[実際の大きさのプログラムのメモリー](#実際の大きさのプログラムのメモリー2026-12-22)を参照。
- 3〜17 s、443 KB で 120 s を超えた時間は、`END-EXEC` のない `EXEC` 文から来ていました。今は線形です（[compatibility.md](compatibility.md#ソース形式と埋め込み言語)）。

## 実際の大きさのプログラムのメモリー（2026-12-22）

**実際の大きさのプログラムの解析は収まります：1 本の `check` のピークは 3,000 行で 92 MB、10,000 行で 100 MB、30,000 行で 206 MB、うち 68 MB は文法です。** これで C6 の問いには答えが出て、パーサーにこれ以上は要りません。同じコピーブックの 200 回の複写（537 MB、上記）は極端な例です。収まらないのは、大きなプログラムでの `analyze` のグラフです。

- プログラム：`parse_speed write-corpus` が書く架空の Micro Focus 向け Pro\*COBOL リポジトリ（`EXEC SQL`、カーソル、CALL、`REPLACING` で複写する共有のコピーブック）、release ビルド、ピーク RSS は `/usr/bin/time`、`tools/ai-loop/measure.py` で測定（[ai-loop.md](ai-loop.md#再解析はボトルネックか2026-12-22)）。
- `--project` なしでは同じチェックのピークは 79、85、191 MB：`--project` があると `check` と `lint` は文法をもう 1 回作る（未決事項は [todo.md](../todo.md#language-server)）。

| 内容 | 3,000 行 | 10,000 行 | 30,000 行 |
| --- | --- | --- | --- |
| 1 本の `check --project` | 92 MB | 100 MB | 206 MB |
| オプションでの 1 本の `check` | 79 MB | 85 MB | 191 MB |
| 全プログラムの `check --project`、1 本に 1 スレッド | 4.5 GB（64） | 685 MB（8） | 444 MB（2） |
| プロジェクトの `analyze` | 1.5 GB（64） | 5.3 GB（8） | 12.3 GB（2） |
| 1 本を変えた後の `analyze --base` | 238 MB | 738 MB | 5.1 GB |
| ファイルを開いて変えたプロセス（`loop_phases`） | 306 MB（16 ファイル） | 942 MB（4） | 2.6 GB（1）、ピーク 5.1 GB |

- `check --project` の各スレッドは自分の文法を作り、それぞれ約 68 MB：だから 64 本で 4.5 GB。
- 最後の行は開いたファイルについて保持されるものの上限：そのプロセスはグラフも作っており、解放したメモリーがいつもシステムに返されるわけではない。
- heaptrack は使っていない：収まるかどうかはピーク RSS で答えが出る。

## グラフの到達定義の時間（2026-12-22）

**グラフの REACHES はもうプログラムの大きさの 3 乗では増えない：30,000 行のプログラムのグラフ単位は 509 s から 21 s に、そのようなプログラム 2 本の `analyze` は 539 s から 43 s になった。** 残る時間はグラフ自体とともに増え、グラフの REACHES 辺はプログラムの大きさの 2 乗で増える（3,000、10,000、30,000 行でグラフは 60,000、571,000、480 万行）。どの大きさでもグラフ 1 行あたり約 3〜4 µs で、ほとんどは JSON の組み立てと圧縮である。

- `cobaltite_graph::data::reaches` の変更：書き込みを、それがある記憶域（プログラム、次に REDEFINES をたどった後のレベル 01 または 77 の項目）で並べ、その中ではレコードをたどったときの位置で並べる。1 つの記憶域の書き込みは連続したビットの範囲になり、項目全体への書き込みが置き換える書き込みはその中の部分範囲になるので、kill 集合はもう書き込みのすべての組を比べない。データフローはノードを逆後順で処理し、読み取りは自分の記憶域のビットだけを見る。
- 出力は同じ：3,000、10,000、30,000 行のプログラムの `analyze` のグラフは変更前とバイト単位で同じ（違うのは `manifest.json` の実行ファイルのハッシュだけ）で、グラフのテスト（`cobaltite-cli --test graph`）は期待ファイルを変えずに通る。
- ビルドマシン（c7a.32xlarge）で release ビルドで測った。プログラムは [実際の大きさのプログラムのメモリー](#実際の大きさのプログラムのメモリー2026-12-22) と同じ（`parse_speed write-corpus`、3,000 行と 10,000 行を各 8 本、30,000 行を 2 本）。`loop_phases` は `tools/ai-loop/measure.py` が実行する cobaltite-backend の例で、`analyze` は `/usr/bin/time` で測った。
- 変更後の 30,000 行の `analyze` の perf：`reaches` はサンプルの 4%、deflate が 16%、残りはほとんど JSON と単位ファイルの書き出し。

| 項目 | 3,000 行 | 10,000 行 | 30,000 行 |
| --- | --- | --- | --- |
| 1 プログラムのグラフ単位（`loop_phases`、各編集の中央値） | 323 → 190 ms | 8.8 → 2.0 s | 509 → 21 s |
| プロジェクトの `analyze` | 2.14 → 2.03 s（8） | 16.96 → 10.24 s（8） | 539 → 43.3 s（2） |
| `analyze` のピーク RSS | 894 → 862 MB | 5.46 → 5.29 GB | 10.9 → 10.1 GB |

- `analyze` のメモリーは今では書き出すグラフのもので、データフローのものではない。減らすには REACHES 辺を減らす必要があり、それは出力を変える：形式 12 がそれをした（[形式 12 の大きさと時間](#形式-12-の大きさと時間2026-12-22)）。

## control と summary のレベルの時間（2026-12-22）

**10,000 行のプログラム 8 本の `analyze --level control` は 3.4 s、1.8 GB になった（以前は 7.6 s、4.8 GB）：control と summary のレベルは、書き出さない REACHES 辺をもう計算しない。** 以前はグラフ全体を作ってから REACHES の行を捨てていた。今はレベルが `full` でなければ、`cobaltite_graph::unit_with` が `reaches` のデータフローを行わない。

- 出力は同じ：両方のコーパスで、どのレベルでも `graph.ndjson` とユニットファイルは変更前のバイナリのものとバイト単位で同じ。違うのは `manifest.json` だけ（バイナリのハッシュと、それを使うユニットのキー）。
- `control_level_is_full_without_reaches`（`cobaltite-cli --test graph`）で固定：各グラフのテストプロジェクトで、control レベルのユニットファイルはどれも full レベルのものから到達定義（REACHES の行。形式 12 からは `Definitions` 頂点と `DEFINES_INTO` も）を除いたものに等しい。
- full レベルは変わらない。
- ビルドマシン（c7a.32xlarge）で測定、release ビルド、`parse_speed write-corpus` で 3,000 行と 10,000 行を各 8 本、`/usr/bin/time`、2 回の平均（full レベルは 4 回の範囲）。

| `analyze` | 3,000 行（8） | 10,000 行（8） |
| --- | --- | --- |
| `--level full` | 1.92–1.96 s、872–904 MB、変更前後で同じ | 9.78–9.97 s、4.98–5.24 GB、変更前後で同じ |
| `--level control` | 1.74 → 1.52 s、784 → 712 MB | 7.57 → 3.40 s、4.76 → 1.81 GB |
| `--level summary` | 1.64 → 1.40 s、727 → 683 MB | 7.25 → 3.25 s、4.75 → 1.83 GB |

## 形式 12 の大きさと時間（2026-12-22）

**グラフの形式 12 は、到達する書き込みの集合をそれぞれ一度だけ `Definitions` 頂点として書き、書き込みと読み取りの組ごとの `REACHES` 辺は書かない：10,000 行のプログラム 8 本の `analyze` は 4.1 s、1.8 GB になり（以前は 10.0 s、5.1 GB）、30,000 行のプログラム 2 本では 14.0 s、1.5 GB になった（以前は 42.2 s、10.2 GB）。** 時間とメモリーは `REACHES` の行を作り、持ち、圧縮することにかかっていて、計算にはかかっていなかった。それがなくなり、full レベルのコストは control レベルとほぼ同じになった。

- 情報は同じ：NIST NC と 3 つの大きさのどれでも、形式 11 の `REACHES` の三つ組は、形式 12 で `Definitions` 頂点を通して結んだものと等しい。グラフのテストプロジェクトについては `reaches_through_definitions_equal_format_11`（`cobaltite-cli --test graph`）で固定。
- ビルドマシン（c7a.32xlarge）で測定、c36d31aaa（形式 11）と形式 12 の release ビルド、`parse_speed write-corpus` と COBOL 85 テストスイートの NC のプログラム 95 本、`analyze` は既定の `-j` と gzip、`/usr/bin/time`、1 回の実行（10,000 行は 2 回）。大きさと集合の数は [graph-export.md](graph-export.md#形式-12到達定義の共有集合) にある。

| `analyze --level full` | NIST NC（95） | 3,000 行（8） | 10,000 行（8） | 30,000 行（2） |
| --- | --- | --- | --- | --- |
| 時間 | 2.25 → 2.08 s | 1.99 → 1.61 s | 10.0–10.2 → 4.1–4.2 s | 42.2 → 14.0 s |
| ピーク RSS | 841 → 846 MB | 896 → 698 MB | 5.1–5.2 → 1.8 GB | 10.2 → 1.5 GB |
| グラフの行数 | 648,275 → 493,233 | 502,857 → 134,122 | 4,730,874 → 457,207 | 9,738,084 → 394,945 |

## リポジトリ全体のスキャンのメモリー（2026-12-21）

**3,000 行のプログラム 1 本の解析のピークは 38.99 MB から 30.37 MB に減りました（−22%）。128 スレッドでそのようなプログラム 1,000 本をスキャンすると、4.1 GB でなく 2.9 GB です。** 各スレッドは自分のファイルの木を持つので、ピークはスレッド数とともに増えます。文法は共有です。

- プログラム：`parse_speed write-corpus` のコーパスの 1 本、3,000 行、`--dialect MF --preprocess -I copy`。`scan_mem`（cobaltite-parser の example）で測りました。各段は 4 本のプログラムで `parse_speed digest` を比べ（同一）、テストも通しました。
- 文法は 11.8 MB です。文法を共有したことで、スキャンは 10.7 GB から下がりました。
- スキャン全体、前 → 後：1,000 本で 128 スレッド 4.1 GB → 2.9 GB、そのうち 256 本で 32 スレッド 1.3 GB → 924 MB、8 スレッド 377 MB → 287 MB。出力と時間は同じです。

段の前のピーク時のメモリーの内訳（`check --jobs 1` の heaptrack と valgrind massif。解析は文法より 27.1 MB 上でピークになり、解析後も 16.7 MB を保持）：

- 木のノード：75,854 個、それぞれ 80 B と `Rc` の 16 B で 7.3 MB、うち 43,245 個が葉。子のリスト 0.7 MB
- トークン：42,506 個、それぞれ 3 回の割り当て（56 B の `Token` と 16 B の `Rc`、48 B の `Range` と 16 B の `Rc`、テキストの `Rc<str>`）で 7.1 MB
- 解析が確定するまで保持するストリーム（`pending`）：24 B の項目 89,216 個、容量 131,072 の `VecDeque` で 3.1 MB
- パーサーが覚えているもの（`outcomes`、`no_pairs`、`limits`、`no_limits`、それぞれ最大 10,000 項目、`get_keyword` の語）：4.4 MB
- `Items` に読み込んだソース（`with_names` と `with_statements` で 2 回）とその他：約 2 MB

| 段 | ピーク | 文法より上 | テスト |
| --- | --- | --- | --- |
| 1. `Data` は 24 バイトではなく 16 バイト：`Data::Custom` の独自データはまれなので、細い `Rc`（`CustomDataRef`）の後ろに置く。`Tree` は 80 バイトではなく 72 バイト | 38.99 → 36.50 MB | 27.13 → 24.65 MB | `data_is_small`、`tree_is_small` |
| 2. パーサーの発見は一度に 10,000 ではなく 1,000 まで保持する（`MOST_FINDINGS`）：長いファイルでその表はピークの 4.4 MB を占めていたが、今は 0.4 MB。解析は遅くならない（0.408 s → 0.398 s。今は `scan_mem` が表示する） | 36.50 → 32.69 MB | 24.65 → 20.83 MB | |
| 3. ノードの子は `RefCell` ではなく `Cell<Vec<..>>` に置く（見る間は取り出す。`Tree::with_children`）。`Tree` は 72 バイトではなく 64 バイト | 32.69 → 32.08 MB | 20.83 → 20.22 MB | |
| 4. `Parse::with_names_and_statements` は名前と定義された文のためにソースを 1 回だけ読む。以前はそれぞれの読み込みを別の `Items` として保持していた | 32.08 → 31.39 MB | 20.22 → 19.54 MB | |
| 5. トークンは 1 つだけの範囲を自分の中に持つ（`Ranges::One`）。専用の `Rc<[Range]>` には置かない。複数の範囲（継続行、置換）は `Rc` のまま。割り当てが 42,506 回減り、トークンは `Rc` 込みで 136 バイトではなく 96 バイト | 31.39 → 30.37 MB | 19.54 → 18.51 MB | `token_is_small` |

- 段 5 の後、文法の `Words` は、トークンのコピーでも同じ `Token::range_id` を使います。以前は `Rc<[Range]>` のポインターを使っていました。
- 文法より上の 18.51 MB の残り：木 6.1 MB（`Rc` 込みで 80 B のノード 75,854 個）、トークン 5.8 MB（`Rc` 込みで 96 B のもの 42,506 個、テキスト 1.0 MB）、`pending` のストリーム 2.1 MB、子のリスト 0.8 MB、その他 3.7 MB。

## 文法の照合の速度（2026-12-21）

**2 回の改善で、10,000 行の解析の命令数は 36.0 G から 32.0 G に（−11%）、`parse_speed time` の時間は 6〜13% 減りました。** 照合（1 ファイル 0.33 s）には目立つホットスポットがないので、各回で小さなコストをいくつも取り除きました。

- 20 本のプログラムで `batch` をフラットプロファイル：Parse::rewind 5.5%、base_skip 4.6%、holding_push と holding_pop 5.6%、matches 3.5%、peek 3.3%、ChoiceTable::next 2.5%、malloc と free 約 3%。
- 改善の前、10,000 行の `parse_speed time` の callgrind：10 回の解析で 36 G 命令。割り当て 2,790 万回、命令の 16% が malloc と free。Parse::matches 3.4%、accepts 1.9%、holding_push 1.6%、holding_pop 1.3%、push_frame 1.3%、rewind 1.2%、bookmark 1.0%、peek 0.9%、look_ahead 0.9%、SipHash を使う is_keyword_in_scope 1.1%、Data::drop 1.6%、Items::unshift 1.3%。

`parse_speed time` が生成するプログラム（Micro Focus、固定形式）での 5 回のうち最短：

| 行数 | 前 | 1 回目の後 | 2 回目の後 |
| --- | --- | --- | --- |
| 1,000 | 0.048 s | 0.046 s | 0.045 s |
| 8,000 | 0.392 s | 0.373 s | 0.364 s |
| 15,000 | 0.792 s | 0.703 s | 0.694 s |
| 30,000 | 1.605 s | 1.435 s | 1.394 s |

1 回目の後、コーパスの 1,000 本は `check --jobs 128` で 6.8 s でした。

### 1 回目：命令 36.0 G → 33.0 G（−8.4%）、割り当て 2,790 万 → 2,710 万

- スコープ内のキーワード（`is_keyword_in_scope`）と `Names` の集合は SipHash の `HashSet` でしたが、今は `FastSet` です（10,000 行の解析で語の検索 360 万回）。文法検査の `visiting` 集合も同じです。
- `can_match_empty_inputs` は 9,500 回の呼び出しのたびに計算し直され、スコープを読む間に 330 万回の再帰呼び出しがありました：今はノードごとに `StartsCache` に保持します。
- `comparable_eq` は ASCII を `eq_ignore_ascii_case` で比べます。`skip_other` は `comparable_cow` を使うので、大文字のリテラルで `String` を作りません。`Dispatched` の表と `keyword_memo` は `FastMap` です。
- `holding_push` はバランサーがないときもバランサーのためにトークンを複製していました。`Token::has_tag` は island だけを調べ、`balance_number` はイテレーターを作らずに数を比べます。
- 試してやめたもの：`Delayed` を、その場の 2 つのマーカーと `Rc` 内の残りにする（`Rc` ノードのリストではなく）と遅くなりました（0.048 s に対し 0.055 s）。ブックマークのたびにコピーされるためです。
- そこに残るもの：待っている開始マーカーごとの割り当て（10,000 行で 326,000 回）、`accepts` のフレームごとの割り当て（`Rc<Frame>`、236,000 回。`Around` がスタックを持つため）、解析ごとに作るトークン。

### 2 回目：命令 33.0 G → 32.0 G（−3.0%）

- `Needed::simplify`：`directive_parser` がソースの各行に問う `directive` 規則の `Needed` は 119 のテキストの木で、指令でない行に 32 回の `contains` をしていました。入れ子の `All` と `Any` をまとめ、2 回書かれたものは 1 回にし（ある `Any` の `CBL` と `PROCESS` は 3 回出ていました）、`Any` のすべての選択肢が必要とするテキストを先に問います（8 つの `$` 指令の `$` は 8 回問われていました）。今は 20 回です（テスト `needed_simplifies`）。`Needed::is_in` は 0.9 G 命令でしたが、今は 0.5 G です。
- `directive_parser` は `to_uppercase` のために大文字の行をコピーしません。
- `last_program_words`（`procedureWithoutHeader` 用）は `pending` のすべての語の `Rc<str>` を作ってから最後の 4 つを残していました：今は末尾だけを読みます（0.53 G → 0.03 G）。
- 試してやめたもの：`is_keyword_in_scope` で Scoped パーサーとその Future の本体の集合を共有する（同じものなので）。しかし Scoped 規則の本体は Future ではないので、呼び出しごとに照合が 1 回増えただけでした：33.2 G で遅くなりました。

## 単体テストの時間（2026-12-21）

**ワークスペースの 163 のテストバイナリすべてが、実時間 48 s（以前は 138 s）、CPU 3,843 s（以前は 12,674 s）で動きます。** テストとそのケースは同じです。時間は CPU で決まります：128 コアでも 12,674 s には最短で 99 s かかるので、減らした CPU の 1 秒 1 秒が実時間に表れます。

- ビルドマシンで `RUST_TEST_THREADS=8` で測定。ほかの作業と共用です。開始時はコーディネーターのマージ実行で 330 s でした。
- `main` のマージ後（`nist.rs` と `sql.rs` の NIST と SQL の変更を含む）は 56 s、2 回目の後は 48 s。

| 段 | テストバイナリの CPU | 実時間 |
| --- | --- | --- |
| 開始（162 バイナリ） | 12,674 s | 138 s |
| Java ランタイムをプログラムごとではなくテストバイナリごとに 1 回コンパイル | 8,408 s | 122 s |
| `CobolParser::new` の文法をプロセスで 1 回だけ構築 | 6,239 s | 101 s |
| `javac` と `java` に `-XX:TieredStopAtLevel=1 -XX:+UseSerialGC` | 4,854 s | 88 s |
| ケースごとに 1 本のプログラムを順に動かしていたテストを最大 16 スレッドに | 4,890 s | 81 s |
| `main` をマージ：`nist.rs` と `sql.rs` の NIST スイートと SQL コンパイラー | 4,068 s | 56 s |
| JDK のコンパイラーを、プログラムごとの `javac` プロセスではなく、テストスレッドごとの JVM に | 3,843 s | 48 s |

各段で変えたこと：

- Java のテストは、テストのたびに 30,000 行の Java ランタイムを `javac` でコンパイルし直しており、1 回 15 s の CPU でした。JVM のフラグは短い実行向けで、JIT のコンパイルが減り、`javac` 1 回が 15.6 s から 2.8 s になりました。
- `CobolParser::new` はテストケースのたびに文法を構築し直しており、1 回約 0.4 s の CPU でした。
- 複数スレッドで動かすことで、最後の列のケースは実時間 49〜98 s から 2〜16 s になりました：`rules.rs`、`semantics.rs`、`unit_test.rs`、`dialects.rs`、`backend/tests/changes.rs`、それ以前に `compile.rs`、`format.rs`、`diagrams.rs`。これらは `tests/parallel/mod.rs`（`COBALTITE_TEST_JOBS` または 16 スレッド）を共有します。
- `cobaltite-java` の Java テストはプログラムごとに `javac` を起動しており、起動に 0.3 s 以上、ランタイムを classpath に置いて約 1 s の CPU がかかりました：155 回のコンパイルが `objects` の CPU 183 s の大部分でした。今はテストスレッドごとの JVM にある小さな `Compiler` が、`ToolProvider.getSystemJavaCompiler()` と同じオプションでコンパイルします：`objects` は 64 s（うち 31 s がコンパイラーの JVM）、Java テストは 739 s に対し 498 s です。上の 4,068 s と 3,843 s には、テストが動かしたままにする JVM（`sql.rs` のコンパイラーと `common/mod.rs` のもの）が含まれます。
- `crates/cobaltite-parser/tests/changes.rs` と `gnucobol_words.rs` の 2 つのテストはケースを順に変えて試していましたが、今は最大 16 スレッドで動きます。フォーマッターのテストはテストごとにパーサーの文法を構築していましたが、今は文法を 1 回だけ構築する `CobolParser::new` を使います。
- debug ビルドの `nist` を、単独で `COBALTITE_GOLDEN=full`、テストハーネスの 8 スレッドで：60.3 s → 9.7 s。`water_of_the_recovery` はスイートのすべてのプログラムを 1 スレッドで解析していました（59.9 s、何も見つからず）。今は複数スレッドで解析します（4.7 s）。各方言のプログラムは最大 32 スレッドで動きます（以前は 16、最初は 128）。
- `sql.rs` の Java 部分（109 テスト、626 プログラムを Java で実行）、`RUST_TEST_THREADS=8`：実時間 57.7 s → 15.7 s、CPU 735 s → 110 s。プログラムごとの `javac` の起動に 0.3 s 以上かかっていました：今はコンパイラーが専用の JVM に常駐し（最大 8 つ、中は JDK のコンパイラー、1 プログラム 20 ms）、Java のソースが同じプログラムは 1 回だけコンパイルします（626 のうち 498）。
- `backend/tests/backend.rs`：`whole_cobol85_suite` はスイートの 500 ファイルを順に解析しており、`COBALTITE_GOLDEN=full` で実時間 47.8 s、これがバッチ全体の実時間でした。今は最大 16 スレッドで、それぞれ専用のバックエンド（バックエンドは専用のワーカースレッドで解析）で解析します：単独で 4.1 s、19 テスト。

残っているもの：

- CPU の大部分は COBOL の解析と実行です：`nist`（1,063 s、`nist.rs`）、`compile`（520 s、`compile.rs`）、`format`（301 s：ケースごとにスイート全体を整形し、比較のため各形式を解析し直す）、`diagrams`（227 s：文法の spec）、`sql`（158 s、`sql.rs`）、`unit_test`（158 s）、`rules`（98 s）、`dialects`（71 s）。`backend` は 1 スレッドで CPU 54 s です。
- CLI のテストが起動する `cobaltite` コマンドは、プロセスごとに組み込みの文法を構築します。debug ビルドで約 0.3 s の CPU です。これが最後に残る繰り返しの準備で、テストはプロセス間でこれを共有できません。
- `RUST_TEST_THREADS=8` の代わりに 16 にすると 87 s：効果はありませんでした。

## リリーステストの時間（2026-12-21）

**マージテストの 3 つのリリース段階は、単独でそれぞれ 2〜24 s です。以前は 23〜146 s でした。** これらは単体テストと同時に、すべて `COBALTITE_GOLDEN=full` で動きます：golden、NIST Java（`COBALTITE_NIST_JAVA=1`）、NIST コンパイル（`COBALTITE_NIST_COMPILE=1`）。56c8809fd のバッチ（155）では NIST Java 85 s、NIST コンパイル 58 s、golden 9 s、バッチ全体で 85 s でした。

| 段階 | 最初 | 今 | 変えたこと |
| --- | --- | --- | --- |
| golden | 22.6 s | 1.9 s | ファイルを最大 16 スレッドで検査 |
| NIST コンパイル | 78 s | 20.9 s | ランタイムを共有ライブラリに、`--optimize 0`。CPU 2,060 s → 900 s |
| NIST Java | 146 s | 23.6 s | ランタイムを方言ごとに 1 回コンパイル、32 スレッド、コンパイラーを JVM に常駐、`java` に `-XX:TieredStopAtLevel=1 -XX:+UseSerialGC`。CPU 16,900 s → 1,900 s |

- golden：1 つのパーサーがファイルを順に検査していました。今はスレッドごとに 1 つです（`tests/parallel`）。
- NIST コンパイル：各プログラムが 169 MB の静的アーカイブを clang `-O2` でリンクしていました（リンクに 0.5 s、大きなプログラムで 2 s、`-O0` なら 0.8 s）。`cobaltite compile --optimize <level>` はそれを clang に渡し（既定は -O2）、`--native-lib` は共有ライブラリでもよく、テストは `libcobaltite_native.so` を 1 回だけ作って `--optimize 0` でリンクします。
- NIST Java：各プログラムが 622 KB の `Cobol.java` をコンパイルし直していました（ランタイムを 1 回だけコンパイルして 146 s → 51 s）。方言ごとに 16 スレッド → 32（41 s）。各プログラムが起動に 0.3 s 以上かかる `javac` を起動していました：今はコンパイラーが専用の JVM に常駐し、方言ごとに 8 つ、1 プログラム 20 ms でコンパイルします（23.6 s）。同じ変更の後、debug の `nist` バイナリは単独で 85 s → 9.7 s でした（上記）。
- これらの変更の作業ツリーでマージスクリプトを実行（163 の debug テストバイナリ、実行中にビルド：54 s、golden、NIST Java、NIST コンパイル。Oracle なし）：合計 110 s、テスト 110 s、golden 3 s、NIST Java 40 s、NIST コンパイル 79 s。163 バイナリの 2,219 テストがすべて通りました。
- 実時間で残る最も遅いバイナリは `backend`（1 スレッドで 48 s）、次が `sql.rs` の Java 部分（37 s）と `compile`（33 s）です。
