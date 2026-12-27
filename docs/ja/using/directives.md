# 指令が拒否されたとき（Micro Focus）

この文書は英語版 [`docs/using/directives.md`](../../using/directives.md) の翻訳です。正式なのは英語版です。

指令のために、または設定したバージョンの指令にない値のために Cobaltite がプログラムを拒否したとき、何を直し、何を設定するかを説明します。

関連：[指令の効果](../dialects/compatibility/option-effects.md) · [バージョンごとの違い](../dialects/dialect-versions.md) · [Micro Focus の指令](input/README.md#micro-focus-の指令) · [文書の目次](../README.md#文書の目次)

**プログラムは実行の前に拒否され、何も実行されません。** コード `UDI073` または `UDI074` の付いたメッセージは[受け入れる](#後のバージョンで加わった値)ことができ、プログラムは警告付きで実行されます。ほかの場合は、`--unspecified` のどのレベルでも受け入れられません。マニュアルに定めがあるからです。

## メッセージから対処へ

| メッセージの内容 | 理由 | 対処 |
| --- | --- | --- |
| `…, a boolean data item after the variable-length table … in the same record, which ODOSLIDE does not allow` | `ODOSLIDE` では表の後の項目が動きますが、ブール項目は動かせません | [ブール項目を別のレコードにする](#odoslide-とブール項目) |
| `…, which is after the variable-length table … in the same record, as that holds the boolean data item …, which ODOSLIDE does not allow` | 表そのものにブール項目があります | [表の後のものを別のレコードにする](#odoslide-とブール項目) |
| `…, a variable-length table after the boolean data item … in the same record, which ODOSLIDE does not allow` | 5.0 からは、表をブール項目の後に置くこともできません | [ブール項目を別のレコードにする](#odoslide-とブール項目) |
| `not supported: the option SSRANGE"3", which came with Visual COBOL and Enterprise Developer 3.0 …` | 設定したバージョンが 3.0 より前です | [バージョンを設定するか、値を外す](#後のバージョンで加わった値) |
| `not supported: the option SSRANGE"2", as the list of values of SSRANGE up to 2.3 Update 2 has only 1 … (UDI073 …` | 設定したバージョンにその値があるかどうかを述べるページがありません | [バージョンを設定するか、値を外すか、`UDI073` を受け入れる](#後のバージョンで加わった値) |
| `not supported: the option COMP-6"3", as the page of COMP-6 up to 4.0 has only 1 and 2 … (UDI074 …` | 設定したバージョンにその値があるかどうかを述べるページがありません | [バージョンを設定するか、指令を外すか、`UDI074` を受け入れる](#後のバージョンで加わった値) |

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
