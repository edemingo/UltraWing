. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
export BIN=$S/torres/cap2
YO=0,-54,75 f fpanza "$P;3 foto a;3.2 fin" --plantilla $M &
YO=-66,-6,40 f fcostado "$P;3 foto a;3.1 fin" --plantilla $M & wait
YO=-30,-22,60 f ftridente "$P;3 foto a;3.1 fin" --nave-capital Tridente --plantilla $M &
YO=0,-54,95 f fpunto "$P;2.2 raton 40 60;3 foto a;3.1 fin" --plantilla $M & wait
