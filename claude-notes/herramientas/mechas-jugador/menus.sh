# mech/menus.sh: todas las capturas del manual de SETUP y del selector, desde que hay mechas del jugador (v1.50.0). Copia de copia3.sh en tb/capt
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
I="--idioma Inglés"; ES="--idioma Español"; A="c:794:576"; E0="$A c:148:417"; EN="$E0 c:148:291"; NA="$E0 c:148:200"; ME="$E0 c:148:245"; z="m:1000:560 f:a"
s() { n=$1; l=$2; shift 2; f $n "$(clics "$@")" $l; }
(s setup "$I" $EN c:170:350 $z; s setup-armas "$I" $EN c:170:328 c:605:76 $z; s setup-ligeros "$I" $EN c:170:372 c:605:76 $z; s m_bip "$I" $EN c:170:394 $z; s m_rafaga "$I" $EN c:170:394 c:605:76 c:462:298 $z; s m_aco2 "$I" $EN c:170:416 c:605:76 $z; s setup-cazas "$I" $EN c:170:460 $z) &
(s setup-cazas-armas "$I" $EN c:170:460 c:605:76 $z; s setup-cohetes "$I" $EN c:170:526 c:605:76 $z; s setup-hangares "$I" $EN c:170:548 $z; s setup-corbetas "$I" $EN c:170:570 $z; s setup-alrededor "$I" $A c:148:372 m:450:80 f:a; s idioma "$ES" $A c:148:340 c:886:87 m:1000:400 f:a; s niveles "$I" $E0 c:148:383 m:1000:640 f:a) &
(s setup-juego "$I" $A c:148:180 m:450:80 f:a; s setup-espacio "$I" $A c:148:276 m:450:80 f:a; s setup-final "$I" $A c:148:308 m:450:80 f:a; s setup-nave "$I" $NA c:170:287 $z; s setup-colores "$I" $NA c:170:287 c:760:76 c:672:281 c:698:314 $z
 s setup-avanzadas "$I" $A c:148:180 c:864:81 c:148:417 c:148:200 c:170:287 $z
 t="$(python3 -I - <<Q
t=[(3,794,576),(3.3,148,417),(3.6,148,200),(3.9,170,287),(4.2,581,296)]
print(";".join(f"{a+d:.2f} en {x} {y} {b}" for a,x,y in t for d,b in((0,0),(.08,1),(.16,0)))+";4.6 mueve 1000 560;4.7 en 465 393 0;4.8 en 465 393 1;4.9 mueve 520 340;5.0 mueve 581 296;5.2 foto a;5.4 fin")
Q
)"; f huecos "$t" $I) &
(HANGAR=1 s hangar "$I" c:332:576 c:460:160 m:700:300 f:a; HANGAR=1 s hangar-mechas "$I" c:332:576 c:250:45 c:732:160 m:700:300 f:a; s setup-mechas "$I" $ME c:170:287 $z; s setup-mechas-vuelo "$I" $ME c:170:431 c:760:76 $z
 f portada "3 foto a;3.2 fin" $I) & wait
cd fotos; for n in setup setup-armas setup-ligeros m_bip m_rafaga m_aco2 setup-cazas setup-cazas-armas setup-cohetes setup-hangares setup-corbetas setup-alrededor idioma niveles setup-juego setup-espacio setup-final setup-nave setup-colores setup-avanzadas huecos hangar hangar-mechas setup-mechas setup-mechas-vuelo portada; do echo g_$n/a.png; done | xargs -I{} echo {} > $S/mech/lista; montage $(cat $S/mech/lista) -resize 480x -tile 5x6 -geometry +3+3 $S/mech/menus.png
