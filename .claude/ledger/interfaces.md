# Interface changes in work

One line for each change of something that other tasks call, extend or read. The author writes it when the design is passed, before the code; the PM sends it to the tasks in work which are named. A line goes when the change is in main.

An interface here is: a function, type or field used from another crate or another area; the names, arguments and text form of native functions called from generated LLVM (no compiler checks them); classes and methods of the Java runtime (also `final`); a grammar rule another rule uses; JSON of check, graph and test; formats of case tables and lists; a generated file (`Unspecified.java`, the overview); counts and lists in tests (dialects of help, retired names).

| Date | Task | What changes | Who meets it | What they do |
| --- | --- | --- | --- | --- |
| 2026-12-31 | T1298 | new files `semantics/src/plain_write.rs` (`Program::has_fixed_format`, `Program::writes_area_alone`, both `pub`) and `rules/src/device_names.rs` (`is_detected`, `is_printer_on_unix`, `is_below_dev`, `starts_process`, moved from runtime `files.rs` and `pipes.rs`); in `semantics/src/lib.rs` one `mod`, one call behind `no_rewind::remark`, one constant and its place in `remarks::ALL`; `plain_record` of `ir/src/files.rs` takes the file; new rule `FIL003` in `RULES` | T1268 (semantics/src), T1217 (ir, runtime), who adds a rule of group FIL | T1268: keep the four lines of lib.rs; a next file rule is FIL004 |
