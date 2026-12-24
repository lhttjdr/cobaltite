# 桌面应用程序：与 Java 版本的比较

本文是英文版 [`docs/using/gui-features.md`](../../using/gui-features.md) 的翻译，以英文版为准；译自提交 `78f4056`。

桌面应用程序及其项目（`cobaltite.toml`），与 Koopa 的 Swing 应用程序比较。

相关：[桌面应用程序](../../../README.zh.md#桌面应用程序-1) · [compatibility](../dialects/compatibility/README.md) · [文档目录](../README.md#文档目录)

本文将 Koopa 的 Swing 应用程序（`koopa/src/apps/koopa/app`）与用 Tauri 2 构建的 `apps/cobaltite-gui` 进行比较。Java 版本打开文件，并通过菜单中的设置解析这些文件或一个文件夹。Cobaltite 将文件夹作为项目打开：其设置在 `cobaltite.toml` 中，其所有程序都会被索引，并在程序变化时重新索引。因此有些功能在别处，或者不再需要。

前端是 TypeScript（`src`）。它调用的命令在 `src-tauri/src/main.rs` 以及旁边的 `project.rs` 和 `run.rs` 中。这些命令使用 `cobaltite-project` 和 `cobaltite_api::Backend` trait，后者由 `CobaltiteBackend`（`crates/cobaltite-backend`）实现。设置 `COBALTITE_MOCK=1` 时则改用 `MockBackend`，这是一个启发式的词法分析器，不使用文法，无法解析名称，也无法检查调用。

## 运行

```sh
cd apps/cobaltite-gui
npm install
npm run tauri dev                          # dev window with hot reload (Vite on :1420)
npm run build                              # frontend only (tsc + vite -> dist/)
npx tauri build --debug --no-bundle        # standalone debug exe, no installer
cargo build -p cobaltite-cli               # what runs programs; has to be next to the application
npm run bundle                             # installers, with that in them
cargo build -p cobaltite-gui               # from the workspace root; dist/ must exist first
```

单纯用 `cargo build` 构建的调试版二进制文件从 `devUrl` 加载页面，因此要同时启动 `npm run dev`，或者使用 `npm run tauri dev`。

## 运行程序

Java 版本没有类似的功能。**Run**（F9）在项目的文件夹中启动 `cobaltite run --project .`，带上当前显示的文件，以及包含它所调用的程序的那些文件（在索引所知的范围内）。它认识字面量中的名称，以及只被赋予字面量的数据项中的名称；其他名称可以在选项中添加（**Run** 旁边的 **…**），选项中还有输入的描述，或者它会带有的参数、开关和 `--debugging`，以及消息控制系统（`--mcs`）。这些按文件保存在应用程序的首选项中，而不是 `cobaltite.toml` 中。它是一个独立的进程，因此无论在做什么都可以被停止；它运行在伪终端中（`cobaltite-terminal`：Windows 上为 ConPTY，其他系统上为 PTY），由 xterm.js 显示。因此 `ACCEPT` 的行为与在任何终端中相同。页面会告知它已显示了多少输出，如果落后太多，程序会等待。

另有两个命令以同样的方式工作。**Translate to Java…** 启动 `cobaltite java`，**Execute to find SQL…** 启动 `cobaltite sql -o`，后者还会把找到的内容写成 JSON。在源程序变化之前，应用程序会在数据的图中显示这些内容。

只在 Windows 上手动试过。终端（不含窗口）也由工作流在 Linux 上测试，手动启动工作流时也在 macOS 上测试。

图例：**是** = 有该功能。**其他** = 有别的东西代替。**否** = 没有该功能。

## 主窗口（`Koopa.java`）

| Swing 功能 | | Cobaltite 中 |
| --- | --- | --- |
| 一个概览标签页，每个文件一个标签页 | 其他 | 一次显示一个视图，带有历史记录（Alt+←、Alt+→、鼠标按键）。文件从左侧的树中选择，或用 Ctrl+P 按名称选择。最近的 10 个保持就绪。 |
| 覆盖率低于 100% 时标签页的标题 | 其他 | 在源程序上方和概览中。 |
| 打开文件夹时解析其全部内容 | 是 | 将其作为项目打开（Ctrl+O）。对于没有 `cobaltite.toml` 的文件夹，会先建议设置。 |
| 解析时的进度 | 是 | 在概览中和底部；在此期间可以打开文件。 |
| 在命令行上指定要打开的文件 | 是 | `cobaltite-gui PROG.CBL`，或一个文件夹。文件与其项目一起打开：项目是包含该文件、带有 `cobaltite.toml` 的最近的文件夹，否则是文件自己所在的文件夹。 |
| 命令行上的其他选项：格式、预处理、拷贝簿路径、制表符 | 其他 | 它们在 `cobaltite.toml` 中。 |
| 拖放（在 Java 中被注释掉了） | 是 | 一个文件夹，或者一个文件，与在命令行上相同。如果拖入多个，只打开第一个。 |

## 文件菜单

| Swing 功能 | | Cobaltite 中 |
| --- | --- | --- |
| Parse…（选择一个文件） | 其他 | 对话框只能打开文件夹。单个文件可以拖到窗口上。 |
| Reload（Ctrl+R） | 是 | Ctrl+R 或 F5；对于改动则不需要，因为改动会被察觉。 |
| Close（Ctrl+W、Esc） | 否 | 没有要关闭的标签页。可以关闭项目。 |
| Quit parsing（Ctrl+B） | 否 | 只有在项目关闭、打开了另一个项目或其设置改变时，索引才会停止。 |
| Clear results | 其他 | 关闭项目。 |
| 将结果导出为 CSV（Ctrl+E） | 是 | 概览中的一个按钮，或通过 Ctrl+P。列与 Java 中的不同。 |
| Debug（Ctrl+D）：文法的跟踪，带有栈和代码（`debug/*`） | 否 | 没有计划。 |

## 解析器设置

所有设置都在 `cobaltite.toml` 中，可以在 **Project settings** 中以表单或文本形式编辑。`[[override]]` 为部分文件提供其他设置。

| Swing 功能 | | Cobaltite 中 |
| --- | --- | --- |
| 源格式：固定、自由、可变 | 是 | 另有 tandem，以及 auto：对每个文件分别判定。 |
| 预处理开启或关闭 | 是 | 除非 `expand = false`，否则开启。 |
| 拷贝簿路径 | 是 | `paths`；内置拷贝簿排在这些之后。 |
| 源程序和拷贝簿的文件扩展名 | 是 | |
| 行尾，以及粘滞的行尾 | 是 | |
| 制表符长度和制表位 | 是 | Micro Focus 方言下取 `SOURCETABSTOP` 的值（HRCDRHCDIRCE），其他值被拒绝（[compatibility.md](../dialects/compatibility/README.md)）。 |
| 最长单词，拷贝簿单词中的额外字符 | 是 | |
| 概览中的自定义列（`koopa.properties`） | 是 | `[[column]]`，或在表单中。 |
| 每个文件各自的设置 | 是 | `[[override]]`。 |

Java 的菜单中没有的：其规则生效的编译器、针对该编译器检查语法、SQL 预编译器、Dialog System 的模式、编码、存放其他文法的文件夹，以及与 Java 中相同的 XPath（否则是标准的 XPath 1.0）。

方言也显示在窗口底部。对当前显示的文件，它是该文件设置中的方言（包括 `[[override]]` 的设置）；同时会像 `cobaltite detect` 那样，在文件中查找能说明编译器的内容。两者不同时会同时显示并加以标记，提示中写明找到的是什么、在第几行。点击后弹出方言列表。在其中选中的方言会写入 `cobaltite.toml` 中 `[source]` 的 `dialect`，与 **Project settings** 的做法相同：它对整个项目生效并保留下来，项目会重新索引，当前文件也会按它重新解析。在 `[[override]]` 中有自己方言的文件仍保持该方言，列表中会说明这一点。

## 导航和语法树菜单

| Swing 功能 | | Cobaltite 中 |
| --- | --- | --- |
| 查找、再次查找（Ctrl+F、Ctrl+G） | 是 | 也可用 F3。不在程序中所显示的拷贝簿文本中查找。 |
| 转到行（Ctrl+L） | 是 | 也可以在 Ctrl+P 之后输入数字。 |
| 显示文法及其规则 | 是 | 通过 Ctrl+P。点击某个名称的“Syntax”，或双击树中的节点，即转到该规则。如果设置了文法文件夹，就是该文件夹中的 `Cobol.kg`。 |
| 显示语法树，跟随光标 | 是 | 在源程序旁边。点击节点会标出其文本。 |
| 将语法树导出为 XML | 是 | 通过 Ctrl+P。格式与 Java 的 `ToXml` 不同。 |
| 用 XPath 查询（Ctrl+K），并以表格列出找到的内容 | 是 | 所有找到的内容都在源程序中标出。 |

## 日志和帮助菜单

| Swing 功能 | | Cobaltite 中 |
| --- | --- | --- |
| 每个类别的日志级别 | 否 | 没有计划。 |
| 日志 | 其他 | 打开了什么、解析了什么、出了什么错，通过 Ctrl+P；没有来自解析器内部的内容。 |
| README、贡献者、许可证 | 其他 | 一个帮助页面（F1），有英文、日文和中文。其他内容不显示。 |

## 单个文件（`components/detail`、`sourceview`、`outline`、`highlights`）

| Swing 功能 | | Cobaltite 中 |
| --- | --- | --- |
| 带行号的源程序，并标出当前行 | 是 | CodeMirror 6，只读。另有 COBOL 的区和一把标尺。 |
| 注释、字符串、指令、被跳过和被替换的文本的颜色 | 是 | 来自解析器的记号，而不是编辑器的某种模式。 |
| 错误和警告的波浪线 | 是 | 消息作为工具提示显示。程序之间调用中的错误只在问题列表中。 |
| 跟随源程序的大纲 | 是 | 还包括部、文件，以及 01、77 和 78 层的数据，带有过滤器。 |
| 消息表格 | 是 | **Problems**，也包括被跳过的文本片段。 |
| 选中内容：文法中的路径、标签、文本、十六进制 | 是 | 在源程序旁边的面板中，位于 **Token** 和 **Syntax tree** 之下。 |
| 记号来自哪里，以及它替换了什么 | 是 | 在 **Token** 之下。 |
| 编辑源程序 | 否 | [语言服务器](../../../README.zh.md#语言服务器)为编辑器提供这一功能。 |

## 概览（`components/overview`、`batchit`）

| Swing 功能 | | Cobaltite 中 |
| --- | --- | --- |
| 一个文件夹及其下所有文件夹中的所有源程序 | 是 | 由 `cobaltite.toml` 中的 `sources` 和 `exclude` 选择。 |
| 带有状态、错误、警告、记号、覆盖率、行数、时间的表格 | 其他 | 名称、从第一行到最后一行的一张图、已理解的部分、问题和行数；其余内容在 CSV 导出中。 |
| 排序和自定义列 | 是 | 另有过滤器，用于筛选有问题或有被跳过代码的程序。 |
| 正确的、有警告的、有错误的文件数 | 其他 | 有多少个有问题，多少个无法解析。 |
| 所选行的消息，可转到该文件 | 是 | |
| 双击打开文件 | 是 | |
| 打开的文件会被加入 | 其他 | 项目的所有程序从一开始就在其中。 |

## Java 中没有的

这些功能的用法见应用程序中的帮助。

- 程序中的拷贝簿文本。
- 一个名称是什么、在哪里定义和使用、它占用的字节、谁调用某个程序、谁使用某个拷贝簿；用 F12 或 Ctrl+点击转到定义。
- 错误的名称和未定义的名称、错误的数据描述、永远不会执行的代码，以及与程序不符的调用。
- 按某个编译器的规则得出的记录布局。
- 控制流和数据流的图。
- 整个项目中被跳过的代码和缺失的拷贝簿。
- 最近的项目、深色主题，以及三种语言。
