# 副键中被抑制的值（Micro Focus）

`ALTERNATE RECORD KEY` 的 `SUPPRESS` 做什么，以及带有它的程序为什么会因 `UFI057` 或 `UFI058` 停止。

相关：[这些点](../unspecified-behaviour.md) · [索引文件及其键](indexed-files.md) · [全部文档](../README.md)

**如果记录的副键全部由被抑制的字符组成，记录会被保存，但不进入该键的索引（fhmisc）。** `run`、编译后的程序和 Java 相同。

- `WRITE` 保存记录，用记录键 `READ` 可以找到它。
- 其他记录也有被抑制的值时，`WRITE` 和 `REWRITE` 得到 00，而不是 02：索引中没有重复。
- 用被抑制的值执行 `READ` 或带 `=` 的 `START` 找不到记录：`INVALID KEY`，状态 23。
- 按副键执行的 `READ NEXT` 和 `READ PREVIOUS` 跳过这些记录。
- `REWRITE` 改为被抑制的值时，记录离开索引；从该值改为其他值时，记录进入索引。
- 只在部分位置上有该字符的键在索引中。

第一条是手册的规则。其他各条由它推出，没有页面写明。

## 什么会使程序停止

| 程序 | 结果 | 怎么做 |
| --- | --- | --- |
| 抑制的值由不同的字符组成，例如 `ALL "AB"`，或者键含有 DBCS 字符 | 运行之前拒绝，每个级别都如此：`UFI057` | 使用一个字符。在整个键上重复的同一字符，例如 `ALL "AA"`，也算一个 |
| 该键没有 `DUPLICATES` | 运行之前拒绝，每个级别都如此：`UFI058` | 如果两个记录可以有相同的值，写 `WITH DUPLICATES` |
| 对 `RECORD KEY` 写了 `SUPPRESS` | 运行之前拒绝 | 去掉它：只有副键可以这样 |

`SUPPRESS` 是键的一部分。没有它的程序打开用它创建的文件时得到 39，反过来也一样。这种文件的第一行是 `cobaltite indexed file 3`，旧版 Cobaltite 拒绝它。

旧版 Cobaltite 拒绝所有带 `SUPPRESS` 的程序，所以以前能运行的程序都不受影响。

## 示例

```cobol
       identification division.
       program-id. sparse.
       environment division.
       input-output section.
       file-control.
           select customers assign to "f.dat"
             organization is indexed access is dynamic
             record key is c-number
             alternate record key is c-phone
               with duplicates suppress when spaces
             file status is c-status.
       data division.
       file section.
       fd customers.
       01 customer.
          03 c-number   pic x(2).
          03 c-phone    pic x(4).
       working-storage section.
       01 c-status      pic xx.
       procedure division.
       main-paragraph.
           open output customers
           move "01" to c-number move spaces to c-phone
           write customer
           move "02" to c-number move "5511" to c-phone
           write customer
           move "03" to c-number move spaces to c-phone
           write customer
           close customers
           open input customers
           move low-values to c-phone
           start customers key is > c-phone
           perform until c-status = "10"
             read customers next record
               not at end display c-number
             end-read
           end-perform
           move spaces to c-phone
           read customers key is c-phone
             invalid key display c-status
           end-read
           move "01" to c-number
           read customers key is c-number
             not invalid key display c-number
           end-read
           close customers
           goback.
```

两个客户没有电话号码。程序显示 `c-phone` 索引中唯一的客户、用空格执行 `READ` 的状态，以及按编号找到的第一个客户：

```sh
cobaltite run --dialect MF sparse.cbl
```

```text
02
23
01
```
