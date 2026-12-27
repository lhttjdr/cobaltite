# 指令が拒否されたとき（Micro Focus）

この文書は英語版 [`docs/using/directives.md`](../../using/directives.md) の翻訳です。正式なのは英語版です。

指令のために、設定したバージョンの指令にない値のために、省略値をマニュアルから決められない指令がないために、または使われるかもしれない指令ファイルや Cobaltite が読まない指令ファイルがあるために Cobaltite がプログラムを拒否したとき、何を直し、何を設定するかを説明します。

関連：[指令の効果](../dialects/compatibility/option-effects.md) · [バージョンごとの違い](../dialects/dialect-versions.md) · [Micro Focus の指令](input/README.md#micro-focus-の指令) · [文書の目次](../README.md#文書の目次)

**プログラムは実行の前に拒否され、何も実行されません。** コード [`UDI007`](#dbcs-のない-pic-n-と-pic-g)、[`UDI073` または `UDI074`](#後のバージョンで加わった値) の付いたメッセージは受け入れることができ、プログラムは警告付きで実行されます。ほかの場合は、`--unspecified` のどのレベルでも受け入れられません。マニュアルに定めがあるか、使うファイルを利用者が選ぶもの（[複数のフォルダ](#複数のフォルダがある-cobdir)、[バージョン](#cobol-dir-and-cobopt-by-version)、[`directives.mf`](#directives-mf)）だからです。

## メッセージから対処へ

| メッセージの内容 | 理由 | 対処 |
| --- | --- | --- |
| `…, a boolean data item after the variable-length table … in the same record, which ODOSLIDE does not allow` | `ODOSLIDE` では表の後の項目が動きますが、ブール項目は動かせません | [ブール項目を別のレコードにする](#odoslide-とブール項目) |
| `…, which is after the variable-length table … in the same record, as that holds the boolean data item …, which ODOSLIDE does not allow` | 表そのものにブール項目があります | [表の後のものを別のレコードにする](#odoslide-とブール項目) |
| `…, a variable-length table after the boolean data item … in the same record, which ODOSLIDE does not allow` | 5.0 からは、表をブール項目の後に置くこともできません | [ブール項目を別のレコードにする](#odoslide-とブール項目) |
| `not supported: the option SSRANGE"3", which came with Visual COBOL and Enterprise Developer 3.0 …` | 設定したバージョンが 3.0 より前です | [バージョンを設定するか、値を外す](#後のバージョンで加わった値) |
| `not supported: the option SSRANGE"2", as the list of values of SSRANGE up to 2.3 Update 2 has only 1 … (UDI073 …` | 設定したバージョンにその値があるかどうかを述べるページがありません | [バージョンを設定するか、値を外すか、`UDI073` を受け入れる](#後のバージョンで加わった値) |
| `not supported: the option COMP-6"3", as the page of COMP-6 up to 4.0 has only 1 and 2 … (UDI074 …` | 設定したバージョンにその値があるかどうかを述べるページがありません | [バージョンを設定するか、指令を外すか、`UDI074` を受け入れる](#後のバージョンで加わった値) |
| `… on UNIX the page of DBCS gives NODBCS as the default … give DBCS or NODBCS in the program … (UDI007 …` | UNIX 向けのプログラムに `PIC N`、`PIC G` または DBCS 定数があり、`DBCS` も `NODBCS` もありません | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… the page of DBCS of … gives NODBCS as the default on every platform … give DBCS or NODBCS in the program … (UDI007 …` | 2.1 から 4.0、またはレベル 8 から 10 で同じ場合です。Windows でも同じです。Windows のレベル 11 も同じです | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… the default of DBCS is DBCS"3" on Windows and NODBCS on UNIX …, and the rules do not tell the platform …` | 同じ場合で、どのシステム向けのプログラムかが Cobaltite に伝えられていません | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g)か、[プラットフォームを設定する](copybooks.md#プラットフォームを設定する) |
| `… DBCS"3" is not the default up to level 7 … give DBCS or NODBCS in the program, DBCS"3" if it is to have PIC N, PIC G and DBCS literals` | レベル 7 までのバージョンで同じ場合です。Windows でも同じです | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… NODBCS is in effect, the default on UNIX at level 11 … give DBCS"3" in the program` | UNIX 向けの Server Express 2.0 または 2.2 で同じ場合です。そこでの省略値は `NODBCS` です | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `… at level 11 NODBCS is the default on UNIX …, and the rules do not tell the platform: give DBCS"3" in the program …` | レベル 11 で同じ場合で、どのシステム向けのプログラムかが Cobaltite に伝えられていません。`DBCS"3"` はどちらのシステムでも省略値ではありません | [`DBCS"3"` を書く](#dbcs-のない-pic-n-と-pic-g) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobol.dir is looked for in each of them …` | `COBDIR` がリストで、そのフォルダのどれかに `etc/cobol.dir` があります | [ファイルを現在のフォルダに置くか、`COBDIR` を 1 つのフォルダにする](#複数のフォルダがある-cobdir) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobopt is looked for in each of them …` | UNIX 向けで、`etc/cobopt` について同じ場合です | [`COBDIR` を 1 つのフォルダにする](#複数のフォルダがある-cobdir) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether the file of directives … is looked for in each of them …` | `USE` または `DIRECTIVES` の指すファイルが、リストのフォルダにしかありません | [ファイルを現在のフォルダに置くか、完全なパスを書く](#複数のフォルダがある-cobdir) |
| `not supported: … is there, but no version of Micro Focus is set, and up to 2.2 Update 1 the compiler looks for cobol.dir in the folder of COBDIR itself, later in its folder etc …` | `cobol.dir` が、古いコンパイラーの探す `COBDIR` のフォルダそのものにあり、バージョンの設定がありません | [バージョンを設定する](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version looks for cobol.dir in the folder of COBDIR itself or in its folder etc: …` | 設定したバージョンのマニュアルが見つかっていません | [ファイルを現在のフォルダに置く](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but the page of 2.3 tells that cobol.dir is looked for in the folder of COBDIR itself, but those of 2.2 Update 2 and 2.3 Update 1 in its folder etc …` | `MF:2.3` を設定していて、`etc` に `cobol.dir` があります | [使われるファイルを現在のフォルダに置く](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no version of Micro Focus is set, and COBOL 3.2 reads cobopt in the folder of COBDIR itself, Server Express 4.0 SP2 and later ones in its folder etc …` | UNIX 向けで、`cobopt` が `COBDIR` のフォルダそのものにあり、バージョンの設定がありません | [バージョンを設定する](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version reads cobopt in the folder of COBDIR itself or in its folder etc: …` | UNIX 向けで、設定したバージョンのマニュアルが見つかっていません | [ファイルを `COBOPT` で指定する](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, whose directives count from 9.0 on, after those of cobol.dir, for each source which its patterns match, and Cobaltite does not read it …` | 現在のフォルダかその上のフォルダに `directives.mf` があります | [その指令を自分で与える](#directives-mf) |
| `The environment variable COBOPT names a file with options of cob, …, which is not there …` | `COBOPT` がパスで、そのファイルがありません | [`COBOPT` を直す](#cobol-dir-and-cobopt-by-version) |

## ODOSLIDE とブール項目

**対象になるのは、`ODOSLIDE` を使い、可変長テーブル（`OCCURS … DEPENDING ON`）とブール項目（`PIC 1`）の両方があるレコードを持つプログラムです。** 省略値のとおり `ODOSLIDE` がなければ、このようなレコードは受け付けます。次のプログラムは拒否されます：

```cobol
      $SET ODOSLIDE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.
          05 IS-PAID PIC 1.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF FLAGS.cbl
```

```
not supported: IS-PAID, a boolean data item after the variable-length table ITEM-CODE in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)
```

- **どのバージョンでも使える対処：** ブール項目をそのレコードから出し、別のレコードにします：

```cobol
       01 PAID-REC.
          05 IS-PAID PIC 1.
```

- **4.0 まで**は、同じレコードの表の前にブール項目を置くこともできます。5.0 からと、バージョンのない `MF` では、これも拒否されます。
- **`ODOSLIDE` を使わない：** 表の後の項目が動く必要のないプログラムなら、指令を外すか、次のように書きます：

```
      $SET NOODOSLIDE
```

  各項目は、要素の数が最大のときの位置にとどまります。レコードの配置が変わるので、レコードをファイルに書く場合や、短いレコードを想定するプログラムに渡す場合は、この方法を使わないでください。

## 後のバージョンで加わった値

**対象になるのは、値が加わったバージョンより前のバージョンを設定している場合です。** バージョンのない `dialect = "mf"` や `--dialect MF` は、これらの値をすべて受け付けます。

| 値 | 受け付けるバージョン | それより前のバージョン |
| --- | --- | --- |
| `SSRANGE"3"` | これが加わった 3.0（レベル 19）から | 拒否 |
| `SSRANGE"2"` | 3.0（レベル 19）から | 拒否、または `UDI073` として受け入れ |
| `COMP-6"3"` | 2.2 Update 2 から、およびレベル 18 | 拒否、または `UDI074` として受け入れ |

`SSRANGE"3"` が加わったのは 2.3 Update 2 より後なので、次のプログラムは拒否されます：

```cobol
      $SET SSRANGE"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(5) VALUE "abcde".
       01 L PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           DISPLAY X(1:L)
           STOP RUN.
```

```
cobaltite run --dialect MF:2.3U2 PART.cbl
```

- **お使いのコンパイラーがその値を受け付けるなら、** 設定したバージョンが低すぎます。使っているバージョンを `cobaltite.toml` またはコマンドラインで設定してください：

```toml
[project]
sources = ["."]

[source]
dialect = "MF:3.0"
rules = ["MF"]
```

```
cobaltite run --project . PART.cbl
cobaltite run --dialect MF:3.0 --rules MF PART.cbl
```

  `rules = ["MF"]` と `--rules MF` は、記憶域の規則としてこの方言のものを指定します。記憶域のページを読んでいないバージョン（3.0、4.0、5.0 など）では、`run` がこの指定を求めます。

- **バージョンが正しく、値が `"3"` なら、** そのコンパイラーにその値はありません。値を外してください：

```
      $SET SSRANGE
```

  どの値でも、Cobaltite は項目の部分参照を検査します。実行時に長さ 0 を許すのは `SSRANGE"3"` だけで、ほかの値ではプログラムがそこで止まります。
- **それより前のバージョンの `SSRANGE"2"` と `COMP-6"3"`** については、コンパイラーにその値があるかどうかを述べるページがありません。Cobaltite では `SSRANGE"2"` は `SSRANGE` と同じ動作で、`COMP-6"3"` には効果がありません。値または指令を外すか、一つのコマンドまたはプロジェクト全体で点を受け入れてください：

```
cobaltite run --dialect MF:2.3U2 --unspecified UDI073=unguaranteed PART.cbl
```

```toml
[unspecified]
rules = { UDI073 = "unguaranteed", UDI074 = "unguaranteed" }
```

  点を受け入れた場合、そのバージョンの Micro Focus コンパイラーがその値を受け付けるという保証はありません。

## 複数のフォルダがある COBDIR

**`COBDIR` がフォルダのリストで、そのどれかに指令ファイルがあり、そのファイルが使われることになる場合、コマンドは拒否されます。** フォルダの区切りは `:` または `;` です。対象のファイルは `etc/cobol.dir`、UNIX では `etc/cobopt`、それに `USE` と `DIRECTIVES` の指すファイルです。Micro Focus のページはこれらについて 1 つのフォルダしか述べていないので、お使いのコンパイラーがそのファイルを読むかどうかは Cobaltite にはわかりません。指令のないファイルは使われません。空のファイル、注記だけのファイル、`set COBCPY=…` のような行だけの `cobopt` がそうです。使われるファイルがリストのどのフォルダにもなければ、何も変わりません。

ファイル `/opt/app/etc/cobol.dir` があると、このプログラムは拒否されます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
export COBDIR=/opt/cobol:/opt/app
cobaltite run --dialect MF HELLO.cbl
```

```
not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/cobol.dir, but no page tells whether cobol.dir is looked for in each of them
```

- **`cobol.dir` をコンパイラーが読んでいるなら、** 現在のフォルダにコピーします。`--project` のときはプロジェクトのフォルダです。最初にそこを探すので、`COBDIR` はそのままでかまいません：

```
cp /opt/app/etc/cobol.dir .
```

- **`cobol.dir` をコンパイラーが読んでいないなら、** `NOCOBOLDIR` を与えます。コマンド行に書くか、`cobaltite.toml` の `[source]` の下に `directives = ["NOCOBOLDIR"]` と書きます：

```
cobaltite run --dialect MF --directives NOCOBOLDIR HELLO.cbl
```

- **`cobopt`：** Cobaltite に対しては、`COBDIR` を、コンパイラーが `etc/cobopt` を読んでいる 1 つのフォルダにします。ほかのフォルダは探さなくなるので、そのどれかの `cobol.dir` や `cobsql.dir` をコンパイラーが読んでいるなら、先に上のように現在のフォルダにコピーします：

```
export COBDIR=/opt/app
```

- **`USE` または `DIRECTIVES` の指すファイル：** 現在のフォルダに置くか、完全なパスを書きます。

<a id="cobol-dir-and-cobopt-by-version"></a>
## バージョンごとの cobol.dir と cobopt

**`COBDIR` のどのフォルダの `cobol.dir` が使われるかはバージョンによるので、コンパイルに使うバージョンを設定してください。** 現在のフォルダがいつも先です。

| バージョン | `cobol.dir` | `cobopt`（UNIX） |
| --- | --- | --- |
| COBOL 3.2 | `$COBDIR` | `$COBDIR` |
| Server Express 4.0 SP2 ～ 5.1、2.1、2.2、2.2 Update 1、2.3 | `$COBDIR` | `$COBDIR/etc` |
| 2.2 Update 2、2.3 Update 1 以降 | `$COBDIR/etc` | `$COBDIR/etc` |
| 2.1 より前のほかのバージョン | ページが見つからず、どちらにあっても拒否します | Server Express 4.0 SP1 までは同じ |

バージョンの設定がなければ最新のものとして扱い、もう一方の場所にあるファイルは拒否します。`MF:2.3` では、`$COBDIR/etc` の `cobol.dir` も拒否します。2.3 の前と後のバージョンがそこを探すためです。ファイル `/opt/microfocus/cobol.dir` があると、次のコマンドは拒否されます：

```
export COBDIR=/opt/microfocus
cobaltite run --dialect MF HELLO.cbl
```

- **バージョンを設定します。** ここでは Server Express 5.0 です。`cobaltite.toml` では `[source]` の下に `dialect = "MF:SX5.0"` と `rules = ["MF"]` を書きます：

```
cobaltite run --dialect MF:SX5.0 --rules MF HELLO.cbl
```

- **`MF:2.3` と、ページが見つかっていないバージョンでは、** コンパイラーが読んでいる `cobol.dir` を現在のフォルダに置きます。`--project` のときはプロジェクトのフォルダです。`NOCOBOLDIR` を与えるのは、どれも読んでいないときだけです。その場合、どちらのファイルも読みません。
- **ページが見つかっていないバージョンの `cobopt` では、** まず、コンパイラーが読んでいる `cobol.dir` と `cobsql.dir` を現在のフォルダに置きます。元の `COBDIR` ではもう探さなくなるためです。次に、コンパイラーが `cobopt` を読んでいるなら `COBOPT` をそのパスにし、`COBDIR` をこれらのファイルのないフォルダにします。`COBOPT` にすでにオプションがあれば、そのファイルのコピーの終わりに書き、コピーのほうを指定します。ここの `unix.toml` は [UNIX 用の規則ファイル](#dbcs-のない-pic-n-と-pic-g)です：

```
export COBOPT=/opt/microfocus/cobopt
export COBDIR=/opt/empty
cobaltite run --dialect MF:SX2.2 --rules unix.toml HELLO.cbl
```

`COBOPT` は、`-C TRUNC` のようなオプションか、そのようなオプションのあるファイルのパス（現在のフォルダから見たもの。例：`COBOPT=temp/options`）です。そのファイルがなければ、Cobaltite はそう伝え、何も実行しません。

<a id="directives-mf"></a>
## directives.mf

**Cobaltite は `directives.mf` を読まず、それが使われることになる場合は拒否します。** Visual COBOL と Enterprise Developer は 9.0 から、現在のフォルダとその上のフォルダで、`@root` のあるものまでこれを読みます。影響を受けるのは、これらのバージョンと、バージョンのない `MF` です。指令のないファイルは使われません。`[*.{psb,PSB}]` のように `.psb`、`.dbd`、`.mfs` のファイルだけのパターンの下にある指令も使われません。次のファイルは拒否されます：

```
@root
[*.cbl]
trunc
```

- **その中の、ソースに当てはまる指令を** `--directives` または `cobaltite.toml` の `directives` で与え、このファイルを使わないことを `MFCROW_DISABLE` で Cobaltite に伝えます：

```
export MFCROW_DISABLE=Y
cobaltite run --dialect MF --directives TRUNC HELLO.cbl
```

## DBCS のない PIC N と PIC G

**対象になるのは、`PIC N`、`PIC G` または DBCS 定数（`N"…"`、`G"…"`）を使い、`DBCS` も `NODBCS` も与えないプログラムです。`DBCS"3"` を書けば、この問題は起こりません。** Micro Focus のページは互いに矛盾しています。`DBCS` のページは省略値を `NODBCS` とし、省略時の方言 `DIALECT"MF"` は `DBCS"3"` を設定します。レベル 8 から 10 と、Windows のレベル 11 では、`MF` の省略値がそう設定します。UNIX のレベル 11 ではどのページも `NODBCS` としています。そのため Windows でも、2.1 から 4.0 と、レベル 11 までのすべてのバージョンでは、これらの項目があるプログラムにこの指令が必要です。プログラムに `DBCS"3"` を書けば、どのバージョンでも使えます。

| バージョン | UNIX 向け | Windows 向け |
| --- | --- | --- |
| レベル 7 まで | 拒否（受け入れ不可） | 拒否（受け入れ不可） |
| レベル 8 から 10（COBOL 3.2、Object COBOL 4.1） | 拒否、または `UDI007` として受け入れ | 拒否、または `UDI007` として受け入れ |
| レベル 11（Server Express 2.0 と 2.2、Net Express 3.0 と 3.1） | `NODBCS`：拒否（受け入れ不可） | 拒否、または `UDI007` として受け入れ |
| レベル 12 から 15 | 拒否、または `UDI007` として受け入れ | `DBCS"3"` |
| 2.1 から 4.0（レベル 16 から 19） | 拒否、または `UDI007` として受け入れ | 拒否、または `UDI007` として受け入れ |
| 5.0 以降と、バージョンのない `MF` | 拒否、または `UDI007` として受け入れ | `DBCS"3"` |

次のプログラムは、`unix.toml`（[UNIX 用の規則ファイル](copybooks.md#プラットフォームを設定する)）を使うと拒否されます：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUST-NAME PIC N(4) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml NAMES.cbl
```

- **対処：** プログラムの前に指令を書きます：

```
      $SET DBCS"3"
```

  またはプロジェクト全体について `cobaltite.toml` に書きます：

```toml
[source]
dialect = "mf"
encoding = "Shift_JIS"
rules = ["unix.toml"]
directives = ['DBCS"3"']
```

- **`NODBCS` でもこの問題はなくなりますが、** これらの項目があるプログラムには向きません。`DBCS` がないときにそれらが何であるかを述べるページがないため、Cobaltite は `NODBCS is in effect` としてそれらを拒否します。
- **ビルドで与える `DBCS`：** コンパイラーが指令ファイルやコマンド行から受け取っているなら、同じ指令を Cobaltite にも与えてください。
- **エンコーディングも必要です：** `Shift_JIS` または `EUC-JP`。DBCS の空白と定数のバイトはこれで決まります。
- **プログラムを変えないときは、** 点を受け入れます。プログラムは `DBCS"3"` で警告付きで実行されますが、お使いのコンパイラーが同じように動くという保証はありません：

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml --unspecified UDI007=unguaranteed NAMES.cbl
```
