export BIN=$S/torres/cap2; unset PARADA TODOS ESCENA
bash $S/capt130.sh portada & bash $S/capt130.sh series & wait
bash $S/capt130.sh cubierta & bash $S/capt130.sh turbina & wait
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' $S/menus.sh); unset PARADA TODOS ESCENA
f setup "$(clics c:794:576 c:148:448 c:148:285 m:1000:560 f:a)" & f setup-armas "$(clics c:794:576 c:148:540 c:605:76 m:1000:560 f:a)" & wait
f setup-torre "$(clics c:794:576 c:148:540 f:a c:148:490 f:b)" & f escudo "$P;2.5 foto a;2.6 fin" --plantilla $M & wait
export PARADA=1 TODOS=1 ESCENA=""
YO=0,14.5,14 f construcciones "$P;2.2 raton 0 150;3 foto a;3.1 fin" --plantilla $S/esc/levels/default/mapa6.txt &
JUNTO=mecha,1,3.5,6,-0.5 f fmecha "$P;3 foto a;3.6 foto b;4 fin" --plantilla $M & wait
