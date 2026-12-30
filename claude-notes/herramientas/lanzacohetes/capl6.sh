export BIN=$S/torres/cap2
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
D=$S/esc/levels/default
YO=-14,10,40 f cons1 "$P;3 foto a;3.1 fin" --plantilla $D/mapa6.txt & YO=-20,10,10 f cons2 "$P;2.2 raton 0 60;3 foto a;3.1 fin" --plantilla $D/mapa6.txt & wait
