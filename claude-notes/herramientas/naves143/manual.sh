# manual.sh GRUPO...: todas las capturas del manual en las que se ve la nave del jugador o la pantalla SETUP (copia de copia3.sh en naves143/capt).
# Con las pruebas en marcha se pierden clics. Después, naves143/guarda.sh
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/naves143/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
D=$S/esc/levels/default; I="--idioma Inglés"; ES="--idioma Español"
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
E0="c:794:576 c:148:448"; EN="$E0 c:148:245"; NA="$E0 c:148:200"
for g in "$@"; do case $g in
1) (f setup "$(clics $EN c:170:318 m:1000:560 f:a)" $I; f setup-armas "$(clics $EN c:170:286 c:605:76 m:1000:560 f:a)" $I; f setup-ligeros "$(clics $EN c:170:350 c:605:76 m:1000:560 f:a)" $I
    f setup-cohetes "$(clics $EN c:170:510 c:605:76 m:1000:560 f:a)" $I; f setup-hangares "$(clics $EN c:170:542 m:1000:560 f:a)" $I; f setup-cazas "$(clics $EN c:170:414 m:1000:560 f:a)" $I) &
   (f setup-cazas-armas "$(clics $EN c:170:414 c:605:76 m:1000:560 f:a)" $I; f setup-alrededor "$(clics c:794:576 c:148:398 m:450:80 f:a)" $I; f idioma "$(clics c:794:576 c:148:357 c:886:87 m:1000:400 f:a)" $ES
    f niveles "$(clics $E0 c:148:337 m:1000:640 f:a)" $I; f setup-juego "$(clics c:794:576 c:148:193 m:450:80 f:a)" $I) & wait;;
2) (f setup-nave "$(clics $NA c:170:287 m:1000:560 f:a)" $I; HANGAR=1 f hangar "$(clics c:332:576 c:460:160 m:700:300 f:a)" $I
    f setup-colores "$(clics $NA c:170:287 c:760:76 c:672:281 c:698:314 m:1000:560 f:a)" $I) &
   (f setup-avanzadas "$(clics c:794:576 c:148:193 c:864:81 c:148:448 c:148:200 c:170:287 m:1000:560 f:a)" $I
    t="$(python3 -I - <<Q
t=[(2,794,576),(2.3,148,448),(2.6,148,200),(2.9,170,287),(3.2,581,296)]
print(";".join(f"{a+d:.2f} en {x} {y} {b}" for a,x,y in t for d,b in((0,0),(.08,1),(.16,0)))+";3.6 mueve 1000 560;3.7 en 465 393 0;3.8 en 465 393 1;3.9 mueve 520 340;4.0 mueve 581 296;4.2 foto a;4.4 fin")
Q
)"; f huecos "$t" $I) & wait;;
3) (for n in Arrow Claw Gunner; do YO=0,15,18 QUIETOS=1 ESCENA="" f c_$n "$P;3.30 boton 1;$(b 3.34 0.03 4)3.6 fin" --plantilla $M --nave $n $I; done) &
   (for n in Harpoon Falcon Kross FlatWing; do YO=0,15,18 QUIETOS=1 ESCENA="" f c_$n "$P;3.30 boton 1;$(b 3.34 0.03 4)3.6 fin" --plantilla $M --nave $n $I; done) & wait;;
4) A() { YO=0,15,18 QUIETOS=1 ESCENA="" f d$1 "$P;3.30 $2 1;$(b 3.34 0.03 4)3.6 fin" --plantilla $M --nave Claw $I "${@:3}"; }
   (A bl boton --armas-claw Blaster,Ninguna,Ninguna; A ra boton --armas-claw Rapida,Ninguna,Ninguna; A tr boton --armas-claw Tridente,Ninguna,Ninguna) &
   (A ca boton --armas-claw Canon,Ninguna,Ninguna; A ro derecho --armas-avanzadas 1; A fr derecho --armas-avanzadas 1 --auxiliares-claw Ralentizador) & wait
   YO=0,15,18 QUIETOS=1 ESCENA="" f misiles "$P;2.6 raton 260 -40;3.30 boton 1;$(b 3.33 0.03 4)3.6 fin" --plantilla $M --nave Gunner --armas-gunner Canon,Ninguna,Ninguna $I &
   i=0; for a in Blaster Rapida Tridente Canon; do i=$((i+1)); YO=0,6,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 6.65 7 20" f der$i "$P;2.4 derecho 1;$(b 2.5 0.05 5)2.9 fin" --plantilla $M --armas-arrow $a,Ninguna,Ninguna $I; done; wait;;
5) (YO=0,2,0 PARADA=1 ESCENA="heli:Cobra 0.7 2.6 6 350" f freno "$P;$(b 5 1.5 10)19.5 fin" --plantilla $M --regeneracion-arrow 0 --escudo-arrow 1 $I) &
   (YO=0,2,0 PARADA=1 ESCENA="heli:Cobra 0 2.65 6 350" f huida "$P;2.3 boton 1;2.35 boton 0;$(b 2.6 0.1 9)3.6 fin" --plantilla $M $I
    YO=0,2.2,1 PARADA=1 ESCENA="mecha -1.6 0 4.8 10 10" f mecha "$P;$(b 2.5 0.12 17)4.8 fin" --plantilla $M $I
    ESC=3 f escudo "$P;2.5 foto a;2.6 fin" --plantilla $M $I) & wait
   (YO=0,4,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 4.65 5 20" f barras "$P;2.3 tecla Q 1;2.4 tecla Q 0;2.5 boton 1;8.6 boton 0;8.7 tecla Q 1;8.8 tecla Q 0;9.1 tecla Q 1;9.2 tecla Q 0;9.3 boton 1;10.1 foto a;10.2 fin" --plantilla $M $I) &
   (YO=0,5,0 QUIETOS=1 ESCENA="mecha 0.3 0 -9.6 160 - ;mecha -3.4 0 -12 215 - ;mecha 3.9 0 -12.4 190 -" f bombas "$P;2.2 tecla Q 1;2.25 tecla Q 0;2.32 tecla Q 1;2.4 tecla Q 0;2.6 foto a;2.7 foto b;2.72 boton 1;2.78 boton 0;$(b 2.9 0.07 8)3.6 fin" --plantilla $S/llano.txt --nave Claw $I
    YO=0,6,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 6.65 5 20;caza:Dagger -2.2 6.7 6 20" f escudos "$P;2.6 derecho 1;3.3 foto a;3.5 foto b;3.6 derecho 0;3.7 fin" --plantilla $M $I) & wait;;
6) for n in Adelanto Cruce Picado Quilla; do VIDAS=$(printf '0,%.0s' $(seq 16))0 f fin_$n "$P;$(b 2.6 0.4 34)16.4 fin" --escena-final $n $I & done; wait;;
esac; done
