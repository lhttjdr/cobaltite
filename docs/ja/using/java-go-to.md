# Java に変換したプログラムが、以前は終わっていた所で先へ進む場合

変換したプログラムが、Cobaltite の古い版のときより多くのことをするときに知っておくことです。

関連：[Java ランタイムの索引ファイル](java-files.md) · [すべての文書](../README.md)

**Java でも、文のどの句の中の `GO TO` もその段落へ進みます。`cobaltite run` と同じです。** 句が下のどれかで、ほかにその段落へ至る道がないとき、古い版の Java コードはメッセージを出さずにそこでプログラムを終えていました。

## 影響を受けるプログラム

`cobaltite java` で変換したプログラムだけです。`run` とコンパイルしたプログラムは正しく動いていました。`GO TO` が次のどれかの中にあり、最初の段落の前か、ほかにその段落へ至る道のない節にあるものです：

- `SEARCH` と `SEARCH ALL` の `WHEN`
- `WRITE` の `AT END-OF-PAGE`
- 定数でプログラム名を書いた `CALL` の `ON EXCEPTION` または `ON OVERFLOW` で、そのプログラムが与えたプログラムの中にないもの

古い Java コードには、その段落に `Nothing performs this` という注釈があります。

## 例

```cobol
       identification division.
       program-id. prices.
       data division.
       working-storage section.
       01 codes          pic x(6) value "A10B20".
       01 table-of-codes redefines codes.
          03 entry-of    occurs 2 indexed by x.
             05 code-of  pic x.
             05 price    pic 99.
       procedure division.
           set x to 1.
           search entry-of
               when code-of(x) = "B" go to found
           end-search.
           display "no such code".
           stop run.
       found.
           display price(x).
           call "PRTPRICE"
               on exception go to no-printer
           end-call.
           stop run.
       no-printer.
           display "not printed".
           stop run.
```

`PRTPRICE` はありません。`cobaltite run`、コンパイルしたプログラム、Java はどれも次を表示します：

```text
20
not printed
```

古い版の Java コードは何も表示せず、状態 0 で終わっていました。

## 対処

- `cobaltite java` でプログラムを変換し直し、Java コードをコンパイルします。COBOL のソースはそのままです。
- 古い Java コードが書いたファイルなどの結果を確認してください。このような `GO TO` の後の文は実行されていませんでした。
