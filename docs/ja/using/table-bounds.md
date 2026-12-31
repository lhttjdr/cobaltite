# Micro Focus：添え字が表の外にある場合

実行が `a subscript of … is …, and has to be from 1 to …` で終わるとき、または以前の版の Cobaltite ではそう終わっていたプログラムが先へ進むときに知っておくこと。

関連：[`OCCURS DEPENDING ON` のある表](occurs-count.md) · [指令](directives.md) · [すべての文書](../README.md)

**Micro Focus では、表全体の外に出る添え字だけが実行を終わらせます。`NOBOUND` を指定すると、それも終わらせません。** 以前の版の Cobaltite は指令に関係なく添え字を一つずつ検査していました。他の方言は今もそうです。

## 影響を受けるプログラム

方言は `MF` だけで、`run` と `compile` が対象です。`java` も `NOBOUND` と `NOBOUNDOPT` を指定すると同じように動き、`NOBOUND` のときに `BOUNDOPT` が無視する桁も同じように無視します。`BOUND` のときも、レコードを文字として持つなら（下記）、同じように動きます。表が Java の配列なら、今も自分の範囲の外にある添え字のたびに、同じメッセージで実行を終えます：まだ対応していません。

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
- `CALL` や `INVOKE` の `RETURNING` の後の項目も、ほかの場所と同じ規則です。その添え字で実行が終わるときは `CALL` の前に終わり、呼び出し先のプログラムは実行されません。
- 関数で `ALL` と並ぶ添え字が自分の範囲の外にあると、`FUNCTION SUM(B(I ALL))` のように、Java はそこで実行を終えます：まだ対応していません。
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

それ自体が表であるレコードと、`LINKAGE SECTION` にある `OCCURS 1` の基本項目、`NOBOUND` と `NOBOUNDOPT` の場合：

```cobol
      $SET NOBOUND NOBOUNDOPT
       identification division.
       program-id. storage.
       data division.
       working-storage section.
       01 r             occurs 2.
          03 c          pic x occurs 3.
       01 g             pic x(4) value "WXYZ".
       01 i             pic 9 value 5.
       procedure division.
           move "ABC" to r(1).
           move "DEF" to r(2).
           display c(1 i).
           call "given" using g i.
           goback.
       end program storage.
       identification division.
       program-id. given.
       data division.
       linkage section.
       01 e             pic x occurs 1.
       01 i             pic 9.
       procedure division using e i.
           subtract 2 from i.
           display e(i).
           goback.
       end program given.
```

- まず `r(2)` の 2 文字目の `E` を、次に `g` が渡す 4 バイトの 3 番目の `Y` を表示します。
- `subtract 2 from i.` の行がないと、`E` の後で実行が終わります：`E goes up to byte 5, but the program was called with something of 4 bytes`。

## SSRANGE より前の NOBOUND

**どの版でも、`NOBOUND` の後に `SSRANGE` を書くと、添え字の検査がまた有効になります。** 検査しないままにするには、`NOBOUND` を `SSRANGE` の後に書いてください。

```cobol
      $SET NOBOUND NOBOUNDOPT SSRANGE"1"
       identification division.
       program-id. ordered.
       data division.
       working-storage section.
       01 g.
          03 e        pic x occurs 3.
          03 behind   pic x(3) value "XYZ".
       01 i           pic 9 value 5.
       procedure division.
           display e(i)
           goback.
```

- 実行が終わります：`a subscript of E is 5, and has to be from 1 to 3`。
- 先頭の行を `$SET SSRANGE"1" NOBOUND NOBOUNDOPT` にすると、`Y` を表示します。
- `SSRANGE` のページには、直ちに `BOUND` を設定するとあります。6.0 でもほかの版でも同じです（HRCDRHCDIR6Q）。
- 直ちに設定された値は、後の指令で設定し直せます（HRCDRHCDIR0X）。そのため Cobaltite は、どの版でも `SSRANGE` の後の `NOBOUND` を有効にします。7.0 のリリースノート（00491644）からは、7.0 より前の製品では必ずしもそうでなかったと読み取れます。
- `SSRANGE` の前に `NOBOUND` を書いたプログラムが Visual COBOL 6.0 では続行し、7.0 ではエラー 153 で終わるという[利用者の報告](https://community.rocketsoftware.com/rocket-visual-cobol-28/nobound-and-ssrange-setting-in-cobol-version-7-0-21240)があります。Cobaltite はページに従うので、`MF:VC-6.0` でもこのようなプログラムは終わります。`NOBOUND` を `SSRANGE` の後に書いてください。[調べた資料](../../evidence/README.md#mf-nobound-before-ssrange)。

## 変換した Java

**以前の版が作った Java は、どの方言でも、何も伝えずに誤った要素で先へ進むことがあります。今の Java は `cobaltite run` と同じく、そこで実行を終えます。** もう一度変換し、ランタイムのクラス（`Cobol.java` など）をプログラムのクラスと一緒に置き換えてください。

| プログラムにあるもの | 以前の版が作った Java | 今の Java |
| --- | --- | --- |
| 9 桁を超える添え字、位置、長さで、値が 2147483647 より大きいもの | 最後の 32 ビットだけを見る：4294967297 は 1 になる | 実行が終わる |
| 9 桁を超える `OCCURS DEPENDING ON` の項目を、`JSON`、`XML`、`ALL` のある関数で使うもの | 同じ：4294967299 は 3 回の反復になる | 実行が終わる |
| `CALL` や `INVOKE` の引数で、添え字が表の後を指すもの | 表の後の項目が渡される | 実行が終わる。Micro Focus では、最も外側の表の中にあるものは渡される（下記） |

```cobol
       identification division.
       program-id. translated.
       data division.
       working-storage section.
       01 t.
          03 e        pic x occurs 3.
          03 behind   pic x.
       01 i           pic 9(10) value 4294967297.
       procedure division.
           move "ABCD" to t.
           display e(i).
           goback.
```

- 以前の版が作った Java は `A`、つまり `e(1)` を表示します。
- 今は実行が終わります：`a subscript of E is 4294967297, and has to be from 1 to 3`。
- プログラムの中でその数を直してください。以前の結果に戻す設定はありません。

Micro Focus で `NOBOUND` と `NOBOUNDOPT` を指定すると、以前の版が作った Java は、表の外の添え字で実行を終えます。今の Java は `cobaltite run` と同じように動き、上の最初の例は `Y` を表示します。表の後にある受け取り側の項目では、その位置の内容が変わります。検査が必要なら `BOUND` を設定してください。

Micro Focus で `BOUND` のとき、2 番目の例の `b(1 i)` のように、添え字が自分の範囲の外に出るが、最も外側の表の外には出ない場合：

- 以前の版が作った Java は、そこで実行を終えます。今の Java は `run` や `compile` と同じく `4` を表示し、そのような要素を `CALL` にも渡します。そこにある受け取り側の項目では、その位置の内容が変わります。
- そうなるのは、その例のように、Java がレコードを文字として持つ場合です：クラスに、それに対する型 `Cobol.Area` のフィールドがあります。
- それ以外では表は Java の配列で、`PIC X` の項目の表ではよくそうなり、そこで実行が終わります：まだ対応していません。`b(2 1)` と書くか、両方の添え字を計算してください。

## 対処

- 添え字がそれぞれの範囲内でなければならないときは、プログラムで検査してください：`if i > 3 …`。別の表の中にある表について、これを検査する指令はありません。
- 表の後にあるものに頼るプログラムでは、`NOBOUND` と `NOBOUNDOPT` の両方を設定してください。`SSRANGE` があれば、その後に書きます。
