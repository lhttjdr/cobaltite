# アーキテクチャ

このページは Cobaltite の構成を示します。システム全体の層と、ソースが通る段階です。

関連：[README](../../../README.ja.md#アーキテクチャ) · [開発とデリバリーのシステム](delivery.md) · [input](../using/input/README.md) · [graph-export](../ai/graph-export/README.md) · [java](../translation/java.md) · [native](../translation/native.md) · [文書の目次](../README.md#文書の目次)

## 層

![全体アーキテクチャ](../../start/architecture.svg)

システム全体を、フロントエンドからミドルウェアとデータベースの代役まで 6 層で示します。説明は README の[アーキテクチャ](../../../README.ja.md#アーキテクチャ)にあります。

## 処理パイプライン

![Cobaltite の処理パイプライン](../../start/pipeline.svg)

ソースは上から下へ一列の段階を通ります。各段階は左から入力を受け取り、右へ出力を渡します。

- **行と指令**（`cobaltite-cobol`）：ソース形式、`$SET` や `>>` などのコンパイラ指令、条件付きコンパイル、プログラム領域、コメント。
- **COPY と REPLACE**（`cobaltite-parser` の前処理）：登録集のパスと組み込みの登録集から `COPY` と `EXEC SQL INCLUDE` を取り込み、継続行を処理し、続いて `REPLACING` と `REPLACE`。順序は `crates/cobaltite-parser/src/tokens.rs` の `cobol_tokens` のとおりです。
- **パーサ**：COBOL、SQL、CICS の `.kg` 文法を使うアイランド パーサ。文法が知らない部分は読み飛ばして報告します。
- **意味モデル**（`cobaltite-semantics`）、コンパイラ規則とともに：レコード レイアウト、名前、制御の流れ、データの使用、呼び出し。確かに分からないものは省くか不確かと示し、推測はしません。
- **中間表現**（`cobaltite-ir`）：すべてか無か。サポートしないものはエラーで、プログラムは実行されません。
- **バックエンド**：インタプリタ、ネイティブ コンパイラ（LLVM、[native.md](../translation/native.md)）、Java への翻訳（[java.md](../translation/java.md)）。Java への翻訳は構造を構文木から、意味を中間表現から取ります。3 つとも[入力の記述](../using/input/README.md)を使います。インタプリタは `--input`、コンパイルしたプログラムと Java は環境変数 `COBALTITE_INPUT` で与えます。

途中の出力：

- [フォーマッタ](../using/formatter.md)。前処理なしでファイルそのものを解析します。
- `check` と [lint](../using/lint.md)。ツールとエージェント向けの [JSON](../using/json.md) があります。
- `analyze` の [CFG と DFD のエクスポート](../ai/graph-export/README.md)。単位ごとに増分で更新します。

Cobaltite の開発とデリバリーに使う機械とサービスは[開発とデリバリーのシステム](delivery.md)にあります。
