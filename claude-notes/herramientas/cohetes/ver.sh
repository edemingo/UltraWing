S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/coh
cd $S/v && cargo build --release -q 2>&1 | grep -E "^error" -A9 | head -50
v(){ ./target/release/v k$1 $S/$2.ppm $3 $4 "$5" "0,0,0" $6 161b24 >/dev/null; }
for i in 0 1 2 3 4; do v $i a$i 1100 500 "-2.0,1.0,-1.9" 20 & v $i b$i 700 500 "-1.5,0.8,2.4" 21 & done; wait
cd $S; montage a0.ppm b0.ppm a1.ppm b1.ppm a2.ppm b2.ppm a3.ppm b3.ppm a4.ppm b4.ppm -tile 2x -geometry +2+2 m.png
