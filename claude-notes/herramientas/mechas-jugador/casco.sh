S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; I="--idioma Inglés --godMode 1"
P="2.5 en 332 576 0;2.55 en 332 576 1;2.62 en 332 576 0"
i=0; for yo in -42,-6,120 -36,-14,90 0,-40,110 40,-8,80; do i=$((i+1)); (ESCENA="" TODOS=1 YO=$yo f k$i "$P;5.5 tecla W 1;6.5 foto a;8 foto b;8.3 fin" --plantilla $M --nave Bullhorn $I) & [ $i = 2 ] && wait; done; wait
