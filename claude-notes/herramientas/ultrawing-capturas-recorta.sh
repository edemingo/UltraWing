S=/tmp/claude-1000/s/079682529310/scratchpad; F=$S/fotos; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; Q="-strip -interlace Plane -quality 86"
p(){ convert $F/$1.png $2 $Q $C/$3.jpg; }
for x in combate/d:combate tunel/a:tunel ciudad/a:ciudad torre/a:torre pausa/a:pausa; do p ${x%:*} "-resize 960x" ${x#*:}; done
p tanq/d "-crop 640x340+240+250 +repage" tanque; p freno/b "-crop 640x340+320+210 +repage" freno; p huida/a "-crop 640x340+320+250 +repage" huida
p caza1/b "-crop 640x340+320+200 +repage" persecucion; p escudo/a "-crop 640x380+320+250 +repage" escudo
for x in a b c d; do convert $F/miras/$x.png -crop 256x240+512+180 +repage $F/m$x.png; done; convert $F/miras/e.png -crop 256x240+512+395 +repage $F/me.png
convert $F/m{a,b,c,d,e}.png +append $Q $C/miras.jpg
for x in b e; do convert $F/bombas/$x.png -crop 640x480+320+240 +repage $F/b$x.png; done; convert $F/bb.png $F/be.png +append -resize 1280x $Q $C/bombas.jpg
