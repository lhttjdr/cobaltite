/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh ${2:-any} /home/demo/Workspaces/koopa-rs-t1314 '
until [ -e /run/oracle-ready ]; do sleep 2; done
export COBALTITE_ORACLE_SUITES=oracle
for t in with_the_database_and_with_the_answers in_java_with_the_database; do COBALTITE_CASES=groupvalues,groupvarchar,method4for,hostgroups bash tools/oracle-test.sh $t 2>&1; done
export COBALTITE_ORACLE_JA16SJIS=start
bash tools/oracle-test.sh a_text_bind_of_a_block_has 2>&1
bash tools/oracle-test.sh a_raw_in_a_block 2>&1
' > $1 2>&1
