# capt130.sh nombre...: capturas de la v1.30.0, sin laberinto (con la copia de copia3.sh). De dos en dos: con más a la vez se pierden clics
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; D=$S/esc/levels/default; M=$D/mapa1.txt; P="2 en 332 576 0;2.05 en 332 576 1;2.12 en 332 576 0"
f() { n=$1; shift; timeout 50 bash $S/foto.sh g_$n "$@" --idioma ${ID:-Inglés} 2>&1 | grep -i "panic\|error" | grep -v ultrawing.dat; }
source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
una() { case $1 in
alrededor) f setup-alrededor "$(clics c:794:576 c:148:398 m:450:80 f:a)";;
alrededor-es) ID=Español f setup-alrededor-es "$(clics c:794:576 c:148:398 m:450:80 f:a)";;
idioma) ID=Español f idioma "$(clics c:794:576 c:148:358 c:886:87 m:1000:400 f:a)";;
series) f series "$(clics c:486:576 m:1000:600 f:a)";;
portada) f portada "2 foto a;2.2 fin";;
tablero) f tablero "$(clics c:794:576 m:450:80 f:a)";;
combate) YO=0,4,0 PARADA=1 ESCENA="heli:Cobra 1.7 4.6 5 350;mecha -1.7 0 6 10 20;caza:Tenaza -1.3 5.3 5.5 10" f combate "$P;2.6 boton 1;2.75 foto a;2.85 foto b;2.95 foto c;3.05 foto d;3.15 foto e;3.25 foto f;3.4 fin" --plantilla $M;;
cubierta) RETRATO="145,-28,215,0,0,95" PARADA=1 QUIETOS=1 NIVEL=0 SINMARCA=1 SINNAVE=1 ESCENA="" f cubierta "$P;3 foto a;3.1 fin";;
turbina) RETRATO="148,-5,75,0,-14,8" PARADA=1 QUIETOS=1 NIVEL=0 SINMARCA=1 SINNAVE=1 ESCENA="" f turbina "$P;3 foto a;3.1 fin";;
fpunto) ESCENA="" TODOS=1 PARADA=1 YO=0,-54,104 f fpunto "$P;2.2 raton 0 -230;3 foto a;3.1 fin" --plantilla $M;;
laberinto) YO=0,14.5,14 f laberinto "$P;2.2 raton 0 150;3 foto a;3.1 fin" --plantilla $D/mapa6.txt --ortoedros 4 --laberinto 1;;
tunel) YO=-2.85,1.4,2.5 PARADA=1 QUIETOS=1 ESCENA="" f tunel "$P;3 foto a;3.1 fin" --plantilla $M --laberinto 1;;
canones) for n in Arrow Claw Harpoon Falcon Kross FlatWing Gunner; do YO=0,15,18 QUIETOS=1 ESCENA="" f c_$n "$P;3.30 boton 1;3.34 foto a;3.36 foto b;3.5 fin" --plantilla $M --nave $n; done;;
disparos) A() { YO=0,15,18 QUIETOS=1 ESCENA="" f d$1 "$P;3.30 $2 1;3.34 foto a;3.36 foto b;3.4 foto c;3.6 fin" --plantilla $M --nave Claw $3 $4 $5 $6; }
A bl boton --armas-claw Blaster,Ninguna,Ninguna; A ra boton --armas-claw Rapida,Ninguna,Ninguna; A tr boton --armas-claw Tridente,Ninguna,Ninguna; A ca boton --armas-claw Canon,Ninguna,Ninguna
A ro derecho --armas-avanzadas 1; A fr derecho --armas-avanzadas 1 --auxiliares-claw Ralentizador;;
misiles) YO=0,15,18 QUIETOS=1 ESCENA="" f misiles "$P;2.6 raton 260 -40;3.30 boton 1;3.33 foto a;3.35 foto b;3.37 foto c;3.6 fin" --plantilla $M --nave Gunner --armas-gunner Canon,Ninguna,Ninguna;;
freno) YO=0,2,0 PARADA=1 ESCENA="heli:Cobra 0.7 2.6 6 350" f freno "$P;8 foto a;11 foto b;14 foto c;17 foto d;20 foto e;20.2 fin" --plantilla $M --regeneracion-arrow 0 --escudo-arrow 1;;
huida) YO=0,2,0 PARADA=1 ESCENA="heli:Cobra 0 2.65 6 350" f huida "$P;2.3 boton 1;2.35 boton 0;$(b 2.6 0.1 9)3.6 fin" --plantilla $M;;
persecucion) YO=0,4,-2.4 PARADA=1 ESCENA="caza:Tenaza 0.8 4.7 8 180" f pers2 "$P;$(b 2.2 0.12 14)5 fin" --plantilla $M;;
mecha) YO=0,2.2,1 PARADA=1 ESCENA="ligero -1.6 0 4.8 10 10" f lmecha "$P;$(b 2.5 0.12 17)4.8 fin" --plantilla $M;;
fmecha) ESCENA="" JUNTO=ligero,${CU:-0},3,5,-0.5 TODOS=1 PARADA=1 f lfmecha "$P;3 foto a;3.6 foto b;4.2 foto c;4.4 fin" --plantilla $M;;
puntos) for v in ${V:-25 9 0}; do VIDAS=$v,25,25,25 YO=5,8,12 PARADA=1 QUIETOS=1 SINMARCA=1 SINNAVE=1 ESCENA="" f pt$v "$P;3.6 foto a;3.8 fin" --plantilla $M; done;;
flota) RETRATO="0,-11,230,0,35,70" PARADA=1 QUIETOS=1 NIVEL=5 SINMARCA=1 SINNAVE=1 ESCENA="" f flota "$P;3 foto a;3.1 fin";;
capitales) for c in ${CS:-Daga Martillo Tridente Manta Lanza}; do RETRATO="145,-28,${K:-290},0,-20,${Kz:-80}" PARADA=1 QUIETOS=1 NIVEL=0 SINMARCA=1 SINNAVE=1 ESCENA="" f k$c "$P;3 foto a;3.1 fin" --nave-capital $c --flota 0; done;;
puente) Y=${Y:-0,22,205}; YO=$Y PARADA=1 QUIETOS=1 SINMARCA=1 SINNAVE=1 ESCENA="" f pu1 "$P;3 foto a;3.1 fin" --plantilla $M
VIDAS=0,0,0,0,0,0,20,0,20,0,20,20,0,20,20,0,20 YO=$Y PARADA=1 QUIETOS=1 SINMARCA=1 SINNAVE=1 ESCENA="" f pu2 "$P;4.6 foto a;4.7 fin" --plantilla $M;;
trepa) SIGUE=1 CAM=${CAM:-3.4,1.2,-3.2,0,0,0,50} SINMARCA=1 PARADA=1 YO=0,17,14 ESCENA="ligero 6 0 14 180" f ${T:-ltrepa} "$P;$(b 2.6 0.5 40)23 fin" --plantilla $M;;
esac; }
b() { python3 -I -c "
import sys;a,p,n=float(sys.argv[1]),float(sys.argv[2]),int(sys.argv[3])
print(''.join(f'{a+i*p:.2f} foto {i:02d};' for i in range(n)))" $1 $2 $3; }
for x in "$@"; do una $x; done
