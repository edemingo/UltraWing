# v.sh: comprobación de las dos naves ya integradas
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd; . $S/capf.sh; unset TODOS ESCORP PARADA; export PARADA=1 QUIETOS=1 SINMARCA=1
G="$P;3 foto a;3.1 fin"
v() { SINCASCO=1 SIGUE=1 POSA=1 YO=0,1.7,20 CAM=$2 ESCENA="heli:$3 0 45 0 180" f $1 "$G" --plantilla $M --construcciones 0 --flota 0 --estrellas 0 --color-cielo "#7C808C"; }
(v va 0.95,0.7,-1.35,0,0,0,50 Cobra; v vb -0.95,0.7,1.35,0,0,0,50 Libelula; POSA=1 HERIDO=2 YO=0,4,-2.4 ESCENA="heli:Cobra -0.9 4.6 0.2 198;heli:Libelula 0.9 4.6 0.2 162" f vh "$G" --plantilla $M) &
(v vc 0.95,0.7,-1.35,0,0,0,50 Libelula; v vd -0.95,0.7,1.35,0,0,0,50 Cobra; ESCENA=" ;" SALE=2,0 LLEVA=0.7 CAM=20,4.4,61,14,1.4,76,50 YO=-16,2,20 f vg "$G" --plantilla $M) & wait
cd fotos; montage g_v{a,b,c,d,h,g}/a.png -tile 2x -geometry 800x450+2+2 $S/aero/v.png
