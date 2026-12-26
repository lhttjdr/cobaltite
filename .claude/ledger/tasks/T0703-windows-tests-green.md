---
id: T0703
title: Windows - 105 failing tests of the GitHub run; find the defects of the product among them, make the run green
state: running
priority: high
owner: runtime-engineer
size: L
estimate_h: 3.0
actual_min: 0
progress: 0
depends: []
---

## Brief

The workflow Tests runs the whole suite on windows-latest for each push to main. None of the last 200 runs is green (33 failed, 166 cancelled by the next push); nobody read them. Run 51878155145 (main after batch 280): 3829 passed, 105 failed in 29 binaries; names in data/T0703-windows-failures.txt, log by `gh run view 51878155145 --log-failed`.

Sort them first: a defect of cobaltite on Windows (candidates: file names of coverage are absolute instead of relative, graph keys, settings of the project in lint, names in messages) comes before a test which only expects Unix paths. Tests that need bash, Docker or Linux are skipped on Windows with a reason. Afterwards the merge procedure reads this run after each batch. Split it if the sorting shows more than one task.

## Time

- 2026-12-26 18:38 → (open) runtime-engineer

## Log

- 2026-12-26 17:50 pm: created; T0676 waits for this run for the test of its lock on Windows.
- 2026-12-26 17:53 pm: the user allows running programs built on EC2 on this workstation, no compiling. In the next EC2 round set up the cross build (x86_64-pc-windows-gnu, mingw-w64); paths fixed at compile time (CARGO_BIN_EXE_*, CARGO_TARGET_TMPDIR) need a way to be given at run time. Then write the working commands into the skill ec2.
- 2026-12-26 18:54 runtime-engineer: cross build works (win.sh, 1 min per crate set); sorted the 105 by cause: short names of the current folder (product: from_here), names of files in Java when platform = unix on Windows (product), COPY OF library in its case (product), path of cobconfig (product); the rest tests: drive letter in lists of UNIX, columns beyond 72, encoding of the JVM, CR LF, bash, toolchain 1.91.1 on GitHub against 1.100.1 on the box

## Result
