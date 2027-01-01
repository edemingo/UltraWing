# vistas.sh: una lámina por corbeta con sus seis vistas a la misma escala y una en perspectiva
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S/vistas; V=$S/torr/v/target/release/v; B=39414d
N=(Anvil Cyclops Moray Sentinel Mastiff Javelin Barracuda Nautilus); PX=${PX:-410}; export ANG=0,0 GAMA=0.86
v() { # fichero cual w h ojo arriba luz
  F=$(python3 -I -c "import math;print(2*math.degrees(math.atan($4/($PX*2*60))))")
  LUZ=$7 $V $2 $1.ppm $3 $4 "$5" "0,0,0" $F $B "$6" 2>/dev/null; }
L() { convert $1.ppm -font Ubuntu-Bold -pointsize 26 -fill white -gravity NorthWest -annotate +18+14 "$2" $1.png; rm $1.ppm; }
una() { i=$1; n=${N[$i]}; d=_$n
 v ${d}1 $i 960 480 -60,0,0 0,1,0 -0.7,1,-0.4; L ${d}1 "COSTADO IZQUIERDO"
 v ${d}2 $i 960 480 60,0,0 0,1,0 0.7,1,-0.4; L ${d}2 "COSTADO DERECHO"
 v ${d}3 $i 960 640 0,60,0 1,0,0 0.4,1,-0.4; L ${d}3 "ARRIBA"
 v ${d}4 $i 960 640 0,-60,0 -1,0,0 -0.4,-1,-0.4; L ${d}4 "ABAJO"
 v ${d}5 $i 640 500 0,0,-60 0,1,0 0.4,0.8,-0.8; L ${d}5 "DELANTE"
 v ${d}6 $i 640 500 0,0,60 0,1,0 0.4,0.8,0.8; L ${d}6 "DETRÁS"
 LUZ=-0.5,1,-0.5 $V $i ${d}7.ppm 640 500 "-3.6,1.1,-3.2" "0,0.0,0" 24 $B 2>/dev/null; L ${d}7 "CONJUNTO"
 convert \( -size 1920x80 xc:#20242c -font Ubuntu-Bold -pointsize 50 -fill white -gravity West -annotate +24+0 "${n^^}" \) \( ${d}1.png ${d}2.png +append \) \( ${d}3.png ${d}4.png +append \) \( ${d}5.png ${d}6.png ${d}7.png +append \) -append corbeta-$((i+1))-${n,,}.png; }
for i in 0 1 2 3 4 5 6 7; do una $i & done; wait; rm -f _*.png
