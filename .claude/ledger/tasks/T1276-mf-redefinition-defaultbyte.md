---
id: T1276
title: "Micro Focus, level 01 with a longer redefinition: run has X'00' behind the first description where DEFAULTBYTE asks for spaces"
short: "Micro Focus：较长的重定义尾部填成 X"00" 而不是空格"
state: todo
priority: high
size: S
estimate_h: 1.5
depends: [T1257]
claims: []
progress: 0
updated: 2026-12-30 20:01
---

## Brief

SHS-150 in design/shared-storage.md (t1257-java edba63e37). run gives X'00', compiled only read. Which bytes does the page name for storage behind the first description?
