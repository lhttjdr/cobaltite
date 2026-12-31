---
id: T0771
title: The platform and the folder of the build settable in cobaltite.toml and on the command line
state: todo
priority: medium
owner: runtime-engineer
size: S
estimate_h: 1.2
progress: 0
depends: [T0761, T0768]
claims: []
commits: []
kind: code
phases: [study, design, code, unit]
---

## Brief

Since T0761 many Micro Focus projects must name the platform. Today that needs a rule file with extends and platform. Wanted: `platform = "unix"` under [source] and [[override]], and `--platform unix`; the most specific wins, a contradiction with a rule file is an error. Then shorten docs/using/copybooks.md (en, zh, ja) and the message about the unknown platform.

Third: when a copybook is missing and a file with the same name in other letters is there (COPY CUSTREC. with custrec.cpy), the message names that file and the remedy; today only a lower-case word gets a hint.

Second setting: the folder the compiler was started in (project and command line). COPY "SUB/BOOK" is relative to it (cycomp of Object COBOL 4.1 on); today a user whose build runs in another folder must start Cobaltite there without a project. Per program with [[override]]; also look which other relative names (ASSIGN literals, COBCPY entries, directives files) depend on it.

## Time

## Log

- 2026-12-26 21:08 pm: created while reading the guide of T0768.

## Result

## Notes for others
