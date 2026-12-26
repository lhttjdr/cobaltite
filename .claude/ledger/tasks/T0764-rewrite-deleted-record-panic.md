---
id: T0764
title: A sequential REWRITE or DELETE of a record that another description of the file deleted after the READ crashes run; Java is wrong too
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: [T0666]
---

## Brief

Found in T0666 (tasks/T0666-mf-shared-record-store-locks.md), a defect of main. A crash is a wrong result. Status by the manuals per dialect; GnuCOBOL measured with cobc (on Linux; on Windows the second OPEN I-O gives 61). Run, compiled and Java.

## Time

## Log

- 2026-12-26 20:32 pm: created from the report of T0666.
