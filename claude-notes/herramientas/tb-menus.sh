# menus.sh: las páginas de SETUP de los tanques y las que cambian con ellos
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA; source <(sed -n '/^clics()/,/^print(";".join(o.*/p' menus.sh)
I="--idioma Inglés"; ES="--idioma Español"; E0="c:794:576 c:148:448"; EN="$E0 c:148:245"
(f m_bip "$(clics $EN c:170:362 m:1000:560 f:a)" $I; f m_rafaga "$(clics $EN c:170:362 c:605:76 c:462:298 m:1000:560 f:a)" $I) &
f m_aco2 "$(clics $EN c:170:388 c:605:76 m:1000:560 f:a)" $I & wait
