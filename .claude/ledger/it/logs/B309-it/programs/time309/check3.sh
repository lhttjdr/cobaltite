set -e; W=$HOME/t; git worktree prune
for v in 307:526ab1dd0a 308:b6f2691c66 309:$(git rev-parse HEAD); do n=${v%%:*}; rm -rf $W/w$n $W/o$n; git worktree prune; git worktree add -q --detach $W/w$n ${v#*:}; done
build() { (cd $W/w$1 && CARGO_TARGET_DIR=$W/o$1 cargo build --locked -p cobaltite-cli 2>&1 | grep -E '^error|Finished'); mkdir -p /tmp/c$1; cp $W/o$1/debug/cobaltite /tmp/c$1/; }
for n in 307 308 309; do build $n; git -C $W/w$n log --oneline -1; done
for i in $(seq 1 180); do [ $(cut -d. -f1 /proc/loadavg) -lt 2 ] && break; sleep 5; done; echo "begin load $(cat /proc/loadavg)"
python3 -B - <<'P'
import os, resource, statistics, subprocess
b = "".join(f"           MOVE {i%10} TO N{i%500}\n           IF N{i%500} = {i%7} ADD 1 TO N{(i+1)%500} END-IF\n           DISPLAY \"LINE {i}\" N{i%500}.\n" for i in range(15000))
w = "".join(f"       01 N{i} PIC 9.\n" for i in range(500))
open("/tmp/big309.cbl", "w").write("       PROGRAM-ID. BIG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n" + w + "       PROCEDURE DIVISION.\n" + b + "           STOP RUN.\n")
V = ["307", "308", "309"]; t = {v: [] for v in V}; out = {}
def one(v):
    a = resource.getrusage(resource.RUSAGE_CHILDREN)
    p = subprocess.run([f"/tmp/c{v}/cobaltite", "check", "/tmp/big309.cbl", "--dialect", "MF"], capture_output=True)
    z = resource.getrusage(resource.RUSAGE_CHILDREN); out.setdefault(v, set()).add((p.returncode, p.stdout, p.stderr))
    return z.ru_utime + z.ru_stime - a.ru_utime - a.ru_stime
for v in V: one(v)
for r in range(9):
    k = r % 3
    for v in V[k:] + V[:k]: t[v].append(one(v))
    print(f"round {r+1}: " + " ".join(f"{v} {t[v][-1]:.3f}" for v in V) + f"  load {os.getloadavg()[0]:.1f}", flush=True)
m = {v: statistics.median(t[v]) for v in V}
print("median " + " ".join(f"{v} {m[v]:.3f}" for v in V), f"309 against 308 {100*(m['309']/m['308']-1):+.1f} %, against 307 {100*(m['309']/m['307']-1):+.1f} %, 308 against 307 {100*(m['308']/m['307']-1):+.1f} %")
print("same output of 308 and 309:", out["308"] == out["309"])
P
rm -rf /tmp/c307 /tmp/c308 /tmp/c309 /tmp/big309.cbl; for n in 307 308 309; do rm -rf $W/o$n; git worktree remove --force $W/w$n; done
