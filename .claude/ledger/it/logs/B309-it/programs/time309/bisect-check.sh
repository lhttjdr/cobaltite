S=$PWD; W=$HOME/t; command -v valgrind > /dev/null || { sudo -n apt-get update -q > /dev/null 2>&1; sudo -n DEBIAN_FRONTEND=noninteractive apt-get install -y -q valgrind > /tmp/vg.log 2>&1; }; command -v valgrind || { tail -3 /tmp/vg.log; exit 1; }
python3 - <<'P'
b = "".join(f"           MOVE {i%10} TO N{i%500}\n           IF N{i%500} = {i%7} ADD 1 TO N{(i+1)%500} END-IF\n           DISPLAY \"LINE {i}\" N{i%500}.\n" for i in range(3000))
w = "".join(f"       01 N{i} PIC 9.\n" for i in range(500))
open("/tmp/mid.cbl", "w").write("       PROGRAM-ID. BIG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n" + w + "       PROCEDURE DIVISION.\n" + b + "           STOP RUN.\n")
P
git worktree prune
for v in 01:526ab1dd0a 02:b6f2691c66 03:a7a6a3fab5 04:88bceb1b8a 05:fe42fcdb49 06:0a86b7730b 07:1433704a5f 08:1ebe5d60ae; do n=${v%%:*}
  rm -rf $W/w$n; git worktree add -q --detach $W/w$n ${v#*:} && (cd $W/w$n && CARGO_TARGET_DIR=$W/o$n cargo build --locked -p cobaltite-cli 2>&1 | grep -E '^(error|warning)|Finished') && cp $W/o$n/debug/cobaltite /tmp/cob$n && rm -rf $W/o$n && git worktree remove --force $W/w$n; done
one() { n=$1; valgrind --tool=callgrind --callgrind-out-file=/tmp/cg.$n /tmp/cob$n check /tmp/mid.cbl --dialect MF > /tmp/out.$n 2> /tmp/err.$n; echo "$n $(grep Collected /tmp/err.$n | sed 's/.*: //')"; }
export -f one; printf '%s\n' 01 02 03 04 05 06 07 08 | xargs -P 8 -I{} bash -c 'one {}' | sort
for n in 02 08; do callgrind_annotate --threshold=95 /tmp/cg.$n | grep -E '^ *[0-9,]+ \(' | sed 's/\[[^]]*\]//' | head -45 > /tmp/an.$n; echo "== top $n"; cut -c1-170 /tmp/an.$n; done
