# todas.sh VECES [filtro]
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
B=$(ls -t $S/tultra/debug/deps/ultrawing-* | grep -v '\.d$' | head -1); cp $B $S/pruebas
seq $1 | nice -n 19 taskset -c 8-15 timeout 110 xargs -P 4 -I{} sh -c "$S/pruebas $2 --test-threads=2 > $S/sal{}.txt 2>&1"
for i in $(seq $1); do grep -E "FAILED|panicked|test result" -A3 $S/sal$i.txt | grep -v "^--\|\.\.\. ok\|^$\|RUST_BACK"; done
