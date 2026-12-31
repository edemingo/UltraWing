S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd; . $S/capf.sh; unset TODOS
YO=0,6,0 QUIETOS=1 ESCENA="caza:Dagger -2 6.6 5 20;caza:RedScorpion 0.2 6.8 5 160;caza:Aguijon 2.2 6.5 5 20" f k1 "$P;3 foto a;3.1 fin" --plantilla $M --color-red-scorpion azul --color-disparos-red-scorpion verde &
RITMO=1 timeout 30 bash foto.sh g_k2 "$P;8 fin" --plantilla $M --multiplicador-cazas 300 --godMode 1 | grep "ms r" &
wait
