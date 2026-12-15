# TYPEDEF と SAME AS

> これは英語の `docs/typedef.md` の翻訳です。正となるのは英語版です。コミット `50744e7` から翻訳しました。英語版：[typedef.md](../typedef.md)

`TYPE name`、`USAGE name`、`SAME AS name` を持つデータ項目は、もう一方のデータ項目にあるものすべてのコピーを得ます。それを作るのは [build.rs](../../crates/cobaltite-semantics/src/build.rs) の `typed` と `copy` なので、その後のすべて（名前、配置、型、データの使用）は通常のデータ項目を見ます。

## 規則

cobc 3.2（`-std=default`）で測定しました。ほかのコンパイラは試していません。

- 型は使う前に記述しなければなりません。同じプログラムの中で、または `GLOBAL` であればそれを囲むプログラムの中で見つけます。
- 型そのものは文の中で名前を指定できますが、その中にあるものはできません：型 `S` の `A` はコピーを表します。その型のデータ項目が一つなら `A` で十分で、二つあればあいまいになり、`A OF X` が必要です。`A OF S` は決して定義されていません。
- 型の中の条件名、指標、`REDEFINES` もコピーされます。レベル 66 もコピーされます。 cobc は型の中のレベル 66 を拒否しますが。
- データ項目は、`PICTURE`、`USAGE`、`SIGN`、`SYNCHRONIZED`、`JUSTIFIED`、`VALUE`、 `EXTERNAL` を型から継承します。
- データ項目を囲む集団項目の `USAGE` は数えません。`SIGN` は、型が基本項目であれば数えますが、集団項目である型の中のデータ項目には数えません。
- 型の中の名前に対する `DEPENDING ON` は、その型のデータ項目が一つである間は機能します。複数あると cobc はその名前があいまいだと報告し、`cobaltite run` はそのプログラムを拒否します（エラーにします）。型の外の名前は常に問題なく、表のキーも同様です。
- `A` だけではあいまいな場合は `SAME AS A OF B` が必要です。
- 拒否し、`cobaltite check` が報告するもの：これらの句の一つと並ぶ `PICTURE`、`USAGE`、`SIGN`、 `SYNCHRONIZED`、`JUSTIFIED`、`BLANK WHEN ZERO`、型そのものが `VALUE` を持つ場合の `VALUE`、そしてそのようなデータ項目の下の記述項。`OCCURS`、 `REDEFINES`、`GLOBAL`、`EXTERNAL` は許され、型の中のデータ項目だけが `VALUE` を持つ場合の `VALUE` も許されます。規則が GnuCOBOL のものでない場合（規則ファイルの `types.add-to-types`）、これらの報告は不確かです。
- 報告しないもの：cobc は、そのようなデータ項目の直後のレベル 66 や 88 も、`PICTURE` がないというメッセージで拒否します。

## モデルの中で

- `DataItem::type_of`：型、または同じであるデータ項目。
- `DataItem::copy_of`：そのようなデータ項目の中にあるものについて、それが書かれている場所。コピーは構文ノードを元のものと共有するので、ノードからはどのデータ項目を指すのかが分かりません。
- `DataItem::value_clause`：句を `node` の下で探す代わりにこれを使ってください。型の句であることがあるからです。
- `Program::is_in_type`：データ項目が型の記述の一部にすぎないかどうか。
- 型の中の `OCCURS DEPENDING ON` では、句の中の参照は型の中のデータ項目を表し、コピーの中のデータ項目を表すのではありません。

デスクトップアプリケーションでは、型の中の名前はそのすべてのコピーの使用箇所を示し、各コピーは自分のレコードの中の場所を示します（[types.rs](../../crates/cobaltite-api/src/types.rs) の `copy_of` と `definition`）。

## 確認の方法

- テスト：[typedef.rs](../../crates/cobaltite-semantics/tests/typedef.rs)。
- 各データ項目のアドレスと長さを出力するプログラムを、15 の型について最大 3 か所で、 cobc でコンパイルしました：`cobaltite layout` と同じオフセットと長さです。
- 型を使う GnuCOBOL 自身のテストスイートのプログラム：未定義として報告される型の名前はもうありません。
