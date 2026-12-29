# Micro Focus 中有变化的文件状态

Micro Focus 的程序得到的文件状态与旧版 Cobaltite 不同，或者在 `OPEN` 或 `REWRITE` 处停止时，应了解的内容。

相关：[手册没有定论的点](../unspecified-behaviour.md#已登记的点) · [数字](numbers.md) · [全部文档](../README.md)

**只读文件、不存在的文件夹以及文件末尾不完整的记录，现在得到手册规定的状态。** `run`、编译后的程序和 Java 都是如此，适用于方言 `MF` 及其各版本。其他方言不变，以只读方式挂载的文件系统除外。

## 哪些程序受影响

| 情况 | 旧版 | 现在 |
| --- | --- | --- |
| 以 `OPEN I-O` 或 `EXTEND` 打开只读的（或所在文件系统以只读方式挂载的）索引文件或相对文件 | 00，更改在 `CLOSE` 时丢失 | 37（HRLHLPDF613U907） |
| 在以只读方式挂载的文件系统上 `OPEN OUTPUT`，或会创建文件的 `OPEN`；以及以 `I-O`、`EXTEND` 打开顺序文件 | 30 | 37，所有方言都是如此 |
| 在不存在的文件夹中 `OPEN OUTPUT`，或会创建文件的 `I-O`、`EXTEND` | 30 | 9/009（HRERRHRERR0B） |
| 所有记录长度相同的文件中，`READ` 最后一条过短的记录 | 04，记录仍被使用 | 9/018：`READ` 失败，`INTO` 不传送任何内容，记录区不应使用，因为没有页面说明其中是什么，下一次 `READ` 得到 46（HRLHLPDF613U908） |
| 行顺序文件中用更短的行 `REWRITE` 一行 | 程序停止 | 程序因 UFI009 停止，或状态为 00（HRLHLHPDFB05） |
| 在不存在的文件夹中 `OPEN` 一个它不会创建的文件，例如 `INPUT` | 35 | 程序因 UFI055 停止，或得到 35 |

- 没有 `FILE STATUS`、也没有该文件的 `USE` 过程的程序，遇到不成功的状态就会停止。
- `if st = "30"` 或 `if st = "04"` 这样的判断不再能发现这些情况。
- `SORT USING` 和 `MERGE USING` 以同样的方式读取文件。
- 带 `R` 的 `INDD` 文件上的 `ACCEPT` 也以同样的方式读取：最后一条记录过短时，运行以 `failed with the status 9/018` 结束。旧版本会用空格补足该数据项。

## 以 9 开头的状态

第一个字节是字符 `9`，第二个字节是二进制数。`9/009` 是 `9` 加上一个值为 9 的字节，所以对状态做 `DISPLAY` 看不到数字。这个程序会把它显示出来：

```cobol
       identification division.
       program-id. opens.
       environment division.
       input-output section.
       file-control.
           select f assign to "reports/today.dat" file status is st.
       data division.
       file section.
       fd f.
       01 r             pic x(4).
       working-storage section.
       01 st.
          03 st-1       pic x.
          03 st-2       pic x.
          03 st-number redefines st-2 pic x comp-x.
       01 shown         pic 999.
       procedure division.
           open output f
           if st-1 = "9"
              move st-number to shown
              display "status 9/" shown
           else
              display "status " st
           end-if
           goback.
```

没有文件夹 `reports` 时，它显示 `status 9/009`。

应该怎么做：

- **9/009**：在运行之前创建文件夹。
- **37**：把文件设为可写。只读取文件的程序可以改为以 `INPUT` 打开。
- **9/018**：文件长度不是记录长度的整数倍。先检查 `FD` 描述的记录是否与文件中的一致。带行结束符的文本需要 `ORGANIZATION LINE SEQUENTIAL`。

## 没有页面说明结果的情况

以下两点默认使程序停止，给出消息，并且在此之前不更改任何内容。`--unspecified <代码>=unguaranteed` 接受其中一点，并给出警告：

| 点 | 没有说明的内容 | 使用 `unguaranteed` | 不改设置时 |
| --- | --- | --- | --- |
| UFI009 | `REWRITE` 之后较长的旧行剩下什么 | 直到行尾都是空格 | 把各行写到新文件 |
| UFI055 | 状态是 35 还是 9/009 | 35 | 创建文件夹，或写 `SELECT OPTIONAL`，这样得到 05 |

UFI009 的例子，文件 `list.txt` 中有一行 `open item`：

```cobol
       identification division.
       program-id. marks.
       environment division.
       input-output section.
       file-control.
           select f assign to "list.txt" organization line sequential.
       data division.
       file section.
       fd f.
       01 r             pic x(10).
       procedure division.
           open i-o f
           read f
           move "done" to r
           rewrite r
           close f
           display "changed"
           goback.
```

它停止时的消息这样开头：

```text
not supported: REWRITE by a shorter one of the line of the file F which was read last (UFI009 
```

接受该点后，它显示 `changed`，该行是 `done` 加五个空格：

```sh
cobaltite run --dialect MF --unspecified UFI009=unguaranteed marks.cbl
```
