# Micro Focus 和 GnuCOBOL 的屏幕

[English](../../../dialects/compatibility/screens.md) · 简体中文 · [日本語](../../../ja/dialects/compatibility/screens.md)

本文是英文版 [`docs/dialects/compatibility/screens.md`](../../../dialects/compatibility/screens.md) 的翻译，以英文版为准。

属于 [版本与支持情况](README.md)。相关：[文档目录](../../README.md#文档目录)

## Micro Focus 的屏幕

用于屏幕的 `ACCEPT` 和 `DISPLAY`、`SCREEN SECTION`、`CONSOLE IS CRT`、`CURSOR` 和 `CRT STATUS` 在 `--dialect MF` 下按 Visual COBOL 8.0 的手册执行。没有终端时，需要在输入描述中提供[按键](../../using/input/README.md#按键)。这些都没有与编译器做过比较。编译后的程序（`cobaltite compile`）也执行这些内容。

支持的有：通过 `AT` 和 `(line, column)` 指定的位置、作为多个字段的组项、用于清除的表意常量、颜色，以及 `WITH` 之后除下列以外的选项。在按编号调用的例程中，只有功能为 1 的 `X"AF"`，用于打开功能键。功能键起初是关闭的，因此 `ACCEPT` 会拒绝它们。

`BACK` 和 `FORE`（如某个程序中的 `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7`）可以解析，但严格模式对所有方言都会报告，`run` 也拒绝它们：没有任何手册提到它们。指令 `MS` 的 `ACCEPT` 和 `DISPLAY` 页面（HRLHLHDMSO01U908 至 U911，Visual COBOL 和 Enterprise Developer 3.0 至 11.0 中相同）只有 `BACKGROUND-COLOR` 和 `FOREGROUND-COLOR`；保留字表中只有 ACUCOBOL-GT 的 `GO-BACK`；Net Express 3.0 至 4.0、Server Express 2.0 和 Object COBOL 4.1 中两个词都没有，并把 `MS` 的语法留给一本这里没有的书（Net Express 3.0 的 lrasyn 中的“Language Reference – Additional Topics”）。`BCOLOR` 和 `FCOLOR` 也不是语法：它们是 `CONTROL` 子句数据项值中的词，在程序运行时读取（HRLHLHPDF509）。

手册没有说明以下内容，我们的做法如下：

| 问题 | 做法 |
| --- | --- |
| 没有给出 `PROMPT` 的字符时 | 一个空格 |
| 只清除某些内容的 `DISPLAY` 在何处结束 | 在其开始处 |
| 只有 `TO` 的屏幕项的 `DISPLAY` | 不显示 |
| 使用屏幕时针对控制台的 `DISPLAY` 和 `ACCEPT` | 在光标处继续，在同一屏幕上 |

以下内容会被拒绝，因为不知道它们的行为：

- 没有行或没有列的位置。
- `DISPLAY` 中带 `SIZE` 的 `SPACE`：它是否仍然清除屏幕的其余部分。
- `CONTROL` 的数据项中不属于其任何单词的文本（HRLHLHPDF509 只说必须是其中某些单词），以及颜色之前的 `NO`。
- `CURSOR` 的位置不在任何字段内时光标放在哪里：Language Reference（Visual COBOL 11.0 的 HRLHLHPDF205，Server Express 2.0 的 lrpdf2）说放在其后的下一个字段，否则为第一个字段；"Adis" 一书（Visual COBOL 11.0 的 BKCICIADISS018，Object COBOL 4.1 的 uiadis）说放在第一个字段的开头。
- `ACCEPT` 因从最后一个字段继续前进而结束（如 `AUTO`）之后的 `CRT STATUS`：Language Reference 给出字符 1（"PIC 9 DISPLAY"），"Adis" 一书给出数字 1（BKCICIADISS031、032）。
- 码值小于 32 的字符的 `DISPLAY`（用于清除的那些除外）："Adis" 一书显示该码值的字符，例如 7 显示为菱形，"or in some environments a space"（BKCICIADISS011）。

这些拒绝，以及下面窗口语法和 Adis 缓冲区的拒绝，都是“手册未确定的行为”登记表中的点，`USC003` 到 `USC046`，以及 `USC048` 到 `USC054`（[unspecified-behaviour.md](../../unspecified-behaviour.md)）。消息保留原来的文字，并加上代码和查找过的地方。除下面的 `USC051` 到 `USC054` 外，`[unspecified]` 或 `--unspecified` 的任何级别都不接受它们，因为都没有来源，也没有记录的选择；`USC053` 和 `USC054` 默认继续执行，并给出警告（测试见 `crates/cobaltite-interp/tests/unspecified_screens.rs` 和 `crates/cobaltite-rules/tests/unspecified_screens.rs`）。

这两处分歧都出现在同一版本之内，而不是版本之间。Object COBOL 4.1 和 Server Express 4.0 SP2 各自的 Language Reference（lrpdf2）和 Adis 一书（uiadis）之间就有这两处分歧，Visual COBOL 8.0 和 11.0（HRLHLHPDF205 与 BKCICIADISS018、032）也是如此。Visual COBOL 和 Enterprise Developer 3.0 至 11.0、Net Express 3.0 至 4.0、Server Express 2.0 和 2.2 SP1 的 Language Reference 写法相同。microfocus.com 上 Visual COBOL 2.3 至 5.0 的英文页面与这些一致。用 "Micro Focus "CRT STATUS" "auto-skip" last field key-code-1 value 1" 和 "Micro Focus "CURSOR IS" ACCEPT position "does not correspond" input field "next such field" Adis "first field"" 做了搜索，没有找到能确定任何一处的页面。

"Adis" 一书（Visual COBOL 11.0，BKCICIADISS001 至 067）还说明：`CURSOR` 的位置落在数字编辑字段中不能键入的字符上时，移到其后可以键入的下一个字符，否则移到第一个字段（BKCICIADISS018）。书中以固定格式键入数字的示例是运行库的测试。

"Adis" 一书在另外四点上与 `run` 的行为一致，均有测试固定（`crates/cobaltite-interp/tests/screens.rs`）：

- `SCREEN SECTION` 的项目有工作区。只有 `DISPLAY` 从数据填入它，只有 `ACCEPT` 把它转记回数据，工作区保留其内容，所以两次 `ACCEPT` 之间没有 `DISPLAY` 时，第二次从第一次留下的内容开始（BKCICIADISS017）。
- 组中每个基本项目各是一个字段，`FILLER` 只占位置：屏幕上那里原有的内容保持不变（BKCICIADISS013、015）。
- `AT` 的位置在屏幕之外时，屏幕上移一行；组中超出屏幕的行丢失（BKCICIADISS021）。
- 项目在屏幕上占的列数等于其字节数（EUC 等 DBCS 编码中存储大小与显示大小不同的字符除外），二进制项目按存储的字节显示，`9(4) COMP` 占两列；带 `COMP"UNPACKED"` 的 `COMP` 数据项在屏幕上 `DISPLAY` 时被拒绝（HRLHLHPDF80D）。只有 ANSI 的 `DISPLAY` 先把数字转换为 `USAGE DISPLAY`（BKCICIADISS008、009）。

其他按键具有 Adis 按键的默认功能（Enterprise Developer 7.0 的 BKCICIADISS043；各版本之间没有差别），`run` 和编译后的程序都是如此。每个键的作用，以及哪些结果与早期的 Cobaltite 不同：见[用户指南](../../using/screens.md#按键把光标移到哪里)。用例见 [design/cases/screens.tsv](../../../../design/cases/screens.tsv)；Java 没有屏幕。

- Up 和 Down 保持所在的列，Backtab 先移到字段的开头，Home 立即移到第一个字段，End 依次移到行末、字段末尾和最后一个字段。Undo 恢复光标进入字段或行时的内容。
- 对 End、Undo 和清除键来说，跨多行的字段中的每一行自成一个字段（Server Express 4.0 SP2 的 uiadis，General Data Entry）。
- 按键因系统而异（Windows 见 BKCICIADISS042，UNIX 见 uiadis）：切换插入模式的键在 Windows 上是 Insert，在 UNIX 上是 Ctrl+T，UNIX 上的 Insert 会被忽略。
- 页面未说明之处采用的解读，每一种在运行之后给出一条警告，设为 `refuse` 时拒绝：带 `PROMPT` 时，部分填写的字段中按键能到的最后位置在文本之后，即第一个提示字符处（`USC053`）；Undo 之后光标在它进入字段或行的位置（`USC054`）。
- 还没有而被忽略的键：Terminate program（Ctrl+K）、Change case（Ctrl+F）、Retype character（Ctrl+Y；UNIX 上为 Ctrl+R）、Insert character（Ctrl+O；UNIX 上为 Insert 和 Ctrl+V）、Restore character（Ctrl+R；UNIX 上为 Ctrl+U）、Clear to end of screen 和 Clear screen（Ctrl+End、Ctrl+Home；UNIX 上为 Ctrl+D、Ctrl+E）、Start of field（UNIX 上为 Ctrl+W），以及 UNIX 上用于 Backtab 和 End 的 Ctrl+L 和 Ctrl+O。`X"AF"` 不能给键指定其他功能。

Backspace 和 Delete 按页面所述使用 Adis 的恢复缓冲区和溢出缓冲区，后进先出（Server Express 4.0 SP2 的 `uikeyc` 中 Standard Adis Key Functions 的 Backspace Character、Delete Character、Insert Single Character 和各清除功能；Visual COBOL 11.0 BKCICIADISS043 的功能 14）。每条规则都有测试固定（`crates/cobaltite-runtime/src/screen.rs`、`crates/cobaltite-interp/tests/screens.rs`）。

- 恢复缓冲区：覆盖输入、Delete（数字中除外）、Clear to End of Field 和 Clear Field 向其中压入字符。替换模式下的 Backspace 放回最后压入的字符；缓冲区为空时放入空格，数字中放入零。
- 覆盖输入会压入字符，是因为 ADISCTRL 选项 "Auto-restore during backspace in replacement editing mode" 的默认值恢复 "previously overtyped characters"（BKCICIADCFS023）。放入空格的选项 2 不可用：`run` 不读取 ADISCTRL 文件。
- 溢出缓冲区：Insert Single Character 挤出字段末尾的字符进入其中。两种模式下的 Delete 以及插入模式下的 Backspace 把字段其余部分左移，并用它填补末尾。
- 不带零抑制的数字按文本编辑，因为 "Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields"（Server Express 4.0 SP2 的 `uiadis`）：Backspace 在小数点左侧也放回恢复缓冲区中最后的数字，只清除数字的清除功能会把这些数字压入缓冲区。
- 页面未说明之处采用的解读：缓冲区没有大小限制；插入模式下键入时挤出的字符也进入溢出缓冲区，与 Insert Single Character 键相同；一个字符覆盖多个字符时（两字节字符覆盖两个单字节字符），被覆盖的字符作为一项压入，Backspace 把它们一起放回；字节数多于目标位置的内容会占用其后的空格（在字段末尾时占用其前的空格），没有空格时放不下，按 "not valid for the field" 的字符处理，放入空格；Undo 不改变缓冲区；不保留重新输入缓冲区，因为没有键具有 Retype Character 功能。
- 不支持（页面没有说明移到另一字段或 `ACCEPT` 结束时是否清空缓冲区，只说 Clear Screen 会清空）：Backspace 或 Delete 取出光标进入该字段之前压入缓冲区的字符，或者在之前的 `ACCEPT` 留下字符后遇到空缓冲区。两种解读都得到空格时照常执行。
- 带零抑制的数字中不支持：小数点左侧的 Backspace，除非紧接在该处键入数字之后（页面只说那里的动作 "slightly different"）；在别处取回使数字变长一位的数字。所有数字中都不支持：取回清除功能取走的内容，如果取走的不只是数字，或者取自带零抑制的数字。
- 搜索记录：[evidence.md](../../evidence/micro-focus.md#mf-backspace-replace-mode)。

`ACCEPT` 的 `TIME-OUT AFTER` 会执行（[指南](../../using/screens.md)；Enterprise Developer 2.1 的 HRLHLHPDF801；搜索记录：[evidence.md](../../../evidence/micro-focus.md#mf-accept-time-out)）：

- 时间从 `ACCEPT` 开始时计算，输入按键时继续计时。时间到时执行 `ON EXCEPTION` 或 `ON ESCAPE`，数据项得到已输入的内容。
- 功能为 1、带 `"6"` 和编号 14 或 15 的 `X"AF"` 设置十分之一秒以及每输入一个字符重新计时（Server Express 4.0 SP2 的 uiadis）。不读取 ADISCTRL 文件的选项 32 和 33。
- 页面没有定论而拒绝的情形：两个给出时间的短语（`USC048`）、超时时的 `CRT STATUS`（`USC049`），以及每输入一个字符重新计时时不输入字符的键（`USC050`）。
- 任何屏幕短语都使 `ACCEPT` 成为格式 5，没有 `CONSOLE IS CRT` 而只有 `TIME-OUT` 时也一样，与页面的示例相同。严格模式接受没有 `WITH` 的写法，但不接受没有 `AFTER` 的写法。

`SCREEN SECTION` 中组项上的子句，对组中可以有该子句的项有效，语句只指定其中一项时也一样；同一子句有多个时最内层的有效（HRLHLHPDF501；[用户指南](../../using/other-results.md#屏幕上组项的子句)；用例 DAT-690 到 DAT-727）：

- `BLANK WHEN ZERO` 对不带 `S` 的数字项和数字编辑项有效（HRLHLHPDF506），`JUSTIFIED` 对字母数字项和字母项有效（HRLHLHPDF50G）。无论写在哪个条目上，或者是 `CONTROL` 数据项中的词，`BLANK SCREEN` 都在显示任何内容之前清除屏幕一次（HRLHLHPDF505、HRLHLHPDF509）。
- 光标位于字段中时，`BLANK WHEN ZERO` 不起作用，零会显示出来（HRLHLHPDF506）。
- 组项上默认拒绝：`BELL`、`ERASE` 和 `BLANK LINE`（`USC051`），以及 `SIGN`（`USC052`）。它们的页面只允许用于基本项，与 HRLHLHPDF501 不一致。`unguaranteed` 在显示该组时把前三个执行一次，并忽略 `SIGN`。

以下内容尚未实现：`ACCEPT` 和 `SCREEN SECTION` 中的 `SIZE`；`CONTROL` 的数据项中的 `PROTECT`、`GRID`、`LEFTLINE`、`OVERLINE`、`TAB` 和 `ECHO`；`SCREEN SECTION` 中的 `OCCURS` 和 `GLOBAL`；带 `USING` 或 `FROM` 的 `SECURE`；带符号的数字，除非是 `SEPARATE`；语句中屏幕项之后的选项；嵌套程序外层程序的屏幕。

ACUCOBOL-GT 的窗口语法（Micro Focus 在设置指令 `PREPROCESS"window1"` 时具有它；Visual COBOL 11.0 的书 "ACUCOBOL-GT window syntax"，BKUIUIWNSY，以及 Server Express 4.0 SP2 的 uiwnsy）会被解析：`DISPLAY WINDOW`、`DISPLAY LINE` 和 `DISPLAY BOX`，其短语顺序任意，`CLOSE WINDOW` 以及 `ACCEPT` 中的 `BEFORE TIME`（BKUIUIWNSY01IMG 到 03IMG，BKUIUIWNSYS003F001 到 F003）。该指令保留 BOX、BOXED、CENTERED、POP-UP、SCROLL、SHADOW、WINDOW 和 WRAP，在 `ENDP` 之前把 COLOR 交给预处理器时还保留 COLOR（BKUIUIWNSYS002、004）；给预处理器的指令中接受 COLOR 和 NOERRQ，AUTOCLOSE 作为尚未实现而拒绝：其页面说明此时 `EXIT PROGRAM` 结束窗口子系统，下一条窗口语句再次将其初始化，并重新显示背景屏幕及其内容（BKUIUIWNSYS004），Cobaltite 尚未做到。只有 Micro Focus 具有这一语法，所以其他方言的 `FLAG` 会报告 `DISPLAY WINDOW`、`LINE` 和 `BOX`：这些页面没有图标。

以下内容会执行（BKUIUIWNSYS003F001 到 F003，uiwnsy）：

- 带 `LINE`、`COLUMN`、`SIZE`、`LINES`、`ERASE`、`REVERSED` 和 `POP-UP AREA` 的 `DISPLAY WINDOW`。未给出、为零或在屏幕之外的位置取最上面一行或第一列；未给出或为零的大小一直到屏幕边缘。`REVERSED` 交换窗口的前景色和背景色，并隐含 `ERASE`。`POP-UP AREA` 的数据项得到 "system information"：这里是 10 位数字的窗口编号。没有 `BOXED` 时 `TITLE` 不起作用，`NO SCROLL` 和 `NO WRAP` 只是说明性的。
- `DISPLAY WINDOW` 的颜色是窗口的颜色：`ERASE` 用它们清除窗口，窗口中的 `ACCEPT` 和 `DISPLAY` 未给出颜色时取用它们，`HIGHLIGHT` 或 `LOWLIGHT` 的亮度也是如此。窗口未给出的部分取自当前窗口。Micro Focus 的页面有这些短语，但没有说明其作用，所以按 ACUCOBOL-GT 8.1.3 的 Reference Manual 执行（第 6-148、6-149 页；测试 `window_colours_are_the_defaults_in_the_window_acu_6_148_6_149`）。
  - `FOREGROUND-COLOR` 和 `BACKGROUND-COLOR` 为 0 到 7（BKUIUIWNSYS003F003）。
  - 没有给出颜色、也不在给出颜色的窗口之中的窗口，保留原有的颜色，与屏幕上相同。
- `REVERSED` 交换窗口中每条 `ACCEPT` 和 `DISPLAY` 的颜色，语句自己给出的颜色也交换，因为它 "affects every ACCEPT and DISPLAY statement in the new window"（BKUIUIWNSYS003F003，uiwnsy；第 6-148 页；测试 `reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003`）。
- 把 COLOR 交给预处理器时的 `WITH COLOR`，按 BKUIUIWNSYS003F003 的表（测试 `window_with_color_bkuiuiwnsys003f003`）：
  - 前景黑 1 到白 8，背景黑 32 到棕 224，低亮度 2048，高亮度 4096；
  - 0 表示 "the default system attribute"：前景为白，背景为黑，因为 "The default run-time system attribute is white foreground on black background, unless defined otherwise in the terminfo database"（Server Express 4.0 SP2 的 uidatt；这里没有 terminfo 数据库）。Micro Focus 的这一页面优先于 ACUCOBOL-GT 的手册，后者让未给出的颜色取当前窗口的颜色（第 6-26 页，规则 3）；
  - 同时有 `FOREGROUND-COLOR` 或 `BACKGROUND-COLOR` 时，按页面所说忽略其颜色，采用其亮度。
- `CLOSE WINDOW`：重新显示窗口下面原有的内容，创建该窗口时的当前窗口再次成为当前窗口。数据项中不是某个打开的窗口放入的内容时报错，因为页面说这时 "undefined results"。
- 当前窗口中带位置的 `ACCEPT` 和 `DISPLAY` 从窗口的角开始计算，并限于窗口之内，因为窗口是 "a virtual terminal screen"：文本在窗口的下一行继续，窗口中放不下的部分被舍去。`DISPLAY SPACES UPON CRT` 把窗口设为空格，外观不变。针对控制台的不带位置的 `ACCEPT` 和 `DISPLAY` 不在窗口中。
- 以百分之一秒为单位的 `BEFORE TIME`：如果在时限内没有输入，`ACCEPT` 结束；输入第一个字符时停止计时。仅在有终端时。

以下内容会被拒绝，因为页面没有说明其结果：

- `DISPLAY LINE`、`DISPLAY BOX`、`BOXED` 和 `SHADOW`：用哪些字符画（"the line-drawing set of the terminal"，或 "equivalent ASCII characters"）。ACUCOBOL-GT 8.1.3 的手册也把它们交给终端和它自己的运行时设置 DOS_BOX_CHARS 与 SHADOW-STYLE；搜索记录见 [evidence.md](../../evidence/micro-focus.md#acu-window-characters)。
- 带 `REVERSED` 的窗口中：`REVERSE-VIDEO`，因为没有页面说明它是否把颜色换回来；语句或窗口的 `HIGHLIGHT`、`LOWLIGHT` 或 8 以上的颜色，因为没有页面说明交换颜色时亮度是否跟随前景（BKUIUIWNSYS003F003；ACUCOBOL-GT 8.1.3，第 6-148 页）。
- `WITH COLOR` 中（BKUIUIWNSYS003F003，uiwnsy）：反显 1024（它是否就是 `REVERSED`，后者还会清除窗口）、下划线 8192 和闪烁 16384（它们对窗口有什么作用），以及白色背景：页面给出 25，而其他背景以 32 递增，ACUCOBOL-GT 8.1.3 的手册给出 256（第 6-25 页）。不是表中数值之和的值是错误。
- 超出屏幕边缘的窗口：页面只说它 "extends off the screen"。
- 在窗口中：不带位置的 `ACCEPT` 或 `DISPLAY`（其数据项 "do not appear in the windows"）、`CURSOR`（是否从窗口的角开始计算），以及窗口最后一行以下的位置（是窗口上移还是屏幕上移）。
- 创建窗口之后，`DISPLAY SPACES UPON CRT` 以外的清除：`BLANK`、`ERASE`、`ALL X"01"`、`ALL X"02"` 以及在某个位置的 `SPACE`。
- 关闭不是最后一个打开的窗口的 `CLOSE WINDOW`：页面说明了之后哪个窗口是当前窗口，但没有说明之后创建的窗口还显示什么。
- 带 `ON EXCEPTION` 或 `CRT STATUS` 的 `BEFORE TIME`（超时结束是否算异常，给出什么状态）、输入描述中有按键时的 `BEFORE TIME`，以及时限内输入的不是字符的键。

只要 `PREPROCESS"window1"` 在指令中的任何位置成立过，严格模式就在读入源代码时检查窗口语法的限制（BKUIUIWNSYS004，uiwnsy；测试为 `crates/cobaltite-parser/tests/dialects.rs` 中的 `micro_focus_window1_*_bkuiuiwnsys004`）：

- `DISPLAY WINDOW`、`DISPLAY BOX`、`DISPLAY LINE`、`CLOSE WINDOW` 和 `EXIT PROGRAM` 各自单独占一行：它所在的任何一行上都没有别的语句、段落名或其他文本。它可以延续到多行，因为页面说到在 "any line which includes a windowing statement" 中续行的字面量；它后面的句点不算其他文本。
- 这些语句的行末不能有续行的字母数字字面量。
- 只限固定格式：自由格式和可变格式只报告一次，报告在其第一个单词上。
- 第 73 列 "must not be used"，按字面理解：从第 73 列起任何非空格字符都会报告，标识区中的序号也一样。
- 没有 `COPY REPLACING`，也没有 `REPLACE`，无论是否进行预处理。
- ANS85 "is implied"，不得取消：`NOANS85`，或像 `DIALECT"OSVS"` 那样设置它的指令，报告在使它与窗口语法同时成立的那条指令上；源代码外部的指令同时设置两者时，报告在第一个单词上。

## GnuCOBOL 的屏幕

在 `--dialect GC` 下，用于屏幕的 `ACCEPT` 和 `DISPLAY` 以及 `SCREEN SECTION` 按 cobc 3.2 在 curses 和默认配置下的做法执行。这些都不是来自手册：用 cobc 编译了 400 多个小程序，在 25 行 80 列的终端中执行，并向其中键入按键。[tools/screens](../../../../tools/screens/README.md) 中有这些程序、驱动程序以及观察到的结果：每组按键之后屏幕上的内容及其颜色、光标和响铃，以及之后的数据项、`CRT STATUS` 和 `CURSOR`。一个不用终端的测试执行同样的程序并进行比较，每个程序要么行为相同，要么被拒绝：大多数相同，少数依赖于环境设置，例如 `COB_SCREEN_ESC`，这些设置不会被读取。使用 `GC+IBM` 和 `GC+MF` 时会被拒绝，因为 cobc 在 `-std=ibm` 和 `-std=mf` 下显示的内容不同。编译后的程序也执行这些内容。

- 在终端上，Ctrl+Home、Ctrl+End 和 Ctrl+T 只响铃，并使 `TIMEOUT` 重新计时，与 cobc 3.2 相同（用例 `w01a` 到 `w02c`，`timeout-keys.out`）。在每个系统上切换插入模式的键都是 Insert。

支持的有：

- 在 `AT`、`LINE` 和 `COLUMN` 处的 `DISPLAY`，带 `HIGHLIGHT`、`LOWLIGHT`、`REVERSE-VIDEO`、`UNDERLINE`、`BLINK`、`BELL`、`ERASE EOL` 和 `EOS`、`BLANK LINE` 和 `SCREEN`，以及颜色。多个操作数依次排列。
- 在某位置对数据项的 `ACCEPT`，数据项可以是字母数字、字母数字编辑型，或区位十进制和数值编辑型，带 `UPDATE`、`PROMPT`、`SECURE`、`NO ECHO`、`AUTO`、`REQUIRED`、`FULL`、`TAB`、带字面量的 `SIZE`、`TIMEOUT`、`ON EXCEPTION`。
- 带 `USING`、`FROM`、`TO` 和 `VALUE` 的 `SCREEN SECTION`，带 `PLUS` 的 `LINE` 和 `COLUMN`，同样的选项、组项，以及在字段之间移动的按键：Tab、BackTab、Up、Down、Home 和 End。
- 4 位数字的 `CRT STATUS`（作为数字或 3 个字节）、`CURSOR`、`ACCEPT FROM ESCAPE KEY`、功能键 F1 至 F24、`CONSOLE IS CRT`，以及使用屏幕时不带位置的 `DISPLAY` 和 `ACCEPT`。

cobc 在以下情况中的做法，我们也照做：

| 问题 | 它的做法 |
| --- | --- |
| 不在屏幕上的行或列 | 上一个结束的位置 |
| 有 `LINE` 无 `COLUMN`，或有 `COLUMN` 无 `LINE` | 第 1 列，或第 1 行 |
| 第 0 行或第 0 列 | 从上一个 `DISPLAY` 或上一个 `ACCEPT` 结束处算起：两者各自独立 |
| 使用屏幕时不带位置的 `DISPLAY` | 在第 1 行第 1 列；没有 `NO ADVANCING` 时光标移到下一行 |
| 颜色 8 至 15，以及更大的值 | 8 至 15 是带 `HIGHLIGHT`（前景）和 `BLINK`（背景）的 0 至 7；更大的值为无颜色 |
| `ERASE` 和 `BLANK` 的颜色 | 语句本身的颜色；一个 `DISPLAY` 不会沿用前一个的颜色 |
| 被接受的屏幕字段中的空格 | 显示为 `_`，但键入的空格除外 |
| 字段为 `REQUIRED` 且为空、为 `FULL` 且未填满，或数字无效时按 Enter | 响铃，光标不动 |
| `CRT STATUS` | 0000；F1 至 F12 为 1001 至 1012，带 Shift 时从 1013 起；Tab 和 BackTab 到达尽头时为 2007 和 2008；屏幕没有字段时为 8000；`TIMEOUT` 之后为 8001 |
| 屏幕字段中的数字 | 去掉空格后的数字，作为整数；光标离开字段时按存储的值重新显示 |
| `BEFORE TIME` | 与 `TIMEOUT` 相同，以秒为单位 |
| 无符号整数的 `UPDATE` 加 `SIZE` | 字段有 `SIZE` 个位置：显示的数字，截断或在后面补空格 |
| 无符号整数的 `SECURE`、`NO ECHO`、`UPPER` 和 `LOWER` | 每个位置显示 `*`、什么都不显示、没有变化 |
| `BELL` | 每个带它的条目响一次；只有一个字段的被接受屏幕中，该字段响两次 |
| 被接受的屏幕中的 `BLANK` 和 `ERASE` | `BLANK SCREEN` 清屏；`BLANK LINE`、`ERASE EOL` 和 `ERASE EOS` 不起作用 |
| 数字中的 Backspace 和 Delete | 其余部分左移，末尾补 0 |
| 第一个字段开头的 Left、最后一个字段末尾的 Right | 到最后一个字段的末尾，或第一个字段的开头 |

最后七行为[没有手册规定的行为](../../unspecified-behaviour.md)清单中 GnuCOBOL 的行实测（用例 `u01a` 到 `u28e`）。

以下内容会被拒绝，消息中都附有原因：

- cobc 不接受或会导致其崩溃的内容：作为 `ACCEPT` 语句短语的 `ERASE` 和 `BLANK`（`SCREEN SECTION` 中的见上表），`SCREEN SECTION` 中的 `PROMPT`、`UPPER` 和 `LOWER`，`DISPLAY` 中针对 `SCREEN SECTION` 数据项的选项，带选项但不带位置的 `ACCEPT`。
- cobc 把内容放到别处的情况：在不在屏幕上的位置进行 `ACCEPT`，不在本行结束的字段，字段内部的 `CURSOR`，在 `ACCEPT` 的 `ON EXCEPTION` 之后的 `ACCEPT` 或 `DISPLAY`。
- Esc，因为 curses 会等待其后是否还有内容，并将其与下一个按键合在一起。
- 依赖于超出测量范围的内容：被接受的屏幕中除字母数字或纯数字以外的 PICTURE，含空格的数字中的 Backspace 和 Delete，向数字中插入，不是最先键入的符号，在屏幕字段中键入空格之后的 Backspace、Delete 和插入，`ZERO-FILL`、`RIGHT-JUSTIFY`、`GRID`、`SCROLL`，`CONTROL`，`SCREEN SECTION` 中的 `OCCURS` 和 `SIZE`，那里的 `NO UPDATE` 和 `NO ECHO`，没有字段或多于一个字段的被接受屏幕中的 `BELL`，带 `UPDATE` 的 `BLANK WHEN ZERO`，`ACCEPT OMITTED`，`ACCEPT FROM CRT`，不可打印的 ASCII 以外的字符，以及二进制数和压缩十进制数的字节。

没有终端时，需要在输入描述中提供[按键](../../using/input/README.md#按键)，此时 `TIMEOUT` 会被拒绝。
