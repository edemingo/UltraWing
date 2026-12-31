S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
export BIN=$S/torres/cape; . $S/capf.sh; unset TODOS ESCORP; export SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1 SINCASCO=1
v() { SIGUE=1 CAM=$2 YO=0,1.7,20 ESCENA="caza:Dagger 0 45 0 0" f a$1 "$P;3 foto a;3.1 fin" --plantilla $M --construcciones 0 --flota 0 --estrellas 0 --color-cielo "#6E6E6E" --modelo-cazas RedScorpion; }
v fr ${CF:--0.85,1.15,-1.05,0.05,0,0.0,55} & v ar ${CA:-0,0.32,2.1,0,0.02,0,50} & wait
v la 2.0,0.35,-0.1,0,0,0,50 & v ce ${CC:-0.5,0.3,-1.5,0,0,-0.1,50} & wait
