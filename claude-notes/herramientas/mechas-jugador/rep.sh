# rep.sh BIN NOMBRE TEST VECES HILOS [segundos]: repite una prueba suelta y cuenta
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; D=$S/d1; mkdir -p $D; find $D -name "$2[0-9]*.txt" -delete
t0=$(date +%s); seq $4 | nice timeout ${6:-90} xargs -P $5 -I{} sh -c "$1 $3 --test-threads=1 --nocapture > $D/$2{}.txt 2>&1"
echo "$2: $(grep -l 'test result: ok' $D/$2[0-9]*.txt | wc -l) ok, $(grep -l 'test result: FAILED' $D/$2[0-9]*.txt | wc -l) mal, $(( $(date +%s)-t0 )) s"
