. $S/capf.sh; f() { n=$1; shift; timeout 40 bash $S/foto.sh g_$n "$@" --idioma Inglés 2>&1 | grep -iA2 "panic\|error"; }
export BIN=$S/torres/cap2; unset TODOS
i=$(python3 -c "print(''.join(f'{4+k*0.05:.2f} foto {k:02d};' for k in range(48)))")
rm -rf fotos/g_doble fotos/g_doble2
YO=-23,6.4,56 PARADA=1 ESCENA="orto 2" f doble "$P;${i}6.6 fin" --plantilla $M &
YO=-20,6.4,57 PARADA=1 ESCENA="orto 2" CAM=2,9.5,55,2,5,68,60 SINMARCA=1 f doble2 "$P;${i}6.6 fin" --plantilla $M & wait
