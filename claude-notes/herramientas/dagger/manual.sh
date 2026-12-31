# manual.sh: las capturas del manual en las que salen cazas (con la copia de copia3.sh y el binario torres/capd)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
E="c:794:576 c:148:448 c:148:285"; I="--idioma Inglés"
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
case $1 in
1) (f nsetup "$(clics $E c:170:389 m:1000:560 f:a)" $I; f narmas "$(clics $E c:605:76 m:1000:560 f:a)" $I; f nliger "$(clics $E c:170:424 c:605:76 m:1000:560 f:a)" $I) &
 (f ncohet "$(clics $E c:170:549 c:605:76 m:1000:560 f:a)" $I; f nhang "$(clics $E c:170:590 m:1000:560 f:a)" $I; f ncazas "$(clics $E c:170:467 m:1000:560 f:a)" $I) & wait;;
2) export PARADA=1
 (YO=0,4,0 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20;caza:Dagger -1.3 5.3 5.5 10" f combate "$P;2.6 boton 1;$(b 2.75 0.1 6)3.4 fin" --plantilla $M $I
  YO=0,6,0 QUIETOS=1 LENTOS=1 ESCENA="heli:Cobra 1.2 6.8 5 20;caza:Dagger -1.3 6.7 5 20" f ralentizador "$P;2.4 tecla E 1;2.45 tecla E 0;2.6 derecho 1;2.7 derecho 0;3 foto a;3.1 fin" --plantilla $M --armas-avanzadas 1 $I) &
 (YO=0,4,-2.4 ESCENA="caza:Dagger 0.8 4.7 8 180" f pers2 "$P;$(b 2.2 0.12 14)5 fin" --plantilla $M $I
  SINMARCA=1 QUIETOS=1 ESCENA="heli:Cobra 2.2 2.3 4.5 20;mecha 0.95 0 3.6 20 -20 FF4628;ligero -0.95 0 3.4 -20 20 FF4628;caza:Dagger -2.4 2.5 4.5 20" CAM=30.0,1.3,3.0,30.0,1.15,6.7,50 f enem "$P;2.6 foto a;2.9 fin" --plantilla $M) & wait;;
3) export PARADA=1
 (ESCENA="" TODOS=1 YO=0,-54,75 f fpanza "$P;2.2 raton 30 -210;3 foto a;3.1 fin" --plantilla $M $I; ESCENA="" TODOS=1 YO=0,-54,104 f fpunto "$P;2.2 raton 0 -230;3 foto a;3.1 fin" --plantilla $M $I) &
 (QUIETOS=1 SINMARCA=1 ESCENA=" ;" SALE=2,0 LLEVA=0.7 CAM=20,4.4,61,14,1.4,76,50 YO=-16,2,20 f nh1 "$P;3 foto a;3.1 fin" --plantilla $M; QUIETOS=1 SINMARCA=1 ESCENA=" ;" SALE=1,1 LLEVA=2.4 CAM=39.5,3.2,168,35,1.7,179,50 YO=4,2,100 f nh2 "$P;3 foto a;3.1 fin" --plantilla $M) & wait
 export QUIETOS=1 SINMARCA=1 SINNAVE=1 POSA=1 YO=0,1.3,12 W=1920 H=1080; for m in Dagger:-1.6:210 Tenaza:0.1:215 Aguijon:1.6:215; do IFS=: read a b c <<< $m; ESCENA="caza:$a $b 1.4 -12 $c" RETRATO="0,-16,2.4,0,0.1,-12" f ev_$a "2 boton 1;2.1 boton 0;2.9 foto a;3 fin" --plantilla $S/llano.txt --ortoedros 0 --flota 0 --modelo-cazas $a & done; wait;;
esac
