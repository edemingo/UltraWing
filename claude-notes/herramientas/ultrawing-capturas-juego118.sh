# juego118.sh: las capturas del manual que enseñan la partida, con los escudos. Deja las fotos en $S/fotos/g_*
S=/tmp/claude-1000/s/079682529310/scratchpad; M=$S/esc/levels/default; P="2 boton 1;2.1 boton 0"; A="--idioma Inglés"
f() { n=$1; shift; bash $S/foto.sh g_$n "$@" $A 2>&1 | grep -i "panic\|error"; }
if [ "$1" = 1 ]; then
YO=-2.85,1.4,2.5 PARADA=1 QUIETOS=1 ESCENA="" f tunel "$P;3 foto a;3.1 fin" --plantilla $M/mapa1.txt
YO=29.5,13,50 ESCENA="orto 3 0.62" PARADA=1 f torre "$P;3.6 foto a;3.7 fin" --plantilla $M/mapa1.txt
YO=0,4,0 PARADA=1 ESCENA="heli:Cobra 1.7 4.6 5 350;tanque:Cuña -1.7 0 6 10 20;caza:Tenaza -1.3 5.3 5.5 10" f combate "$P;2.6 boton 1;3 foto a;3.2 foto b;4.4 foto c;5.4 foto d;5.5 fin" --plantilla $M/mapa1.txt
YO=0,6,0 PARADA=1 QUIETOS=1 LENTOS=1 ESCENA="heli:Cobra 1.2 6.8 5 20;caza:Tenaza -1.3 6.7 5 20" f ralentizador "$P;2.6 tecla E 1;2.7 tecla E 0;3 foto a;3.1 fin" --plantilla $M/mapa1.txt
YO=0,6,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 6.65 5 20;caza:Tenaza -2.2 6.7 6 20" f escudos "$P;2.6 derecho 1;3.3 foto a;3.5 foto b;3.6 derecho 0;3.7 fin" --plantilla $M/mapa1.txt
else
YO=0,14.5,14 f ciudad "$P;2.2 raton 0 150;3 foto a;3.1 fin" --plantilla $M/mapa6.txt --ortoedros 4
f pausa "$P;3 tecla Escape 1;3.1 tecla Escape 0;3.6 foto a;3.7 fin"
f menus "2 foto a;2.3 en 486 576 0;2.4 en 486 576 1;2.5 en 486 576 0;3.2 foto b;3.3 fin"
ESC=3 f escudo "$P;2.5 foto a;2.6 fin" --plantilla $M/mapa1.txt
YO=0,2,0 PARADA=1 ESCENA="heli:Cobra 0.7 2.6 3 350" f freno "$P;8 foto a;14 foto b;20 foto c;22 foto d;22.2 fin" --plantilla $M/mapa1.txt --regeneracion-flecha 0 --escudo-flecha 1
YO=0,4,0 PARADA=1 ESCENA="caza:Tenaza 0 5 7 180" f persecucion "$P;2.9 foto a;3.3 foto b;3.4 fin" --plantilla $M/mapa1.txt
YO=0,1.6,0 PARADA=1 ESCENA="tanque:Cuña 1.4 0 4 200" f tanque "$P;3 foto a;3.4 foto b;3.5 fin" --plantilla $M/mapa1.txt
fi
