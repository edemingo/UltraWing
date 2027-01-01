# menus.sh: todas las capturas de SETUP del manual desde la v1.55.0, con la sección de las corbetas. Copia de copia2.sh en corb55/capt
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/corb55/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh | sed 's/t=3.0/t=9.0/')
I="--idioma Inglés"; ES="--idioma Español"; A="c:794:576"; E0="$A c:148:439"; EN="$E0 c:148:265"; NA="$E0 c:148:185"; ME="$E0 c:148:225"; CO="$E0 c:148:305"; z="m:1000:560 f:a"; q="m:450:80 f:a"
s() { n=$1; l=$2; shift 2; f $n "$(clics "$@")" $l; }
(s setup "$I" $EN c:170:320 $z; s setup-armas "$I" $EN c:170:298 c:605:76 $z; s setup-ligeros "$I" $EN c:170:342 c:605:76 $z; s m_bip "$I" $EN c:170:364 $z; s m_rafaga "$I" $EN c:170:364 c:605:76 c:462:298 $z) &
(s setup-cazas "$I" $EN c:170:430 $z; s setup-cazas-armas "$I" $EN c:170:430 c:605:76 $z; s setup-cohetes "$I" $EN c:170:496 c:605:76 $z; s setup-hangares "$I" $EN c:170:518 $z; s setup-corbetas "$I" $CO $z; s setup-corbeta "$I" $CO c:170:438 $z) &
(s setup-corbeta-armas "$I" $CO c:170:438 c:560:76 $z; s setup-corbetas-torretas "$I" $CO c:170:438 c:760:76 $z; s setup-alrededor "$I" $A c:148:366 $q; s idioma "$ES" $A c:148:334 c:886:87 m:1000:400 f:a; s niveles "$I" $E0 c:148:385 m:1000:640 f:a) &
(s setup-juego "$I" $A c:148:174 $q; s setup-espacio "$I" $A c:148:270 $q; s setup-danos "$I" $A c:148:398 $q; s setup-nave "$I" $NA c:170:269 $z; s setup-colores "$I" $NA c:170:269 c:760:76 c:672:281 c:698:314 $z) &
(s setup-avanzadas "$I" $A c:148:174 c:864:81 c:148:439 c:148:185 c:170:269 $z
 t="$(python3 -I - <<Q
t=[(9,794,576),(9.3,148,439),(9.6,148,185),(9.9,170,269),(10.2,581,296)]
print(";".join(f"{a+d:.2f} en {x} {y} {b}" for a,x,y in t for d,b in((0,0),(.08,1),(.16,0)))+";10.6 mueve 1000 560;10.7 en 465 393 0;10.8 en 465 393 1;10.9 mueve 520 340;11.0 mueve 581 296;11.2 foto a;11.4 fin")
Q
)"; f huecos "$t" $I; s setup-mechas "$I" $ME c:170:263 $z; s setup-mechas-vuelo "$I" $ME c:170:407 c:760:76 $z; s guardar-como "$I" $E0 c:664:670 m:1000:640 f:a) &
wait
cd fotos; montage -label '%d' g_{setup,setup-armas,setup-ligeros,m_bip,m_rafaga,setup-cazas,setup-cazas-armas,setup-cohetes,setup-hangares,setup-corbetas,setup-corbeta,setup-corbeta-armas,setup-corbetas-torretas,setup-alrededor,idioma,niveles,setup-juego,setup-espacio,setup-danos,setup-nave,setup-colores,setup-avanzadas,huecos,setup-mechas,setup-mechas-vuelo,guardar-como}/a.png -resize 480x -tile 5x -geometry +3+3 $S/corb55/menus.png
