# 找不到副本时（Micro Focus）

本文是英文版 [`docs/using/copybooks.md`](../../using/copybooks.md) 的翻译，以英文版为准。

要让 Cobaltite 找到现有 Micro Focus 项目的副本（copybook），需要设置什么：名字的大小写、文件夹和扩展名。

相关：[各方言在哪里查找副本，附依据](../dialects/compatibility/sources.md#副本在哪里查找) · [Micro Focus 的指令](input/README.md#micro-focus-的指令) · [规则文件与 `platform`](../execution/semantic-rules.md) · [文档目录](../README.md#文档目录)

**最常见的情况：程序写的是 `COPY custrec.`，而文件名是小写的 `custrec.cpy`。请为整个项目设置 `FOLDCOPYNAME"LOWER"`**（[设置方法](#设置-foldcopyname)）。不设置时，Micro Focus 查找的是 `CUSTREC`。

## 从消息到设置

| 消息中有 | 原因 | 怎么做 |
| --- | --- | --- |
| `Missing copybook custrec; looked for as CUSTREC, as names without quotation marks are converted to upper case with NOFOLDCOPYNAME, the default … For files in lower case set FOLDCOPYNAME"LOWER"; …` | 文件名是小写或大小写混合，而在 UNIX 上 `CUSTREC` 是另一个名字 | [设置 `FOLDCOPYNAME"LOWER"`](#设置-foldcopyname)，或者[给名字加引号](#选哪种办法) |
| `COPY custrec: the platform is not known …, and Micro Focus takes … on Windows … and none on UNIX …` | 没有告诉 Cobaltite 程序用于哪个系统，而这里结果因系统而异 | [设置平台](#设置平台)。平台是 UNIX，并且文件名是小写时，再设置 `FOLDCOPYNAME"LOWER"` |
| `Missing copybook "CustRec"`（带引号），或者只有 `Missing copybook CUSTREC` | 在查找的文件夹里，没有这个名字加上所试扩展名的文件 | 先与文件名核对大小写。文件名是小写时，即使程序里写的是大写的 `COPY CUSTREC.`，也要[设置 `FOLDCOPYNAME"LOWER"`](#设置-foldcopyname)。再检查[文件夹](#文件夹)和[扩展名](#扩展名) |
| `Missing copybook …; tried with the extensions of COPYEXT"cbl,CPY,", which DIALECT can set too` | `DIALECT"MF"` 设置了这个 `COPYEXT`，其中没有小写的 `cpy` | [在 `DIALECT` 后面写上 `COPYEXT`](#设置-foldcopyname) |
| `only … is there, which is not taken: a name with a folder is looked for only in that folder …` | `COPY "sub/custrec.cpy"` 不在副本路径和 COBCPY 中查找 | [带文件夹的名字](#带文件夹的名字) |
| `not supported: the option FOLDCOPYNAME, as it needs a value, …` | `FOLDCOPYNAME` 没有写 `"LOWER"` 或 `"UPPER"`，或者写了别的值 | [写上值](#设置-foldcopyname) |
| `… and … are both candidates …` 或 `it is … by one reading and … by the other …` | 有两个文件都符合，而手册没有说明 Micro Focus 取哪一个 | 在程序里写上扩展名，缩短 `COPYEXT`，或者去掉其中一个文件 |
| `run` 报告 `something is missing here: COPY …`，但没有关于副本的消息 | 根本没有读取副本，而[缺了副本程序就不执行](#没有完成的-copy-会让程序停下) | 加上 `--preprocess`；在项目中去掉 `expand = false` |
| `run` 报告 `something is missing here: COPY …`，前面还有关于副本的消息 | 查找过副本，但没有采用 | 按关于副本的那条消息改正 |
| `check` 报告 `… was not read, so what … in is not known here` | 根本没有读取副本，因此有些结果不确定。一条消息代表文件里所有这样的语句，不论它们在哪里，也包括未能理解的文本里的语句，和源文件无法继续解析的位置之后的语句 | 加上 `--preprocess`；在项目中去掉 `expand = false` |

要列出项目中所有找不到的副本，请运行 `cobaltite export --project . -o out`，然后打开 `out/missing-copybooks.csv`。

## 没有完成的 COPY 会让程序停下

**`COPY` 的内容不在程序里时，无论这条 `COPY` 写在哪里，程序都不执行**：在所有方言中，`run`、`compile`、`java` 和 `test` 都会在执行任何内容之前拒绝它。因为那已经是另一个程序：在下面的例子里，数据项会没有 `VALUE`。没有完成的 `REPLACE` 也一样。

**例子。** `STATE.cbl` 把数据项的 `VALUE` 放在副本里：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORDER-STATE PIC X(4) COPY "VAL.CPY".
       PROCEDURE DIVISION.
           DISPLAY ORDER-STATE.
           GOBACK.
```

同一文件夹中的 `VAL.CPY`：

```cobol
           VALUE "GOOD".
```

不加 `--preprocess` 就不读取副本，程序被拒绝：

```
cobaltite run --dialect MF STATE.cbl
```

```
STATE.cbl:5:32: something is missing here: COPY "VAL.CPY". (its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)
```

加上之后，程序显示 `GOOD`：

```
cobaltite run --dialect MF --preprocess STATE.cbl
```

**谁会受影响。** 下面这些程序以前在缺少内容的情况下执行，现在会停下：

| 程序 | 以前的结果 | 怎么办 |
| --- | --- | --- |
| `COPY` 写在数据描述项的子句后面（如上例），执行时没有 `--preprocess`，或者设了 `expand = false` | 数据项缺少副本中的内容，例如 `VALUE` 或 `OCCURS` | 加上 `--preprocess`；在项目中去掉 `expand = false` |
| 同样的程序，加了 `--preprocess`，但副本找不到、复制了自己或被拒绝 | 同上，另有一条关于副本的消息 | 按那条消息改正 |
| `REPLACE` 写在 PROCEDURE DIVISION 的句子之外，或者写在没有 `WITH DEBUGGING MODE` 的程序的 `USE FOR DEBUGGING` 节里，执行时没有 `--preprocess` | 按 `REPLACE` 之前的文本执行 | 加上 `--preprocess`；如果 `REPLACE` 什么也不改变，就把它去掉。单独的 `REPLACE OFF` 不会让程序停下 |
| `COPY` 写在这样的 `USE FOR DEBUGGING` 节里，执行时没有 `--preprocess`，或者找不到副本 | 执行了程序，但不执行该节 | 加上 `--preprocess`，或者按关于副本的消息改正；也可以去掉该节 |
| `COPY` 写在 `EXEC SQL` 块里，执行时没有 `--preprocess`，或者找不到副本 | 执行了程序，其 SQL 含有文本 `COPY NOPE.` | 使用 OpenESQL 时加上 `--preprocess`，并给出副本的目录；Pro\*COBOL 和 Db2 不接受块中的 `COPY`：[在块中直接写出文本](input/procobol-options.md#procobol-exec-sql-in-replacing) |
| 设了 `PANVALET"2"`，注释行里有 `++INCLUDE`，执行时没有 `--preprocess` | 执行了缺少该文件的程序 | 加上 `--preprocess`；如果它只是注释，就设置 `NOPANVALET-INCLUDES-IN-COMMENTS` |

**`check` 和 `lint` 会继续，并且对每个文件只报告一次有内容没有读取。** 副本可能改变的结果这时是“不确定”（uncertain），而不是问题（problem）。如果没有剩下确定的问题，退出状态是 0；`check --json --for` 以 1 结束，因为程序不能执行。

| 含有这种 `COPY` 或 `REPLACE` 的程序中的结果 | 如何报告 |
| --- | --- |
| 描述项中带有该 `COPY` 的数据项的长度 | 不报告 |
| 没有定义的名字 | 不确定：它可能在副本里 |
| 描述项的顺序错误，例如 05 层前面没有 01 层，位于 `COPY` 之前 | 问题，退出状态为 1 |
| 同样的错误，位于 `COPY` 之后 | 不确定 |
| 描述项中不认识的文本（[source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)），位于 `COPY` 之前 | 问题，退出状态为 1 |
| 同样的文本，位于带 `COPY` 的描述项中或其后 | 不确定，用语相同 |
| 同样的文本，位于没有执行的 `REPLACE` 之后，无论它单独写在描述项之前还是写在描述项中 | 不确定，用语相同 |
| 组项带有 `PICTURE`，或者数据项没有长度，位于 DATA DIVISION 的 `COPY` 之前或之后 | 不确定 |
| 从未使用的数据项（`DAT010`），以及其他需要整个程序才能判断的结果 | 不报告 |
| 紧跟在 `COPY` 之后、没有 `IDENTIFICATION DIVISION` 的程序的 `PROGRAM-ID` | 不报告：它是程序的名字，`analyze` 和 `export` 也按此名称。写在另一个部（如它前面的 `ENVIRONMENT DIVISION`）之后，或属于原型（`IS EXTERNAL`、`IS PROTOTYPE`）时不是这样：保持原来的结果 |
| `COPY` 紧接在没有 `PROGRAM-ID` 的程序的 `IDENTIFICATION DIVISION` 之前 | 不自成一个单元：是一个以文件名为名的程序，不报告，状态 0 |

### 没有读取的语句在哪里报告

**`check` 和 `lint` 报告每一条没有读取的 `COPY`、`REPLACE` 和 `EXEC SQL INCLUDE`，不论它写在哪里，每个文件一条消息**：给出第一条语句及其行号，以及其余语句的数量。`SQLCA` 和 `SQLDA` 的 `INCLUDE` 不计入，因为它们的数据项是已知的；`-INC` 和 `++INCLUDE` 也不计入，它们各有自己的消息 `not supported: -INC …, as its file was not included`。这条消息不改变退出状态。

下面两个例子把语句写在容易漏看的地方：

- `PRICE.cbl` 没有副本就无法解析：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRICE-STATE PIC X.
           88 IS-SET VALUE "A" COPY MORE.
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

- `STOCK.cbl` 的 `REPLACE` 在 `FD` 之前：

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK-FILE ASSIGN TO "stock.dat".
       DATA DIVISION.
       FILE SECTION.
       REPLACE ==:LEN:== BY ==4==.
       FD STOCK-FILE.
       01 STOCK-RECORD PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

```
cobaltite check --dialect MF PRICE.cbl
cobaltite check --dialect MF STOCK.cbl
```

```
PRICE.cbl: preprocessing: COPY MORE. in line 6 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false
STOCK.cbl: preprocessing: REPLACE ==:LEN:== BY ==4==. in line 9 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false
```

**谁受影响。** 不带 `--preprocess` 或设了 `expand = false` 的 `check` 和 `lint`，以前对这些地方的语句什么也不报告：

| 语句 | 现在的报告 | 怎么办 |
| --- | --- | --- |
| 在无法解析的源文件里（`PRICE.cbl`） | 错误之外还有这条消息；退出状态为 1，与以前相同 | 先加上 `--preprocess`：缺少的文本可能就是出错的原因，这个例子就是如此 |
| `FD` 之前或未能理解的文本里的 `REPLACE`（`STOCK.cbl`） | 这条消息；退出状态为 0，与以前相同 | 加上 `--preprocess`：不加时 `run` 拒绝该程序 |

### 注释项里的 COPY

**在注释项里（如 `AUTHOR.` 之后），对 Micro Focus、IBM、ILE COBOL、GnuCOBOL、Fujitsu、RM/COBOL、NonStop 和 ISO 1985，`COPY` 这个词只是文本**：不复制任何内容，任何命令也不报告副本。不带 `--dialect` 时也一样。对带 `OSVS` 或 `DOSVS` 的 Micro Focus（HRLHLHCOMP02、HRLHLHDDVS01）、ACUCOBOL-GT、Hitachi 和 2002 年起的 ISO，它是 `COPY` 语句。各页面见[设计](../../../design/copy-replace.md#decisions)。

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WRITER.
       AUTHOR. COPY WHO.
       PROCEDURE DIVISION.
           DISPLAY "RAN".
           GOBACK.
```

不论有没有副本 `WHO`，下面的命令都显示 `RAN`：

```
cobaltite run --dialect IBM --preprocess WRITER.cbl
```

**谁受影响。** 上述方言中除 Micro Focus 以外、带 `--preprocess` 或在项目里的程序：

| 副本 | 以前的结果 | 现在 | 怎么办 |
| --- | --- | --- | --- |
| 存在 | 复制了它的文本，包括注释之后的内容，如其他段落或部 | 不复制。只由该副本描述的名字没有定义 | 把 `COPY` 写在注释项之后，另起一行，从 A 区开始 |
| 找不到 | 消息 `Missing copybook WHO` | 没有消息 | 无需处理 |

对带 `DOSVS` 的 Micro Focus 则相反：这个词以前是文本，现在会复制副本，或报告副本找不到。如果它只是文字，就改写该注释项，不要写 `COPY` 加名字。

## 按什么大小写查找

**Micro Focus 把不带引号的名字转换成大写，带引号的名字则按原样使用。** `COPY … OF lib` 的库名也一样。

| 程序中的写法 | 默认查找 | 设置 `FOLDCOPYNAME"LOWER"` 时 | 设置 `FOLDCOPYNAME"UPPER"` 时 |
| --- | --- | --- | --- |
| `COPY custrec.` 或 `COPY CUSTREC.` | `CUSTREC` | `custrec` | `CUSTREC` |
| `COPY "CustRec".` | `CustRec` | `custrec` | `CUSTREC` |
| `COPY custrec OF lib.` | 文件夹 `LIB` 中的 `CUSTREC` | `lib` 中的 `custrec` | `LIB` 中的 `CUSTREC` |

`CUSTREC` 能否找到文件 `custrec.cpy`，取决于程序的平台，而不是运行 Cobaltite 的计算机：

| 平台 | 文件是 `custrec.cpy` 时的 `COPY custrec.` |
| --- | --- |
| `unix` | 找不到 |
| 未设置 | 错误，**在 Windows 上运行时也是**：Windows 上找得到，UNIX 上找不到 |
| `windows` | 找得到；不区分大小写，什么都不用设置 |

名字大写、扩展名小写的文件 `CUSTREC.cpy` 在每种平台上都能找到。`CUSTREC.CPY` 在 UNIX 上和未设置平台时需要 `COPYEXT"CPY,CBL"`（见[扩展名](#扩展名)）。

## 选哪种办法

| 您的文件 | 设置 |
| --- | --- |
| 全部小写 | 为项目设置 `FOLDCOPYNAME"LOWER"` |
| 全部大写 | 对不带引号的名字：扩展名是小写（`CUSTREC.cpy`）时什么都不用设置；文件是 `CUSTREC.CPY` 时，在 UNIX 上和未设置平台时设置 `COPYEXT"CPY,CBL"`（见[扩展名](#扩展名)）。如果程序中有带引号的小写名字，设置 `FOLDCOPYNAME"UPPER"` |
| 大小写混合（`CustRec.cpy`），或者有的大写、有的小写 | 不设置 `FOLDCOPYNAME`；给这些名字加引号，写得与文件名完全一致：`COPY "CustRec".` |
| 程序用于 Windows | [`platform = "windows"`](#设置平台) |

- `FOLDCOPYNAME` 也转换带引号的名字，连同其中的文件夹和扩展名。设置 `"LOWER"` 时，`COPY "CustRec.cpy"` 查找 `custrec.cpy`，找不到 `CustRec.cpy`。
- 请先看看您的构建是否已经设置了它。Cobaltite 会自动读取 `cobol.dir`，但不读 makefile、脚本和 IDE 的项目文件：请把其中的指令抄过来。
- `EXEC SQL INCLUDE` 不受 `FOLDCOPYNAME` 影响。使用 Pro\*COBOL 时，它的文件夹由 [INCLUDE](input/procobol-options.md#procobol-include-option) 指定。

## 设置 FOLDCOPYNAME

它必须带值：`"LOWER"` 或 `"UPPER"`。只写 `FOLDCOPYNAME` 会被拒绝。写在下面任意一处即可。

**项目文件** `cobaltite.toml`，用于整个项目（首选）：

```toml
[source]
dialect = "mf"
rules = ["unix.toml"]
directives = ['FOLDCOPYNAME"LOWER"']

[copybooks]
paths = ["copy"]
```

```
cobaltite check --project . src/PROG.cbl
```

**命令行**，没有项目时使用。用括号的写法意思相同，而且在所有 shell 中都一样（[值中有空格时](input/README.md#quotation-marks-on-the-command-line)）：

```
cobaltite check --dialect MF --rules unix.toml --preprocess -I copy --directives "FOLDCOPYNAME(LOWER)" src/PROG.cbl
```

**指令文件** `cobol.dir`，放在项目的文件夹中；没有项目时放在当前文件夹中：

```
FOLDCOPYNAME"LOWER"
```

**单个程序**，写在第一行之前，`$` 在第 7 列（自由格式在第 1 列）：

```cobol
      $SET FOLDCOPYNAME"LOWER"
```

- 后面的覆盖前面的：`cobol.dir`，然后是 `cobaltite.toml` 或命令行，最后是 `$SET`。
- `DIALECT"…"` 也会设置 `FOLDCOPYNAME` 和 `COPYEXT`：`DIALECT"MF"` 设为不转换，大型机方言（如 `DIALECT"OSVS"`）设为 `"UPPER"`。请把您的设置写在它后面。`DIALECT"MF"` 设置的是 `COPYEXT"cbl,CPY,"`，所以在 UNIX 上，扩展名为小写 `.cpy` 的文件除了 `FOLDCOPYNAME` 还需要 `COPYEXT`（Server Express 4.0 之前的版本不需要，那里的 `DIALECT"MF"` 不设置 `COPYEXT`）：

```toml
directives = ['DIALECT"MF"', 'FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,cbl"']
```

- 只针对项目中的某些文件夹时，使用 `[[override]]`。它的 `directives` 会取代 `[source]` 的，所以这些程序仍然需要的指令要重复写上：

```toml
[[override]]
files = "src/old/**"
directives = ['FOLDCOPYNAME"UPPER"']
```

## 设置平台

平台写在您自己的规则文件中，放在 `cobaltite.toml` 旁边。把下面的内容保存为 `unix.toml`：

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

用 `[source]` 下的 `rules = ["unix.toml"]` 或者 `--rules unix.toml` 指定它。程序用于 Windows 时，写 `platform = "windows"`。

请填写程序编译所针对的系统，而不是为了让消息消失而填写：它还决定其他事情，例如文件的行尾、[运行时错误](status.md#a-run-time-error-ends-with-255)的退出码，以及定义 `__unix` 还是 `__windows`（[全部内容](../execution/semantic-rules.md)）。`platform = "unix"` 还会使程序名从级别 16 起和只写 `MF` 时默认采用 `CASE`（[UNIX 上的默认值](program-names.md#the-default-on-unix)）。

## 文件夹

名字中没有文件夹的副本按下面的顺序查找，取最先找到的文件。

| 版本 | 第一 | 第二 | 第三 |
| --- | --- | --- | --- |
| 4.0 及以后，以及不带版本的 `MF` | 主程序所在的文件夹 | 各副本路径，按所写顺序 | COBCPY 的各文件夹，按所写顺序 |
| 2.1 至 3.0 | 各副本路径 | 主程序所在的文件夹 | COBCPY |
| 2.1 之前 | 主程序所在的文件夹 | 副本路径和 COBCPY；两者中的文件不同时，拒绝这条 `COPY` | |

**Cobaltite 不从环境变量读取 COBCPY，需要由您给出。**

| | 项目（`[copybooks]`） | 命令行 |
| --- | --- | --- |
| 副本路径 | `paths = ["copy", "../shared/copy"]` | `-I copy -I ../shared/copy` |
| COBCPY | `cobcpy = ["copy", "../shared/copy"]` | `--cobcpy "$COBCPY"` |

- 相对路径从项目的文件夹算起，在命令行上从当前文件夹算起。
- 在 UNIX 上，Micro Focus 的 `cobopt` 或 `COBOPT` 中的 `set COBCPY=…` 行取代这里给出的 COBCPY，文件夹不同时给出警告（[详情](directives.md#cobol-dir-and-cobopt-by-version)）。
- 不查找它们的子文件夹。请写出每个存放副本的文件夹。
- `paths` 中不存在的文件夹会被跳过，没有任何消息，所以请检查有没有写错。`-I` 指定不存在的文件夹则是错误。
- 由副本再复制的副本，也在同样的文件夹中查找，而不是在前一个副本的旁边查找。
- 在 `COPY custrec OF lib` 中，`lib` 是程序所在文件夹和每个副本路径下的子文件夹，而不是 COBCPY 各文件夹下的子文件夹。
- 指令 `COPYPATH` 和 `COPYSEARCH` 会改变查找的文件夹：[详情](../dialects/compatibility/sources.md#cobcpy-与-copypath)。
- 在 11.0 及以后，以及不带版本的 `MF` 中，`COPYDIR"folder"` 添加一个先于 COBCPY 和 COPYPATH 查找的文件夹。它也可以写在源程序中：

```cobol
      $SET COPYDIR"copy/new"
```

- 每个文件夹写一条 `COPYDIR`。如果程序所在的文件夹或某个副本路径中有同名的另一个文件，这条 `COPY` 会被拒绝，因为 Micro Focus 没有任何一页说明谁先（`it is … by one reading and … by the other`）：请删除其中一个文件，或把另一个文件所在的文件夹从副本路径改为 COBCPY。

### 带文件夹的名字

**`COPY "sub/custrec.cpy"` 只在那个文件夹中查找**，从编译器的当前文件夹（有项目时是项目的文件夹）和主程序所在的文件夹算起。副本路径和 COBCPY 都不算在内。这适用于 Object COBOL 4.1（`MF:LEVEL-10`）及以后的版本，以及不带版本的 `MF`。更早的版本（`MF:COBOL-3.2`、`MF:LEVEL-1` 至 `MF:LEVEL-9`）在那个文件夹之后还会查找它们（[详情](../dialects/compatibility/sources.md#cobcpy-与-copypath)）。

- 如果构建是在能找到 `sub` 的文件夹中编译的，请把 `cobaltite.toml` 放在那个文件夹中；没有项目时，在那里运行 Cobaltite。程序不用改。
- 否则请修改 `COPY`，见下面的例子。
- `\` 只有在 `platform = "windows"` 时才分隔文件夹；`/` 始终可以。

**例子：文件夹只存在于副本路径之下。** 这里 `paths = ["copy"]`（或 `-I copy`）找不到 `SUB/BOOK`，消息会指出 `copy/SUB/BOOK.cpy`：

```
project/cobaltite.toml
project/src/PROG.cbl         COPY "SUB/BOOK".
project/copy/SUB/BOOK.cpy
```

把文件夹写成 `COPY` 的库名。库在每个副本路径之下查找，所以 `paths = ["copy"]` 不用改：

```cobol
           COPY BOOK OF "SUB".
```

如果不能修改程序，就不使用项目，在含有 `SUB` 的文件夹中运行 Cobaltite：

```
cd project/copy
cobaltite check --dialect MF --rules ../unix.toml --preprocess ../src/PROG.cbl
```

- 不在 COBCPY 的文件夹之下查找库。如果 `copy` 写在 `cobcpy` 中，请移到 `paths`。
- 设置了 `FOLDCOPYNAME"LOWER"` 时，文件夹也会被转换：两种写法查找的都是 `sub/book`。

## 扩展名

带扩展名的名字 `COPY "custrec.cpy"` 只表示那一个文件。名字没有扩展名时，依次尝试指令 `COPYEXT` 的各扩展名。

| 平台 | 没有 `COPYEXT` 时 |
| --- | --- |
| `unix` | 无扩展名、`.cbl`、`.cpy` |
| `windows` | `.cbl`、`.cpy`；不区分大小写 |
| 未设置 | 两者都试；必须找到同一个文件 |

**在 UNIX 上，文件是 `custrec.CPY` 或 `custrec.inc` 这类名字时，请设置 `COPYEXT`：** 扩展名也区分大小写，而 `FOLDCOPYNAME` 不改变 `COPYEXT` 中的扩展名。

```toml
directives = ['FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,CPY,inc"']
```

- 只尝试列表中的扩展名。空的一项（如 `COPYEXT",cbl,cpy"`）表示没有扩展名的名字。
- `cobaltite.toml` 中 `[copybooks]` 的 `extensions` 对 Micro Focus 的 `COPY` 不起作用。

## 1968 年标准的 COPY：OLDCOPY

**使用 `OLDCOPY` 时，副本的第一个描述项替换 `01 name COPY member` 或 `77 name COPY member`，名字仍是 `COPY` 前面的那个。** OS/VS COBOL（`LANGLVL(1)`）的程序就是这样写的。在数据描述项之外，`COPY` 与没有该指令时相同。

```cobol
      $SET OLDCOPY
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRODUCT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PRODUCT-CODE COPY COPYPROD.
       PROCEDURE DIVISION.
           DISPLAY PRODUCT-CODE.
           GOBACK.
```

`COPYPROD.cpy`：

```cobol
       01 PROD-CD.
          05 ITEM-NAME PIC X(5) VALUE "SCREW".
          05 ITEM-NUMBER PIC 9(5) VALUE 35.
```

```
cobaltite run --dialect MF --preprocess PRODUCT.cbl
```

它显示 `SCREW00035`。`PRODUCT-CODE` 含有 `PROD-CD` 的各项，而 `PROD-CD` 没有定义。

- 在描述项之前写 `$SET OLDCOPY`，或者用 `--directives OLDCOPY`，在项目中用 `directives = ['OLDCOPY']`。它一直有效到 `$SET NOOLDCOPY`。`DIALECT` 会关闭它，所以要写在 `DIALECT` 后面。
- 先进行 `REPLACING`，这时名字还是副本里的名字。去掉第一个描述项的短语 `REPLACING ==01 OLD== BY == ==` 只用于没有 `OLDCOPY` 的程序。
- 副本中引用其第一个描述项的名字不会改变。对于 `DEPENDING ON N OF OLD`，请写 `REPLACING OLD BY` 和你的名字。
- 对 Pro\*COBOL 来说，这样的数据项的描述在副本里，所以不能用作宿主变量（[EXEC SQL 与 COPY](input/procobol-options.md#procobol-exec-sql-in-copy)）。

**谁会受影响。** 没有 `OLDCOPY` 时什么都不变。使用 `OLDCOPY` 且只含这两种形式的程序可以执行。在下列情况中，手册没有说明结果，或者尚未实现，程序会被拒绝，消息以 `not supported: COPY M with OLDCOPY` 开头：

| 消息中有 | 描述项 | 副本 `M` 的开头 | 改写为 |
| --- | --- | --- | --- |
| `no page tells whether it replaces an entry of level 05 or goes on with it` | `05 X COPY M.` | `PIC X(5).` | `$SET NOOLDCOPY` `05 X COPY M.` `$SET OLDCOPY` |
| `it is in the Screen Section` | `01 S COPY M.` | `01 OLD.` `05 LINE 1 VALUE "s".` | `$SET NOOLDCOPY` `01 S COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `a report group, not yet` | `01 D COPY M.` | `01 OLD TYPE DETAIL LINE PLUS 1.` `05 COLUMN 1 PIC X VALUE "x".` | `$SET NOOLDCOPY` `01 D COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `the entry of level 01 before it has no data-name` | `01 COPY M.` | `NAMED PIC X(5).` | `$SET NOOLDCOPY` `01 COPY M.` `$SET OLDCOPY` |
| `the entry before it has REDEFINES` | `01 X REDEFINES Y COPY M.` | `01 OLD.` `05 R PIC X(4).` | `$SET NOOLDCOPY` `01 X REDEFINES Y COPY M REPLACING ==01 OLD== BY == ==.` `$SET OLDCOPY` |
| `the entry before it has more than its level-number and its data-name` | `01 X PIC X(4) COPY M.` | `VALUE "abcd".` | `$SET NOOLDCOPY` `01 X PIC X(4) COPY M.` `$SET OLDCOPY` |
| `the copybook begins with COPY ELEM, not with an entry` | `01 X COPY M.` | `COPY ELEM.` | `01 X COPY ELEM.` |
| `the copybook begins with PIC, not with a data description entry` | `01 X COPY M.` | `PIC X(5).` | `$SET NOOLDCOPY` `01 X COPY M.` `$SET OLDCOPY` |
| `after REPLACING the copybook begins with PIC` | `01 X COPY M REPLACING ==01 OLD== BY == ==.` | `01 OLD PIC X(5).` | `01 X COPY M.` |
| `the copybook begins with an entry of level 05, not 01 or 77` | `01 X COPY M.` | `05 F PIC X(5).` | `01 X.` `COPY M.` |
| `the entry has level 77, that of the copybook 01 and items below it` | `77 X COPY M.` | `01 OLD.` `05 F PIC X(5).` | `01 X COPY M.` |
| `the first entry of the copybook has no data-name` | `01 X COPY M.` | `01 FILLER PIC X(5).` | `$SET NOOLDCOPY` `01 X COPY M REPLACING ==01 FILLER== BY == ==.` `$SET OLDCOPY` |

最后一列替换该描述项，其中每一部分各占一行。带 `PREFIXING`、`SUFFIXING` 或 `JOINING` 的 `COPY` 不能同时有 `REPLACING`：这时请按消息所说，把层号和名字从副本中去掉。

## 完整的项目示例

用于 UNIX 的程序在 `src` 中，小写的副本在 `copy` 和 `../shared/copy` 中，其中一些的扩展名是 `.inc`；`unix.toml` 与[上文](#设置平台)相同：

```toml
[project]
sources = ["src"]

[source]
format = "fixed"
dialect = "mf"
rules = ["unix.toml"]
directives = ['FOLDCOPYNAME"LOWER"', 'COPYEXT"cpy,cbl,inc"']

[copybooks]
paths = ["copy", "../shared/copy"]
```

**一个 `cobaltite.toml` 供所有命令使用**：带 `--project <文件夹>` 的 `check`、`lint`、`run`、`java`、`compile`、`export`、`find` 和 `analyze`，以及语言服务器和桌面应用程序。使用 `--project` 时，`--directives`、`--rules` 和 `-I` 等选项会被拒绝：请写在这个文件里。

在 `--json` 的输出中，找不到的副本是一条诊断，`id` 为 `check.preprocessing.problem`，文本相同（[json](json.md)）。
