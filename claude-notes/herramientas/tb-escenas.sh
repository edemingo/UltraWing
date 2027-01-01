# escenas.sh GRUPO...: las capturas de los tanques bípedos (con la copia de copia3.sh en tb/capt)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA
D=$S/esc/levels/default; I="--idioma Inglés"; V="--vision-bipedos 1 --vision-acorazados 1 --vision-tanques 1 --vision-ligeros 1"
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
for g in "$@"; do case $g in
1) (export SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1
   ESCENA="bipedo 1.75 0 3.4 225 225 - ;bipedo 0 0 3.6 325 325 - ;bipedo -1.75 0 3.4 90 90 -" CAM=30.0,1.4,0.5,30.0,0.95,6.7,45 f bip "$P;2.6 foto a;2.9 fin" --plantilla $M $I $V &
   ESCENA="acorazado 1.9 0 3.4 225 225 - ;acorazado 0 0 3.6 325 325 - ;acorazado -1.9 0 3.4 90 90 -" CAM=30.0,1.5,0.2,30.0,1.0,6.7,45 f aco "$P;2.6 foto a;2.9 fin" --plantilla $M $I $V & wait
   ESCENA="heli:Cobra 3.1 2.5 4.6 20;mecha 2.3 0 3.6 20 -20 FF4628;ligero 0.9 0 3.6 -20 20 FF4628;bipedo -0.6 0 3.6 -20 -20 - ;acorazado -2.3 0 3.6 -20 -20 - ;caza:Dagger -3.2 2.5 4.6 -25" CAM=30.0,1.4,0.0,30.0,1.3,6.7,50 f enem "$P;2.6 foto a;2.9 fin" --plantilla $M $I);;
2) YO=0,1.6,1 PARADA=1 ESCENA="bipedo -1.6 0 4.8 10 10" f tbip "$P;$(b 2.5 0.12 40)7.5 fin" --plantilla $M $I --escudo-arrow 0 &
   YO=0,1.6,1 PARADA=1 ESCENA="acorazado -1.6 0 4.8 10 10" f taco "$P;$(b 2.5 0.12 50)8.7 fin" --plantilla $M $I --escudo-arrow 0 & wait;;
4) (export SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1
   ESCENA="heli:Cobra 3.1 2.5 4.6 20;mecha 2.5 0 3.6 20 -20 -;ligero 0.95 0 3.7 300 300 -;bipedo -0.7 0 3.6 -20 -20 - ;acorazado -2.4 0 3.6 -20 -20 - ;caza:Dagger -3.2 2.5 4.6 -25" CAM=30.0,1.5,0.6,30.0,1.3,6.7,50 f enem "$P;2.6 foto a;2.9 fin" --plantilla $M $I $V --vision-helicopteros 1 --vision-dagger 1 --lentitud-ligeros 90 --lentitud-tanques 90 --lentitud-bipedos 90 --lentitud-acorazados 90);;
5) YO=0,1.2,2 PARADA=1 ESCENA="bipedo -0.9 0 7 10 10;acorazado 1.1 0 7.5 350 350" f tdos "$P;$(b 2.5 0.1 60)8.7 fin" --plantilla $M $I --escudo-arrow 0 --atacantes 4;;
3) SIGUE=1 CAM=3.4,1.2,-3.2,0,0,0,50 SINMARCA=1 PARADA=1 YO=0,17,14 ESCENA="bipedo 6 0 14 180" f btrepa "$P;$(b 2.6 0.5 40)23 fin" --plantilla $M --laberinto 1;;
esac; done
