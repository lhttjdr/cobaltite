cd "$1" || exit 1; B=$HOME/t/debug/cobaltite; NL="--clang $(command -v clang) --native-lib $HOME/t/debug/libcobaltite_native.a --optimize 0"
KIT=$HOME/t/dz/kit; mkdir -p $KIT
F() { grep -v "^What the program does may depend\|^warning\|^Note:" | head -6 | cut -c1-300 | tr '\n' '|'; }
one() { f=$1; n=${f%.cbl}; o="--dialect mf --format free"; mkdir -p w_$n; cd w_$n
 { echo "$n	run	$(timeout 60 $B run $o ../$f 2>&1 </dev/null | F)"
 if timeout 200 $B compile $o $NL -o ./$n.bin ../$f >$n.err 2>&1; then echo "$n	compiled	$(timeout 30 ./$n.bin 2>&1 </dev/null | F)"; else echo "$n	compiled	$(F < $n.err)"; fi
 echo "$n	check	$($B check --json --for run,compile $o ../$f 2>&1 | grep -oE '"id": ?"check[^"]*"' | sort -u | tr '\n' ' ')"
 if $B java $o ../$f -o j > j.err 2>&1; then javac -nowarn -encoding UTF-8 -d jc j/*.java > jc.err 2>&1 && m=$(grep -l 'static void main(' j/*.java | grep -iE 'MAIN' | head -1) && echo "$n	java	$(timeout 60 java -cp jc $(basename $m .java) 2>&1 </dev/null | F)" || echo "$n	java	javac: $(head -2 jc.err | tr '\n' ' ' | cut -c1-200)"; else echo "$n	java	$(F < j.err)"; fi; } > ../$n.out 2>&1; cd ..; rm -rf w_$n; }
export -f one F; export B NL; ls *.cbl | xargs -P 14 -I{} bash -c 'one {}'; cat *.out
