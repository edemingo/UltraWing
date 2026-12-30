export BIN=$S/torres/cap2
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' $S/menus.sh); unset PARADA TODOS ESCENA
E="c:794:576 c:148:448 c:148:285"
f portada "2 foto a;2.2 fin" & f setup "$(clics $E c:170:389 m:1000:560 f:a)" & wait
f setup-armas "$(clics $E c:605:76 m:1000:560 f:a)" & f setup-torre "$(clics $E c:170:484 m:1000:600 f:a)" & wait
export PARADA=1 TODOS=1 ESCENA=""
D=$S/esc/levels/default
YO=-16,9,44 f cons1 "$P;3 foto a;3.1 fin" --plantilla $D/mapa6.txt & YO=-20,10,10 f cons2 "$P;2.2 raton 0 60;3 foto a;3.1 fin" --plantilla $D/mapa6.txt & wait
