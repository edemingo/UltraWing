S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
cd $S; export BIN=$S/corb/capt; . ./capf.sh; unset TODOS PARADA ESCENA; export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;"
p() { V="--tamano-corbetas $2 --separacion-corbetas $3 --distancia-corbetas $4 --encima-corbetas $5 --idioma Español --modelo-corbeta-izquierda Moray --modelo-corbeta-derecha Barracuda --vida-arrow 100 --escudo-arrow 100"
YO=0,12,60 f pe$1 "$P;3 foto a;3.1 fin" --plantilla $M $V
YO=0,12,60 f pa$1 "$P;18 foto a;18.3 foto b;18.6 foto c;18.7 fin" --plantilla $M $V --activar-corbetas 0; }
p 0 5 45 26 80 & p 1 10 3 20 8 & p 2 13 2.5 26 9 & p 3 16 2 32 10 & wait

cd fotos; i=0; for t in "AHORA (1.45.0): 5 veces tu nave" "PROPUESTA 1: 10 veces tu nave, el doble" "PROPUESTA 2: 13 veces tu nave" "PROPUESTA 3: 16 veces tu nave, más del triple"; do
for x in e a; do [ $x = e ] && q="en escolta" || q="atacando"; convert g_p$x$i/a.png -resize 940x -gravity north -background "#10141c" -splice 0x34 -fill white -pointsize 21 -annotate +0+5 "$t · $q" $S/corb/z$i$x.png; done; i=$((i+1)); done
montage $S/corb/z{0,1,2,3}{e,a}.png -tile 2x -geometry +3+3 -background black $S/corb/propuestas.png
