# mech.sh NOMBRE MODELO GUION [args]: un mecha del jugador en el juego
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA
n=$1; m=$2; g=$3; shift 3; f $n "$P;$g" --plantilla ${MAPA:-$M} --nave $m "$@"
