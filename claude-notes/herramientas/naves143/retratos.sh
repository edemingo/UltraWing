# retratos.sh nombre "RETRATO": las siete naves, de cerca, con su fondo gris
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/naves143/capt; . $S/capf.sh; unset TODOS; T=$1; R=$2; shift 2
i=0; for n in Arrow Claw Gunner Harpoon Falcon Kross FlatWing; do
SINCASCO=1 PARADA=1 QUIETOS=1 SINMARCA=1 YO=0,1.3,12 W=1920 H=1080 ESCENA="" RETRATO="$R" f ${T}_$n "2 boton 1;2.1 boton 0;2.9 foto a;3 fin" --plantilla $S/llano.txt --ortoedros 0 --flota 0 --estrellas 0 --color-cielo "#7B7E85" --nave $n "$@" &
i=$((i+1)); [ $((i%4)) = 0 ] && wait
done; wait
