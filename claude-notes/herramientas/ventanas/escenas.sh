# escenas.sh GRUPO...: las capturas del manual en las que se ven edificios, Torres o naves capitales y que no hace naves143/manual.sh ni hud.sh
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/vent/capt; . $S/capf.sh; unset TODOS PARADA ESCENA
D=$S/esc/levels/default; I="--idioma Inglés"
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
for g in "$@"; do case $g in
1) (export SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1
    ESCENA="heli:Cobra 2.2 2.3 4.5 20;mecha 0.95 0 3.6 20 -20 FF4628;ligero -0.95 0 3.4 -20 20 FF4628;caza:Dagger -2.4 2.2 4.5 -25" CAM=30.0,1.4,0.9,30.0,1.3,6.7,50 f enem "$P;2.6 foto a;2.9 fin" --plantilla $M $I
    ESCENA="ligero 1.35 0 3.6 215 215 - ;ligero 0 0 3.6 95 95 - ;ligero -1.35 0 3.6 -5 5 FF4628" CAM=30.0,1.4,0.6,30.0,1.0,6.7,42 f ligs "$P;2.6 foto a;2.9 fin" --plantilla $M $I --vision-ligeros 1 --vision-tanques 1
    ESCENA="mecha 1.45 0 3.6 200 180 - ;mecha 0 0 3.6 -62 -70 FF4FD0 anda;mecha -1.45 0 3.6 -20 -10 -" CAM=30.0,1.5,0.4,30.0,0.9,6.7,42 f mechs "$P;2.6 foto a;2.9 fin" --plantilla $M $I --vision-ligeros 1 --vision-tanques 1
    unset PARADA POSA; export ESCENA=" ;"; SALE=2,0 LLEVA=0.7 CAM=20,4.4,61,14,1.4,76,50 YO=-16,2,20 f nh1 "$P;3 foto a;3.1 fin" --plantilla $M; SALE=1,1 LLEVA=2.4 CAM=39.5,3.2,168,35,1.7,179,50 YO=4,2,100 f nh2 "$P;3 foto a;3.1 fin" --plantilla $M) &
   (bash capt130.sh cubierta turbina flota puente; V=25 bash capt130.sh puntos) & (V="9 0" bash capt130.sh puntos; bash capt130.sh capitales) & wait;;
2) G() { SINNAVE=1 SINMARCA=1 QUIETOS=1 PARADA=1 YO=-10,14,40 ESCENA="orto 2 0 $2" CAM=5.4,6.6,63.5,-1.6,3.5,72,34 f gr$1 "$P;3.4 foto a;3.6 fin" --plantilla $M; }
   (G 0 0; G 1 0.25) & (G 2 0.5; G 3 0.95) & wait
   YO=-20,6.4,57 PARADA=1 ESCENA="orto 2" CAM=2,9.5,55,2,5,68,60 SINMARCA=1 f doble2 "$P;$(b 4 0.05 48)6.6 fin" --plantilla $M &
   CANON=1 SINNAVE=1 SINMARCA=1 YO=-21,6,62 CAM=6.5,8.2,63,-1.2,4.2,72,30 f n4 "$P;3.4 foto a;3.6 fin" --plantilla $M &
   (ARGS="--plantilla $S/vacio_aparte $I --vision-cazas 1" POSA=1 QUIETOS=1 PARADA=1 bash me.sh sen 30.5,2.6,0.0,30.5,2.0,9,54 "heli 3.4 2.4 3.4 25 descubre ; mecha 1.2 0 2.9 -20 -40 - ataca ; caza -1.0 2.4 3.6 60 busca ; heli -3.3 2.4 3.4 -25 alerta" 2.3 2.38 2.46) >/dev/null & wait;;
3) CAM=-3.4,1.4,-3.2,0,0,0,50 T=trepa2 bash capt130.sh trepa & T=ltrepa bash capt134.sh trepa & wait;;
esac; done
