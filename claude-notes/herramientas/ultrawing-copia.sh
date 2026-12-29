# copia.sh: pasa el código a la copia de capturas y la compila
S=/tmp/claude-1000/s/079682529310/scratchpad; N=$HOME/.claude/projects/*-workspaces-lab/memory
cp /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/src/*.rs $S/esc/src/; cd $S/esc
patch -p1 < $(echo $N)/herramientas/ultrawing-escenas.patch >/dev/null; rm -f src/*.rej src/*.orig; sed -i '/t0\.elapsed/d' src/escena.rs
cp /mnt/877093c2-af30-45bd-833a-62e3ce7392fb/workspaces/lab/UltraWing/ultrawing.conf $S/esc/; touch src/lib.rs examples/captura.rs; sh $S/c.sh build --example captura 2>&1 | grep -E "^error" -A6; cp $S/tultra/debug/examples/captura $S/cap_v
