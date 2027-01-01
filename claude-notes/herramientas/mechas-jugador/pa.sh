# pa.sh NOMBRE: 90 s de paseos al azar y lo peor de ellos
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
bash $S/rep.sh $S/d_p $1 un_mecha_anda_por_las_cinco 90 6 95; grep -h "vuelve\|: dentro\|da un salto" $S/d1/$1[0-9]*.txt; echo "trazas $(cat $S/d1/$1[0-9]*.txt | grep -c '^A')"
for f in $S/d1/$1[0-9]*.txt; do echo "$(grep '^A' $f | awk '{print $4}' | sort -rn | head -1) $f"; done | sort -rn | head -4 > $S/d1/top; cat $S/d1/top; f=$(head -1 $S/d1/top | cut -d' ' -f2); grep "^A" $f  | tail -60 | awk 'NR%5==1' | cut -c1-240
