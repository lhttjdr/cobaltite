# 文書の目次

[English](../README.md) · [简体中文](../zh/README.md) · 日本語

すべての文書を章ごとに、1 つにつき 1 行で挙げます。この目次は英語版 [docs/README.md](../README.md) に対応します。

関連：[README](../../README.ja.md) · [compatibility](dialects/compatibility/README.md) · [todo](../todo.md)

## 1. はじめに

- [README](../../README.ja.md#cobaltite)：Cobaltite が何をするか、方言、コマンドライン、クレート、テスト。
- [アーキテクチャ](start/architecture.md)：システム全体の 6 層構成と、ソースの処理パイプライン。

## 2. 使い方

- [コマンドライン](../../README.ja.md#コマンドライン)：`cobaltite` のコマンドとよく使うオプション。
- [デスクトップアプリケーションとプロジェクト](using/gui-features.md)：デスクトップアプリケーションのプロジェクト（`cobaltite.toml`）と、Java 版との比較。
- [input](using/input/README.md)：`cobaltite run` のプログラムの入力と `EXEC SQL`：Pro*COBOL、Oracle データベース、PL/SQL インタープリター、OpenESQL、動的 SQL の発見、Micro Focus の指令。
- [formatter](using/formatter.md)：レイアウトだけを変える `cobaltite format`。
- [lint](using/lint.md)：`cobaltite lint` とそのルール、コード、抑止。
- [json](using/json.md)：`check`、`lint`、`run`、`test` の JSON 出力。

## 3. AI とインデクサーのために

- [ai-loop](ai/ai-loop.md)：AI エージェントのフィードバック ループを、サンプル プロジェクトで演習。
- [graph-export](ai/graph-export/README.md)：`cobaltite analyze` が出力する制御フローとデータフローの JSON lines。
- [corpus](ai/corpus.md)：変更を試す公開 COBOL リポジトリ。

## 4. 実行

- [semantic-rules](execution/semantic-rules.md)：コンパイラごとの違いを記述する規則ファイル。
- [cics](execution/cics.md)：`EXEC CICS` を持つプログラムを CICS なしで実行。
- [dli](execution/dli.md)：IMS の DL/I を持つプログラムを IMS なしで実行。
- [communication](execution/communication.md)：COBOL 85 の通信モジュール。
- [precompilers](execution/precompilers.md)：プリコンパイラ、コンパイラ、方言、データベース、サブシステム。
- [mfunit](execution/mfunit.md)：`cobaltite test` による Micro Focus の単体テスト。
- [coverage](execution/coverage.md)：実行のカバレッジとそのレポート。
- [performance](execution/performance.md)：速度とメモリーの測定。

## 5. 変換とコンパイル

- [java](translation/java.md)：COBOL の Java への変換。
- [native](translation/native.md)：LLVM によるネイティブ プログラム（`cobaltite compile`）。

## 6. 方言と互換性

- [compatibility](dialects/compatibility/README.md)：方言とバージョンごとのサポート範囲。
- [compatibility-notes](dialects/compatibility-notes/README.md)：バージョンの表の個々のセルの理由と出典（注ごと）。
- [dialect-versions](dialects/dialect-versions.md)：方言のバージョンの仕組みと出所。
- [dialect-history](dialects/dialect-history.md)：各コンパイラとバージョンがいつ出たか。
- [syntax-diagrams](dialects/syntax-diagrams.md)：書き写した言語リファレンスの構文図。
- [gnucobol-layout](dialects/gnucobol-layout.md)：GnuCOBOL 3.2 のレコード配置。
- [typedef](dialects/typedef.md)：`TYPEDEF` と `SAME AS`。

## 7. 根拠と進み具合

- [evidence](evidence/README.md)：マニュアルやページを探した記録。
- [unspecified-behaviour](unspecified-behaviour.md)：マニュアルが定めていない動作を Cobaltite がどう扱うか：拒否、測定値、保証なしの受け入れ。
- [todo](../todo.md)：未解決の項目（英語のみ）。
