# Las pasa al manual
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; F=$S/fotos; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas; O="-strip -interlace Plane -quality 86"
g() { convert $F/g_$1.png -resize 960x $O $C/$2.jpg; }
g mportada/a portada; g mpausa/a pausa; g mturbo_setup/a setup-turbo; g mcombate/02 combate; g mpers/13 persecucion; g mralen/a ralentizador
g mroz/06 chispas; g mcohs/07 cohetes-salva; g mtorre/a torre; g mcons/a construcciones; g mlab/a laberinto; g mtunel/a tunel
g mcostado/a fuera-costado; g mpanza/a fuera-panza; g mtrid/a fuera-tridente; g mlanza/a fuera-lanza; g mpunto/a fuera-punto; g mfmecha/b fuera-mecha; g mboost/04 turbo
convert $F/g_mestado/r_lleno.png $F/g_mestado/r_t12.png -resize 440x470 +append $O $C/estado.jpg
