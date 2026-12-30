# T0377, reply to review 1 (commit 25d39d1a9 on e4323024b)

U1 Whole cobaltite-rules, the Java test `unspecified` and every suite which tests-for.py names against main, once on 25d39d1a9: selfcheck/T0377-logs/suites.log. Precheck against e4323024b: precheck.log.
U2, C3 More than one place reads the order (hash values, numbers passed to methods of the class library and got from them: `is_little_endian` in cobaltite-runtime/src/objects.rs, objects/hashing.rs, objects/iterating.rs), so: row `OBJECT REFERENCE` in micro_focus.rs::unsettled_parts_of_the_run_rules, and the guide in en, zh, ja. GOBACK GIVING was missing in the guide too; added, with a row.
C1 Right. From 11.0 on everywhere: lib.rs, statements.rs, MF-run.toml, evidence, semantic-rules (3), URR032, RAD-070, tests (11.0, LEVEL-24 beside 10.0, LEVEL-23), self-check.
   Cause: I read HTML pages only, never the PDFs. All nine rules are now searched in the 37 PDFs, `changes.1` and 45 HTML pages of changes; list in docs/evidence/micro-focus.md#mf-assumed-run-rules.
   What it gave besides: RETURN after AT END ends a run of Visual COBOL with error 230, while Net Express gave no error (compatibility guide for 8.0, PDF p. 36). Value unchanged; told in MF-run.toml, evidence, URR030.
C2 `open` again; told in IBM-run.toml, URR026 and option-effects (3), with a test of 003 / -1. I read "tell it" as the docs: `run` names no `open` rule, and that is unchanged.
C4 Nothing to do here.
C5 Comment moved back; `--json` compares the list of rules; new test unit_test.rs::assumed_rules_are_told_for_a_suite.
Own find: RETURN-CODE is shown as COMP (9 digits), not as COMP-5. It was taken for settled; the run now names run.display-numbers for it.
