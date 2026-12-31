# T0702, T1209: texts for the code of design round 3 (record lengths)

Anchors in the design: "Two SELECTs with other record lengths". Nothing of this is in docs/ yet: it goes in with the code. The example of the new section and both messages need a test.

## docs/using/other-results.md, table of "Two SELECTs on one indexed file" (lines 1189 and 1190)

Replace the two rows by these three.

en:

| The two describe the file with other alternate keys, and one of them can write | 00 for both | 39 for the `OPEN` of the second (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, IX-11, XVII-76) |
| The same, while both are open `INPUT`, or one is closed | 00 | 00: each reads the records by its own keys |
| The two describe the file with other record lengths, whatever they are opened for | 00 for both, or 39, by the size of the file | 39 for the `OPEN` of the second, see [below](#two-selects-with-other-record-lengths) |

zh:

| 两者对文件的描述有不同的备用键，且其中一个可以写 | 双方都是 00 | 第二个的 `OPEN` 为 39（Enterprise COBOL 6.5 Programming Guide，第 207 页；X3.23-1985，IX-11、XVII-76） |
| 同上，但双方都以 `INPUT` 打开，或其中一个已关闭 | 00 | 00：各自按自己的键读取记录 |
| 两者对文件的描述有不同的记录长度，无论以何种方式打开 | 双方都是 00，或者按文件大小为 39 | 第二个的 `OPEN` 为 39，见[下文](#记录长度不同的两个-select) |

ja:

| 2 つの記述で副レコードキーが違い、一方が書ける | どちらも 00 | 2 つ目の `OPEN` は 39（Enterprise COBOL 6.5 Programming Guide、207 ページ。X3.23-1985、IX-11、XVII-76） |
| 同じ場合で、両方が `INPUT` で開いているか、一方が閉じている | 00 | 00。それぞれが自分のキーでレコードを読む |
| 2 つの記述でレコード長が違う。開き方は問わない | どちらも 00、またはファイルの大きさによって 39 | 2 つ目の `OPEN` は 39。[下の節](#レコード長の違う-2-つの-select)を参照 |

The row "The same, one is open `INPUT` and the other one `OPEN OUTPUT`: a program which converts the file" gets "The same, or with another record length, …"; zh "同上，或记录长度不同，但一个以 `INPUT` 打开，…"; ja "同じ場合、またはレコード長が違う場合で、一方が `INPUT` で開いていて、…".

Bullet "GnuCOBOL stays as it is" gets one sentence at its end. en: "With other record lengths the run stops, see [below](#two-selects-with-other-record-lengths)." zh: "记录长度不同时运行停止，见[下文](#记录长度不同的两个-select)。" ja: "レコード長が違うと実行は止まります。[下の節](#レコード長の違う-2-つの-select)を参照してください。"

## The same page, a new section behind "Two SELECTs on one indexed file"

The message and the program are the same in the three languages. Both need a test: the message by a program with a relative file of 3 records of 8 characters; the program on that file and, with `INDEXED`, `RECORD KEY IS OLD-KEY` and `NEW-KEY`, on an indexed one (tried with `run` and compiled in the three dialects: selfcheck/T0702-logs/design4-convert.log).

en:

## Two SELECTs with other record lengths

**A relative or indexed file which the run has open is not opened a second time by a `SELECT` whose record has another length.** With IBM and ISO 1985 the second `OPEN` has 39 (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, XVII-75). With GnuCOBOL the run stops with exit code 3. The file stays as it is.

```text
not supported: OPEN I-O of the file G (stock.dat) with a longest record of 12 characters, while the run has it open by the file F with a longest record of 8 characters: cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one. The file was not opened. Give both files the longest record with which the data file was made. To use another one, copy the records into a new file first
```

| Programs of one run | An earlier Cobaltite | Now |
| --- | --- | --- |
| Relative file, both only read, or only the one writes whose record fits the file | They ran right (IBM: `READ` of the shorter records by the longer description has 04) | 39 for the second; GnuCOBOL: the run stops. Give both the record of the file |
| Relative file, the other one writes, or both | 00, and after the `CLOSE` one of the two, or neither, could open the file again | The same |
| Indexed file, IBM and ISO 1985 | 39 or 00 for the second, by the size of the file; with 00 it read parts of two records | Always 39 |
| Indexed file, GnuCOBOL | The same | The run stops, also where the program asked for 39 in its `FILE STATUS` |

- **Give both files the record with which the data file was made**, not only the same one: with the wrong length in both, an indexed file can open with 00 and lose records. The program which makes the file with `OPEN OUTPUT` has the right one. If one of the two is shorter, add `02 FILLER PIC X(4)` at its end.
- **To make the records of a file longer, copy them into a new file**, as the program below does. Do not write a relative file anew while you read it: `OPEN OUTPUT` empties it for the reader too.
- **`made anew by the file G` in the message**: this run opened the file `OUTPUT` by `G` while another file was reading it. The file has the records of `G` from then on, so open it by a description like that of `G`.
- **Records of one length and records of several lengths** (`RECORD VARYING`, or record descriptions of several lengths) are two kinds for an indexed file, also with the same longest record. Two descriptions with several lengths open together in GnuCOBOL, as with cobc 3.2.
- **`OPEN OUTPUT` beside a file which is only read is allowed**: it makes the file anew. The reader of an indexed file keeps the records which it had.
- **It does not matter** whether the two name the file by two hard links, or are in two programs of the run.
- **A `SELECT` which is open alone is not checked in this way.** A longer or a shorter record can get 00, and a `REWRITE` then spoils the file.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGER.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT OLD-FILE ASSIGN TO "stock.dat"
               ORGANIZATION IS RELATIVE ACCESS MODE IS SEQUENTIAL
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS OLD-STATE.
           SELECT NEW-FILE ASSIGN TO "stock.new"
               ORGANIZATION IS RELATIVE ACCESS MODE IS RANDOM
               RELATIVE KEY IS RECORD-NUMBER FILE STATUS IS NEW-STATE.
       DATA DIVISION.
       FILE SECTION.
       FD OLD-FILE.
       01 OLD-RECORD.
          02 OLD-KEY PIC 9(4).
          02 OLD-TEXT PIC X(4).
       FD NEW-FILE.
       01 NEW-RECORD.
          02 NEW-KEY PIC 9(4).
          02 NEW-TEXT PIC X(8).
       WORKING-STORAGE SECTION.
       01 RECORD-NUMBER PIC 9(4).
       01 OLD-STATE PIC XX.
       01 NEW-STATE PIC XX.
       PROCEDURE DIVISION.
           OPEN INPUT OLD-FILE.
           OPEN OUTPUT NEW-FILE.
           IF OLD-STATE NOT = "00" OR NEW-STATE NOT = "00"
               DISPLAY "NOT OPENED " OLD-STATE " " NEW-STATE
               STOP RUN.
           READ OLD-FILE NEXT RECORD.
           PERFORM UNTIL OLD-STATE NOT = "00"
               MOVE OLD-KEY TO NEW-KEY
               MOVE OLD-TEXT TO NEW-TEXT
               WRITE NEW-RECORD
               IF NEW-STATE NOT = "00"
                   DISPLAY "NOT WRITTEN " NEW-KEY " " NEW-STATE
               END-IF
               READ OLD-FILE NEXT RECORD
           END-PERFORM.
           DISPLAY "END " OLD-STATE.
           CLOSE OLD-FILE.
           CLOSE NEW-FILE.
           STOP RUN.
```

zh:

## 记录长度不同的两个 SELECT

**运行已经打开的相对文件或索引文件，不会再由记录长度不同的 `SELECT` 打开第二次。** 使用 IBM 和 ISO 1985 时，第二个 `OPEN` 为 39（Enterprise COBOL 6.5 Programming Guide，第 207 页；X3.23-1985，XVII-75）。使用 GnuCOBOL 时，运行以退出码 3 停止。文件保持原样。

(message)

| 同一运行中的程序 | 早期 Cobaltite | 现在 |
| --- | --- | --- |
| 相对文件，双方都只读取，或者只有记录与文件相符的一方写入 | 运行正确（IBM：用较长的描述 `READ` 较短的记录时为 04） | 第二个为 39；GnuCOBOL：运行停止。请让双方都使用该文件的记录长度 |
| 相对文件，另一方写入，或双方都写入 | 00，`CLOSE` 之后其中一个或两个都无法再打开文件 | 相同 |
| 索引文件，IBM 和 ISO 1985 | 第二个按文件大小为 39 或 00；为 00 时读到的是两条记录的片段 | 总是 39 |
| 索引文件，GnuCOBOL | 相同 | 运行停止，即使程序在 `FILE STATUS` 中检查 39 |

- **让两个文件都使用建立数据文件时的记录**，而不只是彼此相同：双方都用错误的长度时，索引文件可能以 00 打开并丢失记录。以 `OPEN OUTPUT` 建立文件的程序中有正确的记录。如果其中一个较短，在末尾加上 `02 FILLER PIC X(4)`。
- **要加长文件的记录，请把记录复制到新文件**，如下面的程序所示。不要一边读取一边重新写入相对文件：`OPEN OUTPUT` 对读取方也会清空它。
- **消息中的 `made anew by the file G`**：本运行在另一个文件读取时，由 `G` 以 `OUTPUT` 打开了该文件。从那时起文件中是 `G` 的记录，因此请用与 `G` 相同的描述打开它。
- **一种长度的记录和多种长度的记录**（`RECORD VARYING`，或长度不同的多个记录描述）对索引文件是两种类型，即使最长的记录相同。在 GnuCOBOL 中，两个都有多种长度的描述可以同时打开，与 cobc 3.2 相同。
- **文件只被读取时，允许同时 `OPEN OUTPUT`**：它会重新建立文件。索引文件的读取方保留它原有的记录。
- **以下情况没有区别：** 用两个硬链接指定文件，或者两者在同一运行的两个程序中。
- **单独打开的 `SELECT` 不做这项检查。** 更长或更短的记录可能得到 00，之后的 `REWRITE` 会损坏文件。

(program)

ja:

## レコード長の違う 2 つの SELECT

**実行が開いている相対ファイルや索引ファイルを、レコード長の違う `SELECT` でもう一度開くことはできません。** IBM と ISO 1985 では 2 つ目の `OPEN` が 39 になります（Enterprise COBOL 6.5 Programming Guide、207 ページ。X3.23-1985、XVII-75）。GnuCOBOL では実行が終了コード 3 で止まります。ファイルはそのままです。

(message)

| 1 つの実行のプログラム | 以前の Cobaltite | 現在 |
| --- | --- | --- |
| 相対ファイル。両方が読むだけか、レコードがファイルに合うほうだけが書く | 正しく動いた（IBM では、長い記述で短いレコードを `READ` すると 04） | 2 つ目は 39。GnuCOBOL では実行が止まる。両方にファイルのレコード長を使う |
| 相対ファイル。もう一方が書くか、両方が書く | 00 で、`CLOSE` の後に一方または両方がファイルを開けなくなった | 同じ |
| 索引ファイル、IBM と ISO 1985 | 2 つ目はファイルの大きさによって 39 か 00。00 のときは 2 つのレコードの断片を読んだ | 常に 39 |
| 索引ファイル、GnuCOBOL | 同じ | 実行が止まる。プログラムが `FILE STATUS` で 39 を調べていても止まる |

- **両方のファイルに、データファイルを作ったときのレコードを使ってください。** 互いに同じにするだけでは足りません。両方が間違った長さだと、索引ファイルは 00 で開き、レコードを失うことがあります。正しいレコードは、`OPEN OUTPUT` でファイルを作るプログラムにあります。一方が短いときは、最後に `02 FILLER PIC X(4)` を加えます。
- **ファイルのレコードを長くするには、新しいファイルにレコードをコピーします。** 下のプログラムがその例です。相対ファイルを読みながら書き直してはいけません。`OPEN OUTPUT` は読む側にとってもファイルを空にします。
- **メッセージの `made anew by the file G`** は、別のファイルが読んでいる間に、この実行が `G` で `OUTPUT` として開いたことを表します。それ以後ファイルには `G` のレコードがあるので、`G` と同じ記述で開いてください。
- **1 つの長さのレコードと、複数の長さのレコード**（`RECORD VARYING`、または長さの違う複数のレコード記述）は、索引ファイルでは別の種類です。最長のレコードが同じでも変わりません。GnuCOBOL では、どちらも複数の長さを持つ 2 つの記述は、cobc 3.2 と同じく一緒に開けます。
- **読むだけのファイルと同時の `OPEN OUTPUT` は使えます。** ファイルを新しく作るからです。索引ファイルを読む側は持っていたレコードを保ちます。
- **次の場合も同じです。** 2 つのハードリンクでファイルを指定している、2 つが同じ実行の別のプログラムにある。
- **単独で開く `SELECT` には、この検査はありません。** 長いレコードや短いレコードでも 00 になることがあり、その後の `REWRITE` はファイルを壊します。

(program)

## The same page, table at the top: one row more

en: | GnuCOBOL, IBM and ISO 1985: [two `SELECT`s of one run on one relative or indexed file, with other record lengths](#two-selects-with-other-record-lengths) | 00 for both where both only read, or 00 and a spoiled file, or 39, by the size of the file | 39 for the second; with GnuCOBOL the run stops, also where both only read | The record with which the file was made in both |

zh: | GnuCOBOL、IBM 和 ISO 1985：[同一运行的两个 `SELECT` 以不同的记录长度使用一个相对文件或索引文件](#记录长度不同的两个-select) | 双方都只读取时为 00；否则为 00 而文件可能损坏，或者按文件大小为 39 | 第二个为 39；使用 GnuCOBOL 时运行停止，双方都只读取时也是如此 | 两者都使用建立文件时的记录 |

ja: | GnuCOBOL、IBM、ISO 1985：[1 つの実行の 2 つの `SELECT` が、違うレコード長で同じ相対ファイルか索引ファイルを使う](#レコード長の違う-2-つの-select) | 両方が読むだけなら 00。ほかは 00 でファイルが壊れることがあるか、ファイルの大きさによって 39 | 2 つ目は 39。GnuCOBOL では実行が止まる。両方が読むだけでも同じ | 両方に、ファイルを作ったときのレコードを書く |

## docs/dialects/compatibility/README.md (en 153, zh 133, ja 133), the clause on 39

en: "with other keys the second `OPEN` has 39 while one of the two can write, and with another record length always, of a relative file too, unless it is `OUTPUT` beside `INPUT`. With GnuCOBOL another record length stops the run."

zh: "键不同时，只要其中一个可以写，第二个 `OPEN` 就得到 39；记录长度不同时总是得到 39，相对文件也是如此；与 `INPUT` 同时的 `OUTPUT` 除外。使用 GnuCOBOL 时，记录长度不同会使运行停止。"

ja: "キーが違えば、一方が書ける間は 2 つ目の `OPEN` が 39 になります。レコード長が違えば、相対ファイルでも常に 39 です。`INPUT` と同時の `OUTPUT` は別です。GnuCOBOL では、レコード長が違うと実行が止まります。"

## docs/evidence/README.md, "Other dialects: a relative or indexed file which another run, or another SELECT, has open" (English only), GnuCOBOL, one bullet more

- One run with two `SELECT`s whose records have other lengths, 8 and 12 characters: both have 00, in every order.
  - Relative: each reads and writes at the places of its own length. In a file with 3 records of 8, the longer one gets record 1, parts of records 2 and 3 for record 2, and 30 for record 3; its `REWRITE` of record 2 writes over the end of record 2 and the length of record 3 of the other one. `OPEN OUTPUT` of the longer one beside `INPUT` of the shorter one: 00, and all of its records are in the file.
  - Indexed: each reads whole records, whether they have one length or several. The `CLOSE` which comes last wins. A file which got a longer record gives the shorter `SELECT` 39 at `OPEN`, or 43 at `READ`.

XVII-75 in the bullet on X3.23-1985: "The fixed file attributes …" gets "the minimum and maximum record size and the record type, for every organization".

## Comments and test names with a wrong page

Status 39 of X3.23-1985 is on VIII-4 and IX-5; VIII-5 and IX-6 have 9x and stay for that. `apps/cobaltite-cli/tests/two_runs/one_store.rs:4` cites IX-6 for 39: IX-5. The evidence page gets "39: VIII-4, IX-5".
