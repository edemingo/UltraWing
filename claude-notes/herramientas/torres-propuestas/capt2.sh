. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
export BIN=$S/torres/cap1; [ -n "$1" ] && export TORRE3=$S/torres/$1.txt || BIN=$S/torres/cap0
T=${1:-0}
YO=-26,5,58 f t${T}1 "$P;3 foto a;3.2 fin" --plantilla $M &
SINNAVE=1 SINMARCA=1 YO=-21,6,62 CAM=6.5,8.2,63,-1.2,4.2,72,30 f t${T}3 "$P;3.4 foto a;3.6 fin" --plantilla $M & wait
