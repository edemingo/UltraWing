export BIN=$S/torres/cap2
. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' $S/menus.sh)
G() { TODOS= ; env -u TODOS SINNAVE=1 SINMARCA=1 QUIETOS=1 PARADA=1 YO=-10,14,40 ESCENA="lanza 0 $2 $3" bash -c ". $S/capf.sh; unset TODOS; export PARADA=1 ESCENA='lanza 0 $2 $3'; CAM=4.6,3.9,34.6,-1.2,1.0,40,34 timeout 40 bash $S/foto.sh g_lr$1 '$P;3 foto a;3.1 fin' --idioma Inglés --plantilla $M"; }
G 0 0 0 & G 1 0.5 1 & wait; G 2 0.9 2 &
E="c:794:576 c:148:448 c:148:285"
( unset PARADA TODOS ESCENA; f setl1 "$(clics $E c:170:519 m:1000:560 f:a)" ) & wait
( unset PARADA TODOS ESCENA; f setl2 "$(clics $E c:170:519 c:605:76 m:1000:560 f:a)" ) & ( unset PARADA TODOS ESCENA; f setl3 "$(clics c:794:576 m:148:448 f:a)" ) & wait
montage $S/fotos/g_lr[0-2]/a.png $S/fotos/g_setl[1-3]/a.png -tile 3x -geometry 900x+3+3 $S/torres/l4.jpg
