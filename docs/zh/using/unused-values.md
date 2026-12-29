# `check` 或 `lint` 对未使用的值有不同说法时

程序没有改动，而 `cobaltite check` 或 `cobaltite lint` 比旧版 Cobaltite 多了或少了 `DAT001`、`DAT003` 提示时，需要知道的内容。

相关：[lint](lint.md) · [图](../ai/graph-export/README.md#旧版本写出的图) · [文档目录](../README.md#文档目录)

**提示依据语句对该项的实际操作：PL/SQL 只读取的宿主变量需要有值，被调程序或方法得到的项算作已使用。** 程序的运行与以前相同，只有提示不同。

## 受影响的语句

| 语句 | 旧版 | 现在 |
| --- | --- | --- |
| Pro\*COBOL：`EXEC SQL CALL` 或 PL/SQL 块中只被读取的宿主变量，如 `:A + 1` | 没有提示 | 该项从未得到值时为 `DAT003` |
| Pro\*COBOL：只给宿主变量赋值的 PL/SQL 块，如 `:A := 1` | 没有提示 | 该值从未使用时为 `DAT001` |
| Pro\*COBOL：`EXECUTE ... USING` 的宿主变量，而预备的文本可能给它赋值：PL/SQL 块、`CALL`、`RETURNING`，或文件中不是字面量的文本 | 别处都不给它赋值时为 `DAT003` | 没有提示 |
| Micro Focus：`INVOKE` 的 `RETURNING` 之后的项 | 别处都不使用它时为 `DAT001` | 没有提示：方法得到该项及其值 |
| RM/COBOL：`CALL` 的 `GIVING` 之后的项 | 别处都不使用它时为 `DAT001` | 没有提示：程序得到该项及其值 |

- 存储过程的实参（如 `CALL P(:A)` 中的 `:A`）可以被读也可以被写，没有提示。
- 依据：Pro\*COBOL Programmer's Guide 10.2 的 6-3 至 6-9、6-16 和 9-22；HRLHLHDPF602；RM/COBOL Language Reference 12 的 p. 283。

## 新的提示：Pro\*COBOL

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 amount  pic 9(4).
       01 result  pic 9(4).
       01 total   pic 9(4).
       procedure division.
       main-paragraph.
           exec sql call p1(:amount + 1) end-exec
           exec sql execute
               begin :result := 1; end;
           end-exec
           move 1 to total
           display total
           stop run.
```

| 项 | `cobaltite check --dialect MF --sql oracle` | 旧版 |
| --- | --- | --- |
| `amount` | `AMOUNT is used, but never given a value` | 没有提示 |
| `result` | `RESULT is given a value, but it is never used` | 没有提示 |

在语句之前给 `amount` 赋值；在语句之后使用 `result`，或去掉它。如果本来就是这样写的，可以对该行关闭规则（[lint](lint.md)）。

## 不再有的提示：Pro\*COBOL

```cobol
       identification division.
       program-id. prep.
       data division.
       working-storage section.
       01 result  pic 9(4).
       procedure division.
       main-paragraph.
           exec sql
               prepare s1 from 'begin :x := 5; end;'
           end-exec
           exec sql execute s1 using :result end-exec
           display result
           stop run.
```

旧版：`RESULT is used, but never given a value`。`cobaltite check --dialect MF --sql oracle` 对 `result` 没有提示：该块给它赋值。

## 不再有的提示：Micro Focus

```cobol
       identification division.
       program-id. inv.
       environment division.
       object section.
       class-control.
           chararray is class "chararry".
       data division.
       working-storage section.
       01 obj    object reference.
       01 result pic 9(9) comp-5.
       procedure division.
           invoke chararray "new" returning obj
           move 1 to result
           invoke obj "size" returning result
           stop run.
```

旧版：`RESULT is given a value, but it is never used`。`cobaltite check --dialect MF` 对 `result` 没有提示。

## 不再有的提示：RM/COBOL

```cobol
       identification division.
       program-id. giv.
       data division.
       working-storage section.
       01 result pic s9(4) binary.
       procedure division.
       main-paragraph.
           move 1 to result.
           call "sub" giving result.
           stop run.
```

旧版：`RESULT is given a value, but it is never used`。`cobaltite check --dialect RM` 对 `result` 没有提示。
