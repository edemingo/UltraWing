S=/tmp/claude-1000/s/079682529310/scratchpad; export QUIETOS=1; I="0.4 boton 0;0.5 boton 1;0.6 boton 0;0.8 tecla 5 1;0.85 tecla 5 0"; P="--plantilla $S/llano.txt --ortoedros 0"
T(){ echo "tanque:Cuña 0.2 0 $1 160 180;tanque:Cuña -2.8 0 $(($1-2)) 215 200;tanque:Cuña 3 0 $(($1-3)) 190 200"; }
( YO=0,6,8 ESCENA="$(T -11)" bash $S/foto.sh j1 "$I;1.3 foto a;1.35 boton 1;1.4 boton 0;1.65 foto b;2.0 foto c;2.07 foto d;2.2 foto e;2.7 fin" $P ) &
( YO=0,2,8 ESCENA="$(T -9)" bash $S/foto.sh j2 "$I;1.3 foto a;1.35 boton 1;1.72 foto b;5.75 foto c;6.8 fin" $P ) &
( YO=0,13,8 ESCENA="$(T -14)" bash $S/foto.sh j3 "$I;1.2 foto a;1.25 boton 1;2.37 foto b;2.8 fin" $P ) & wait
cd $S/fotos; rm -f pr.png; montage j1/*.png j2/*.png j3/*.png -tile 3x -geometry 640x+4+4 pr.png
