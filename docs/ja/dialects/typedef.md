# TYPEDEF と SAME AS

この文書は英語版 [`docs/dialects/typedef.md`](../../dialects/typedef.md) の翻訳です。正式なのは英語版です。翻訳元はコミット `8a53b731` です。

`TYPEDEF`、`TYPE`、`SAME AS` がデータ項目に別の項目のコピーをどう与えるかを説明します。

関連：[gnucobol-layout](gnucobol-layout.md) · [semantic-rules](../execution/semantic-rules.md) · [文書の目次](../README.md#文書の目次)

`TYPE name`、`USAGE name`、`SAME AS name` を持つデータ項目は、もう一方のデータ項目にあるものすべてのコピーを得ます。それを作るのは [build.rs](../../../crates/cobaltite-semantics/src/build.rs) の `typed` と `copy` なので、その後のすべて（名前、配置、型、データの使用）は通常のデータ項目を見ます。

## 規則

cobc 3.2（`-std=default`）で測定しました。ほかのコンパイラは試していません。

- 型は使う前に記述しなければなりません。同じプログラムの中で、または `GLOBAL` であればそれを囲むプログラムの中で見つけます。
- 型そのものは文の中で名前を指定できますが、その中にあるものはできません：型 `S` の `A` はコピーを表します。その型のデータ項目が一つなら `A` で十分で、二つあればあいまいになり、`A OF X` が必要です。`A OF S` は決して定義されていません。
- 型の中の条件名、指標、`REDEFINES` もコピーされます。レベル 66 もコピーされます。cobc は型の中のレベル 66 を拒否しますが。
- データ項目は、`PICTURE`、`USAGE`、`SIGN`、`SYNCHRONIZED`、`JUSTIFIED`、`VALUE`、`EXTERNAL` を型から継承します。
- データ項目を囲む集団項目の `USAGE` は数えません。`SIGN` は、型が基本項目であれば数えますが、集団項目である型の中のデータ項目には数えません。
- 型の中の名前に対する `DEPENDING ON` は、その型のデータ項目が一つである間は機能します。複数あると cobc はその名前があいまいだと報告し、`cobaltite run` はそのプログラムを拒否します（エラーにします）。型の外の名前は常に問題なく、表のキーも同様です。
- `A` だけではあいまいな場合は `SAME AS A OF B` が必要です。
- 拒否し、`cobaltite check` が報告するもの：これらの句の一つと並ぶ `PICTURE`、`USAGE`、`SIGN`、`SYNCHRONIZED`、`JUSTIFIED`、`BLANK WHEN ZERO`、型そのものが `VALUE` を持つ場合の `VALUE`、そしてそのようなデータ項目の下の記述項。`OCCURS`、`REDEFINES`、`GLOBAL`、`EXTERNAL` は許され、型の中のデータ項目だけが `VALUE` を持つ場合の `VALUE` も許されます。規則が GnuCOBOL のものでない場合（規則ファイルの `types.add-to-types`）、これらの報告は不確かです。
- 報告しないもの：cobc は、そのようなデータ項目の直後のレベル 66 や 88 も、`PICTURE` がないというメッセージで拒否します。

## Micro Focus

型名を持つ `TYPEDEF` と `USAGE` は、Visual COBOL 11.0 のマニュアルのとおりです（HRLHLHPDF40P、HRLHLHPDF40Q）。Object COBOL 4.1、Net Express 3.0 から 4.0、Server Express 2.0 の言語リファレンス 8.1.1.22 と 8.1.1.23 にも同じ規則が英語で載っています。`SAME AS` はサポートされず（GUID-68FB85DA）、文法にも Micro Focus 用はありません。これらの規則は `MF.toml` の `types.micro-focus` と、`cobaltite-semantics` の `build.rs`、`layout.rs`、`resolve.rs` です。

- `TYPEDEF` は名前を持つ 01 レベルまたは 77 レベルのデータ項目にだけ使え、`DYNAMIC LENGTH`、`EXTERNAL`、`GLOBAL`、`OCCURS`、`REDEFINES` とは一緒に指定できません。古いマニュアルでは `SYNCHRONIZED` と `VALUE` もそこで除外しています。Visual COBOL 11.0 では `TYPEDEF` の付いたデータ項目に `VALUE` があります。
- 構文規則はレベル 01 だけとしていますが（HRLHLHPDF40P）、レベル 77 も受け付けます。呼び出しプロトタイプの例は C の基本型を「C の基本的なデータ型を COBOL の型定義にマッピングするレベル 77 のデータ項目」として宣言し（HRLHLHEXAM02 と HRLHLHEXAM01 の `sample.cpy`）、h2cpy もレベル 77 の型定義を出力し、`TYPEDEF` をレベルに結び付ける COBCH メッセージはありません（PM の裁定、T0550。検索記録は[証拠](../evidence/README.md#mf-typedef-level-77)、テストは `micro_focus_typedef_at_level_77_hrlhlhexam02` と `typedef_at_level_77_hrlhlhexam02`）。レベル 02 から 49 は拒否されます。型は基本項目のままです。その後のレベル 02 から 49 の項目は、どのレベル 77 の項目の後とも同じく拒否されます（`check.data.no-level-01`）。
- `VALUE` は型の中のデータ項目には使えません。条件名（88）は別です。`SAME AS` なしで済ませる方法を示すページ（GUID-68FB85DA）には、型のデータ項目に `VALUE` を使った例がありますが、どのバージョンの構文規則もそれを認めていません。ここでは構文規則に従います。
- `USAGE` と型名を持つデータ項目は、`BLANK WHEN ZERO`、`JUSTIFIED`、`PICTURE`、`SIGN`、`SYNCHRONIZED`、`VALUE` を持てません。同じ階層の上位レベルに明示的な `USAGE` 句があることも、下位のデータ項目があることもできません。自分よりレベル番号が大きいものは 78 を除いて一つもだめなので、66 と 88 も含みます。
- 型は使う前に定義しなければならず、同じソースファイルの中で、同じプログラムか、その前にあるプログラムのいずれかで定義します。呼び出しプロトタイプ（`PROGRAM-ID` 段落に `EXTERNAL` を持つプログラム）の中の `TYPEDEF` は、コンパイル グループのそれ以降のどのソース行からでも使えます（HRLHLHPDF40P）。コンパイル グループはコンパイラに渡されるソースファイルです（HRLHLHPDF101）。その名前の型が複数ある場合、そのデータ項目は拒否されます。
- 呼び出しプロトタイプは、データ部や節の見出しなしで記述項を、手続き部の見出しなしで `ENTRY` 文を書けます。呼び出しプロトタイプの例がそう書いています（英語の 2.1 と 3.0 から 11.0 の HRLHLHEXAM02、日本語の 2.1 から 2.3 Update 2 の HRLHLHEXAM01、Server Express 4.0 SP2 と 5.1 WrapPack 2 の lhexam02、COBOL 3.2 の Language Reference - Additional Topics（1994 年）の `sample.cpy`。`micro_focus_call_prototype_without_headers_hrlhlhexam02`、T0505）。その `ENTRY` 文と手続き部の見出しの `USING`、`RETURNING` の名前は、その例と同じく型です（`types_as_parameters_of_a_call_prototype_hrlhlhexam02`）。
- 型そのものはデータ項目ではありません。記憶域を持たず、文から名前で指定することもできません。型の中にあるものに名前があるのは、型が使われている場所だけで、そこでは修飾されます。
- 型のデータ項目は、型が持つものを持ちます。「同一の構造」であり、型に従属するものをすべてそのデータ項目の下に書いたかのようになります（HRLHLHEXAM0G）。
- 型名を持つ `TYPE` は拒否されます。Micro Focus は、管理 COBOL では .NET や JVM の型に `TYPE` を使い、`TYPEDEF` の型には `USAGE` を使います。`USAGE` という語は省略できます：`05 B STRUCT-1.`
- 型の中の `OCCURS DEPENDING ON` がその型のデータ項目を指名する場合：型の中身はその型の各データ項目の下に書かれたかのように扱われ、型自体はデータ項目ではないので、その型のデータ項目が一つの間は名前はコピーの中のデータ項目を表し、複数あると名前はあいまいで、エラーになります（HRLHLHPDF40Q の USAGE typedef-name-1。Net Express 5.0、Server Express 2.2 と 4.0 の `TYPEDEF` と `USAGE` のページにはそれ以上の記述はありません）。cobc も同じです。

## モデルの中で

- `DataItem::type_of`：型、または同じであるデータ項目。
- `DataItem::copy_of`：そのようなデータ項目の中にあるものについて、それが書かれている場所。コピーは構文ノードを元のものと共有するので、ノードからはどのデータ項目を指すのかが分かりません。
- `DataItem::value_clause`：句を `node` の下で探す代わりにこれを使ってください。型の句であることがあるからです。
- `Program::is_in_type`：データ項目が型の記述の一部にすぎないかどうか。
- 型の中の `OCCURS DEPENDING ON` では、句の中の参照は型の中のデータ項目を表し、コピーの中のデータ項目を表すのではありません。

デスクトップアプリケーションでは、型の中の名前はそのすべてのコピーの使用箇所を示し、各コピーは自分のレコードの中の場所を示します（[types.rs](../../../crates/cobaltite-api/src/types.rs) の `copy_of` と `definition`）。

## 確認の方法

- テスト：[typedef.rs](../../../crates/cobaltite-semantics/tests/typedef.rs)。
- 各データ項目のアドレスと長さを出力するプログラムを、15 の型について最大 3 か所で、cobc でコンパイルしました：`cobaltite layout` と同じオフセットと長さです。
- 型を使う GnuCOBOL 自身のテストスイートのプログラム：未定義として報告される型の名前はもうありません。
