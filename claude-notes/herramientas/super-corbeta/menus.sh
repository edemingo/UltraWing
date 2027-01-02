# menus.sh: todas las capturas de SETUP del manual desde la v1.60.0, con la sección SUPER CORVETTES, en un escritorio invisible
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad; . $S/j/g.sh
clics() { python3 -I -c '
import sys; t=10.0; o=[]
for p in sys.argv[1:]:
    k,*a=p.split(":")
    if k=="c": o+=[f"{t:.2f} en {a[0]} {a[1]} 0",f"{t+.1:.2f} en {a[0]} {a[1]} 1",f"{t+.2:.2f} en {a[0]} {a[1]} 0"]; t+=.35
    if k=="m": o.append(f"{t:.2f} mueve {a[0]} {a[1]}"); t+=.15
    if k=="f": o.append(f"{t+.2:.2f} foto {a[0]}"); t+=.5
print(";".join(o+[f"{t+.3:.2f} fin"]))' "$@"; }
I="--idioma Inglés"; ES="--idioma Español"; A="c:794:576"; E0="$A c:148:434"; EN="$E0 c:148:278"; NA="$E0 c:148:173"; ME="$E0 c:148:208"; SU="$E0 c:148:243"; CO="$E0 c:148:313"; z="m:1000:600 f:a"; q="m:450:80 f:a"
s() { n=m_$1; l=$2; shift 2; bash $S/j/foto.sh $n "$(clics "$@")" --pantalla-completa 1 $l >/dev/null 2>&1; }
uno() { s setup "$I" $EN c:170:330 $z; s setup-armas "$I" $EN c:170:308 c:605:76 $z; s setup-ligeros "$I" $EN c:170:352 c:605:76 $z; s setup-bipedos "$I" $EN c:170:374 $z; s setup-bipedos-armas "$I" $EN c:170:374 c:605:76 c:462:298 $z; }
dos() { s setup-cazas "$I" $EN c:170:440 $z; s setup-cazas-armas "$I" $EN c:170:440 c:605:76 $z; s setup-cohetes "$I" $EN c:170:506 c:605:76 $z; s setup-hangares "$I" $EN c:170:528 $z; s setup-corbetas "$I" $CO $z; }
tres() { s setup-corbeta "$I" $CO c:170:443 $z; s setup-corbeta-armas "$I" $CO c:170:443 c:560:76 $z; s setup-corbetas-torretas "$I" $CO c:170:443 c:760:76 $z; s setup-alrededor "$I" $A c:148:361 $q; s idioma "$ES" $A c:148:329 c:886:87 m:1000:400 f:a; }
cuatro() { s niveles "$I" $E0 c:148:383 m:1000:640 f:a; s setup-juego "$I" $A c:148:169 $q; s setup-espacio "$I" $A c:148:265 $q; s setup-danos "$I" $A c:148:393 $q; s setup-nave "$I" $NA c:170:254 $z; }
cinco() { s setup-colores "$I" $NA c:170:254 c:760:76 c:672:281 c:698:314 $z; s setup-avanzadas "$I" $A c:148:169 c:864:81 c:148:434 c:148:173 c:170:254 $z; s setup-mechas "$I" $ME c:170:243 $z; s setup-mechas-vuelo "$I" $ME c:170:387 c:760:76 $z; s setup-super "$I" $SU $z; }
seis() { s setup-super-torretas "$I" $SU c:170:333 $z; s setup-super-colores "$I" $SU c:170:381 $z
 t="$(python3 -I - <<Q
t=[(10,794,576),(10.4,148,434),(10.8,148,173),(11.2,170,254),(11.6,581,296)]
print(";".join(f"{a+d:.2f} en {x} {y} {b}" for a,x,y in t for d,b in((0,0),(.1,1),(.2,0)))+";12.1 mueve 1000 560;12.3 en 465 393 0;12.4 en 465 393 1;12.6 mueve 520 340;12.8 mueve 581 296;13.1 foto a;13.4 fin")
Q
)"; bash $S/j/foto.sh m_huecos "$t" --pantalla-completa 1 $I >/dev/null 2>&1
 s hangar "$I" c:332:576 m:640:690 f:a; s ruso "--idioma ru-RU" c:332:576 m:640:690 f:a; }
