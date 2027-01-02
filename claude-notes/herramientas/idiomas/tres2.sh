# menus.sh: todas las capturas de SETUP del manual desde la v1.55.0, con la sección de las corbetas. Copia de copia2.sh en idi/capt
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/idi/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh | sed 's/t=3.0/t=9.0/')
I="--idioma Inglés"; ES="--idioma Español"; A="c:794:576"; E0="$A c:148:439"; EN="$E0 c:148:265"; NA="$E0 c:148:185"; ME="$E0 c:148:225"; CO="$E0 c:148:305"; z="m:1000:560 f:a"; q="m:450:80 f:a"
s() { n=$1; l=$2; shift 2; f $n "$(clics "$@")" $l; }
for c in fr-FR it-IT de-DE; do (s tres_j_$c "--idioma $c" $A c:148:398 $q; s tres_n_$c "--idioma $c" $E0 c:148:385 m:1000:640 f:a; f tres_h_$c "$P;4 foto a;4.3 fin" --idioma $c) & done; wait
