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

en:

## Two SELECTs with other record lengths

**A relative or indexed file which the run has open is not opened a second time by a `SELECT` whose record has another length.** With IBM and ISO 1985 the second `OPEN` has 39 (Enterprise COBOL 6.5 Programming Guide, p. 207; X3.23-1985, XVII-75), and the file stays as it is. With GnuCOBOL the run stops with exit code 3. Before, both had 00 for a relative file, and after the `CLOSE` one of them, or neither, could open it again.

```text
not supported: OPEN I-O of the file G (stock.dat), whose longest record has 12 characters, while the run has the file open with 8: cobc 3.2 opens it, and each of the two then reads and writes parts of the records of the other one. The file was not opened. Give both the same record length
```

- **What to do:** give both files the same record length, such as `02 FILLER PIC X(4)` at the end of the shorter record. A file which was made with the shorter record has to be converted first: read it by the old description and write its records into a file with another name. Do not write a relative file anew while it is read: `OPEN OUTPUT` empties it for the reader too.
- **`OPEN OUTPUT` beside a file which is only read is allowed**: it makes the file anew. The reader of an indexed file keeps the records which it had; a relative file is emptied for the reader too.
- **It does not matter** whether the two are open `INPUT` only, whether they name the file by two hard links, or whether they are in two programs of the run.
- **An indexed file of GnuCOBOL whose two descriptions both have records of several lengths** (`RECORD VARYING`, or record descriptions of several lengths) is opened by both, as with cobc 3.2.
- **A `SELECT` which is open alone is not checked in this way**: a longer record can get 00, and a `REWRITE` then spoils the file.

zh:

## 记录长度不同的两个 SELECT

**运行已经打开的相对文件或索引文件，不会再由记录长度不同的 `SELECT` 打开第二次。** 使用 IBM 和 ISO 1985 时，第二个 `OPEN` 为 39（Enterprise COBOL 6.5 Programming Guide，第 207 页；X3.23-1985，XVII-75），文件保持原样。使用 GnuCOBOL 时，运行以退出码 3 停止。以前相对文件的双方都得到 00，而 `CLOSE` 之后其中一个或两个都无法再打开它。

(the message, as above)

- **处理方法：** 让两个文件的记录长度相同，例如在较短的记录末尾加上 `02 FILLER PIC X(4)`。用较短记录建立的文件要先转换：按旧的描述读取，把记录写入另一个名称的文件。不要一边读取一边重新写入相对文件：`OPEN OUTPUT` 对读取方也会清空它。
- **文件只被读取时，允许同时 `OPEN OUTPUT`**：它会重新建立文件。索引文件的读取方保留它原有的记录；相对文件对读取方也会清空。
- **以下情况没有区别：** 双方都只以 `INPUT` 打开、用两个硬链接指定文件，或者两者在同一运行的两个程序中。
- **GnuCOBOL 的索引文件，如果两个描述都有多种长度的记录**（`RECORD VARYING`，或长度不同的多个记录描述），双方都能打开，与 cobc 3.2 相同。
- **单独打开的 `SELECT` 不做这项检查**：更长的记录可能得到 00，之后的 `REWRITE` 会损坏文件。

ja:

## レコード長の違う 2 つの SELECT

**実行が開いている相対ファイルや索引ファイルを、レコード長の違う `SELECT` でもう一度開くことはできません。** IBM と ISO 1985 では 2 つ目の `OPEN` が 39 になり（Enterprise COBOL 6.5 Programming Guide、207 ページ。X3.23-1985、XVII-75）、ファイルはそのままです。GnuCOBOL では実行が終了コード 3 で止まります。以前は相対ファイルでどちらも 00 になり、`CLOSE` の後に一方または両方がファイルを開けなくなりました。

(the message, as above)

- **対処：** 両方のファイルのレコード長を同じにします。たとえば短いほうのレコードの最後に `02 FILLER PIC X(4)` を加えます。短いレコードで作ったファイルは先に変換します。古い記述で読み、レコードを別の名前のファイルに書いてください。相対ファイルを読みながら書き直してはいけません。`OPEN OUTPUT` は読む側にとってもファイルを空にします。
- **読むだけのファイルと同時の `OPEN OUTPUT` は使えます。** ファイルを新しく作るからです。索引ファイルを読む側は持っていたレコードを保ちます。相対ファイルは読む側にとっても空になります。
- **次の場合も同じです。** 両方が `INPUT` だけで開いている、2 つのハードリンクでファイルを指定している、2 つが同じ実行の別のプログラムにある。
- **GnuCOBOL の索引ファイルで、2 つの記述がどちらも複数の長さのレコードを持つ場合**（`RECORD VARYING`、または長さの違う複数のレコード記述）は、cobc 3.2 と同じく両方が開けます。
- **単独で開く `SELECT` には、この検査はありません。** 長いレコードでも 00 になることがあり、その後の `REWRITE` はファイルを壊します。

## The same page, table at the top: one row more

en: | GnuCOBOL, IBM and ISO 1985: [two `SELECT`s of one run on one relative or indexed file, with other record lengths](#two-selects-with-other-record-lengths) | 00 for both, and the file could be spoiled at `CLOSE` | 39 for the second; with GnuCOBOL the run stops | The same record length in both |

zh: | GnuCOBOL、IBM 和 ISO 1985：[同一运行的两个 `SELECT` 以不同的记录长度使用一个相对文件或索引文件](#记录长度不同的两个-select) | 双方都是 00，文件可能在 `CLOSE` 时损坏 | 第二个为 39；使用 GnuCOBOL 时运行停止 | 两者使用相同的记录长度 |

ja: | GnuCOBOL、IBM、ISO 1985：[1 つの実行の 2 つの `SELECT` が、違うレコード長で同じ相対ファイルか索引ファイルを使う](#レコード長の違う-2-つの-select) | どちらも 00 で、`CLOSE` でファイルが壊れることがあった | 2 つ目は 39。GnuCOBOL では実行が止まる | 両方に同じレコード長を書く |

## docs/dialects/compatibility/README.md (en 153, zh 133, ja 133), the clause on 39

en: "with other keys the second `OPEN` has 39 while one of the two can write, and with another record length always, of a relative file too, unless it is `OUTPUT` beside `INPUT`. With GnuCOBOL another record length stops the run."

zh: "键不同时，只要其中一个可以写，第二个 `OPEN` 就得到 39；记录长度不同时总是得到 39，相对文件也是如此；与 `INPUT` 同时的 `OUTPUT` 除外。使用 GnuCOBOL 时，记录长度不同会使运行停止。"

ja: "キーが違えば、一方が書ける間は 2 つ目の `OPEN` が 39 になります。レコード長が違えば、相対ファイルでも常に 39 です。`INPUT` と同時の `OUTPUT` は別です。GnuCOBOL では、レコード長が違うと実行が止まります。"

## docs/evidence/README.md, "Other dialects: a relative or indexed file which another run, or another SELECT, has open" (English only), GnuCOBOL, one bullet more

- One run with two `SELECT`s whose records have other lengths, 8 and 12 characters: both have 00, in every order.
  - Relative: each reads and writes at the places of its own length. In a file with 3 records of 8, the longer one gets record 1, parts of records 2 and 3 for record 2, and 30 for record 3; its `REWRITE` of record 2 writes over the end of record 2 and the length of record 3 of the other one. `OPEN OUTPUT` of the longer one beside `INPUT` of the shorter one: 00, and all of its records are in the file.
  - Indexed: each reads whole records, whether they have one length or several. The `CLOSE` which comes last wins. A file which got a longer record gives the shorter `SELECT` 39 at `OPEN`, or 43 at `READ`.

XVII-75 in the bullet on X3.23-1985: "The fixed file attributes …" gets "the minimum and maximum record size and the record type, for every organization".
