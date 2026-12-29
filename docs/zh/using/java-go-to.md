# 翻译成 Java 的程序在以前结束的地方继续执行

翻译后的程序比用旧版 Cobaltite 翻译时执行得更多时，应了解的内容。

相关：[Java 运行时的索引文件](java-files.md) · [全部文档](../README.md)

**在 Java 中，从语句的任何短语里 `GO TO`，都会转到相应的段落，与 `cobaltite run` 相同。** 如果短语是下列之一，而且没有别的途径到达该段落，旧版生成的 Java 代码会在那里结束程序，且没有任何消息。

## 哪些程序受影响

只有用 `cobaltite java` 翻译的程序。`run` 和编译后的程序一直是正确的。`GO TO` 位于下列短语之一，并且在第一个段落之前，或在没有别的途径到达该段落的节中：

- `SEARCH` 和 `SEARCH ALL` 的 `WHEN`；
- `WRITE` 的 `AT END-OF-PAGE`；
- 以字面量给出程序名的 `CALL` 的 `ON EXCEPTION` 或 `ON OVERFLOW`，而该程序不在给出的程序之中。

旧的 Java 代码在该段落处有注释 `Nothing performs this`。

## 示例

```cobol
       identification division.
       program-id. prices.
       data division.
       working-storage section.
       01 codes          pic x(6) value "A10B20".
       01 table-of-codes redefines codes.
          03 entry-of    occurs 2 indexed by x.
             05 code-of  pic x.
             05 price    pic 99.
       procedure division.
           set x to 1.
           search entry-of
               when code-of(x) = "B" go to found
           end-search.
           display "no such code".
           stop run.
       found.
           display price(x).
           call "PRTPRICE"
               on exception go to no-printer
           end-call.
           stop run.
       no-printer.
           display "not printed".
           stop run.
```

`PRTPRICE` 不存在。`cobaltite run`、编译后的程序和 Java 都显示：

```text
20
not printed
```

旧版生成的 Java 代码什么也不显示，并以状态 0 结束。

## 怎么办

- 用 `cobaltite java` 重新翻译程序，并编译 Java 代码。COBOL 源程序不用改。
- 请检查旧的 Java 代码写出的文件和其他结果：这种 `GO TO` 之后的语句没有执行。
