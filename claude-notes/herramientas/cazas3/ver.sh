S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/torres/capd; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
E="c:794:576 c:148:448 c:148:285"; ES="--idioma Español"
(f c1 "$(clics $E c:170:460 c:672:381 m:790:453 f:a)" $ES; f c2 "$(clics $E c:170:460 c:605:76 m:1000:560 f:a)" $ES) &
(f c3 "$(clics $E c:170:492 m:1000:560 f:a)" --idioma Inglés; f c4 "$(clics $E c:170:428 c:605:76 c:387:266 m:1000:560 f:a)" $ES) &
(f c5 "$(clics $E c:170:332 m:1000:560 f:a)" $ES; f c6 "$(clics $E c:170:524 m:1000:560 f:a)" $ES) & wait
montage fotos/g_c{1,2,3,4,5,6}/a.png -tile 2x -geometry 960x+4+4 cazas3/setup.png
