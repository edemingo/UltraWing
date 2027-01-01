S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; I="--idioma Inglés"
case $1 in
fuera) for k in 1 2 3 4 5; do ESCENA="" TODOS=1 PARADA=1 JUNTO=mecha,$k,3,5,-0.5 f mf$k "$P;3 foto a;3.6 foto b;4.2 foto c;4.4 fin" --plantilla $M $I; done;;
nh) export SINMARCA=1 QUIETOS=1 ESCENA=" ;"; SALE=2,0 LLEVA=0.7 CAM=20,4.4,61,14,1.4,76,50 YO=-16,2,20 f nh1 "$P;3 foto a;3.1 fin" --plantilla $M; SALE=1,1 LLEVA=2.4 CAM=39.5,3.2,168,35,1.7,179,50 YO=4,2,100 f nh2 "$P;3 foto a;3.1 fin" --plantilla $M
  (ARGS="--plantilla $S/vacio_aparte $I --vision-cazas 1" POSA=1 QUIETOS=1 PARADA=1 bash me.sh sen 30.5,2.6,0.0,30.5,2.0,9,54 "heli 3.4 2.4 3.4 25 descubre ; mecha 1.2 0 2.9 -20 -40 - ataca ; caza -1.0 2.4 3.6 60 busca ; heli -3.3 2.4 3.4 -25 alerta" 2.3 2.38 2.46) >/dev/null
  sed 's/mecha 2.5 0 3.6 20 -20 -;/mecha 2.5 0 3.6 20 -20 -;/' tb/escenas.sh > gv/tb4.sh; bash gv/tb4.sh 4;;
esac
