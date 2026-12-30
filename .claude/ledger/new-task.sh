#!/usr/bin/env bash
# new-task.sh <id> <slug> <priority> <size> <hours> "<depends, comma>" "<short, zh>" "<title>" "<brief>"   creates a task file; refuses a used id
set -eu; cd "$(dirname "$0")"
ls tasks/$1-* tasks/done/$1-* >/dev/null 2>&1 && { echo "$1 is used"; exit 1; }
cat > "tasks/$1-$2.md" <<E
---
id: $1
title: "$8"
short: "$7"
state: open
priority: $3
size: $4
estimate_h: $5
depends: [$6]
claims: []
progress: 0
updated: $(date '+%F %H:%M')
---

## Brief

$9
E
echo "tasks/$1-$2.md"
