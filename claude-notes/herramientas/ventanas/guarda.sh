# guarda.sh: pasa al manual lo de escenas.sh y estilos.sh (mirarlo antes: el fotograma bueno cambia)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; F=$S/fotos; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; O="-strip -interlace Plane -quality 86"
for x in cubierta turbina flota setup-espacio; do convert $F/g_$x/a.png -resize 960x $O $C/$x.jpg; done
convert $F/g_enem/a.png -crop 1280x720+0+0 +repage -resize 960x $O $C/enemigos.jpg
convert $F/g_ligs/a.png -crop 1280x560+0+90 +repage -resize 960x $O $C/mechas-ligeros.jpg
convert $F/g_mechs/a.png -crop 1200x500+40+90 +repage -resize 960x $O $C/mechas.jpg
convert $F/sen/02.png -crop 1280x590+0+60 +repage -resize 960x $O $C/senales.jpg
convert $F/g_nh1/a.png $F/g_nh2/a.png +append -resize 1400x $O $C/hangares.jpg
convert $F/g_pt25/a.png $F/g_pt9/a.png $F/g_pt0/a.png -crop 480x520+800+140 +repage +append -resize 960x $O $C/puntos.jpg
convert $F/g_pu1/a.png $F/g_pu2/a.png -crop 720x450+280+100 +repage +append -resize 960x $O $C/puente.jpg
montage $F/g_k{Daga,Martillo,Tridente,Manta,Lanza}/a.png -crop 720x477+300+110 +repage -resize 480x318 -tile 2x -geometry +0+0 -background black $O $C/capitales.jpg
convert $F/g_doble2/08.png -crop 1000x500+160+100 +repage -resize 960x $O $C/torre-disparo.jpg
convert $F/g_n4/a.png -crop 760x500+440+110 +repage -resize 640x $O $C/torre-rota.jpg
for i in 0 1 2 3; do convert $F/g_gr$i/a.png -crop 470x705+400+10 +repage -resize 240x360! $S/vent/q$i.png; done; convert $S/vent/q[0-3].png +append $O $C/grietas.jpg
montage $F/g_trepa2/{21,09,14,18}.png -crop 860x645+210+40 +repage -resize 480x360 -tile 2x -geometry +0+0 $O $C/mecha-trepa.jpg
montage $F/g_ltrepa/{17,12,21,23}.png -crop 900x506+190+107 +repage -resize 476x -tile 2x -geometry +2+2 -background black miff:- | convert - $O $C/mecha-ligero-trepa.jpg
convert $F/g_v_{Continua,Ventanal,Corte}/a.png -crop 500x380+610+20 +repage +append -resize 1200x $O $C/ventanas.jpg
