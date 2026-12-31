# Hitachi COBOL2002 のプログラムの実行

`run`、`compile`、`java` が `--dialect HITACHI` と `HITACHI64` のプログラムをどう扱うか。

関連：[ファイルにある規則](../execution/semantic-rules.md) · [自分の規則ファイル](rule-files.md) · [互換性](../dialects/compatibility/README.md) · [全文書](../README.md)

**これらのプログラムはまだ実行できません。** `run`、`compile`、`java` は、何かを実行する前に `it is not known how HITACHI executes programs` または `it is not known how HITACHI64 executes programs` というメッセージで拒否します。指令や点の受け入れでは変わりません。足りない規則をすべて与える[自分の規則ファイル](rule-files.md)だけが変えられます。`check`、`lint`、`format`、`layout`、`analyze` は読み取れます。
