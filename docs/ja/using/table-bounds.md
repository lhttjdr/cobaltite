# Micro Focus：添え字が表の外にある場合

実行が `a subscript of … is …, and has to be from 1 to …` で終わるとき、または以前の版の Cobaltite ではそう終わっていたプログラムが先へ進むときに知っておくこと。

関連：[`OCCURS DEPENDING ON` のある表](occurs-count.md) · [指令](directives.md) · [すべての文書](../README.md)

**Micro Focus では、表全体の外に出る添え字だけが実行を終わらせます。`NOBOUND` を指定すると、それも終わらせません。** 以前の版の Cobaltite は指令に関係なく添え字を一つずつ検査していました。他の方言は今もそうです。

## 影響を受けるプログラム

方言は `MF` だけで、`run` と `compile` が対象です。`java` は今もこのような添え字のたびに、Java のメッセージ（`Index … out of bounds …`）で実行を終えます：まだ対応していません。ただし `NOBOUND` のときに `BOUNDOPT` が無視する桁は、同じように無視します。

| プログラムの中 | 以前の版 | 現在 |
| --- | --- | --- |
| 2 回の中に 3 回ずつある表の `B(1 I)`、`I` は 4 | 実行が終わる | `B(2 1)` と同じです：位置は表の中にあります |
| 表の外の位置、`BOUND`（省略時） | 実行が終わる | 以前と同じ |
| 同じで `NOBOUND` と `NOBOUNDOPT` を指定 | 実行が終わる | 同じレコード、またはパラメーターとして渡された記憶域の、その位置の内容。それより先では実行が終わる |
| 同じで `NOBOUND` だけを指定 | 実行が終わる | `USAGE DISPLAY` の添え字は、反復回数の桁数だけ下の桁を使う：50 回の表では 102 は 2。それでも表の外なら実行が終わる |

- `CHECK` と `SSRANGE` は `BOUND` を設定します。`NOCHECK` は `NOBOUND` を設定し、`DIALECT"ENTCOBOL"` などメインフレームの `DIALECT` も同じです。検査が必要なら、その後に `BOUND` を書きます。
- `B(1 4)` や `E(5)` のようにリテラルの添え字が自分の範囲の外にあると、どの設定でも実行の前に拒否します。
- `NOBOUND` と `NOBOUNDOPT` を指定すると、グラフはこのような文に `unknown: ["subscript"]` を付け、`check` と `lint` はそのレコードのどの項目が使われないかを示しません。
- `ODOSLIDE` を指定し、各反復の長さが変わる表は、以前と同じく添え字を一つずつ検査します。
- 受け取り側の項目では、その位置の内容が変わります。`NOBOUND` では、それがレコードの別の項目のこともあります。

マニュアル：`BOUND`（HRCDRHCDIR1H）、`BOUNDOPT`（HRCDRHCDIR1I）、`CHECK`（HRCDRHCDIR8E）、`SSRANGE`（HRCDRHCDIR6Q）。レコードの後に何があるかは書かれていないので、そこで実行が終わります。

## 例

```cobol
      $SET NOBOUND NOBOUNDOPT
       identification division.
       program-id. bounds.
       data division.
       working-storage section.
       01 g.
          03 e        pic x occurs 3.
          03 behind   pic x(3) value "XYZ".
       01 i           pic 99 value 5.
       procedure division.
           display e(i)
           goback.
```

- `behind` の 2 文字目の `Y` を表示します。
- `$SET` の行がないと、実行が終わります：`a subscript of E is 5, and has to be from 1 to 3`。
- `NOBOUND` だけでも終わります：`a subscript of E is 5, and has to be from 1 to 3: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too (HRCDRHCDIR1I)`。

表の中の表、`BOUND` の場合：

```cobol
       identification division.
       program-id. nested.
       data division.
       working-storage section.
       01 t.
          03 a          occurs 2.
             05 b       pic 9 occurs 3.
       01 i             pic 9 value 4.
       procedure division.
           move "123456" to t.
           display b(1 i).
           goback.
```

- `b(2 1)` である `4` を表示します。
- `b(2 i)` にすると実行が終わります：`a subscript of B is 4, and has to be from 1 to 3`。

## 対処

- 添え字がそれぞれの範囲内でなければならないときは、プログラムで検査してください：`if i > 3 …`。別の表の中にある表について、これを検査する指令はありません。
- 表の後にあるものに頼るプログラムでは、`NOBOUND` と `NOBOUNDOPT` の両方を設定してください。
