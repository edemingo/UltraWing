# repite.sh FILTRO VECES: una prueba muchas veces con el binario ya hecho
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
seq $2 | timeout 55 taskset -c 8-15 nice xargs -P 8 -I{} sh -c "$S/pruebas $1 2>&1 | grep -E 'panicked|test result' -A1 | grep -v RUST | tr '\n' ' '; echo" > $S/rep.txt; echo "ok $(grep -c '1 passed' $S/rep.txt) mal $(grep -c FAILED $S/rep.txt)"; grep FAILED $S/rep.txt | sed 's/.*src/src/;s/test result.*//' | sort | uniq -c
