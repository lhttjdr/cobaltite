# JSON と XML での `#` 付きのデータ名（Micro Focus）

`#pid` のようなデータ名を持つ Micro Focus のプログラムが読み書きする JSON や XML が、以前のビルドの Cobaltite と違うときに知っておくことです。

関連：[Micro Focus の JSON と XML](../dialects/compatibility/execution.md#micro-focus-の-json) · [すべての文書](../README.md)

**`--dialect MF` では、データ名の先頭の `#` は JSON と XML の名前に含まれません。** Visual COBOL 11.0 が `JSON PARSE`（AseJ0ppO6JrB4gBS5rE5FA）、`JSON GENERATE`（c5hUvFM3~REdTprn24lLIg）、`XML GENERATE`（Su1UnFQnEH6nn8hS27gU_Q）についてそう述べています。ほかの方言は変わりません。

## 影響を受けるプログラム

方言が `MF` で、名前が `#` で始まる項目をこれらの文が書き出す、または値を入れるプログラムです。

| プログラムにあるもの | 以前のビルド | 現在 |
| --- | --- | --- |
| `#pid` の `JSON GENERATE` | `"#pid":12` | `"pid":12` |
| `#pid` の `XML GENERATE` | `<#pid>12</#pid>`（正しい XML ではない） | `<pid>12</pid>` |
| `#pid` への `JSON PARSE` で、テキストが `"pid"` | 項目は元の値のままで、`JSON-STATUS` は 3 | 項目に値が入る |
| `#pid` への `JSON PARSE` で、テキストが `"#pid"` | 項目に値が入った | 項目は元の値のまま |
| 一つの集団に `pid` と `#pid` | 動いた | `not supported: two items of … with the name pid` |
| `#xml-a` の `XML GENERATE` | 動いた | `xml-a` と同じく拒否 |
| `##a` の `XML GENERATE` | 動いた | `not supported: ##A in XML, as #a is not a valid name there` |

`#1st` のように `#` の直後が数字のデータ名は、以前は `not understood` で拒否されていました。今は実行でき、名前は JSON では `1st`、XML では `_1st` です。

`a#c` のように `#` が名前の二つの文字の間にあるものは名前ではありません（HRLHLHCLANU002、HRLHLHCLANU005）。そのようなプログラムは以前と同じく実行前に拒否され、メッセージは `A#C is no name: a # can only be before a data name` になりました。`a-c` と書いてください。`01 a# PIC 9.` のように末尾にある `#` は、`A# is no name: a # can only be before a data name` で拒否されます。`DISPLAY a#` のようにその名前を使う文があるプログラムは、構文エラー `Incomplete parse` で拒否されます。

## 例

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 msg.
          05 #pid PIC 9(4) VALUE 12.
       01 TEXT-OF PIC X(80).
       PROCEDURE DIVISION.
           JSON GENERATE TEXT-OF FROM msg
           DISPLAY FUNCTION TRIM(TEXT-OF)
           XML GENERATE TEXT-OF FROM msg
           DISPLAY FUNCTION TRIM(TEXT-OF)
           MOVE '{"msg":{"pid":1289}}' TO TEXT-OF
           JSON PARSE TEXT-OF INTO msg
           DISPLAY #pid
           STOP RUN.
```

`{"msg":{"pid":12}}`、`<msg><pid>12</pid></msg>`、`1289` を表示します。

## 対処

相手が JSON で `#` を必要とするとき、または二つの項目が同じ名前になるときは、`NAME` で名前を指定します。書いたとおりに使われます。

```cobol
           JSON GENERATE TEXT-OF FROM msg NAME OF #pid IS '#pid'
           JSON PARSE TEXT-OF INTO msg NAME OF #pid IS '#pid'
```

XML には `#` の付く名前がないので、そこでは `#` のない名前を指定します。
