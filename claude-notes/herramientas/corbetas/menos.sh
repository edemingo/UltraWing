# menos.sh: la misma corbeta con todas las armas y con menos, para el manual
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
cd $S; export BIN=$S/corb55/capt; . $S/capf.sh; export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;" SINMARCA=1 SINNAVE=1 YO=0,10,120 CAM=${2:-70,13,93,85,5,117,40}; unset TODOS
m=${1:-Nautilus}; k=$(echo $m | tr A-Z a-z); G="$P;3 foto a;3.1 fin"; X="--plantilla $M --modelo-corbeta-derecha $m"
f ma "$G" $X & f mb "$G" $X --canones-$k 2 --lanzaderas-$k 1 --torretas-$k 2 --cupulas-$k 0 & wait
montage fotos/g_m[ab]/a.png -resize 960x -tile 2x1 -geometry +2+0 -background black corb55/menos.png
