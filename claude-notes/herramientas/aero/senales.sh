# senales.jpg del manual. vacio_aparte es la carpeta levels/vacio de la copia; el caza no ve, para que busque
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd
ARGS="--plantilla $S/vacio_aparte --idioma Inglés --vision-cazas 1" POSA=1 QUIETOS=1 PARADA=1 bash me.sh sen 30.5,2.6,0.0,30.5,2.0,9,54 "heli 3.4 2.4 3.4 25 descubre ; mecha 1.2 0 2.9 -20 -40 - ataca ; caza -1.0 2.4 3.6 60 busca ; heli -3.3 2.4 3.4 -25 alerta" 2.3 2.38 2.46
convert $S/fotos/sen/02.png -crop 1280x590+0+60 +repage -resize 960x -strip -interlace Plane -quality 86 /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas/senales.jpg
