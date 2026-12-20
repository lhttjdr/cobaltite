# 机器可读输出（`--json`）

`cobaltite check --json`、`cobaltite lint --json`、`cobaltite run --json` 和 `cobaltite test --json` 把结果写成一个 JSON 文档，输出到标准输出，供工具和开发 COBOL 的 AI 代理使用。位置和名字的写法与 CFG/DFD 导出相同（graph-export.md 的 "Ids" 和 "Positions" 两节），两者可以对接。

测试在 `apps/cobaltite-cli/tests/json.rs`。

## check 的文档

```json
{
  "version": 1,
  "command": "check",
  "files": ["src/MAIN.cbl"],
  "diagnostics": [
    {
      "severity": "error",
      "kind": "problem",
      "id": null,
      "text": "UNDEFINED-ONE is not defined",
      "position": {
        "file": "src/INNER.cpy", "line": 1, "column": 22, "end_line": 1, "end_column": 34,
        "copy": [
          { "file": "src/MAIN.cbl", "line": 7, "column": 12 },
          { "file": "src/OUTER.cpy", "line": 2, "column": 14 }
        ]
      }
    }
  ],
  "summary": { "errors": 1, "warnings": 0, "infos": 0 },
  "exit": 1
}
```

- `version`：格式的版本，现在是 1。
  - 只有字段改变含义或被去掉时才变。
  - 新字段可以不升版本就加入，所以读取方应忽略不认识的字段。
- `command`：`check`（lint 为 `lint`，见[lint 的文档](#lint-的文档)）。
- `files`：检查过的文件，写法同位置的 `file`。
- `diagnostics`：按文件顺序排列。
  - 每个文件里先是解析器的，再是检查的。
  - 最后是文件之间调用的。
- `summary`：各严重程度的诊断各有几条。
- `exit`：退出码，也就是进程的退出码。
- 文档写在一行里，标准输出上没有别的内容。标准错误只在还没有文档就结束时才有内容（退出码 2 和 3）。

## 诊断

| 字段 | 含义 |
|---|---|
| `severity` | `error`、`warning` 或 `info` |
| `kind` | 文本输出里的那个词：`syntax`、`dialect`、`preprocessing`、`problem`、`uncertain`、`remark`、`lint` |
| `id` | 消息的 ID：提示（remark）是它的 lint 规则，`lint` 的结果是规则 ID（`lint.<group>.<name>`，见 [lint.md](lint.md)）；其他消息还没有 ID，是 `null` |
| `text` | 消息，与文本输出相同 |
| `position` | 位置（见下）；在文件里没有具体位置时只有 `file` 和 `copy` |

种类与严重程度的对应：

| 种类 | 严重程度 | 是否计入退出码 1 | 含义 |
|---|---|---|---|
| `syntax` | `error` | 文件无法解析时计入 | 解析器的错误，以及 "Could not parse FILE" |
| `syntax` | `warning` | 否 | 解析器的警告 |
| `dialect` | `error` | 是 | `--strict` 发现的、check 算作问题的内容 |
| `preprocessing` | `warning` | 否 | 预处理的问题，例如找不到 copybook |
| `problem` | `error` | 是 | 确定的问题 |
| `uncertain` | `warning` | 否 | 可能是缺少 copybook 或语法不受支持造成的问题 |
| `remark` | `info` | 否 | 备注 |
| `lint` | 规则的严重度 | `error` 和 `warning` 为是 | linter 规则的结果（`lint --json`，见 [lint.md](lint.md)） |

ID、相关位置和修正已预留：

- ID 用小写，命名空间之间用点分隔：`<tool>.<group>.<name>`。
  - check 自己的消息将是 `check.<group>.<name>`，linter 的是 `lint.<group>.<name>`。
  - ID 一经给出就保持不变；去掉的 ID 不再使用。
- `related`（有时才有）：`[{"position": P, "text": "..."}]`。
- `fixes`（有时才有）：`[{"text": "...", "edits": [{"position": P, "replacement": "..."}]}]`。
  - 一个 edit 替换从 `line`/`column` 到 `end_line`/`end_column` 的字符，两端都包含。
  - replacement 为空表示删除。
  - 插入时，在同一行上令 `end_column` = `column` - 1。

## 位置

| 字段 | 含义 |
|---|---|
| `file` | 文本所在的文件：相对项目（`--project`），否则相对当前目录，用 `/` 分隔。文本在 copybook 里时就是那个 copybook。不在该目录下的文件保留完整路径 |
| `line`、`column` | 文本开始处，都从 1 起算。column 是该字符在物理行里的位置，按字符计（不按 UTF-8 字节）：固定格式下 A 区从第 8 列开始 |
| `end_line`、`end_column` | 最后一个字符，包含在内。不知道时，或文本结束在另一个 copybook 里时省略 |
| `copy` | 文本经过的 COPY 语句（以及 EXEC SQL INCLUDE 语句），程序里的那条在前。每项是该语句的 `{"file", "line", "column"}`。文本不来自 copybook 时为 `[]` |

COPY 链需要 `--preprocess`。没有它就不读 copybook，其中的文本也不检查。

## 退出码

| 代码 | `check` |
|---|---|
| 0 | 没有计入的内容：没有确定的问题，所有文件都能解析 |
| 1 | 有确定的问题、`dialect` 诊断，或有无法解析的文件 |
| 2 | 命令行或描述有误；什么也没检查，没有文档 |
| 3 | 文件无法读取，或输出无法写出；没有文档 |

有无 `--json` 退出码都相同。`--json` 用于 `check`、`lint`、`run` 和 `test` 以外的命令时被拒绝，退出码 2。

## lint 的文档

`cobaltite lint --json` 给出与 check 相同的文档，`"command": "lint"`（[lint.md](lint.md) 的“输出”一节）：

- `diagnostics` 是 check 的诊断（`problem`、`uncertain`、`syntax`、`dialect`、`preprocessing`，写法与 check 相同，`id` 为 null），加上规则的结果：`kind` 为 `lint`，`id` 是规则，`severity` 是它在设置下的严重度（`error`、`warning` 或 `info`；设为 `off` 的规则不出现）。check 的 remark 是规则的结果，不是 `remark` 种类的诊断。
- `files` 和 `summary` 与 check 相同。`exit`：找到错误，或有 error、warning 严重度的结果时为 1；info 不计入。
- 顺序：每个文件内先是解析器的诊断，然后是错误和 uncertain 的结果，然后是规则的结果。所有文件之后是文件之间（调用）的结果，最后是每个文件中没有关闭任何东西的抑制注释（`lint.meta.unused-allow`、`lint.meta.bad-allow`）。

## run 的文档

```json
{
  "version": 1,
  "command": "run",
  "files": ["FAIL.cbl"],
  "diagnostics": [],
  "end": "error",
  "return_code": null,
  "failure": {
    "text": "there is no program \"NOT-THERE\"",
    "position": { "file": "FAILING.cpy", "line": 1, "column": 12 }
  },
  "output": "BEFORE\n",
  "errors": "",
  "exit": 3
}
```

- `version`、`command`（`run`）、`files` 和 `exit` 与 check 的文档相同。
- `diagnostics`：
  - 读取源程序时的诊断，与 check 相同；
  - `not-executable`：源程序里无法执行的内容；
  - 之后是没有位置的 `info`：`assumed` 指程序的行为依赖于只是假定的规则，`unused` 指输入描述里有、但程序没用到的内容。
- `end`：运行如何结束。

| `end` | 发生了什么 | `exit` |
|---|---|---|
| `returned` | 运行单元结束：STOP RUN，或第一个程序的 GOBACK | 返回码的低 8 位 |
| `error` | 程序做了错误的事，或做了不支持的事；`failure` 说明是什么、在哪里 | 3 |
| `input` | 输入描述与程序不符；什么也没执行 | 3 |
| `output` | 程序显示的内容无法写出 | 3 |
| `not-run` | 源程序有错误，或有无法执行的内容；什么也没执行 | 1 |

- `return_code`：运行单元结束时的返回码（RETURN-CODE），否则为 `null`。
- `failure`：`error`、`input`、`output` 时为 `{"text", "position"}`，否则为 `null`。
  - 运行时错误的位置没有 `copy`，因为执行的程序还不保留 COPY 语句。
  - 其余两种的 position 为 `null`。
- `output`：程序显示到标准输出的内容。`errors`：UPON SYSERR（标准错误）显示的内容。
  - 字节不是 UTF-8 时该字段为 `null`，字节以十六进制写在 `output_hex` 或 `errors_hex` 里。
- 有 `--json` 时 ACCEPT 仍读标准输入；即使标准输入输出是终端，也不使用控制台。

run 的退出码就是返回码，所以 1、2、3 也可能是返回码，要看 `end` 才能区分。没有 `--json` 时退出码相同：命令行或描述有误为 2，源程序无法读取为 3，这两种情况都没有文档。

## test 的文档

`cobaltite test --json` 运行 Micro Focus Unit Testing Framework 的测试用例，运行方式与没有 `--json` 时相同（mfunit.md）。每个测试用例的结果写进文档，不再逐行打印到标准输出。报告仍按运行器的选项写出。

```json
{
  "version": 1,
  "command": "test",
  "files": ["suite.cbl"],
  "diagnostics": [],
  "cases": [
    { "name": "MFUT_Passes", "outcome": "passed", "return_code": 0, "messages": [], "error": null,
      "millis": 3, "output": "fine\n", "errors": "" },
    { "name": "MFUT_Asserts", "outcome": "failed", "return_code": 0, "messages": ["Condition 6 has failed."],
      "error": null, "millis": 1, "output": "", "errors": "" },
    { "name": "MFUT_Errs", "outcome": "errored", "return_code": null, "messages": [],
      "error": { "text": "there is no program \"NoSuchProgram\"", "position": { "file": "suite.cbl", "line": 19, "column": 8 } },
      "millis": 1, "output": "", "errors": "before\n" }
  ],
  "summary": { "run": 3, "passed": 1, "failed": 1, "errored": 1 },
  "exit": 1
}
```

- `version`、`command`（`test`）、`files` 和 `exit` 与 check 的文档相同。
- `diagnostics`：与 run 的文档相同。
- `cases`：按运行顺序排列的测试用例。

| 字段 | 含义 |
|---|---|
| `name` | 入口点的名字，与报告里相同 |
| `outcome` | `passed`、`failed` 或 `errored` |
| `return_code` | 测试用例的 RETURN-CODE；errored 时为 `null` |
| `messages` | 单元测试例程（如 MFU-ASSERT-FAIL-Z）给出的消息，按顺序 |
| `error` | errored 时为 `{"text", "position"}`，否则为 `null` |
| `millis` | 运行时间，毫秒 |
| `output`、`errors` | 显示的内容和 UPON SYSERR 显示的内容，与 run 的文档相同 |

- 返回码不是 0（除非有 `-ignore-return-code`），或单元测试例程给出了消息时，测试用例为 failed（GUID-338FFB06）。
- 有 `--compiled` 或 `--java` 时，每个测试用例作为单独的进程运行，其输出也收进文档。
  - 这时错误的 position 为 `null`，text 以位置开头，与没有 `--json` 时相同。
- `summary`：运行、通过、失败、出错的测试用例各有几个。

退出码是运行器的退出码（GUID-C5A44CCA，mfunit.md），有无 `--json` 都相同：

| 代码 | `test` | 文档 |
|---|---|---|
| 0 | 全部通过 | 有 |
| 1 | 有失败或出错的 | 有 |
| 36 | 源程序有错误 | 有，含诊断，没有测试用例；读取后无法编译（`--compiled`）或翻译（`--java`）时没有 |
| 32、34、35、38、42 | 参数无效、没有测试套件、没有该测试用例、报告无法写出、被拒绝的内容 | 没有；原因写在标准错误 |
