# manual.sh 1|2|3: las capturas del manual en las que sale el círculo del estado, y las del turbo (turbo/capt, de copia3.sh)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/turbo/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
D=$S/esc/levels/default; I="--idioma Inglés"
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
case $1 in
1) (f mportada "2 foto a;2.2 fin" $I; f mpausa "$P;3 tecla Escape 1;3.1 tecla Escape 0;3.6 foto a;3.7 fin" $I
    f mturbo_setup "$(clics c:794:576 c:148:448 c:148:250 c:170:500 m:1000:560 f:a)" $I) &
   (export PARADA=1; YO=0,4,0 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20;caza:Dagger -1.3 5.3 5.5 10" f mcombate "$P;2.6 boton 1;$(b 2.75 0.1 6)3.4 fin" --plantilla $M $I
    YO=0,4,-2.4 ESCENA="caza:Dagger 0.8 4.7 8 180" f mpers "$P;$(b 2.2 0.2 18)6 fin" --plantilla $M $I
    YO=0,6,0 QUIETOS=1 LENTOS=1 ESCENA="heli:Cobra 1.2 6.8 5 20;caza:Dagger -1.3 6.7 5 20" f mralen "$P;2.4 tecla E 1;2.45 tecla E 0;2.6 derecho 1;2.7 derecho 0;3 foto a;3.1 fin" --plantilla $M --armas-avanzadas 1 $I) & wait;;
2) (ESCENA="" YO=0,0.9,10 f mroz "$P;2.2 raton 0 70;$(b 2.8 0.07 20)4.4 fin" --plantilla $M $I
    ESCENA="" TODOS=1 PARADA=1 YO=-25,2.2,24 f mcohs "$P;$(b 3 0.2 9)5.2 fin" --plantilla $M $I
    PARADA=1 YO=20,8,50 ESCENA="orto 3 0.62" f mtorre "$P;3.6 foto a;3.7 fin" --plantilla $M $I) &
   (YO=0,14.5,14 TODOS=1 f mcons "$P;2.2 raton 0 150;3 foto a;3.1 fin" --plantilla $D/mapa6.txt $I
    YO=0,14.5,14 TODOS=1 f mlab "$P;2.2 raton 0 150;3 foto a;3.1 fin" --plantilla $D/mapa6.txt --ortoedros 4 --laberinto 1 $I
    YO=-2.85,1.4,2.5 PARADA=1 QUIETOS=1 ESCENA="" f mtunel "$P;3 foto a;3.1 fin" --plantilla $M --laberinto 1 $I) & wait;;
3) export ESCENA="" TODOS=1 PARADA=1
   (YO=-66,-6,40 f mcostado "$P;3 foto a;3.1 fin" --plantilla $M $I; YO=0,-54,75 f mpanza "$P;2.2 raton 30 -210;3 foto a;3.1 fin" --plantilla $M $I
    YO=-30,-22,60 f mtrid "$P;3 foto a;3.1 fin" --nave-capital Tridente --plantilla $M $I) &
   (YO=0,3,-118 f mlanza "$P;3 foto a;3.1 fin" --nave-capital Lanza --plantilla $M $I; YO=0,-54,104 f mpunto "$P;2.2 raton 0 -230;3 foto a;3.1 fin" --plantilla $M $I
    JUNTO=mecha,0,3,5,-0.5 f mfmecha "$P;3 foto a;3.6 foto b;4.2 foto c;4.4 fin" --plantilla $M $I) & wait;;
4) unset PARADA TODOS; export ESCENA=""
   (YO=0,4,0 f mboost "$P;2.4 tecla W 1;2.7 tecla Space 1;$(b 3.4 0.3 8)6 fin" --plantilla $M $I) &
   (YO=0,4,0 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20" f mestado "$P;2.3 foto lleno;$(b 2.8 0.1 8)3.6 tecla Space 1;$(b 3.7 0.15 24 | sed "s/foto /foto t/g")7.5 fin" --plantilla $M --velocidad-arrow 1 --velocidad-turbo 100 $I) & wait;;
esac
