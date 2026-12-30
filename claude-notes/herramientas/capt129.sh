# capt129.sh: lo que cambia en la v1.29.0 además de capt128.sh y capf4.sh
S=/tmp/claude-1000/s/079682529310/scratchpad; cd $S; D=$S/esc/levels/default; M=$D/mapa1.txt; P="2 en 332 576 0;2.05 en 332 576 1;2.12 en 332 576 0"
f() { n=$1; shift; timeout 50 bash $S/foto.sh g_$n "$@" --idioma ${ID:-Inglés} 2>&1 | grep -i "panic\|error" | grep -v ultrawing.dat; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
f setup-alrededor "$(clics c:794:576 c:148:398 m:450:80 f:a)" &
ID=Español f idioma "$(clics c:794:576 c:148:358 m:1000:400 f:a)" &
wait
f series "$(clics c:486:576 m:1000:600 f:a)" &
YO=0,6,0 PARADA=1 QUIETOS=1 LENTOS=1 ESCENA="heli:Cobra 1.2 6.8 5 20;caza:Tenaza -1.3 6.7 5 20" f ralentizador "$P;2.4 tecla E 1;2.45 tecla E 0;2.6 derecho 1;2.7 derecho 0;3 foto a;3.1 fin" --plantilla $M --armas-avanzadas 1 &
wait
export PARADA=1 QUIETOS=1 NIVEL=0 SINMARCA=1 SINNAVE=1 ESCENA=""
RETRATO="145,-28,215,0,0,95" f cubierta "$P;3 foto a;3.1 fin" &
RETRATO="148,-5,75,0,-14,8" f turbina "$P;3 foto a;3.1 fin" &
wait
