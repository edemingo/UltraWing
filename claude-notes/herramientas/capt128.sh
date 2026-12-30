# capt128.sh: las capturas con el marcador de serie, sin armas avanzadas (con la copia de copia2.sh y sin su mapa vacio)
S=/tmp/claude-1000/s/079682529310/scratchpad; cd $S; D=$S/esc/levels/default; M=$D/mapa1.txt; P="2 en 332 576 0;2.05 en 332 576 1;2.12 en 332 576 0"
f() { n=$1; shift; timeout 50 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -i "panic\|error"; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
case $1 in
1) YO=-2.85,1.4,2.5 PARADA=1 QUIETOS=1 ESCENA="" f tunel "$P;3 foto a;3.1 fin" --plantilla $M
YO=29.5,13,50 ESCENA="orto 3 0.62" PARADA=1 f torre "$P;3.6 foto a;3.7 fin" --plantilla $M
YO=0,4,0 PARADA=1 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20;caza:Tenaza -1.3 5.3 5.5 10" f combate "$P;2.6 boton 1;2.75 foto a;2.85 foto b;2.95 foto c;3.05 foto d;3.15 foto e;3.25 foto f;3.4 fin" --plantilla $M
YO=0,14.5,14 f ciudad "$P;2.2 raton 0 150;3 foto a;3.1 fin" --plantilla $D/mapa6.txt --ortoedros 4;;
2) f pausa "$P;3 tecla Escape 1;3.1 tecla Escape 0;3.6 foto a;3.7 fin"
ESC=3 f escudo "$P;2.5 foto a;2.6 fin" --plantilla $M
YO=0,4,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 4.65 5 20" f barras "$P;2.3 tecla Q 1;2.4 tecla Q 0;2.5 boton 1;8.6 boton 0;8.7 tecla Q 1;8.8 tecla Q 0;9.1 tecla Q 1;9.2 tecla Q 0;9.3 boton 1;10.1 foto a;10.2 fin" --plantilla $M
f portada "2 foto a;2.2 fin"
f setup-nave "$(clics c:794:576 c:148:448 c:148:285 m:1000:560 f:a)"
f setup-juego "$(clics c:794:576 c:148:193 m:450:80 f:a)";;
3) YO=0,5,0 QUIETOS=1 ESCENA="mecha 0.3 0 -9.6 160 - ;mecha -3.4 0 -12 215 - ;mecha 3.9 0 -12.4 190 -" f bombas "$P;2.2 tecla Q 1;2.25 tecla Q 0;2.32 tecla Q 1;2.4 tecla Q 0;2.6 foto a;2.7 foto b;2.72 boton 1;2.78 boton 0;3 foto c;3.1 foto d;3.2 foto e;3.6 fin" --plantilla $S/llano.txt --nave Claw
YO=0,6,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 6.65 5 20;caza:Tenaza -2.2 6.7 6 20" f escudos "$P;2.6 derecho 1;3.3 foto a;3.5 foto b;3.6 derecho 0;3.7 fin" --plantilla $M
YO=0,4,0 PARADA=1 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20" f estado "$P;$(for t in $(seq 3 0.5 8); do echo -n "$t foto t$t;"; done)8.2 fin" --plantilla $M
HANGAR=1 f hangar "$(clics c:332:576 c:460:160 m:700:300 f:a)"
t="$(python3 -I - <<Q
t=[(2,794,576),(2.3,148,448),(2.6,148,285),(2.9,581,296)]
print(";".join(f"{a+d:.2f} en {x} {y} {b}" for a,x,y in t for d,b in((0,0),(.08,1),(.16,0)))+";3.3 mueve 1000 560;3.4 en 465 393 0;3.5 en 465 393 1;3.6 mueve 520 340;3.7 mueve 581 296;3.9 foto a;4.1 fin")
Q
)"; f huecos "$t";;
4) i=0; for a in Blaster Rapida Tridente Canon; do i=$((i+1)); YO=0,6,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 6.65 7 20" f der$i "$P;2.4 derecho 1;2.5 foto a;2.56 foto b;2.62 foto c;2.7 foto d;2.9 fin" --plantilla $M --armas-arrow $a,Ninguna,Ninguna; done;;
esac
