# fotos.sh 1|2|3: las capturas del manual y del menú en las que salen los aerodeslizadores (con capd de copia3.sh)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
I="--idioma Inglés"; G="2 boton 1;2.1 boton 0;2.9 foto a;3 fin"; Q="--plantilla $S/llano.txt --ortoedros 0 --flota 0"
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
case $1 in
1) export QUIETOS=1 SINMARCA=1 SINNAVE=1 POSA=1 YO=0,1.3,12 W=1920 H=1080 PARADA=1
 menu() { SINCASCO=1 ESCENA="heli:$1 0 1.4 -12 ${3:-222}" RETRATO="0,-13.6,2.75,0,0,-12" f en_$2 "$G" $Q --estrellas 0 --color-cielo "#7B7E85"; }
 par() { ESCENA="heli:$1 0.1 1.4 -12 ${3:-218}" RETRATO="0,-16,2.4,0,0.1,-12" f ev_$2 "$G" $Q; }
 (menu Cobra co; par Cobra co) & (menu Libelula li; par Libelula li) & wait;;
2) (f alre "$(clics c:794:576 c:148:398 m:450:80 f:a)" $I; f nive "$(clics c:794:576 c:148:632 c:691:162 c:478:226 f:a)" $I) &
 (YO=0,2,0 PARADA=1 ESCENA="heli:Cobra 0 2.65 6 350" f huida "$P;2.3 boton 1;2.35 boton 0;$(b 2.6 0.1 9)3.6 fin" --plantilla $M $I
  YO=0,6,0 PARADA=1 QUIETOS=1 ESCENA="heli:Cobra 0 6.65 5 20;caza:Dagger -2.2 6.7 6 20" f escudos "$P;2.6 derecho 1;3.3 foto a;3.5 foto b;3.6 derecho 0;3.7 fin" --plantilla $M $I) & wait;;
3) YO=0,2,0 PARADA=1 ESCENA="heli:Cobra 0.7 2.6 6 350" f freno "$P;8 foto a;11 foto b;14 foto c;17 foto d;20 foto e;20.2 fin" --plantilla $M $I --regeneracion-arrow 0 --escudo-arrow 1 &
 TODOS=1 PARADA=1 YO=-25,2.2,24 f cohs "$P;$(b 3.6 0.2 5)5 fin" --plantilla $M $I & wait;;
esac
[ "$1" = 4 ] && { (f nive "$(clics c:794:576 c:148:679 m:1000:620 f:a)" $I; f aeroset "$(clics c:794:576 c:148:448 c:148:285 m:1000:560 f:a)" $I; f aeroes "$(clics c:794:576 c:148:448 c:148:285 m:1000:560 f:a)" --idioma Español --modelo-helicopteros Libelula) &
 (PARADA=1 QUIETOS=1 POSA=1 SINMARCA=1 SINNAVE=1 YO=0,1.6,-2.5 ESCENA="heli:Cobra 2.35 1.95 4.9 ${EH:-40};mecha 0.95 0 3.9 20 -20 FF4628;ligero -0.95 0 3.9 -20 20 FF4628;caza:Dagger -2.3 2.25 3.4 -25" CAM=30.0,1.5,0.9,30.0,1.35,6.7,50 f enem "$P;2.4 foto a;2.9 fin" --plantilla $M
  ESCENA="" TODOS=1 PARADA=1 YO=-25,2.2,24 f cohs "$P;$(b 3 0.3 7)5.2 fin" --plantilla $M $I) & wait; }
