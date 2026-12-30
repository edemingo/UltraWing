. /tmp/claude-1000/s/079682529310/scratchpad/capf.sh
i=0
for c in "Martillo:-70,-35,90:900:150" "Tridente:-45,-22,60:0:-60" "Manta:0,-50,20:0:-150" "Lanza:0,6,-120:0:0"; do IFS=: read n yo a b <<< "$c"
YO=$yo f n$n "$P;2.2 raton $((0)) $b;3 foto a;3.1 raton 700 0;3.5 foto b;3.6 raton 700 0;4 foto c;4.1 fin" --nave-capital $n --plantilla $M &
i=$((i+1)); [ $((i%2)) = 0 ] && wait
done; wait
montage fotos/g_nMartillo/*.png fotos/g_nTridente/*.png fotos/g_nManta/*.png fotos/g_nLanza/*.png -tile 3x -geometry 640x+4+4 fotos/fuera/v2.jpg
