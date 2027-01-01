# escenas.sh: las capturas del manual en las que sale el mecha (gv, v1.48.0), con la copia de copia3.sh en tb/capt
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; I="--idioma Inglés"; D=$S/esc/levels/default
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
V="--vision-tanques 1 --vision-ligeros 1"
for g in "$@"; do case $g in
1) (SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1 ESCENA="mecha 1.5 0 3.0 200 180 - ;mecha 0 0 3.1 -62 -70 FF4FD0 anda;mecha -1.5 0 3.0 -20 -10 -" CAM=30.0,1.5,0.4,30.0,0.85,6.7,42 f mechs "$P;2.6 foto a;2.9 fin" --plantilla $M $I $V) &
   (YO=0,2.2,1 PARADA=1 ESCENA="mecha -1.6 0 4.8 10 10" f mecha "$P;$(b 2.5 0.12 17)4.8 fin" --plantilla $M $I
    export PARADA=1; YO=0,4,0 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20;caza:Dagger -1.3 5.3 5.5 10" f mcombate "$P;2.6 boton 1;$(b 2.75 0.1 6)3.4 fin" --plantilla $M $I) & wait;;
2) (ESCENA="" TODOS=1 PARADA=1 JUNTO=mecha,0,3,5,-0.5 f mfmecha "$P;3 foto a;3.6 foto b;4.2 foto c;4.4 fin" --plantilla $M $I) &
   (YO=0,5,0 QUIETOS=1 ESCENA="mecha 0.3 0 -9.6 160 - ;mecha -3.4 0 -12 215 - ;mecha 3.9 0 -12.4 190 -" f bombas "$P;2.2 tecla Q 1;2.25 tecla Q 0;2.32 tecla Q 1;2.4 tecla Q 0;2.6 foto a;2.7 foto b;2.72 boton 1;2.78 boton 0;$(b 2.9 0.07 8)3.6 fin" --plantilla $S/llano.txt --nave Claw $I) & wait;;
3) (SIGUE=1 CAM=-2.9,1.2,-2.4,0,0,0,50 SINMARCA=1 PARADA=1 YO=0,17,14 ESCENA="mecha 6 0 14 180" f trepa2 "$P;$(b 2.6 0.35 58)23.2 fin" --plantilla $M);;
esac; done
