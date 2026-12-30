S=/tmp/claude-1000/s/079682529310/scratchpad; cd $S; M=$S/esc/levels/default/mapa1.txt
P="2 en 332 576 0;2.05 en 332 576 1;2.12 en 332 576 0"
f() { n=$1; shift; timeout 30 bash $S/foto.sh g_$n "$@" 2>&1 | grep -i "panic\|error" | grep -v ultrawing.dat; }
export PARADA=1 ESCENA="" TODOS=1
