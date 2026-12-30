export BIN=$S/torres/cap2
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
SINNAVE=1 SINMARCA=1 YO=-14,5,46 CAM=5.5,4.2,33.5,-1.2,1.3,40,34 f l1 "$P;2.6 foto a;4.6 foto b;5 fin" --plantilla $M &
YO=-14,5,52 f l2 "$P;3 foto a;4.2 foto b;4.4 fin" --plantilla $M & wait
montage $S/fotos/g_l1/a.png $S/fotos/g_l1/b.png $S/fotos/g_l2/a.png $S/fotos/g_l2/b.png -tile 2x -geometry 900x+4+4 $S/torres/l1.jpg
