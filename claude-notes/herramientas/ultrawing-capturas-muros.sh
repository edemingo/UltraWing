S=/tmp/claude-1000/s/079682529310/scratchpad; I="0.4 boton 0;0.5 boton 1;0.6 boton 0"; M="--plantilla levels/default/mapa"; O="--ortoedros 0"; f="bash $S/foto.sh"
( YO=0,14.5,14 PARADA=1 QUIETOS=1 ESCENA="" $f ciudad "$I;0.8 raton 0 150;1.6 foto a;2 fin" ${M}6.txt --ortoedros 4 )&
( YO=0,1.5,4 PARADA=1 ESCENA="heli:Cobra -1.2 1.6 -3.5 170" $f freno "$I;0.8 raton 0 60;1.5 foto a;1.9 foto b;2.3 foto c;2.7 fin" ${M}1.txt $O )&
( YO=0,2.2,4 PARADA=1 ESCENA="tanque:Cuña -2.1 0 -5.2 160 158" $f tanq "$I;0.7 raton 0 70;1.2 foto a;1.25 foto b;1.3 foto c;1.35 foto d;1.9 fin" ${M}1.txt $O )& wait
( YO=0,1.6,4 PARADA=1 ESCENA="heli:Cobra -1.6 2.2 -5 170 disparado" $f huida "$I;0.7 raton 0 40;0.95 foto a;1.6 fin" ${M}1.txt $O )&
( YO=0,3,4 PARADA=1 ESCENA="caza:Tenaza 1.2 4.6 -8 190" $f caza1 "$I;0.7 raton 0 -60;1.35 foto a;1.45 foto b;1.9 foto c;2.5 fin" ${M}4.txt $O )&
( ESC=3 YO=0,1.8,4 PARADA=1 QUIETOS=1 ESCENA="" $f escudo "$I;0.8 raton 0 40;1.4 foto a;1.8 fin" ${M}1.txt $O )& wait
( YO=-3,1.4,-22.3,180 PARADA=1 QUIETOS=1 ESCENA="" $f tunel "$I;0.8 raton 1428 10;2.4 foto a;2.8 fin" ${M}1.txt $O )&
( YO=6.5,8.6,-21.5 ESCENA="orto 0 0.62" PARADA=1 $f torre "$I;0.8 raton 0 -90;1.6 foto a;2.5 fin" ${M}1.txt )&
( YO=0,2.2,4 PARADA=1 ESCENA="heli:Cobra -2.3 2.6 -6.5 170;tanque:Cuña 1.9 0 -5.2 190 200;caza:Tenaza 1.9 4.4 -9 190" $f combate "$I;0.7 raton 0 30;1.1 boton 1;1.8 foto d;2.3 boton 0;2.7 fin" ${M}1.txt $O )& wait
( ESC=3 $f pausa "$I;1.6 tecla Escape 1;2.2 foto a;2.6 fin" )&
( YO=0,1.8,4 PARADA=1 QUIETOS=1 ESCENA="" $f miras "$I;0.8 raton 0 30;1.2 foto a;1.3 tecla 2 1;1.35 tecla 2 0;1.6 foto b;1.7 tecla 3 1;1.75 tecla 3 0;2.0 foto c;2.1 tecla 4 1;2.15 tecla 4 0;2.4 foto d;2.5 tecla 5 1;2.55 tecla 5 0;3.4 foto e;3.8 fin" ${M}1.txt $O --AllWeapons 1 )&
( YO=0,5,4 QUIETOS=1 ESCENA="tanque:Cuña 0.3 0 -9 160 180;tanque:Cuña -1.6 0 -9.6 215 200;tanque:Cuña 2 0 -11 190 200" $f bombas "$I;0.8 tecla 5 1;0.85 tecla 5 0;1.32 boton 1;1.38 boton 0;1.7 foto b;1.9 foto e;2.4 fin" ${M}1.txt $O )&
( $f set "$(python3 $S/setup/guion.py c:794:576 c:148:306 f:a)" )& wait
