# ver.sh nave salida ojo hacia fov [ojo hacia fov ...] : hoja de 2 columnas
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/n7; cd $S/v
cargo build --release -q 2>&1 | grep -E "^error" -A9 | head -60; n=$1; o=$2; shift 2; i=0; L=
while [ $# -ge 3 ]; do ./target/release/v $n $S/_$o$i.ppm ${W:-800} ${H:-500} "$1" "$2" $3 ${F:-3a4150} & L="$L $S/_$o$i.ppm"; i=$((i+1)); shift 3; done; wait
montage $L -tile ${T:-2}x -geometry +3+3 $S/$o.png; rm $L
