S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
export BIN=$S/torres/capd DAGGER=A; . $S/capf.sh; unset TODOS; export SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1 SINCASCO=1
v() { SIGUE=1 CAM=$2 YO=0,1.7,20 ESCENA="caza:Dagger 0 45 0 0" f f$1 "$P;3 foto a;3.1 fin" --plantilla $M --construcciones 0 --flota 0 --estrellas 0 --color-cielo "#244C66"; }
v fr ${CF:-0.72,0.68,-2.2,0,-0.02,-0.05,45} & v ce ${CC:-0.55,0.35,-1.1,0,-0.05,-0.05,45} & v la 2.4,0.1,0,0,0,0,45 & v ar 0.9,0.9,2.0,0,0,0,45 & wait
R=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/RecursosExternos/Modelos_enemigos/Naves/nave_enemiga_003.jpg
cd $S/fotos; convert g_ffr/a.png -crop 520x690+380+15 +repage -resize x960 $S/dagger/f1.png; convert $R -crop 470x600+0+10 +repage -resize x960 $S/dagger/f0.png
convert $S/dagger/f0.png $S/dagger/f1.png +append $S/dagger/compara.png
