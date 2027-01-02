#!/usr/bin/env python3
"""Writes selfcheck/T1470-cases.tsv from the rule model's cases and their results."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rule_model  # noqa: E402

OUT = os.path.join(HERE, "..", "T1470-cases.tsv")
CORE = "tools/pm/core/tests/jobs.rs::"
SRV = "tools/pm/server/tests/jobs.rs::"
SH = "tools/dev/pool_run_test.py::"
CLI = "tools/pm/cli/tests/jobs.rs::"
T = {
    "submit_refusals": [1, 2, 3, 4, 5, 6, 8, 9, 10, 13],
    "one_open_job_per_worktree": [11],
    "same_request_returns_same_job": [12],
    "unknown_job_is_404": [14],
    "pool_token_is_required": [15],
    "refusal_exit_2": [16],
    "service_away_direct": [17],
    "submit_valid_variants": [18, 23],
    "owner_resolution": [19, 20],
    "seed_job": [21, 31],
    "default_logs": [22],
    "lifecycle_done": [24],
    "failed_exit_code": [25],
    "timeout_124": [26],
    "spot_loss_requeued": [27],
    "three_losses_lost": [28],
    "worker_gone_sweep": [29, 30],
    "delivery_exclusive": [32],
    "class_separation": [33],
    "bin_packing": [34],
    "start_only_when_waiting": [35],
    "no_idle_while_fitting": [36],
    "scale_to_zero": [37],
    "other_class_not_kept": [38],
    "fair_share_member": [39, 40],
    "fair_share_role": [41],
    "fifo_order": [42],
    "requeued_head": [43],
    "fair_share_per_class": [44],
    "stop_line": [45],
    "below_stop_line": [46],
    "spend_unknown": [47],
    "seven_machines_cap": [48],
    "start_exit4_backoff": [49],
    "start_exit3_backoff": [50],
    "start_exit5_not_ready": [51],
    "stop_line_keeps_running": [52],
    "midnight_resets": [53, 54],
    "backfill_last_slot": [55],
    "backfill_two_slots": [56],
    "backfill_existing_place": [57],
    "backfill_near_end": [58],
    "backfill_delayed_head": [59],
    "metrics_wait": [60],
    "metrics_usd": [61],
    "metrics_idle_ratio": [62],
    "wake_lines": [63],
    "jobs_table": [64],
    "machines_queue_metrics": [65],
    "wake_pool_lines": [66],
    "old_tests_path_counts_jobs": [67],
    "direct_runs_share_places": [68],
    "clean_and_direct_unchanged": [69],
    "second_run16_rides_start": [71],
    "script_refusal_forms": [72],
    "start_other_exits_backoff": [73],
    "down_failed_retry": [74],
    "kind_default_and_attempts": [75],
    "script_named_warning": [76],
    "submit_and_wait": [77],
}


def evidence(n):
    if n in (64, 65, 66):
        return CLI + [k for k, v in T.items() if n in v][0]
    if n in (14, 15, 67):
        return SRV + [k for k, v in T.items() if n in v][0]
    if n in (16, 17, 69, 72, 76, 77):
        return SH + {"16": "refusal_exit_2", "17": "service_away_direct", "69": "Records", "72": "script_refusal_forms",
                     "76": "script_named_warning", "77": "submit_and_wait"}[str(n)]
    if n == 70:
        return "selfcheck/T1470-logs/today.log"
    if n == 15:
        return SRV + "pool_token_is_required"
    key = next((k for k, v in T.items() if n in v), None)
    if key is None:
        return "selfcheck/T1470-logs/rule_model.py"
    return CORE + key


def main():
    rows = []
    seen = {}
    for cid, desc, fn in rule_model.CASES:
        n = int(cid.split("-")[1])
        try:
            result = fn()
        except Exception as e:  # noqa: BLE001
            result = f"FAIL {e}"
        seen[n] = 1
        note = "model" if not result.startswith("READ: ") else "read"
        expected = result[6:] if result.startswith("READ: ") else result
        rows.append((cid, desc, f"model case {cid}", expected, f"{note}; {evidence(n)}"))
    missing = [n for n in range(1, 78) if n not in seen]
    if missing:
        raise SystemExit(f"no case for {missing}")
    with open(OUT, "w") as f:
        f.write("# T1470-1 cases: the pool job queue (tools/pm/DESIGN.md 6.7 planned). Format: id, case, input, expected, evidence.\n")
        f.write("# The rule model is selfcheck/T1470-logs/poolq.py + rule_model.py; the log selfcheck/T1470-logs/rule-against-rows.log.\n")
        f.write("# Task kind: tool (tools/pm, tools/dev/pool-run.sh). No COBOL statement, dialect, run/compiled/Java/check/lint/graph applies.\n")
        for r in rows:
            f.write("\t".join(x.replace("\t", " ").replace("\n", " ") for x in r) + "\n")
    print(f"wrote {OUT}: {len(rows)} rows", file=sys.stderr)


if __name__ == "__main__":
    main()
