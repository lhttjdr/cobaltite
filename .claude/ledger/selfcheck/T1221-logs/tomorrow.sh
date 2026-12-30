# One run in the pool, on a machine alone if possible (the last command takes long):
#   tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1221-jacoco "$(cat <this file>)" > <log>
[ -e $HOME/jacoco/lib/jacococli.jar ] || export JACOCO_LIB=$HOME/ref/jacoco; echo "JACOCO_LIB=$JACOCO_LIB"
cargo test --locked --no-fail-fast -p cobaltite-cli --bin cobaltite jacoco_lines:: -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-java --test record -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-cli --test jacoco --test coverage -- --nocapture
cargo test --locked --no-fail-fast -p cobaltite-cli --test unit_test --test help --test written_files --test java_names -- --nocapture
# What the changed runtime and the lowering reach
cargo test --locked --no-fail-fast -p cobaltite-java --test programs --test micro_focus --test gnucobol --test descriptions --test markup --test sql --test random --test hexadecimal
cargo test --locked --no-fail-fast -p cobaltite-ir --lib
cargo test --locked --no-fail-fast -p cobaltite-interp --test coverage --test programs
# docs/ai/ai-loop.md: the drill, for the numbers of the page (the jars by the names which it looks for)
cargo build --locked -p cobaltite-cli -p cobaltite-native
J=${JACOCO_LIB:-$HOME/jacoco/lib}; mkdir -p $HOME/t/jars && cp $J/jacocoagent.jar $HOME/t/jars/org.jacoco.agent-0.8.13-runtime.jar && cp $J/jacococli.jar $HOME/t/jars/org.jacoco.cli-0.8.13-nodeps.jar
python3 tools/ai-loop/drill.py --binary ${CARGO_TARGET_DIR:-$HOME/t}/debug/cobaltite --jacoco $HOME/t/jars --no-arcadedb --work $HOME/t/ai-loop-drill --report $HOME/t/ai-loop-report && python3 -c "
import json,os
r=json.load(open(os.path.expanduser('~/t/ai-loop-report/report.json')))
def show(x,path=''):
    if isinstance(x,dict):
        for k,v in x.items():
            if k in ('java_coverage','java_batch'): print(path,k,json.dumps(v)[:6000])
            else: show(v,path+'/'+str(k))
    elif isinstance(x,list):
        for i,v in enumerate(x): show(v,path+'/'+str(i))
show(r)"
# The sweep: a part first, then all once (COV-132)
cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways coverage_of_java -- --nocapture
COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways coverage_of_java -- --nocapture
