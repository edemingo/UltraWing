# hoja.sh: la lámina de los ocho modelos con sus torretas (manual y SETUP), y la de las dos torretas
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S/torr; bash c.sh
B=$(convert /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/modelos/corbetas.png -depth 8 -format "%[hex:p{2,2}]" info: | cut -c1-6)
export ANG=0,12
for i in 0 1 2 3 4 5 6 7; do bash ver.sh h$i $i "-3.6,0.75,-3.2" "0,0.03,0" ${FOV:-20} 1600 600 $B >/dev/null & done; wait
montage h[0-7].png -tile 2x -geometry +0+0 -background "#$B" hoja.png
B=20242c
ANG=-25,8 bash ver.sh t_l t0 "-7.5,4.2,-9" "0,-0.1,-1.2" 30 1000 750 $B >/dev/null & ANG=-20,22 bash ver.sh t_c t1 "-6.5,5.2,-7" "0,-0.1,-0.7" 40 1000 750 $B >/dev/null & wait
convert t_l.png t_c.png +append torretas.png
