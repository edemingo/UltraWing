# manual.sh 1|2: las capturas del manual de las Torres y las de cohetes desde la v1.53.0
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS CAM ESCENA; I="--idioma Inglés"; export PARADA=1
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
case $1 in
1) G() { SINNAVE=1 SINMARCA=1 QUIETOS=1 YO=20,8,34 CAM=5.5,4.9,31,-1.0,1.1,24.3,36 ESCENA="orto 0 0 $2" f gr$1 "$P;3.8 foto a;3.9 fin" --plantilla $M; }
 (G 0 0; G 1 0.25) & (G 2 0.5; G 3 0.95) & wait
 L() { SINNAVE=1 SINMARCA=1 YO=20,8,50 CAM=6.3,4.3,33,-1.0,1.0,40,34 ESCENA="lanza 0 $2 $3" f la$1 "$P;3.8 foto a;3.9 fin" --plantilla $M; }
 (L 0 0 0) & L 1 0.5 1; wait
 SINNAVE=1 SINMARCA=1 YO=20,8,34 CAM=5.5,4.6,31,-1.0,0.9,24.3,32 ESCENA="orto 0 0 0.25 rota" f n4 "$P;3.8 foto a;3.9 fin" --plantilla $M &
 SINMARCA=1 YO=-20,4.4,57 ESCENA="orto 2" CAM=4.5,5.2,59,1.5,1.8,70,56 f doble2 "$P;$(b 4 0.05 40)6.1 fin" --plantilla $M; wait;;
2) (YO=-25,2.6,60 ESCENA="orto 2" f mtorre "$P;3.6 foto a;3.7 fin" --plantilla $M $I) &
 (YO=-25,2.2,24 ESCENA="lanza 0" f mcohs "$P;$(b 3.6 0.07 12)4.9 fin" --plantilla $M $I); wait
 (TODOS=1 f mcons "$P;3 foto a;3.1 fin" --plantilla $S/esc/levels/default/mapa6.txt $I) &
 SINNAVE=1 SINMARCA=1 YO=-25,2.2,24 ESCENA="lanza 0" CAM=6.2,4.4,33,-0.6,1.0,40.4,40 f coh "$P;$(b 3.4 0.05 24)4.7 fin" --plantilla $M; wait;;
esac
