---
id: T0852
title: Tests start the JVM with -XX:-UsePerfData, and the full merge test survives a lost connection
state: planned
priority: medium
owner: java-engineer
size: XS
estimate_h: 0.2
actual_min: 0
progress: 0
depends: []
claims: [java helpers of the tests, full-merge4.sh]
commits: []
---

## Brief

Full test of batch 288: one of 362 java sql tests failed, as the JVM printed "[warning][perf,memops] Cannot use file /tmp/hsperfdata_ubuntu/<pid> because it is locked by another process" to standard output (many JVMs, reused process ids). Give -XX:-UsePerfData wherever tests start java. If `cobaltite run/test --java` starts a JVM for the user, it has the same risk: do it there too.
Second: full-merge4.sh (C:/Users/lhttjdr/.cobaltite/ec2) depends on the SSH connection; start its lanes detached on the box, with a summary file there, so that a lost connection (router restarted 2026-12-27 17:20) loses nothing; `box.sh` gets a command which admits the current address while the box runs.

## Log

- 2026-12-27 17:38 pm: created.
