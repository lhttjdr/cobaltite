# T1291 review points (sign in front in Java: Hitachi URR070, IBM DISPSIGN(SEP), Micro Focus DISPSIGN"SEP")

P1 Digits: IBM and Hitachi as `as-stored` (COMP-5 S9(4) `-00012`, S9(9) `-0000000012`), Micro Focus as `micro-focus`. For which item would one width for both be wrong? COMP `S9(3)` with X'8001': `-32767` for IBM.
P2 Place: in front for zoned trailing, leading and leading separate, packed and binary; behind for `SIGN TRAILING SEPARATE` of IBM and Hitachi (`012-`).
P3 Micro Focus `SIGN TRAILING SEPARATE` with SEP is still refused with UDI077 before any translation; is the test at `micro_focus.rs:4155` unchanged?
P4 Zero with a minus: Hitachi (HIT-057 `-0000`) and Micro Focus `-000`, IBM `+000`, each from a MOVE and from a group's bytes.
P5 A tested field with no number (`AB1` by REDEFINES) is shown as it is, without a sign; is the field path (`shown_field`) changed as well as the value path?
P6 V and P: digits only, no point and no zeros for P (`S9(3)PP` -1200: `-012`). `S9(4)V9 COMP-5` of IBM goes by another branch of `displayed`: `-0000000015`.
P7 RETURN-CODE: `-0005` for IBM and Micro Focus; unsigned items as before, digits alone.
P8 National numbers: still refused in Java in the new styles, with words which name the reason; run shows them as stored.
P9 The other styles use the same helpers (`displayDigits`, `displayBinary`, `display`): is their output unchanged for COMPAT, ROCKET, `micro-focus-as-stored`?
P10 Hitachi: COMP and COMP-5 are refused by run too; does a row claim them?
P11 Tests which expect the refusal are turned into runs, not deleted: `programs.rs:721`, `micro_focus.rs:4147, 4165, 4167`, `display_numbers.rs:183`, `hitachi_cases.rs:405, 419`.
P12 Told in en, zh, ja: `docs/using/hitachi.md:64`, `docs/using/directives.md:591` (it says SEP is not translated), `option-effects.md:1210` (ARITH(EXTEND) stays refused); design: `mf-display-numbers.md:105`, `hitachi-execution.md:254, 427, 429`; rows HIT-057, HIT-181, MDN-062, MDN-073, MDN-079; `not_yet.tsv:146`.
P13 SIGN LEADING or TRAILING SEPARATE whose sign byte is neither + nor -: run stops; does Java stop too, or show a sign it made up?
P14 (for the coder) SPZERO with a space as the separate sign: run stops with words of its own (number.rs:539, SpacesWithSpzero), fromZoned with "is not a number": does Java refuse SPZERO before, or does messages.tsv need a line?
