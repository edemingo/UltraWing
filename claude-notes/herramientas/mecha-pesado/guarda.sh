# guarda.sh: pasa al manual lo de gv/escenas.sh y gv/mas.sh (mirarlo antes: el fotograma bueno cambia)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; F=$S/fotos; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; O="-strip -interlace Plane -quality 86"
convert $F/g_enem/a.png -crop 1150x580+60+0 +repage -resize 960x $O $C/enemigos.jpg
convert $F/g_mechs/a.png -crop 1200x500+0+50 +repage -resize 960x $O $C/mechas.jpg
convert $F/g_mecha/$1.png -crop 416x221+440+345 +repage -resize 640x $O $C/mecha.jpg
convert $F/g_mcombate/02.png -resize 960x $O $C/combate.jpg
convert $F/g_mf2/b.png -resize 960x $O $C/fuera-mecha.jpg
convert $F/g_nh1/a.png $F/g_nh2/a.png +append -resize 1400x $O $C/hangares.jpg
convert $F/sen/02.png -crop 1280x590+0+60 +repage -resize 960x $O $C/senales.jpg
convert \( $F/g_bombas/a.png -crop 640x480+320+240 +repage \) \( $F/g_bombas/02.png -crop 640x480+320+240 +repage \) +append $O $C/bombas.jpg
montage $F/g_trepa2/{11,22,24,31}.png -crop 760x570+260+70 +repage -resize 480x360 -tile 2x -geometry +0+0 $O $C/mecha-trepa.jpg
