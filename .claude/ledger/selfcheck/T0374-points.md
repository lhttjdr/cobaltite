# T0374 review points: SUPPRESS that leaves nothing, by release

P1 The border is 4.0, not 5.0: both 4.0 pages (Visual COBOL, Enterprise Developer) have `{}`. Is every "3.0 and 4.0" corrected: registry, inventory, guide in en, zh and ja, comments, tests?
P2 The value comes from the rule file by release, not from a version number in the code; `rules --why` names the page, and `options/dump.rs` has it.
P3 MF without a version, LEVEL-19 and LEVEL-20 are tried, not only VC-3.0 and 5.0.
P4 3.0 writes null for the OUTERMOST group only: a group below it that is empty is left out, as in every release (JNU-091).
P5 Both ways to nothing: SUPPRESS without WHEN, and WHEN that is true when it runs (`Never`, `NotNow`), in Rust and in Java (JNU-092).
P6 NAME and OMITTED of the outermost group (JNU-093): what 3.0 does with OMITTED cannot be asked, as the word is not there; is that shown?
P7 COUNT, the size asked "before any suppression", national receivers and the rest of T: as with text that is left (JNU-095).
P8 Compiled programs and Java get the new rule from the same setting; a program of 3.0 is run in all three ways.
P9 IBM and GC give what they gave (JNU-096); the branch is taken by the rule, not by `micro_focus` turned round.
P10 The refusal is gone everywhere: no message, no "not yet", no test that still wants "leaves nothing of"; the retired code UXJ026 stays retired, with a right reason.
P11 The other refusals of the neighbourhood stay: UXJ002, UXJ004, "an occurrence of ... for which SUPPRESS leaves nothing".
P12 (code review) A rule file of the user without `extends`, written before the rule: JSON GENERATE with SUPPRESS is refused there, also where something is left, and ran before. The guide says "No program which ran before gives another result".
