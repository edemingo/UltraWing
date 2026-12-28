S=/tmp/claude-1000/s/079682529310/scratchpad
I="0.4 boton 0;0.5 boton 1;0.6 boton 0"; P="--plantilla $S/llano.txt --ortoedros 0"
export QUIETOS=1 PARADA=1 SINNAVE=1 SINMARCA=1 W=1920 H=1080 YO=0,1.3,12
G="$I;1.4 foto a;2 fin"
ESCENA="heli:Cobra -1 1.35 -12 215;heli:Libelula 1 1.35 -12 215" RETRATO="0,-8,2.3,0,0.05,-12" $S/foto.sh heli "$G" $P
ESCENA="tanque:Clasico -1.7 0 -12 215 200;tanque:Cuña 0 0 -12 215 200;tanque:Antiaereo 1.6 0 -12 215 200" RETRATO="0,-14,2.7,0,-0.9,-12" $S/foto.sh tanque "$G" $P
ESCENA="caza:Daga -1.5 1.4 -12 215;caza:Tenaza 0 1.4 -12 215;caza:Aguijon 1.5 1.4 -12 215" RETRATO="0,-10,2.4,0,0.1,-12" $S/foto.sh caza "$G" $P
ESCENA="heli:Cobra -2.1 1.7 -12 215;tanque:Cuña 0 0 -12 215 200;caza:Tenaza 2 1.8 -12 215" RETRATO="0,-8,3.1,0,-0.2,-12" $S/foto.sh enemigos "$G" $P
ESCENA="heli:Cobra -3 1.4 -12 205 descubre;tanque:Cuña -1 0.5 -12 205 180 ataca;caza:Tenaza 1 1.4 -12 205 busca;heli:Cobra 3 1.4 -12 205 alerta" RETRATO="0,-4,3.4,0,0.2,-12" $S/foto.sh senales "$G" $P
ESCENA="salud -1.8 -12 x;rapida -0.6 -12 x;tridente 0.6 -12 x;canon 1.8 -12" RETRATO="0,-8,2.6,0,0.1,-12" $S/foto.sh ayudas "$G" $P
unset SINNAVE; export YO=0,1.4,0 ESCENA=""
for n in Flecha Ala XWing; do RETRATO="215,-22,1.35" $S/foto.sh nave$n "$G" $P --nave $n; RETRATO="35,-18,1.35" $S/foto.sh atras$n "$G" $P --nave $n; done
S=/tmp/claude-1000/s/079682529310/scratchpad
I="0.4 boton 0;0.5 boton 1;0.6 boton 0"; M="--plantilla levels/default/mapa"; O="--ortoedros 0"; f=$S/foto.sh
YO=-3,1.4,-22.3,180 PARADA=1 QUIETOS=1 ESCENA="" $f tunel "$I;0.8 raton 1428 10;2.4 foto a;2.8 fin" ${M}1.txt $O
YO=6.5,8.6,-21.5 ESCENA="orto 0 0.62" PARADA=1 $f torre "$I;0.8 raton 0 -90;1.6 foto a;1.8 foto b;2.0 foto c;2.5 fin" ${M}1.txt
YO=0,1.6,4 PARADA=1 ESCENA="heli:Cobra -1.6 2.2 -5 170 disparado" $f huida "$I;0.7 raton 0 40;0.95 foto a;1.1 foto b;1.6 fin" ${M}1.txt $O
YO=0,3,4 PARADA=1 ESCENA="caza:Tenaza 1.2 4.6 -8 190" $f caza1 "$I;0.7 raton 0 -60;1.35 foto a;1.45 foto b;1.9 foto c;2.5 fin" ${M}4.txt $O
YO=0,2.2,4 PARADA=1 ESCENA="heli:Cobra -2.3 2.6 -6.5 170;tanque:Cuña 1.9 0 -5.2 190 200;caza:Tenaza 1.9 4.4 -9 190" $f combate "$I;0.7 raton 0 30;1.1 boton 1;1.3 foto a;1.4 foto b;1.5 foto c;1.8 foto d;2.3 boton 0;2.7 fin" ${M}1.txt $O
bash $S/ver.sh tunel/a.png torre/{a,b,c}.png huida/{a,b}.png caza1/{a,b,c}.png combate/{a,b,c,d}.png
S=/tmp/claude-1000/s/079682529310/scratchpad
I="0.4 boton 0;0.5 boton 1;0.6 boton 0"; M="--plantilla levels/default/mapa"; O="--ortoedros 0"; f=$S/foto.sh
$f menus "0.9 foto a;1.1 en 562 576 1;1.2 en 562 576 0;1.8 foto b;2.2 fin"
$f pausa "$I;1.6 tecla Escape 1;2.2 foto a;2.6 fin"
ESC=3 YO=0,1.8,4 PARADA=1 QUIETOS=1 ESCENA="" $f escudo "$I;0.8 raton 0 40;1.4 foto a;1.8 fin" ${M}1.txt $O
YO=0,1.8,4 PARADA=1 QUIETOS=1 ESCENA="" $f miras "$I;0.8 raton 0 30;1.2 foto a;1.3 tecla 2 1;1.35 tecla 2 0;1.6 foto b;1.7 tecla 3 1;1.75 tecla 3 0;2.0 foto c;2.1 tecla 4 1;2.15 tecla 4 0;2.4 foto d;2.8 fin" ${M}1.txt $O --AllWeapons 1
export QUIETOS=1 PARADA=1 SINNAVE=1 SINMARCA=1 YO=0,9.6,0 W=1280 H=1080
for d in 0 0.25 0.5 0.97; do ESCENA="orto 0 0.5 $d" RETRATO="0,-3,12.5,0,1.1,-22.7" $f dano$d "$I;1.4 foto a;2.1 fin" --plantilla $S/llano.txt; done
bash $S/ver.sh menus/{a,b}.png pausa/a.png escudo/a.png miras/{a,b,c,d}.png dano*/a.png
