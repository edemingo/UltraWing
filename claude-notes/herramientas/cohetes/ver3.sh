S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/coh
cd $S/v && cargo build --release -q 2>&1 | grep -E "^error" -A9 | head -50
v(){ ./target/release/v k$1 $S/$2.ppm $3 $4 "$5" "$6" $7 161b24 2>/dev/null; }
for i in 0 1 2; do v $i c$i 1100 330 "-2.6,0.7,-0.9" "0,0,0.3" 11 & v $i d$i 480 330 "-0.75,0.3,-1.35" "0,0,-0.36" 15 & v $i e$i 480 330 "-0.6,0.3,1.3" "0,0,0.55" 20 & v $i g$i 680 260 "-3.2,0.9,-1.4" "0,0,0.2" 13 & done
v 3 g3 680 260 "-3.2,0.9,-1.4" "0,0,0.2" 13 & wait
cd $S; L="-gravity northwest -fill white -pointsize 22 -annotate +16+10"
convert c0.ppm \( d0.ppm -bordercolor "#39424f" -border 2 \) \( e0.ppm -bordercolor "#39424f" -border 2 \) -gravity center -background "#161b24" +append $L "1 · BOLT — liso, blanco, con un solo aro fino naranja" h0.png
convert c1.ppm \( d1.ppm -bordercolor "#39424f" -border 2 \) \( e1.ppm -bordercolor "#39424f" -border 2 \) -gravity center -background "#161b24" +append $L "2 · DART — gris metálico, cabeza oscura y cuatro aletas mínimas en la cola" h1.png
convert c2.ppm \( d2.ppm -bordercolor "#39424f" -border 2 \) \( e2.ppm -bordercolor "#39424f" -border 2 \) -gravity center -background "#161b24" +append $L "3 · LANCE — por tramos, cabeza negra con un sensor encendido en la punta" h2.png
for p in "3 EL DE AHORA" "0 BOLT" "1 DART" "2 LANCE"; do convert g${p%% *}.ppm -resize 515x $L "${p#* }" j${p%% *}.png; done
convert j3.png j0.png j1.png j2.png +append k.png
convert h0.png h1.png h2.png \( k.png -resize 2060x -gravity north -background "#161b24" -splice 0x34 -fill "#aab4c0" -pointsize 20 -annotate +0+8 "A la misma escala" \) -append -resize 1500x propuestas-cohetes-2.png
