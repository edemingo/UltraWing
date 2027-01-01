# ligero.sh: las capturas del manual del mecha ligero (v1.49.0), con la copia de copia3.sh en tb/capt; enemigos.jpg la hace mas.sh nh
cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; I="--idioma Inglés"; F=$S/fotos; O="-strip -interlace Plane -quality 86"
t=$(python3 -I -c "print(''.join(f'{2.6+i*.3:.2f} foto {i:02d};' for i in range(58)))")
(SINMARCA=1 QUIETOS=1 PARADA=1 POSA=1 ESCENA="ligero 1.45 0 3.3 300 300 - ;ligero 0 0 3.3 200 200 - ;ligero -1.45 0 3.3 20 20 -" CAM=30.0,1.5,0.6,30.0,0.95,6.7,42 f ligs "$P;2.6 foto a;2.9 fin" --plantilla $M $I --vision-ligeros 1 --vision-tanques 1 --lentitud-ligeros 90) &
(SIGUE=1 CAM=-3.1,0.6,0.6,0,0,0,50 SINMARCA=1 PARADA=1 YO=0,17,14 ESCENA="ligero 6 0 14 180" f lt2 "$P;${t}20.3 fin" --plantilla $M) & wait
# Mirarlas antes: el fotograma bueno cambia. C: la carpeta capturas
convert $F/g_ligs/a.png -crop 1060x440+120+170 +repage -resize 960x $O $C/mechas-ligeros.jpg
montage $F/g_lt2/{32,24,10,12}.png -crop 800x500+240+110 +repage -resize 476x -tile 2x -geometry +2+2 -background black miff:- | convert - $O $C/mecha-ligero-trepa.jpg
