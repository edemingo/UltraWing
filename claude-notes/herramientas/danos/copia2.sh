S=/mnt/877093c2-af30-45bd-833a-62e3ce7392fb/tmp/claude-1000/s/079682529310/scratchpad
[ -d $S/esc/levels/vacio ] && mv $S/esc/levels/vacio $S/vacio_aparte
SINCOMPILAR=1 bash $S/copia2.sh 2>&1 | tail -20; cd $S/esc; sed -i 's/^godMode = 1/godMode = 0/;s/^noReload = 1/noReload = 0/' ultrawing.conf; rm -f ultrawing.dat*
sed -i 's/^        self.enemigos.clear();$/        if std::env::var("TODOS").is_err() { self.enemigos.clear(); }/' src/mundo.rs
L=$(grep -n 'TODOS' src/mundo.rs | head -1 | cut -d: -f1); sed -i "${L}r $S/junto.rs" src/mundo.rs
python3 -I $S/lanza_escena.py
python3 -I $S/ligero_escena.py
python3 -I $S/ventana.py
python3 -I $S/posa.py
python3 -I $S/hangares_escena.py
python3 -I $S/cazas_escena.py
python3 -I $S/nave_escena.py
python3 -I $S/dan/escena_danos.py
sh $S/c.sh build --example captura 2>&1 | grep -E "^error" -A9
