# 类的 `PROCEDURE DIVISION`（Micro Focus）

类自己的 `PROCEDURE DIVISION` 中有语句时，它现在可以执行，或者结果与旧版 Cobaltite 不同：这里说明原因。

相关：[类的初始化及其证据](../dialects/compatibility/oo-micro-focus.md#类的初始化) · [`WITH DATA`](with-data.md) · [全部文档](../README.md)

**这些语句初始化类，并像类方法一样使用类对象的数据**（"OO Programming with Object COBOL" 11.4.2）：`CLASS-OBJECT` 或类体的 `OBJECT-STORAGE SECTION` 中自己的数据，以及用 `WITH DATA` 继承的数据。其中的 `SELF` 是类对象。

这适用于有 `CLASS-OBJECT` 段的类，以及类体中有类数据或类方法的类。

| 程序中 | 旧版 | 现在 |
| --- | --- | --- |
| 语句使用类对象的数据，自己的或继承的 | `run`、`compile` 和 `java` 拒绝：`CLASS-LIMIT is not defined`；`check` 也这样报告 | 可以执行 |
| 语句中有 `SELF`，如 `INVOKE SELF "reset"` | 拒绝：`SELF is only in an instance method, the object it was invoked on` | 即类对象 |
| 类（如其 `WORKING-STORAGE`）和类对象中有同名的项 | 语句使用类的项 | 相同：这些语句属于类本身，名字首先指语句所在源元素的项（"Scope of Names"，HRLHLHCLANU007）。类方法使用类对象的项 |
| 类有 `REPORT`、`SCREEN` 或 `COMMUNICATION SECTION`，语句使用 `SELF` 或类对象的数据 | 拒绝：`MADE is not defined` | 拒绝，尚不支持：`not supported: MADE of the class object in the PROCEDURE DIVISION of a class with a REPORT SECTION, not yet` |
| 方法使用没有 `CLASS-OBJECT` 段的类（`OOCTRL(-N)`）的 `LOCAL-STORAGE` 中的项 | 可以使用 | 拒绝，报告未定义：只有这些语句能使用它，"not from any methods"（17.4 "Class-body" 格式 2，HRLHLHOOXT04） |
| 有 `CLASS-OBJECT` 的类（`OOCTRL(+N)`）中同样的情况 | 可以执行 | 相同：所有方法都能使用它，它保留自己的值（格式 1） |
| 既不使用 `SELF`，也不使用类对象的数据 | 可以执行 | 相同，包括类的文件、`SORT` 和 `LINAGE-COUNTER` |

**怎么办：** 两处有同名的项，而语句指的是类对象的项时，给其中一项改名。类有 `REPORT`、`SCREEN` 或 `COMMUNICATION SECTION` 时，在类方法中设置类对象的数据。方法使用没有 `CLASS-OBJECT` 的类的 `LOCAL-STORAGE` 时，把该项移到类的 `WORKING-STORAGE` 中。

**在 `analyze` 的图和 `run` 的覆盖率中**，使用 `SELF` 或类对象数据的语句，以及没有 `CLASS-OBJECT` 段而有 `LOCAL-STORAGE SECTION` 的类的语句，在 `ACCOUNT/CLASS-OBJECT/INITIALIZATION` 中；旧版中在 `ACCOUNT` 中，其他类的语句现在仍在那里。

## 示例

程序显示 `5`。旧版拒绝这个类：`CLASS-LIMIT is not defined`。

```cobol
PROGRAM-ID. Shop.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9.
PROCEDURE DIVISION.
    INVOKE Account "limit" RETURNING N
    DISPLAY N
    STOP RUN.
END PROGRAM Shop.
```

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
WORKING-STORAGE SECTION.
01 Start-Value PIC 9 VALUE 5.
PROCEDURE DIVISION.
    MOVE Start-Value TO Class-Limit
    EXIT PROGRAM.
CLASS-OBJECT.
OBJECT-STORAGE SECTION.
01 Class-Limit PIC 9 VALUE 0.
METHOD-ID. "limit".
LINKAGE SECTION.
01 L PIC 9.
PROCEDURE DIVISION RETURNING L.
    MOVE Class-Limit TO L
    EXIT METHOD.
END METHOD "limit".
END CLASS-OBJECT.
OBJECT.
END OBJECT.
END CLASS Account.
```
