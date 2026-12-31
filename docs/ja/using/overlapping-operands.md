# 2 つの作用対象が記憶域を共有するとき（Micro Focus、IBM）

この文書は英語版 [`docs/using/overlapping-operands.md`](../../using/overlapping-operands.md) の翻訳です。正式なのは英語版です。

文の 2 つの作用対象が記憶域を共有するためにプログラムが止まるとき、何を直し、何を設定するか。IBM のみ、`INSPECT TALLYING` では被検査項目が `BEFORE` または `AFTER` の後ろのテキストとバイトを共有するときも止まります。

関連：[マニュアルが定めていない動作](../unspecified-behaviour.md) · [ファイルに書かれた意味の規則](../execution/semantic-rules.md) · [文書の目次](../README.md#文書の目次)

**プログラムは、その文が何かを変える前に止まります。それまでに表示したもの、書いたものは残ります。** 文の途中で止まる場合が 3 つあります。1 つは、前の受取り側が番号を決める受取り側です。例えば `MOVE X TO I T(I)` や `SET JX TI(JX) TO Q` で、I の新しい値によって T(I) が X と重なるときです（I はすでに新しい値です）。2 つ目は、数字項目と集団項目のように種類の違う複数の項目への `MOVE` の、後ろの受取り側です。例えば `MOVE P TO M G` で、`CALL` やアドレスによって G が P と重なるときです（M はすでに新しい値です。[詳細](move-subscripts.md#what-stops-now)）。3 つ目は URR068（後述）で止まる `STRING` で、その項目の番になったときに止まります。`run`、コンパイルしたプログラム、Java のどれも同じです。最もよい対処は、2 つの間に[別の項目を使う](#別の項目を使う)ことです。

## 止まるプログラム

文が 1 つの作用対象を読んで別の作用対象を変え、その 2 つに共通のバイトがあるとき、プログラムは止まります。`REDEFINES`、内側のプログラムが[もう一度記述した](other-results.md#1-つの記憶域の-2-つの名前) `EXTERNAL` レコード、`SAME RECORD AREA` や `SAME AREA`、集団とその中の項目、部分参照や添字、またはアドレスによるものです。`CALL` や `INVOKE` に同じ項目を 2 度渡すと、呼ばれるプログラムやメソッドの 2 つの名前は同じ記憶域になります。`USING` に 2 度書く場合と、`USING` と `RETURNING` の両方に書く場合です。Micro Focus は `INVOKE … USING X RETURNING X` と書かないよう注意しています（Server Express 4.0 SP2 の `opusob`）。Micro Focus と IBM は、結果は定義されないとしています。IBM のみ、`INSPECT TALLYING` では被検査項目が `BEFORE` または `AFTER` の後ろのテキスト（identifier-4）とバイトを共有するときも止まります。どちらも変えないにもかかわらずです（Enterprise COBOL 6.4 Language Reference の 387 ページ）。Micro Focus には `TALLYING` についてこの規則がありません。対象の文は次のとおりです。

- `MOVE`、`STRING`、`UNSTRING`、`INSPECT`、`INITIALIZE`
- `ADD`、`SUBTRACT`、`MULTIPLY`、`DIVIDE`、`COMPUTE`
- 項目がレコードと記憶域を共有する場合の、`INTO` のある `READ` と `RETURN`、`FROM` のある `WRITE`、`REWRITE`、`RELEASE`
- 指標名と指標データ項目、ポインタ、手続きポインタ、オブジェクト参照の `SET`（[下記](#set-が記憶域を共有するとき)）

次のものは続きます。

| 文 | Micro Focus | IBM |
| --- | --- | --- |
| 項目からそれ自身への `MOVE`、`ADD A TO A` | 続く | 続く |
| 1 つの項目の部分の間の `MOVE`、`STRING`、算術。例：`MOVE X(3:6) TO X(1:6)` | 続く。右への `MOVE` は `BYTE-MODE-MOVE` による | 止まる |
| 同じバイトから始まる別の項目への文字の `MOVE` | 止まる | 続く。`JUSTIFIED` の項目へは止まる |
| 数を、それを再定義する文字へ移す `MOVE`。例：`MOVE WS-9 TO WS-X` | 止まる | 止まる |
| B が A を再定義するときの `ADD 1 TO A B` | 続き、順に行う | 止まる |
| `SET P TO P`、および X がどこにあっても `SET P TO ADDRESS OF X` | 続く | 続く |
| NM が P を再定義するときの `SET P TO ADDRESS OF PROGRAM NM` | 続く | この形はない |
| 埋める文字のすぐ後ろの項目への文字の `MOVE`。例：`MOVE SPACE TO X(1:1)` の後の `MOVE X TO X(2:7)` | `BYTE-MODE-MOVE` による | 続き、項目を埋める |
| 同じことを複数の文字で行うもの。例：最初の要素で表を埋める `MOVE TAB TO REST-OF-TAB` | `BYTE-MODE-MOVE` による | 止まる |

このプログラムは止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME-FIELD PIC X(9) VALUE "KATOYUMI".
       01 NAME-PARTS REDEFINES NAME-FIELD.
          05 LAST-NAME PIC X(4).
          05 FIRST-NAME PIC X(5).
       PROCEDURE DIVISION.
           STRING FIRST-NAME DELIMITED BY SPACE
                  " " LAST-NAME DELIMITED BY SIZE
                  INTO NAME-FIELD
           DISPLAY NAME-FIELD
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: STRING with FIRST-NAME and NAME-FIELD, which share storage, as the manual calls the result undefined
```

これは [URR061](../unspecified-behaviour.md#登録済みの点) の点です。項目の記述だけで分かる場合、`cobaltite check` はそのような文を `check.storage.shared` として報告します。

## 別の項目を使う

記憶域を共有しない項目を文に変えさせ、それを転記します。これは `YUMI KATO` と表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME-FIELD PIC X(9) VALUE "KATOYUMI".
       01 NAME-PARTS REDEFINES NAME-FIELD.
          05 LAST-NAME PIC X(4).
          05 FIRST-NAME PIC X(5).
       01 NEW-NAME PIC X(9).
       PROCEDURE DIVISION.
           MOVE SPACE TO NEW-NAME
           STRING FIRST-NAME DELIMITED BY SPACE
                  " " LAST-NAME DELIMITED BY SIZE
                  INTO NEW-NAME
           MOVE NEW-NAME TO NAME-FIELD
           DISPLAY NAME-FIELD
           GOBACK.
```

## 手順の順に続ける

プログラムを変えずに実行するには、この点を受け入れます。文は手順を順に行い、それぞれがそのときの記憶域の内容を使います。ここでは、`LAST-NAME` を読むときにはすでに名が入っているので `YUMI YUMI` です。警告が出て、ベンダーのコンパイラが同じことをする保証はありません。

例外が 1 つあります。数字項目と集団項目のように種類の違う複数の項目への `MOVE` で、その 1 つが送出し側を変える場合です。すべてに文の実行前の送出し側が入ります（[詳細](move-subscripts.md)）。複数の指標名、指標データ項目、ポインタの `SET` も同じです。

```sh
cobaltite run --dialect MF --unspecified URR061=unguaranteed NAMES.cbl
```

プロジェクトでは `cobaltite.toml` に書きます。`cobaltite run --project . NAMES.cbl` がそれを読みます。

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { URR061 = "unguaranteed" }
```

## 先頭のバイトが同じ 2 つの名前の間の MOVE（Micro Focus）

同じバイトから始まる 2 つの項目の間の `MOVE` も止まります。項目とその再定義、集団とその最初の項目などです。Micro Focus が例外とするのは 1 つのデータ記述項の作用対象だけで（HRLHLHDPF60RU031）、これは 2 つです。IBM はこの形の結果を示しているので、IBM では続きます。

このプログラムは止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-FIELD PIC X(8) VALUE "ABC-1234".
       01 CODE-PARTS REDEFINES CODE-FIELD.
          05 CODE-KIND PIC X(3).
          05 FILLER PIC X(5).
       PROCEDURE DIVISION.
           MOVE CODE-KIND TO CODE-FIELD
           DISPLAY "[" CODE-FIELD "]"
           GOBACK.
```

`cobaltite check` は、実行の前にこれを `uncertain` として知らせます。その文に達しないこともあるからです。

```text
MOVE with CODE-KIND and CODE-FIELD, which share storage: the manual calls the result undefined, and the run stops here by default (URR061)
```

項目自身の部分参照で文字を示します。すると 2 つの作用対象は 1 つの記述項のものになり、`[ABC     ]` と表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-FIELD PIC X(8) VALUE "ABC-1234".
       01 CODE-PARTS REDEFINES CODE-FIELD.
          05 CODE-KIND PIC X(3).
          05 FILLER PIC X(5).
       PROCEDURE DIVISION.
           MOVE CODE-FIELD(1:3) TO CODE-FIELD
           DISPLAY "[" CODE-FIELD "]"
           GOBACK.
```

## 結果が変わる文

次の文はメッセージなしで動き、結果は文字や項目の順によります。

- **Micro Focus、項目からそれ自身への `STRING`：** 文字は 1 つずつ移るので、入れた文字がまた読まれます。`STRING X(1:4) DELIMITED BY SIZE INTO X(2:7)` は `abcdefgh` を `aaaaafgh` にします。`STRING X DELIMITED BY SPACE INTO X(2:7)` のように文字が区切り文字を覆う場合、プログラムは [URR068](../unspecified-behaviour.md#登録済みの点) の点で止まります。
- **IBM、項目を埋める `MOVE`：** `X(1:1)` が空白のとき、`MOVE X TO X(2:7)` は `X` 全体を空白にします。
- **GnuCOBOL、自身の送り出し側や区切り文字への `UNSTRING`：** `INTO` の項目ごとに両方を読み直します。

## 存在しない作用対象

記憶域を共有できるのは、存在する作用対象だけです。次の場合、作用対象は存在しません。`LINKAGE SECTION` のレコードにアドレスがない場合、プログラムがそれなしで、またはより少ないバイトで呼ばれた場合、添字、部分参照、または `OCCURS DEPENDING ON` の回数が範囲外の場合です。そのような作用対象でプログラムが止まるのは、文がそれを使うときだけで、`L is used, but it has no address` のようなその項目のメッセージが出ます。文に別の誤りもあるときは、文が先に達する方が表示されます。両方の作用対象が存在するときは、文がその一方を使わない場合でも、文の始めにプログラムが止まります。

次のプログラムは `NO PIECES` と `0007` を表示します。`DIVIDE` が `REMAINDER` を使わないからです。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTAL PIC 9(4) VALUE 7.
       01 PIECES PIC 9 VALUE 0.
       01 WHERE-IT-IS USAGE POINTER.
       LINKAGE SECTION.
       01 LEFT-OVER PIC 9(4).
       PROCEDURE DIVISION.
           SET WHERE-IT-IS TO ADDRESS OF TOTAL
           SET ADDRESS OF LEFT-OVER TO NULL
           DIVIDE TOTAL BY PIECES GIVING PIECES REMAINDER LEFT-OVER
             ON SIZE ERROR DISPLAY "NO PIECES"
           END-DIVIDE
           DISPLAY TOTAL
           GOBACK.
```

[`STRING` と `UNSTRING`](string-subscripts.md#存在しない作用対象) も同じです。

コンパイルしたプログラムで、`COMPUTE` の値の中の、ゼロ除算の後ろにあるアドレスのない項目は、まだそうなりません。プログラムは何がないかを示すメッセージで止まります。その場合は、文の前に `IF ADDRESS OF L NOT = NULL` で調べてください。

## 自分の項目がパラメータとして戻る場合

プログラムは、自分の `WORKING-STORAGE SECTION` や `FILE SECTION` の項目を、別の名前で受け取ることがあります。自分自身、または自分を呼ぶプログラムを呼んだときのパラメータとして、または項目を受け取ったプログラムが残したアドレスによってです。そのとき 2 つの名前は 1 つの記憶域なので、両者の間の文でプログラムが止まります。`CALL`、`BY REFERENCE` のパラメータを持つ節の `PERFORM`、Pro\*COBOL の `EXEC SQL WHENEVER … DO CALL`、Micro Focus の `INVOKE` に当てはまります。パラメータが別の項目の場合、引数を `BY CONTENT` または `BY VALUE` で渡した場合、呼び出しごとに新しくなる `LOCAL-STORAGE SECTION` の項目の場合は止まりません。`EXEC CICS LINK` や `XCTL` が起動するプログラムは、同じプログラムでも自分の `WORKING-STORAGE SECTION` を持つので、続きます。そのプログラムが `COMMAREA` で返したアドレスだけが、元の項目につながります。

このプログラムは `MOVE` で止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. START-IT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-ONE PIC X(8).
       PROCEDURE DIVISION.
           CALL "AGAIN" USING FIRST-ONE
           GOBACK.
       END PROGRAM START-IT.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AGAIN RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KEPT PIC X(8) VALUE "ABCDEFGH".
       01 DEPTH PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 COPIED PIC X(8).
       LINKAGE SECTION.
       01 GIVEN PIC X(8).
       PROCEDURE DIVISION USING GIVEN.
           ADD 1 TO DEPTH
           IF DEPTH = 1
              CALL "AGAIN" USING KEPT
              DISPLAY KEPT
           ELSE
              MOVE GIVEN(3:6) TO KEPT(1:6)
           END-IF
           GOBACK.
       END PROGRAM AGAIN.
```

メッセージは次のとおりです。

```text
not supported: MOVE with GIVEN and KEPT, which share storage, as the manual calls the result undefined
```

先にパラメータを別の項目へ転記します。次は `CDEFGHGH` を表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. START-IT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-ONE PIC X(8).
       PROCEDURE DIVISION.
           CALL "AGAIN" USING FIRST-ONE
           GOBACK.
       END PROGRAM START-IT.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AGAIN RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KEPT PIC X(8) VALUE "ABCDEFGH".
       01 DEPTH PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 COPIED PIC X(8).
       LINKAGE SECTION.
       01 GIVEN PIC X(8).
       PROCEDURE DIVISION USING GIVEN.
           ADD 1 TO DEPTH
           IF DEPTH = 1
              CALL "AGAIN" USING KEPT
              DISPLAY KEPT
           ELSE
              MOVE GIVEN TO COPIED
              MOVE COPIED(3:6) TO KEPT(1:6)
           END-IF
           GOBACK.
       END PROGRAM AGAIN.
```

## INSPECT TALLYING が記憶域を共有するとき

`INSPECT TALLYING` では、ある句のパターンまたは `BEFORE`、`AFTER` の後ろのテキストが、別の句の計数項目と同じバイトを共有するとき、プログラムは止まります。2 つの計数項目の間は対象外です。IBM のみ、被検査項目が `BEFORE` または `AFTER` の後ろのテキスト（identifier-4）とバイトを共有するときも止まります。どちらも変えないにもかかわらずです（Enterprise COBOL 6.4 Language Reference の 387 ページ）。Micro Focus には `TALLYING` についてこの規則がありません。

次のプログラムは止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TEXT-IN PIC X(8) VALUE "12131441".
       01 COUNT-1 PIC 9 VALUE 0.
       01 COUNT-X REDEFINES COUNT-1 PIC X.
       01 COUNT-2 PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1"
                   COUNT-2 FOR ALL COUNT-X
           DISPLAY COUNT-1 COUNT-2
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined
```

パターンに別の項目を使うと `42` と表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TEXT-IN PIC X(8) VALUE "12131441".
       01 COUNT-1 PIC 9 VALUE 0.
       01 COUNT-X REDEFINES COUNT-1 PIC X.
       01 COUNT-2 PIC 9 VALUE 0.
       01 PATTERN-X PIC X VALUE "4".
       PROCEDURE DIVISION.
           INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1"
                   COUNT-2 FOR ALL PATTERN-X
           DISPLAY COUNT-1 COUNT-2
           GOBACK.
```

`URR061=unguaranteed` では、プログラムは文の手順を順に行い、各手順でそのとき記憶域にある内容を使います。まずすべての作用対象を読み、次に左から文字を比べて各位置で句の順にすべての句を調べ、最後に計数項目に数を入れます。警告を出し、`42` ではなく `40` と表示します。

IBM のみ、次のプログラムは止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. IBM-BEFORE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SS PIC X(8) VALUE "12131441".
       01 PP REDEFINES SS PIC X.
       01 CC PIC 9 VALUE 0.
       01 DD PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           INSPECT SS TALLYING CC FOR ALL "1"
                   DD FOR CHARACTERS BEFORE PP
           DISPLAY CC DD
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: INSPECT with PP and SS, which share storage, as the manual calls the result undefined
```

Micro Focus にはこの規則がありません。そちらではメッセージなしで `40` と表示します。IBM では `URR061=unguaranteed` で警告を出し、`40` と表示します。

## SET が記憶域を共有するとき

送るものが受取り側とバイトを共有すると、`SET` はプログラムを止めます（Enterprise COBOL 6.4 Language Reference の 468 ページ、HRLHLHDPF60RU031）。該当するのは、一方が他方を再定義する 2 つのポインタ、指標データ項目、オブジェクト参照、`CALL` に 2 度渡した同じ項目、アドレスでたどり着く項目です。

- 2 つの受取り側どうしは調べません。Q3 が Q2 を再定義する `SET Q2 Q3 TO Q1` は続きます。
- Micro Focus のポインターからポインターへの `MOVE` は `SET` と同じ動作で、同じ場合に止まります：`MOVE with P1 and P2, which share storage`。
- NM が P を再定義する `SET P TO ENTRY NM` も止まります。N が P を再定義する、ポインタの `SET P UP BY N` と `DOWN BY N` も同じです。マニュアルのページは NM や N を送出し側と呼んでいないので、結果は明らかではありません。
- 受取り側が複数のときは、それぞれをその形のページのとおりに求め（[詳細](move-subscripts.md#set)）、その場所で調べます。

次のプログラムは止まります。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWO-NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BUFFER-1 PIC X(8) VALUE "ABCDEFGH".
       01 WHERE-IT-IS USAGE POINTER.
       01 WHERE-TO-GO REDEFINES WHERE-IT-IS USAGE POINTER.
       LINKAGE SECTION.
       01 SEEN PIC X(8).
       PROCEDURE DIVISION.
           SET WHERE-IT-IS TO ADDRESS OF BUFFER-1
           SET WHERE-TO-GO TO WHERE-IT-IS
           SET ADDRESS OF SEEN TO WHERE-TO-GO
           DISPLAY SEEN
           GOBACK.
```

メッセージは次のとおりです。

```text
not supported: SET with WHERE-IT-IS and WHERE-TO-GO, which share storage, as the manual calls the result undefined
```

2 つ目のポインタに別の記憶域を与えます。次のプログラムは `ABCDEFGH` と表示します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWO-NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BUFFER-1 PIC X(8) VALUE "ABCDEFGH".
       01 WHERE-IT-IS USAGE POINTER.
       01 WHERE-TO-GO USAGE POINTER.
       LINKAGE SECTION.
       01 SEEN PIC X(8).
       PROCEDURE DIVISION.
           SET WHERE-IT-IS TO ADDRESS OF BUFFER-1
           SET WHERE-TO-GO TO WHERE-IT-IS
           SET ADDRESS OF SEEN TO WHERE-TO-GO
           DISPLAY SEEN
           GOBACK.
```

この点を受け入れると、最初のプログラムも `ABCDEFGH` と表示し、警告を出します。

```sh
cobaltite run --dialect MF --unspecified URR061=unguaranteed TWO-NAMES.cbl
```

IBM ではまだのものがあります。`SET` に `ADDRESS OF NODE` があり、その後ろに、レコード NODE の中の受取り側か、添字が NODE の中にある受取り側があるとき（例：`SET ADDRESS OF NODE QE(K OF NODE) TO Q`）、後ろの受取り側は、そのとき NODE が指すレコードで求め、送るものと記憶域を共有するかどうかは調べません。マニュアル（95 ページ）では、K は文の実行前のものです。`ADDRESS OF NODE` には別の `SET` を書いてください。前の K が必要ならもう一方の後ろに、新しい K が必要ならその前に書きます。
