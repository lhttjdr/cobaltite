# T1291: what changes together with the code

Rows and tests (a refusal which is expected today becomes a run, none is deleted):
- HIT-057, HIT-181: `java yes`, and "; Java refuses …" goes from the expected result; `hitachi_cases.txt:1796, 1798, 2411, 2413`: `java yes` without `--- not yet`.
- MDN-062: `java yes`, "Java: not yet, …" goes; `display_numbers.rs:183`: `None` for the last argument.
- MDN-073: `java yes` (its programs with SEP and ROCKET), "Java: of these ROCKET alone (MDN-079)" becomes "Java: SEP and ROCKET; not yet, SIGN"EBCDIC""; `directive_cases.txt:19040`: the case with SEP runs in Java. MDN-079 stays.
- MFD-20: `java yes`; `crates/cobaltite-java/tests/micro_focus.rs`: 4110 (comment), 4147, 4165 and 4167 run and show -012; 4155 (UDI077) stays.
- `crates/cobaltite-java/tests/programs.rs:721`: `CBL DISPSIGN(SEP)` joins `check_all("options", …)` with the program of NUM-778.
- `hitachi_cases.rs:405` (the quoted refusal) and `:418-421` (the line of not_yet.tsv) go; the signed example runs in Java with the others (`signed`, further down, has an exemption for way `j`: it goes).
- `three_ways/not_yet.tsv:146` goes.
- New rows: HIT-380 to 383 in `hitachi_cases.txt`; MDN-080 to 085 in `directive_cases.txt`; NUM-778 to 781: `apps/cobaltite-cli/tests/compile/dispsign-sep-ibm.cbl` with `compile.rs::compiled_programs_do_what_run_does[dispsign-sep-ibm.cbl]`, and `programs.rs::options` for Java; NUM-781's national item in `programs.rs` alone, as a refusal with "a number with USAGE NATIONAL".

- MDN-087, 088 in `directive_cases.txt` (MDN-088 becomes `ok`, with Java yes, and "Java shows … today" goes), HIT-384 in `hitachi_cases.txt`, NUM-782 in `programs.rs`.

Guide:
- `docs/using/other-results.md`, the first table, behind the Java rows (the only programs which run today and change; the example is MDN-088):
  - en: | Java, Micro Focus: `DISPLAY` of a number with `SIGN … SEPARATE` whose sign is neither `+` nor `-`, as a space which came through a `REDEFINES` or a group | It was shown with a `+`: `+012` | The run ends with error 163, as with `run` | Put a sign there, or ask `IF … NUMERIC` before the `DISPLAY` |
  - zh: | Java，Micro Focus：`DISPLAY` 带 `SIGN … SEPARATE` 的数，而其符号既不是 `+` 也不是 `-`，例如经 `REDEFINES` 或组项得到的空格 | 显示时带 `+`：`+012` | 程序以错误 163 结束，与 `run` 相同 | 在那里写入符号，或在 `DISPLAY` 之前用 `IF … NUMERIC` 检查 |
  - ja: | Java、Micro Focus：`SIGN … SEPARATE` の数で、符号が `+` でも `-` でもないもの（`REDEFINES` や集団項目を通して入った空白など）の `DISPLAY` | `+` を付けて表示しました：`+012` | `run` と同じく、エラー 163 で終了します | 符号を入れるか、`DISPLAY` の前に `IF … NUMERIC` で調べます |
- `docs/dialects/compatibility/option-effects.md:1319` (zh 503, ja 516), the row of `"SEP"`:
  - en: | `"SEP"` | The sign in front: `-012`, `+012`. |
  - zh: | `"SEP"` | 符号在前面：`-012`、`+012`。 |
  - ja: | `"SEP"` | 前に付く符号です：`-012`、`+012`。 |
- `docs/using/hitachi.md:64`:
  - en: The same with items that have a sign shows -012 +012 012-:
  - zh: 有符号的项同理显示 -012 +012 012-：
  - ja: 符号付きの項目では同じように -012 +012 012- と表示します：
- `docs/dialects/compatibility/option-effects.md:1210` (zh 459, ja 470):
  - en: - `cobaltite java` refuses `ARITH(EXTEND)`. `DISPSIGN(SEP)` is translated.
  - zh: - `cobaltite java` 拒绝 `ARITH(EXTEND)`。`DISPSIGN(SEP)` 可以翻译。
  - ja: - `cobaltite java` は `ARITH(EXTEND)` を拒否します。`DISPSIGN(SEP)` は変換します。
- `docs/using/directives.md:593`, in the three languages, the sentence "From 4.0 on it refuses `DISPLAY` of a number with a sign, unless the sign is `SEPARATE`, as neither …":
  - en: From 4.0 on `DISPLAY` of a number with a sign needs `DISPSIGN"SEP"` too or, from 11.0 on, `DISPSIGN"ROCKET"`, unless the sign is `SEPARATE`, as `SIGN"EBCDIC"` is not translated; or move it to an item such as `PIC -(5)9` and display that.
  - zh: 从 4.0 起，`DISPLAY` 带符号的数还需要 `DISPSIGN"SEP"`，或从 11.0 起的 `DISPSIGN"ROCKET"`（符号为 `SEPARATE` 时除外），因为 `SIGN"EBCDIC"` 不翻译；也可以先把它 `MOVE` 到 `PIC -(5)9` 这样的项，再显示该项。
  - ja: 4.0 以降、符号付きの数の `DISPLAY` には、符号が `SEPARATE` の場合を除いて、`DISPSIGN"SEP"`、11.0 以降なら `DISPSIGN"ROCKET"` も必要です。`SIGN"EBCDIC"` は変換しないためです。または `PIC -(5)9` のような項目に `MOVE` し、その項目を表示してください。
