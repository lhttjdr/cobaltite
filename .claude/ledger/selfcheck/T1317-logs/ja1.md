## RECORD 句の定数

**`78 KK VALUE 4` があれば、`RECORD CONTAINS KK` は `RECORD CONTAINS 4` と同じです。VALUE 句の定数をその場所に書いたのと同じ効果になります（HRLHLHCLANU014F005）。** 以前の Cobaltite はこの定数を無視し、何も知らせませんでした。そのためファイルのレコードはいろいろな長さのものになり、ファイルと各レコードにヘッダーが付きました。

影響を受けるのは、`RECORD CONTAINS` または `RECORD VARYING` の後に定数（レベル 78、`CONSTANT`、指令 `CONSTANT`）を書いたプログラムです。`run`、コンパイルしたプログラム、Java のどれでも同じです。

| プログラムの書き方 | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| Micro Focus、IBM、ISO 1985：`RECORD CONTAINS KK` | ファイルにヘッダーがある | レコードだけが続く |
| GnuCOBOL：`RECORD CONTAINS KK` が最も長いレコードより大きい。`RECORD VARYING TO 10` は数字でも同じ | レコードだけ | 各レコードの前に長さが付く。cobc 3.2 と同じ |
| `RECORD VARYING FROM 2 TO KK DEPENDING ON N`、レコードは 4 文字の一つだけ、`N` は 3 | 状態 44、書かれない | 状態 00、書かれる |
| GnuCOBOL 以外：`KK` が最も長いレコードより小さい。`RECORD VARYING TO KK` も同じ | 動いた | 拒否される：`the records of F have from 4 to 4 bytes` |
| GnuCOBOL：`RECORD CONTAINS KK TO KK`、または最初の数が二つ目より小さくない範囲 | 動いた | 同じメッセージで拒否される。cobc 3.2 も拒否する。`RECORD CONTAINS KK` と書く |
| 索引ファイル：`RECORD VARYING FROM K2` で、キーが先頭の `K2` 文字の中にない。GnuCOBOL では `RECORD CONTAINS K2 TO 4` も同じ | 動いた | 拒否される：`RK is not in all records of F`。キーの終わりまでの長さを書く |
| `HOSTCONTZERO` のある Micro Focus：`KK` が 0 | 動いた | `RECORD CONTAINS 0` と同じく拒否される。長さを書く |
| `SD` の `RECORD CONTAINS KK` が `GIVING` の後のファイルのレコードより大きい | 動いた | 数字のときと同じく拒否される：`the records of SF are longer than those of G`。句を取るか、レコードの長さを書く |
| IBM：`78 KK VALUE 2 * 2`。IBM と ISO 1985：`78 KK VALUE H"04"` | 動いた。ヘッダーあり | 拒否される。数字を書く |

**ベンダーの製品やほかのプログラムが書いたファイル、および句に数字を書いた Cobaltite のプログラムが書いたファイルは、そのままで正しいものです。変換しないでください。** 新しい版はこうしたファイルを正しく読みます。以前の版は正しく読めませんでした。変換が必要なのは、`RECORD CONTAINS` または `RECORD VARYING` の後に定数があるプログラムで、以前の Cobaltite が書いたファイルだけです。GnuCOBOL では、`RECORD VARYING TO` の後が数字のものも含みます。

どちらであるかは、`od -A d -t x1 -N 8 data.dat` で見る先頭のバイトでわかります。4 文字のレコードの場合：

| 方言 | 以前の Cobaltite が書いたもの | `RECORD CONTAINS KK` に正しいもの |
| --- | --- | --- |
| Micro Focus | 128 バイトのヘッダー `30 7e 00 00` で始まる | 最初のレコードで始まり、大きさはレコードの長さの倍数 |
| IBM | 最初のレコードの前に `00 08 00 00`、長さに 4 を足したもの | 同じ |
| ISO 1985 | 最初のレコードの前に `00 04 00 00`、その長さ | 同じ |
| GnuCOBOL、`KK` がレコードより大きい | 最初のレコードで始まる | 最初のレコードの前に `00 04 00 00` |

**こうしたファイルは、新しい版を初めて実行する前に変換してください。** 変換せずに開くと、ファイルが壊れることがあり、多くの場合、状態は何も知らせません。

| 古いファイル | 変換しないとどうなるか |
| --- | --- |
| Micro Focus、IBM、ISO 1985：順ファイル、`RECORD CONTAINS KK` | `INPUT` と `SORT` はヘッダーをデータとして読む。`REWRITE` はヘッダーを上書きする。**`OPEN EXTEND` は状態 00 で、ヘッダーのないレコードを後ろに加える。その後は、どのプログラムもこのファイルを正しく読めない** |
| 同じく索引ファイル | Micro Focus：状態 39。IBM と ISO 1985：状態 00 でレコードが違い、`WRITE` はファイルを壊す |
| GnuCOBOL：`RECORD CONTAINS KK` や `RECORD VARYING TO KK` がレコードより大きく、レコードがすべて同じ長さ | 状態 39。ファイルはそのまま |
| Micro Focus：`RECORD VARYING FROM 2 TO KK` や `TO KK` で、`KK` が最も長いレコードより大きい | `INPUT` と `I-O` はそのまま動く。`OPEN EXTEND` は状態 39。索引ファイルでは、`INPUT` を含むどの `OPEN` でも実行が止まる |

相対ファイル、IBM と ISO 1985 で `RECORD VARYING` のあるファイル、GnuCOBOL でいろいろな長さのレコードがあるファイルには、何もする必要がありません。

1. そのファイルを使うプログラムをすべて、新しい版でコンパイルし、変換し直します。古いプログラムと新しいプログラムは同じファイルを共有できません。
2. 古いファイルを別の名前に移し、残しておきます：`mv -n data.dat old.dat`。その後も `data.dat` があれば、`old.dat` がすでにあったということです。
3. 次のプログラムの `DIALECT` に方言を、二つのレコードと `LONGEST`、`REC-LEN` にレコードの長さを書きます。お使いのプログラムと同じオプションでコンパイルし、一度実行します。古いファイルは `RECORD VARYING` で記述するのでヘッダーが読まれ、新しいファイルはお使いのプログラムと同じに記述します。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RENEW.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RAW-FILE ASSIGN TO "old.dat" FILE STATUS RAW-STATUS.
           SELECT OLD-FILE ASSIGN TO "old.dat" FILE STATUS OLD-STATUS.
           SELECT NEW-FILE ASSIGN TO "data.dat" FILE STATUS NEW-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD RAW-FILE RECORD CONTAINS 1.
       01 RAW-BYTE PIC X.
       FD OLD-FILE RECORD VARYING DEPENDING ON OLD-LENGTH.
       01 OLD-RECORD PIC X(4).
       78 REC-LEN VALUE 4.
       FD NEW-FILE RECORD CONTAINS REC-LEN.
       01 NEW-RECORD PIC X(4).
       WORKING-STORAGE SECTION.
      * The dialect: MF, IBM, ISO or GC.
       01 DIALECT PIC X(3) VALUE "MF".
      * The length of OLD-RECORD.
       01 LONGEST PIC 9(5) VALUE 4.
       01 RAW-STATUS PIC XX.
       01 OLD-STATUS PIC XX.
       01 NEW-STATUS PIC XX.
       01 OLD-LENGTH PIC 9(5).
       01 HAS-LENGTHS PIC X VALUE "Y".
       01 FILE-SIZE PIC 9(15) VALUE 0.
       01 WHOLE-RECORDS PIC 9(15).
       01 ODD-BYTES PIC 9(5).
       01 DATA-LEFT PIC 9(8) VALUE 0.
       01 PLACE PIC 9 VALUE 0.
       01 PREFIX PIC X(4).
       01 NUMBER-BYTES PIC X(4).
       01 PREFIX-NUMBER REDEFINES NUMBER-BYTES PIC 9(8) COMP.
       PROCEDURE DIVISION.
       MAIN-PART.
           OPEN INPUT NEW-FILE
           IF NEW-STATUS NOT = "35"
              DISPLAY "data.dat is there already, nothing is done"
              STOP RUN
           END-IF
           IF DIALECT NOT = "MF"
              PERFORM LOOK-AT-FILE
           END-IF
           OPEN INPUT OLD-FILE
           IF OLD-STATUS NOT = "00"
              DISPLAY "old.dat: status " OLD-STATUS
                 ", nothing is done"
              STOP RUN
           END-IF
           OPEN OUTPUT NEW-FILE
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END
                    MOVE OLD-RECORD (1:OLD-LENGTH) TO NEW-RECORD
                    WRITE NEW-RECORD
              END-READ
           END-PERFORM
           CLOSE OLD-FILE NEW-FILE
           STOP RUN.
      * Are there lengths before all records? OPEN tells it for MF.
       LOOK-AT-FILE.
           OPEN INPUT RAW-FILE
           IF RAW-STATUS NOT = "00"
              DISPLAY "old.dat: status " RAW-STATUS
                 ", nothing is done"
              STOP RUN
           END-IF
           PERFORM UNTIL RAW-STATUS NOT = "00"
              READ RAW-FILE
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-BYTE
              END-READ
           END-PERFORM
           CLOSE RAW-FILE
           IF DATA-LEFT > 0 OR PLACE > 0 OR FILE-SIZE = 0
              MOVE "N" TO HAS-LENGTHS
           END-IF
           DIVIDE FILE-SIZE BY LONGEST GIVING WHOLE-RECORDS
              REMAINDER ODD-BYTES
           IF DIALECT = "GC" AND HAS-LENGTHS = "N"
                 AND ODD-BYTES = 0 AND FILE-SIZE > 0
              CONTINUE
           ELSE
              IF DIALECT = "GC" OR HAS-LENGTHS = "N"
                 DISPLAY "old.dat is not such a file, "
                    "nothing is done"
                 STOP RUN
              END-IF
           END-IF.
       LOOK-AT-BYTE.
           ADD 1 TO FILE-SIZE
           IF HAS-LENGTHS = "Y"
              IF DATA-LEFT > 0
                 SUBTRACT 1 FROM DATA-LEFT
              ELSE
                 ADD 1 TO PLACE
                 MOVE RAW-BYTE TO PREFIX (PLACE:1)
                 IF PLACE = 4
                    PERFORM LOOK-AT-PREFIX
                 END-IF
              END-IF
           END-IF.
       LOOK-AT-PREFIX.
           MOVE 0 TO PLACE
           MOVE LOW-VALUES TO NUMBER-BYTES
           MOVE PREFIX (1:2) TO NUMBER-BYTES (3:2)
           MOVE PREFIX-NUMBER TO DATA-LEFT
           IF DIALECT = "IBM" AND DATA-LEFT > 3
              SUBTRACT 4 FROM DATA-LEFT
           END-IF
           IF PREFIX (3:2) NOT = LOW-VALUES OR DATA-LEFT = 0
                 OR DATA-LEFT > LONGEST
              MOVE "N" TO HAS-LENGTHS
           END-IF.
```

- ヘッダー付きの二つのレコード `ABCD` と `EFGH` は、8 バイトの `ABCDEFGH` になります。
- 書く前に `old.dat` の全体を調べます。表にある種類のファイルでなければ、`old.dat is not such a file, nothing is done` と表示します。Micro Focus では `old.dat: status 39, nothing is done` です。だれが書いたファイルかはわかりません。`RECORD VARYING` のあるプログラムが正しく書いたファイルにも、同じヘッダーがあります。
- `data.dat` があれば何もしません。新しいファイルをもう一度このように写してはいけません。
- 短いレコードは、`NEW-RECORD` の長さまで空白で埋められます。
- 索引ファイルでは、両方の `SELECT` に `ORGANIZATION INDEXED ACCESS DYNAMIC` と、お使いのプログラムのすべてのキーを書きます。
- お使いのプログラムに `RECORD VARYING FROM 2 TO KK` や `TO KK` があれば、`NEW-FILE` にその句を書き、後ろに `DEPENDING ON OLD-LENGTH` を付けます。レコードの長さはそのまま残ります。

**整数でないものは実行前に拒否されます。** これも以前は無視されていました。

| `RECORD CONTAINS` の後 | 書き方 |
| --- | --- |
| `LENGTH OF W` | 数字を書く。Micro Focus では、`W` より後で `FD` より前に定数 `78 W-LENGTH VALUE LENGTH OF W.` を定義し、`RECORD CONTAINS W-LENGTH` と書いてもよい |
| データ項目 | 数字か定数 |
| 値が `"4"`、`4.0`、`X"04"`、`-4` の定数、または `$SET CONSTANT KK"4"` | `VALUE 4`、または `$SET CONSTANT KK(4)` |
| `-4` | 文字数 |

最初のものには、Micro Focus では次のメッセージが出ます。ほかの方言では `needs an integer` と `write the number` になります。

```text
the RECORD clause of F needs an integer or a constant-name with an integer for its value (HRLHLHNOTN, HRLHLHCLANU014F005), and LENGTH OF W is neither: write the number, or the name of a constant of level 78 with this for its VALUE, described behind the item and before this entry
```

**数字の `RECORD VARYING TO 4` も動きます。** 最も短いレコードが 4 より短いと拒否されていました。ファイルに `RECORD VARYING FROM 2` がある報告書も、レコードが短すぎるとして拒否されることはなくなりました。
