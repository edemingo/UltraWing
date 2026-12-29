# quince.sh: compila las pruebas y las pasa 15 veces, en una copia con los trucos a 0
S=/tmp/claude-1000/s/079682529310/scratchpad; U=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing
mkdir -p $S/limpia; rsync -a --delete --exclude target --exclude dist --exclude RecursosExternos --exclude .git --exclude '*.dat*' $U/ $S/limpia/
sed -i -E 's/^(godMode|AllWeapons|noReload) *=.*/\1 = 0/' $S/limpia/ultrawing.conf
cd $S/limpia; b=$(sh $S/c.sh test --lib --no-run 2>&1 | grep -oE '/[^ )]*/deps/ultrawing-[0-9a-f]+'); cp $b $S/pruebas
seq 15 | nice -n 19 taskset -c 8-15 xargs -P 2 -I{} sh -c "$S/pruebas 2>/dev/null | grep -E 'test result|FAILED'" | sort | uniq -c | cut -c1-90
