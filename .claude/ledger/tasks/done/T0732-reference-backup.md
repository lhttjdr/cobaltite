---
id: T0732
title: Backup of reference/: 2.7 GB of manuals exist only on this disk
state: merged
priority: high
owner: pm
size: S
estimate_h: 0.5
actual_min: 0
progress: 100
depends: []
---

## Brief

98,563 files, 2 of them in git. Every claim rests on them, and some pages came from mirrors that no longer answer. Needs the user: where to (private S3 bucket, about $0.07 a month, or an external disk). Not into the public repository. Then: one archive, its hash, a restore test, and the step in the evidence-search skill for new pages.

## Time

## Log

- 2026-12-26 18:40 pm: created.

## Result
- 2026-12-26 18:49 pm: the user chose S3, plain files (aws s3 sync), local copy stays. Bucket name in C:/Users/lhttjdr/.cobaltite/reference-bucket; upload running, then count, size and a sample restore. The development machine moves to AWS later.
- 2026-12-26 20:23 pm: backup complete: number and bytes of files equal on both sides (98,641 files, 2,651,239,043 bytes); 60 random files (each under 20 MB) restored and equal byte for byte. New pages: sync after each batch.
