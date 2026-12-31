S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/vent/capt; . $S/capf.sh; unset TODOS
export PARADA=1 QUIETOS=1 SINMARCA=1 ESCENA=""
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
(YO=0,14,14 f r_cub "$P;2.2 raton 0 120;3 foto a;3.1 fin" --plantilla $M; YO=0,4,0 f r_cerca "$P;3 foto a;3.1 fin" --plantilla $M
 TODOS=1 YO=-9,5,14 f r_torre "$P;3 foto a;3.1 fin" --plantilla $M; TODOS=1 YO=-9,5,34 f r_torre2 "$P;3 foto a;3.1 fin" --plantilla $M; TODOS=1 YO=48,5,14 f r_torre3 "$P;3 foto a;3.1 fin" --plantilla $M) &
(export NIVEL=0 SINNAVE=1; for n in "Daga 100,-6,190,0,-14,120" "Martillo 110,-8,190,0,-14,100" "Tridente 125,-10,200,0,-14,110" "Manta 110,-8,190,0,-14,100" "Lanza 110,-8,190,0,-14,60"; do set -- $n; RETRATO="$2" f r_$1 "$P;3 foto a;3.1 fin" --nave-capital $1 --flota 0; done) & wait
unset PARADA ESCENA; f r_setup "$(clics c:794:576 c:148:314 m:450:410 f:a)" --idioma Inglés
f r_setup_es "$(clics c:794:576 c:148:314 m:450:410 f:a)" --idioma Español
