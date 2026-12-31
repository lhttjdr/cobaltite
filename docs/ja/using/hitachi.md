# Hitachi COBOL2002 のプログラムを実行する

`--dialect HITACHI` と `HITACHI64` のプログラムに対して `run`、`compile`、`java` がすることです。

関連：[ファイルの中の規則](../execution/semantic-rules.md) · [自分の規則ファイル](rule-files.md) · [互換性](../dialects/compatibility/README.md) · [すべての文書](../README.md)

**`HITACHI` と `HITACHI64` のプログラムは実行されます。** `HITACHI-run.toml` と `HITACHI.toml` にマニュアルの値があります：`+`、`-`、`*` の算術（小数、`ROUNDED`、`GIVING`、30 桁までの結果も含む）、比較と条件、`MOVE`、`INSPECT`、`SEARCH`、`OCCURS DEPENDING ON` を持つ表、`STRING` と `UNSTRING`、`PERFORM`、表の `SORT`、`ACCEPT FROM DATE`・`DAY`・`TIME`、およびマニュアルが挙げる関数です。`FUJITSU` は引き続き全体を拒否し、`it is not known how FUJITSU executes programs` と表示します。`check`、`lint`、`format`、`layout`、`analyze` もこれらのプログラムを読めます。

**名前とともに拒否されるもの。** 拒否には規則、ページ、代わりの書き方が付きます。拒否されるのは：除算（`DIVIDE`、`/`、`REMAINDER`）、`**`、数値関数（`run.arithmetic`）、`BINARY`・`COMP`・`COMP-4`（`run.binary-byte-order`）、`COMP-5`・`COMP-X`（`run.comp-5`）、`CALL`・`CANCEL`・内部のプログラム（`run.program-names`、`run.finding-programs`）、コンソールからの `ACCEPT`（`run.accept`）、浮動小数点（`run.floating-point`）、`RECURSIVE`（`run.recursion`）、定数付きの `STOP`（`run.stop-with-text`）、ポインタ・オブジェクト・デバッグ・`REPORT`・`SORT-RETURN`（`run.pointers`、`run.objects`、`run.debug-item`、`run.debug-subjects`、`run.reports`、`run.sort.sort-return`）、および規則ができるまでのファイルです。OpenTP1 の呼び出し（`CBLDCRPC` など）も `CALL` なので、記述に `[opentp1]` があっても拒否されます。そのようなプログラムは `--dialect MF` のようなほかの方言の規則で実行してください（[OpenTP1](input/README.md#opentp1)）。

**定数による除算は積で書く。** 商をマニュアルの桁で切る値はありません：100 で割るには `COMPUTE C = A * 0.01` と書きます。結果は 123.45 です：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9(5) value 12345.
01 c pic 9(5)v99.
01 e pic z(4)9.99.
procedure division.
compute c = a * 0.01
move c to e
display e
stop run.
```

**数の DISPLAY。** `DISPLAY` が数をどう表示するかはどのページも述べていないため、既定では拒否します（`URR070`）。編集項目には不要です：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9(2) value 5.
01 b pic 9(2) value 7.
01 c pic 9(4).
01 e pic z(2).
procedure division.
compute c = a * b
move c to e
display e
stop run.
```

コマンド行の `--unspecified URR070=unguaranteed`、またはプロジェクトの `cobaltite.toml`（`cobaltite run --project .`）に書くと、数はその桁で表示され、符号付きの項目は前に、`SIGN TRAILING SEPARATE` では後ろに符号が付き、警告が 1 回出ます。次のプログラムは 033 を表示します：

```toml
[unspecified]
rules = { URR070 = "unguaranteed" }
```

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 n pic 9(3) value 33.
procedure division.
display n
stop run.
```

符号付きの項目では同じように -012 +012 012- と表示します。このとき Java はまだ符号付きの項目を拒否し、`by the rule run.display-numbers = "sign-in-front"` と表示します：

```toml
[unspecified]
rules = { URR070 = "unguaranteed" }
```

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic s9(3) value -12.
01 b pic s9(3) value 12.
01 t pic s9(3) sign trailing separate value -12.
procedure division.
display a ' ' b ' ' t
stop run.
```

符号や小数のある数字定数はどの場合も拒否されます：引用符で囲んでください。

**略記した条件の NOT。** `>=` と `<=` の前では演算子の一部で、`<>` と `UNEQUAL TO` の前では論理演算子です（3021-3-605-60、455、456、564 ページの第 4 項）。プログラムは `not >= is the operator` と `not <> is logical` を表示します：

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 a pic 9 value 5.
01 b pic 9 value 4.
01 c pic 9 value 7.
01 d pic 9 value 3.
procedure division.
if a not >= c and d display 'wrong' else display 'not >= is the operator' end-if
if a > b and not <> c or d display 'not <> is logical' end-if
stop run.
```

**ファイルはまだ実装していません。** ファイルを持つプログラムは実行前に拒否され、ファイルが必要とする 5 つの規則を示します。メッセージは `it is not known how HITACHI executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, run.files.status and run.files.record-contains` です：

```cobol
identification division.
program-id. M.
environment division.
input-output section.
file-control.
select f assign to 'f.dat'.
data division.
file section.
fd f.
01 r pic x(3).
procedure division.
open output f
write r from 'abc'
close f
stop run.
```

5 つの規則に値があれば、ファイル名は書いたとおりに取り、最初の空白または X'00' で切ります（3021-3-602-50、124、129 ページ）。環境変数は読みません。空の名前は `OPEN` で停止し、`not supported: opening F, as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)` と表示します。`stdin`、`stdout`、`stderr` は `OPEN` で停止し、`not supported: the file F is assigned to stdin, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet` と表示します。データ項目ではなく `SD` のものでもない語は装置で、`not supported: the file F is assigned to the device SYS-01, whose path is in the environment variable CBL_SYS_01 (3021-3-602-50, p. 126), which is not done yet: write the path as a literal, or move it to a data item and assign the file to that` と拒否します。`STDOUT` と `./stdout` はその名前のファイルです。

**自分の規則ファイル。** `-BigEndian,Bin` でコンパイルしたプログラムには `binary-byte-order = "big-endian"`、`-MinusZero` でコンパイルしたプログラムには `sign-of-zero = "dropped"` を書きます：

```toml
format = 1
name = "our-run"
extends = ["HITACHI64"]

[run]
binary-byte-order = "big-endian"
sign-of-zero = "dropped"
```

`cobaltite rules --rules our-run.toml --dialect HITACHI64 --why run.binary-byte-order` で確認します。

**制限。** ファイルの終わりまたはエラーの `READ` の後、レコード領域は未定義で、それを使うプログラムは何も言われずに最後のレコードを得ます。5 バイトのレコードに `RECORD CONTAINS 5 TO 8` と書くと拒否されます。別の実行が開いているファイルは状態 93 で拒否されません。`USAGE INDEX`、`BINARY-LONG` などを含む集団項目は転記、比較、表示できません。`OCCURS DEPENDING ON` の表の後ろに項目がある集団項目への `INITIALIZE` は拒否されます。`SAMENDIO` または `SAMAADV` 付きの `CBLD_<file>` は読まれません。Java は `OCCURS DEPENDING ON` の表の後ろの項目、`URR070` の下で `DISPLAY` される符号付きの項目、表の `SORT`、および `OCCURS DEPENDING ON` を持つ集団項目への `STRING`・`UNSTRING` を拒否します。バイトが数でない項目に対するメッセージは `run` やコンパイルしたプログラムと異なります。
