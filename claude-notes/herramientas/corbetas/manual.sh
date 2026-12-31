# manual.sh: las capturas de las corbetas del manual
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
cd $S; export BIN=$S/corb/capt; . ./capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh); I="--idioma Inglés"
E0="c:794:576 c:148:448 c:148:245 c:170:574"
(f setup-corbetas "$(clics $E0 m:1000:560 f:a)" $I; f setcb "$(clics $E0 c:605:76 m:1000:560 f:a)" --idioma Español; f setcc "$(clics $E0 c:790:76 m:1000:560 f:a)" $I
export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;"
SINMARCA=1 SINNAVE=1 YO=0,10,120 CAM=108,17,88,76,5,118,50 f cesc "$P;3 foto a;3.1 fin" --plantilla $M --modelo-corbeta-derecha Barracuda) &
(export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;"
YO=0,12,60 f catq "$P;17.4 foto a;17.7 foto b;18 foto c;18.3 foto d;18.6 foto e;18.9 foto f;19 fin" --plantilla $M $I --activar-corbetas 0 --modelo-corbeta-izquierda Moray --modelo-corbeta-derecha Cyclops --vida-arrow 100 --escudo-arrow 100) & wait
