# 机器可读输出（`--json`）

`cobaltite check --json` 把结果写成一个 JSON 文档，输出到标准输出，供工具和开发 COBOL 的 AI 代理使用。位置和名字的写法与 CFG/DFD 导出相同（graph-export.md 的 "Ids" 和 "Positions" 两节），两者可以对接。

测试在 `apps/cobaltite-cli/tests/json.rs`。

## 文档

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
- `command`：`check`。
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
| `kind` | 文本输出里的那个词：`syntax`、`dialect`、`preprocessing`、`problem`、`uncertain`、`remark` |
| `id` | 消息的 ID：提示（remark）是它的 lint 规则（`lint.<group>.<name>`，见 [lint.md](lint.md)）；其他消息还没有 ID，是 `null` |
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

有无 `--json` 退出码都相同。`--json` 用于 `check` 以外的命令时被拒绝，退出码 2。
