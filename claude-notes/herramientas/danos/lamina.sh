# lamina.sh: las tres laminas, una por propuesta: filas = enemigos, columnas = poco, medio y mucho daño
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S/dan; mkdir -p l
T=("" "1 · CORTOCIRCUITO — arcos eléctricos azulados y humo fino" "2 · LLUVIA DE CHISPAS — chispas doradas que caen y columnas de humo" "3 · FOGONAZOS Y BRASAS — estallidos cortos, brasas y humo bajo")
declare -A N=([caza]="NAVE" [mecha]="MECHA" [torre]="TORRE DE CAÑONES" [cohetes]="TORRE DE COHETES" [corbeta]="CORBETA"); D=("0.3:daño leve" "0.6:daño medio" "1:a punto de caer")
for p in 1 2 3; do L=""; for s in caza mecha torre cohetes corbeta; do for d in "${D[@]}"; do l=${d%%:*}
case $s in caza) c=1000x562+130+40;; mecha) c=900x506+190+60;; torre) c=1000x562+150+30;; cohetes) c=960x540+180+20;; corbeta) c=960x540+320+20;; esac
convert f/${s}_${p}_$l.png -crop $c +repage -resize 640x360! -gravity southwest -fill white -undercolor '#000000a0' -pointsize 20 -annotate +8+8 " ${N[$s]} · ${d#*:} " l/$p$s$l.png & L="$L l/$p$s$l.png"; done; wait; done
montage $L -tile 3x -geometry +3+3 -background '#10141c' l/m$p.png; convert l/m$p.png -gravity north -background '#10141c' -splice 0x54 -fill white -pointsize 32 -annotate +0+8 "PROPUESTA ${T[$p]}" propuesta-$p.png; done
