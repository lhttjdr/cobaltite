# T1309: what changes together with the code

- DAT-940 to 975 get their programs in `data_cases.txt` (`r.py`, `order.py`, `more.py`, `last.py` in `~/.cobaltite/scratch-moved/T1309-d`), DAT-970 beside `cics-coercion-mf.cbl`, DAT-957 beside `s.py`; GRF-170 to 173 in `graph_cases`. `micro_focus.rs:2192` expects the refusal of today: it becomes the row of level 12. `micro_focus_bits.rs:137` stays.
- Comments: `move_address` ("which only GnuCOBOL has"), `pointer_coercion.rs` ("such a view in SET").
- `docs/using/other-results.md`, en, zh, ja: the section `AS with a TYPEDEF in SET` gets the title `AS with a TYPEDEF in SET and MOVE` (and its links), `MOVE P1 AS KIND2 TO P2` in its example, and these rows in the table:

en:
| Micro Focus: `MOVE` of a pointer, of `ADDRESS OF` an item or of `NULL` to a pointer or `ADDRESS OF` | Refused: `a pointer cannot be in a MOVE, only in SET` | It runs, as `SET` | None. With an older version than Visual COBOL 2.1 write `SET`. `AS` in a `MOVE` needs 10.0 (level 23) |
| Micro Focus from level 23: `SET P AS NAME TO Q` where `NAME` is no `TYPEDEF` | It ran without a word | Refused: `there is no TYPEDEF NAME in this program for AS` | Describe the `TYPEDEF`, correct the name, or leave out `AS`. With a version before 10.0, IBM and GnuCOBOL nothing changes |
| Micro Focus: `check` of a `MOVE` between pointers to two types, or of a pointer to another kind of item | The remark `PRT001`, or nothing | A problem, with the reason | Write `AS` with the type of the receiver; move an address only to a pointer |

zh:
| Micro Focus：把指针、数据项的 `ADDRESS OF` 或 `NULL` 用 `MOVE` 传给指针或 `ADDRESS OF` | 拒绝：`a pointer cannot be in a MOVE, only in SET` | 可以运行，与 `SET` 相同 | 无需处理。早于 Visual COBOL 2.1 的版本请写 `SET`。`MOVE` 中的 `AS` 需要 10.0（level 23） |
| Micro Focus，level 23 起：`SET P AS NAME TO Q`，而 `NAME` 不是 `TYPEDEF` | 没有任何提示就运行 | 拒绝：`there is no TYPEDEF NAME in this program for AS` | 描述该 `TYPEDEF`，改正名称，或去掉 `AS`。10.0 之前的版本、IBM 和 GnuCOBOL 没有变化 |
| Micro Focus：`check` 检查两种类型的指针之间的 `MOVE`，或指针与其他种类数据项之间的 `MOVE` | 备注 `PRT001`，或没有提示 | 报告为问题，并说明原因 | 用 `AS` 写出接收方的类型；地址只能传给指针 |

ja:
| Micro Focus：ポインター、項目の `ADDRESS OF`、`NULL` をポインターか `ADDRESS OF` へ `MOVE` する場合 | 拒否：`a pointer cannot be in a MOVE, only in SET` | `SET` と同じに動く | 不要。Visual COBOL 2.1 より前の版では `SET` を書く。`MOVE` の `AS` には 10.0（level 23）が必要 |
| Micro Focus、level 23 以降：`NAME` が `TYPEDEF` でない `SET P AS NAME TO Q` | 何も言わずに動いた | 拒否：`there is no TYPEDEF NAME in this program for AS` | `TYPEDEF` を記述する、名前を直す、または `AS` を除く。10.0 より前の版、IBM、GnuCOBOL では変わらない |
| Micro Focus：型の違うポインターの間、またはポインターと別の種類の項目の間の `MOVE` を `check` で調べる場合 | 注意 `PRT001`、または何もなし | 理由を付けて問題として知らせる | 受け取り側の型を `AS` で書く。アドレスはポインターだけへ移す |
