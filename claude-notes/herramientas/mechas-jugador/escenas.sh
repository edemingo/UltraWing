# mech/escenas.sh: las capturas del manual de los mechas del jugador en acción
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; I="--idioma Inglés --godMode 1"
P="2.5 en 332 576 0;2.55 en 332 576 1;2.62 en 332 576 0"
i=0; for m in Bullhorn Bruiser Rampart Warden; do case $m in Rampart) q=1;; *) q=2;; esac
Q=$(python3 -I -c "print(''.join(f'{6.3+.2*i:.2f} tecla Q 1;{6.38+.2*i:.2f} tecla Q 0;' for i in range($q)))")
(SIGUE=yo CAM=-2.3,1.6,-2.9,0,0.85,0,42 SINMARCA=1 f w$m "$P;5.6 boton 1;5.95 foto a;5.98 foto b;6.01 foto c;6.04 foto d;6.1 boton 0;${Q}6.9 boton 1;7.14 foto e;7.17 foto f;7.2 foto g;7.24 foto h;7.3 boton 0;7.5 fin" --plantilla $M --nave $m $I) & i=$((i+1)); [ $i = 2 ] && wait; done; wait
(f vsube "$P;5.2 tecla Space 1;5.7 foto a;6.0 foto b;6.4 foto c;7 fin" --plantilla $M --nave Warden $I) &
(f vcorre "$P;5 tecla W 1;5.1 tecla Space 1;5.8 foto a;6.1 foto b;6.4 foto c;7 fin" --plantilla $M --nave Bruiser $I) & wait
