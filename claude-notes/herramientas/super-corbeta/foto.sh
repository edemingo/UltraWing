#!/bin/bash
# foto.sh nombre "guion;guion" [args]
n=$1; g=$2; shift 2; D=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/j/f/$n; rm -rf $D; mkdir -p $D; tr ';' '\n' <<< "$g" > $D/guion; cd /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/j
GUION=$D/guion CAPTURAS=$D bash /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/claude-notes/herramientas/invisible.sh ${SEG:-40} /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/537248412001/scratchpad/j/capt --volumen 0 "$@" 2>&1 | tail -6; ls $D
