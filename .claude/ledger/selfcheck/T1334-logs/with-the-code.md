# T1334: what changes together with the code

No existing row, message, option or list tells the old statuses. The rows FILES-1500 to 1503 and 1505 to 1508 get their programs in `file_cases.txt` and `file_cases` as test, and `yes` in the three ways; FILES-1504 stays `defect` (its program is not written, or with `wrong` in the three ways).
`docs/using/other-results.md`, en, zh, ja: this row in the first table, behind the GnuCOBOL rows. Its example is FILES-1502 (2q).

en:
| GnuCOBOL: a `REWRITE` of an indexed file whose record would double a key, in a program which looks at the `FILE STATUS`: with `ACCESS SEQUENTIAL` the prime key was changed after the `READ`, and another record has it or an alternate key without `DUPLICATES`; in Java also with `ACCESS RANDOM` or `DYNAMIC`, where no record has the prime key and another one has the alternate key | 21 | 22, as with cobc 3.2. `INVALID KEY` is executed and the file stays, as before | Ask for 22 where the program asks for 21, or write `INVALID KEY` |

zh:
| GnuCOBOL：对索引文件执行 `REWRITE`，记录会使某个键重复，而程序检查 `FILE STATUS`：`ACCESS SEQUENTIAL` 时在 `READ` 之后改了主键，且另一条记录已有该主键或某个没有 `DUPLICATES` 的备用键；在 Java 中还包括 `ACCESS RANDOM` 或 `DYNAMIC` 时没有记录具有该主键、而另一条记录具有该备用键的情形 | 21 | 22，与 cobc 3.2 相同。`INVALID KEY` 照常执行，文件不变，与以前相同 | 程序检查 21 的地方也检查 22，或者写 `INVALID KEY` |

ja:
| GnuCOBOL：索引ファイルの `REWRITE` でキーが重複することになり、プログラムが `FILE STATUS` を調べる場合：`ACCESS SEQUENTIAL` では `READ` の後に主キーを変え、その主キーか `DUPLICATES` のない副キーを別のレコードが持つとき。Java では `ACCESS RANDOM` と `DYNAMIC` で、その主キーのレコードがなく、副キーを別のレコードが持つときも | 21 | cobc 3.2 と同じ 22。`INVALID KEY` は以前と同じく実行され、ファイルは変わりません | 21 を調べる箇所で 22 も調べるか、`INVALID KEY` を書きます |

