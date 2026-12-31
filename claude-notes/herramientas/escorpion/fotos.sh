S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd; . $S/capf.sh; unset TODOS ESCORP PARADA; R="--modelo-cazas RedScorpion"
G="2 boton 1;2.1 boton 0;2.9 foto a;3 fin"; Q="--plantilla $S/llano.txt --ortoedros 0 --flota 0"
case $1 in
menu) SINCASCO=1 PARADA=1 QUIETOS=1 SINMARCA=1 SINNAVE=1 POSA=1 YO=0,1.3,12 W=1920 H=1080 ESCENA="caza:Dagger 0 1.4 -12 210" RETRATO="0,-14,1.95,0,0,-12" f en_escorp "$G" $Q --estrellas 0 --color-cielo "#7B7E85" $R;;
prueba) export PARADA=1 SINMARCA=1
 (QUIETOS=1 ESCENA=" ;" SALE=2,0 LLEVA=0.7 CAM=20,4.4,61,14,1.4,76,50 YO=-16,2,20 f sh1 "$P;3 foto a;3.1 fin" --plantilla $M $R; QUIETOS=1 POSA=1 HERIDO=5 YO=0,4,-2.4 ESCENA="caza:Dagger -0.5 4.6 1.5 18" f sherido "$P;2.9 foto a;3.3 fin" --plantilla $M $R) &
 (QUIETOS=1 SINNAVE=1 POSA=1 YO=0,1.3,12 W=1920 H=1080 ESCENA="caza:Dagger 0.1 1.4 -12 215" RETRATO="0,-16,2.4,0,0.1,-12" f ev_Escorp "$G" $Q $R; YO=0,4,0 QUIETOS=1 ESCENA="caza:Dagger -2 5 14 200;caza:Dagger 1 6 24 160;caza:Dagger 0 4.6 9 30" f slejos "$P;2.9 foto a;3.3 fin" --plantilla $M $R) & wait;;
esac
