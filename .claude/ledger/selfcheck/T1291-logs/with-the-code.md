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

Guide (no program which runs today changes, so nothing goes to other-results.md):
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
