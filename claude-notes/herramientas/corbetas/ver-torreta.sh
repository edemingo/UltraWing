# ver.sh SALIDA QUE OJO HACIA FOV [W H FONDO]: dibuja una torreta (t0, t1) o una corbeta (0..7) sin tarjeta
S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad/torr
$S/v/target/release/v $2 $S/$1.ppm ${6:-900} ${7:-620} "$3" "$4" $5 ${8:-20242c} 2>&1; convert $S/$1.ppm $S/$1.png; rm $S/$1.ppm
