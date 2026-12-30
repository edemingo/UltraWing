export BIN=$S/torres/cap2
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' $S/menus.sh)
D=$S/esc/levels/default; E="c:794:576 c:148:448 c:148:285"
i=""; for t in 3.6 3.8 4.0 4.2 4.4; do i="$i$t foto $t;"; done
SINNAVE=1 SINMARCA=1 YO=-24,3,20 CAM=6.2,4.4,33,-0.6,1.2,40.4,40 f coh "$P;${i}5 fin" --plantilla $M & YO=-25,2.2,24 f cohs "$P;${i}5 fin" --plantilla $M & wait
YO=0,-54,75 f fpanza "$P;3 foto a;3.2 fin" --plantilla $M & YO=-66,-6,40 f fcostado "$P;3 foto a;3.1 fin" --plantilla $M & wait
YO=-30,-22,60 f ftridente "$P;3 foto a;3.1 fin" --nave-capital Tridente --plantilla $M & bash $S/capt130.sh fmecha & wait
bash $S/capt130.sh fpunto & YO=-16,9,44 f cons1 "$P;3 foto a;3.1 fin" --plantilla $D/mapa6.txt & wait
unset PARADA TODOS ESCENA
f setup "$(clics $E c:170:389 m:1000:560 f:a)" & f setup-armas "$(clics $E c:605:76 m:1000:560 f:a)" & wait
f setc "$(clics $E c:170:519 c:605:76 m:1000:560 f:a)" & f setd "$(clics c:794:576 c:148:498 c:170:389 m:1000:560 f:a)" & wait
