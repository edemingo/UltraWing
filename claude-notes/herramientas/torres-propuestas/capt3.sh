. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
export BIN=$S/torres/cap2
YO=-26,5,58 f n1 "$P;3 foto a;3.2 fin" --plantilla $M &
SINNAVE=1 SINMARCA=1 YO=-21,6,62 CAM=6.5,8.2,63,-1.2,4.2,72,30 f n3 "$P;3.4 foto a;3.6 fin" --plantilla $M & wait
JUNTO=torre,1,2,11,-0.5 f n2 "$P;3 foto a;3.8 foto b;4 fin" --plantilla $M &
CANON=1 SINNAVE=1 SINMARCA=1 YO=-21,6,62 CAM=6.5,8.2,63,-1.2,4.2,72,30 f n4 "$P;3.4 foto a;3.6 fin" --plantilla $M & wait
montage $S/fotos/g_n1/a.png $S/fotos/g_n3/a.png $S/fotos/g_n2/b.png $S/fotos/g_n4/a.png -tile 2x -geometry 900x+4+4 $S/torres/v2.jpg
