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
| Micro Focus：`INVOKE A AS C "m"` 的项 | 别处都不给 A 赋值时为 `DAT003`；A 之前指定的程序有 `CAL002` | 没有提示：方法可能读它，也可能给它赋值。在此之前使用 A 时为 `DAT002`，之后的 `CALL A` 为 `CAL001`（[示例](#不同的提示invoke--as-的项)） |
| Db2 和 OpenESQL：不带冒号的 SQLDA，如 `DESCRIBE S1 INTO DA` | 如同没有语句提到 DA：`SQLN` 为 `DAT001`，`SQLD` 为 `DAT003` | 与 `:DA` 相同，没有提示；DA 没有描述时为 `DA is not defined` |
| Micro Focus：带下标的 `T(1)::E(2)` | 表 T 被当作以同样方式使用，`COMPUTE` 之后的 E 则没有提示 | 与 `E(1 2)` 相同：E 和 T 的其他项都可有 `DAT001` 和 `DAT003` |
| Micro Focus：属性的 `GETTER` 和 `SETTER` 之后的语句 | 没有提示 | 与方法中相同，有 `DAT001` 和 `DAT003` |
| Micro Focus：`SELF::N` | 别处都不提到 N 时，`lint` 给出 `DAT010`（从未引用） | 没有提示：N 已被引用 |
| Micro Focus：类 C 中的 `C::N`（[其 STATIC 项](methods.md#用类名指明的数据项)） | 别处都不提到 N 时，`lint` 给出 `DAT010` | 没有提示：N 已被引用 |
| Micro Focus：`WAIT T`，T 是没有别处提到的线程指针或事件指针 | `lint` 对 T 报告 `DAT010`（从未被引用） | 不再报告：WAIT 读取 T |
| `SET N TO LENGTH OF A`，A 没有别处提到 | `lint` 对 A 报告 `DAT010`（从未被引用） | 不再报告：A 被提到；没有定义的 A 报告为 `A is not defined` |
| `SET N TO LENGTH OF A` 或 `SET IX TO LENGTH OF A` | `run`、`compile` 和 `java` 拒绝该程序：`A is not defined` | 可以运行：N 得到 A 的长度 |
| Micro Focus：`WAIT FOR TH RETURNING A STATUS N`，之后不读 A 和 N | `check` 不报告；没有别处提到 TH 时，`lint` 对 TH 报告 `DAT010` | 对 A 和 N 报告 `DAT001`；对 TH 不再报告 `DAT010` |
| `SET LENGTH OF L TO N`；`ACCEPT ... CURSOR N` | N 没有得到值时，对 N 报告 `DAT003` | 相同。这些语句、`WAIT`、`CREATE`、`CATCH` 以及 `SORT`、`MERGE` 新告知的写入不会使任何程序被拒绝，`CONSTANT` 数据项也一样 |
| `INITIALIZE G REPLACING NUMERIC DATA BY 5` | G 中的所有项都算已赋值 | 只有该类别的项算（HRLHLHPDF90B）：从未赋值的其他项有 `DAT003` |
| `FUNCTION LENGTH(X)` | X 算被使用 | 只用到长度（HRLHLHPDF70O），与 `LENGTH OF X` 相同：X 的值别处都不使用时为 `DAT001`，仅因该函数不会有 `DAT003` |
| Micro Focus：`SPECIAL-NAMES` 中 `CURSOR IS` 的项，而程序的每个 `ACCEPT` 都不使用屏幕，如 `ACCEPT X` | 没有提示 | 该项得到值时为 `DAT001`：只有从屏幕输入的 `ACCEPT` 使用它（HRLHLHPDF801） |
| Micro Focus：从屏幕输入而没有 `UPDATE`、`SECURE` 和 `NO-ECHO` 的 `ACCEPT` 的项，如 `ACCEPT X AT 0101` | 别处都不使用它时为 `DAT001` | 没有提示：该语句会显示项中的内容。在它之前有别的语句在 X 没有值时使用 X（如 `ADD 1 TO X`）时，对那条语句为 `DAT002`（[示例](#减少的提示从屏幕输入的-accept)） |
| RM/COBOL：`CALL` 的 `GIVING` 之后的项 | 别处都不使用它时为 `DAT001` | 没有提示：程序得到该项及其值 |
| Micro Focus：`CALL 'SUB' USING A RETURNING A`，SUB 的程序头中没有 `RETURNING`，并且使用了它的形参 | 部分版本没有提示，其他版本为 `DAT002` | A 在 `CALL` 之前没有值时为 `DAT002` |
| `ACCEPT A FROM B`，B 是数据项 | `B is given a value, but it is never used`（`DAT001`），并不正确 | 没有提示；别处都不给 B 赋值时为 `B is used, but never given a value`（`DAT003`），GnuCOBOL 除外，它有初值 |
| `DISPLAY A UPON B`，B 是数据项，也可以是 ACUCOBOL-GT 的句柄 | 没有提示 | 与 `ACCEPT` 相同，为 `DAT003` |
| 屏幕 `ACCEPT` 的 `ACCEPT ... ON EXCEPTION M` | 别处都不给 M 赋值时为 `DAT003` | 没有提示；之后不使用 M 时为 `DAT001` |
| `JSON PARSE D INTO G SUPPRESS X OF G` | G 的其余部分被使用时，X 为 `DAT001` | 没有提示 |
| `DISPLAY` 或 `ACCEPT` ... `PIC` ... `DEPENDING ON N`（GnuCOBOL） | 不查找该名字：N 没有使用，所以 `MOVE` 到 N 为 `DAT001`；未定义的 N 不提示 | N 算作已使用并已赋值：没有 `DAT001`；N 没有描述时 `check` 提示 N 未定义 |
| `DISPLAY` 或 `ACCEPT` ... `PIC` ... `LOCALE SIZE IS N`（GnuCOBOL、ILE、Hitachi、ISO 2002 及以后） | N 没有使用，所以 `MOVE` 到 N 为 `DAT001`；别处无值读取 N 时为 `DAT003`（ILE、Hitachi、ISO 2002 及以后；GnuCOBOL 没有）；未定义的 N 不提示 | N 算作已使用并已赋值：没有 `DAT001`，别处读取 N 也没有 `DAT003`；N 没有描述时 `check` 提示 N 未定义 |
| `ENTER "f" OF B USING A`，B 是数据项 | 别处都不使用 B 时为 `DAT001`（写入给 B 赋值） | 别处都不给 B 赋值也不读 B 时没有提示；B 被读取而没有值时为 `DAT003`（GnuCOBOL 除外）。之前的 `MOVE` 在没有人读 B 时仍有 `DAT001` |
| `EXHIBIT A UPON B`；`REPLY A UPON B`（Hitachi）；`CALL "S" OF B`（Tandem）；`GENERATE N`；`CALL N "S"` 或 `ENTRY N "E1"`（调用约定，不在 `SPECIAL-NAMES` 中），名字是数据项 | 没有提示：图中为 `any`，算作使用和赋值 | 项被赋值而从未读取时为 `DAT001`；被读取而从未赋值时为 `DAT003`（GnuCOBOL 除外） |
| `CALL ... BY VALUE LENGTH OF (A)` | 别处都不给 A 赋值时为 `DAT003` | 没有提示，与 `LENGTH OF A` 相同 |
| `PERFORM Q-S (A N + 1)`；`PERFORM Q-S (FUNCTION UPPER-CASE(N))` 和 `ENTER ... USING FUNCTION UPPER-CASE(N)`：表达式或函数中的 N，按读取计 | 没有提示：`any` 算作使用和赋值 | 如果 N 没有值，则报 `DAT003`，与其他读取相同；单独的项 A 不变 |
| `WAIT`、`RETRY`、`CATCH`、`CREATE`、`RESET`、同步项的 `OPEN`、`RECEIVE ... BEFORE TIME` 以及其他新的访问 | 没有提示：`any` 算作使用和赋值 | 新的写入未被读取时为 `DAT001`；新的读取得不到值时为 `DAT003` |
| `WAIT FOR N`（N 读作线程或事件指针） | 不查找该名字：`check` 对 N 没有提示 | N 是数据项：未描述时报告 `N is not defined` |
| Micro Focus：对带限定或下标的线程指针、事件指针执行 `WAIT`（`WAIT T OF G`、`WAIT TT(1)`） | 程序因无法解析而被拒绝 | 能解析；`run`、`compile` 和 `java` 以尚不支持拒绝（`not supported: WAIT T OF G`） |
| `DISPLAY` ... `CURSOR`、`PROMPT`、`BEFORE TIME`、`TIME-OUT` 或 `FIRST FIELD` M；`START` ... `STARTING`、`ROLLING` 或 `TERMINAL` M；`ACCEPT` 各 `FROM` 格式（`ENVIRONMENT`、`ESCAPE KEY`、`STANDARD OBJECT`）后的 `ON EXCEPTION M` | M 没有得到值时，对 M 报告 `DAT003` | 不报告（`any`） |
| `START ... INDICATORS ARE B`（ILE） | B 得不到值时为 `DAT003` | 没有提示（`any`） |
| `INVOKE ... ON EXCEPTION N`（Fujitsu、IBM）和线程的 `START ... ON EXCEPTION N`（Micro Focus） | 之前没有短语时：N 得不到值时为 `DAT003`；之前有 `RETURNING` 或 `GIVING`（`INVOKE`），或 `RETURNING`、`IDENTIFIED`、`STATUS`（`START`）时：之后不读 N 为 `DAT001` | 没有提示（`any`） |
| 带 `OCCURS DEPENDING ON` 的表，其计数在同一记录中一个项的写入与另一个项的读取之间发生变化，如[下面的示例](#减少的提示记录中计数移动的项) | 对写入的项报 `DAT001`，对读取的项报 `DAT003`，尽管运行时一个项的字节会出现在另一个项中 | 不报：在写入到读取的路径上变化的计数可以把一个项的字节放到另一个项所在的位置（SC27-8713-03 第 206 页；HRLHLHPDF40F） |

- Micro Focus：程序、方法、节或用户函数得到某一项时，它旁边的项：提示仍在，后面有[附加说明](#提示中的附加说明传给程序的存储)。
- 这种 `CALL` 的 `RETURNING` 之后的项，要到程序结束时才得到值（HRLHLHPDF804）。
- 存储过程的实参（如 `CALL P(:A)` 中的 `:A`）可以被读也可以被写，没有提示。
- INVOKE 指定的是哪个方法不影响结果，所以方法只读取 A 时（如 "size"）也没有 `DAT003`。
- 依据：Pro\*COBOL Programmer's Guide 10.2 的 6-3 至 6-9、6-16 和 9-22；HRLHLHDPF602；HRLHLHPDF801；HRLHLHEXAM04；HRLHLHCLANU045F001；Enterprise Developer 11.0 的 GUID-DC9A6B61 和 GUID-C5989ABA；RM/COBOL Language Reference 12 的 p. 283；Server Express 4.0 SP2 的 clintr0k；Db2 12 for z/OS SQL Reference SC27-8859-02 的 p. 1985；Enterprise Developer 11.0 的 ELF1742952514882。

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

## 减少的提示：从屏幕输入的 ACCEPT

```cobol
       identification division.
       program-id. enters.
       data division.
       working-storage section.
       01 city    pic x(10).
       01 street  pic x(10).
       procedure division.
       main-paragraph.
           move "Tokyo" to city
           accept city at 0101
           move "Ginza" to street
           call "form" using street
           stop run.
       end program enters.
       identification division.
       program-id. form.
       data division.
       linkage section.
       01 field   pic x(10).
       procedure division using field.
       main-paragraph.
           accept field at 0201
           goback.
       end program form.
```

| 项 | `cobaltite check --dialect MF` | 旧版 |
| --- | --- | --- |
| `city` | 没有提示 | `CITY is given a value, but it is never used` |
| `street` | 没有提示 | `STREET is given a value, but it is never used` |

- **在输入任何内容之前，字段先显示 "Tokyo"**，`form` 则显示 "Ginza"：默认情况下，字段在 "before any data entry is allowed" 时就已显示（HRLHLHPDF801；Server Express 4.0 SP2 的 uiadcf）。所以，只由从屏幕输入的 `ACCEPT` 显示的值算作已使用；输入之后别处都不使用的项也没有提示。
- **没有值的项在 `ACCEPT` 处不会多出提示。** 有 `UPDATE` 时仍为 `DAT003`。
- **使用 `SECURE` 或 `NO-ECHO` 且没有 `UPDATE` 时与以前相同**：只显示空格（HRLHLHPDF50Q），所以写成 `accept city at 0101 with secure` 时，`city` 仍为 `DAT001`。
- **使用指令 `MS` 且没有 `UPDATE` 时与以前相同**：字段从空格开始（HRLHLHDMSO01U909）。[不是从屏幕输入](#新的提示cursor-is-的项)的 `ACCEPT`（如 `accept city`）也与以前相同。
- 如果您的 ADISCTRL 关闭了 `ACCEPT` 之前的显示，该值不会显示，但同样没有提示：Cobaltite 不读取这个文件。

## 不同的提示：INVOKE ... AS 的项

```cobol
       identification division.
       program-id. sends.
       data division.
       working-storage section.
       01 c        object reference.
       01 new-text pic x(8) value "NEWP".
       01 shown    pic x(8).
       01 early    pic x(8).
       01 prog     pic x(8).
       procedure division.
           invoke shown as c "setValue" using new-text
           display shown
           display early
           invoke early as c "setValue" using new-text
           move "OLDP" to prog
           invoke prog as c "setValue" using new-text
           call prog using shown
           stop run.
       end program sends.
       identification division.
       program-id. oldp.
       procedure division.
           goback.
       end program oldp.
```

| 项 | `cobaltite check --dialect MF` | 旧版 |
| --- | --- | --- |
| `shown` | 没有提示 | `SHOWN is used, but never given a value` |
| `early` | `EARLY is used before it is given a value` | `EARLY is used, but never given a value` |
| `prog` | `the programs which prog names are not all known: PROG is set by INVOKE; it can name OLDP` | `OLDP has only 0 parameters, but gets 1 argument` |

"setValue" 给该项赋值。因此 `shown` 有值，`early` 显示得太早，`call prog` 可能调用 `oldp` 以外的程序。请在 `display` 之前给 `early` 赋值；如果 `prog` 可能指定的每个程序都接受该实参，`prog` 不必改动。

## 提示中的附加说明：传给程序的存储

**对于 Micro Focus，`DAT001`、`DAT002` 和 `DAT003` 的末尾可能有 `, unless it is reached through A, which T gets`。** 程序可以使用它得到的数据项旁边的字节，如 `p(1:n)`（HRLHLHEXAM04）。`check` 不追踪具体是哪些字节，所以说明该提示可能不成立。

```cobol
       identification division.
       program-id. gives.
       data division.
       working-storage section.
       01 rec.
          05 first-byte  pic x.
          05 rest        pic x(7).
       01 n  pic 9(4) comp-5 value 8.
       procedure division.
       main-paragraph.
           move "a" to first-byte
           move "bcdefgh" to rest
           call "shows" using first-byte n
           stop run.
       end program gives.
       identification division.
       program-id. shows.
       data division.
       linkage section.
       01 p  pic x.
       01 n  pic 9(4) comp-5.
       procedure division using p n.
       main-paragraph.
           display p(1:n)
           goback.
       end program shows.
```

| 项 | `cobaltite check --dialect MF` | 旧版 |
| --- | --- | --- |
| `rest` | `REST is given a value, but it is never used, unless it is reached through FIRST-BYTE, which SHOWS gets` | `REST is given a value, but it is never used` |

`shows` 也显示 `rest`，所以该值被使用了，可以忽略这条提示。若不想有提示，请传递整个记录：`call "shows" using rec n`。

- **只有文件中有内容可能越出数据项时，才有附加说明：** 对连接节数据项的部分引用（如 `p(1:n)`）、对不在这些文件中、包含在别的程序中而该 `CALL` 不能指名、或名字未知的程序的 `CALL`、`INVOKE`，或用户函数。如果 `shows` 中写的是 `display p n`，提示就没有附加说明。所以请把应用的所有文件一起交给 `check`。
- **谁得到该项：** `T`，即程序、节或函数；`T or U`；`the called program`（被调用的程序）；`the method "go"`（方法）；`the invoked method`（被调用的方法）。对于 `ADDRESS OF A`，附加说明是 `, unless it is reached through the address of A`；只作比较的地址（如 `IF ADDRESS OF A = P`）没有附加说明。在 `INVOKE A AS C "go"` 中，方法得到 A。
- **多于两条途径时，** 写出前两条，再加 `, or in another way`。
- **按值或按内容传递的实参** 是副本，不带来附加说明。
- **`DAT010`**（没有语句提到的数据项）也没有附加说明：无论程序到达哪里，它都成立。
- 代码、位置和严重级别不变，所以源程序中的抑制注释仍然有效。比较整段文本的脚本需要考虑这段附加说明。

## 减少的提示：记录中计数移动的项

**当变化的计数能让写入记录中某一项的内容通过另一项显示出来时，`check` 和 `lint` 不再提示。**

```cobol
       identification division.
       program-id. moves.
       data division.
       working-storage section.
       01 n    pic 9 value 3.
       01 g.
          05 t    pic x occurs 2 to 5 depending on n.
          05 tail pic xx.
       procedure division.
       main-paragraph.
           move 4 to n
           move "3" to t(3)
           move 2 to n
           display tail
           stop run.
```

| 项 | `cobaltite check --dialect IBM` | 旧版本 |
| --- | --- | --- |
| `t` | 无 | `T is given a value, but it is never used` |
| `tail` | 无 | `TAIL is used, but never given a value` |

`n` 为 4 时，`move "3" to t(3)` 写入 `g` 的第 3 字节。执行 `move 2 to n` 之后表变短，`tail` 从那里开始：它显示第 3、4 字节。在写入到读取的路径上变化的计数可以把一个项的字节放到另一个项所在的位置（SC27-8713-03 第 206 页；ODOSLIDE 见 HRLHLHPDF40F）。
