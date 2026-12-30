# `READ INTO` の結果が変わる場合

`READ ... INTO` や `RETURN ... INTO` の結果が Cobaltite の古い版と違うときに知っておくことです：[`RECORD VARYING` がある](#record-varying-があるとき)ファイル、[レコード記述が一つでその句がない](#レコード記述が一つで-record-varying-がないとき)ファイル、[`JUSTIFIED` の付いた項目](#justified-の付いた項目やレコード)、[`SORT` や `MERGE` の後の短いレコード](#sort-や-merge-の後の短いレコードの-return-into)、[GnuCOBOL](#gnucobol)。

関連：[この規則](../execution/semantic-rules.md) · [独自の規則ファイル](rule-files.md) · [すべての文書](../README.md)

## `RECORD VARYING` があるとき

**`FD` または `SD` に `RECORD VARYING` があると、`INTO` はレコードを集団項目として転記します。文字だけを移し、変換はしません。** Cobaltite の古い版は、`MOVE` と同じようにレコードの種類に従って変換していました。

### 影響を受けるプログラム

- 方言：`IBM`、`ISO:1985`、`MF`。GnuCOBOL は[下](#gnucobol)を参照。
- ファイルに `RECORD VARYING` があるもの。Micro Focus の行順ファイルではこの句に効果がないので、`INTO` は変換します。
- 結果が変わる可能性があるのは、次の二つの場合です：
  - `INTO` の後の項目が基本項目で、数字項目か編集項目のとき。レコードは基本項目でも、集団項目でも、複数の記述があっても同じです。
  - レコードが数字項目または編集項目で、`INTO` の後の項目が集団項目ではないとき。
- `JUSTIFIED` の付いた項目は反対の側から埋まります：[下](#justified-の付いた項目やレコード)を参照。
- Micro Focus の方言では、句の許す長さが `FD` に書かれたレコードより長いと、以前は実行時エラー 163 で止まることもありました。今は処理が続きます。

これはマニュアルの定めです：Enterprise COBOL 4.2 と 6.5（READ と RETURN）と X3.23-1985（VII-45）。Micro Focus では `RETURN` のページに同じ規則があり（HRLHLHPDFB04）、`READ` のページには記述がないので、規格に従います。

### 例

このプログラムは `READ` の後の `amount` の内容を表示します：

```cobol
       identification division.
       program-id. shows.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4.
       01 r             pic 9(4).
       working-storage section.
       01 amount        pic 9(8).
       01 amount-x redefines amount pic x(8).
       procedure division.
       main-paragraph.
           open output f.
           move 1234 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount-x ".".
           close f.
           stop run.
```

| 結果 | 表示 |
| --- | --- |
| 現在、集団項目の転記 | `1234    .` |
| `into-with-varying = "move"` のとき、古い版と同じ | `00001234.` |

### 対処

- レコードを変換したいときは、`INTO` を取り除き、`READ` の後に `MOVE` を書きます：`read f.` と `move r to amount.`。これはどのコンパイラーでも同じ結果になります。
- プログラムを変えずに古い結果を得るには、`--rules`、または `cobaltite.toml` の `rules` で規則ファイルを指定します。`extends` にはお使いの方言 `IBM`、`ISO1985`、`MF` を書きます。

`into.toml`：

```toml
format = 1
name = "INTO as before"
extends = ["IBM"]

[run.files]
into-with-varying = "move"
```

コマンドラインでは：

```sh
cobaltite run --rules into.toml --dialect IBM shows.cbl
```

## レコード記述が一つで `RECORD VARYING` がないとき

**`READ ... INTO` と `RETURN ... INTO` の結果は、`INTO` のない文の後にレコードを `MOVE` したときと同じです。** 下の場合、Cobaltite の古い版はレコードの文字を転記していました。根拠：Enterprise COBOL 6.5 の READ と RETURN（438、444 ページ）と MOVE（417、418 ページ）、Micro Focus の HRLHLHPDFB02 と HRLHLHPDFA02、X3.23-1985 の VII-45。

| 影響を受けるプログラム | 古い版 | 現在 |
| --- | --- | --- |
| `IBM`、および `HOSTFD` を付けた `MF`：レコードが小数、符号、または `COMP`、`COMP-3`、`COMP-1` を持つ 1 つの数字項目で、数字項目か編集項目に移す | 12.3 が 123.00 になるか、有効な数でないため止まった | 12.30 |
| 同上：レコードが符号付きまたは `COMP` の整数で、`PIC X` の項目に移す | レコードのバイト | 符号のない数字 |
| 同上：レコードが集団項目で、数字項目か編集項目に移す | 数に変換：`00012300` | 集団項目の転記：`0123    ` |
| `ISO:1985`：`OCCURS DEPENDING ON` を含む集団項目を数字項目に移す | 変換した | 集団項目の転記 |
| `IBM`、`MF`、`ISO:1985`：`RECORD CONTAINS` の文字数がレコード記述より多く、レコードが 1 つの数字項目か編集項目で、`MOVE` が許す任意の項目に移す | 止まるか、レコードの後ろの内容も移した：`0123456789` | レコードだけ：`0123      ` |
| `IBM`：同じ場合で、レコードが `PIC X` か集団項目 | レコードの後ろの内容も移した | レコードだけ |
| `MF` と `ISO:1985`：同じ場合で、レコードが集団項目、数字項目に移す | 数に変換した | レコード領域を集団項目として転記 |
| `IBM`：読んだレコードが、数字項目である唯一の記述より短い。数字項目か編集項目に移すか、符号付き、`COMP`、`COMP-3` の数を `PIC X` に移す | `run` は読んだバイトから数を作り、Java は止まった | 実行が止まる |
| `HOSTFD` を付けた `MF`：同じ場合と、集団項目以外に移す DBCS のレコード | 読んだバイトを移した | `UFI041` の点で実行が止まる |
| `IBM`、および `HOSTFD` を付けた `MF`：小数のある数または浮動小数点数を `PIC X` の項目に移す。`RECORD CONTAINS` の文字数がレコードより多ければ、`MF` と `ISO:1985` も同じ | そのバイトを移した | 実行前に拒否 |
| `IBM`、および `HOSTFD` を付けた `MF`：`PIC X0XX` のような英数字編集のレコードを数字項目に移す | その文字を数とした | 実行前に拒否 |
| `HOSTFD` を付けた `MF`：`BINARY-CHAR`、`BINARY-SHORT`、`BINARY-LONG`、`BINARY-DOUBLE` のレコードを `PIC X` の項目か集団項目に移す | そのバイトを移した | `HOSTFD` がないときと同じく、実行前に拒否 |
| `HOSTFD` と `SIGNDISCARD` を付けた `MF`：符号付きの数を集団項目に移す | 符号付き：`001r` | その数字：`0012` |
| `HOST-NUMMOVE` を付けた `MF`：`USAGE DISPLAY` のレコードで、文字が数でないもの | そのまま移した | 実行が止まる |
| `IBM`：`PIC X` のレコードを各国語項目に移す | そのバイトを移した | 各文字が各国語文字になる |
| `IBM` と `MF`：`PIC A` のレコードを数字項目に、数または数字編集のレコードを `PIC A` の項目に、または `USAGE INDEX` のレコードを任意の項目に移す | 動いた | 実行前に拒否 |
| `GC`：レコードが集団項目で、数字項目に移す | 集団項目の転記 | cobc 3.2 と同じく、その文字を数とする |

最初のプログラムは ` 12.30.` を表示します。`IBM` では、古い版は `123.00.` を表示しました。

```cobol
       identification division.
       program-id. amounts.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display amount ".".
           close f.
           stop run.
```

次のプログラムは `0123      .` を表示します。古い版は `0123456789.` を表示しました。

```cobol
       identification division.
       program-id. longer.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
           select g assign to "f.dat".
       data division.
       file section.
       fd f record contains 10.
       01 r             pic x(10).
       fd g record contains 10.
       01 q             pic 9(4).
       working-storage section.
       01 shown         pic x(10).
       procedure division.
       main-paragraph.
           open output f.
           move "0123456789" to r.
           write r.
           close f.
           open input g.
           read g into shown.
           display shown ".".
           close g.
           stop run.
```

### 記述より短いレコード

このようなレコードの後ろのバイトは未定義で（Enterprise COBOL 6.5、439、442 ページ）、数字項目の一部がどの数になるかを述べたページはありません。`IBM` では `READ` のところで実行が止まり、`MF` と `HOSTFD` では `UFI041` の点で止まります。メッセージの始まり：

```text
Q is used, but READ left it undefined, as the record of G was shorter
```

文字と、集団項目に移すレコードは、読んだところまで転記します。短いレコードを使うには、その記述を書き、長さを調べます。このプログラムは ` 56.00.` を表示します：

```cobol
       identification division.
       program-id. lengths.
       environment division.
       input-output section.
       file-control.
           select g assign to "f.dat".
       data division.
       file section.
       fd g record varying from 2 to 4 depending on len.
       01 q             pic 9(3)v9.
       01 q-short       pic 99.
       working-storage section.
       01 len           pic 99.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output g.
           move 2 to len.
           move 56 to q-short.
           write q-short.
           close g.
           open input g.
           read g.
           if len = 4
             move q to amount
           else
             move q-short to amount
           end-if.
           display amount ".".
           close g.
           stop run.
```

### 拒否されるもの

`run`、`compile`、`java`、`check` が、理由と対処を示します：

```text
R is a number with decimals, so it cannot be moved to code-x, which is alphanumeric: READ INTO moves the record as MOVE does; a record which is a group is moved as its characters
```

```text
R is alphabetic, so it cannot be moved to amount, which is numeric-edited: READ INTO moves the record as MOVE does; a record with PICTURE X is moved as an integer
```

- 数の文字がほしいときは、レコードを集団項目にします：`01 r pic 9(3)v9.` の代わりに `01 r.` と `05 r-number pic 9(3)v9.`
- `PIC A` のレコードにある数がほしいときは、レコードを `PIC X` で記述します。
- `MF` と `ISO:1985` では、小数のメッセージは `T cannot receive a number with decimals` で始まります（T は受取り側の項目）。`check` は誤りとしません：`MF` では注意（`which not all compilers can move`）、`ISO:1985` では `uncertain` です。

## `JUSTIFIED` の付いた項目やレコード

**`INTO` や `FROM` が集団項目として転記するところでは、`JUSTIFIED` の付いた項目は、集団項目の `MOVE` と同じように右から埋まります。** Cobaltite の古い版は左から埋めていました。レコードの記述が何であっても、その文字は変わりません。

根拠：集団項目の転記は文字から文字への転記で（Enterprise COBOL 6.5、418 ページ、HRLHLHPDFA02、X3.23-1985、VI-105）、その転記は `JUSTIFIED` の項目を右から埋めます（203 ページ、X3.23-1985、IV-17）。

| 影響を受けるもの | 古い版 | 今 |
| --- | --- | --- |
| `IBM`、`ISO:1985`、`MF`：ファイルに `RECORD VARYING` があり、`READ ... INTO` か `RETURN ... INTO` の項目に `JUSTIFIED` がある。`1234` を `PIC X(8)` へ | `1234    ` | `    1234` |
| 同じで、`PIC X(2)` へ：項目が短い | `12` | `34` |
| 同じで `READ`、4 文字のうち 2 文字を読んだとき | `12      ` | `      12` |
| `MF` と `NOIOCONV`：`READ ... INTO` の項目に `JUSTIFIED` がある。`RECORD VARYING` がなくても同じ。`1234` を `PIC X(8)` へ | `1234    ` | `    1234` |
| 同じで `RECORD VARYING` がなく、4 文字のうち 2 文字を読んだとき：レコードの後ろの空白も含めて領域を転記する | `12      ` | `    12  ` |
| `MF` と `NOIOCONV`：`WRITE ... FROM` のレコードに `JUSTIFIED` がある。`0123` を `PIC X(6)` へ | `0123  ` | `  0123` |

このために止まるプログラムはありません。`GC` は以前から右から埋めていたので、変わりません。`IBM`、`ISO:1985`、`MF` で左から埋めるには、`JUSTIFIED` のない項目やレコードを使います。

`IBM`、`ISO:1985`、`MF` では、最初のプログラムは `    1234.` と `      12.` を表示します。古い版は `1234    .` と `12      .` でした。

```cobol
       identification division.
       program-id. sides.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f record varying from 2 to 4 depending on len.
       01 r             pic x(4).
       working-storage section.
       01 len           pic 99.
       01 shown         pic x(8) justified right.
       procedure division.
       main-paragraph.
           open output f.
           move "1234" to r.
           move 4 to len.
           write r.
           move 2 to len.
           write r.
           close f.
           open input f.
           read f into shown.
           display shown ".".
           read f into shown.
           display shown ".".
           close f.
           stop run.
```

次のプログラムは、`MF` と `--directives NOIOCONV` で `  0123.` を表示します。古い版は `0123  .` でした。

```cobol
       identification division.
       program-id. sent.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic x(6) justified right.
       working-storage section.
       01 code-x        pic x(4) value "0123".
       procedure division.
       main-paragraph.
           open output f.
           write r from code-x.
           close f.
           open input f.
           read f.
           display r ".".
           close f.
           stop run.
```

**未対応**（同じ三つの方言）：レコードが `SD` の最も長いレコードより短いとき、`RETURN ... INTO` は領域全体を転記するので、右端にはレコードの後ろにあるものが入ります：`      12` ではなく `    12  ` になります。古い版は `12      ` で、これも正しくありませんでした。[下の二つ目のプログラム](#sort-や-merge-の後の短いレコードの-return-into)のように長さを調べ、短いレコード自身の記述から転記してください。

## `SORT` や `MERGE` の後の、短いレコードの `RETURN INTO`

**`SD` のレコードの長さが一つなら、`SORT` と `MERGE` は `USING` のファイルの短いレコードを空白で埋め、`RETURN ... INTO` は埋めたレコードを転記します。** その中の数のバイトは空白になることがあります。2 進項目は短いレコードから見える数とは違う数になり、パック 10 進項目には数がありません。

- `MF`：`SORT` と `MERGE` のページに規則があります（HRLHLHPDFC04、HRLHLHPDFA01）。
- `ISO:1985`：X3.23-1985、XI-17 と XI-9：レコードは "is space filled on the right"（右側を空白で埋める）。
- `IBM`：X3.23-1985 の同じ規則に従います。何で埋めるかについて Enterprise COBOL のページには記述がありません。[調べた資料](../../evidence/README.md#ibm-sort-and-merge-of-a-file-whose-records-are-shorter-than-the-one-record-of-the-sd)。
- `GC`：レコードは同じように埋められますが、[`INTO` はその文字を使う](#gnucobol)ので、下のプログラムは `0000000056.00` を表示します（cobc 3.2）。

ファイルには 2 文字 `56` のレコードがあり、`SD` のレコードは 4 バイトです。4 バイトは `56` と空白二つ、X"35362020" で、2 進数としては 892739616 です。`IBM` と `MF` ではプログラムは `amount` の 12 桁 `089273961600` を表示し、`ISO:1985` では小数点も付いて `0892739616.00` になります：

```cobol
       identification division.
       program-id. sorted.
       environment division.
       input-output section.
       file-control.
           select w assign to "f.dat".
           select g assign to "f.dat".
           select s assign to "s.wrk".
       data division.
       file section.
       fd w record varying from 2 to 4 depending on len.
       01 w-short       pic x(2).
       01 w-long        pic x(4).
       fd g record varying from 2 to 4.
       01 q             pic x(4).
       sd s.
       01 r             pic 9(9) comp.
       working-storage section.
       01 len           pic 99.
       01 amount        pic 9(10)v99.
       procedure division.
       main-paragraph.
           open output w.
           move 2 to len.
           move "56" to w-short.
           write w-short.
           close w.
           sort s on ascending key r using g
             output procedure is show-it.
           stop run.
       show-it.
           return s into amount at end continue end-return.
           display amount.
```

空白はパック 10 進数ではないので、`IBM`、`MF`、`ISO:1985` ではパック 10 進項目があると実行が止まります。それがキーなら `SORT` で `R does not have a valid number in it`、そうでなければ項目を使うところで `N does not have a valid number in it` となります。

`GC` では `INTO` で既に 56 になるので、何もする必要はありません。ファイルはそのままにしてください。2 進のレコードからは `INTO` が文字を取り、それは数ではないので、下の一つ目の方法は `0000000000.00` を表示します。

`IBM`、`MF`、`ISO:1985` での対処は次のどちらかです：

- ファイルのレコードをすべて `SD` のレコードと同じ長さで書きます。`01 w-long pic 9(9) comp.`、`move 4 to len`、`move 56 to w-long`、`write w-long` とすると、プログラムは `IBM` と `MF` では `000000005600`、`ISO:1985` では `0000000056.00` を表示します。
- 短いレコードも `SD` に記述し、`INTO` のない `RETURN` の後で長さを調べます。この場合 `SORT` はレコードを埋めません。キーはすべてのレコードの中になければならず、そうでなければプログラムは拒否されます：`R is not in all records of S`。このプログラムは `IBM` と `MF` では `000000005600`、`ISO:1985` では `0000000056.00` を表示します：

```cobol
       identification division.
       program-id. asked.
       environment division.
       input-output section.
       file-control.
           select w assign to "f.dat".
           select g assign to "f.dat".
           select s assign to "s.wrk".
       data division.
       file section.
       fd w record varying from 2 to 4 depending on len.
       01 w-short       pic x(2).
       01 w-long        pic x(4).
       fd g record varying from 2 to 4.
       01 q             pic x(4).
       sd s record varying from 2 to 4 depending on len.
       01 r             pic 9(9) comp.
       01 r-short       pic x(2).
       working-storage section.
       01 len           pic 99.
       01 amount        pic 9(10)v99.
       procedure division.
       main-paragraph.
           open output w.
           move 2 to len.
           move "56" to w-short.
           write w-short.
           close w.
           sort s on ascending key r-short using g
             output procedure is show-it.
           stop run.
       show-it.
           return s at end continue end-return.
           if len = 4
             move r to amount
           else
             move r-short to amount
           end-if.
           display amount.
```

**未対応：** `SD` に長さの違うレコードがあると、`IBM` と、`MF` と `HOSTFD` では、短いレコードの後ろのバイトは未定義です。`READ` の後でそれを使うと実行が止まりますが、`RETURN` の後ではメッセージなしにそのまま使って続きます。最後のプログラムで `IF` をなくして `move r to amount` だけにすると、これらの方言では `089273961600` を表示します。このプログラムのように長さを調べてください。

## GnuCOBOL

**方言 `GC` では、`READ` と `RETURN` の `INTO` は、cobc 3.2 と同じく、どのファイルでもレコードの文字を転記します。** 古い版の Cobaltite は数を転記していたので、レコードが小数、符号、または `DISPLAY` 以外の用途を持つ 1 つの数字項目のとき、結果が変わります。集団項目のレコードを数字項目か編集項目に移すときも変わります：`0123` を持つ集団項目は 123 になり、集団項目の転記にはなりません。

```cobol
       identification division.
       program-id. price.
       environment division.
       input-output section.
       file-control.
           select f assign to "f.dat".
       data division.
       file section.
       fd f.
       01 r             pic 9(3)v9.
       working-storage section.
       01 amount        pic zz9.99.
       procedure division.
       main-paragraph.
           open output f.
           move 12.3 to r.
           write r.
           close f.
           open input f.
           read f into amount.
           display "into: " amount.
           move r to amount.
           display "move: " amount.
           close f.
           stop run.
```

`into: 123.00` と `move:  12.30` を表示します。古い版はどちらも 12.30 でした。符号のあるレコードや `COMP-3` のレコードはゼロになり、受取り側が `USAGE DISPLAY` の整数なら[プログラムが止まります](characters-to-numbers.md#プログラムが止まるとき)。cobc はそこで数を得られないためです。数がほしいときは、`INTO` のない `READ` の後に `MOVE` を書きます。
