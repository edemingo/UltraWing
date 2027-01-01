# guarda.sh: pasa al manual lo de tb/escenas.sh, tb/menus.sh y naves143/manual.sh 1
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; F=$S/fotos; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; O="-strip -interlace Plane -quality 86"
g() { convert $F/g_$1.png -resize 960x $O $C/$2.jpg; }
for x in setup setup-armas setup-ligeros setup-cohetes setup-hangares setup-cazas setup-cazas-armas setup-alrededor niveles setup-corbetas; do g $x/a $x; done
g m_bip/a setup-bipedos; g m_rafaga/a setup-bipedos-armas; g m_aco2/a setup-acorazados
convert $F/g_enem/a.png -crop 1150x580+60+0 +repage -resize 960x $O $C/enemigos.jpg
convert $F/g_bip/a.png -crop 1280x420+0+190 +repage -resize 960x $O $C/tanques-bipedos.jpg
convert $F/g_aco/a.png -crop 1280x420+0+190 +repage -resize 960x $O $C/bipedos-pesados.jpg
convert \( $F/g_tdos/17.png -crop 640x380+400+220 +repage \) \( $F/g_tdos/51.png -crop 640x380+400+120 +repage \) +append -resize 1280x $O $C/bipedos-disparos.jpg
