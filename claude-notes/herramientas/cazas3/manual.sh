# Las páginas de ENEMIES del manual, con los tres cazas por separado (copia de copia3.sh y torres/capd)
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
E="c:794:576 c:148:448 c:148:285"; I="--idioma Inglés"; C=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/capturas
una() { local q=$1; shift; f n$q "$(clics $E "$@" m:1000:560 f:a)" $I; convert $S/fotos/g_n$q/a.png -resize 960x -strip -interlace Plane -quality 86 $C/$q.jpg; }
(una setup c:170:364; una setup-armas c:170:332 c:605:76; una setup-ligeros c:170:396 c:605:76) &
(una setup-cohetes c:170:556 c:605:76; una setup-hangares c:170:588) &
(una setup-cazas c:170:460; una setup-cazas-armas c:170:460 c:605:76) & wait
