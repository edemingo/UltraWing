# ver.sh salida: las ocho, como en la foto
cd /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/corb/v && cargo build --release -q 2>&1 | grep -E "^error" -A9 | head -70; [ ${PIPESTATUS[0]} = 0 ] || exit 1
for i in ${MOD:-0 1 2 3 4 5 6 7}; do ./target/release/v $i ../_$i.ppm ${W:-960} ${H:-420} "${OJO:--3.6,0.75,-3.2}" "${HA:-0,0.02,0}" ${FOV:-19} ${F:-8a8a8a} & done; wait
montage $(for i in ${MOD:-0 1 2 3 4 5 6 7}; do echo ../_$i.ppm; done) -tile 2x -geometry +4+4 ../$1.png
