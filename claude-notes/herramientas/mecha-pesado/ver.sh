# ver.sh salida postura ojo hacia fov [postura ojo hacia fov...]
G=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/gv; cd $G/v
cargo build --release -q 2>&1 | grep -E "^error" -A9 | head -90; [ ${PIPESTATUS[0]} = 0 ] || exit 1
o=$1; shift; i=0; L=
while [ $# -ge 4 ]; do ./target/release/v ${C:-0} $1 $G/_$o$i.ppm ${W:-640} ${H:-800} "$2" "$3" $4 ${F:-7B7E85} & L="$L $G/_$o$i.ppm"; i=$((i+1)); shift 4; done; wait
montage $L -tile ${T:-3}x -geometry +3+3 $G/$o.png; rm $L
