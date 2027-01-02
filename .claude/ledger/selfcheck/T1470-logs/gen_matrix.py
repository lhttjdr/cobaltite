#!/usr/bin/env python3
"""Writes selfcheck/T1470-matrix.tsv from the T1470 rule model's cases (PQ-001..PQ-077).

First line names the dimensions; every other line is one combination and the last column
has the PQ row ids which answer it, or `none: <why>`."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rule_model  # noqa: E402

OUT = os.path.join(HERE, "..", "T1470-matrix.tsv")

HEAD = ("# dimensions: job(kind x size) | state | machines_budget | owner | where | way | answer\n"
        + "\t".join(["job", "state", "machines_budget", "owner", "where", "way", "answer"]) + "\n")

ROWS = [
    # --- submit form x size -------------------------------------------------
    ("run 8", "queued", "none up, spend 10 < 40", "task owner", "POST /api/jobs", "model", "PQ-018"),
    ("run 16", "queued", "none up, spend 10 < 40", "task owner", "POST /api/jobs", "model", "PQ-018"),
    ("run 32", "refused", "any", "any", "POST /api/jobs", "model", "PQ-002"),
    ("run 12 (other size)", "refused", "any", "any", "POST /api/jobs", "model", "PQ-001"),
    ("run size omitted", "refused", "any", "any", "POST /api/jobs", "model", "PQ-001"),
    ("seed 16 default", "queued", "none up", "task owner", "POST /api/jobs", "model", "PQ-018, PQ-021"),
    ("seed 8", "queued", "none up", "task owner", "POST /api/jobs", "model", "PQ-018"),
    ("seed 32", "refused", "any", "any", "POST /api/jobs", "model", "PQ-002"),
    ("seed with a command", "accepted, command ignored", "none up", "task owner", "POST /api/jobs", "model", "PQ-021"),
    ("seed without command", "accepted", "none up", "task owner", "POST /api/jobs", "model", "PQ-008, PQ-021"),
    ("seed without commit", "refused", "none up", "any", "POST /api/jobs", "model", "PQ-008"),
    ("delivery 32", "queued", "none up", "delivery owner (b315)", "POST /api/jobs", "model", "PQ-003, PQ-018"),
    ("delivery 16", "refused", "any", "any", "POST /api/jobs", "model", "PQ-003"),
    ("kind unknown", "refused", "any", "any", "POST /api/jobs", "model", "PQ-004"),
    ("kind omitted", "accepted as run, max_minutes 30", "none up", "task owner", "POST /api/jobs", "model", "PQ-075"),
    ("run empty command", "refused", "any", "any", "POST /api/jobs", "model", "PQ-008"),
    ("max_minutes 0 / 181", "refused", "any", "any", "POST /api/jobs", "model", "PQ-005, PQ-006"),
    ("max_minutes omitted", "default 30/45/90", "any", "any", "POST /api/jobs", "model", "PQ-007"),
    ("name with space or slash", "refused", "any", "any", "POST /api/jobs", "model", "PQ-009"),
    ("log path unwritable", "refused before queueing", "any", "any", "POST /api/jobs", "model", "PQ-010"),
    ("logs=<writable> remedy", "queued with that path", "any", "any", "POST /api/jobs", "model", "PQ-010"),
    ("default log tNNNN", "path in ledger T####-logs", "any", "any", "POST /api/jobs", "model", "PQ-022"),
    ("default log not a task", "path ~/.cobaltite/logs/poolq", "any", "any", "POST /api/jobs", "model", "PQ-022"),
    ("second open job same worktree", "refused", "any", "any", "POST /api/jobs", "model", "PQ-011"),
    ("second job after the first ended", "queued", "any", "any", "POST /api/jobs", "model", "PQ-011"),
    ("another worktree name", "queued", "any", "any", "POST /api/jobs", "model", "PQ-011"),
    ("same request again", "same job returned", "any", "any", "POST /api/jobs", "model", "PQ-012"),
    ("same request other payload", "refused", "any", "any", "POST /api/jobs", "model", "PQ-012"),
    ("request bad chars / 65 chars", "refused", "any", "any", "POST /api/jobs", "model", "PQ-013"),
    ("no or wrong pool token", "401", "any", "any", "POST /api/jobs", "read", "PQ-015"),
    ("unknown job id", "404", "any", "any", "GET /api/jobs/999", "model", "PQ-014"),
    # --- lifecycle ------------------------------------------------------------
    ("run 16", "queued -> assigned -> running -> done", "16 machine ready", "task owner", "tick + began + ended", "model", "PQ-024"),
    ("run 16", "failed exit 7", "16 machine ready", "task owner", "ended", "model", "PQ-025"),
    ("run 16 max_minutes 2", "timeout 124", "16 machine ready", "task owner", "worker timeout", "model", "PQ-026"),
    ("run 16", "lost attempt 1 -> requeued head -> done", "machine gone (Spot)", "task owner", "machine_start_lost + tick", "model", "PQ-027"),
    ("run 16", "lost after 3 attempts (75)", "machine gone each attempt", "task owner", "machine_start_lost x3", "model", "PQ-028"),
    ("run 16", "running, worker killed -> requeued", "16 machine ready", "task owner", "sweep", "model", "PQ-029"),
    ("run 16", "assigned, worker dies before began", "16 machine ready", "task owner", "sweep", "model", "PQ-030"),
    ("seed 16", "done", "16 machine ready", "task owner", "tick + ended", "model", "PQ-031"),
    ("delivery 32 x2", "second waits; exclusive place; down after last", "32 machine ready", "delivery", "tick", "model", "PQ-032"),
    # --- machines and budget --------------------------------------------------
    ("run 8", "queued", "32 machine up with free places", "task owner", "tick", "model", "PQ-033"),
    ("run 16", "assigned", "two 16 machines, one busier", "task owner", "tick", "model", "PQ-034"),
    ("run 16", "no job no action", "no machine, no job", "none", "tick", "model", "PQ-035"),
    ("run 16 x2", "next job same tick, no down", "16 lease, job ended", "task owner", "tick", "model", "PQ-036"),
    ("run 16", "down same tick", "lease with no job left", "task owner", "tick", "model", "PQ-037"),
    ("run 16", "End again after 60 s; down_at when it ends", "pool.sh down exit 1", "task owner", "end_result + tick", "model", "PQ-074"),
    ("run 8", "16 lease ends, 8 starts its own", "16 lease + 8 job", "task owner", "tick", "model", "PQ-038"),
    ("run 16", "waits", "spend 40.00 (stop line)", "task owner", "tick", "model", "PQ-045"),
    ("run 16", "starts", "spend 39.99", "task owner", "tick", "model", "PQ-046"),
    ("run 16", "queued, no start", "no report yet today (spend unknown)", "task owner", "POST /api/jobs + tick", "model", "PQ-023"),
    ("run 16", "waits, starts after report", "stale report / no report today", "task owner", "tick + report", "model", "PQ-047, PQ-053, PQ-054"),
    ("run 16", "waits at 7, promised start given", "7 leases full", "task owner", "tick", "model", "PQ-048"),
    ("run 16", "waits, retries after 60 s", "pool.sh up exit 4", "task owner", "start_result + tick", "model", "PQ-049"),
    ("run 16", "waits, retries after 60 s", "pool.sh up exit 3", "task owner", "start_result + tick", "model", "PQ-050"),
    ("run 16", "waits, retries after 60 s", "pool.sh up exit 1 / 2 / 255 / 0 or 5 without a machine id", "task owner", "start_result + tick", "model", "PQ-073"),
    ("run 16", "down at 10 min, new start", "pool.sh up exit 5 / never ready", "task owner", "starting_timeout", "model", "PQ-051"),
    ("run 16", "runs to done", "spent 40.5 while running", "task owner", "tick", "model", "PQ-052"),
    ("run 16", "start at new day", "Tokyo midnight, first report 0.00", "task owner", "tick + report", "model", "PQ-053"),
    # --- owner / fair share ---------------------------------------------------
    ("run 16 alice vs bob", "order bob first", "alice 90 min used", "two members", "ordered_waiting", "model", "PQ-039"),
    ("run 16 alice vs bob", "order bob first", "alice running 20 min", "two members", "ordered_waiting", "model", "PQ-040"),
    ("run 16 alice (r1) vs bob (r2)", "order bob first", "role r1 60 min by carol", "two roles", "ordered_waiting", "model", "PQ-041"),
    ("run 16 alice bob carol", "FIFO by queued_at, then id", "all usage 0", "three members", "ordered_waiting", "model", "PQ-042"),
    ("run 16 requeued", "requeued first", "alice heavier usage, requeued", "two members", "ordered_waiting", "model", "PQ-043"),
    ("run 8 vs run 16", "per class: 16 order alice by FIFO (8-core usage ignored); 8 order bob first", "alice heavy in 8 only", "two classes", "ordered_waiting", "model", "PQ-044"),
    ("run 16 with 16-core usage", "per class: lower 16-core usage first", "alice heavy in 16", "two members", "ordered_waiting", "model", "PQ-039"),
    ("run not a task worktree", "accepted, owner unknown", "none up", "unknown", "POST /api/jobs", "model", "PQ-019"),
    ("run tNNNN worktree", "owner = author + role", "assignments map", "task owner", "POST /api/jobs", "model", "PQ-020"),
    # --- backfill -------------------------------------------------------------
    ("delivery 32 + run 8", "32 starts; 8 does not", "6 machines up (1 slot)", "two owners", "tick", "model", "PQ-055"),
    ("delivery 32 + run 8", "both start", "5 machines up (2 slots)", "two owners", "tick", "model", "PQ-056"),
    ("delivery 32 + run 8", "8 takes existing place; 32 waits", "7 machines up, 8 place free", "two owners", "tick", "model", "PQ-057"),
    ("run 16 head + run 16 short", "short backfills near-end machine", "16 machine 12 min left, 1 slot", "two owners", "tick", "model", "PQ-058"),
    ("delivery 32 backoff + run 8", "8 waits behind 32 (would delay it)", "6 machines up, 32 backoff 55 s", "two owners", "tick", "model", "PQ-059"),
    ("run 16 behind run 16", "1st starts the 7th 16; 2nd waits on it, then shares its places", "6 full 16 machines (1 slot)", "two owners", "tick + ready", "model", "PQ-071"),
    # --- metrics and views ----------------------------------------------------
    ("run 16 x2", "wait median/max", "machine ready", "task owner", "metrics", "model", "PQ-060"),
    ("run 8 / 16 two attempts", "usd per job", "machine ready", "task owner", "metrics", "model", "PQ-061"),
    ("run 16", "busy/idle/ratio of lease", "up +30 down +131", "task owner", "metrics", "model", "PQ-062"),
    ("none", "no POOL line", "empty queue", "none", "pm wake", "model", "PQ-063"),
    ("run 16 waits 16 min", "QUEUE + STOP lines", "spend 40.00", "task owner", "pm wake", "model", "PQ-063"),
    ("any", "table, --json, --state", "any", "any", "pm jobs", "read", "PQ-064"),
    ("any", "queue + busy/idle lines added", "any", "any", "pm machines", "read", "PQ-065"),
    ("any", "unchanged without wait", "empty queue", "none", "pm wake", "read", "PQ-066"),
    ("old pool-run.sh client", "unchanged /api/tests, counts jobs", "any", "any", "POST /api/tests", "read", "PQ-067"),
    ("spool direct run + jobs", "places shared, hand machine kept", "i-16 1 direct run", "any", "tick", "model", "PQ-068"),
    ("clean / POOL_THIS / POOL_FIRST", "unchanged direct path", "machine named", "any", "pool-run.sh", "read", "PQ-069"),
    ("any", "today: no queue exists", "today 2027-01-02", "any", "all", "today", "PQ-070"),
    # --- pool-run.sh interface ------------------------------------------------
    ("run 16", "submit and wait: stderr on change, output streamed, exit code", "machine ready", "task owner", "pool-run.sh", "model", "PQ-077"),
    ("run 16", "10 failed polls in a row: exit 3, job untouched", "service unreachable while waiting", "task owner", "pool-run.sh wait", "model", "PQ-077"),
    ("run 16", "422 -> pool-run: error, exit 2", "service up", "task owner", "pool-run.sh", "read", "PQ-016"),
    ("run 16", "service away -> direct path, spool record", "service down", "task owner", "pool-run.sh", "read", "PQ-017"),
    ("seed 16", "submit seed job, wait", "machine ready", "task owner", "pool-run.sh --seed", "read", "PQ-077, PQ-031"),
    ("run 16 logs unwritable", "pool-run: error with --logs <path>, exit 2; --logs <writable> queued", "service up", "task owner", "pool-run.sh --logs", "read", "PQ-016, PQ-072"),
    ("run --max-minutes / --size forwarded", "options become the job's max_minutes and size", "service up", "task owner", "pool-run.sh options", "model", "PQ-072"),
    ("clean", "direct, not a job", "machine named", "any", "pool-run.sh --clean", "none: --clean is a machine operation, not a job (PQ-069)", "PQ-069"),
    ("run with named machine", "id ignored, warning, queue chooses", "service up", "task owner", "pool-run.sh <id>", "model", "PQ-076"),
    ("run 32 via pool-run.sh", "size forwarded; service refuses 422 with its words, pool-run: error, exit 2", "service up", "any", "pool-run.sh --size 32", "read", "PQ-002, PQ-016, PQ-072"),
    ("worker --work <job>", "began/ended posted, log header/raw/footer", "16 machine ready", "any", "pool-run.sh --work", "read", "PQ-024, PQ-027"),
    ("worker lost (ssh 255, machine gone)", "POST ended lost", "machine gone", "any", "pool-run.sh --work", "model", "PQ-027"),
    # --- what cannot be -----------------------------------------------
    ("run 8 on a 32-core machine", "never", "any", "any", "tick", "none: class separation; a 32 machine takes only delivery jobs (PQ-033)", "PQ-033"),
    ("two queue jobs on a 32-core machine", "never", "any", "any", "tick", "none: a delivery job takes the 32-core machine alone; places(32)=5 is the old /api/tests path only (PQ-032, PQ-067)", "PQ-032"),
    ("32-core job type run", "never accepted", "any", "any", "POST /api/jobs", "none: refused at submit (PQ-002)", "PQ-002"),
    ("two jobs same worktree open", "never", "any", "any", "POST /api/jobs", "none: refused (PQ-011)", "PQ-011"),
    ("idle lease machine while fitting job waits", "never", "any", "any", "tick", "none: same-tick assignment (PQ-036)", "PQ-036"),
    ("hold/drain/dispatcher", "unchanged", "any", "any", "tick", "none: reserved file rules reused from 6.3, not changed by the queue (PQ-033 eligibility)", "PQ-033"),
    ("pool-merge.sh as delivery job", "not yet", "any", "delivery", "pool-merge.sh", "none: pool-merge.sh keeps its own machines; kind delivery is API-level in this design (design Known limits)", "PQ-032"),
]


def main():
    rule_model.main()  # checks the cases still pass; its output goes to stdout of whoever runs this
    with open(OUT, "w") as f:
        f.write(HEAD)
        for row in ROWS:
            if len(row) != 7 or not row[6].strip():
                raise SystemExit(f"bad matrix row: {row}")
            f.write("\t".join(row) + "\n")
    print(f"wrote {OUT}: {len(ROWS)} rows", file=sys.stderr)


if __name__ == "__main__":
    main()
