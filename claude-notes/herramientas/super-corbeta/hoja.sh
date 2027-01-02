cd $(dirname $0); V=v/target/release/v; B=39414d; F=Ubuntu-Bold
L() { convert $1.ppm -font $F -pointsize 24 -fill white -gravity NorthWest -annotate +16+12 "$2" $1.png; rm $1.ppm; }
$V n a.ppm 800 1100 "-1.75,2.15,2.35" "0.06,-0.1,0.12" 37 10131a "-0.50,0.9,-0.38" 2>/dev/null && L a "COMO EN LA FOTO" &
$V n b.ppm 1100 620 "-2.9,1.1,-2.5" "0,0,0.05" 24 $B 2>/dev/null && L b "DELANTE" &
$V n b2.ppm 1100 620 "2.6,-1.5,-2.3" "0,0,0.05" 25 $B 2>/dev/null && L b2 "POR DEBAJO" &
ANG=0,0 $V t2 c.ppm 550 440 "-7,3.2,-9" "0,0,-1" 34 $B 2>/dev/null && L c "TORRETA DEL COSTADO" &
ANG=0,12 $V t3 d.ppm 550 440 "-7,3.2,-9" "0,0,-1" 34 $B 2>/dev/null && L d "LA MISMA, GIRADA 90º" &
v() { Z=$(python3 -I -c "import math;print(2*math.degrees(math.atan($3/(390*2*60))))"); $V n $1.ppm $2 $3 "$4" 0,0,0.05 $Z $B "$5" 2>/dev/null; L $1 "$6"; }
v e 960 400 -60,0,0.05 0,1,0 COSTADO &
v f 960 480 0,60,0.05 1,0,0 ARRIBA &
v g 960 480 0,-60,0.05 -1,0,0 ABAJO &
v h 480 400 0,0,-60 0,1,0 DELANTE & v i 480 400 0,0,60 0,1,0 DETRÁS & wait
