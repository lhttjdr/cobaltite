# `check` 或 `lint` 对未使用的值有不同说法时

程序没有改动，而 `cobaltite check` 或 `cobaltite lint` 比旧版 Cobaltite 多了或少了 `DAT001`、`DAT002`、`DAT003` 提示时，需要知道的内容。

相关：[lint](lint.md) · [图](../ai/graph-export/README.md#旧版本写出的图) · [文档目录](../README.md#文档目录)

**提示依据语句对该项的实际操作：PL/SQL 只读取的宿主变量需要有值，被调程序或方法得到的项算作已使用。** 程序的运行与以前相同，只有提示不同。

## 受影响的语句

| 语句 | 旧版 | 现在 |
| --- | --- | --- |
| Pro\*COBOL：`EXEC SQL CALL` 或 PL/SQL 块中只被读取的宿主变量，如 `:A + 1` | 没有提示 | 该项从未得到值时为 `DAT003` |
| Pro\*COBOL：只给宿主变量赋值的 PL/SQL 块，如 `:A := 1` | 没有提示 | 该值从未使用时为 `DAT001` |
| Pro\*COBOL：`EXECUTE ... USING` 的宿主变量，而预备的文本可能给它赋值：PL/SQL 块、`CALL`、`RETURNING`，或文件中不是字面量的文本 | 别处都不给它赋值时为 `DAT003` | 没有提示 |
| Micro Focus：`INVOKE` 的 `RETURNING` 之后的项 | 别处都不使用它时为 `DAT001` | 没有提示：方法得到该项及其值 |
| Micro Focus：方法之后括号中的实参 `OB::M(A)` | A 从未得到值时为 `DAT003` | 没有提示，与 `INVOKE OB "M" USING A` 相同：方法可能给它赋值。`BY VALUE`、`BY CONTENT` 和表达式与以前相同 |
| Micro Focus：带下标的 `T(1)::E(2)` | 表 T 被当作以同样方式使用，`COMPUTE` 之后的 E 则没有提示 | 与 `E(1 2)` 相同：E 和 T 的其他项都可有 `DAT001` 和 `DAT003` |
| Micro Focus：属性的 `GETTER` 和 `SETTER` 之后的语句 | 没有提示 | 与方法中相同，有 `DAT001` 和 `DAT003` |
| Micro Focus：`SELF::N` | 别处都不提到 N 时，`lint` 给出 `DAT010`（从未引用） | 没有提示：N 已被引用 |
| Micro Focus：类 C 中的 `C::N`（[其 STATIC 项](methods.md#用类名指明的数据项)） | 别处都不提到 N 时，`lint` 给出 `DAT010` | 没有提示：N 已被引用 |
| `INITIALIZE G REPLACING NUMERIC DATA BY 5` | G 中的所有项都算已赋值 | 只有该类别的项算（HRLHLHPDF90B）：从未赋值的其他项有 `DAT003` |
| `FUNCTION LENGTH(X)` | X 算被使用 | 只用到长度（HRLHLHPDF70O），与 `LENGTH OF X` 相同：X 的值别处都不使用时为 `DAT001`，仅因该函数不会有 `DAT003` |
| Micro Focus：`SPECIAL-NAMES` 中 `CURSOR IS` 的项，而程序的每个 `ACCEPT` 都不使用屏幕，如 `ACCEPT X` | 没有提示 | 该项得到值时为 `DAT001`：只有从屏幕输入的 `ACCEPT` 使用它（HRLHLHPDF801） |
| RM/COBOL：`CALL` 的 `GIVING` 之后的项 | 别处都不使用它时为 `DAT001` | 没有提示：程序得到该项及其值 |
| Micro Focus：`CALL 'SUB' USING A RETURNING A`，SUB 的程序头中没有 `RETURNING`，并且使用了它的形参 | 部分版本没有提示，其他版本为 `DAT002` | A 在 `CALL` 之前没有值时为 `DAT002` |

- 这种 `CALL` 的 `RETURNING` 之后的项，要到程序结束时才得到值（HRLHLHPDF804）。
- 存储过程的实参（如 `CALL P(:A)` 中的 `:A`）可以被读也可以被写，没有提示。
- 依据：Pro\*COBOL Programmer's Guide 10.2 的 6-3 至 6-9、6-16 和 9-22；HRLHLHDPF602；HRLHLHPDF801；HRLHLHCLANU045F001；Enterprise Developer 11.0 的 GUID-DC9A6B61 和 GUID-C5989ABA；RM/COBOL Language Reference 12 的 p. 283。

## 新的提示：同一项在 CALL 中出现两次

```cobol
       identification division.
       program-id. pays.
       data division.
       working-storage section.
       01 amount  pic s9(9) comp-5.
       procedure division.
       main-paragraph.
           call "sub" using amount returning amount
           display amount
           stop run.
       end program pays.
       identification division.
       program-id. sub.
       data division.
       linkage section.
       01 p  pic s9(9) comp-5.
       procedure division using p.
       main-paragraph.
           display p
           move 3 to return-code
           goback.
       end program sub.
```

| 数据项 | `cobaltite check --dialect MF` | 旧版 |
| --- | --- | --- |
| `amount` | `AMOUNT is used by SUB, but it is not given a value before that` | 部分版本没有提示，其他版本相同 |

`sub` 显示 `amount` 时它还没有值：`sub` 结束时才得到 3。请在 `CALL` 之前给 `amount` 赋值。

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

## 新的提示：Micro Focus

```cobol
       identification division.
       program-id. nat.
       data division.
       working-storage section.
       01 g.
          05 t occurs 3.
             10 e pic 9 occurs 2.
             10 f pic 9.
       procedure division.
           move 3 to t(1)::e(2)
           display f(1)
           stop run.
```

| 项 | `cobaltite check --dialect MF` | 旧版 |
| --- | --- | --- |
| `f` | `F is used, but never given a value` | 没有提示 |
| `e` | `E is given a value, but it is never used` | 相同 |

```cobol
       class-id. acct.
       working-storage section.
       01 total  pic 9(4).
       method-id. add-one.
       procedure division.
           move 2 to self::total.
       end method.
       property-id. pr binary-long.
       local-storage section.
       01 rate   pic 9(4).
       01 seen   pic 9(4).
       getter.
           move 1 to seen
           display rate.
       end property.
       end class.
```

| 项 | `cobaltite check --dialect MF` | 旧版 |
| --- | --- | --- |
| `seen` | `SEEN is given a value, but it is never used` | 没有提示 |
| `rate` | `RATE is used, but never given a value` | 没有提示 |

`cobaltite lint --dialect MF` 对 `self::total` 所指的 `total` 不给出 `DAT010`；旧版给出 `data item TOTAL is never referenced`。

## 新的提示：CURSOR IS 的项

```cobol
       identification division.
       program-id. asks.
       environment division.
       configuration section.
       special-names.
           cursor is cur.
       data division.
       working-storage section.
       01 cur     pic 9(4).
       01 answer  pic x(10).
       procedure division.
       main-paragraph.
           move 101 to cur
           accept answer
           display answer
           stop run.
```

| 项 | `cobaltite check --dialect MF` | 旧版 |
| --- | --- | --- |
| `cur` | `CUR is given a value, but it is never used` | 没有提示 |

`accept answer` 不是从屏幕输入，所以光标不会移到 `cur` 所指的位置。如果要用屏幕，写成 `accept answer at 0101`，提示就会消失；否则删去 `cur` 及其子句。带有屏幕名、`AT`、`FROM CRT`、`WITH`、`MODE IS BLOCK` 或 `EXCEPTION` 短语的 `ACCEPT` 从屏幕输入；程序中有 `CONSOLE IS CRT` 时也是如此。
