# manual.sh: las capturas de las corbetas del manual desde la v1.51.0. hoja.sh hace las láminas
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
I="--idioma Inglés"; E0="c:794:576 c:148:417 c:148:291 c:170:570"; z="m:1000:560 f:a"
V="--vida-arrow 100 --escudo-arrow 100 --activar-corbetas 0"
(f setup-corbetas "$(clics $E0 $z)" $I; f setcb "$(clics $E0 c:516:76 $z)" $I) &
(f setcc "$(clics $E0 c:669:76 $z)" $I; f setcd "$(clics $E0 c:822:76 $z)" $I; f setce "$(clics $E0 c:822:76 $z)" --idioma Español) &
export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;"
t() { python3 -c "print(';'.join(f'{$1+i*$2:.2f} foto {chr(97+i)}' for i in range(12))+';$3 fin')"; }
(SINMARCA=1 SINNAVE=1 YO=0,10,120 CAM=108,17,88,76,5,118,50 f cesc "$P;3 foto a;3.1 fin" --plantilla $M --modelo-corbeta-derecha Barracuda
 YO=0,12,60 f catq "$P;$(t 10.5 0.35 15)" --plantilla $M $I $V --modelo-corbeta-izquierda Barracuda --modelo-corbeta-derecha Javelin) & wait
cd fotos; montage g_{setup-corbetas,setcb,setcc,setcd,setce,cesc}/a.png g_catq/[a-l].png -resize 640x -tile 3x -geometry +3+3 $S/torr/man.png
