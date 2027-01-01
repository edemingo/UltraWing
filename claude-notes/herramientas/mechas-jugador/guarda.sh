# mech/guarda.sh: pasa al manual lo de mech/menus.sh, mech/escenas.sh, mech/casco.sh y fin4.sh (mirarlo antes)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; F=$S/fotos; U=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing; C=$U/capturas; O="-strip -interlace Plane -quality 86"
g() { convert $F/$1.png -resize 960x $O $C/$2.jpg; }
for n in setup setup-armas setup-ligeros setup-cazas setup-cazas-armas setup-cohetes setup-hangares setup-corbetas setup-alrededor idioma niveles setup-juego setup-espacio setup-nave setup-colores setup-avanzadas huecos hangar hangar-mechas setup-mechas setup-mechas-vuelo portada; do g g_$n/a $n; done
g g_m_bip/a setup-bipedos; g g_m_rafaga/a setup-bipedos-armas; g g_m_aco2/a setup-acorazados; g g_k3/a mecha-casco
convert $U/src/modelos/{bullhorn,bruiser,rampart,warden}.png +append -resize 960x $O $C/tus-mechas.jpg
convert \( $F/g_vcorre/b.png -crop 640x560+320+160 +repage \) \( $F/g_vsube/b.png -crop 640x560+320+160 +repage \) +append -resize 960x $O $C/repulsores.jpg
r() { convert $F/g_w{Bullhorn,Bruiser,Rampart,Warden}/$1.png -crop 480x560+400+80 +repage +append $S/mech/_$1.png; }
r a; r f; convert $S/mech/_a.png $S/mech/_f.png -append -resize 960x $O $C/mechas-armas.jpg
convert \( $F/finDespegue/05.png $F/finOnda/05.png +append \) \( $F/finBarrena/05.png $F/finBorda/05.png +append \) -append -resize 960x $O $C/escenas-mechas.jpg
