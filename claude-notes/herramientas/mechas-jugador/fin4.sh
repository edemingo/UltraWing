# fin4.sh: las cuatro escenas finales de los mechas
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad; cd $S; export BIN=$S/tb/capt; . $S/capf.sh; unset TODOS PARADA ESCENA
i=0; set -- Despegue Bruiser Onda Rampart Barrena Warden Borda Bullhorn
while [ $# -gt 0 ]; do
g=$(python3 -I -c "
c=[.4,.9,1.4,2.0,2.8,3.6,4.3,4.9,5.6,6.3,7.1,7.9,8.8,9.6,10.4,11.4]
print(''.join(f'{3.95+t:.2f} foto {i:02d};' for i,t in enumerate(c)))")
(VIDAS=$(printf '0,%.0s' $(seq 40))0 W=1280 H=720 timeout 60 bash foto.sh fin$1 "2.5 en 332 576 0;2.55 en 332 576 1;2.62 en 332 576 0;$g;16 fin" --nave $2 --escena-final-mechas $1 2>&1 | grep -i "panic" ) &
shift 2; i=$((i+1)); [ $i = 2 ] && wait; done; wait
cd fotos; for n in Despegue Onda Barrena Borda; do montage fin$n/*.png -resize 640x -tile 4x4 -geometry +3+3 $S/fin$n.png; done
