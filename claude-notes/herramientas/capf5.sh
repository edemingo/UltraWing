. /tmp/claude-1000/s/079682529310/scratchpad/capf.sh
unset PARADA
# de la cubierta, por el borde, hasta la panza
g="$( (echo "2.2 tecla W 1"; echo "2.6 raton 300 0"; echo "7 raton 0 420"; echo "12.5 raton -660 -420"; echo "16 raton 0 -90"; for i in $(seq 0 15); do echo "$(echo "3+$i*1.1"|bc) foto f$(printf %02d $i)"; done; echo "20.2 fin") | LC_ALL=C sort -n | tr '\n' ';' | sed 's/;$//')"
YO=-26,14,70 f vuelo "$P;$g" --plantilla $M --godMode 1 &
wait
montage fotos/g_vuelo/*.png -tile 4x -geometry 480x+3+3 fotos/fuera/vuelo.jpg
