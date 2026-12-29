# cascos.sh "1 2 3": fotos de cada alternativa (0 = la de ahora)
S=/tmp/claude-1000/s/079682529310/scratchpad; G="2 boton 1;2.1 boton 0;2.9 foto a;3 fin"
una() { c=$1; v=$2; shift 2; [ $c != 0 ] && export CASCO=$c; env SINMARCA=1 QUIETOS=1 PARADA=1 "$@" $S/foto.sh cs$c$v "$G" --flota 0 >/dev/null; mv $S/fotos/cs$c$v/a.png $S/fotos/casco_$c$v.png; }
for c in $1; do
 ( una $c a SINNAVE=1 CAM=-230,150,-250,30,-15,85,42; una $c b SINNAVE=1 CAM=250,120,430,30,-10,130,42 ) & 
 ( una $c c SINNAVE=1 CAM=-330,-110,-120,30,-5,70,44; una $c d CAM=12,34,40,38,-2,190,62 ) &
 wait
done
