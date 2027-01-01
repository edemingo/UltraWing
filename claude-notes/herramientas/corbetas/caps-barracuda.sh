# caps.sh: las capturas del manual en las que sale la Barracuda
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/corb55/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh | sed 's/t=3.0/t=9.0/')
I="--idioma Inglés"; CO="c:794:576 c:148:439 c:148:305"; z="m:1000:560 f:a"
s() { n=$1; l=$2; shift 2; f $n "$(clics "$@")" $l; }
(s setup-corbetas "$I" $CO $z; s setup-corbeta "$I" $CO c:170:438 $z; s setup-corbeta-armas "$I" $CO c:170:438 c:560:76 $z; s setup-corbetas-torretas "$I" $CO c:170:438 c:760:76 $z) &
export QUIETOS=1 PARADA=1 POSA=1 ESCENA=" ;"
t() { python3 -c "print(';'.join(f'{$1+i*$2:.2f} foto {chr(97+i)}' for i in range(18))+';$3 fin')"; }
V="--vida-arrow 100 --escudo-arrow 100 --activar-corbetas 0"
(SINMARCA=1 SINNAVE=1 YO=0,10,120 CAM=108,17,88,76,5,118,50 f cesc "$P;3 foto a;3.1 fin" --plantilla $M --modelo-corbeta-derecha Barracuda
 YO=0,12,60 f catq "$P;$(t 9.5 0.35 16)" --plantilla $M $I $V --modelo-corbeta-izquierda Barracuda --modelo-corbeta-derecha Javelin) &
(sed 's#dan/capt2#corb55/capt#' dan/fotos2.sh > barr/fotos2.sh; bash barr/fotos2.sh 3 0.7 corbeta) >/dev/null 2>&1 & wait
cd fotos; montage g_{setup-corbetas,setup-corbeta,cesc,ecorbeta_3_0.7}/a.png g_catq/[a-r].png -resize 560x -tile 4x -geometry +3+3 $S/barr/c.png
