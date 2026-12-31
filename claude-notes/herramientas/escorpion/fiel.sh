S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
export BIN=$S/torres/cape ESCORP=1; . $S/capf.sh; unset TODOS; export SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1 SINCASCO=1
v() { SIGUE=1 CAM=$2 YO=0,1.7,20 ESCENA="caza:Dagger 0 45 0 0" f e$1 "$P;3 foto a;3.1 fin" --plantilla $M --construcciones 0 --flota 0 --estrellas 0 --color-cielo "#B9BCC4"; }
v fr ${CF:-1.35,0.42,-1.75,0.02,-0.04,-0.02,45} & v ce ${CC:-0.75,0.3,-1.3,0.05,-0.05,-0.25,45} & wait
v la 2.3,0.15,-0.1,0,0,0,45 & v ar 1.0,1.0,1.8,0,-0.03,0,45 & v fe 0,0.12,-2.3,0,-0.03,0,45 & wait
A=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/RecursosExternos/Modelos_enemigos/Naves/nave_enemiga_005.jpg
cd $S/fotos; convert $A -resize 800x800 $S/escorpion/f0.png; convert g_efr/a.png -crop ${RC:-720x720+280+0} +repage -resize 800x800 $S/escorpion/f1.png; convert $S/escorpion/f0.png $S/escorpion/f1.png +append $S/escorpion/compara.png
montage g_ece/a.png g_ela/a.png g_ear/a.png g_efe/a.png -tile 2x -geometry 960x540+3+3 $S/escorpion/cuatro.png
