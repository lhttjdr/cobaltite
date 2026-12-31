# 项目清单中对嵌套程序的调用

一个程序包含在另一个程序中时，`cobaltite export` 和 `cobaltite find` 对 `CALL` 给出哪个程序，以及读取这些 CSV 的工具需要修改什么。

相关：[各表的列](../dialects/compatibility/README.md#导出项目以及在其中查找) · [CALL 找到哪个程序](program-names.md) · [会被覆盖的文件](written-files.md) · [全部文档](../README.md)

**清单对每个 `CALL` 给出 `cobaltite run` 找到的那个程序：嵌套程序只能从它自己的文件中、按其名称的作用域到达**（HRLHLHCLANU008、HRLHLHPDF804）。如果项目中有源文件的程序包含在另一个程序中，或者您有工具读取 `calls.csv`、`call-graph.csv` 或 `find` 的输出，您就会受到影响。

## 对您有什么变化

| 您有 | 较早的版本 | 现在 | 要做什么 |
| --- | --- | --- | --- |
| 读取 `calls.csv`、`call-graph.csv` 或 `find callers`、`find callees`、`find unresolved` 输出的工具 | 9 列，`call-graph.csv` 为 4 列 | 后面多两列：`within` 和 `caller within` | 按列名取列，或按位置取旧列时，无需修改；要求固定列数时，加上两列 |
| 读取 `find path` 输出的工具 | 4 列 | 后面多一列：`within` | 同上，加上一列 |
| `CALL` 同一程序中嵌套的程序 | `found` 为空，该调用列在 `external.csv` 中 | `found` 中有文件，该调用不在 `external.csv` 中 | 无需修改 |
| 同上，而且另一个文件中有同名的独立程序 | `found` 中是独立程序的文件 | `found` 中是含有该 `CALL` 的文件 | 无需修改 |
| `CALL` 的名称只有别处的嵌套程序才有 | `find path` 会穿过那个程序 | 该调用不到达任何程序，因此没有调用链穿过它；`find path` 可能以退出状态 1 结束 | 如果调用的本意就是它，请把该程序放进自己的文件 |
| 从外部 `CALL` 嵌套程序中的 `ENTRY` | `found` 中有该 `ENTRY` 的文件 | `found` 为空，该调用列在 `external.csv` 中：`ENTRY` 只能在能到达其程序的地方到达。`cobaltite run` 拒绝这样的源文件（HRLHLHPDF902） | 把 `ENTRY` 移到不在其他程序中的程序里 |
| 别的程序中有几个同名程序 | `call-graph.csv` 中只有一行 | 各占一行 | 要得到旧的数字，请把 `caller` 和 `callee` 相同的各行的 `calls` 相加 |
| `PROGRAM-ID` 的字面量末尾有空格的程序，例如 `"Inner "` | 对 `CALL "INNER"`，`found` 为空；`check` 不检查参数，`analyze` 的图中没有边 | `found` 中有文件，与 `cobaltite run` 找到的程序一致；`check` 会比较参数，图中有边 | 如果 `check` 报告参数有问题，请更正参数 |
| 较早版本用 `export -o` 写出的目录 | – | 各表被覆盖 | 无需修改 |
| 本版本写出的目录 | – | 较早的版本会拒绝它：`this file is not from cobaltite, or was changed since` | 给较早的版本另一个目录 |
| 在桌面应用程序或语言服务器中打开的项目 | 转到定义可能到达该 `CALL` 无法到达的嵌套程序；有同名的嵌套程序时，在桌面应用程序中运行可能缺少独立程序的文件 | 两者都遵循名称的作用域 | 无需修改 |

## 示例

`MAIN.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL 'OUTER'.
           CALL 'INNER'.
           STOP RUN.
```

`OUTER.cbl`：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       PROCEDURE DIVISION.
           CALL 'INNER'.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           DISPLAY 'INNER'.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM OUTER.
```

```
cobaltite find callers INNER --project .
```

```
file,line,caller,callee,kind,name,found,unknown,known,within,caller within
MAIN.cbl,5,MAIN,INNER,static,'INNER',,,yes,,
OUTER.cbl,4,OUTER,INNER,static,'INNER',OUTER.cbl,,yes,OUTER,
```

- **`within`** 给出被调用程序外面的程序：`OUTER`，深两层时为 `OUTER/MID`。不在其他程序中的程序，以及没有到达任何程序时，它为空。
- **`caller within`** 以同样的方式给出调用者外面的程序。对方法来说，它是类。
- **`MAIN` 的调用不到达任何程序。** `found` 为空，该调用列在 `external.csv` 中，与不在项目中的程序相同。`known` 为 `yes`，因为名称是已知的。`cobaltite run` 在此停止：`there is no program "INNER"`。

## 指定几个程序中的一个

**`OUTER/INNER` 是直接位于 `OUTER` 中的 `INNER`；单独的 `INNER` 是每个叫这个名称的程序。** 这适用于 `find callers`、`find callees`、`find path` 和 `find copybooks`。

- **必须写出它外面的所有程序。** `OUTER` 中的 `MID` 中的 `INNER` 是 `OUTER/MID/INNER`。对 `OUTER/INNER` 或 `MID/INNER` 只输出第一行，退出状态为 0。
- **以 `AS` 后面的名称为准**，与 `CALL` 相同：对 `PROGRAM-ID. OUTER AS "XX"`，它是 `XX/INNER`，而对 `OUTER/INNER` 只输出第一行。对方法来说只有类，即 `CLS/M`，因此类对象的方法与实例的同名方法无法区分。`analyze` 的图中的 id 与此不同。
- `A/B` 也是名称本身就是这样的程序，例如 `PROGRAM-ID. "A/B"`。

```
cobaltite find path MAIN OUTER/INNER --project .
```

```
step,program,file,line,within
1,MAIN,MAIN.cbl,4,
2,OUTER,OUTER.cbl,4,
3,INNER,,,OUTER
```

如果 `MAIN` 中没有对 `OUTER` 的 `CALL`，就没有调用链，退出状态为 1：

```
No calls which are known lead from MAIN to INNER.
```

## 清单不能说明的内容

- **GnuCOBOL 只按书写时的大小写找到嵌套程序。** 对同一程序中的 `INNER` 写 `CALL 'inner'` 时，`found` 中有文件，而 `run` 找不到程序。尚未做到：名称是按大写比较的。
- **使用 Micro Focus 的 `CASE` 时**（包括它是 [UNIX 上的默认值](program-names.md#the-default-on-unix)时），不在其他程序中的程序的大小写同样不予考虑：对 `CALL "sub"`，`found` 中是 `"SUB"` 的文件。尚未做到，原因相同。`cobaltite check` 和 `analyze` 会考虑大小写。
- **两个文件都有包含 `INNER` 的 `OUTER` 时**，两者都是 `OUTER/INNER`。`call-graph.csv` 没有文件列，因此它们合为一行，含有两者的调用。`find callers OUTER/INNER` 和 `find callees OUTER/INNER` 给出两者的调用，可由 `file` 和 `found` 区分。
- **`ENTRY`** 可以是 `find path` 调用链的终点，但没有调用链会穿过它：它的调用属于它所在的程序。
- **Micro Focus 的类、函数和调用原型**被当作程序：对该名称的 `CALL`，`found` 中有它们的文件，该调用也不在 `external.csv` 中，而 `run` 找不到程序，对函数的 `CALL` 则会拒绝（`UCA079`）。尚未做到：索引不把它们与程序区分开。
- `find table` 以及拷贝簿各清单中的 `programs` 列只有程序的名称，没有它外面的程序。
