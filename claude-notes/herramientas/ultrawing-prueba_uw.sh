#!/bin/bash
# pasa las pruebas y va contando en progreso.txt
S=/tmp/claude-1000/s/079682529310/scratchpad
cd /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing
echo "UltraWing: pruebas, $(date +%T)" > $S/progreso.txt
timeout 110 bash $S/c.sh test --lib -- "$@" --test-threads 8 2>&1 | tee $S/pruebas.txt | grep --line-buffered "^test " | awk '{n++; if(/FAILED/)f++; printf "%d hechas, %d fallan: %s\n",n,f+0,$2; fflush()}' >> $S/progreso.txt
grep "test result" $S/pruebas.txt >> $S/progreso.txt
