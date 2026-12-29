# `WITH DATA` 与带数字的类名（Micro Focus）

带 `WITH DATA` 的类得到的结果与旧版 Cobaltite 不同，或旧版拒绝而现在可以执行时，应了解的内容。

相关：[METHOD-ID 的短语被拒绝时](methods.md) · [`check` 的 JSON](json.md) · [全部文档](../README.md)

**类得到的是 `INHERITS FROM` 或 `EXTEND` 之后完整名字所指的那个类的数据（HRLHLHOOXT02、HRLHLHOOXT03）。** 旧版只读名字中第一个数字之前的部分：把 `ACC2` 读成 `ACC`。

| 类的名字 | 旧版 | 现在 |
| --- | --- | --- |
| `CLASS-CONTROL` 中另一个类的开头相同而且在前，如 `ACC1` 在 `ACC2` 之前 | `run` 和 `compile` 可能取用 `ACC1` 的数据，而且没有任何消息 | `ACC2` 的数据 |
| 类自身的名字开头相同，如 `DFL504 INHERITS FROM DFL512 WITH DATA` | 拒绝：`WITH DATA of DFL with DFL, whose source does not come before it`；`check` 警告该类在同一个源文件中 | 可以执行；`check` 不报告任何内容 |
| 名字中没有数字 | 正确 | 不变 |

**应做什么：** 源程序不用改。如果带 `WITH DATA` 的类或其父类的名字中有数字，请把相关程序的结果与旧版的结果对比：旧版的结果可能是错的。

**`java` 与 `run` 一样取得数据：** 取自排在带 `WITH DATA` 的类之前的源文件中的类。旧版无论类名如何，都对其中的项 `N` 给出 `N is not defined`。源文件的顺序请与给 `run` 的相同；如果类排得太晚，两者都给出 `whose source does not come before it`。Java 尚不支持：类以此得到的组项、表或重定义。翻译在写出任何内容之前停止，给出 `not supported in Java: G, a group, table or redefinition which a class inherits WITH DATA`：这样的类请用 `run` 或 `compile`。

**CICS 程序的 `check`：** `EIBCALEN2` 这样的名字不再当作 `EIBCALEN`。因此，使用 `DFHCOMMAREA` 而只查看这种名字的程序（`SUB`），在不带 `COMMAREA` 的 `EXEC CICS LINK` 处现在会得到 `SUB uses DFHCOMMAREA, but gets no COMMAREA`。

## 示例

对 `SAV3` 的对象执行 `INVOKE A "show"`，显示 `2`。旧版显示 `1`，即 `ACC1` 的值。

```cobol
CLASS-ID. ACC1 DATA IS PROTECTED INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    ACC1 IS CLASS "one"
    Base IS CLASS "base".
OBJECT.
OBJECT-STORAGE SECTION.
01 N PIC 9 VALUE 1.
END OBJECT.
END CLASS ACC1.
```

```cobol
CLASS-ID. ACC2 DATA IS PROTECTED INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    ACC2 IS CLASS "two"
    Base IS CLASS "base".
OBJECT.
OBJECT-STORAGE SECTION.
01 N PIC 9 VALUE 2.
END OBJECT.
END CLASS ACC2.
```

```cobol
CLASS-ID. SAV3 INHERITS FROM ACC2 WITH DATA.
OBJECT SECTION.
CLASS-CONTROL.
    SAV3 IS CLASS "sav"
    ACC1 IS CLASS "one"
    ACC2 IS CLASS "two".
OBJECT.
METHOD-ID. "show".
PROCEDURE DIVISION.
    DISPLAY N
    EXIT METHOD.
END METHOD "show".
END OBJECT.
END CLASS SAV3.
```
