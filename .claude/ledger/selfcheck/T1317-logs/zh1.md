## RECORD 子句中的常量

**写了 `78 KK VALUE 4` 时，`RECORD CONTAINS KK` 就是 `RECORD CONTAINS 4`：效果如同在原处写了 VALUE 子句中的字面量（HRLHLHCLANU014F005）。** 早期的 Cobaltite 忽略这个常量，也不提示。文件的记录因此成了不同长度：文件有一个头部，每条记录也有一个头部。

受影响的是在 `RECORD CONTAINS` 或 `RECORD VARYING` 后写常量（78 层、`CONSTANT` 或指令 `CONSTANT`）的程序，`run`、编译后的程序和 Java 都一样：

| 程序中的写法 | 早期的 Cobaltite | 现在 |
| --- | --- | --- |
| Micro Focus、IBM、ISO 1985：`RECORD CONTAINS KK` | 文件中有头部 | 只有记录，一条接一条 |
| GnuCOBOL：`RECORD CONTAINS KK` 大于最长的记录；`RECORD VARYING TO 10`，写数字也一样 | 只有记录 | 每条记录前有它的长度，与 cobc 3.2 相同 |
| `RECORD VARYING FROM 2 TO KK DEPENDING ON N`，唯一的记录为 4 个字符，`N` 为 3 | 状态 44，没有写出 | 状态 00，已写出 |
| GnuCOBOL 以外：`KK` 小于最长的记录，`RECORD VARYING TO KK` 也一样 | 能运行 | 被拒绝：`the records of F have from 4 to 4 bytes` |
| GnuCOBOL：`RECORD CONTAINS KK TO KK`，或第一个数不小于第二个数的范围 | 能运行 | 以同样的消息被拒绝；cobc 3.2 也会拒绝。请写 `RECORD CONTAINS KK` |
| 索引文件：`RECORD VARYING FROM K2`，而键不在前 `K2` 个字符之内；GnuCOBOL 中 `RECORD CONTAINS K2 TO 4` 也一样 | 能运行 | 被拒绝：`RK is not in all records of F`。请写到键的末尾为止的长度 |
| Micro Focus 且有 `HOSTCONTZERO`：`KK` 为 0 | 能运行 | 与 `RECORD CONTAINS 0` 一样被拒绝。请写长度 |
| `SD` 写了 `RECORD CONTAINS KK`，大于 `GIVING` 后文件的记录 | 能运行 | 与写数字时一样被拒绝：`the records of SF are longer than those of G`。请去掉该子句，或写记录的实际长度 |
| IBM：`78 KK VALUE 2 * 2`；IBM 和 ISO 1985：`78 KK VALUE H"04"` | 能运行，有头部 | 被拒绝：请直接写数字 |

**由厂商产品或其他程序写出的文件，以及 Cobaltite 在该子句中写数字时写出的文件，本来就是正确的，请不要转换。** 新版本能正确读取这些文件，而早期版本不能。需要转换的只有一种：早期 Cobaltite 用 `RECORD CONTAINS` 或 `RECORD VARYING` 后写了常量的程序写出的文件；GnuCOBOL 还包括 `RECORD VARYING TO` 后写数字的情况。

用 `od -A d -t x1 -N 8 data.dat` 查看开头的字节就能区分。以 4 个字符的记录为例：

| 方言 | 早期 Cobaltite 写出的文件 | 对 `RECORD CONTAINS KK` 正确的文件 |
| --- | --- | --- |
| Micro Focus | 以 `30 7e 00 00` 开头，这是 128 字节的头部 | 以第一条记录开头，大小是记录长度的整数倍 |
| IBM | 第一条记录前有 `00 08 00 00`，即记录长度加 4 | 同上 |
| ISO 1985 | 第一条记录前有 `00 04 00 00`，即记录长度 | 同上 |
| GnuCOBOL，`KK` 大于记录 | 以第一条记录开头 | 第一条记录前有 `00 04 00 00` |

**首次运行新版本之前，请先转换这样的文件。** 不转换就用程序打开它，可能会损坏文件，而且多数情况下状态不会提示：

| 旧文件 | 不转换的后果 |
| --- | --- |
| Micro Focus、IBM 和 ISO 1985：顺序文件，`RECORD CONTAINS KK` | `INPUT` 和 `SORT` 把头部当作数据读入；`REWRITE` 会覆盖头部。**`OPEN EXTEND` 得到状态 00，并在后面追加没有头部的记录，此后任何程序都无法正确读取这个文件** |
| 同上，索引文件 | Micro Focus：状态 39。IBM 和 ISO 1985：状态 00，但记录是错的，`WRITE` 会损坏文件 |
| GnuCOBOL：`RECORD CONTAINS KK` 或 `RECORD VARYING TO KK` 大于记录的长度，且所有记录长度相同 | 状态 39，文件保持不变 |
| Micro Focus：`RECORD VARYING FROM 2 TO KK` 或 `TO KK`，`KK` 大于最长的记录 | `INPUT` 和 `I-O` 照常。`OPEN EXTEND` 得到状态 39；索引文件在每次 `OPEN` 时都会使运行停止，`INPUT` 也一样 |

相对文件、IBM 和 ISO 1985 中写了 `RECORD VARYING` 的文件，以及 GnuCOBOL 中含有不同长度记录的文件，都不需要处理。

1. 用新版本重新编译和翻译使用该文件的所有程序。新旧程序不能共用同一个文件。
2. 把旧文件移走并保留：`mv -n data.dat old.dat`。如果之后 `data.dat` 还在，说明已经有一个 `old.dat`。
3. 在下面的程序中，用 `DIALECT` 设置方言，并在两条记录、`LONGEST` 和 `REC-LEN` 中写上你的记录长度。用与你的程序相同的选项编译，然后运行一次。它用 `RECORD VARYING` 描述旧文件，这样会读取头部；新文件则按你的程序中的写法描述：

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

- 带头部的两条记录 `ABCD` 和 `EFGH` 变成 8 个字节 `ABCDEFGH`。
- 它在写出之前会先检查整个 `old.dat`。如果文件不是表中所说的那一种，会显示 `old.dat is not such a file, nothing is done`，Micro Focus 则显示 `old.dat: status 39, nothing is done`。它无法判断文件是谁写的：写了 `RECORD VARYING` 的程序正确写出的文件也有同样的头部。
- 如果 `data.dat` 已经存在，它什么也不做：新文件不能再这样复制一次。
- 较短的记录用空格补足到 `NEW-RECORD` 的长度。
- 索引文件请在两个 `SELECT` 中都写 `ORGANIZATION INDEXED ACCESS DYNAMIC` 和你的程序中的全部键。
- 如果你的程序写的是 `RECORD VARYING FROM 2 TO KK` 或 `TO KK`，请给 `NEW-FILE` 写这个子句，并在后面加上 `DEPENDING ON OLD-LENGTH`，这样记录会保持原来的长度。

**不是整数的写法在运行前就被拒绝。** 以前它们同样被忽略：

| `RECORD CONTAINS` 之后 | 应该怎么写 |
| --- | --- |
| `LENGTH OF W` | 写数字；Micro Focus 也可以在 `W` 之后、`FD` 之前定义常量 `78 W-LENGTH VALUE LENGTH OF W.`，再写 `RECORD CONTAINS W-LENGTH` |
| 数据项 | 写数字或常量 |
| 值为 `"4"`、`4.0`、`X"04"` 或 `-4` 的常量，或 `$SET CONSTANT KK"4"` | `VALUE 4`，或 `$SET CONSTANT KK(4)` |
| `-4` | 写字符数 |

第一种情况 Micro Focus 显示下面的消息；其他方言显示 `needs an integer` 和 `write the number`：

```text
the RECORD clause of F needs an integer or a constant-name with an integer for its value (HRLHLHNOTN, HRLHLHCLANU014F005), and LENGTH OF W is neither: write the number, or the name of a constant of level 78 with this for its VALUE, described behind the item and before this entry
```

**写数字的 `RECORD VARYING TO 4` 现在也能运行。** 以前最短的记录小于 4 时会被拒绝。文件写了 `RECORD VARYING FROM 2` 的报表，也不再因为记录太短而被拒绝。
