#!/bin/bash
# foto.sh nombre "guion;guion" [args]: juega un guion en la copia y deja $S/fotos/nombre-*.png
S=/tmp/claude-1000/s/079682529310/scratchpad; n=$1; g=$2; shift 2
mkdir -p $S/fotos/$n; rm -f $S/fotos/$n/*
tr ';' '\n' <<< "$g" > $S/fotos/$n.guion
cd $S/esc; GUION=$S/fotos/$n.guion CAPTURAS=$S/fotos/$n timeout 25 $S/tultra/debug/examples/captura --volumen 0 --ancho ${W:-1280} --alto ${H:-720} --escudo ${ESC:-0} "$@" 2>&1 | grep -E "ms|panic|error" | tail -5
ls $S/fotos/$n
