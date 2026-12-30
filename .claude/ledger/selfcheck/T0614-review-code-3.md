# T0614 code (code-2.patch on 739bc2a0d, the same as the worktree), review 3: RETURN for one point; the rest is right by reading
Read, not run. "main" = target/debug/cobaltite of 12-30 12:41, run. `local-run.sh docs` on the worktree: green.

## Holds the run
1. **A rule file which extends a built-in file that has no value for the three keys stops, and the guide says otherwise.** `without_words` (rules/src/run.rs) asks `are_of_users`: no built-in file at all. `common` and `FUJITSU` are built in and say nothing of the keys. With all rules of IBM in the file and `extends = ["common"]`, or `["FUJITSU"]` with `syntax = "FUJITSU"` (rev-code1/u-common.toml, u-FUJITSU.toml, comp.cbl), main shows 0001, 0000, HALT. Now each program is refused as a whole, "there is no rule for run.sign-of-zero", and with that key given, COMP and STOP with a literal are refused.
   - rule-files.md (en, zh, ja) says that the three can be left out "if no file extends a dialect": not true with `common`, which is none. "A file which extends a dialect has the `sign-of-zero` of that dialect" is not true for FUJITSU, which has none. `Affected` names neither.
   - Proposed: leave `are_of_users` out. `has_said` is enough: IBM, MF, GC, RM and ISO:1985 say all three, so a file which extends them never comes here, and `"unknown"` is said too; `HI` stays out by its scope. FUJITSU by itself stays refused as a whole for its other keys; the count of `for_programs` in tests/files.rs goes from 88 to 85, that of `complete` stays.
   - Then: "... of that dialect, if it has one; FUJITSU has none, so such a file is as one which extends no other" in the three languages, semantic-rules.md:97 likewise, and two lines in `rules_which_a_file_of_a_user_leaves_out` (`common`, `FUJITSU`).
   Done like this it needs no further review before the run.

## Right by reading
- Review 2, point 1: such a file has the value of yesterday at every reader; the machinery is gone; `"unknown"` refuses each program. The case of a file with another `environment` which extends IBM or MF is told, with the line to add.
- Point 2: a sender without such a sign gives its number (HIT-195); a group still is a look.
- Point 3: the sentences hold now, in the three languages.
- HIT-199: `defect`, Java marked `wrong`, named in design section 7; it is on main too (T1257).
