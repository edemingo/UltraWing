. /tmp/claude-1000/s/079682529310/scratchpad/capf.sh
f() { n=$1; shift; timeout 30 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -i "panic\|error" | grep -v ultrawing.dat; }
YO=-66,-6,40 f fcostado "$P;2.2 raton 90 0;3 foto a;3.1 fin" --plantilla $M &
YO=0,-54,75 f fpanza "$P;2.2 raton 30 -210;3 foto a;3.1 fin" --plantilla $M &
wait
YO=-46,-14,60 f ftridente "$P;2.2 raton 0 -40;3 foto a;3.1 fin" --nave-capital Tridente --plantilla $M &
YO=0,3,-118 f flanza "$P;3 foto a;3.1 fin" --nave-capital Lanza --plantilla $M &
wait
# de cerca: el objetivo de la panza, entero
YO=0,-54,104 f fpunto "$P;2.2 raton 0 -230;3 foto a;3.1 fin" --plantilla $M &
YO=-83,-3,24 f ftorre "$P;2.2 raton 170 0;3 foto a;3.1 fin" --plantilla $M &
wait
montage fotos/g_f{costado,panza,tridente,lanza,punto,torre}/a.png -tile 2x -geometry 960x+4+4 fotos/fuera/v4.jpg
