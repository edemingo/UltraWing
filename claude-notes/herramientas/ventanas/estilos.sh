# estilos.sh: ventanas.jpg (el mismo rincón con cada estilo) y setup-espacio.jpg
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/vent/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
for e in Continua Ventanal Corte; do SINNAVE=1 SINMARCA=1 ESCENA=" ;" YO=0,30,0 CAM=26.5,2.6,3,33.5,1.5,10.5,46 f v_$e "$P;2.6 foto a;2.7 fin" --plantilla $M --ventanas $e & done
f setup-espacio "$(clics c:794:576 c:148:314 m:450:80 f:a)" --idioma Inglés & wait
