export BIN=$S/torres/cap2
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
i=""; for t in 2.8 3.0 3.2 3.4 3.6 3.8 4.0 4.2 4.4 4.6; do i="$i$t foto $t;"; done
SINNAVE=1 SINMARCA=1 YO=-24,3,20 CAM=5.5,4.2,33.5,-1.2,1.3,40,40 f l1 "$P;${i}5 fin" --plantilla $M &
YO=-24,3,20 f l2 "$P;${i}5 fin" --plantilla $M & wait
montage $S/fotos/g_l1/{3.0,3.4,3.8,4.2,4.6}.png $S/fotos/g_l2/{3.0,3.4,3.8,4.2,4.6}.png -tile 5x -geometry 640x+3+3 $S/torres/l2.jpg
