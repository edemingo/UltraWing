# fichas.sh: src/modelos/capital-*.png y torre.png, las fotos de SETUP; después, copia3.sh y las capturas de SETUP
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/vent/capt; . $S/capf.sh; unset TODOS PARADA
F() { SINNAVE=1 SINMARCA=1 ESCENA=" ;" CAM=${CC:--170,120,-230,40,-12,75,46} f cap_$1 "$P;2.6 foto a;2.7 fin" --plantilla $M --nave-capital $1 --flota 0; }
(F Daga; F Martillo; F Tridente) & (F Manta; F Lanza) & wait
O=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/modelos; F=$S/fotos
for n in Daga:160 Martillo:160 Tridente:160 Manta:140 Lanza:40; do convert $F/g_cap_${n%:*}/a.png -crop 960x720+${n#*:}+0 +repage -resize 400x300 -strip -colors 200 PNG8:$O/capital-$(echo ${n%:*} | tr A-Z a-z).png; done
# la Torre, de escenas.sh 2
for i in 0 2; do convert $F/g_gr$i/a.png -crop 470x705+400+10 +repage -resize 200x300! $S/vent/s$i.png; done; convert $S/vent/s[02].png +append -strip $O/torre.png
