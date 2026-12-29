# EXHIBIT が拒否されるとき、プログラムを止めるとき（Micro Focus）

この文書は英語版 [`docs/using/exhibit.md`](../../using/exhibit.md) の翻訳です。正式なのは英語版です。

Micro Focus の `EXHIBIT NAMED` や `EXHIBIT CHANGED` が拒否されるとき、または実行を終わらせるとき、何を直し、何を設定するか。

関連：[マニュアルが定めていない動作](../unspecified-behaviour.md) · [バージョンごとの対応](../dialects/compatibility/README.md) · [文書の目次](../README.md#文書の目次)

## 集団の中の項目の EXHIBIT NAMED

**文が項目を修飾していないかぎり、プログラムは実行の前に拒否されます。** ページは、示す名前を “including any qualifiers” としていますが（HRLHLHPDF906）、文に書かれていない修飾語も含むかどうかは述べていません。

このプログラムは拒否されます。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-REC.
          05 PRICE PIC 9(3) VALUE 12.
       PROCEDURE DIVISION.
           EXHIBIT NAMED PRICE
           GOBACK.
```

メッセージの始まりは次のとおりです。

```text
not supported: EXHIBIT NAMED PRICE, which is in a group and is not qualified: whether PRICE OF ORDER-REC is shown is not known (URR065
```

**書き方：** 名前に、その集団の 1 つを付けます。書かれていないものも含めて、すべての集団が示されます。

```cobol
           EXHIBIT NAMED PRICE OF ORDER-REC
```

次のように表示します。

```text
PRICE OF ORDER-REC = 012
```

**プログラムを直せないときの設定：** 同じ行を表示し、どのマニュアルも保証しないという警告を出します。

```
cobaltite run --dialect MF --unspecified URR065=unguaranteed PRICES.cbl
```

プロジェクト全体なら `cobaltite.toml` に書きます。

```toml
[unspecified]
rules = { URR065 = "unguaranteed" }
```

- どの集団にも入っていない項目には、どちらも要りません。
- 添字の付いた項目や項目の一部は、`NAMED` では `URR066` で拒否され、受け入れる設定はありません。別の項目に転記するか、`NAMED` のない `EXHIBIT` を使ってください。

## CANCEL の後の EXHIBIT CHANGED

**実行はその文で終わります。それまでに表示したもの、書いたものは残ります。** `EXHIBIT CHANGED` は “since the last execution” から変わったものを表示します（HRLHLHPDF906）。そのプログラムの `CANCEL` や、`INITIAL` プログラムの再度の呼び出しが、前の実行を忘れさせるかどうかを述べるページはありません。

このプログラムは `N = 1` を表示し、2 回目の呼び出しで止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLER.
       PROCEDURE DIVISION.
           CALL "COUNTS"
           CANCEL "COUNTS"
           CALL "COUNTS"
           DISPLAY "end"
           GOBACK.
       END PROGRAM CALLER.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           EXHIBIT CHANGED NAMED N
           GOBACK.
       END PROGRAM COUNTS.
```

メッセージの始まりは次のとおりです。

```text
not supported: EXHIBIT CHANGED which was executed before its program was canceled, or the INITIAL program called again: whether it compares with the values of before is not known (URR067
```

**書き方：** `CANCEL` を取り除くか、毎回その項目を表示する `EXHIBIT NAMED` を使います。

**プログラムを直せないときの設定：** 最後に表示した値を `CANCEL` の後も保ち、警告を出します。

```
cobaltite run --dialect MF --unspecified URR067=unguaranteed CALLER.cbl
```

プロジェクト全体なら `cobaltite.toml` に書きます。

```toml
[unspecified]
rules = { URR067 = "unguaranteed" }
```

次のように表示します。

```text
N = 1
end
```

## 実行できる場所

- `run` とコンパイルしたプログラムは、上のすべての形を実行します。Java では `EXHIBIT CHANGED` はまだないため拒否されます。
- 指令 `OUTDD` があると、行は `DISPLAY` のものと同じようにそのファイルに書かれます（[指令の効果](../dialects/compatibility/option-effects.md)）。
