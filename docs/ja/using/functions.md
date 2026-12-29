# Micro Focus のユーザー関数

ソースが `FUNCTION-ID` で定義する関数は、それを参照するプログラムと同じソースにあり、そのプログラムより前にあれば、`run` でもコンパイルしたプログラムでも動きます。Java はそのようなソースを拒否します。

関連：[文字列と関数](strings-functions.md) · [マニュアルが定めていない動作](../unspecified-behaviour.md) · [すべての文書](../README.md)

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00042
```

- **定義：** 見出しには `RETURNING` と `LINKAGE` の項目が必要です（HRLHLHDPF602）。`GOBACK`、`EXIT FUNCTION`、最後の文のどれかで関数は終わり、プログラムは返却項目の値を受け取ります（HRLHLHPDF907）。
- **引数：** パラメーターと同じ記述の項目は参照で渡ります。関数が変えた内容は、プログラムでも変わります。リテラル、式、定数は写しで渡り、写しは `COMPUTE` または `MOVE` と同じように値を受け取ります（HRLHLHPDF620S005）。
- **状態：** `WORKING-STORAGE` の値は、ある参照から次の参照まで残ります（HRLHLHCPRO01U052）。

## 名前は REPOSITORY に必要です

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
ADDUP is a function of this source, but REPOSITORY does not name it, which it has to (HRLHLHCLANU013): write CONFIGURATION SECTION. REPOSITORY. FUNCTION ADDUP. in the environment division
```

- **対処：** 最初の例にある段落 `REPOSITORY. FUNCTION ADDUP.` を、その関数を参照するプログラムごとに書きます。内側のプログラムには要りません。
- **`DIALECT"ENTCOBOL"` では**、語を付けた参照 `FUNCTION ADDUP (X 30)` にこの段落は要りません（Visual COBOL 12.0 の `qve1742953075164`）。組み込み関数と同じ名前の関数には、そこでも必要です。
- **プログラムより後ろにある定義** は拒否します。前に移してください（HRLHLHPDF206）。
- **パラメーターと記述が違う項目** は拒否します。`PIC 9(5)` に対する `PIC 9(4)` などです（HRLHLHPDF620S004）。`(X + 0)` のような式を渡すか、パラメーターと同じ記述の項目に `MOVE` してください。

## どのページも決めていない点

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R PIC 9(4).
PROCEDURE DIVISION USING KIND RETURNING R.
    IF KIND = "A" MOVE 100 TO R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PRICE ("A") TO Z.
    DISPLAY Z.
    MOVE PRICE ("B") TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0100
not supported: the returning item R of the function PRICE is used, but nothing has given it a value in this activation (UCA081 …)
```

| コード | 内容 | 対処 |
| --- | --- | --- |
| `UCA081` | 関数が値を与えていない結果を使った | すべての分岐で返却項目に値を与えます。`--unspecified UCA081=unguaranteed` は、数字ならゼロ、ほかは空白とし、警告を出します |
| `UCA079` | 関数の名前に対する `CALL` または `CANCEL` | 関数を参照してください。受け入れるレベルはありません |
| `UCA080` | 同じ名前のプログラムと関数 | どちらかの名前を変えてください。受け入れるレベルはありません |

レベルの設定は[マニュアルが決めていない動作](../unspecified-behaviour.md)にあります。

## パラメーターの一部

`P (1:N)` のように、パラメーターを越えうる部分がある関数には、まだ対応していません。3.0 以降では、関数の前に `$SET SSRANGE"2"` を書いてください。項目を越える部分で実行が終わるようになります（HRCDRHCDIR6Q）。

```cobol
$SET SSRANGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE ALL "*" TO P (1:N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
**c
P(1:4) is not within its 3 characters
```

3.0 より前では、パラメーターの上に表 `01 V REDEFINES P. 05 C PIC X OCCURS n.` を記述し、`C (I)` を使ってください（HRCDRHCDIR1H）。

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 V REDEFINES P.
   05 C PIC X OCCURS 3.
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "*" TO C (N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
a*c
a subscript of C is 4, and has to be from 1 to 3
```

## まだないもの

次のものは、どれも実行の前に拒否します。メッセージは `not supported yet: the function` で始まり、代わりの書き方を示します。

- **参照の場所：** 参照を書けるのは、`MOVE`、`COMPUTE`、`ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`DISPLAY` と、単純条件が一つだけの `IF` です。一つの文に一つです。ほかの文、添字、関数の引数、`ON SIZE ERROR` のある文では、前の文で結果を項目に `MOVE` し、その項目を使ってください。
- **参照の隣にあるもの：** `X + ADDUP (X 1)` のように、関数が引数を通じて変えうる項目です。代わりの書き方は同じです。
- **関数の中にあるもの：** ファイル、`CALL`、`ACCEPT`、`SORT`、`EXEC SQL`、`EXEC CICS`、`RETURN-CODE`、`LOCAL-STORAGE`、`EXTERNAL` と `GLOBAL` の項目、ポインター、自分自身への参照、`DEFAULTCALLS` の呼び出し規約 1024。
- **パラメーターと結果：** 集団項目、編集項目、国別文字の項目、`COMP-1`、`COMP-2`、`BY VALUE`、`OPTIONAL`、`OMITTED`。結果は `DISPLAY` の数字か `PIC X` です。
- **ほかのソース：** プロトタイプ、`AS`、指令 `REPOSITORY` による外部リポジトリー。定義は `COPY` でプログラムの前に置いてください。
- **`cobaltite test` とカバレッジ。**
- **空の括弧：** パラメーターのない関数の `SEVEN ()`。名前だけを、`SEVEN` または `FUNCTION SEVEN` と書いてください。
- **Java：** `FUNCTION-ID` の行で `not supported yet: the user function ADDUP in Java` となります。

構文解析が知らない書き方が二つあり、そのメッセージは原因を示しません。

- **関数の内側のプログラム** は `Incomplete parse` で終わります。その文を関数の段落として書いてください。
- **`FUNCTION SEVEN ()`**、すなわち語と空の括弧を付けた書き方は、`MOVE` では `not understood`、`COMPUTE` では `Incomplete parse` で終わります。`FUNCTION SEVEN` と書いてください。

**関数が返す数字** は、組み込み関数の数字と同じく「算術式でだけ使える」ものです（HRLHLHCLANU045F004）。そのため次の書き方は未対応ではなく、規則によって拒否します。代わりの書き方は同じです。`DISPLAY` すること、数字でも数字編集でもない項目へ `MOVE` すること（HRLHLHPDFA02）、`IF ADDUP (X 1) = "0006"` のように文字と比較すること、`IF ADDUP (X 1) NUMERIC`。数字項目に `MOVE` し、その項目を使ってください。小数のある数字は、`PIC -9.99` のような数字編集項目を経て文字にします。`IF ADDUP (X 1) = 6` は動きます。
