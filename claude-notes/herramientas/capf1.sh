. /tmp/claude-1000/s/079682529310/scratchpad/capf.sh
g="$P;3 foto a;3.1 raton 700 0;3.5 foto b;3.6 raton 700 0;4 foto c;4.1 fin"
YO=-70,-8,60 f l1 "$g" --plantilla $M &
YO=0,-62,60 f l2 "$P;2.2 raton 0 -250;3 foto a;3.1 raton 700 0;3.5 foto b;3.6 raton 700 0;4 foto c;4.1 fin" --plantilla $M &
YO=60,-13,180 f l3 "$g" --plantilla $M &
wait
montage fotos/g_l1/*.png fotos/g_l2/*.png fotos/g_l3/*.png -tile 3x -geometry 640x+4+4 fotos/fuera/v1.jpg
