# guarda.sh: pasa al manual y a SETUP lo de manual.sh (mirarlo antes: el fotograma bueno cambia)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; U=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing
F=$S/fotos; C=$U/capturas; M=$U/src/modelos; O="-strip -interlace Plane -quality 86"
g() { convert $F/g_$1.png -resize 960x $O $C/$2.jpg; }
g la1/a cohetes-rota; g mcohs/03 cohetes-salva; g coh/08 cohetes; g mtorre/a torre; g mcons/a construcciones
for i in 0 1 2 3; do convert $F/g_gr$i/a.png -crop 760x570+270+60 +repage -resize 480x $S/tor2/q$i.png; done; montage $S/tor2/q[0-3].png -tile 2x -geometry +0+0 $O $C/grietas.jpg
convert $F/g_n4/a.png -crop 860x566+120+110 +repage -resize 640x $O $C/torre-rota.jpg
convert $F/g_doble2/05.png -crop 1000x500+120+130 +repage -resize 960x $O $C/torre-disparo.jpg
convert $F/g_gr0/a.png -crop 760x570+270+60 +repage -resize 400x300! -strip $M/torre.png
for i in 0 1; do convert $F/g_la$i/a.png -crop 470x705+415+10 +repage -resize 200x300! $S/tor2/s$i.png; done; convert $S/tor2/s0.png $S/tor2/s1.png +append -strip $M/lanzacohetes.png
