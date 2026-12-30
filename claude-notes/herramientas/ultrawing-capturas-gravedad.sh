. ./capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error\|JUNTO" | grep -v ultrawing.dat; }
JUNTO=mecha,0,3,5,-0.5 f fmecha "$P;3 foto a;3.6 foto b;4.2 foto c;4.8 foto d;5 fin" --plantilla $M &
YO=0,-54,75 f fpanza "$P;3 foto a;3.6 foto b;3.8 fin" --plantilla $M & wait
YO=-66,-6,40 f fcostado "$P;3 foto a;3.1 fin" --plantilla $M &
YO=-30,-22,60 f ftridente "$P;3 foto a;3.1 fin" --nave-capital Tridente --plantilla $M & wait
YO=0,-54,95 f fpunto "$P;2.2 raton 40 60;3 foto a;3.1 fin" --plantilla $M &
YO=0,3,-118 f flanza "$P;3 foto a;3.1 fin" --nave-capital Lanza --plantilla $M & wait
montage fotos/g_f{mecha/a,mecha/c,panza/a,costado/a,tridente/a,punto/a,lanza/a}.png -tile 2x -geometry 800x+4+4 fotos/gravedad/m1.jpg
