. /tmp/claude-1000/s/079682529310/scratchpad/capf.sh
unset PARADA
r() { echo "== $1"; shift; RITMO=1 timeout 30 bash $S/foto.sh g_r "$P;2.3 tecla W 1;$G;12 fin" "$@" 2>&1 | grep "ms ritmo"; }
G="3 raton 200 0;5 raton 200 0"
YO=0,14,40 r "cubierta, sin vuelo libre" --plantilla $M --vuelo-libre 0 --godMode 1
YO=0,14,40 r "cubierta, con vuelo libre" --plantilla $M --godMode 1
YO=-80,-20,20 r "costado" --plantilla $M --godMode 1
G="2.3 raton 0 -200"; YO=0,-60,20 r "panza" --plantilla $M --godMode 1
