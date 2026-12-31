# manual.sh: las capturas de las corbetas del manual
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
cd $S; export BIN=$S/corb/capt; . ./capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh); I="--idioma Inglés"
(f setup-corbetas "$(clics c:794:576 c:148:448 c:148:245 c:170:574 m:1000:560 f:a)" $I
export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;"
SINMARCA=1 SINNAVE=1 YO=0,10,120 CAM=113,10.5,111.5,105,7,119,50 f cesc "$P;3 foto a;3.1 fin" --plantilla $M --modelo-corbeta-derecha Barracuda) &
(export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;"
YO=0,10,60 f catq "$P;2.2 en 640 230 0;12 foto a;12.2 foto b;12.4 foto c;12.6 foto d;13 fin" --plantilla $M $I --activar-corbetas 0 --velocidad-corbetas 20 --modelo-corbeta-izquierda Moray --modelo-corbeta-derecha Cyclops --escudo 0 --altura-corbetas 24 --distancia-corbetas 17 --cadencia-corbetas 2 --vida-arrow 100 --escudo-arrow 100) & wait
