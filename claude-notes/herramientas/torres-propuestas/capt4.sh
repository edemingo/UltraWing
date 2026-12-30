. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
export BIN=$S/torres/cap2; unset TODOS
G() { SINNAVE=1 SINMARCA=1 QUIETOS=1 PARADA=1 YO=-10,14,40 ESCENA="orto 2 0 $2" CAM=${C:-5.4,6.6,63.5,-1.6,3.5,72,34} f gr$1 "$P;3.4 foto a;3.6 fin" --plantilla $M; }
G 0 0 & G 1 0.25 & wait; G 2 0.5 & G 3 0.95 & wait
i=""; for t in 2.6 2.7 2.8 2.9 3.0 3.1 3.2 3.3 3.4 3.5 3.6 3.7 3.8 3.9 4.0 4.1 4.2; do i="$i$t foto $t;"; done
YO=-23,6.4,56 PARADA=1 ESCENA="orto 2" f doble "$P;${i}4.3 fin" --plantilla $M &
YO=-23,6.4,56 PARADA=1 ESCENA="orto 2" CAM=3,7.5,56,0,5,70,45 SINMARCA=1 f doble2 "$P;${i}4.3 fin" --plantilla $M & wait
montage fotos/g_gr[0-3]/a.png -tile 4x -geometry 640x+3+3 torres/v3.jpg
montage fotos/g_doble/*.png fotos/g_doble2/*.png -tile 6x -geometry 400x+2+2 torres/v4.jpg
