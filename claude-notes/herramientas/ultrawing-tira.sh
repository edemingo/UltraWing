# tira.sh nombre "tiempos" [args]: gana al empezar y monta una tira
export LC_ALL=C; S=/tmp/claude-1000/s/079682529310/scratchpad; n=$1; ts=$2; shift 2
P="2 boton 1;2.1 boton 0"; for t in $ts; do P="$P;$t foto $(printf %05.1f $t)"; done; P="$P;$t foto z;17.2 fin"
VIDAS=${VIDAS-$(printf '0,%.0s' $(seq 14))0} $S/foto.sh $n "$P" "$@" >/dev/null
cd $S/fotos/$n && montage [0-9]*.png -resize 480x -tile 4x -geometry +3+3 $S/fotos/$n.jpg; ls | wc -l
