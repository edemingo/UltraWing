# giran.sh: 45 fotos de media vuelta de las palas, de cerca y de lejos, de las dos versiones
export LC_ALL=C S=/tmp/claude-1000/s/079682529310/scratchpad
G="2 boton 1;2.1 boton 0"; for i in $(seq 0 46); do G="$G;$(awk "BEGIN{print 2.75+$i*0.1}") foto $(printf %02d $i)"; done; G="$G;7.6 fin"
for v in 6 7; do for c in "c -22,2,-88,31,-15,0,46" "a -150,75,-190,34,-12,60,44"; do set -- $c
 env CASCO=$v PASOS=1 SINMARCA=1 SINNAVE=1 QUIETOS=1 PARADA=1 CAM=$2 $S/foto.sh gira$v$1 "$G" --flota 0 >/dev/null & done; done; wait
