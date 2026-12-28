# 由转换后的程序写出的、记录长度不同的索引文件

采用 Micro Focus 方言的程序打开由 Java 程序写出的索引文件时，如果得到 39，应该怎么做。

相关：[转换为 Java](../translation/java.md) · [兼容性](../dialects/compatibility/README.md) · [所有文档](../README.md)

**`run`、编译后的程序和转换为 Java 的程序写出相同的索引文件，并且能互相读取。Java 运行时以旧格式写出的文件需要转换一次。**

- 受影响的：`FD` 有 `RECORD VARYING` 或 `RECORDING MODE V`，并且由带有旧 `KeyedFile.java` 的转换程序写出的索引文件。在旧格式中，每个记录都是最长的长度，后面用空格补足，文件没有文件头。
- 不受影响的：所有记录长度相同的文件、顺序文件，以及由 `run` 或编译后的程序写出的文件。
- 相对文件仍然可以读取。旧运行时给每个记录最长的长度，所以在重新写入该记录之前，`READ` 给出的都是这个长度。

打开这样的文件时，`OPEN` 的 `FILE STATUS` 是 39，错误输出会指出该文件和本页。不会读取任何记录：

```text
warning: f.dat is an indexed file whose records all have 6 characters, not one with records of several lengths. Older versions of the Java runtime wrote such files: docs/using/java-files.md tells how to convert it
```

没有 `FILE STATUS` 项时，运行随后以这条消息结束：

`opening F (f.dat) failed with the status 39`

## 转换文件

1. 重新转换各个程序，使它们都带有相同的 `KeyedFile.java`。
2. 用下面这样的程序复制文件。它把旧文件描述为记录长度相同（最长的长度），新文件的描述则与您的程序相同。**两者都要写出您的程序的全部键，包括副键**：缺少其中一个时，旧文件的 `OPEN` 可能得到 39。
3. 用新文件替换旧文件。

```cobol
       identification division.
       program-id. convert.
       environment division.
       input-output section.
       file-control.
           select old-file assign to "old.dat"
               organization indexed access dynamic
               record key old-key
               alternate record key old-name with duplicates.
           select new-file assign to "new.dat"
               organization indexed access dynamic
               record key new-key
               alternate record key new-name with duplicates.
       data division.
       file section.
       fd old-file.
       01 old-record.
          03 old-key      pic x(2).
          03 old-name     pic x(2).
          03 filler       pic x(2).
       fd new-file record varying from 4 to 6 depending on n.
       01 new-record.
          03 new-key      pic x(2).
          03 new-name     pic x(2).
          03 filler       pic x(2).
       working-storage section.
       01 n               pic 9(4).
       01 at-end          pic x value "n".
       procedure division.
           open input old-file output new-file
           move low-values to old-name
           start old-file key >= old-name
               invalid key move "y" to at-end
           end-start
           if at-end = "n"
               read old-file next at end move "y" to at-end end-read
           end-if
           perform until at-end = "y"
               perform varying n from 6 by -1
                   until n = 4 or old-record(n:1) not = space
               end-perform
               write new-record from old-record
               read old-file next at end move "y" to at-end end-read
           end-perform
           close old-file new-file
           goback.
```

- **没有副键**：去掉两处 `alternate record key`、`start` 语句，以及第一个 `read` 外面的 `if`。
- **带 `DUPLICATES` 的副键**：只有按该键（这里是 `old-name`）读取旧文件，键值相同的记录才保持当初写入的顺序。有多个这样的键时，请按顺序重要的那个键读取；对其他键，键值相同的记录按复制的顺序排列。


旧格式不保存记录的长度。示例去掉了末尾的空格；如果末尾的空格属于您的记录，请根据数据（例如记录的类型）设置 `n`。
