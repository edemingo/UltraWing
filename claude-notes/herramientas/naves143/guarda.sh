# guarda.sh: pasa al manual lo de manual.sh y hud.sh (mirarlo antes: el fotograma bueno cambia)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; F=$S/fotos; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; O="-strip -interlace Plane -quality 86"
g() { convert $F/g_$1.png -resize 960x $O $C/$2.jpg; }
c() { convert $F/g_$1.png -crop $3 +repage $O $C/$2.jpg; }
for x in setup setup-armas setup-ligeros setup-cohetes setup-hangares setup-cazas setup-cazas-armas setup-alrededor niveles setup-nave hangar setup-colores setup-avanzadas huecos setup-juego idioma; do g $x/a $x; done
g mportada/a portada; g mpausa/a pausa; g mcombate/02 combate; g mpers/13 persecucion; g mralen/a ralentizador
g mroz/05 chispas; g mcohs/07 cohetes-salva; g mtorre/a torre; g mcons/a construcciones; g mlab/a laberinto; g mtunel/a tunel
g mcostado/a fuera-costado; g mpanza/a fuera-panza; g mtrid/a fuera-tridente; g mlanza/a fuera-lanza; g mpunto/a fuera-punto; g mfmecha/a fuera-mecha; g mboost/04 turbo
g misiles/01 misiles; g fin_Adelanto/12 destruccion; g fin_Adelanto/25 rumbo; g fin_Cruce/12 escena-cruce; g fin_Picado/12 escena-picado; g fin_Quilla/12 escena-quilla
c freno/01 freno 640x340+320+250; c huida/03 huida 640x340+320+250; c mecha/03 mecha 640x340+320+250; c escudo/a escudo 640x380+320+250; c barras/a barras 640x340+320+380
convert $F/g_escudos/a.png -crop 800x450+300+120 +repage $O $C/escudos.jpg
convert \( $F/g_bombas/a.png -crop 640x480+320+240 +repage \) \( $F/g_bombas/02.png -crop 640x480+320+240 +repage \) +append $O $C/bombas.jpg
f() { for n in "$@"; do echo "( $F/g_$n.png -crop $T +repage -resize $R! )"; done; }
T=480x408+400+200 R=240x204
convert \( $(f c_Arrow/00 c_Claw/00 c_Gunner/00 c_Harpoon/00) +append \) \( $(f c_Falcon/00 c_Kross/00 c_FlatWing/00) +append \) -background black -append $O $C/canones.jpg
T=640x428+320+200 R=320x214
convert \( $(f dbl/00 dra/00 dtr/00) +append \) \( $(f dca/00 dro/00 dfr/00) +append \) -append $O $C/disparos.jpg
T=640x420+320+290 R=480x315
convert \( $(f der1/00 der2/02) +append \) \( $(f der3/00 der4/00) +append \) -append $O $C/disparos-escudos.jpg
N=$S/naves143
convert \( $N/{arrow,claw,gunner,harpoon}.png +append \) \( $N/{falcon,kross,flatwing}.png +append -background "rgb(123,125,132)" -gravity center -extent 1600x300 \) -append -resize 960x $O $C/naves.jpg
i=0; for n in arrow gunner kross flatwing; do i=$((i+1)); convert $F/g_col$i/a.png -crop 480x360+690+318 +repage -resize 240x180 $N/col$i.png; done
convert $N/col{1,2,3,4}.png +append $O $C/colores.jpg
T=256x240+512+180 R=256x240
convert $(f dbl/02 dra/02 dtr/02 dca/02) \( $F/g_bombas/a.png -crop 256x240+512+360 +repage \) +append $O $C/miras.jpg
