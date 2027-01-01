# manual.sh: las capturas de los daños del manual (capt2 = copia2.sh con escena_danos.py)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S
C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; O="-strip -interlace Plane -quality 86"
bash dan/fotos2.sh 3 "0.25 0.5 0.95" torre >/dev/null 2>&1; bash dan/fotos2.sh 3 "0 0.45" cohetes >/dev/null 2>&1; bash dan/fotos2.sh 3 0 torre >/dev/null 2>&1; bash dan/fotos2.sh 3 0.7 "caza mecha corbeta torre" >/dev/null 2>&1
export BIN=$S/dan/capt2; . $S/capf.sh; unset TODOS; export PARADA=1 SINNAVE=1 SINMARCA=1
(YO=20,8,34 CAM=5.5,4.9,31,-1.0,1.1,24.3,35 ESCENA="orto 0 0 0.3 rota" f yd "$P;3.55 foto a;3.8 foto b;4.05 foto c;4.3 foto d;4.4 fin" --plantilla $M) &
(YO=20,8,50 CAM=6.3,4.3,33,-1.0,1.0,40,34 ESCENA="lanza 0 0.3 1" f yf "$P;3.55 foto a;3.8 foto b;4.05 foto c;4.3 foto d;4.4 fin" --plantilla $M) & wait
montage fotos/g_yd/*.png fotos/g_yf/*.png fotos/g_ecaza_3_0.7/a.png fotos/g_emecha_3_0.7/a.png fotos/g_ecorbeta_3_0.7/a.png fotos/g_etorre_3_{0,0.25,0.5,0.95}/a.png fotos/g_ecohetes_3_{0,0.45}/a.png -resize 480x -tile 4x -geometry +2+2 dan/p.png
g() { convert fotos/g_$1/a.png -resize 960x $O $C/$2.jpg; }
g yf cohetes-rota; for n in setup-danos setup-juego setup-alrededor setup-espacio idioma; do g $n $n; done
for i in 0 0.25 0.5 0.95; do convert fotos/g_etorre_3_$i/a.png -crop 760x570+270+60 +repage -resize 480x dan/q$i.png; done; montage dan/q{0,0.25,0.5,0.95}.png -tile 2x -geometry +0+0 $O $C/torre-danos.jpg
convert fotos/g_yd/b.png -crop 860x566+120+110 +repage -resize 640x $O $C/torre-rota.jpg
montage fotos/g_e{caza,mecha,torre,corbeta}_3_0.7/a.png -resize 480x -tile 2x -geometry +0+0 $O $C/danos.jpg
