export BIN=$S/torres/cap2
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
c=(Daga Martillo Tridente Manta Lanza)
for k in 0 2 4; do for m in $k $((k+1)); do [ $m -lt 5 ] && { SINNAVE=1 SINMARCA=1 YO=-24,3,20 CAM=6,4.6,32.5,-1.2,1.0,40,42 f lb$m "$P;4 foto a;4.1 fin" --nave-capital ${c[$m]} --plantilla $M & }; done; wait; done
for k in 0 2 4; do for m in $k $((k+1)); do [ $m -lt 5 ] && { JUNTO=cohetes,$((m+0)),2,9 f lc$m "$P;3.9 foto a;4 fin" --nave-capital ${c[$m]} --plantilla $M & }; done; wait; done
montage $(for m in 0 1 2 3 4; do echo $S/fotos/g_lb$m/a.png; done) $(for m in 0 1 2 3 4; do echo $S/fotos/g_lc$m/a.png; done) -tile 5x -geometry 640x+3+3 $S/torres/l3.jpg
