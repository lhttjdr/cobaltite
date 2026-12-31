# ANY LENGTH：長さが引数の長さになる仮引数

Micro Focus のプログラムの `LINKAGE SECTION` にある `01 P PIC X ANY LENGTH.` は、仮引数 `P` の長さを `CALL` ごとに引数の長さにします（HRLHLHPDF403）。`LENGTH OF P` と `FUNCTION LENGTH (P)` はその呼び出しの長さを返し、`P` への `MOVE` はその文字だけを変えます。

関連：[最大回数のない表](occurs-unbounded.md) · [データ記述](../dialects/compatibility/README.md) · [すべての文書](../README.md)

## 使えるもの

- Micro Focus のみ：内部プログラムは Visual COBOL と Enterprise Developer 2.1 から 4.0（Net Express 4.0 も）、最外部プログラムは 5.0 から（HRLHLHPDF403）。
- `cobaltite run` とコンパイル済みプログラムが実行します。Java はクラスを書く前にプログラムを拒否します：`not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it`。
- `P` は見出しの `USING` の後にあるレベル 01 の `PIC X` 仮引数で、`BY REFERENCE` です。この仮引数を持つプログラムは別の COBOL プログラムから呼ばれます：実行の最初のプログラムとしては `S has the parameter P with ANY LENGTH, so it has to be called by another program (HRLHLHPDF403)` で拒否されます。

## 例

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 given         pic x(7) value "1234567".
       procedure division.
           call "how-many" using given
           call "how-many" using by content "abc"
           stop run.
       end program shows.

       identification division.
       program-id. how-many.
       data division.
       working-storage section.
       01 k             pic 9(4).
       linkage section.
       01 p             pic x any length.
       procedure division using p.
           move function length (p) to k
           display "length " k ": [" p "]"
           move "z" to p
           goback.
       end program how-many.
```

出力：

```
length 0007: [1234567]
length 0003: [abc]
```

`p` への `MOVE` は引数の文字だけを埋めます。引数の後ろの記憶域はそのままです。

## 拒否されるもの

- `P` を `CALL` の引数（`BY CONTENT` とその一部を含む）や `RETURNING` の後に置く場合、節へ `BY REFERENCE` で渡す場合：`P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that`。節には `not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that`。固定長の項目へ `MOVE` してから渡してください。
- 長さが `OCCURS DEPENDING ON` で決まる引数、および DBCS 文字の項目：`not supported: T as the argument for P of S, which has ANY LENGTH: its length depends on an OCCURS DEPENDING ON, and it is not settled which of its lengths counts; pass a part with a length, as T (1:n)`。`T (1:n)` や `T (1:3)` のように長さのある部分を渡してください。
- `EXEC SQL`、CICS プログラム、`XML GENERATE` や `JSON GENERATE` に `P` を置く場合、およびそのアドレス（`ADDRESS OF`、`SET ADDRESS OF`）：いずれも `ANY LENGTH` と、そこではまだ Cobaltite が対応していないことを示すメッセージで拒否されます。別の書き方は示されません。画面（`DISPLAY AT`、`ACCEPT AT`）の場合、メッセージは長さのある項目へ `MOVE` してそれを表示するよう求めます。ユーザー関数の引数の場合は、仮引数と同じ記述の項目へ `MOVE` してそれを渡すよう求めます。
- `BY VALUE` の仮引数、`RETURNING` の後、`ENTRY` 文が名指す仮引数、`STICKY-LINKAGE`、再定義、`PICTURE` と `USAGE` 以外の句があるもの、`PICTURE X(n)`：句のページのとおりに拒否されます（HRLHLHPDF402、HRLHLHPDF403、HRLHLHPDF40K）。
- 他の方言：`not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet`。
- Java では、長さを別の引数として渡し、項目を固定の picture か `OCCURS UNBOUNDED` の表として宣言します。3.0 からは三つの方法すべてが実行します（[最大回数のない表](occurs-unbounded.md)）。

## 制限

- まだ対応していないもの：Java、ユーザー関数、`PIC N`、`ENTRY` と `RETURNING` の後の部分、画面、`EXEC SQL`、CICS、XML、JSON。
- `OCCURS DEPENDING ON` の引数と DBCS 文字の引数はページが決めていないため拒否されます。
