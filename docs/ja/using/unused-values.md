# `check` や `lint` が使われない値について違うことを言うとき

プログラムを変えていないのに、`cobaltite check` や `cobaltite lint` の指摘 `DAT001`、`DAT003` が古い版の Cobaltite より増えた、または減ったときに知っておくことです。

関連：[lint](lint.md) · [グラフ](../ai/graph-export/README.md#古い版が書いたグラフ) · [文書の目次](../README.md#文書の目次)

**指摘は、文がその項目に実際に行うことに従います：PL/SQL が読むだけのホスト変数には値が必要で、呼ばれるプログラムやメソッドが受け取る項目は使われたものとします。** プログラムの実行は以前と同じで、違うのは指摘だけです。

## 影響を受ける文

| 文 | 古い版 | 現在 |
| --- | --- | --- |
| Pro\*COBOL：`EXEC SQL CALL` や PL/SQL ブロックで読まれるだけのホスト変数（`:A + 1` など） | 指摘なし | 項目が値を得ることがなければ `DAT003` |
| Pro\*COBOL：ホスト変数に値を与えるだけの PL/SQL ブロック（`:A := 1` など） | 指摘なし | その値が使われなければ `DAT001` |
| Pro\*COBOL：`EXECUTE ... USING` のホスト変数で、準備したテキストが値を与えうるもの：PL/SQL ブロック、`CALL`、`RETURNING`、またはファイルの中でリテラルでないテキスト | ほかで値を得なければ `DAT003` | 指摘なし |
| Micro Focus：`INVOKE` の `RETURNING` の後の項目 | ほかで使われなければ `DAT001` | 指摘なし：メソッドが項目をその値とともに受け取る |
| RM/COBOL：`CALL` の `GIVING` の後の項目 | ほかで使われなければ `DAT001` | 指摘なし：プログラムが項目をその値とともに受け取る |

- ストアドプロシージャの引数（`CALL P(:A)` の `:A` など）は読まれることも書かれることもあるので、指摘はありません。
- 根拠：Pro\*COBOL Programmer's Guide 10.2 の 6-3 ～ 6-9、6-16、9-22、HRLHLHDPF602、RM/COBOL Language Reference 12 の p. 283。

## 新しい指摘：Pro\*COBOL

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 amount  pic 9(4).
       01 result  pic 9(4).
       01 total   pic 9(4).
       procedure division.
       main-paragraph.
           exec sql call p1(:amount + 1) end-exec
           exec sql execute
               begin :result := 1; end;
           end-exec
           move 1 to total
           display total
           stop run.
```

| 項目 | `cobaltite check --dialect MF --sql oracle` | 古い版 |
| --- | --- | --- |
| `amount` | `AMOUNT is used, but never given a value` | 指摘なし |
| `result` | `RESULT is given a value, but it is never used` | 指摘なし |

文の前で `amount` に値を与えてください。`result` は文の後で使うか、取り除いてください。意図どおりなら、その行で規則を無効にします（[lint](lint.md)）。

## なくなった指摘：Pro\*COBOL

```cobol
       identification division.
       program-id. prep.
       data division.
       working-storage section.
       01 result  pic 9(4).
       procedure division.
       main-paragraph.
           exec sql
               prepare s1 from 'begin :x := 5; end;'
           end-exec
           exec sql execute s1 using :result end-exec
           display result
           stop run.
```

古い版：`RESULT is used, but never given a value`。`cobaltite check --dialect MF --sql oracle` は `result` について指摘しません：ブロックが値を与えます。

## なくなった指摘：Micro Focus

```cobol
       identification division.
       program-id. inv.
       environment division.
       object section.
       class-control.
           chararray is class "chararry".
       data division.
       working-storage section.
       01 obj    object reference.
       01 result pic 9(9) comp-5.
       procedure division.
           invoke chararray "new" returning obj
           move 1 to result
           invoke obj "size" returning result
           stop run.
```

古い版：`RESULT is given a value, but it is never used`。`cobaltite check --dialect MF` は `result` について指摘しません。

## なくなった指摘：RM/COBOL

```cobol
       identification division.
       program-id. giv.
       data division.
       working-storage section.
       01 result pic s9(4) binary.
       procedure division.
       main-paragraph.
           move 1 to result.
           call "sub" giving result.
           stop run.
```

古い版：`RESULT is given a value, but it is never used`。`cobaltite check --dialect RM` は `result` について指摘しません。
