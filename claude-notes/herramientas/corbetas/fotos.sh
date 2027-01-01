S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; U=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing; cd $S/corb55
B=$(convert $U/src/modelos/corbetas.png -depth 8 -format "%[hex:p{2,2}]" info: | cut -c1-6); N=(anvil cyclops moray sentinel mastiff javelin barracuda nautilus); export ANG=0,12 GAMA=0.95
for i in 0 1 2 3 4 5 6 7; do (LUZ=-0.5,1,-0.5 $S/torr/v/target/release/v $i _$i.ppm 800 600 "-3.0,1.2,-3.6" "0,0,0" 20 $B 2>/dev/null; convert _$i.ppm -resize 400x300 -strip $U/src/modelos/corbeta-${N[$i]}.png; rm _$i.ppm) & done; wait
montage $U/src/modelos/corbeta-*.png $U/src/modelos/corbetas.png -tile 3x -geometry +3+3 f.png; ls -la $U/src/modelos/corbeta-*
