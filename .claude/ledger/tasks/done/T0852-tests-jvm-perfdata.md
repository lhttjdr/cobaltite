---
id: T0852
title: Tests start the JVM with -XX:-UsePerfData, and the full merge test survives a lost connection
state: merged
priority: medium
owner: java-engineer
size: XS
estimate_h: 0.2
actual_min: 17
progress: 100
depends: []
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0851-to-date
branch: t0851-to-date
claims: [java helpers of the tests, full-merge4.sh]
commits: [f266ee833]
---

## Brief

Full test of batch 288: one of 362 java sql tests failed, as the JVM printed "[warning][perf,memops] Cannot use file /tmp/hsperfdata_ubuntu/<pid> because it is locked by another process" to standard output (many JVMs, reused process ids). Give -XX:-UsePerfData wherever tests start java. If `cobaltite run/test --java` starts a JVM for the user, it has the same risk: do it there too.
Second: full-merge4.sh (C:/Users/lhttjdr/.cobaltite/ec2) depends on the SSH connection; start its lanes detached on the box, with a summary file there, so that a lost connection (router restarted 2026-12-27 17:20) loses nothing; `box.sh` gets a command which admits the current address while the box runs.

## Time

- 2026-12-27 17:41 → 17:47 procobol-engineer (6 min; stopped by the usage limit, last file 17:46)
- 2026-12-27 18:15 → 18:18 procobol-engineer (3 min; both tasks were worked on together, half of the total 6 + 3 min is counted for each)
- 2026-12-27 18:21 → 18:25 procobol-engineer (4 min for the corrections of both tasks, 2 each)
- 2026-12-27 18:37 → 18:42 procobol-engineer (5 min, second corrections of full-merge4.sh)
- 2026-12-27 20:00 → 20:57 procobol-engineer (5 min of 57, shared with the two other tasks)

## Log

- 2026-12-27 17:38 pm: created.
- 2026-12-27 18:18 procobol-engineer: code, tests and docs written, nothing compiled (80%: only the EC2 run is left). Every java and javac which the tests, `java --classes` and `test --java` start has -XX:-UsePerfData (javac: -J-XX:-UsePerfData). This covers T0749 too.
- 2026-12-27 18:18 procobol-engineer: full-merge4.sh runs detached; tried here with a stand-in for its lanes and for setsid: the starting shell was killed after 2 s, the run went on, follow.sh gave the result. Not tried on the box. box.sh admit: syntax checked only, not run.
- 2026-12-27 18:18 procobol-engineer: needs EC2. Tests: `cargo test --locked --no-fail-fast -p cobaltite-java`; `-p cobaltite-cli --test unit_test --test coverage --test input --test settings --test two_runs --test project_encoding --test json`; `cargo check --locked --workspace --tests` and `cargo check --locked -p cobaltite-cli --features oracle --tests`. nist, oracle and oracle_sjis run in the batch test.
- 2026-12-27 18:18 procobol-engineer: to try on the box with the next batch test: start full-merge4.sh as always, cut the connection, then `r.sh 'bash ~/logs/fm4-latest/follow.sh'`.
- 2026-12-27 18:25 procobol-engineer: points of the review done, nothing run on the box or in AWS.
  - full-merge4.sh: verdict.sh asks for each of the 13 exits, the three warning counts, one exit per test binary plus the doctests, and a tree; what is missing is named (`golden_exit=missing`). Tried on made-up lane files: complete = yes; the case of the review, no files of R, O, M, a failed lane, a failed result line, a binary without exit, warnings, no tree, and each of the 13 steps missing alone = no.
  - worktree, tree and start are the first line and stand before fm4_green. ec2.sh prints the tree and hands it over (EC2_TREE, EC2_WORKTREE; old copy ec2/old/ec2.sh.before-T0852). `follow.sh <tree>` shows nothing of another tree and exits 2, also without a tree.
  - follow.sh compares the boot id; FM4_WARM=0 builds from a copy made after the lock (~/standard-85/w/merge-cold); the head says how to stop a run.
  - box.sh: `up` and `admit` use the same `authorize`; an error other than "exists already" is told and ends `up` before the start. Tried with stand-ins for curl and aws.
  - tools/golden*, 7 starts of java/javac: the option, checked by `every_jvm_is_started_without_a_performance_file`.
  - T0852.patch saved again (23 files), not compiled.
- 2026-12-27 18:42 procobol-engineer: the three points of the second look done, only in full-merge4.sh; nothing run on the box.
  - follow.sh compares the boot ids as text.
  - verdict.sh: `<binary>=no_test_result` for each name in `exits` whose file in out/ has no `test result` line or is missing; `test_list_exit` is the exit of jq and has to be there with 0.
  - Changed overview pages (sha256 of docs before and after) mark the run `tree=<id>+overview`: `follow.sh <id>` exits 2 for it, also if the mark came while it followed; `follow.sh <id>+overview` gives the result.
  - Tried on made-up files: complete = yes; no test result, no out file, jq failed, no tree, each of the 14 steps missing alone = no. follow.sh: same boot waits and exits 0, other boot exits 1, marked exits 2. The boot id was a stand-in file. The block which starts cargo for the overview was not tried as a whole (the hook refuses it here), only its two functions.
- 2026-12-27 18:42 procobol-engineer: the line of 18:18 on what to try on the box: it is `follow.sh <tree>` now, with the tree which ec2.sh prints.
- 2026-12-27 20:57 procobol-engineer: committed as the patch was. check 0 warnings, also with the feature oracle; java sql 362, descriptions, markup, unspecified, the seven cli tests and oracle, oracle_sjis, settings with Oracle green. Not run: the other tests of cobaltite-java (left to the full merge test).

- 2026-12-27 21:43 pm: merged with batch 289, main 3d3c97cf4.

## Result

Patch: C:/Users/lhttjdr/.cobaltite/patches/T0852.patch (20 files, on 07a061646), also uncommitted in the worktree. Not compiled.
- Tests in unit_test.rs: `a_suite_in_java_has_no_performance_file` (the flags which javac and java show) and `every_jvm_is_started_without_a_performance_file` (all sources). Docs: json.md, en, zh, ja (jps and jstat do not list these processes).
- C:/Users/lhttjdr/.cobaltite/ec2/full-merge4.sh: same call as before. It starts itself detached in ~/logs/fm4-<time> (summary.txt, lanes, pid, follow.sh), keeps the five newest, and takes its lock before it writes, so a second start no longer deletes the files of the first. /tmp/fm4 is a link to the last one. Also FM4_WARM=0 takes the lock now.
- box.sh admit: admits the current address while the box runs; older addresses stay admitted until the group is deleted.
- Old copies: ec2/old/full-merge4.sh.before-T0852, ec2/old/box.sh.before-T0852.

Corrected after the review: see the log of 18:25.

### Review of T0852 (2026-12-27 18:21): the patch PASS; full-merge4.sh RETURNED, two points; box.sh admit PASS

By reading; only the verdict lines of full-merge4.sh (198 to 202) were run here, on made-up lane files.

1. **A dead lane is reported green (confirmed by running those lines).** With 4.golden and 5.java empty, 6.compile missing and 7.oracle ending after its check: `fm4_green=yes`. With no file at all of the lanes R, O and M: `fm4_green=yes`. The verdict looks only for exits which are not 0, never for exits which are missing. Only lane A is safe, by its line `binaries ... failed 0`. A full disk or the OOM killer is enough. The old script has the same fault, so it holds for the script used until now. Wanted: green only if each of these is there with 0: check, test_build, test, release_build, golden, nist_java, nist_compile, oracle_check, oracle_build, oracle, mq_check, mq_build, mq (`_exit`); and as many lines in `exits` as binaries_built plus 1 (doctests).
2. **The result does not say of which run and tree it is.** `fm4-latest` changes only once a run has its lock. If the connection is lost during the upload, or ec2.sh stops before the script, follow.sh prints the whole summary of the batch before, with `fm4_green=yes` and exit 0, and nothing in it names a tree. Wanted: the worktree, the tree id (ec2.sh has it in `T`) and the start time as the first line of the summary and next to fm4_green, and follow.sh takes the expected tree or prints it last. The PM compares it before the push.

Small, no condition:
- follow.sh after a box which stopped in the middle: the pid of the file can belong to another process after the start, then `tail --pid` waits for that one, and its connection keeps the box from its idle stop. Compare the boot (`/proc/sys/kernel/random/boot_id`) too.
- With FM4_WARM=0 the test builds in the folder which a second `ec2.sh merge-...` of the same name overwrites before the lock is asked.
- Ending the local command no longer ends the test: say in the head how to stop it (`kill -- -$(cat ~/logs/fm4-latest/pid)`).

In order:
- Detached: setsid, nohup, output and input off the connection; a killed run has no fm4_green, and follow.sh then says so and exits 1. A second start leaves the first alone. The idle check of the box sees cargo of the lanes, so it does not stop the box while they run.
- `box.sh admit`: only TCP port 22, only the current address as /32, checked to be an IPv4 address, errors are shown. It removes nothing: addresses of before stay admitted until `destroy`, as with `up`; SSH needs the key.
- For users: `java --classes` and `test --java` differ only by the option; it changes no class and no output of a program. jps and jstat do not list the processes, which json.md says in three languages.
- All 63 starts of java and javac in apps and crates have the option (looked for by a script, the rest read). The source test looks 400 characters ahead, so an option of the next start can hide a missing one; good enough.

Same faults elsewhere:
- full-merge4.sh.bak and the old copy: point 1, as above.
- `authorize` in box.sh (`up`) hides every error, also an address which is not known; the box then starts and costs money but cannot be reached. Use the checks of `admit`.
- tools/golden and tools/golden-cobol start java without the option. They write golden files from its output, one at a time, so the risk is small.

## Review

### Second look at T0852 (2026-12-27 18:37): the patch PASS, box.sh PASS, ec2.sh PASS; full-merge4.sh RETURNED, three points

The verdict was run here on made-up lane files, `box.sh up` with stand-ins for aws and curl. No AWS call, nothing on the box.

1. **follow.sh ends at once while the test runs (from the notes of diffutils, not tried on Ubuntu).** `cmp -s $L/boot /proc/sys/kernel/random/boot_id`: before the correction listed in the diffutils NEWS, `cmp -s` takes a file of /proc as different, because the kernel gives its size as 0. Ubuntu 24.04 has 3.10, without it; the cmp 3.12 of this workstation has it. So follow.sh, also the call at the end of full-merge4.sh, prints the first lines and "the test ended without a result" and exits 1, while the test goes on. Wanted: `[ "$(cat $L/boot)" = "$(cat /proc/sys/kernel/random/boot_id)" ]`.
2. **Still green with tests of a binary missing (confirmed by a run).** Three binaries with exit 0 of which two printed no `test result`: `fm4_green=yes`. A test whose code calls exit(0) does that. The count of `binaries N` is compared with nothing. Wanted: each file in out/ has a `test result` line, else name it. In the same place: only the exit of cargo is taken from the pipe which writes bins.tsv, not that of jq; if jq fails late (disk full), the list is short and the counts still agree. Take both.
3. **Still green for a tree which was not tested, in one case (by reading).** With COBALTITE_WRITE_OVERVIEW=1 the regenerated pages are tested, but the verdict names the uploaded tree. If the pages changed and are not committed, the comparison of the tree passes and the push has the old pages. Wanted: if a page changed, the run is named so next to the verdict (`tree=<id>+overview`), so that follow.sh and the comparison do not take it for that tree.

Closed:
- Each lane file missing, a binary without exit, no `exits`, no tree: `no`, with the name of what is missing.
- follow.sh of another tree shows no result and exits 2.
- ec2.sh: only a line on stderr and two variables more. win.sh, its only caller among the scripts, does not read either; r.sh is called by it and is unchanged.
- `box.sh up`: with no address, or a refusal of AWS, exit 1 and no start-instances or run-instances, for the kept box and for a new one; "is there already" goes on.
- The scripts in tools/ which start java have the option, and the test looks at them.

### Commit f266ee833 against the reviewed patch (2026-12-27 21:01): PASS

The commit is the reviewed patch, without any difference (compared as trees).

## Notes for others
- PM: the skills ec2 and ec2-round do not name `box.sh admit` and `follow.sh` yet; T0749 can be closed with this task.
